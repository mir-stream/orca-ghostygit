import assert from 'node:assert/strict'
import { execFileSync, fork } from 'node:child_process'
import { once } from 'node:events'
import { readFile, rm } from 'node:fs/promises'
import { join } from 'node:path'
import { setTimeout as delay } from 'node:timers/promises'
import { pathToFileURL } from 'node:url'

if (process.argv[2] === '--supervisor') {
  const [, , , worker, root, git] = process.argv
  const { programs, startReader } = await import(worker)
  const reader = startReader({ ...(await programs()), git }, root)
  process.on('message', () => reader.close())
  process.send(reader.pid)
  await reader.request({ op: 'page', cursor: 0 }).catch(() => {})
  process.disconnect()
}

function alive(pid) {
  try {
    process.kill(pid, 0)
    return true
  } catch (error) {
    if (error.code !== 'ESRCH') throw error
    return false
  }
}

async function until(condition, message) {
  const deadline = Date.now() + 8000
  do {
    const value = await condition()
    if (value) return value
    await delay(50)
  } while (Date.now() < deadline)
  assert.fail(message)
}

export async function verifyLifetime(path, dir, root, env) {
  const worker = pathToFileURL(join(path, 'worker/reader.mjs')).href
  const { programs } = await import(worker)
  const real = await programs()
  const git = join(dir, process.platform === 'win32' ? 'git.exe' : 'git')
  const marker = join(dir, 'git.pids')
  execFileSync(
    'rustc',
    ['--edition', '2024', join(import.meta.dirname, 'fixtures/blocked-git.rs'), '-o', git],
    {
      cwd: join(import.meta.dirname, '..'),
      env: { ...env, FIXTURE_GIT: real.git },
      stdio: 'inherit',
      windowsHide: true
    }
  )
  for (const action of ['cancel', 'kill-reader', 'kill-worker']) {
    await rm(marker, { force: true })
    const owner = fork(import.meta.filename, ['--supervisor', worker, root, git], {
      env,
      windowsHide: true
    })
    const ended = once(owner, 'exit')
    const pids = []
    try {
      const [reader] = await once(owner, 'message', { signal: AbortSignal.timeout(8000) })
      pids.push(reader)
      const gitPids = await until(async () => {
        const value = await readFile(marker, 'utf8').catch(() => '')
        if (/^\d+ \d+$/.test(value)) return value.split(' ').map(Number)
      }, 'Git did not enter the blocking log fixture')
      pids.push(...gitPids)
      assert.ok(pids.every((pid) => Number.isInteger(pid) && pid > 1 && alive(pid)))
      if (action === 'cancel') owner.send('cancel')
      else if (action === 'kill-worker') owner.kill('SIGKILL')
      else process.kill(reader, 'SIGKILL')
      await until(
        () => pids.every((pid) => !alive(pid)),
        action + ' left a reader or Git process running'
      )
      await ended
      console.log(action + ': reader, Git and descendant exited')
    } finally {
      if (owner.exitCode === null && owner.signalCode === null) owner.kill('SIGKILL')
      for (const pid of pids)
        if (Number.isInteger(pid) && pid > 1 && alive(pid)) process.kill(pid, 'SIGKILL')
    }
  }
}
