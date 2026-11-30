const hex = n => Array.from(crypto.getRandomValues(new Uint8Array(n)), b => (b + 256).toString(16).slice(1)).join('')

// The build this document came from (`<html data-build>`, prod only): sent with every request and
// compared with the one each response carries (deploys.md).
export const build = self.document?.documentElement.dataset.build ?? ''
let onBuild = null
export const watchBuild = f => { onBuild = f }
export function checkBuild(res) {
  const b = res?.headers?.get('x-pragma-build')
  if (b && build && b !== build) onBuild?.(b)
  return res
}

export let traceId = hex(16)
export const newTrace = () => { traceId = hex(16) }
export const traceHeaders = () => ({ traceparent: `00-${traceId}-${hex(8)}-01`, ...(build && { 'x-pragma-build': build }) })
