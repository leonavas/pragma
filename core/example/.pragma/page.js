import { H, K, D, S as SCOPE, render, update, useTables, get, fill, ctx, missing, DEV } from './dom.js'
import { reactive, readers, create, rollback, S } from './state.js'
import { MAIN, coerce, isPlain, matchPattern, readonlyViews } from './base.js'

export { K }

const installed = new WeakSet()
export function install(use = []) {
  for (const f of use) if (!installed.has(f)) installed.add(f), f(K)
}

const once = f => {
  let p
  return () => (p ??= f().catch(e => { p = null; throw e }))
}
const quiet = load => () => load().catch(() => {})
const later = (load, names) => Object.fromEntries(names.map(k => [k, (...a) => load().then(m => m[k](...a))]))

let loaded
const C = Symbol(), O = Symbol(), mounted = new Set(), comps = {}, types = new Set(), shared = {}, dirty = new Set()
const router = once(() => import('./router.js').then(m => (m.startRouter(K), m)))
const overlays = once(() => import('./overlay.js').then(m => (m.initOverlays(), (K.overlay = m), schedule(), m)))
const actions = once(() => import('./action.js'))
const swaps = once(() => import('./swap.js').then(m => (m.init(K), m)))
const { navigate, redirect } = later(router, ['navigate', 'redirect'])
const { open, close, confirm } = later(overlays, ['open', 'close', 'confirm'])

const queue = []
let real = null
const logs = once(() => import('./log.js').then(m => (m.initClientLog(location.hostname, queue), (real = m.log))))
const log = { flush: () => real?.flush() }
for (const l of ['debug', 'info', 'warn', 'error']) log[l] = (msg, attrs) => (real ? real[l](msg, attrs) : (queue.push([l, msg, attrs]), quiet(logs)(), undefined))

const { build = '', update: mode = 'popup' } = document.documentElement.dataset
let newest = null, busy = 0, firing = null, updating = false
const noop = () => {}
const failed = e => /dynamically imported module|importing a module script failed/i.test(e?.message ?? '')
const stale = b => {
  if (!b || b === build || b === newest) return
  newest = b
  if (cur) cur.page.stale = true
  quiet(swaps)().then(m => m?.watch(K))
}
const recover = (it, force) => {
  if (it?.log) rollback(it.log)
  return swaps().then(m => m.reload(K, it, force), () => (location.reload(), true))
}
const rescue = (e, it, again) => {
  if (!build || !navigator.onLine || !failed(e)) throw e
  return swaps().then(m => m.rescue(K, e, it, again), () => (location.reload(), new Promise(noop)))
}
const cssLost = el => build && navigator.onLine && swaps().then(m => m.cssLost(K, el), noop)
// Called by the build around every app import() (js.rs wrap_dynamic_imports).
self.__pragmaImport = f => {
  const it = firing
  return f().catch(e => rescue(e, it, f))
}
const loadActions = it => actions().catch(e => rescue(e, it, actions))

let cur, queued, whole, mounts = [], layout = null, slicing = 0

Object.setPrototypeOf(K, {
  install, enter, leave, log, stale, recover, navigate, redirect, schedule, build, cssLost,
  skew: () => recover(null),
  set layout(v) { layout = v },
  busy: () => busy,
  addBusy: d => { busy += d },
  refresh: () => K.net?.refreshLayout(),
  refused: (it, tries) => swaps().then(m => m.refused(K, it, tries), () => recover(it).then(() => new Promise(noop))),
  closeOverlays: () => K.overlay?.closeAll() ?? 0,
  popOverlay: () => K.overlay?.handlePopState() ?? false,
  get loaded() { return loaded },
  get next() { return newest },
  get cur() { return cur },
  shared, mounted, mode,
  jump: (url, pop, replace) => swaps().then(m => m.save(K, null, url), noop).then(() => (pop ? location.reload() : location[replace ? 'replace' : 'assign'](url))),
  update() {
    updating = true
    if (cur) cur.page.update = true
  },
})

export function schedule(t, k) {
  if (t === undefined) whole = 1
  else {
    const set = readers(t, k)
    if (!set) return
    for (const r of set) (r.el ?? r[0]).isConnected ? dirty.add(r) : set.delete(r)
    if (!dirty.size) return
  }
  if (!queued) queued = 1, queueMicrotask(flush)
}
S.n = schedule

const now = () => performance.now()
const SLICE_MS = 12

function flush() {
  queued = 0
  if (!cur) return
  ctx.end = now() + SLICE_MS
  if (whole) {
    whole = 0
    dirty.clear()
    render(document.body, { __proto__: null, shared, layout: reactive(layout), params: cur.params, query: cur.query, page: cur.page })
  } else {
    const rs = [...dirty]
    dirty.clear()
    update(rs)
  }
  runMounts()
  H.flushed()
  next()
}
H.reveal = owner => {
  if (owner) dirty.add(owner)
  else whole = 1
  flush()
}

function runMounts() {
  let ran = false
  while (mounts.length) {
    if (ran && now() > ctx.end) return
    const o = mounts.shift()
    if (!mounted.has(o)) continue
    ran = true
    try { off(o, o.mount?.(o.el)) } catch (e) { reportError(e) }
  }
}

const task = self.scheduler?.postTask ? fn => scheduler.postTask(fn, { priority: 'background' }) : fn => setTimeout(fn)
function next() {
  if ((K.slices?.pending() || mounts.length) && !slicing) slicing = 1, task(slice)
}
function slice() {
  slicing = 0
  if (!cur) return
  ctx.end = now() + SLICE_MS
  runMounts()
  if (K.slices?.pending() && now() <= ctx.end) {
    K.slices.resume()
    runMounts()
  }
  next()
}

function off(o, f) {
  if (typeof f?.then !== 'function') return void (o.off = f)
  f.then(f => {
    if (typeof f !== 'function') return
    if (mounted.has(o)) o.off = f
    else try { f() } catch (e) { reportError(e) }
  }, reportError)
}

// Read a form now: the handler can reset it before the request starts.
const fields = v => (v instanceof HTMLFormElement ? new FormData(v) : v)
// Read `firing` now: the generator body runs only after the handler has returned.
const stream = (name, input, options) => streaming(firing, name, fields(input), options)
async function* streaming(it, name, input, options) {
  yield* (await loadActions(it)).runStream(K, it, name, input, options)
}
const call = (name, input, options) => {
  const it = firing
  input = fields(input)
  return loadActions(it).then(m => m.run(K, it, name, input, options))
}

const services = {
  shared, log, navigate, open, close, confirm, stream,
  get frame() { return K.frame },
  get data() { return reactive(cur?.data) },
  get layout() { return reactive(layout) },
  get params() { return cur?.params },
  get query() { return cur?.query },
  get page() { return cur?.page },
  call,
  reload: () => recover(null, true),
}

const readonly = globalThis.__pragmaDev && readonlyViews(isPlain, name => `pragma: "${name}" is a prop: props are read-only, also inside; copy what you change into a let (\`let rows = ${name}.map(row => ({ ...row }))\`)`)

function instance(el, factory, w) {
  const target = {}, o = { el, w, target, scope: reactive(target) }
  const prop = (name, d) => {
    const k = name.toLowerCase()
    Object.defineProperty(target, name, {
      enumerable: true,
      get: () => {
        const v = coerce(o.w && Object.hasOwn(o.w, k) ? o.w[k] : el[D]?.p?.[k], d)
        return globalThis.__pragmaDev ? readonly(v, name) : v
      },
    })
  }
  const a = create(target, () => factory?.(o.scope, { __proto__: services, prop })) ?? {}
  K.adopt?.(target, el)
  for (const k in a) if (k !== 'mount') target[k] = a[k]
  o.mount = a.mount
  mounted.add(o)
  mounts.push(o)
  return (el[C] = o)
}

function store(name, [factory, keys]) {
  const target = {}, scope = reactive(target)
  const a = create(target, () => factory?.(scope, services)) ?? {}
  for (const k in a) target[k] = a[k]
  if (keys?.length) K.persist ? K.persist(target, name, keys) : DEV && missing('persist', 'persist')
  K.adopt?.(target, null, name)
  return scope
}

function unmount(o) {
  mounted.delete(o)
  try { o.off?.() } catch (e) { reportError(e) }
}

H.on = t => types.has(t) || (types.add(t), document.addEventListener(t, onEvent, true))
H.remove = n => { for (const o of mounted) if (n.contains(o.el)) unmount(o) }
H.enter = (el, s, d, w = null) => {
  if (d.x === 2) return { __proto__: s, data: reactive(cur.data), state: cur.o.scope, [O]: cur.o }
  const f = comps[d.c]
  if (!f) return s
  const o = el[C] ?? instance(el, f, w)
  o.w = w
  return { __proto__: s, state: o.scope, [O]: o }
}

function onEvent(e) {
  if (e.type === 'input') H.input(e)
  for (let el = e.target; el?.nodeType === 1; el = el.parentElement) {
    const h = el[D]?.e?.[e.type]
    if (h) return fire(el, h, e)
  }
}

function fire(el, [p, args], e) {
  const s = el[SCOPE], o = s?.[O] ?? cur.o
  let fn, self
  if (p.length === 1) fn = o.target[p[0]]
  else self = s && get(s, p.slice(0, -1)), (fn = self?.[p.at(-1)])
  if (typeof fn !== 'function') {
    if (globalThis.__pragmaDev) throw new Error(`pragma: @${e.type}="${p.join('.')}" needs a function, but it holds ${fn === null ? 'null' : typeof fn}: use a function or a const holding one (\`const saveLater = debounce(save, 300)\`)`)
    return
  }
  if (e.type === 'submit') e.preventDefault()
  const u = S.u, f = firing, it = (firing = { e, el, log: (S.u = []) })
  let r
  try { r = fn.apply(self, args.map(a => (a === 0 ? e : a === 1 ? el : Array.isArray(a) ? s && get(s, a) : a.v))) } finally {
    S.u = u
    firing = f
  }
  if (build && typeof r?.then === 'function') r.then(null, x => (failed(x) ? swaps().then(m => m.failedImport(K, x, it), () => Promise.reject(x)) : Promise.reject(x)))
}

export function leave() {
  K.cssBlocks = null
  K.cssMiss = false
  if (cur) for (const o of mounted) if (cur.o.el.contains(o.el)) unmount(o)
}

export function enter(R, url, doc, pending) {
  R.applyBlockCss?.(K, schedule)
  useTables(R, !cur)
  Object.assign(comps, R.comps)
  for (const n in R.stores) shared[n] ??= store(n, R.stores[n])
  if (R.overlays) quiet(overlays)()
  if (R.actions) idle(quiet(actions))
  const p = (cur = { route: R, url, params: matchPattern(R.pattern, url.pathname) ?? {}, query: Object.fromEntries(url.searchParams), page: reactive({ loading: false, error: null, stale: Boolean(newest), update: updating }) })
  const done = R.loader ? K.net.loadData(p, doc, pending) : Promise.resolve()
  if (R.title) done.then(() => { if (cur === p) try { document.title = fill({ data: p.data, params: p.params, query: p.query }, R.title) } catch {} }, noop)
  p.o = instance(document.querySelector(MAIN), R.page, null)
  whole = 1
  flush()
  return done
}

let booted = 0
const idle = self.requestIdleCallback ?? setTimeout

let snap = null
try {
  const s = build && JSON.parse(sessionStorage.getItem('pragma:swap'))
  if (s) sessionStorage.removeItem('pragma:swap')
  if (s?.v === 1 && s.url === location.pathname + location.search && Date.now() - s.at < 6e5) snap = s
} catch {}

export function start(R, applyBlockCss) {
  if (applyBlockCss) R.applyBlockCss = applyBlockCss
  install(R.use)
  if (booted) return
  booted = 1
  if (build) self.__pragmaBooted = 1
  if (!snap) return boot(R)
  swaps().then(m => {
    const after = m.restore(K, snap)
    boot(R)
    loaded.then(after)
  }, () => boot(R))
}

function boot(R) {
  const url = new URL(location.href), net = K.net
  const pending = R.loader && !R.ssr ? self.__pd ?? net.fetchData(url) : undefined
  const layoutDone = R.layout ? net.loadLayout(R.ssr ? null : self.__pl ?? net.fetchLayout(url), document) : null
  self.__pd = self.__pl = null
  loaded = Promise.all([enter(R, url, document, pending), layoutDone]).catch(() => {})
  idle(() => {
    // Loaded in idle so swap.js is in memory before a deploy removes its chunk.
    if (build) quiet(swaps)()
    quiet(logs)()
    quiet(router)()
  })
}
