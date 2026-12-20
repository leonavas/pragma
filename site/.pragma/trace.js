import { K } from './dom.js'

export const DATA_ID = 'pragma-data'
const dataUrl = url => '/_data' + url.pathname + url.search
const layoutUrl = url => '/_layout' + url.pathname + url.search

const hex = n => Array.from(crypto.getRandomValues(new Uint8Array(n)), b => (b + 256).toString(16).slice(1)).join('')

export const build = self.document?.documentElement.dataset.build ?? ''
export function checkBuild(res) {
  const b = res?.headers?.get('x-pragma-build')
  if (b && build && b !== build) K.stale?.(b)
  return res
}

export let traceId = hex(16)
export const newTrace = () => { traceId = hex(16) }
export const traceHeaders = () => ({ traceparent: `00-${traceId}-${hex(8)}-01`, ...(build && { 'x-pragma-build': build }) })

const get = u => fetch(u, { headers: { accept: 'application/json', ...traceHeaders() } }).then(checkBuild)
export const fetchData = url => get(dataUrl(url))
export const fetchLayout = url => get(layoutUrl(url))
