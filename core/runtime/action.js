import { traceHeaders, checkBuild } from './trace.js'

const CT = 'application/json'
const parse = t => { try { return JSON.parse(t) } catch { return t || null } }
const isObject = v => v !== null && typeof v === 'object'

export class ActionError extends Error {
  constructor(name, status, body) {
    super(typeof body?.message === 'string' ? body.message : typeof body === 'string' && body ? body : `Action "${name}" failed (HTTP ${status})`)
    this.name = 'ActionError'
    this.status = status
    this.body = body
  }
}

async function post(url, name, input, accept, signal) {
  const res = checkBuild(await fetch(`/_action${url.pathname.replace(/\/$/, '')}/${name}`, {
    method: 'POST',
    headers: { accept, 'content-type': CT, ...traceHeaders() },
    body: JSON.stringify(input ?? null),
    signal,
  }))
  if (res.ok) return res
  const r = parse(await res.text().catch(() => ''))
  throw new ActionError(name, res.status, isObject(r) && 'error' in r ? r.error : r)
}

async function result(res, follow) {
  const r = parse(await res.text())
  return isObject(r) && Object.keys(r).length === 1 && typeof r.redirect?.location === 'string' ? void (await follow(r.redirect.location)) : r
}

export const call = async (url, name, input, follow) => result(await post(url, name, input, CT), follow)

export async function* stream(url, name, input, { signal } = {}, follow) {
  const res = await post(url, name, input, 'application/x-ndjson, ' + CT, signal)
  if (!(res.headers.get('content-type') ?? '').includes('ndjson')) {
    const r = await result(res, follow)
    if (r != null) yield r
    return
  }
  const reader = res.body.getReader(), text = new TextDecoder()
  let buffer = ''
  try {
    for (;;) {
      const { done, value } = await reader.read()
      buffer += text.decode(value, { stream: !done })
      const lines = buffer.split('\n')
      buffer = done ? '' : lines.pop()
      for (const line of lines) if (line.trim()) yield JSON.parse(line)
      if (done) return
    }
  } finally {
    reader.cancel().catch(() => {})
  }
}

const isStale = e => e?.name === 'ActionError' && e.status === 409 && e.body?.code === 'stale'

export async function run(api, it, name, input) {
  api.addBusy(1)
  try {
    for (let tries = 0; ; tries++) {
      try {
        const r = await call(api.cur.url, name, input, api.navigate)
        api.refresh()
        return r
      } catch (e) {
        if (!isStale(e)) throw e
        await api.refused(it, tries)
      }
    }
  } finally {
    api.addBusy(-1)
  }
}

export async function* runStream(api, it, name, input, options) {
  api.addBusy(1)
  try {
    for (let tries = 0; ; tries++) {
      let sent = false
      try {
        for await (const v of stream(api.cur.url, name, input, options, api.navigate)) sent = true, yield v
        return
      } catch (e) {
        if (sent || !isStale(e)) throw e
        await api.refused(it, tries)
      }
    }
  } finally {
    api.addBusy(-1)
    api.refresh()
  }
}
