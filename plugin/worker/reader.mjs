import { spawn } from 'node:child_process'
import { constants } from 'node:fs'
import { access, lstat } from 'node:fs/promises'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { check, Failure } from './workspace.mjs'

const windows = process.platform === 'win32'
const limit = 480 * 1024
const binaries = fileURLToPath(new URL('../bin/', import.meta.url))

export async function programs() {
  const name = 'reader-' + process.platform + '-' + process.arch + (windows ? '.exe' : '')
  const executable = join(binaries, name)
  check((await lstat(executable).catch(() => null))?.isFile(), 'unavailable')
  await access(executable, constants.X_OK)
  const candidates = windows
    ? ['C:\\Program Files\\Git\\cmd\\git.exe', 'C:\\Program Files\\Git\\bin\\git.exe']
    : ['/usr/bin/git', '/opt/homebrew/bin/git', '/usr/local/bin/git']
  for (const git of candidates) {
    if (
      await access(git, constants.X_OK).then(
        () => true,
        () => false
      )
    ) {
      return { executable, git }
    }
  }
  throw new Failure('git')
}

function environment(git) {
  const env = {}
  for (const key of [
    'HOME',
    'TMPDIR',
    'TMP',
    'TEMP',
    'TZ',
    'SYSTEMROOT',
    'WINDIR',
    'USERPROFILE',
    'ORCA_BACKGROUND_LAUNCH'
  ]) {
    if (process.env[key]) env[key] = process.env[key]
  }
  const config = [
    ['core.fsmonitor', 'false'],
    ['log.showSignature', 'false'],
    ['show.showSignature', 'false'],
    ['diff.submodule', 'short'],
    ['submodule.recurse', 'false'],
    ['maintenance.auto', 'false'],
    ['gc.auto', '0'],
    ['protocol.allow', 'never'],
    ['core.hooksPath', windows ? 'NUL' : '/dev/null']
  ]
  for (const [index, [key, value]] of config.entries()) {
    env['GIT_CONFIG_KEY_' + index] = key
    env['GIT_CONFIG_VALUE_' + index] = value
  }
  return {
    ...env,
    PATH: windows
      ? dirname(git) + ';' + join(env.SYSTEMROOT || 'C:\\Windows', 'System32')
      : dirname(git) + ':/usr/bin:/bin',
    GIT_CONFIG_COUNT: String(config.length),
    GIT_OPTIONAL_LOCKS: '0',
    GIT_TERMINAL_PROMPT: '0',
    GIT_NO_LAZY_FETCH: '1',
    GIT_ALLOW_PROTOCOL: '',
    GIT_NO_REPLACE_OBJECTS: '1',
    GIT_CONFIG_NOSYSTEM: '1',
    GIT_CONFIG_GLOBAL: windows ? 'NUL' : '/dev/null',
    LC_ALL: 'C',
    LANGUAGE: 'C'
  }
}

function encode(data) {
  const body = Buffer.from(JSON.stringify(data))
  check(body.length <= 64 * 1024, 'too_large')
  const size = Buffer.alloc(4)
  size.writeUInt32BE(body.length)
  return Buffer.concat([size, body])
}

export function startReader({ executable, git }, root) {
  const init = encode({ version: 1, root, git })
  const child = spawn(executable, ['--stdio'], {
    cwd: dirname(executable),
    env: environment(git),
    detached: !windows,
    windowsHide: true,
    stdio: ['pipe', 'pipe', 'ignore']
  })
  let pending
  let input = Buffer.alloc(0)
  let closing = false
  let escalation
  function killTree() {
    if (!child.pid) return
    try {
      if (windows) child.kill('SIGKILL')
      else process.kill(-child.pid, 'SIGKILL')
    } catch (error) {
      if (error.code !== 'ESRCH' && child.exitCode === null) child.kill('SIGKILL')
    }
  }
  function close(code = 'cancelled') {
    if (closing) return
    closing = true
    pending?.reject(new Failure(code))
    pending = null
    if (!child.stdin.destroyed) child.stdin.write(Buffer.alloc(4))
    escalation = setTimeout(killTree, 400)
    escalation.unref()
  }
  child.once('exit', () => {
    clearTimeout(escalation)
    if (!windows) killTree()
  })
  child.once('close', () => {
    close('unavailable')
    clearTimeout(escalation)
  })
  child.once('error', () => close('unavailable'))
  child.stdin.on('error', () => close('unavailable'))
  child.stdout.on('error', () => close('unavailable'))
  child.stdout.on('data', (chunk) => {
    if (closing) return
    if (!pending || input.length + chunk.length > limit + 4) return close('invalid')
    input = Buffer.concat([input, chunk])
    if (input.length < 4) return
    const length = input.readUInt32BE()
    if (length < 2 || length > limit || input.length > length + 4) return close('invalid')
    if (input.length !== length + 4) return
    const body = input.toString('utf8', 4)
    try {
      const message = JSON.parse(body)
      check(['history', 'files', 'diff', 'error'].includes(message?.kind))
      const done = pending
      pending = null
      input = Buffer.alloc(0)
      done.resolve(body)
    } catch {
      close('invalid')
    }
  })
  child.stdin.write(init)
  return {
    pid: child.pid,
    close,
    request(data) {
      check(!pending && !closing, 'expired')
      const request = encode(data)
      return new Promise((resolve, reject) => {
        pending = { resolve, reject }
        child.stdin.write(request)
      })
    }
  }
}
