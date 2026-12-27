import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { access, cp, mkdir, mkdtemp, readFile, rename, rm, stat, writeFile } from 'node:fs/promises'
import { join, resolve } from 'node:path'

const root = import.meta.dirname
const dist = join(root, 'dist')
const target = resolve(root, process.env.CARGO_TARGET_DIR || 'target')
const triple = 'wasm32-unknown-unknown'
const revision = 'd07fbc10040381664adb11ca590ba9402ee1914c'
const fonts = {
  'fonts/Geist/ttf/Geist-Regular.ttf':
    '85a1c6b18a6b0a06dfe9fd4f6d6a5d4979f74ec861eaef4bc7868b5492b8a117',
  'fonts/Geist/ttf/Geist-SemiBold.ttf':
    'b9f52322d6d20a7ff1e7fe1310ff12ec851aebb83d24f8b4f1d4149298f489b2',
  'fonts/GeistMono/ttf/GeistMono-Regular.ttf':
    '5a0de4b3d54ab272f76a1d8c84b7fb24c67bbec6591d5300e61c7bc10094b6c8',
  'OFL.txt': '021caa749f89fecd7c2e40a50499de29e84d2bc19251659b47d499c2fbfffc17'
}

async function getFont(file, hash, folder) {
  const name = file.split('/').at(-1)
  const cached = join(target, 'typefaces', name)
  let bytes
  try {
    bytes = await readFile(cached)
  } catch (error) {
    if (error.code !== 'ENOENT') {
      throw error
    }
    const url = `https://raw.githubusercontent.com/vercel/geist-font/${revision}/${file}`
    const response = await fetch(url, { signal: AbortSignal.timeout(30000) })
    if (!response.ok) {
      throw new Error(`Could not fetch ${file} (${response.status})`)
    }
    bytes = Buffer.from(await response.arrayBuffer())
  }
  if (createHash('sha256').update(bytes).digest('hex') !== hash) {
    throw new Error(`Invalid ${name}`)
  }
  await writeFile(cached, bytes)
  await writeFile(join(folder, name), bytes)
}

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
await mkdir(join(target, 'typefaces'), { recursive: true })
await mkdir(dist, { recursive: true })
const stage = await mkdtemp(join(dist, '.stage-'))
try {
  await cp(join(root, 'plugin'), stage, { recursive: true })
  // Orca chooses the document API by its entry path. The two surfaces share one implementation.
  await cp(join(stage, 'editor.html'), join(stage, 'panel.html'))
  for (const [file, hash] of Object.entries(fonts)) {
    await getFont(file, hash, stage)
  }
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
