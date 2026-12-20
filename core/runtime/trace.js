import { K } from './dom.js'

const hex = n => crypto.getRandomValues(new Uint8Array(n)).reduce((s, b) => s + b.toString(16).padStart(2, 0), '')

export const build = self.document?.documentElement.dataset.build ?? ''
export function checkBuild(res) {
  const b = res?.headers?.get('x-pragma-build')
  if (b && build && b !== build) K.stale?.(b)
  return res
}

export let traceId = hex(16)
export const newTrace = () => { traceId = hex(16) }
export const traceHeaders = () => ({ traceparent: `00-${traceId}-${hex(8)}-01`, ...(build && { 'x-pragma-build': build }) })

const get = (p, u) => fetch(p + u.pathname + u.search, { headers: { accept: 'application/json', ...traceHeaders() } }).then(checkBuild)
export const fetchData = u => get('/_data', u)
export const fetchLayout = u => get('/_layout', u)
