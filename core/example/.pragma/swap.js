import { MAIN, sameKind } from './base.js'
import { D } from './dom.js'

const d = document, loc = location, ss = sessionStorage, esc = CSS.escape, now = Date.now, on = addEventListener
const qsa = (s, r = d) => r.querySelectorAll(s)
const SWAP = 'pragma:swap', GUARD = 'pragma:reloaded'
const SECRET = '[type=password],[autocomplete~=current-password i],[autocomplete~=new-password i],[autocomplete~=one-time-code i]'
const FIELDS = `input:not([type=file],[type=hidden],${SECRET}),textarea,select`
const path = u => u.pathname + u.search

function field(t, k) {
  const o = Object.getOwnPropertyDescriptor(t, k)
  return o && 'value' in o && typeof o.value !== 'function' ? o : null
}

function plain(t) {
  const o = {}
  for (const k in t) {
    const p = field(t, k)
    if (p) o[k] = p.value
  }
  return o
}

function compKey(el) {
  const name = el.dataset.c, scope = el.parentElement?.closest('[data-key]')
  return `${name}@${scope?.dataset.key ?? ''}#${[...qsa(`[data-c="${esc(name)}"]`, scope ?? d)].indexOf(el)}`
}
function elKey(el) {
  if (el.id) return ['#' + esc(el.id), 0]
  const b = el.dataset.b, sel = b ? `[data-b="${esc(b)}"]` : el.localName + (el.name ? `[name="${esc(el.name)}"]` : '')
  return [sel, [...qsa(sel)].indexOf(el)]
}
const find = ([sel, i]) => qsa(sel)[i] ?? null

const checks = el => el.type === 'checkbox' || el.type === 'radio'
const dirty = el =>
  el.localName === 'select' ? [...el.options].some(o => o.selected !== o.defaultSelected)
  : checks(el) ? el.checked !== el.defaultChecked
  : el.value !== el.defaultValue

// With `to` the page is being left (on back, location is already the destination): only stores go along.
export function save(api, it, to) {
  const url = path(new URL(to ?? loc.href, loc.href)), s = { v: 1, url, at: now(), stores: {} }
  for (const n in api.shared) s.stores[n] = plain(api.shared[n])
  const secrets = [...qsa(`input:is(${SECRET})`)].filter(el => el.value).map(el => [String(el[D]?.m?.at(-1)), el.value])
  const cur = api.cur
  if (!to && cur) {
    s.page = plain(cur.o.target)
    s.comps = {}
    for (const o of api.mounted) if (o !== cur.o && o.el.isConnected && o.el.dataset.c) s.comps[compKey(o.el)] = plain(o.target)
    s.fields = []
    for (const el of qsa(FIELDS)) if (dirty(el)) s.fields.push([elKey(el), checks(el) ? el.checked : el.value])
    const f = d.activeElement
    if (f && f !== d.body) s.focus = [elKey(f), f.selectionStart ?? null, f.selectionEnd ?? null]
    s.scroll = [scrollX, scrollY]
    const e = it?.e
    // A replay without the secret would submit an empty password.
    if (e && it.el.isConnected && !secrets.length) s.replay = { el: elKey(it.el), type: e.type, key: e.key, code: e.code, mods: [e.shiftKey, e.ctrlKey, e.altKey, e.metaKey] }
  }
  try { ss.setItem(SWAP, JSON.stringify(s, (k, v) => (typeof v !== 'object' && secrets.some(([key, value]) => k === key && String(v) === value) ? undefined : v))) } catch {}
}

export function reload(api, it, force) {
  const to = api.next
  try {
    const g = JSON.parse(ss.getItem(GUARD))
    if (!force && g && (g.to === to || now() - g.at < 30e3)) return notice(api), false
    ss.setItem(GUARD, JSON.stringify({ to, at: now() }))
  } catch {
    if (!force) return notice(api), false
  }
  save(api, it)
  loc.reload()
  return true
}

export function restore(api, snap) {
  api.adopt = (target, el, store) => {
    const saved = store ? snap.stores?.[store] : el.matches(MAIN) ? snap.page : el.dataset.c ? snap.comps?.[compKey(el)] : null
    if (!saved) return
    for (const k in saved) {
      const p = field(target, k)
      if (p && sameKind(p.value, saved[k])) target[k] = saved[k]
    }
  }
  return () => requestAnimationFrame(() => {
    api.adopt = null
    for (const [k, v] of snap.fields ?? []) {
      const el = find(k)
      if (el) typeof v === 'boolean' ? (el.checked = v) : (el.value = v)
    }
    if (snap.focus) {
      const [k, a, b] = snap.focus, el = find(k)
      el?.focus({ preventScroll: true })
      if (a != null) try { el?.setSelectionRange(a, b) } catch {}
    }
    if (snap.scroll) scrollTo(...snap.scroll)
    const r = snap.replay
    if (!r || now() - snap.at > 90e3) return
    const el = find(r.el)
    if (!el || el.disabled) return
    const [shiftKey, ctrlKey, altKey, metaKey] = r.mods
    if (r.type === 'submit') el.requestSubmit?.()
    else if (r.type === 'click') el.click()
    else if (r.type === 'keydown' || r.type === 'keyup') el.dispatchEvent(new KeyboardEvent(r.type, { key: r.key, code: r.code, shiftKey, ctrlKey, altKey, metaKey, bubbles: true, cancelable: true }))
  })
}

let shown = 0
function notice(api) {
  if (api.mode === 'off' || shown) return
  shown = 1
  api.update()
  dispatchEvent(new CustomEvent('pragma:update', { detail: { build: api.next, reload: () => reload(api, null, true) } }))
  if (api.mode === 'popup') popup(api)
}

const TEXT = {
  pt: ['Nova versão disponível', 'Atualizar', 'Atualizando…', 'Fechar', 'Seu texto continua aqui'],
  es: ['Nueva versión disponible', 'Actualizar', 'Actualizando…', 'Cerrar', 'Tu texto sigue aquí'],
  en: ['A new version is available', 'Reload', 'Reloading…', 'Dismiss', 'Your text stays here'],
}

const CSS_TEXT = '${--o:cubic-bezier(.16,1,.3,1);position:fixed;z-index:2147483647;right:16px;bottom:max(16px,env(safe-area-inset-bottom));max-width:calc(100vw - 32px);box-sizing:border-box;display:flex;align-items:center;gap:10px;padding:6px 6px 6px 14px;border-radius:12px;background:#17171a;color:#f4f4f5;font:500 14px/1.35 system-ui,sans-serif;box-shadow:inset 0 0 0 1px #ffffff1a,0 14px 34px -12px #0008,0 2px 6px #00000029;transition:opacity .24s var(--o),translate .44s var(--o),scale .44s var(--o),filter .44s var(--o)}@starting-style{${opacity:0;translate:0 14px;scale:.97;filter:blur(4px)}}$[data-leaving]{opacity:0;translate:0 8px;scale:.98;transition:.16s cubic-bezier(.4,0,1,1)}$>i,$ b{border-radius:50%}$>i{flex:none;width:8px;height:8px;background:#5eead4}$>span{min-width:0;padding-inline-end:2px;text-wrap:pretty}$ button{all:unset;box-sizing:border-box;cursor:pointer;border-radius:8px;transition:background-color .15s,color .15s,scale .1s}$ button:active{scale:.97}$ button:focus-visible{outline:2px solid #5eead4;outline-offset:2px}$ .pragma-a{display:inline-flex;align-items:center;gap:8px;padding:7px 12px;background:#f4f4f5;color:#17171a;font-weight:600;white-space:nowrap}$ .pragma-a:hover{background:#fff}$ .pragma-a[aria-busy=true]{cursor:progress;background:#f4f4f5d9}$ b{width:12px;height:12px;border:2px solid;border-right-color:#0000;animation:pragma-spin .7s linear infinite}$ .pragma-x{display:grid;place-items:center;width:30px;height:30px;color:#a1a1aa}$ .pragma-x:hover{color:#f4f4f5;background:#ffffff14}$ [hidden]{display:none!important}@keyframes pragma-spin{to{rotate:1turn}}@media(prefers-reduced-motion:reduce){${transition:opacity .2s}@starting-style{${opacity:0;translate:none;scale:none;filter:none}}$[data-leaving]{translate:none;scale:none}$ b{animation-duration:1.6s}}'

function popup(api) {
  const [say, act, busy, dismiss, kept] = TEXT[d.documentElement.lang.slice(0, 2).toLowerCase()] ?? TEXT.en
  d.head.append(Object.assign(d.createElement('style'), { textContent: CSS_TEXT.replaceAll('$', '[data-pragma-update]') }))
  const box = Object.assign(d.createElement('div'), { role: 'region', ariaLabel: say })
  box.dataset.pragmaUpdate = ''
  box.innerHTML = `<i aria-hidden=true></i><span role=status></span><button type=button class=pragma-a>${act}</button><button type=button class=pragma-x aria-label="${dismiss}"><svg width=14 height=14 viewBox="0 0 14 14" aria-hidden=true><path d="M3 3l8 8m0-8-8 8" stroke=currentColor stroke-width=1.75 stroke-linecap=round /></svg></button>`
  const [, text, go, x] = box.children
  const leave = () => {
    box.dataset.leaving = ''
    box.addEventListener('transitionend', () => box.remove(), { once: true })
    setTimeout(() => box.remove(), 300)
  }
  go.onclick = () => {
    go.ariaBusy = 'true'
    go.innerHTML = `<b aria-hidden=true></b>${busy}`
    x.hidden = true
    text.textContent = kept
    reload(api, null, true)
  }
  x.onclick = leave
  box.addEventListener('keydown', e => e.key === 'Escape' && leave())
  d.body.append(box)
  // The live region exists before its text, so screen readers announce it.
  requestAnimationFrame(() => { text.textContent = say })
}

const noop = () => {}
const differs = (api, b) => b && b !== api.build
const latest = () => fetch('/_pragma/build.json', { cache: 'no-store' }).then(r => (r.ok ? r.json() : 0)).then(j => j?.build ?? null, () => null)
const StaleError = () => Object.assign(new Error('pragma: the app was updated; reload to continue'), { name: 'StaleError', code: 'stale' })
const wait = ms => new Promise(r => setTimeout(r, ms))
const PROBES = [0, 1e3, 2e3, 4e3, 8e3, 15e3, 15e3], AGAIN = {}
const lost = e => /dynamically imported module|importing a module script failed/i.test(e?.reason?.message ?? '')
const calm = api => !api.busy() && !d.querySelector('dialog[open]') && ![...qsa('video,audio')].some(m => !m.paused)

async function newer(api, url) {
  for (const ms of PROBES) {
    await wait(ms)
    const b = await latest()
    if (differs(api, b)) return b
    const r = url && (await fetch(url, { method: 'HEAD', cache: 'no-store' }).catch(() => null))
    const h = r?.headers.get('x-pragma-build')
    if (differs(api, h)) return h
    if (r?.ok) return AGAIN
  }
  return null
}

async function restart(api, b, it) {
  api.stale(b)
  if (await api.recover(it)) return new Promise(noop)
  throw StaleError()
}

export async function rescue(api, e, it, again) {
  const b = await newer(api, e?.message?.match(/https?:\/\/\S+?\.js/)?.[0])
  if (b === AGAIN) return again()
  if (!b) throw e
  return restart(api, b, it)
}

// A stylesheet with no fallback left: load it again if it is back, or move to the newer build.
export async function cssLost(api, el) {
  const b = await newer(api, el.href)
  if (b && b !== AGAIN) api.stale(b)
  if (!b || !el.isConnected) return
  if (b === AGAIN) el.href = el.href
  else api.recover(null)
}

export async function refused(api, it, tries) {
  const b = await latest()
  if (differs(api, b)) return restart(api, b, it)
  if (tries >= 3) throw StaleError()
  await wait(1e3 << tries)
}

export async function failedImport(api, x, it) {
  const b = await latest()
  if (!differs(api, b)) throw x
  api.stale(b)
  api.recover(it)
}

let watching = 0, inited = 0, hidden = 0
export function watch(api) {
  if (watching) return
  watching = 1
  const low = e => lost(e) || notice(api)
  on('error', low)
  on('unhandledrejection', low)
}

export function init(api) {
  if (inited || !api.build) return
  inited = 1
  on('unhandledrejection', e => lost(e) && latest().then(b => differs(api, b) && (api.stale(b), api.recover(null))))
  const isHidden = () => d.visibilityState === 'hidden'
  const arm = () => {
    clearTimeout(hidden)
    if (!isHidden()) return
    hidden = setTimeout(async () => {
      api.stale(api.next ?? (await latest()))
      if (api.next && isHidden() && calm(api)) api.recover(null)
    }, 60e3)
  }
  on('visibilitychange', arm)
  if (isHidden()) arm()
}
