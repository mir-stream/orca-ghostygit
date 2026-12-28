import { randomUUID } from 'node:crypto'
import { lstat, realpath, stat } from 'node:fs/promises'
import { isAbsolute, join } from 'node:path'
import { isDeepStrictEqual } from 'node:util'

export class Failure extends Error {
  constructor(code) {
    super(code)
    this.code = code
  }
}

export function check(condition, code = 'invalid') {
  if (!condition) throw new Failure(code)
}

const localIdentity = /^identity:wt2:local:[^:/\\\s]+$/

function unique(rows) {
  const result = new Map()
  for (const row of rows) result.set(row.id, result.has(row.id) ? null : row)
  return result
}

function local(path) {
  if (typeof path !== 'string' || !isAbsolute(path) || /[\0\r\n]/.test(path)) return false
  if (/^[\\/]{2}/.test(path)) return false
  return process.platform !== 'win32' || /^[a-z]:[\\/]/i.test(path)
}

function catalog(workspaces, projects) {
  check(workspaces.truncated === false && projects.truncated === false, 'unsupported')
  return { rows: unique(workspaces.workspaces), projects: unique(projects.projects) }
}

function gitRoot(row, project, focusedFolder) {
  if (
    !row ||
    row.hostId !== 'local' ||
    !row.projectId ||
    !project ||
    project.hostId !== 'local' ||
    !local(row.path) ||
    !local(project.path)
  )
    return
  const folder =
    row.kind === 'folder' &&
    project.kind === 'folder' &&
    row.id === focusedFolder &&
    row.path === project.path
  if (!folder && (row.kind !== 'worktree' || project.kind !== 'git')) return
  // Older rows use a path-bearing ID, which only the worker can see.
  if (!localIdentity.test(row.id) && row.id !== row.projectId + '::' + row.path) return
  return {
    id: row.id,
    folder,
    path: row.path,
    project: project.id,
    projectPath: project.path,
    name: project.name,
    workspace: row.name,
    branch: row.branch ?? ''
  }
}

export function selectRoot(expected, workspaces, projects, choice) {
  check(choice || localIdentity.test(expected), 'unsupported')
  const data = catalog(workspaces, projects)
  const row = data.rows.get(choice?.id ?? expected)
  check(row, 'changed')
  check(row.projectId && data.projects.has(row.projectId), 'unsupported')
  const project = data.projects.get(row.projectId)
  check(project, 'changed')
  const target = gitRoot(row, project, choice ? expected : null)
  check(target, 'unsupported')
  if (choice) check(isDeepStrictEqual(target, choice), 'changed')
  return target
}

async function focus(host, signal) {
  const context = await host.call('workspace.readContext', {}, { signal })
  if (context == null) return null
  check(typeof context.workspaceId === 'string' && context.workspaceId.length > 0, 'unsupported')
  return context.workspaceId
}

async function readCatalog(host, expected, signal) {
  check(
    ['workspace.readContext', 'workspace.list', 'project.list'].every((name) => host.has(name)),
    'unsupported'
  )
  check((await focus(host, signal)) === expected, 'changed')
  const result = await Promise.all([
    host.call('workspace.list', {}, { signal }),
    host.call('project.list', {}, { signal })
  ])
  check((await focus(host, signal)) === expected, 'changed')
  return result
}

async function matchFocus(host, frameId, signal) {
  const expected = await focus(host, signal)
  const visible = expected?.startsWith('identity:') || expected?.startsWith('folder:')
  check(frameId === (visible ? expected : ''), 'changed')
  return expected
}

export async function describeWorkspace(host, frameId, signal) {
  const expected = await matchFocus(host, frameId, signal)
  const [workspaces, projects] = await readCatalog(host, expected, signal)
  const row = catalog(workspaces, projects).rows.get(expected)
  if (row?.hostId && row.hostId !== 'local') return { reason: 'remote' }
  if (row?.kind === 'folder') return { reason: 'folder' }
  check(frameId, 'unsupported')
  return selectRoot(expected, workspaces, projects)
}

function display(text) {
  return (text ?? '')
    .replace(/[\u0000-\u001f\u007f-\u009f\u202a-\u202e\u2066-\u2069]/gu, '�')
    .replace(/[\ufe0e\ufe0f]/gu, '')
    .trim()
}

export async function repositories(host, frameId, signal) {
  const expected = await matchFocus(host, frameId, signal)
  const { rows, projects } = catalog(...(await readCatalog(host, expected, signal)))
  const choices = new Map()
  const labels = new Map()
  for (const row of rows.values()) {
    const target = gitRoot(row, projects.get(row?.projectId), expected)
    if (!target) continue
    if (target.folder) {
      const marker = await lstat(join(target.path, '.git')).catch(() => null)
      if (!marker?.isFile() && !marker?.isDirectory()) continue
    }
    const project = display(target.name)
    const workspace = display(target.workspace)
    const branch = display(target.branch)
    const name =
      project && workspace && workspace !== branch && workspace !== project
        ? project + ' / ' + workspace
        : project || workspace
    if (!name) continue
    const label = JSON.stringify([name, branch])
    labels.set(label, labels.has(label) ? null : { target, name, branch })
  }
  const options = []
  for (const item of labels.values()) {
    if (!item) continue
    const id = 'pick:' + randomUUID()
    choices.set(id, item.target)
    options.push({ id, name: item.name, branch: item.branch, folder: item.target.folder })
  }
  options.sort((a, b) => a.name.localeCompare(b.name) || a.branch.localeCompare(b.branch))
  check(Buffer.byteLength(JSON.stringify(options)) <= 480 * 1024, 'too_large')
  check((await focus(host, signal)) === expected, 'changed')
  return { expected, choices, options, ambiguous: labels.size !== options.length }
}

export async function resolveWorkspace(host, expected, signal, previous, choice) {
  const [workspaces, projects] = await readCatalog(host, expected, signal)
  const { path, project, projectPath } = selectRoot(expected, workspaces, projects, choice)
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
  check((await focus(host, signal)) === expected, 'changed')
  return { root, identity }
}
