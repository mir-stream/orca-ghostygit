import { execFileSync } from 'node:child_process'
import { mkdtemp, realpath } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { createHistory } from '../labs/compat/fixture.mjs'

const dir = await realpath(await mkdtemp(join(tmpdir(), 'ghostygit-sample-')))
const root = join(dir, 'atlas')
const env = Object.fromEntries(Object.entries(process.env).filter(([key]) => !/^GIT_/i.test(key)))
env.GIT_CONFIG_NOSYSTEM = '1'
env.GIT_CONFIG_GLOBAL = join(dir, 'empty.config')
env.GIT_TERMINAL_PROMPT = '0'
await createHistory(root, env)
for (const args of [
  ['read-tree', 'HEAD'],
  ['checkout-index', '--all']
]) {
  execFileSync('git', args, { cwd: root, env, windowsHide: true })
}
console.log(root)
