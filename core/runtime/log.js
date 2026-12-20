import { traceId } from './trace.js'

export { traceHeaders, newTrace } from './trace.js'

const SEV = { debug: 5, info: 9, warn: 13, error: 17 }, CT = 'application/json'
const exc = e => ({ 'exception.type': e?.name, 'exception.message': e?.message ?? String(e), 'exception.stacktrace': e?.stack })

let queue = [], endpoint = '/_otel', resource = { 'service.name': 'pragma-client' }, timer

function emit(level, body, attributes) {
  if (globalThis.__pragmaDev) console[level](body, ...(attributes ? [attributes] : []))
  if (SEV[level] < 9 || !endpoint) return
  queue.push({
    timeUnixNano: Date.now() + '000000',
    severityNumber: SEV[level],
    severityText: level.toUpperCase(),
    body: String(body),
    attributes: { 'url.path': location.pathname, ...attributes },
    traceId,
  })
  if (queue.length >= 50) flush()
  else timer ||= setTimeout(flush, 2000)
}

export const log = { flush: () => flush() }
for (const level in SEV) log[level] = (msg, attrs) => emit(level, msg, attrs)

function flush(beacon) {
  clearTimeout(timer)
  timer = 0
  if (!queue.length || !endpoint) return
  const body = JSON.stringify({ resource, logs: queue })
  queue = []
  if (beacon === true && navigator.sendBeacon?.(endpoint, new Blob([body], { type: CT }))) return
  fetch(endpoint, { method: 'POST', body, keepalive: true, headers: { 'content-type': CT } })
    .then(r => (r.status === 404 || r.status === 405) && (endpoint = null))
    .catch(() => {})
}

export function initClientLog(service, queued = []) {
  resource = { 'service.name': service }
  for (const [level, msg, attrs] of queued.splice(0)) emit(level, msg, attrs)
  const on = addEventListener
  on('error', e => emit('error', e.message, exc(e.error ?? e)))
  on('unhandledrejection', e => emit('error', e.reason?.message ?? String(e.reason), exc(e.reason)))
  on('visibilitychange', () => document.visibilityState === 'hidden' && flush(true))
}
