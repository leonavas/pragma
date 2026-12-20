import { readBy, forgetReads } from './state.js'
import { lookup } from './base.js'

export const DEV = Boolean(self.__pragmaDev)
export const D = Symbol(), S = Symbol(), L = Symbol(), RD = Symbol(), PART = Symbol()
const REC = Symbol(), MREC = Symbol(), OWN = Symbol(), MK = Symbol(), EN = Symbol(), OPENED = Symbol()
const NONE = {}

export const outer = []
export const ctx = { deep: 0, focus: null, end: Infinity }
export const K = { overlay: null }
export const B = {}

export const fail = m => { throw new Error('pragma: ' + m) }
export const missing = (what, file) => (DEV ? fail(`${what} needs ${file}.js (build bug)`) : undefined)
const no = (t, d, s, last, id) => [t, false, id]

export const H = {
  on() {}, enter: (el, s) => s, remove() {}, reveal() {},
  branch: DEV ? (t, d, s, last, id) => (missing('<if>', 'branch'), [t, false, id]) : no,
  list: DEV ? (t, d, s, last, id) => (missing('<for>', 'list'), [t, false, id]) : no,
  made() {}, drop: n => { H.remove(n); n.remove() }, stay() {}, done() {},
  self: () => (DEV ? missing('data-self', 'self') : undefined), depth() {},
  input() {}, whole() {}, flushed() {},
}

export const T = [null, null]
export function useTables(R, boot) {
  T[1] = R
  if (boot) T[0] = R
}
export function from(k, id) {
  const t = T[id[0] === 'l' ? 0 : 1]?.[k]
  return t && Object.hasOwn(t, id) ? t[id] : undefined
}
export const desc = id => from('b', id) ?? (DEV ? fail(`no descriptor "${id}": the route entry is missing or out of date`) : NONE)

const unknown = path => (DEV ? fail(`unknown path "${path}"`) : undefined)
export const get = (s, p) => lookup(s, p, unknown)
const str = v => (v == null ? '' : String(v))
export function fill(s, t) {
  let o = t[0]
  for (let i = 1; i < t.length; i += 2) o += str(get(s, t[i])) + t[i + 1]
  return o
}
const set = (el, a, v) => el.getAttribute(a) !== v && (v == null ? el.removeAttribute(a) : el.setAttribute(a, v))

function marks(el) {
  let m = el[MK]
  if (!m) {
    m = el[MK] = []
    for (let n = el.firstChild; n; n = n.nextSibling) {
      if (n.nodeType !== 8 || n.data !== '{') continue
      let t = n.nextSibling
      if (t?.nodeType !== 3) n.after((t = document.createTextNode('')))
      m.push(t)
    }
  }
  return m
}

export function bind(el, b, s) {
  const [t, p, n, a] = b
  let v
  switch (t) {
    case 0:
      v = fill(s, p)
      if (el.textContent !== v) el.textContent = v
      break
    case 4:
      set(el, a, fill(s, p))
      break
    case 5: {
      const m = marks(el)[n]
      v = str(get(s, p))
      if (m && m.data !== v) m.data = v
      break
    }
    case 2:
      v = get(s, p)
      set(el, a, v === false || v == null ? null : v === true ? '' : String(v))
      // After user input the attribute no longer drives checked/selected: set the property too.
      if ((a === 'checked' || a === 'selected') && el[a] !== (v != null && v !== false)) el[a] = v != null && v !== false
      break
    case 1:
    case 3:
      v = !get(s, p) === !!n
      if (t === 1) el.hasAttribute('hidden') === v && el.toggleAttribute('hidden', !v)
      else if (el.classList.contains(a) !== v) el.classList.toggle(a, v)
      break
    default:
      B[t] ? B[t](el, b, s) : DEV && missing(`binding kind ${t}`, t === 6 ? 'vars' : 'model')
  }
}

const closed = el => !el[OPENED] && (el.localName === 'dialog' ? !el.open : el.hasAttribute('popover') && !el.matches(':popover-open'))
export function reveal(el) {
  if (el[OPENED]) return
  el[OPENED] = 1
  H.reveal(el[OWN])
}

function own(el, s, n, dp) {
  const o = (el[OWN] ??= { el })
  o.s = s
  o.o = outer.slice(0, n)
  o.dp = dp
  return o
}

export function visit(el, s0) {
  let d = el[D]
  if (!d) {
    const id = el.getAttribute('data-b')
    d = el[D] = id ? desc(id) : NONE
  }
  const n0 = outer.length, dp = ctx.deep
  let s = (d.u && outer.at(-d.u)) || s0, ow, w
  if (d.e) for (const t in d.e) H.on(t)
  if (d.m) H.on('input')
  if (d.d && !el[EN] && (!d.o || K.overlay)) {
    el[EN] = 1
    el.removeAttribute('disabled')
  }
  if (d.w) {
    readBy((ow ??= own(el, s0, n0, dp)))
    w = {}
    for (const [a, p] of d.w) w[a] = Array.isArray(p) ? get(s, p) : p.v
    s = Object.assign({ __proto__: s }, w)
  }
  if (d.self) {
    H.depth(1, el)
    if (!el.firstChild) H.self(el, d)
  }
  if (d.x === 1) outer.push(s)
  if (d.x) {
    readBy((ow ??= own(el, s0, n0, dp)))
    s = H.enter(el, s, d, w)
  }
  if (d.b) {
    const rs = (el[REC] ??= [])
    for (let i = 0; i < d.b.length; i++) {
      const b = d.b[i], r = (rs[i] ??= [el, b, null])
      r[2] = b[0] === 5 && b[3] ? outer.at(-b[3]) ?? s : s
      readBy(r)
      bind(el, b, r[2])
    }
  }
  readBy(null)
  if (d.e || d.m) el[S] = s
  if (closed(el)) {
    if (!ow) own(el, s0, n0, dp)
  } else {
    let last, id
    for (let n = el.firstChild; n; n = n.nextSibling) {
      if (n.nodeType === 1) n[L] || visit(n, s)
      else if (n.nodeType === 8) {
        const a = n[D] ?? (n[D] = n.data.startsWith('p:') ? desc(n.data.slice(2)) : NONE)
        if (!a.t) continue
        readBy((ow ??= own(el, s0, n0, dp)))
        ;[n, last, id] = (a.t === 2 ? H.list : H.branch)(n, a, (a.u && outer.at(-a.u)) || s, last, a.t < 3 ? a.s : id)
        readBy(null)
      }
    }
  }
  if (d.m) {
    const r = (el[MREC] ??= [el, [7, d.m], null])
    r[2] = s
    readBy(r)
    bind(el, r[1], s)
    readBy(null)
  }
  if (d.x === 1) outer.length = n0
  if (d.self) H.depth(-1, el)
}

function settle() {
  H.done()
  const f = ctx.focus
  ctx.focus = null
  f?.focus()
}

export function render(el, s) {
  outer.length = 0
  ctx.deep = 0
  ctx.focus = null
  forgetReads()
  H.whole()
  try { visit(el, s) } finally { readBy(null) }
  settle()
}

const before = (a, b) => (a.el.compareDocumentPosition(b.el) & 2 ? 1 : -1)
export function update(rs) {
  const kept = []
  for (const o of rs.filter(r => r.el?.isConnected).sort(before)) kept.some(k => k.el.contains(o.el)) || kept.push(o)
  ctx.focus = null
  try {
    for (const o of kept) {
      outer.length = 0
      outer.push(...o.o)
      ctx.deep = o.dp
      visit(o.el, o.s)
    }
    for (const r of rs) if (!r.el && r[0].isConnected && !kept.some(k => k.el.contains(r[0]))) readBy(r), bind(...r)
  } finally { readBy(null) }
  settle()
}
