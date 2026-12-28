import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { copyFile, cp, mkdir, mkdtemp, realpath, rm, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'
import { randomUUID } from 'node:crypto'
import { createHistory } from '../labs/compat/fixture.mjs'
import { createLargeHistory } from './large-history.mjs'
import { verifyLifetime } from './lifetime.mjs'

const repo = resolve(import.meta.dirname, '..')
const dir = await realpath(await mkdtemp(join(tmpdir(), 'ghostygit-verify-')))
const root = join(dir, 'history 한글')
const workspace = 'identity:wt2:local:atlas'
const exe = process.platform === 'win32' ? '.exe' : ''
const env = Object.fromEntries(Object.entries(process.env).filter(([key]) => !/^GIT_/i.test(key)))
Object.assign(env, {
  ORCA_BACKGROUND_LAUNCH: '1',
  GIT_CONFIG_NOSYSTEM: '1',
  GIT_CONFIG_GLOBAL: join(dir, 'empty'),
  GIT_TERMINAL_PROMPT: '0',
  GIT_AUTHOR_NAME: 'Example',
  GIT_AUTHOR_EMAIL: 'example@example.invalid',
  GIT_COMMITTER_NAME: 'Example',
  GIT_COMMITTER_EMAIL: 'example@example.invalid'
})
const git = (...args) =>
  execFileSync('git', args, { cwd: root, encoding: 'utf8', env, windowsHide: true }).trim()

async function prepare() {
  if (process.argv.includes('--package')) return join(repo, 'dist/ghostygit')
  execFileSync('cargo', ['build', '--locked', '-p', 'ghostygit-reader'], {
    cwd: repo,
    env,
    stdio: 'inherit',
    windowsHide: true
  })
  const build = resolve(repo, env.CARGO_TARGET_DIR || 'target')
  await cp(join(repo, 'plugin/worker'), join(dir, 'worker'), { recursive: true })
  await mkdir(join(dir, 'bin'))
  await copyFile(
    join(build, 'debug', 'ghostygit-reader' + exe),
    join(dir, 'bin', 'reader-' + process.platform + '-' + process.arch + exe)
  )
  return dir
}

async function verifyGitHubTarget(path) {
  const { programs, startReader } = await import(pathToFileURL(join(path, 'worker/reader.mjs')))
  const reader = startReader(await programs(), root)
  const read = async (request) => JSON.parse(await reader.request(request))
  try {
    git('remote', 'add', 'origin', 'git@github.com:sample/atlas.git')
    assert.equal((await read({ op: 'page', cursor: 0 })).kind, 'history')
    const files = await read({ op: 'files', commit: 1, cursor: 0 })
    assert.equal(files.github, 'sample/atlas')
    assert.deepEqual(await read({ op: 'github', commit: 1 }), {
      kind: 'github_target',
      commit: 1,
      repository: 'sample/atlas',
      oid: git('rev-parse', 'HEAD^')
    })
    git('remote', 'set-url', 'origin', 'https://github.com/different/atlas.git')
    assert.deepEqual(await read({ op: 'github', commit: 1 }), { kind: 'error', code: 'changed' })
    console.log('GitHub target bound to the displayed origin and selected commit')
  } finally {
    reader.close()
    git('remote', 'remove', 'origin')
  }
}

async function exercise(activate) {
  const handlers = new Map()
  let changed
  let focus = workspace
  let worktree = {
    kind: 'worktree',
    id: workspace,
    hostId: 'local',
    projectId: 'project',
    path: root
  }
  const project = { kind: 'git', id: 'project', name: 'Atlas', hostId: 'local', path: root }
  const host = {
    has: (name) => ['workspace.readContext', 'workspace.list', 'project.list'].includes(name),
    call: async (name) => {
      if (name === 'workspace.readContext') return focus === null ? null : { workspaceId: focus }
      if (name === 'workspace.list') return { workspaces: [worktree], truncated: false }
      if (name === 'project.list') return { projects: [project], truncated: false }
      throw Error('Unexpected host call')
    }
  }
  activate({
    host,
    events: {
      on(name, fn) {
        changed = fn
      }
    },
    panels: {
      handle(name, fn) {
        handlers.set(name, fn)
      }
    }
  })
  let generation, session
  let id = 0
  async function call(name, params = {}, caller = 'alpha', signal = new AbortController().signal) {
    const request = {
      v: 1,
      id: ++id,
      generation,
      ...(['history.open', 'history.identify', 'history.repositories'].includes(name)
        ? { workspace }
        : { session }),
      ...params
    }
    const result = await handlers.get(name)(request, {
      signal,
      panel: { id: caller, surface: 'panel', contributionId: 'history' }
    })
    if (result.error) return result
    assert.equal(result.generation, generation)
    assert.equal(result.id, request.id)
    if (name === 'history.identify' || name === 'history.repositories') return result
    if (name === 'history.open') session = result.session
    else assert.equal(result.session, session)
    if (!result.body) return result
    assert.ok(Buffer.byteLength(result.body) <= 480 * 1024)
    return JSON.parse(result.body)
  }
  async function open() {
    generation = randomUUID()
    return call('history.open')
  }
  const page = (cursor) => call('history.page', { cursor })
  const files = (commit = 0) => call('commit.files', { commit, cursor: 0 })
  const diff = (file, cursor = 0) => call('commit.diff', { commit: 0, file, cursor })
  focus = 'identity:wt2:local:second'
  assert.equal((await open()).error, 'changed')
  focus = workspace
  for (const patch of [
    { kind: 'folder' },
    { hostId: 'ssh:test' },
    { hostId: null },
    { path: '//wsl.localhost/project' }
  ]) {
    const ok = worktree
    worktree = { ...worktree, ...patch }
    assert.equal((await open()).error, 'unsupported')
    assert.deepEqual((await call('history.repositories')).options, [])
    worktree = ok
  }
  assert.equal((await call('history.identify')).project, 'Atlas')

  const original = worktree
  const choose = (id, caller) => call('history.open', { workspace: id }, caller)
  const menu = (id) => call('history.repositories', { workspace: id })
  focus = 'folder:group'
  worktree = { ...original, id: project.id + '::' + root, name: 'main', branch: 'main' }
  const oldChoice = (await menu(focus)).options[0].id
  const offered = await menu(focus)
  assert.equal((await choose(oldChoice)).error, 'changed')
  assert.equal(offered.options.length, 1)
  const pick = offered.options[0].id
  assert.match(pick, /^pick:/)
  assert.deepEqual(offered.options[0], { id: pick, name: 'Atlas', branch: 'main', folder: false })
  assert.equal(JSON.stringify(offered).includes(root), false)
  assert.equal((await choose(pick, 'other')).error, 'changed')
  worktree.branch = 'moved'
  assert.equal((await choose(pick)).error, 'changed')
  worktree.branch = 'main'
  focus = 'folder:other'
  assert.equal((await choose(pick)).error, 'changed')
  focus = 'folder:group'
  assert.ok((await choose(pick)).session)
  assert.equal((await page(0)).rows[0].subject, '변경 205')
  changed({ context: { workspaceId: 'folder:other' } })
  assert.equal((await page(0)).error, 'expired')
  assert.equal((await choose(pick)).error, 'changed')
  focus = worktree.id
  assert.equal((await choose(worktree.id)).error, 'unsupported')
  worktree.kind = project.kind = 'folder'
  const folder = await menu('')
  assert.equal(folder.options[0].folder, true)
  assert.ok((await choose(folder.options[0].id)).session)
  assert.equal((await page(0)).rows[0].subject, '변경 205')
  await call('history.close')
  focus = null
  assert.deepEqual((await menu('')).options, [])
  project.kind = 'git'
  worktree = original
  const fromHome = await menu('')
  assert.ok((await choose(fromHome.options[0].id)).session)
  assert.equal((await page(0)).branch, 'main')
  await call('history.close')
  focus = workspace
  console.log(
    'Folder and no-focus selection, opaque IDs, caller binding and workspace changes passed'
  )
  const userTarget = await open()
  assert.ok(userTarget.session)
  assert.equal((await call('history.page', { cursor: 0 }, 'other')).error, 'expired')
  assert.equal((await call('history.page', { cursor: 0, path: root })).error, 'invalid')
  const first = await page(0)
  assert.equal(first.kind, 'history', JSON.stringify(first).slice(0, 100))
  assert.equal(first.rows.length, 200)
  assert.equal(first.rows[0].subject, '변경 205')
  assert.equal(first.next, 200)
  assert.deepEqual(
    first.rows[199].graph.outgoing.map((e) => e.slice(0, 2)),
    [
      [0, 0],
      [0, 1]
    ]
  )
  const second = await page(first.next)
  assert.equal(second.rows.length, 5)
  assert.equal(second.rows[0].subject, '변경 5')
  assert.equal(second.next, null)
  assert.deepEqual(await page(0), first)
  const changedFiles = await files()
  assert.equal(changedFiles.github, null)
  assert.equal(
    (await call('commit.github', { commit: 0, repository: 'other/repo' })).error,
    'invalid'
  )
  assert.deepEqual(
    changedFiles.rows.map((f) => [f.path, f.status]),
    [
      ['context.txt', 'M'],
      ['final.txt', 'R'],
      ['문서/파일.txt', 'M']
    ]
  )
  const small = await diff(2)
  assert.equal(small.rows[0].before.text, '내용 204')
  assert.equal(small.rows[0].after.text, '내용 205')
  const all = []
  let cursor = 0
  let chunks = 0
  do {
    const slice = await diff(0, cursor)
    assert.equal(slice.start, all.length)
    assert.equal(slice.binary, false)
    assert.equal(slice.truncated, false)
    all.push(...slice.rows)
    if (!chunks++) assert.deepEqual(await diff(0, 0), slice)
    cursor = slice.next
  } while (cursor !== null)
  assert.ok(chunks > 1)
  assert.equal(all.length, 1025)
  assert.ok(all.every((row, i) => row.before.number === i + 1 && row.after.number === i + 1))
  assert.deepEqual(all.at(-1), {
    kind: 'changed',
    before: { number: 1025, text: 'end 204' },
    after: { number: 1025, text: 'end 205' }
  })
  console.log(
    '205 commits across a merge, UTF-8 path, rename, and 1,025 aligned diff rows in',
    chunks,
    'replies'
  )
  changed({ context: { workspaceId: workspace } })
  assert.deepEqual(await page(200), second)
  git('branch', 'another-name', 'HEAD')
  assert.equal((await page(200)).code, 'changed')
  assert.equal((await page(200)).error, 'expired')
  await open()
  changed({ context: null })
  assert.equal((await page(0)).error, 'expired')
  await open()
  assert.equal((await page(201)).error, 'invalid')
  await open()
  assert.equal((await page(0)).next, 200)
  assert.equal((await page(201)).code, 'invalid')
  await open()
  const cancel = new AbortController()
  const pending = call('history.page', { cursor: 0 }, 'alpha', cancel.signal)
  cancel.abort()
  assert.equal((await pending).error, 'cancelled')
  assert.equal((await page(0)).error, 'expired')
  assert.equal(git('status', '--porcelain'), '')
  console.log(
    'Workspace changes, reference-only drift, retries, invalid handles and cancellation passed'
  )

  await open()
  const guard = new AbortController()
  const watching = call('history.watch', {}, 'alpha', guard.signal)
  assert.equal((await page(0)).next, 200)
  guard.abort()
  assert.equal((await watching).ended, 'cancelled')
  assert.equal((await page(200)).error, 'expired')

  const linked = join(dir, 'linked')
  git('worktree', 'add', '--quiet', '--detach', linked, 'HEAD')
  worktree = { ...worktree, path: linked }
  await open()
  assert.equal((await page(0)).branch, '')
  git('-C', linked, 'update-ref', 'HEAD', git('rev-parse', 'HEAD^'))
  assert.equal((await page(200)).code, 'changed')
  const empty = join(dir, 'new-project')
  git('init', '--quiet', '--template=', empty)
  git('-C', empty, 'symbolic-ref', 'HEAD', 'refs/heads/trunk')
  worktree = { ...worktree, path: empty }
  project.path = empty
  await open()
  assert.deepEqual(await page(0), {
    kind: 'history',
    branch: 'trunk',
    rows: [],
    start: 0,
    next: null,
    limited: false
  })
  await call('history.close')
  await writeFile(join(empty, 'image.bin'), Buffer.from([0, 255, 0, 3]))
  await writeFile(join(empty, '[x].txt'), 'exact path\n')
  await writeFile(join(empty, 'x.txt'), 'different path\n')
  await writeFile(join(empty, 'line.txt'), 'z'.repeat(500_000) + '\n')
  await writeFile(join(empty, 'long.txt'), ('x'.repeat(256) + '\n').repeat(10000))
  git('-C', empty, 'add', '--all')
  git('-C', empty, 'commit', '--quiet', '-m', 'seed')
  await open()
  assert.equal((await page(0)).rows.length, 1)
  const list = (await files()).rows
  const index = (path) => list.findIndex((file) => file.path === path)
  const binary = await diff(index('image.bin'))
  assert.equal(binary.binary, true)
  assert.equal(binary.rows.length, 0)
  const literal = await diff(index('[x].txt'))
  assert.equal(literal.rows.length, 1)
  assert.equal(literal.rows[0].after.text, 'exact path')
  assert.equal((await diff(index('long.txt'))).truncated, true)
  assert.equal((await diff(index('line.txt'))).code, 'too_large')
  assert.equal((await page(0)).error, 'expired')
  console.log(
    'Detached linked worktree, unborn branch, literal path, binary and oversize previews passed'
  )

  if (process.argv.includes('--large-history')) {
    const large = join(dir, 'large')
    const expected = await createLargeHistory(large, env)
    worktree = { ...worktree, path: large }
    project.path = large
    assert.ok((await open()).session)
    const initial = await page(0)
    assert.equal(initial.kind, 'history')
    assert.ok(initial.rows.length > 0 && initial.rows.length < 200)
    let part = initial
    let count = 0
    let replies = 0
    for (;;) {
      assert.equal(part.kind, 'history')
      assert.equal(part.start, count)
      assert.ok(part.rows.length > 0)
      for (const row of part.rows) assert.equal(row.short_id, expected[count++])
      replies++
      if (part.next === null) break
      assert.equal(part.limited, false)
      assert.equal(part.next, count)
      part = await page(part.next)
    }
    assert.equal(count, 25_000)
    assert.equal(part.limited, true)
    assert.deepEqual(await page(0), initial)
    await call('history.close')
    console.log('First 25,000 commits match Git in', replies, 'replies, including a split page')
  }
}

let worker
try {
  await writeFile(env.GIT_CONFIG_GLOBAL, '')
  await createHistory(root, env)
  git('read-tree', 'HEAD')
  git('checkout-index', '--all')
  assert.equal(git('status', '--porcelain'), '')
  const path = await prepare()
  worker = await import(pathToFileURL(join(path, 'worker/main.mjs')))
  await exercise(worker.default)
  await verifyGitHubTarget(path)
  await verifyLifetime(path, dir, root, env)
} finally {
  worker?.deactivate()
  await rm(dir, { recursive: true, force: true, maxRetries: 5 })
}
