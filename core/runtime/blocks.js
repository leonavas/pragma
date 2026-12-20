import { H, K, RD, PART, from, fail } from './dom.js'

export const waitsForCss = id => K.cssBlocks?.has(id) && (K.cssMiss = true)

const parsed = new Map()
export function parse(html, parent) {
  const u = parent.namespaceURI, ns = u.endsWith('svg') ? 'svg' : u.endsWith('MathML') ? 'math' : '', key = ns + html
  let r = parsed.get(key)
  if (!r) {
    const t = document.createElement('template')
    t.innerHTML = ns ? `<${ns}>${html}</${ns}>` : html
    r = t.content.firstElementChild
    parsed.set(key, (r = ns ? r.firstElementChild : r))
  }
  return r
}

export const sib = n => {
  while ((n = n.nextSibling)?.nodeType === 3);
  return n
}
export const of = (n, id) => n?.nodeType === 1 && n.dataset.of === id

export function clone(t, d, id) {
  const n = parse(from('t', d.s) ?? fail(globalThis.__pragmaDev ? `no template body "${d.s}": the route entry is missing or out of date` : d.s), t.parentNode).cloneNode(true)
  n.dataset.of = id
  H.made(n, t[RD] && !t[PART])
  return n
}
