import { connect } from './bridge.js'
import init, { launch } from './history.js'

const notice = document.getElementById('notice')
const host = window.orca
const styles = getComputedStyle(document.documentElement)
const surface = document.createElement('canvas')
surface.width = surface.height = 1
const sampler = surface.getContext('2d', { willReadFrequently: true })

function color(token, fallback) {
  sampler.clearRect(0, 0, 1, 1)
  sampler.fillStyle = fallback
  sampler.fillStyle = styles.getPropertyValue('--orca-' + token).trim() || fallback
  sampler.fillRect(0, 0, 1, 1)
  const pixel = sampler.getImageData(0, 0, 1, 1).data
  return '#' + Array.from(pixel, (value) => value.toString(16).padStart(2, '0')).join('')
}

function palette() {
  const dark = document.documentElement.classList.contains('dark')
  const token = (key, light, night) => color(key, dark ? night : light)
  return {
    bg: token('background', '#fff', '#0a0a0a'),
    fg: token('foreground', '#0a0a0a', '#f0f0f0'),
    muted: token('muted-foreground', '#696969', '#acacac'),
    subtle: token('muted', '#f5f5f5', '#262626'),
    active: token('accent', '#f5f5f5', '#404040'),
    active_fg: token('accent-foreground', '#171717', '#f0f0f0'),
    primary: token('primary', '#171717', '#e5e5e5'),
    on_primary: token('primary-foreground', '#fafafa', '#171717'),
    border: token('border', '#e5e5e5', 'rgb(255 255 255 / 7%)'),
    added: token('diff-added', '#587c0c', '#81b88b'),
    removed: token('diff-removed', '#ad0707', '#c74e39')
  }
}

async function font(name) {
  const response = await fetch(new URL(name + '.ttf', import.meta.url))
  if (!response.ok) throw Error()
  return new Uint8Array(await response.arrayBuffer())
}

function fail() {
  notice.hidden = false
  notice.textContent =
    'GhostyGit could not start. Check the plugin build and WebGPU or WebGL2 support.'
}

async function start() {
  if (!host?.host?.has('workspace.readContext') || !host.plugin?.request) {
    notice.textContent = 'Open this panel in a supported Orca Desktop workspace.'
    return
  }
  const graphics = new MutationObserver(() => {
    if (document.querySelector('body > p')) fail()
  })
  graphics.observe(document.body, { childList: true })
  const [regular, bold, mono] = await Promise.all([
    font('Geist-Regular'),
    font('Geist-SemiBold'),
    font('GeistMono-Regular'),
    init({ module_or_path: new URL('./history_bg.wasm', import.meta.url) })
  ])
  let send
  launch(
    regular,
    bold,
    mono,
    palette(),
    (msg) => send(msg),
    (update) => {
      graphics.disconnect()
      notice.hidden = true
      send = connect(host, update)
      host.on('theme', () => update('theme', palette()))
    },
    fail
  )
}
start().catch(fail)
