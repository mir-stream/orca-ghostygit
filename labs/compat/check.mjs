import { execFileSync } from 'node:child_process'
import { copyFile, mkdir, mkdtemp, realpath, rm, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'

const here = import.meta.dirname
const args = process.argv.slice(2)
const [checkout, revision] = args
if (args.length && (args.length !== 2 || !checkout || !/^[0-9a-f]{40}$/.test(revision))) {
  throw new Error('Use check.mjs alone or pass a trusted fork path and its full commit SHA')
}

function run(command, args, cwd, env, input) {
  execFileSync(command, args, {
    cwd,
    env,
    input,
    windowsHide: true,
    stdio: [input ? 'pipe' : 'ignore', 'inherit', 'inherit']
  })
}

function history() {
  const data = (value) => `data ${Buffer.byteLength(value)}\n${value}\n`
  const records = []
  for (let i = 1; i <= 205; i++) {
    // Commits 4 and 5 fork from 3. Their merge lands on the final row of page one.
    const branch = i === 4 ? 'topic' : 'main'
    records.push(`commit refs/heads/${branch}\nmark :${i}\n`)
    records.push(`committer Example <author@example.invalid> ${1_700_000_000 + i} +0000\n`)
    records.push(data(`변경 ${i}`))
    if (i > 1) {
      records.push(`from :${i === 5 ? 3 : i - 1}\n`)
    }
    if (i === 6) {
      records.push('merge :4\n')
    }
    records.push('M 100644 inline 문서/파일.txt\n', data(`내용 ${i}\n`))
    if (i >= 204) {
      const context = ('x'.repeat(699) + '\n').repeat(1024)
      records.push('M 100644 inline context.txt\n', data(`${context}end ${i}\n`))
      if (i === 204) {
        records.push('M 100644 inline draft.txt\n', data('unchanged\n'))
      } else {
        records.push('R draft.txt final.txt\n')
      }
    }
    records.push('\n')
  }
  return records.join('') + 'done\n'
}

async function candidate(directory, env) {
  const source = pathToFileURL(await realpath(checkout)).href
  const pin = `git = "${source}", rev = "${revision}", default-features = false`
  const manifest = `[package]
name = "ghostygit-compat"
version = "0.1.0"
edition = "2024"
publish = false

[workspace]

[[bin]]
name = "history"
path = "history.rs"

[lib]
path = "row.rs"

[dependencies]
rustgit_client = { package = "ghostygit", ${pin} }

[target.'cfg(target_arch = "wasm32")'.dependencies]
ghostygit-history-view = { ${pin} }
gpui = { version = "=0.3.0", default-features = false }
`
  await writeFile(join(directory, 'Cargo.toml'), manifest)
  for (const file of ['history.rs', 'row.rs']) {
    await copyFile(join(here, file), join(directory, file))
  }
  const path = ['--manifest-path', join(directory, 'Cargo.toml')]
  run('cargo', ['generate-lockfile', ...path], here, env)
  run(
    'cargo',
    ['check', '--locked', '--lib', '--target', 'wasm32-unknown-unknown', ...path],
    here,
    env
  )
}

const stage = await mkdtemp(join(tmpdir(), 'ghostygit-compat-'))
try {
  const fixture = join(stage, 'fixture')
  const env = Object.fromEntries(Object.entries(process.env).filter(([key]) => !/^GIT_/i.test(key)))
  env.GIT_CONFIG_NOSYSTEM = '1'
  env.GIT_CONFIG_GLOBAL = join(stage, 'empty.config')
  env.GIT_TERMINAL_PROMPT = '0'
  env.HISTORY_FIXTURE = fixture
  await writeFile(env.GIT_CONFIG_GLOBAL, '')
  await mkdir(fixture)
  run('git', ['init', '--quiet', '--template=', '.'], fixture, env)
  run('git', ['symbolic-ref', 'HEAD', 'refs/heads/main'], fixture, env)
  run('git', ['fast-import', '--quiet', '--date-format=raw'], fixture, env, history())
  if (checkout) {
    await candidate(stage, env)
  }
  const manifest = join(checkout ? stage : here, 'Cargo.toml')
  run('cargo', ['run', '--locked', '--bin', 'history', '--manifest-path', manifest], here, env)
} finally {
  await rm(stage, { recursive: true, force: true })
}
