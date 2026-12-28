import { randomUUID } from 'node:crypto'
import { lookup } from './github.mjs'
import { programs, startReader } from './reader.mjs'
import { check, Failure, describeWorkspace, repositories, resolveWorkspace } from './workspace.mjs'

const methods = new Map([
  ['history.identify', ['workspace']],
  ['history.repositories', ['workspace']],
  ['history.open', ['workspace']],
  ['history.watch', ['session']],
  ['history.page', ['session', 'cursor']],
  ['commit.files', ['session', 'commit', 'cursor']],
  ['commit.github', ['session', 'commit']],
  ['commit.diff', ['session', 'commit', 'file', 'cursor']],
  ['history.close', ['session']],
  ['history.cancel', ['session']]
])
const sessions = new Map()
const menus = new Map()
const uuid = (value) =>
  typeof value === 'string' &&
  /^[a-f0-9]{8}-[a-f0-9]{4}-4[a-f0-9]{3}-[89ab][a-f0-9]{3}-[a-f0-9]{12}$/.test(value)
const index = (value) => Number.isSafeInteger(value) && value >= 0 && value <= 1_000_000

function validate(name, data, panel) {
  check(
    panel?.surface === 'panel' &&
      panel.contributionId === 'history' &&
      typeof panel.id === 'string' &&
      panel.id.length > 0
  )
  check(data?.v === 1 && uuid(data.generation) && index(data.id))
  const keys = methods.get(name)
  check(Object.keys(data).length === keys.length + 3)
  for (const key of keys) {
    check(Object.hasOwn(data, key))
    if (key === 'workspace')
      check(typeof data.workspace === 'string' && data.workspace.length <= 4096)
    else if (key === 'session') check(uuid(data.session))
    else check(index(data[key]))
  }
}

function dispose(state, code = 'cancelled') {
  if (!state || sessions.get(state.caller) !== state) return
  sessions.delete(state.caller)
  clearTimeout(state.expiry)
  clearTimeout(state.renewal)
  state.abort.abort(new Failure(code))
  state.reader?.close(code)
}

function expire(state, delay) {
  clearTimeout(state.expiry)
  state.expiry = setTimeout(() => dispose(state, 'expired'), delay)
  state.expiry.unref()
}

// A hidden webview can disappear without pagehide or an immediate abort from Orca.
function watch(state, signal) {
  check(!state.watching)
  clearTimeout(state.renewal)
  state.watching = true
  return new Promise((resolve) => {
    const closed = () => dispose(state)
    const done = () => {
      clearTimeout(timer)
      state.watching = false
      signal.removeEventListener('abort', closed)
      state.abort.signal.removeEventListener('abort', done)
      if (!state.abort.signal.aborted) {
        state.renewal = setTimeout(() => dispose(state, 'expired'), 5_000)
        state.renewal.unref()
      }
      resolve(state.abort.signal.reason?.code ?? null)
    }
    const timer = setTimeout(done, 5_000)
    timer.unref()
    signal.addEventListener('abort', closed, { once: true })
    state.abort.signal.addEventListener('abort', done, { once: true })
    if (signal.aborted) closed()
  })
}

async function handle(host, name, data, { panel, signal }) {
  let state
  let deadline
  let onAbort
  const echo = { v: 1 }
  try {
    validate(name, data, panel)
    echo.generation = data.generation
    echo.id = data.id
    if (name === 'history.identify') {
      const target = await describeWorkspace(host, data.workspace, signal)
      return target.reason ? { ...echo, reason: target.reason } : { ...echo, project: target.name }
    }
    if (name === 'history.repositories') {
      const { expected, choices, options, ambiguous } = await repositories(
        host,
        data.workspace,
        signal
      )
      signal.throwIfAborted()
      menus.delete(panel.id)
      if (menus.size >= 8) menus.delete(menus.keys().next().value)
      menus.set(panel.id, { expected, choices })
      return { ...echo, options, ambiguous }
    }
    const existing = sessions.get(panel.id)
    const opening = name === 'history.open'
    if (name === 'history.close' || name === 'history.cancel') {
      if (existing?.token === data.session && existing.generation === data.generation)
        dispose(existing)
      return { ...echo, session: data.session }
    }
    if (opening) {
      const menu = menus.get(panel.id)
      const choice = menu?.choices.get(data.workspace)
      if (data.workspace.startsWith('pick:')) check(choice, 'changed')
      dispose(existing)
      check(sessions.size < 4, 'unavailable')
      state = {
        caller: panel.id,
        generation: data.generation,
        token: randomUUID(),
        expected: choice ? menu.expected : data.workspace,
        choice,
        abort: new AbortController()
      }
      sessions.set(panel.id, state)
    } else {
      check(existing?.token === data.session && existing.generation === data.generation, 'expired')
      if (name === 'history.watch') {
        const ended = await watch(existing, signal)
        return { ...echo, session: data.session, ended }
      }
      check(!existing.busy && data.id > existing.last)
      state = existing
    }
    state.busy = true
    state.last = data.id
    clearTimeout(state.expiry)
    const active = state.abort.signal
    onAbort = () => dispose(state)
    signal.addEventListener('abort', onAbort, { once: true })
    if (signal.aborted) onAbort()
    deadline = setTimeout(() => dispose(state, 'timeout'), 20_000)
    const verify = async () => {
      active.throwIfAborted()
      const root = await resolveWorkspace(host, state.expected, active, state.root, state.choice)
      active.throwIfAborted()
      return root
    }
    if (opening) {
      state.programs = await programs()
      state.root = await verify()
      expire(state, 15_000)
      return { ...echo, session: state.token }
    }
    await verify()
    active.throwIfAborted()
    if (!state.reader) {
      check(name === 'history.page' && data.cursor === 0)
      state.reader = startReader(state.programs, state.root.root)
    }
    const request = { op: name.split('.')[1], cursor: data.cursor }
    if (name !== 'history.page') request.commit = data.commit
    if (name === 'commit.diff') request.file = data.file
    let body = await state.reader.request(request)
    const reply = JSON.parse(body)
    await verify()
    active.throwIfAborted()
    if (reply.kind === 'github_target') {
      check(name === 'commit.github' && reply.commit === data.commit)
      const result = await lookup(reply, active)
      await verify()
      active.throwIfAborted()
      // Recheck refs and origin after the network round trip, before displaying the result.
      const confirmed = JSON.parse(await state.reader.request(request))
      check(
        confirmed.kind === 'github_target' &&
          confirmed.repository === reply.repository &&
          confirmed.oid === reply.oid &&
          confirmed.commit === data.commit,
        'changed'
      )
      await verify()
      active.throwIfAborted()
      body = JSON.stringify({ kind: 'github', commit: data.commit, result })
    }
    if (reply.kind === 'error') dispose(state)
    else expire(state, 5 * 60_000)
    return { ...echo, session: state.token, body }
  } catch (error) {
    const failure = state?.abort.signal.reason ?? error
    dispose(state)
    return { ...echo, error: failure instanceof Failure ? failure.code : 'unavailable' }
  } finally {
    clearTimeout(deadline)
    if (onAbort) signal.removeEventListener('abort', onAbort)
    if (state) state.busy = false
  }
}

export default function activate(orca) {
  orca.events.on('workspace.changed', ({ context }) => {
    const focus = context?.workspaceId ?? null
    for (const [id, menu] of menus) {
      if (menu.expected !== focus) menus.delete(id)
    }
    for (const state of sessions.values()) {
      if (state.expected !== focus) dispose(state, 'changed')
    }
  })
  for (const name of methods.keys()) {
    orca.panels.handle(name, (data, context) => handle(orca.host, name, data, context))
  }
}

export function deactivate() {
  menus.clear()
  for (const state of sessions.values()) dispose(state)
}
