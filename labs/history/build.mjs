import { execFileSync } from 'node:child_process'
import { installFonts } from '../../scripts/fonts.mjs'
import { access, cp, mkdir, mkdtemp, readFile, rename, rm, stat } from 'node:fs/promises'
import { join, resolve } from 'node:path'

const root = import.meta.dirname
const dist = join(root, 'dist')
const target = resolve(root, process.env.CARGO_TARGET_DIR || 'target')
const triple = 'wasm32-unknown-unknown'

function run(program, args) {
  execFileSync(program, args, { cwd: root, stdio: 'inherit', windowsHide: true })
}

const cli = execFileSync('wasm-bindgen', ['--version'], {
  encoding: 'utf8',
  windowsHide: true
}).trim()
if (cli !== 'wasm-bindgen 0.2.130') {
  throw new Error('Use wasm-bindgen-cli 0.2.130')
}
run('cargo', ['build', '--lib', '--release', '--locked', '--target', triple])
await mkdir(dist, { recursive: true })
const stage = await mkdtemp(join(dist, '.stage-'))
try {
  await cp(join(root, 'plugin'), stage, { recursive: true })
  // Orca chooses the document API by its entry path. The two surfaces share one implementation.
  await cp(join(stage, 'editor.html'), join(stage, 'panel.html'))
  await installFonts(stage, target)
  run('wasm-bindgen', [
    '--target',
    'web',
    '--no-typescript',
    '--remove-name-section',
    '--remove-producers-section',
    '--out-name',
    'history',
    '--out-dir',
    stage,
    join(target, triple, 'release', 'gpui_wasm_poc.wasm')
  ])
  const wasm = join(stage, 'history_bg.wasm')
  if (process.argv.includes('--optimize')) {
    const optimized = join(stage, 'optimized.wasm')
    run('wasm-opt', ['-Oz', wasm, '-o', optimized])
    await rename(optimized, wasm)
  }
  const size = (await stat(wasm)).size
  if (size > 16 * 1024 * 1024) {
    throw new Error('Orca limits Wasm files to 16 MiB')
  }
  if (!WebAssembly.validate(await readFile(wasm))) {
    throw new Error('Invalid WebAssembly module')
  }
  await access(join(stage, 'boot.js'))
  const output = join(dist, 'gpui-history-lab')
  const backup = `${stage}-previous`
  try {
    await rename(output, backup)
  } catch (error) {
    if (error.code !== 'ENOENT') {
      throw error
    }
  }
  try {
    await rename(stage, output)
  } catch (error) {
    await rename(backup, output).catch(() => {})
    throw error
  }
  await rm(backup, { recursive: true, force: true })
  console.log(`${output} (${size} bytes of Wasm)`)
} finally {
  await rm(stage, { recursive: true, force: true })
}
