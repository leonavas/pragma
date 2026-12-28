import { newTrace, build, fetchData } from './trace.js'
import { MAIN } from './base.js'

const d = document, hist = history, ROUTE_CSS = 'data-pragma-route-css', P = 'data-pragma-pending'
const CSS_LINKS = `link[rel=stylesheet],[data-pragma-shared-css],[${ROUTE_CSS}]`
const q = (s, r = d) => r.querySelector(s), qa = (s, r = d) => r.querySelectorAll(s)
const positions = new Map(), noop = () => {}
let active = null

const own = el => (el.localName === 'meta' ? el.name !== 'viewport' && !el.hasAttribute('charset') && el.httpEquiv.toLowerCase() !== 'content-security-policy' : el.localName === 'link' && el.rel !== 'stylesheet' && el.rel !== 'modulepreload' && !el.hasAttribute(ROUTE_CSS))

function syncHead(doc) {
  d.title = doc.title
  const h = d.head, old = [...h.children].filter(own), next = [...doc.head.children].filter(own)
  if (old.length === next.length && old.every((el, i) => el.isEqualNode(next[i]))) return
  const at = q(CSS_LINKS, h)
  for (const el of old) el.remove()
  for (const el of next) h.insertBefore(d.importNode(el, true), at)
}

function stageRouteCss(doc) {
  const head = d.head, staged = [], blocking = []
  let after = [...qa(CSS_LINKS, head)].at(-1)
  for (const source of qa(`[${ROUTE_CSS}]`, doc.head)) {
    const el = d.importNode(source, true)
    el.setAttribute(P, '')
    el.media = 'not all'
    if (el.localName === 'link') {
      el.rel = 'stylesheet'
      if (el.hasAttribute('data-pragma-blocks')) el.onload = el.onerror = e => { el.dataset.pragmaCssStatus = e.type }
      else blocking.push(new Promise((r, j) => { el.onload = r; el.onerror = () => j(Error(`stylesheet failed to load: ${el.href}`)) }))
    }
    after ? after.after(el) : head.append(el)
    after = el
    staged.push(el)
  }
  const ready = Promise.all(blocking)
  ready.catch(noop)
  return [
    ready,
    () => staged.forEach(el => el.remove()),
    () => {
      for (const el of qa(`[${ROUTE_CSS}]:not([${P}])`, head)) el.remove()
      for (const el of staged) el.removeAttribute(P), el.media = 'all'
    },
  ]
}

// view-transition-name makes <main> a backdrop root (an inner backdrop-filter stops blurring):
// set it only while a transition runs; only the newest transition removes it.
function transition(swap) {
  const r = d.documentElement
  r.setAttribute('data-view-transition', '')
  const vt = (active = d.startViewTransition(swap))
  vt.finished.finally(() => active === vt && ((active = null), r.removeAttribute('data-view-transition')))
  return vt.updateCallbackDone
}

export async function go(S, url, pop, replace, n, seq) {
  const { page } = S, t0 = performance.now()
  newTrace()
  const skewed = b => (b && build && b !== build && page.stale(b), page.next)
  let e, doc, route, pending, css, moved
  const jump = () => (css?.[1](), n === seq() && page.jump(url, pop, replace))
  if (page.next) return jump()
  try {
    e = await S.entry(url)
    if (skewed(e?.build)) return jump()
    if (e?.entry) {
      pending = e.loader && !e.ssr ? fetchData(url) : undefined
      pending?.catch(noop)
      for (const m of e.modules ?? []) S.preload(m)
      const R = import(e.entry)
      R.catch(noop)
      doc = new DOMParser().parseFromString(await (e.ssr ? S.html(url, true) : S.text(S.pageUrl(e.html))), 'text/html')
      if (skewed(doc.documentElement.dataset.build)) return jump()
      css = stageRouteCss(doc)
      route = (await R).default
      page.install(route.use)
      await css[0]
      if (page.next) return jump()
    } else e = null
  } catch (err) {
    if (err.moved) moved = err.moved
    else {
      if (!page.next) page.log.error('navigation failed', { 'url.path': url.pathname, 'error.message': err.message })
      return jump()
    }
    e = null
  }
  if (n !== seq() || !e) {
    css?.[1]()
    if (n !== seq()) return
    return moved ? S.redirect(moved, pop || replace) : S.hard(url, pop, replace)
  }

  positions.set(S.key, scrollY)
  const stacked = page.closeOverlays()
  if (pop) S.key = hist.state?.k
  else hist[stacked || replace ? 'replaceState' : 'pushState']({ k: (S.key = S.newKey()) }, '', url)
  S.here = S.where(url)

  const swap = () => {
    if (n !== seq()) return css?.[1]()
    page.leave()
    const main = q(MAIN), next = q(MAIN, doc)
    main.replaceChildren(...next.childNodes)
    main.dataset.page = next.dataset.page
    syncHead(doc)
    css[2]()
    const done = page.enter(route, url, doc, pending), y = pop ? positions.get(S.key) ?? 0 : 0
    if (!pop && url.hash) d.getElementById(decodeURIComponent(url.hash.slice(1)))?.scrollIntoView()
    else scrollTo(0, y)
    if (y) done.then(() => n === seq() && scrollTo(0, y))
    if (!main.hasAttribute('tabindex')) main.tabIndex = -1
    main.focus({ preventScroll: true })
    S.mark()
  }
  if (!pop && d.startViewTransition && !matchMedia('(prefers-reduced-motion: reduce)').matches) await transition(swap)
  else swap()
  page.log.info('navigation', { 'url.path': url.pathname, 'pragma.route': route.pattern, 'pragma.navigation': pop ? 'pop' : replace ? 'replace' : 'push', duration_ms: Math.round(performance.now() - t0) })
  S.observe()
}
