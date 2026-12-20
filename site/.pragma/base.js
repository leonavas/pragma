export const MAIN = 'main[data-page]'

export const segments = path => path.split('/').filter(Boolean)

export function paramsOf(segs, parts) {
  if (segs.length !== parts.length) return null
  const params = {}
  for (let i = 0; i < segs.length; i++) {
    if (segs[i][0] === ':') params[segs[i].slice(1)] = parts[i]
    else if (segs[i] !== parts[i]) return null
  }
  return params
}

export function decodedSegments(path) {
  try {
    return segments(path).map(decodeURIComponent)
  } catch {
    return null
  }
}

export function matchPattern(pattern, path) {
  const parts = decodedSegments(path)
  return parts && paramsOf(segments(pattern), parts)
}

export function coerce(v, d) {
  if (v === undefined) return d
  switch (typeof d) {
    case 'number': return typeof v === 'number' ? v : v === '' ? d : Number(v)
    case 'boolean': return v === true || v === '' || v === 'true' ? true : v === false || v === 'false' ? false : Boolean(v)
    case 'string': return v == null ? d : String(v)
    default: return v
  }
}

export function lookup(scope, parts, missing) {
  let value = scope
  for (const key of parts) {
    const owner = value
    if (owner == null) return undefined
    if (!(key in Object(owner))) return parts[0] === 'query' ? undefined : missing(parts.join('.'))
    value = owner[key]
    if (typeof value === 'function') value = value.call(owner)
  }
  return value
}

export function isPlain(v) {
  const proto = Object.getPrototypeOf(v)
  return proto === Object.prototype || proto === null || Array.isArray(v)
}

export const sameKind = (d, v) => d == null || (v != null && typeof v === typeof d && Array.isArray(v) === Array.isArray(d))

export function cssValue(v, unsafe) {
  if (v == null || v === false || v === '') return null
  v = String(v)
  return /[;{}<]/.test(v) ? unsafe(v) : v
}

export function readonlyViews(wraps, message) {
  const views = new WeakMap()
  const view = (value, name) => {
    if (value === null || typeof value !== 'object' || !wraps(value)) return value
    let proxy = views.get(value)
    if (!proxy) {
      const deny = () => {
        throw new TypeError(message(name))
      }
      const get = (t, k, r) => (typeof k === 'symbol' ? Reflect.get(t, k, r) : view(Reflect.get(t, k, r), name))
      proxy = new Proxy(value, { get, set: deny, deleteProperty: deny, defineProperty: deny })
      views.set(value, proxy)
    }
    return proxy
  }
  return view
}
