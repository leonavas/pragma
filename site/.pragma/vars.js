import { B, fail, get } from './dom.js'
import { cssValue } from './contract.js'

function cssVar(el, [, p, , a], s) {
  const v = cssValue(get(s, p), v => (globalThis.__pragmaDev ? fail(`:--${a} got "${v}": a CSS value cannot contain ; { } or <`) : null))
  if (el.style.getPropertyValue('--' + a) !== (v ?? '')) v == null ? el.style.removeProperty('--' + a) : el.style.setProperty('--' + a, v)
}

export default function install() {
  B[6] = cssVar
}
