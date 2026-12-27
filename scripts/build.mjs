import { execFileSync } from 'node:child_process'
import {
  chmod,
  copyFile,
  cp,
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  rename,
  rm,
  stat
} from 'node:fs/promises'
import { homedir } from 'node:os'
import { join, resolve } from 'node:path'
import { installFonts } from './fonts.mjs'

const root = resolve(import.meta.dirname, '..')
const out = join(root, 'dist')
const target = resolve(root, process.env.CARGO_TARGET_DIR || 'target')
const cargo = resolve(root, process.env.CARGO_HOME || join(homedir(), '.cargo'))
const triple = 'wasm32-unknown-unknown'
const exe = process.platform === 'win32' ? '.exe' : ''
const run = (program, args, env = process.env) =>
  execFileSync(program, args, { cwd: root, env, stdio: 'inherit', windowsHide: true })
const flags =
  process.env.CARGO_ENCODED_RUSTFLAGS ?? process.env.RUSTFLAGS?.trim().split(/\s+/).join('\x1f')
const env = {
  ...process.env,
  CARGO_TARGET_DIR: target,
  CARGO_ENCODED_RUSTFLAGS: [
    flags,
    '--remap-path-prefix=' + join(cargo, 'registry/src') + '=registry',
    '--remap-path-prefix=' + join(cargo, 'git/checkouts') + '=git',
    '--remap-path-prefix=' + root + '=source'
  ]
    .filter(Boolean)
    .join('\x1f')
}
const cli = execFileSync('wasm-bindgen', ['--version'], {
  encoding: 'utf8',
  windowsHide: true
}).trim()
if (cli !== 'wasm-bindgen 0.2.130') throw Error('Use wasm-bindgen-cli 0.2.130')
run('cargo', ['build', '--locked', '--release', '-p', 'ghostygit-reader'], env)
run('cargo', ['build', '--locked', '--release', '-p', 'ghostygit-panel', '--target', triple], env)

await mkdir(out, { recursive: true })
const stage = await mkdtemp(join(out, '.build-'))
const destination = join(out, 'ghostygit')
try {
  const frame = join(stage, 'frame')
  await cp(join(root, 'plugin'), stage, { recursive: true })
  await installFonts(frame, target)
  await copyFile(join(root, 'labs/history/plugin/GPUI-APACHE.txt'), join(stage, 'GPUI-APACHE.txt'))
  await mkdir(join(stage, 'bin'))
  const name = 'reader-' + process.platform + '-' + process.arch + exe
  const helper = join(stage, 'bin', name)
  await copyFile(join(target, 'release', 'ghostygit-reader' + exe), helper)
  if (!exe) await chmod(helper, 0o755)
  run('wasm-bindgen', [
    '--target',
    'web',
    '--no-typescript',
    '--remove-name-section',
    '--remove-producers-section',
    '--out-name',
    'history',
    '--out-dir',
    frame,
    join(target, triple, 'release/ghostygit_panel.wasm')
  ])
  const wasm = await readFile(join(frame, 'history_bg.wasm'))
  if (wasm.length > 16 * 1024 * 1024 || !WebAssembly.validate(wasm))
    throw Error('Wasm is invalid or exceeds 16 MiB')
  const entries = await readdir(stage, { recursive: true })
  let bytes = 0
  for (const path of entries) {
    const info = await stat(join(stage, path))
    if (info.isFile()) bytes += info.size
  }
  if (entries.length > 2000 || bytes > 50 * 1024 * 1024) throw Error('Orca package budget exceeded')
  const previous = stage + '-old'
  try {
    await rename(destination, previous)
  } catch (e) {
    if (e.code !== 'ENOENT') throw e
  }
  try {
    await rename(stage, destination)
  } catch (error) {
    await rename(previous, destination).catch(() => {})
    throw error
  }
  await rm(previous, { recursive: true, force: true })
  console.log(destination, { name, bytes, wasm: wasm.length, entries: entries.length })
} finally {
  await rm(stage, { recursive: true, force: true })
}
