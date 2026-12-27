import { execFileSync } from 'node:child_process'
import { createHistory } from './fixture.mjs'
import { copyFile, mkdtemp, realpath, rm, writeFile } from 'node:fs/promises'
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
  await createHistory(fixture, env)
  if (checkout) {
    await candidate(stage, env)
  }
  const manifest = join(checkout ? stage : here, 'Cargo.toml')
  run('cargo', ['run', '--locked', '--bin', 'history', '--manifest-path', manifest], here, env)
} finally {
  await rm(stage, { recursive: true, force: true })
}
