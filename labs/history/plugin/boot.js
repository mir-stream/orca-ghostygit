const notice = document.getElementById('notice')
const host = window.orca
const started = performance.now()
let render
let sample
let failed = false

// GPUI reports adapter failure before its application callback gets a window.
const graphics = new MutationObserver(() => {
  const error = document.querySelector('body > p')
  if (error) {
    fail(
      error.textContent,
      'WebGPU and WebGL2 are unavailable. Enable hardware acceleration, then reopen History Lab.'
    )
    error.remove()
  }
})

function message(text) {
  notice.textContent = text
  notice.hidden = !text
}

// CSS colors can be rgb(), oklch() or color-mix(). GPUI expects sRGB.
function palette() {
  const root = document.documentElement
  const dark =
    root.classList.contains('dark') ||
    (!root.classList.contains('light') && matchMedia('(prefers-color-scheme: dark)').matches)
  const styles = getComputedStyle(root)
  const canvas = document.createElement('canvas')
  canvas.width = canvas.height = 1
  const ctx = canvas.getContext('2d', { willReadFrequently: true })
  const color = (name, lightValue, darkValue) => {
    const fallback = dark ? darkValue : lightValue
    ctx.clearRect(0, 0, 1, 1)
    ctx.fillStyle = fallback
    ctx.fillStyle = styles.getPropertyValue(`--orca-${name}`).trim() || fallback
    ctx.fillRect(0, 0, 1, 1)
    const rgba = ctx.getImageData(0, 0, 1, 1).data
    const hex = Array.from(rgba, (value) => value.toString(16).padStart(2, '0')).join('')
    return `#${hex}`
  }
  // Fallbacks follow Orca main.css. The public token set omits chart and diff colors.
  return {
    dark,
    bg: color('background', '#fff', '#0a0a0a'),
    fg: color('foreground', '#0a0a0a', '#f0f0f0'),
    muted: color('muted-foreground', '#696969', '#acacac'),
    subtle: color('muted', '#f5f5f5', '#262626'),
    active: color('accent', '#f5f5f5', '#404040'),
    active_fg: color('accent-foreground', '#171717', '#f0f0f0'),
    border: color('border', '#e5e5e5', 'rgb(255 255 255 / 7%)'),
    primary: color('primary', '#171717', '#e5e5e5'),
    on_primary: color('primary-foreground', '#fafafa', '#171717'),
    added: color('diff-added', '#587c0c', '#81b88b'),
    removed: color('diff-removed', '#ad0707', '#c74e39'),
    lanes: [
      color('chart-3', 'oklch(54.6% 0.245 262.881)', 'oklch(70.7% 0.165 254.624)'),
      color('chart-2', 'oklch(62.3% 0.214 259.815)', 'oklch(62.3% 0.214 259.815)'),
      color('chart-5', 'oklch(42.4% 0.199 265.638)', 'oklch(80.9% 0.105 251.813)')
    ]
  }
}

function refresh() {
  if (render && sample && !failed) {
    render(sample, palette())
    message('')
  }
}

function readSample(text) {
  sample = null
  let data
  try {
    if (typeof text === 'string' && text.length < 4096) {
      data = JSON.parse(text)
    }
  } catch {
    // An unfinished edit in Source can temporarily be invalid.
  }
  if (
    data?.format !== 'gpui-history-demo/1' ||
    typeof data.repository !== 'string' ||
    !data.repository.trim() ||
    data.repository.length > 60 ||
    !Number.isInteger(data.rows) ||
    data.rows < 1 ||
    data.rows > 100000
  ) {
    message(
      'Invalid .gpui-log sample. Switch to Source and check the format, repository name and row count (1–100,000).'
    )
    return
  }
  sample = { repository: data.repository.trim(), rows: data.rows }
  refresh()
}

async function local(file) {
  const response = await fetch(new URL(file, import.meta.url))
  if (!response.ok) {
    throw new Error(`${file} returned ${response.status}`)
  }
  return response
}

async function boot() {
  message('Opening history…')
  graphics.observe(document.body, { childList: true })
  if (host?.document) {
    host.document.onDidChange((doc) => readSample(doc.content.text))
  } else {
    readSample(await (await local('atlas.gpui-log')).text())
  }
  host?.on('theme', refresh)
  if (!host) {
    matchMedia('(prefers-color-scheme: dark)').addEventListener('change', refresh)
  }
  const { default: init, launch } = await import('./history.js')
  const [regular, bold, mono] = await Promise.all(
    ['Geist-Regular.ttf', 'Geist-SemiBold.ttf', 'GeistMono-Regular.ttf'].map(
      async (file) => new Uint8Array(await (await local(file)).arrayBuffer())
    )
  )
  const wasm = await init({ module_or_path: new URL('./history_bg.wasm', import.meta.url) })
  launch(
    regular,
    bold,
    mono,
    palette(),
    (update) => {
      graphics.disconnect()
      render = update
      refresh()
      document.documentElement.dataset.readyMs = String(Math.round(performance.now() - started))
      document.documentElement.dataset.initialLinearBytes = String(wasm.memory.buffer.byteLength)
    },
    fail
  )
}

function fail(reason, hint) {
  graphics.disconnect()
  failed = true
  console.error('GPUI History Lab', reason)
  message(hint || 'Could not start History Lab. Rebuild the plugin and reopen it in Orca Desktop.')
}

boot().catch(fail)
