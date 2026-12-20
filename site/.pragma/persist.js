import { H } from './dom.js'
import { sameKind } from './base.js'

const persisted = []
function pick(t, keys) {
  const o = {}
  for (const k of keys) if (k in t) o[k] = t[k]
  return JSON.stringify(o)
}
function restore(t, keys, raw) {
  const saved = JSON.parse(raw)
  if (saved && typeof saved === 'object') for (const k of keys) if (k in saved && sameKind(t[k], saved[k])) t[k] = saved[k]
}

export default function install(K) {
  K.persist = (t, name, keys) => {
    const k = 'pragma:' + (name === 'theme' ? 'store:theme' : name)
    try { restore(t, keys, localStorage.getItem(k)) } catch {}
    persisted.push([t, keys, k, pick(t, keys)])
  }
  H.flushed = () => {
    for (const p of persisted) {
      const j = pick(p[0], p[1])
      if (j === p[3]) continue
      p[3] = j
      try { localStorage.setItem(p[2], j) } catch {}
    }
  }
  addEventListener('storage', e => {
    const p = persisted.find(p => p[2] === e.key)
    if (!p || e.newValue == null) return
    try { restore(p[0], p[1], e.newValue) } catch { return }
    p[3] = e.newValue
    K.schedule()
  })
}
