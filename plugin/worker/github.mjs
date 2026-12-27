import { execFile } from 'node:child_process'
import { constants } from 'node:fs'
import { access } from 'node:fs/promises'
import { dirname, join } from 'node:path'

const query = `query GhostyGitCommit($owner: String!, $name: String!, $oid: GitObjectID!) {
  viewer { login }
  repository(owner: $owner, name: $name) {
    nameWithOwner
    object(oid: $oid) {
      ... on Commit {
        oid
        statusCheckRollup { state }
        associatedPullRequests(first: 3, orderBy: {field: UPDATED_AT, direction: DESC}) {
          pageInfo { hasNextPage }
          nodes { number title state isDraft repository { nameWithOwner } }
        }
      }
    }
  }
}`
const windows = process.platform === 'win32'
const locations = windows
  ? ['C:\\Program Files\\GitHub CLI\\gh.exe']
  : ['/usr/bin/gh', '/opt/homebrew/bin/gh', '/usr/local/bin/gh']
const slug = /^[a-zA-Z0-9-]{1,39}\/[a-zA-Z0-9_.-]{1,100}$/
const checks = new Set(['SUCCESS', 'PENDING', 'EXPECTED', 'FAILURE', 'ERROR'])

function environment() {
  const env = {
    PATH: windows ? join(process.env.SYSTEMROOT || 'C:\\Windows', 'System32') : '/usr/bin:/bin',
    GH_PROMPT_DISABLED: '1',
    GH_NO_UPDATE_NOTIFIER: '1',
    GH_NO_EXTENSION_UPDATE_NOTIFIER: '1',
    GIT_TERMINAL_PROMPT: '0',
    NO_COLOR: '1',
    LC_ALL: 'C'
  }
  for (const key of [
    'HOME',
    'USERPROFILE',
    'APPDATA',
    'LOCALAPPDATA',
    'SYSTEMROOT',
    'WINDIR',
    'USER',
    'LOGNAME',
    'USERNAME',
    'TMPDIR',
    'TMP',
    'TEMP',
    'XDG_RUNTIME_DIR',
    'DBUS_SESSION_BUS_ADDRESS',
    'SSL_CERT_FILE',
    'SSL_CERT_DIR',
    'ORCA_BACKGROUND_LAUNCH'
  ]) {
    if (process.env[key]) env[key] = process.env[key]
  }
  return env
}

function validSlug(value) {
  return typeof value === 'string' && slug.test(value) && !value.endsWith('.')
}

function normalizePull(pull) {
  const repository = pull?.repository?.nameWithOwner
  if (
    !validSlug(repository) ||
    !Number.isInteger(pull.number) ||
    pull.number <= 0 ||
    pull.number > 0x7fffffff ||
    typeof pull.title !== 'string' ||
    !['OPEN', 'MERGED', 'CLOSED'].includes(pull.state)
  )
    return null
  return {
    repository,
    number: pull.number,
    state: pull.state === 'OPEN' && pull.isDraft ? 'DRAFT' : pull.state,
    title: Array.from(
      pull.title.replace(/[\u0000-\u001f\u007f-\u009f\u202a-\u202e\u2066-\u2069]/gu, ' ')
    )
      .slice(0, 250)
      .join('')
  }
}

export function snapshot(response, target) {
  const repo = response?.data?.repository
  const login = response?.data?.viewer?.login
  if (response?.errors?.length || !repo?.object) return { state: 'not_found' }
  const commit = repo.object
  const state = commit.statusCheckRollup?.state ?? null
  const related = commit.associatedPullRequests
  if (
    !validSlug(repo.nameWithOwner) ||
    repo.nameWithOwner.toLowerCase() !== target.repository.toLowerCase() ||
    commit.oid !== target.oid ||
    typeof login !== 'string' ||
    !/^[a-zA-Z0-9_-]{1,100}$/.test(login) ||
    (state !== null && !checks.has(state)) ||
    !Array.isArray(related?.nodes) ||
    related.nodes.length > 3 ||
    typeof related.pageInfo?.hasNextPage !== 'boolean'
  )
    return { state: 'unavailable' }
  const pulls = related.nodes.map(normalizePull)
  if (pulls.includes(null)) return { state: 'unavailable' }
  return { state: 'ready', login, checks: state, pulls, more: related.pageInfo.hasNextPage }
}

function failure(error, stderr) {
  if (error.killed) return 'timeout'
  if (error.code === 4 || /gh auth login|HTTP 401|bad credentials/i.test(stderr))
    return 'signed_out'
  if (/rate limit|HTTP 429/i.test(stderr)) return 'limited'
  if (/could not resolve|not found|HTTP 404|not accessible/i.test(stderr)) return 'not_found'
  return 'unavailable'
}

export async function lookup(target, signal) {
  if (
    !validSlug(target.repository) ||
    typeof target.oid !== 'string' ||
    !/^[a-f0-9]{40}$/.test(target.oid)
  )
    return { state: 'unavailable' }
  for (const executable of locations) {
    try {
      await access(executable, constants.X_OK)
    } catch {
      continue
    }
    signal.throwIfAborted()
    const [owner, name] = target.repository.split('/')
    const input = JSON.stringify({ query, variables: { owner, name, oid: target.oid } })
    const args = ['api', 'graphql', '--hostname', 'github.com', '--method', 'POST', '--input', '-']
    return new Promise((resolve) => {
      const child = execFile(
        executable,
        args,
        {
          cwd: dirname(executable),
          env: environment(),
          timeout: 8_000,
          maxBuffer: 64 * 1024,
          signal,
          killSignal: 'SIGKILL',
          windowsHide: true
        },
        (error, stdout, stderr) => {
          if (error) return resolve({ state: failure(error, stderr) })
          try {
            resolve(snapshot(JSON.parse(stdout), target))
          } catch {
            resolve({ state: 'unavailable' })
          }
        }
      )
      // The CLI can exit before consuming stdin when no account is configured.
      child.stdin?.on('error', () => {})
      child.stdin?.end(input)
    })
  }
  return { state: 'missing' }
}
