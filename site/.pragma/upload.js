import { isPlain } from './base.js'

function fromForm(form) {
  const input = {}
  for (const [name, value] of form) {
    if (value instanceof File && !value.name && !value.size) continue
    if (Object.hasOwn(input, name)) input[name] = [].concat(input[name], value)
    else Object.defineProperty(input, name, { value, enumerable: true, writable: true, configurable: true })
  }
  return input
}

// The server puts file `i` back at `paths[i]`. Part names stay plain: Workers does not decode %22 in them.
export function pack(input) {
  const files = []
  const strip = (value, path) => {
    if (value instanceof Blob) return files.push([path, value]), null
    if (Array.isArray(value)) return value.map((item, i) => strip(item, [...path, i]))
    return value !== null && typeof value === 'object' && isPlain(value) ? Object.fromEntries(Object.entries(value).map(([k, v]) => [k, strip(v, [...path, k])])) : value
  }
  const text = JSON.stringify(strip(input instanceof FormData ? fromForm(input) : input, []) ?? null)
  if (!files.length) return { body: text, headers: { 'content-type': 'application/json' } }
  const body = new FormData()
  body.append('input', text)
  body.append('paths', JSON.stringify(files.map(([path]) => path)))
  files.forEach(([, file], i) => body.append(`file${i}`, file))
  return { body, headers: { 'x-pragma-action': '1' } }
}

function parseHeaders(text) {
  const headers = new Headers()
  for (const line of text.trim().split(/[\r\n]+/)) {
    const at = line.indexOf(':')
    if (at > 0) headers.append(line.slice(0, at), line.slice(at + 1).trim())
  }
  return headers
}

export function send(url, headers, input, { signal, progress } = {}) {
  const packed = pack(input)
  headers = { ...headers, ...packed.headers }
  if (!progress) return fetch(url, { method: 'POST', headers, body: packed.body, signal })
  return new Promise((resolve, reject) => {
    if (signal?.aborted) return reject(signal.reason)
    const xhr = new XMLHttpRequest(), abort = () => xhr.abort()
    xhr.open('POST', url)
    for (const name in headers) xhr.setRequestHeader(name, headers[name])
    xhr.upload.onprogress = e => e.lengthComputable && progress(e.loaded / e.total)
    xhr.onload = () => resolve(new Response(xhr.status === 204 ? null : xhr.response, { status: xhr.status, headers: parseHeaders(xhr.getAllResponseHeaders()) }))
    xhr.onerror = () => reject(new TypeError('Failed to fetch'))
    xhr.onabort = () => reject(signal.reason)
    xhr.onloadend = () => signal?.removeEventListener('abort', abort)
    signal?.addEventListener('abort', abort)
    xhr.send(packed.body)
  })
}
