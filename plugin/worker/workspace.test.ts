import assert from 'node:assert/strict'
import { test } from 'node:test'
import { resolve } from 'node:path'
import { selectRoot } from './workspace.mjs'

test('an incomplete or ambiguous projection never selects a Git root', () => {
  const id = 'identity:wt2:local:example'
  const path = resolve('project')
  const project = { id: 'project', hostId: 'local', kind: 'git', path }
  const row = { id, kind: 'worktree', hostId: 'local', projectId: project.id, path }
  const workspaces = { truncated: false, workspaces: [row] }
  const projects = { truncated: false, projects: [project] }
  assert.equal(selectRoot(id, workspaces, projects).path, path)
  assert.throws(() => selectRoot(id, { ...workspaces, truncated: true }, projects))
  assert.throws(() => selectRoot(id, workspaces, { ...projects, truncated: true }))
  assert.throws(() =>
    selectRoot(
      id,
      { ...workspaces, workspaces: [row, { ...row, path: resolve('other') }] },
      projects
    )
  )
  assert.throws(() =>
    selectRoot(id, workspaces, { ...projects, projects: [{ ...project, hostId: 'remote' }] })
  )
})
