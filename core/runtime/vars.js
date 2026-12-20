import { B, fail, get } from './dom.js'
import { cssValue } from './base.js'

function cssVar(el, [, p, , a], s) {
  const k = '--' + a, st = el.style
  const v = cssValue(get(s, p), v => (globalThis.__pragmaDev ? fail(`:${k} got "${v}": a CSS value cannot contain ; { } or <`) : null)) ?? ''
  if (st.getPropertyValue(k) !== v) st.setProperty(k, v)
}

export default function install() {
  B[6] = cssVar
}
