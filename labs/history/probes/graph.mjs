import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const [checkout, output] = process.argv.slice(2)
if (!checkout) {
  throw new Error('Pass the path to a GhostyGit checkout at 0a8628f')
}
const sources = {
  'graph.rs': '7f55a44a00fcdce9cabc54286c380547b57aaa191faf2b25389d60c46607094e',
  'references.rs': '0eef11547069e040dc6ce9e680f60387630f046b85c0555847e18f05d5adff60'
}
const stage = await mkdtemp(join(tmpdir(), 'gpui-graph-'))
try {
  for (const [name, sha] of Object.entries(sources)) {
    const source = (await readFile(resolve(checkout, 'src', name), 'utf8')).replaceAll('\r\n', '\n')
    assert.equal(createHash('sha256').update(source).digest('hex'), sha, `Unexpected ${name}`)
    await writeFile(join(stage, name), source)
  }
  const file = join(stage, 'probe.wasm')
  execFileSync(
    'rustc',
    [
      '--edition=2024',
      '--crate-type=cdylib',
      '--target=wasm32-unknown-unknown',
      '-Copt-level=s',
      '-Cstrip=symbols',
      '-o',
      file,
      'probes/graph.rs'
    ],
    {
      cwd: fileURLToPath(new URL('../', import.meta.url)),
      stdio: 'inherit',
      windowsHide: true,
      env: { ...process.env, GRAPH_INPUT: stage }
    }
  )
  const bytes = await readFile(file)
  const module = await WebAssembly.compile(bytes)
  assert.deepEqual(WebAssembly.Module.imports(module), [])
  const instance = () => new WebAssembly.Instance(module).exports
  const { compare } = instance()
  const total = 100000
  for (const page of [200, 127]) {
    const mismatch = compare(total, page, false)
    console.log({ total, page, firstMismatch: mismatch || null })
    assert.equal(mismatch, 0)
  }
  const resetMismatch = compare(400, 200, true)
  assert.equal(resetMismatch, 201)
  const { stream, memory } = instance()
  const merges = stream(total, 200)
  assert.equal(merges, 18750)
  console.log({
    resetMismatch,
    merges,
    wasmBytes: bytes.length,
    streamLinearBytes: memory.buffer.byteLength
  })
  if (output) {
    await writeFile(output, bytes, { flag: 'wx' })
  }
} finally {
  await rm(stage, { recursive: true, force: true })
}
