const methods = {
  page: 'history.page',
  files: 'commit.files',
  diff: 'commit.diff',
  github: 'commit.github'
}

export function connect(orca, update) {
  let session
  let current
  let observation = 0

  function stop(cancel = false) {
    const old = session
    session = undefined
    if (!old) return
    old.controller.abort()
    if (old.token) {
      const message = { v: 1, generation: old.generation, id: ++old.id, session: old.token }
      orca.plugin
        .request(cancel ? 'history.cancel' : 'history.close', message, { timeoutMs: 2000 })
        .catch(() => {})
    }
  }

  function show(target) {
    const clean = (text) =>
      text.replace(/[\u0000-\u001f\u007f-\u009f\u202a-\u202e\u2066-\u2069]/gu, '�')
    const { id, name, project, branch, supported, checking } = target
    const label =
      project && name && name !== branch && name !== project
        ? project + ' / ' + name
        : project || name
    update('workspace', { id, branch: clean(branch), name: clean(label), supported, checking })
  }

  async function identify(target) {
    const generation = crypto.randomUUID()
    try {
      const result = await orca.plugin.request(
        'history.identify',
        { v: 1, generation, id: 1, workspace: target.id },
        { timeoutMs: 10000 }
      )
      if (current !== target) return
      if (result?.generation !== generation || result.id !== 1 || result.v !== 1) throw Error()
      if (typeof result.project === 'string') target.project = result.project
      target.supported = !['changed', 'unsupported'].includes(result.error)
    } catch {
      // Opening always revalidates the identity, even if this optional label request failed.
      target.supported = true
    }
    if (current === target) {
      target.checking = false
      show(target)
    }
  }

  function observe(context) {
    observation++
    const id = context?.workspaceId ?? ''
    const local = /^identity:wt2:local:[^:/\\\s]+$/.test(id)
    const target = {
      id: local ? id : '',
      name: context?.displayName ?? '',
      branch: context?.branch ?? '',
      supported: false,
      checking: local
    }
    if (
      current &&
      current.id === target.id &&
      current.name === target.name &&
      current.branch === target.branch
    )
      return
    if (current?.id !== target.id || current?.branch !== target.branch) stop()
    current = target
    show(target)
    if (local) void identify(target)
  }

  async function verify(state) {
    const context = await orca.host.call(
      'workspace.readContext',
      {},
      { signal: state.controller.signal }
    )
    if (session !== state) return false
    if (
      context?.workspaceId !== state.expected ||
      current?.id !== state.expected ||
      (context.branch ?? '') !== current.branch
    ) {
      observe(context)
      return false
    }
    return true
  }

  async function call(state, name, params) {
    const id = ++state.id
    const data = { v: 1, generation: state.generation, id, ...params }
    const answer = await orca.plugin.request(name, data, {
      signal: state.controller.signal,
      timeoutMs: 25000
    })
    if (state !== session) return
    if (answer?.v !== 1 || answer.generation !== state.generation || answer.id !== id) throw Error()
    if (answer.error) {
      stop(true)
      update('fault', answer.error)
      return
    }
    if (typeof answer.session !== 'string' || (state.token && answer.session !== state.token))
      throw Error()
    return answer
  }

  async function watch(state) {
    try {
      while (state === session) {
        const result = await call(state, 'history.watch', { session: state.token })
        if (!result || session !== state) return
        if (result.ended) {
          if (result.ended === 'expired' || result.ended === 'changed') {
            stop()
            update('fault', result.ended)
          }
          return
        }
      }
    } catch {
      if (session === state) {
        stop(true)
        update('fault', 'unavailable')
      }
    }
  }

  async function dispatch(action) {
    let state = session
    try {
      if (action.op === 'close' || action.op === 'cancel') {
        stop(action.op === 'cancel')
        return
      }
      if (action.op === 'pull') {
        if (
          state?.token &&
          typeof action.repository === 'string' &&
          /^[a-zA-Z0-9-]{1,39}\/[a-zA-Z0-9_.-]{1,100}$/.test(action.repository) &&
          !action.repository.endsWith('.') &&
          Number.isSafeInteger(action.number) &&
          action.number > 0
        ) {
          await orca.shell
            .openExternal(`https://github.com/${action.repository}/pull/${action.number}`)
            .catch(() => {})
        }
        return
      }
      if (action.op === 'open') {
        stop()
        if (!current?.supported || current.id !== action.workspace) {
          update('fault', 'changed')
          return
        }
        state = session = {
          id: 0,
          expected: action.workspace,
          generation: crypto.randomUUID(),
          controller: new AbortController()
        }
        if (!(await verify(state))) return
        const opened = await call(state, 'history.open', { workspace: state.expected })
        if (!opened || state !== session) return
        state.token = opened.session
        void watch(state)
        action = { op: 'page', cursor: 0 }
      }
      if (!state?.token || !Object.hasOwn(methods, action.op)) throw Error()
      if (!(await verify(state))) return
      const { op, ...params } = action
      const response = await call(state, methods[op], { session: state.token, ...params })
      if (!response || !(await verify(state)) || state !== session) return
      if (
        typeof response.body !== 'string' ||
        new TextEncoder().encode(response.body).length > 480 * 1024
      )
        throw Error()
      update('reply', response.body)
    } catch (error) {
      if (session === state) {
        stop(true)
        update('fault', error?.code === 'timeout' ? 'timeout' : 'unavailable')
      }
    }
  }

  orca.on('workspace.changed', ({ context }) => observe(context))
  addEventListener('pagehide', () => stop(), { once: true })
  const initial = observation
  orca.host
    .call('workspace.readContext', {})
    .then((context) => {
      if (observation === initial) observe(context)
    })
    .catch(() => {
      if (observation === initial) observe(null)
    })
  return (serialized) => {
    const action = JSON.parse(serialized)
    queueMicrotask(() => dispatch(action))
  }
}
