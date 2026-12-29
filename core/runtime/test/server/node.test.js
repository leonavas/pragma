import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { request as httpRequest } from 'node:http'
import { connect } from 'node:net'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { brotliCompressSync, gzipSync } from 'node:zlib'
import { test, before, after } from 'node:test'
import assert from 'node:assert/strict'
import { once } from 'node:events'
import { createHandler } from '../../server/handler.js'
import { registerNodeHooks, serve } from '../../server/node.mjs'

const root = new URL('./fixtures/client/', import.meta.url)

const handler = createHandler({
  routes: [
    { pattern: '/shop/:id', server: { load: ({ params }) => ({ id: params.id }), actions: { echo: ({ input }) => input } }, ssr: false, template: null, shell: null },
    {
      pattern: '/blog/:slug',
      server: { load: ({ params }) => ({ slug: params.slug }) },
      ssr: true,
      template: [['html', '<h1>'], ['text', '{data.slug}'], ['html', '</h1>']],
      shell: '<!doctype html><html><head></head><body><main data-page></main></body></html>',
    },
    {
      pattern: '/feed/:name',
      file: 'routes/feed/[name].server.js',
      endpoint: {
        GET: ({ cookies }) => {
          cookies.set('a', '1')
          cookies.set('b', '2')
          let release
          const gate = new Promise((resolve) => (release = resolve))
          feedGate = release
          const encoder = new TextEncoder()
          const body = new ReadableStream({
            async start(controller) {
              controller.enqueue(encoder.encode('{"n":1}\n'))
              await gate
              controller.enqueue(encoder.encode('{"n":2}\n'))
              controller.close()
            },
          })
          return new Response(body, { headers: { 'content-type': 'application/x-ndjson' } })
        },
      },
    },
  ],
})

let feedGate

let server
let base

before(async (t) => {
  console.log = () => {}
  server = serve(handler, { root, port: 0 })
  await once(server, 'listening')
  base = `http://127.0.0.1:${server.address().port}`
})

after(() => server.close())

const get = (path, init) => fetch(base + path, init)

test('serves hashed assets as immutable with the right MIME', async () => {
  const css = await get('/assets/app-3f9a1c.css')
  assert.equal(css.status, 200)
  assert.equal(css.headers.get('content-type'), 'text/css; charset=utf-8')
  assert.equal(css.headers.get('cache-control'), 'public, max-age=31536000, immutable')
  assert.equal(await css.text(), 'body{margin:0}\n')
  const js = await get('/assets/index-77aa01.js')
  assert.equal(js.headers.get('content-type'), 'text/javascript; charset=utf-8')
})

test('HTML is served no-cache, including folder index', async () => {
  for (const [path, title] of [['/', 'Home'], ['/index.html', 'Home'], ['/shop', 'Shop'], ['/shop/', 'Shop']]) {
    const res = await get(path)
    assert.equal(res.status, 200, path)
    assert.equal(res.headers.get('content-type'), 'text/html; charset=utf-8')
    assert.equal(res.headers.get('cache-control'), 'no-cache')
    assert.match(await res.text(), new RegExp(`<title>${title}</title>`))
  }
  const manifest = await get('/_pragma/manifest.json')
  assert.equal(manifest.headers.get('content-type'), 'application/json; charset=utf-8')
  assert.equal(manifest.headers.get('cache-control'), 'no-cache')
})

test('param route falls back to its HTML via the manifest', async () => {
  const res = await get('/shop/42')
  assert.equal(res.status, 200)
  assert.match(await res.text(), /<title>Product<\/title>/)
})

test('missing paths respond _404.html with 404, missing assets a bare 404', async () => {
  for (const path of ['/nothing', '/shop/42/extra', '/..%2f..%2fetc/passwd', '/%2e%2e/package.json']) {
    const res = await get(path)
    assert.equal(res.status, 404, path)
    assert.match(await res.text(), /Page not found/)
  }
  const asset = await get('/assets/missing.css')
  assert.equal(asset.status, 404)
  assert.equal(asset.headers.get('cache-control'), 'no-store')
  assert.equal(await asset.text(), '')
})

test('ETag allows 304 and HEAD sends no body', async () => {
  const first = await get('/assets/app-3f9a1c.css')
  await first.arrayBuffer()
  const etag = first.headers.get('etag')
  assert.ok(etag)
  assert.equal((await get('/assets/app-3f9a1c.css', { headers: { 'if-none-match': etag } })).status, 304)
  const head = await get('/', { method: 'HEAD' })
  assert.equal(head.status, 200)
  assert.equal(await head.text(), '')
})

test('/_data and /_action go through the handler', async () => {
  const data = await get('/_data/shop/7')
  assert.deepEqual(await data.json(), { data: { id: '7' } })
  const act = await get('/_action/shop/7/echo', { method: 'POST', body: JSON.stringify({ a: [1, 2] }), headers: { 'content-type': 'application/json' } })
  assert.deepEqual(await act.json(), { a: [1, 2] })
  assert.equal((await get('/_action/shop/7/nothing', { method: 'POST', body: '{}', headers: { 'content-type': 'application/json' } })).status, 404)
})

test('ssr route is rendered by the handler', async () => {
  const res = await get('/blog/ol%C3%A1')
  assert.equal(res.status, 200)
  assert.equal(await res.text(), '<!doctype html><html><head></head><body><main data-page><h1>olá</h1></main><script type="application/json" id="pragma-data">{"data":{"slug":"olá"}}</script></body></html>')
})

test('startup log uses the app service name', async () => {
  const records = []
  const quiet = console.log
  console.log = (line) => records.push(JSON.parse(line))
  const named = serve(handler, { root, port: 0, service: 'my-app' })
  await once(named, 'listening')
  console.log = quiet
  named.close()
  const started = records.find((record) => record.body.startsWith('pragma serving at'))
  assert.equal(started.resource['service.name'], 'my-app')
})

test('/_otel goes through the handler', async () => {
  const res = await get('/_otel', { method: 'POST', body: JSON.stringify({ resource: {}, logs: [{ body: 'x' }] }) })
  assert.equal(res.status, 204)
})

test('negotiates markdown on the Node adapter', async () => {
  const dir = mkdtempSync(join(tmpdir(), 'pragma-node-md-'))
  writeFileSync(join(dir, 'index.html'), '<h1>Home</h1>')
  writeFileSync(join(dir, 'index.md'), '# Home\n')
  writeFileSync(join(dir, 'plain.html'), '<h1>Plain</h1>')
  const mdServer = serve(createHandler({ routes: [], service: 'md-app' }), { root: dir, port: 0 })
  await once(mdServer, 'listening')
  const mdBase = `http://127.0.0.1:${mdServer.address().port}`
  try {
    const md = await fetch(`${mdBase}/`, { headers: { accept: 'text/markdown, text/html' } })
    assert.equal(md.status, 200)
    assert.equal(md.headers.get('content-type'), 'text/markdown; charset=utf-8')
    assert.match(md.headers.get('vary') ?? '', /accept/i)
    assert.equal(await md.text(), '# Home\n')

    const html = await fetch(`${mdBase}/`, { headers: { accept: 'text/html, text/markdown;q=0.5' } })
    assert.equal(html.status, 200)
    assert.equal(html.headers.get('content-type'), 'text/html; charset=utf-8')
    assert.match(html.headers.get('vary') ?? '', /accept/i)
    assert.equal(await html.text(), '<h1>Home</h1>')

    const plain = await fetch(`${mdBase}/plain`, { headers: { accept: 'text/markdown' } })
    assert.equal(plain.status, 200)
    assert.equal(plain.headers.get('content-type'), 'text/html; charset=utf-8')
    assert.equal(plain.headers.get('vary'), null)
  } finally {
    mdServer.close()
    rmSync(dir, { recursive: true, force: true })
  }
})

function rawGet(url, headers = {}) {
  return new Promise((resolve, reject) => {
    const req = httpRequest(url, { method: 'GET', headers }, (res) => {
      const chunks = []
      res.on('data', (c) => chunks.push(c))
      res.on('end', () => resolve({ status: res.statusCode, headers: res.headers, body: Buffer.concat(chunks) }))
    })
    req.on('error', reject)
    req.end()
  })
}

test('serves precompressed .br and .gz sidecars with matching headers and preserves Vary', async () => {
  const dir = mkdtempSync(join(tmpdir(), 'pragma-node-precomp-'))
  mkdirSync(join(dir, 'assets'), { recursive: true })
  const js = Buffer.from('console.log("hello world");\n'.repeat(20))
  const jsBr = brotliCompressSync(js)
  const jsGz = gzipSync(js)
  writeFileSync(join(dir, 'assets', 'app.js'), js)
  writeFileSync(join(dir, 'assets', 'app.js.br'), jsBr)
  writeFileSync(join(dir, 'assets', 'app.js.gz'), jsGz)

  const html = Buffer.from('<h1>Home</h1>\n'.repeat(20))
  const htmlBr = brotliCompressSync(html)
  writeFileSync(join(dir, 'index.html'), html)
  writeFileSync(join(dir, 'index.html.br'), htmlBr)
  writeFileSync(join(dir, 'index.md'), '# Home\n')

  const preServer = serve(createHandler({ routes: [], service: 'pre-app' }), { root: dir, port: 0 })
  await once(preServer, 'listening')
  const preBase = `http://127.0.0.1:${preServer.address().port}`
  try {
    const br = await rawGet(`${preBase}/assets/app.js`, { 'accept-encoding': 'gzip, br' })
    assert.equal(br.status, 200)
    assert.equal(br.headers['content-encoding'], 'br')
    assert.equal(br.headers['content-type'], 'text/javascript; charset=utf-8')
    assert.equal(br.headers['vary'], 'accept-encoding')
    assert.equal(br.headers['content-length'], String(jsBr.length))
    assert.deepEqual(br.body, jsBr)
    assert.ok(br.headers['etag'])

    const br304 = await rawGet(`${preBase}/assets/app.js`, { 'accept-encoding': 'br', 'if-none-match': br.headers['etag'] })
    assert.equal(br304.status, 304)

    const gz = await rawGet(`${preBase}/assets/app.js`, { 'accept-encoding': 'br;q=0, gzip' })
    assert.equal(gz.status, 200)
    assert.equal(gz.headers['content-encoding'], 'gzip')
    assert.equal(gz.headers['content-type'], 'text/javascript; charset=utf-8')
    assert.equal(gz.headers['vary'], 'accept-encoding')
    assert.equal(gz.headers['content-length'], String(jsGz.length))
    assert.deepEqual(gz.body, jsGz)
    assert.notEqual(gz.headers['etag'], br.headers['etag'])

    const plain = await rawGet(`${preBase}/assets/app.js`, { 'accept-encoding': 'identity' })
    assert.equal(plain.status, 200)
    assert.equal(plain.headers['content-encoding'], undefined)
    assert.equal(plain.headers['content-type'], 'text/javascript; charset=utf-8')
    assert.equal(plain.headers['vary'], 'accept-encoding')
    assert.equal(plain.headers['content-length'], String(js.length))
    assert.deepEqual(plain.body, js)

    const page = await rawGet(`${preBase}/`, { accept: 'text/html', 'accept-encoding': 'br' })
    assert.equal(page.status, 200)
    assert.equal(page.headers['content-encoding'], 'br')
    assert.equal(page.headers['content-type'], 'text/html; charset=utf-8')
    assert.deepEqual(page.body, htmlBr)
    const vary = (page.headers['vary'] ?? '').toLowerCase()
    assert.match(vary, /\baccept-encoding\b/)
    assert.match(vary, /\baccept\b(?!-)/)
  } finally {
    preServer.close()
    rmSync(dir, { recursive: true, force: true })
  }
})

test('serves byte ranges of video and audio', async () => {
  const dir = mkdtempSync(join(tmpdir(), 'pragma-node-range-'))
  const video = Buffer.from(Array.from({ length: 5 * 1024 * 1024 }, (_, i) => i % 251))
  writeFileSync(join(dir, 'clip.mp4'), video)
  const rangeServer = serve(createHandler({ routes: [] }), { root: dir, port: 0 })
  await once(rangeServer, 'listening')
  const range = (r) => fetch(`http://127.0.0.1:${rangeServer.address().port}/clip.mp4`, { headers: { range: r } })
  const size = video.length
  const chunk = 4 * 1024 * 1024
  try {
    const first = await range('bytes=0-99')
    assert.equal(first.status, 206)
    assert.equal(first.headers.get('content-range'), `bytes 0-99/${size}`)
    assert.equal(first.headers.get('accept-ranges'), 'bytes')
    assert.equal(first.headers.get('content-type'), 'video/mp4')
    assert.deepEqual(Buffer.from(await first.arrayBuffer()), video.subarray(0, 100))

    const open = await range('bytes=100-')
    assert.equal(open.status, 206)
    assert.equal(open.headers.get('content-range'), `bytes 100-${100 + chunk - 1}/${size}`)
    assert.deepEqual(Buffer.from(await open.arrayBuffer()), video.subarray(100, 100 + chunk))

    const tail = await range('bytes=-10')
    assert.equal(tail.status, 206)
    assert.equal(tail.headers.get('content-range'), `bytes ${size - 10}-${size - 1}/${size}`)
    assert.deepEqual(Buffer.from(await tail.arrayBuffer()), video.subarray(size - 10))

    const past = await range('bytes=99999999-')
    assert.equal(past.status, 416)
    assert.equal(past.headers.get('content-range'), `bytes */${size}`)
    await past.arrayBuffer()
  } finally {
    rangeServer.close()
    rmSync(dir, { recursive: true, force: true })
  }
})

test('endpoint streams NDJSON chunk by chunk and sends every cookie', async () => {
  const res = await get('/feed/x')
  assert.equal(res.headers.get('content-type'), 'application/x-ndjson')
  assert.deepEqual(res.headers.getSetCookie().map((c) => c.split(';')[0]), ['a=1', 'b=2'])
  const reader = res.body.getReader()
  const first = new TextDecoder().decode((await reader.read()).value)
  assert.equal(first, '{"n":1}\n')
  feedGate()
  let rest = ''
  for (let chunk = await reader.read(); !chunk.done; chunk = await reader.read()) rest += new TextDecoder().decode(chunk.value)
  assert.equal(rest, '{"n":2}\n')
})

test('registerNodeHooks makes a .wasm import a WebAssembly.Module, as on Workers', async () => {
  const dir = mkdtempSync(join(tmpdir(), 'pragma-wasm-'))
  const addWasm = [0, 97, 115, 109, 1, 0, 0, 0, 1, 7, 1, 96, 2, 127, 127, 1, 127, 3, 2, 1, 0, 7, 7, 1, 3, 97, 100, 100, 0, 0, 10, 9, 1, 7, 0, 32, 0, 32, 1, 106, 11]
  writeFileSync(join(dir, 'add.wasm'), Uint8Array.from(addWasm))
  try {
    registerNodeHooks()
    const { default: compiled } = await import(new URL(`file://${join(dir, 'add.wasm')}`).href)
    assert.ok(compiled instanceof WebAssembly.Module)
    assert.equal(new WebAssembly.Instance(compiled).exports.add(2, 3), 5)
  } finally {
    rmSync(dir, { recursive: true, force: true })
  }
})

test('serve origin option overrides request URL origin and sets Secure cookies', async () => {
  const proxyHandler = createHandler({
    routes: [
      {
        pattern: '/whoami',
        endpoint: {
          GET: ({ url, cookies }) => {
            cookies.set('session', 'abc')
            return new Response(url.href)
          },
        },
      },
    ],
  })
  const proxyServer = serve(proxyHandler, { root, port: 0, origin: 'https://app.example' })
  await once(proxyServer, 'listening')
  try {
    const res = await fetch(`http://127.0.0.1:${proxyServer.address().port}/whoami?next=/app`)
    assert.equal(res.status, 200)
    assert.equal(await res.text(), 'https://app.example/whoami?next=/app')
    assert.match(res.headers.getSetCookie()[0], /;\s*Secure\b/)
  } finally {
    proxyServer.close()
  }
})

test('serve rejects an origin that is not http(s) at startup', () => {
  const h = createHandler({ routes: [] })
  assert.throws(() => serve(h, { root, port: 0, origin: 'app.example:3000' }), /PRAGMA_ORIGIN/)
  assert.throws(() => serve(h, { root, port: 0, origin: 'file:///tmp' }), /PRAGMA_ORIGIN/)
})

const raw = (port, head) =>
  new Promise((resolve, reject) => {
    let out = ''
    const socket = connect(port, '127.0.0.1', () => socket.write(head + '\r\nconnection: close\r\n\r\n'))
    socket.setEncoding('utf8').on('data', (chunk) => (out += chunk)).on('end', () => resolve(out)).on('error', reject)
  })
const statusOf = (answer) => Number(answer.split(' ')[1])

async function whoami(options, run) {
  const h = createHandler({ routes: [{ pattern: '/whoami', endpoint: { GET: ({ url }) => new Response(`<${url.href}>`) } }] })
  const s = serve(h, { root, port: 0, ...options })
  await once(s, 'listening')
  try {
    await run(s.address().port, s)
  } finally {
    s.close()
  }
}

test('serve listens on loopback and refuses an unknown Host without an origin', async () => {
  await whoami({}, async (port, s) => {
    assert.equal(s.address().address, '127.0.0.1')
    for (const host of ['localhost:3000', 'app.localhost', '127.0.0.1', '[::1]:80']) assert.equal(statusOf(await raw(port, `GET /whoami HTTP/1.1\r\nhost: ${host}`)), 200, host)
    for (const host of ['evil.example', 'localhost.evil.example', 'localhost@evil.example', '127.0.0.1.evil.example', '10.0.0.1', '']) assert.equal(statusOf(await raw(port, `GET /whoami HTTP/1.1\r\nhost: ${host}`)), 421, host)
  })
  await whoami({ allowedHosts: 'a.example, B.example' }, async (port) => {
    assert.match(await raw(port, 'GET /whoami HTTP/1.1\r\nhost: b.example:8080'), /<http:\/\/b\.example:8080\/whoami>/)
    assert.equal(statusOf(await raw(port, 'GET /whoami HTTP/1.1\r\nhost: c.example')), 421)
  })
  await whoami({ allowedHosts: '*' }, async (port) => assert.equal(statusOf(await raw(port, 'GET /whoami HTTP/1.1\r\nhost: c.example')), 200))
})

test('serve with an origin ignores Host and refuses an absolute request target', async () => {
  await whoami({ origin: 'https://app.co' }, async (port) => {
    assert.match(await raw(port, 'GET /whoami HTTP/1.1\r\nhost: evil.example'), /<https:\/\/app\.co\/whoami>/)
    assert.equal(statusOf(await raw(port, 'GET m://x/whoami HTTP/1.1\r\nhost: x')), 400)
  })
})

test('an encoded separator does not leave the path that the middleware checks', async () => {
  const h = createHandler({ routes: [], middleware: () => new Response('refused', { status: 403 }) })
  const s = serve(h, { root, port: 0 })
  await once(s, 'listening')
  try {
    for (const path of ['/assets/..%2Findex', '/assets/..%2findex.html', '/.well-known/..%2Findex', '/assets/..%5Cindex']) {
      const answer = await raw(s.address().port, `GET ${path} HTTP/1.1\r\nhost: localhost`)
      assert.equal(statusOf(answer), 404, path)
    }
    assert.equal(statusOf(await raw(s.address().port, 'GET /index HTTP/1.1\r\nhost: localhost')), 403)
  } finally {
    s.close()
  }
})

test('an action body over the limit without content-length answers 413', async () => {
  const status = await new Promise((resolve, reject) => {
    const req = httpRequest(base + '/_action/shop/1/echo', { method: 'POST', headers: { 'content-type': 'application/json' } }, (res) => {
      resolve(res.statusCode)
      req.destroy()
    })
    req.on('error', reject)
    const chunk = Buffer.alloc(1024 * 1024, 32)
    for (let i = 0; i < 12; i++) req.write(chunk)
  })
  assert.equal(status, 413)
})
