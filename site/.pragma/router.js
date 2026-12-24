import { traceHeaders, checkBuild } from './trace.js'
import { MANIFEST, matchRoute, pageUrl, sortRoutes } from './contract.js'

const d = document, loc = location, hist = history, A = 'a[href]', AC = 'aria-current'
const qa = (s, r = d) => r.querySelectorAll(s)
const pages = new Map(), seen = new Set(), noop = () => {}
let manifest, io, seq = 0, hops = 0, navP, active

const nav = () => (navP ??= import('./nav.js').catch(e => { navP = null; throw e }))
const where = u => u.pathname + u.search
const newKey = () => Math.random().toString(36).slice(2)
const hard = (url, pop, replace) => (pop ? loc.reload() : loc[replace ? 'replace' : 'assign'](url))

function entry(url) {
  manifest ??= fetch(MANIFEST, { headers: traceHeaders() })
    .then(r => r.json())
    .then(sortRoutes)
    .catch(e => { manifest = null; throw e })
  return manifest.then(table => matchRoute(table, url.pathname)?.route)
}

// The assets binding redirects a raw /a/[id].html to /a/%5Bid%5D: compare decoded paths.
const pagePath = u => decodeURI(new URL(u, loc.href).pathname).replace(/(\/index)?\.html$/, '').replace(/\/$/, '')

function html(u, anyStatus) {
  return fetch(u, { headers: traceHeaders() }).then(checkBuild).then(r => {
    if (r.redirected && pagePath(r.url) !== pagePath(u)) return Promise.reject({ moved: r.url })
    return r.ok || anyStatus ? r.text() : Promise.reject(new Error(`HTTP ${r.status}`))
  })
}

function text(u) {
  let p = pages.get(u)
  if (!p) pages.set(u, (p = html(u))), p.catch(() => pages.delete(u))
  return p
}

const link = el => {
  const a = el?.closest?.(A)
  return a && !a.target && !a.hasAttribute('download') && !a.hasAttribute('data-reload') && a.origin === loc.origin ? a : null
}

let preloaded
function preload(m) {
  preloaded ??= new Set([...qa('link[rel=modulepreload]')].map(el => el.href))
  const href = new URL(m, loc.href).href
  if (preloaded.has(href)) return
  preloaded.add(href)
  d.head.append(Object.assign(d.createElement('link'), { rel: 'modulepreload', href }))
}

async function prefetch(href, warm) {
  if (S.page.next) return
  const url = new URL(href), w = where(url)
  if (seen.has(w) || w === S.here) return
  seen.add(w)
  const e = await entry(url).catch(noop)
  if (!e?.entry) return
  if (warm) nav().catch(noop)
  if (!e.ssr) text(pageUrl(e.html)).catch(noop)
  for (const m of e.modules ?? []) preload(m)
}

function markOne(a) {
  if (!link(a)) return
  if (a.pathname === active && !a.search && !a.hash) a.setAttribute(AC, 'page')
  else if (a.getAttribute(AC) === 'page') a.removeAttribute(AC)
}

function mark(path = loc.pathname) {
  active = path
  for (const a of qa(A)) markOne(a)
}

const watch = el => { const a = link(el); if (a) io.observe(a) }
const idle = self.requestIdleCallback ?? setTimeout
let added = new Set(), scanning = 0

function scan() {
  scanning = 0
  const roots = added
  added = new Set()
  const covered = n => {
    for (let p = n.parentElement; p; p = p.parentElement) if (roots.has(p)) return true
  }
  for (const n of roots) {
    if (!n.isConnected || covered(n)) continue
    if (n.localName === 'a') watch(n)
    for (const a of qa(A, n)) watch(a)
  }
}

function watchAdded(records) {
  for (const r of records) {
    for (const n of r.type === 'attributes' ? [r.target] : r.addedNodes) {
      if (n.nodeType !== 1) continue
      if (n.localName === 'a') markOne(n)
      for (const a of qa(A, n)) markOne(a)
      if (io) added.add(n)
    }
  }
  if (added.size && !scanning) scanning = 1, idle(scan)
}

function observe() {
  if (navigator.connection?.saveData) return
  idle(() => {
    io?.disconnect()
    io = new IntersectionObserver(es => {
      for (const x of es) if (x.isIntersecting) io.unobserve(x.target), prefetch(x.target.href)
    })
    for (const a of qa(A)) watch(a)
  })
}

const S = { entry, html, text, preload, mark, observe, where, hard, newKey, pageUrl, redirect }

function run(url, pop, replace) {
  const n = ++seq
  if (S.page.next) return S.page.jump(url, pop, replace)
  return nav().then(m => m.go(S, url, pop, replace, n, () => seq), () => hard(url, pop, replace))
}

export function navigate(to, { replace = false } = {}) {
  hops = 0
  return redirect(to, replace)
}

export function redirect(to, replace = false) {
  const url = new URL(to, loc.href)
  if (url.origin === loc.origin && ++hops <= 20) return run(url, false, replace)
  hard(url, false, replace)
}

export function startRouter(pageApi) {
  S.page = pageApi
  hist.scrollRestoration = 'manual'
  S.key = hist.state?.k ?? newKey()
  hist.replaceState({ ...hist.state, k: S.key }, '')
  S.here = where(loc)
  mark()
  new MutationObserver(watchAdded).observe(d.body, { childList: true, subtree: true, attributes: true, attributeFilter: ['href'] })

  addEventListener('click', ev => {
    const a = link(ev.target)
    if (!a || ev.defaultPrevented || ev.button || ev.metaKey || ev.ctrlKey || ev.shiftKey || ev.altKey) return
    if (a.hash && where(a) === S.here) return
    ev.preventDefault()
    mark(a.pathname)
    navigate(a.href)
  })
  addEventListener('popstate', () => {
    if (!S.page.popOverlay() && where(loc) !== S.here) run(new URL(loc.href), true)
  })
  const hover = ev => { const a = link(ev.target); if (a) prefetch(a.href, 1) }
  d.addEventListener('pointerenter', hover, true)
  d.addEventListener('focusin', hover)
  const loaded = new Promise(r => (d.readyState === 'complete' ? r() : addEventListener('load', r, { once: true })))
  Promise.all([loaded, S.page.loaded]).then(observe)
}
