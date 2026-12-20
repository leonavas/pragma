import { H, K, L, RD, PART, ctx, outer, fail, visit, get } from './dom.js'
import { clone, of, sib, waitsForCss } from './blocks.js'

const END = Symbol(), jobs = new Map()
let lists = 0
const past = () => performance.now() > ctx.end

function scroller(el) {
  for (; el && el !== document.body; el = el.parentElement) {
    const cs = getComputedStyle(el)
    if (/auto|scroll/.test(cs.overflowY)) return cs.flexDirection === 'column-reverse'
  }
  return false
}

const make = (t, d, id, key) => {
  const n = clone(t, d, id)
  n.dataset.key = key
  return n
}

const next = n => {
  while ((n = sib(n))?.[L]);
  return n
}

function list(t, d, s, last, id) {
  const top = lists++ === 0
  try {
    const old = new Map(), sc = [], keys = []
    for (const it of get(s, d.p) ?? []) {
      const c = { __proto__: s, [d.v]: it }
      sc.push(c)
      keys.push(String(get(c, d.k)))
    }
    const keep = new Set(keys)
    for (let n = sib(t); of(n, id); n = sib(n)) old.set(n.dataset.key, n)
    if (globalThis.__pragmaDev && keep.size < keys.length) fail(`duplicate key in <for ${d.v} in ${d.p.join('.')}>`)
    for (const [k, n] of old) if (!keep.has(k)) H.drop(n)
    const fresh = new Set(), skipped = []
    let made = 0, rest = false
    const create = (i, at) => {
      made++
      const n = make(t, d, id, keys[i])
      at.after(n)
      old.set(keys[i], n)
      return n
    }
    const late = () => top && made && past()
    const waiting = waitsForCss(d.s)
    const end = top && old.size < keys.length && !waiting && (t[END] ??= scroller(t.parentNode))
    if (end) {
      for (let i = keys.length - 1; i >= 0; i--) {
        if (old.has(keys[i])) continue
        if (late()) { rest = true; break }
        const n = create(i, t)
        visit(n, sc[i])
        fresh.add(n)
      }
    }
    let ref = t
    for (let i = 0; i < keys.length; i++) {
      let n = old.get(keys[i])
      if (!n) {
        if (waiting) continue
        if (rest || late()) { rest = true; skipped.push(i); continue }
        n = create(i, ref)
      } else {
        if (n[L]) H.stay(n)
        if (next(ref) !== n) ref.after(n)
        if (fresh.has(n)) { ref = n; continue }
      }
      visit(n, sc[i])
      ref = n
    }
    t[RD] = 1
    t[PART] = rest
    if (rest) jobs.set(t, [d, id, keys, sc, old, end ? skipped.reverse() : skipped, end, outer.slice(), ctx.deep])
    else jobs.delete(t)
    return [ref, keys.length > 0, id]
  } finally { lists-- }
}

function more(t, [d, id, keys, sc, nodes, todo, end, out, deep]) {
  outer.length = 0
  outer.push(...out)
  ctx.deep = deep
  let made = 0
  lists++
  try {
    while (todo.length) {
      if (made && past()) return false
      const i = todo.shift(), n = make(t, d, id, keys[i]), near = nodes.get(keys[i + (end ? 1 : -1)])
      end && near ? near.before(n) : (near ?? t).after(n)
      visit(n, sc[i])
      nodes.set(keys[i], n)
      made++
    }
  } finally { lists-- }
  t[PART] = false
  return true
}

function resume() {
  for (const [t, job] of jobs) {
    if (t.isConnected && !more(t, job)) break
    jobs.delete(t)
  }
  H.done()
}

export default function install() {
  H.list = list
  H.whole = () => jobs.clear()
  K.slices = { resume, pending: () => jobs.size }
}
