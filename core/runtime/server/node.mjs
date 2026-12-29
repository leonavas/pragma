import { createServer } from 'node:http'
import nodeModule from 'node:module'
import { createReadStream, readFileSync } from 'node:fs'
import { readFile, stat } from 'node:fs/promises'
import { extname, join, resolve, sep } from 'node:path'
import { Readable } from 'node:stream'
import { pipeline } from 'node:stream/promises'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { ASSETS, IMMUTABLE } from '../contract.js'
import { createLogger, messageOf, minSeverity, resourceFrom, writeLine } from './log.js'

const MIME = {
  '.html': 'text/html; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.map': 'application/json; charset=utf-8',
  '.webmanifest': 'application/manifest+json; charset=utf-8',
  '.txt': 'text/plain; charset=utf-8',
  '.md': 'text/markdown; charset=utf-8',
  '.xml': 'application/xml; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.gif': 'image/gif',
  '.webp': 'image/webp',
  '.avif': 'image/avif',
  '.ico': 'image/x-icon',
  '.woff': 'font/woff',
  '.woff2': 'font/woff2',
  '.ttf': 'font/ttf',
  '.otf': 'font/otf',
  '.wasm': 'application/wasm',
  '.pdf': 'application/pdf',
  '.mp4': 'video/mp4',
  '.webm': 'video/webm',
  '.mp3': 'audio/mpeg',
}

const RANGE_CHUNK = 4 * 1024 * 1024

const isMedia = (contentType) => contentType.startsWith('video/') || contentType.startsWith('audio/')

function parseRange(value, size) {
  const spec = /^bytes=(\d*)-(\d*)$/.exec(String(value).trim())
  if (!spec || (!spec[1] && !spec[2])) return null
  let start
  let end
  if (!spec[1]) {
    const suffix = Number(spec[2])
    if (suffix === 0) return { unsatisfiable: true }
    start = Math.max(0, size - suffix)
    end = size - 1
  } else {
    start = Number(spec[1])
    end = spec[2] ? Number(spec[2]) : Infinity
    if (end < start) return null
  }
  if (size === 0 || start >= size) return { unsatisfiable: true }
  return { start, end: Math.min(end, size - 1, start + RANGE_CHUNK - 1) }
}

const toPath = (root) => (root instanceof URL || String(root).startsWith('file:') ? fileURLToPath(root) : String(root))

async function statFile(path) {
  try {
    const info = await stat(path)
    return info.isFile() ? info : null
  } catch {
    return null
  }
}

function acceptsEncoding(header, encoding) {
  if (!header) return false
  for (const part of header.split(',')) {
    const [name, ...params] = part.split(';').map((s) => s.trim().toLowerCase())
    if (name !== encoding) continue
    const q = params.find((p) => p.startsWith('q='))
    if (q && Number(q.slice(2)) === 0) continue
    return true
  }
  return false
}

export function createStatic(root) {
  const dir = resolve(toPath(root))

  const inside = (rel) => {
    const file = resolve(dir, '.' + rel)
    return file === dir || file.startsWith(dir + sep) ? file : null
  }

  async function find(pathname) {
    let parts
    try {
      parts = pathname.split('/').map((part) => decodeURIComponent(part))
    } catch {
      return null
    }
    // A decoded separator would leave the path that the middleware checked: `/assets/..%2Fadmin`.
    if (parts.some((part) => /[/\\\0]/.test(part))) return null
    const rel = parts.join('/')
    const candidates = rel.endsWith('/') ? [rel + 'index.html'] : [rel, rel + '.html', rel + '/index.html']
    for (const c of candidates) {
      const file = inside(c)
      if (file && (await statFile(file))) return { file, rel: c }
    }
    return null
  }

  return {
    async fetch(request) {
      if (request.method !== 'GET' && request.method !== 'HEAD') {
        return new Response('Method not allowed', { status: 405, headers: { allow: 'GET, HEAD' } })
      }
      const { pathname } = new URL(request.url)
      const found = await find(pathname)
      let status = 200
      let file = found?.file
      let rel = found?.rel
      if (!found) {
        status = 404
        file = join(dir, '_404.html')
        rel = '/_404.html'
        if (!(await statFile(file))) return new Response('Not found', { status, headers: { 'content-type': 'text/plain; charset=utf-8' } })
      }
      const contentType = MIME[extname(file).toLowerCase()] ?? 'application/octet-stream'
      const headers = {
        'content-type': contentType,
        'cache-control': rel.startsWith(ASSETS) ? IMMUTABLE : 'no-cache',
        'x-content-type-options': 'nosniff',
      }
      let servedFile = file
      let encoding = null
      let info = null
      let hasCompressed = false
      if (!file.endsWith('.br') && !file.endsWith('.gz')) {
        const acceptEncoding = request.headers.get('accept-encoding')
        for (const [name, ext] of [['br', '.br'], ['gzip', '.gz']]) {
          const compressed = await statFile(file + ext)
          if (!compressed) continue
          hasCompressed = true
          if (!acceptsEncoding(acceptEncoding, name)) continue
          servedFile = file + ext
          encoding = name
          info = compressed
          break
        }
      }
      if (status === 200 && isMedia(contentType) && request.headers.has('range')) {
        const size = (await stat(file)).size
        const range = parseRange(request.headers.get('range'), size)
        if (range?.unsatisfiable) {
          return new Response(null, { status: 416, headers: { 'content-type': contentType, 'content-range': `bytes */${size}` } })
        }
        if (range) {
          const body = request.method === 'HEAD' ? null : Readable.toWeb(createReadStream(file, { start: range.start, end: range.end }))
          return new Response(body, {
            status: 206,
            headers: {
              ...headers,
              'accept-ranges': 'bytes',
              'content-range': `bytes ${range.start}-${range.end}/${size}`,
              'content-length': String(range.end - range.start + 1),
            },
          })
        }
      }
      if (!info) info = await stat(file)
      const etag = `W/"${info.size.toString(16)}-${Math.floor(info.mtimeMs).toString(16)}${encoding ? `-${encoding}` : ''}"`
      if (hasCompressed) headers.vary = 'accept-encoding'
      if (isMedia(contentType)) headers['accept-ranges'] = 'bytes'
      if (encoding) headers['content-encoding'] = encoding
      if (status === 200) {
        headers.etag = etag
        if (request.headers.get('if-none-match') === etag) return new Response(null, { status: 304, headers })
      }
      headers['content-length'] = String(info.size)
      return new Response(request.method === 'HEAD' ? null : await readFile(servedFile), { status, headers })
    },
  }
}

const LOOPBACK = /^(?:localhost|.+\.localhost|127(?:\.\d+){3}|\[::1\])$/

function hostOrigin(host = 'localhost', allowed) {
  try {
    const { hostname, origin } = new URL(`http://${host}`)
    return LOOPBACK.test(hostname) || allowed.has(hostname) || allowed.has('*') ? origin : null
  } catch {
    return null
  }
}

function refuse(res, status, message) {
  res.writeHead(status, { 'content-type': 'text/plain; charset=utf-8' })
  res.end(message)
}

function toRequest(req, origin) {
  const url = origin + req.url
  const headers = new Headers()
  for (const [k, v] of Object.entries(req.headers)) {
    if (k.startsWith(':')) continue
    for (const one of Array.isArray(v) ? v : [v]) headers.append(k, one)
  }
  const init = { method: req.method, headers }
  if (req.method !== 'GET' && req.method !== 'HEAD') {
    init.body = Readable.toWeb(req)
    init.duplex = 'half'
  }
  return new Request(url, init)
}

async function send(res, response, method) {
  const headers = {}
  for (const [k, v] of response.headers) if (k !== 'set-cookie') headers[k] = v
  const cookies = response.headers.getSetCookie()
  if (cookies.length) headers['set-cookie'] = cookies
  res.writeHead(response.status, headers)
  if (method === 'HEAD' || !response.body) return res.end()
  await pipeline(Readable.fromWeb(response.body), res)
}

const wasmSource = (url) => `import { readFileSync } from 'node:fs'\nexport default new WebAssembly.Module(readFileSync(new URL(${JSON.stringify(url)})))`

function cloudflareStubSource(url, readFileSync) {
  const [specifier, parent] = url.slice('pragma-cloudflare:'.length).split('?')
  const parentUrl = decodeURIComponent(parent ?? '')
  const importer = parentUrl.startsWith('file:') ? readFileSync(new URL(parentUrl), 'utf8') : ''
  const names = new Set()
  for (const [, clause] of importer.matchAll(new RegExp(`import\\s*([^'"]*?)\\s*from\\s*['"]${specifier}['"]`, 'g'))) {
    const named = clause.match(/\{([^}]*)\}/)
    for (const part of named ? named[1].split(',') : []) names.add(part.trim().split(/\s+as\s+/)[0])
  }
  names.delete('')
  names.delete('default')
  const message = `${specifier} exists only on Cloudflare Workers, not on Node: read bindings from the env that load and actions receive (pragma dev --cf gives them in dev)`
  const lines = [
    `const message = ${JSON.stringify(message)}`,
    'const fail = () => { throw new Error(message) }',
    "const unavailable = () => new Proxy(function () {}, { get: (target, key) => (key === 'prototype' ? target.prototype : fail()), apply: fail, construct: fail })",
    'export default unavailable()',
  ]
  for (const name of names) {
    if (specifier === 'cloudflare:workers' && name === 'env') {
      lines.push("export const env = new Proxy({}, { get: (target, key) => (globalThis[Symbol.for('pragma.env')] ?? process.env)[key], has: (target, key) => key in (globalThis[Symbol.for('pragma.env')] ?? process.env) })")
    } else {
      lines.push(`export const ${name} = unavailable()`)
    }
  }
  return lines.join('\n')
}

function resolveCloudflare(specifier, context, nextResolve) {
  if (!specifier.startsWith('cloudflare:')) return nextResolve(specifier, context)
  return { url: 'pragma-cloudflare:' + specifier + '?' + encodeURIComponent(context.parentURL ?? ''), shortCircuit: true }
}

function loadNodeModule(url, context, nextLoad) {
  if (url.startsWith('pragma-cloudflare:')) return { format: 'module', source: cloudflareStubSource(url, readFileSync), shortCircuit: true }
  if (!url.startsWith('file:') || !url.endsWith('.wasm')) return nextLoad(url, context)
  return { format: 'module', source: wasmSource(url), shortCircuit: true }
}

export function registerNodeHooks() {
  if (nodeModule.registerHooks) return nodeModule.registerHooks({ resolve: resolveCloudflare, load: loadNodeModule })
  const hooks = [
    "import { readFileSync } from 'node:fs'",
    `const wasmSource = ${wasmSource}`,
    `${cloudflareStubSource}`,
    `export ${resolveCloudflare}`,
    `export ${loadNodeModule}`,
  ]
  nodeModule.register('data:text/javascript,' + encodeURIComponent(hooks.join('\n')))
}

async function cloudflarePlatform(configPath) {
  let wrangler
  try {
    const require = nodeModule.createRequire(join(process.cwd(), 'package.json'))
    wrangler = await import(pathToFileURL(require.resolve('wrangler')).href)
  } catch {
    throw new Error('pragma dev --cf needs wrangler in the app: run `npm i -D wrangler@4`')
  }
  const getPlatformProxy = wrangler.getPlatformProxy ?? wrangler.default?.getPlatformProxy
  return getPlatformProxy({ configPath, remoteBindings: true })
}

function parseOrigin(origin) {
  let url
  try {
    url = new URL(origin)
  } catch {
    url = null
  }
  if (url?.protocol !== 'http:' && url?.protocol !== 'https:') throw new Error(`PRAGMA_ORIGIN must be an http(s) origin such as https://app.example, got ${JSON.stringify(origin)}`)
  return url.origin
}

export function serve(handler, { root, port = 3000, service, host = process.env.PRAGMA_HOST || '127.0.0.1', origin = process.env.PRAGMA_ORIGIN, allowedHosts = process.env.PRAGMA_ALLOWED_HOSTS } = {}) {
  const baseOrigin = origin ? parseOrigin(origin) : null
  const allowed = new Set((allowedHosts ?? '').split(',').map((name) => name.trim().toLowerCase()).filter(Boolean))
  const log = createLogger({ resource: resourceFrom(process.env, service), min: minSeverity(process.env), sink: writeLine })
  const assets = createStatic(root)
  const env = { ...process.env, ASSETS: assets }
  globalThis[Symbol.for('pragma.env')] = env
  let ctx = { waitUntil: (p) => Promise.resolve(p).catch((err) => log.error('waitUntil failed', err)) }
  const cfConfig = process.env.PRAGMA_CF_CONFIG
  const ready = cfConfig
    ? cloudflarePlatform(cfConfig).then((proxy) => {
        Object.assign(env, proxy.env, { ASSETS: assets })
        ctx = proxy.ctx
        Object.defineProperty(globalThis, 'caches', { value: proxy.caches, writable: true, enumerable: true, configurable: true })
        process.once('SIGTERM', () => proxy.dispose().finally(() => process.exit(0)))
      })
    : Promise.resolve()
  const server = createServer(async (req, res) => {
    try {
      const from = baseOrigin ?? hostOrigin(req.headers.host, allowed)
      if (!from) return refuse(res, 421, 'Host not allowed: set PRAGMA_ORIGIN to the public origin of the app, or add the host to PRAGMA_ALLOWED_HOSTS')
      if (!req.url.startsWith('/')) return refuse(res, 400, 'Invalid request target')
      await send(res, await handler.fetch(toRequest(req, from), env, ctx), req.method)
    } catch (err) {
      log.error(messageOf(err), err)
      if (!res.headersSent) res.writeHead(500, { 'content-type': 'text/plain; charset=utf-8' })
      res.end('Internal error')
    }
  })
  ready.then(
    () =>
      server.listen(Number(port), host, () => {
        log.info(`pragma serving at http://localhost:${server.address().port}`, { 'server.port': server.address().port })
      }),
    (err) => {
      log.error(messageOf(err), err)
      process.exitCode = 1
    },
  )
  return server
}
