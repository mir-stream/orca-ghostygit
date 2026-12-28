import { createHash } from 'node:crypto'
import { mkdir, readFile, writeFile } from 'node:fs/promises'
import { join, resolve } from 'node:path'
import { setTimeout as delay } from 'node:timers/promises'

const cache = resolve(
  import.meta.dirname,
  '..',
  process.env.CARGO_TARGET_DIR || 'target',
  'typefaces'
)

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

async function download(file) {
  const url = `https://raw.githubusercontent.com/vercel/geist-font/${revision}/${file}`
  for (let attempt = 0; ; attempt++) {
    if (attempt > 0) await delay(500 * 2 ** (attempt - 1))
    let response
    try {
      response = await fetch(url, { signal: AbortSignal.timeout(30000) })
      if (response.ok) return Buffer.from(await response.arrayBuffer())
    } catch (error) {
      if (attempt < 2) continue
      throw error
    }
    await response.body?.cancel()
    if (attempt === 2 || response.status < 500) {
      throw new Error(`Could not fetch ${file} (${response.status})`)
    }
  }
}

async function getFont(file, hash, folder) {
  const name = file.split('/').at(-1)
  const cached = join(cache, name)
  let bytes
  let downloaded = false
  try {
    bytes = await readFile(cached)
  } catch (error) {
    if (error.code !== 'ENOENT') {
      throw error
    }
    bytes = await download(file)
    downloaded = true
  }
  if (createHash('sha256').update(bytes).digest('hex') !== hash) {
    throw new Error(`Invalid ${name}`)
  }
  if (downloaded) await writeFile(cached, bytes)
  await writeFile(join(folder, name), bytes)
}

export async function installFonts(folder) {
  await mkdir(cache, { recursive: true })
  for (const [file, hash] of Object.entries(fonts)) {
    await getFont(file, hash, folder)
  }
}
