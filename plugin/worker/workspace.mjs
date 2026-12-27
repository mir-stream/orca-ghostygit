import { realpath, stat } from 'node:fs/promises'
import { isAbsolute } from 'node:path'

export class Failure extends Error {
  constructor(code) {
    super(code)
    this.code = code
  }
}

export function check(condition, code = 'invalid') {
  if (!condition) throw new Failure(code)
}

function only(items, id) {
  const matches = items.filter((item) => item.id === id)
  check(matches.length === 1, 'changed')
  return matches[0]
}

function local(path) {
  if (typeof path !== 'string' || !isAbsolute(path) || /[\0\r\n]/.test(path)) return false
  if (/^[\\/]{2}/.test(path)) return false
  return process.platform !== 'win32' || /^[a-z]:[\\/]/i.test(path)
}

export function selectRoot(expected, workspaces, projects) {
  check(/^identity:wt2:local:[^:/\\\s]+$/.test(expected), 'unsupported')
  check(workspaces.truncated === false && projects.truncated === false, 'unsupported')
  const row = only(workspaces.workspaces, expected)
  check(row.kind === 'worktree' && row.hostId === 'local' && row.projectId, 'unsupported')
  const project = only(projects.projects, row.projectId)
  check(project.kind === 'git' && project.hostId === 'local', 'unsupported')
  check(local(row.path) && local(project.path), 'unsupported')
  return { path: row.path, project: project.id, projectPath: project.path, name: project.name }
}

export async function describeWorkspace(host, expected, signal) {
  check(
    ['workspace.readContext', 'workspace.list', 'project.list'].every((name) => host.has(name)),
    'unsupported'
  )
  const context = () => host.call('workspace.readContext', {}, { signal })
  check((await context())?.workspaceId === expected, 'changed')
  const [workspaces, projects] = await Promise.all([
    host.call('workspace.list', {}, { signal }),
    host.call('project.list', {}, { signal })
  ])
  const selected = selectRoot(expected, workspaces, projects)
  check((await context())?.workspaceId === expected, 'changed')
  return selected
}

export async function resolveWorkspace(host, expected, signal, previous) {
  const { path, project, projectPath } = await describeWorkspace(host, expected, signal)
  const root = await realpath(path)
  check(local(root), 'unsupported')
  const dir = await stat(root, { bigint: true })
  check(dir.isDirectory(), 'changed')
  const identity = JSON.stringify([
    project,
    projectPath,
    path,
    root,
    String(dir.dev),
    String(dir.ino)
  ])
  check(!previous || previous.identity === identity, 'changed')
  check(
    (await host.call('workspace.readContext', {}, { signal }))?.workspaceId === expected,
    'changed'
  )
  return { root, identity }
}
