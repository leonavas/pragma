import { H, K, RD, PART, T, from, fail, get } from './dom.js'

export function waitsForCss(id) {
  if (K.cssBlocks?.has(id)) return (K.cssMiss = true)
  return false
}

const outdated = (what, id) => fail(`no ${what} "${id}": the route entry is missing or out of date`)

const NS = { 'http://www.w3.org/2000/svg': 'svg', 'http://www.w3.org/1998/Math/MathML': 'math' }
const parsed = new Map()
function parse(html, parent) {
  const ns = NS[parent.namespaceURI], key = ns + html
  let r = parsed.get(key)
  if (!r) {
    const t = document.createElement('template')
    t.innerHTML = ns ? `<${ns}>${html}</${ns}>` : html
    r = t.content.firstElementChild
    parsed.set(key, (r = ns ? r.firstElementChild : r))
  }
  return r
}
export const body = (id, parent) => parse(from('t', id) ?? outdated('template body', id), parent)
export const def = (id, el) => parse(T[1]?.d?.[id] ?? T[0]?.d?.[id] ?? outdated('definition', id), el)

export const sib = n => {
  do n = n.nextSibling
  while (n?.nodeType === 3)
  return n
}
export const of = (n, id) => n?.nodeType === 1 && n.getAttribute('data-of') === id

export function clone(t, d, id) {
  const n = body(d.s, t.parentNode).cloneNode(true)
  n.setAttribute('data-of', id)
  H.made(n, t[RD] && !t[PART])
  return n
}

export function scopes(d, s) {
  const sc = [], keys = []
  for (const it of get(s, d.p) ?? []) {
    const c = { __proto__: s, [d.v]: it }
    sc.push(c)
    keys.push(String(get(c, d.k)))
  }
  return [sc, keys]
}
