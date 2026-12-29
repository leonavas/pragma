import { existsSync, readFileSync, readdirSync } from 'node:fs'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'
import { pack } from '../upload.js'
import { createStatic } from './node.mjs'

export { test, mock, before, after, beforeEach, afterEach } from 'node:test'
export { strict as assert } from 'node:assert'

const ORIGIN = 'https://app.test'
const bytesOf = async (value) => (value == null ? new Uint8Array() : new Uint8Array(await new Response(value).arrayBuffer()))

function sqlValue(value) {
  if (value === undefined) throw new TypeError('D1 does not take undefined: bind null')
  return typeof value === 'boolean' ? Number(value) : value instanceof ArrayBuffer ? new Uint8Array(value) : value
}

function createDatabase(sqlite) {
  const total = sqlite.prepare('SELECT total_changes() AS changes, last_insert_rowid() AS id')
  function execute(sql, params) {
    const before = total.get().changes
    const values = params.map(sqlValue)
    const numbered = /\?\d/.test(sql)
    const statement = sqlite.prepare(sql)
    const rows = numbered ? statement.all(Object.fromEntries(values.map((value, i) => [`?${i + 1}`, value]))) : statement.all(...values)
    const { changes, id } = total.get()
    return { success: true, results: rows.map((row) => ({ ...row })), meta: { changes: changes - before, last_row_id: id } }
  }
  const prepare = (sql, params = []) => ({
    bind: (...values) => prepare(sql, values),
    execute: () => execute(sql, params),
    all: async () => execute(sql, params),
    run: async () => execute(sql, params),
    first: async (column) => {
      const row = execute(sql, params).results[0] ?? null
      return column && row ? row[column] : row
    },
    raw: async () => execute(sql, params).results.map((row) => Object.values(row)),
  })
  return {
    prepare: (sql) => prepare(sql),
    async exec(sql) {
      sqlite.exec(sql)
    },
    async batch(statements) {
      sqlite.exec('BEGIN')
      try {
        const results = statements.map((statement) => statement.execute())
        sqlite.exec('COMMIT')
        return results
      } catch (err) {
        sqlite.exec('ROLLBACK')
        throw err
      }
    },
  }
}

function schemaFiles(root) {
  const folder = join(root, 'migrations')
  if (existsSync(folder)) return readdirSync(folder).filter((name) => name.endsWith('.sql')).sort().map((name) => join(folder, name))
  return [join(root, 'schema.sql')].filter((file) => existsSync(file))
}

async function openDatabase(root) {
  const { DatabaseSync } = await import('node:sqlite')
  const sqlite = new DatabaseSync(':memory:')
  for (const file of schemaFiles(root)) {
    try {
      sqlite.exec(readFileSync(file, 'utf8'))
    } catch (err) {
      throw new Error(`${file}: ${err.message}`)
    }
  }
  return createDatabase(sqlite)
}

function listKeys(items, { prefix = '' } = {}) {
  return [...items.keys()].filter((key) => key.startsWith(prefix)).sort()
}

function createKv() {
  const items = new Map()
  return {
    async get(key, options) {
      if (!items.has(key)) return null
      const type = typeof options === 'string' ? options : options?.type ?? 'text'
      const response = new Response(items.get(key))
      if (type === 'arrayBuffer') return response.arrayBuffer()
      return type === 'stream' ? response.body : response[type]()
    },
    async put(key, value) {
      items.set(key, await bytesOf(value))
    },
    async delete(key) {
      items.delete(key)
    },
    async list(options) {
      return { keys: listKeys(items, options).map((name) => ({ name })), list_complete: true }
    },
  }
}

function createFiles() {
  const items = new Map()
  const head = (key, item) => ({ key, size: item.bytes.byteLength, httpMetadata: item.httpMetadata, customMetadata: item.customMetadata, httpEtag: `"${key}"` })
  const read = (key, item) => {
    const response = new Response(item.bytes)
    return { ...head(key, item), body: response.body, arrayBuffer: () => response.arrayBuffer(), text: () => response.text(), json: () => response.json(), blob: () => response.blob() }
  }
  const find = (key, view) => (items.has(key) ? view(key, items.get(key)) : null)
  return {
    get: async (key) => find(key, read),
    head: async (key) => find(key, head),
    async put(key, value, { httpMetadata = {}, customMetadata = {} } = {}) {
      items.set(key, { bytes: await bytesOf(value), httpMetadata, customMetadata })
      return find(key, head)
    },
    async delete(keys) {
      for (const key of [keys].flat()) items.delete(key)
    },
    async list(options) {
      return { objects: listKeys(items, options).map((key) => find(key, head)), truncated: false }
    },
  }
}

function createCookies() {
  const jar = new Map()
  return {
    get: (name) => jar.get(name),
    set: (name, value) => void jar.set(name, encodeURIComponent(value)),
    delete: (name) => void jar.delete(name),
    header: () => [...jar].map(([name, value]) => `${name}=${value}`).join('; '),
    store(lines) {
      for (const line of lines) {
        const [pair, ...attributes] = line.split(';').map((part) => part.trim())
        const at = pair.indexOf('=')
        const gone = attributes.some((part) => {
          const [name, value = ''] = part.split('=')
          return (/^max-age$/i.test(name) && Number(value) <= 0) || (/^expires$/i.test(name) && new Date(value) <= new Date())
        })
        if (gone) jar.delete(pair.slice(0, at))
        else jar.set(pair.slice(0, at), pair.slice(at + 1))
      }
    },
  }
}

const parseBody = (text) => {
  try {
    return JSON.parse(text)
  } catch {
    return text || null
  }
}

export async function start({ env: given = {}, origin = ORIGIN } = {}) {
  const root = process.cwd()
  const { PRAGMA_TEST_OUT: out } = process.env
  if (!out || !existsSync(join(out, 'server/worker.js'))) throw new Error('start() needs an app with a .server.js, run by `pragma test`')
  const { default: worker } = await import(pathToFileURL(join(out, 'server/worker.js')).href)
  const env = {
    PRAGMA_LOG_LEVEL: 'error',
    DB: 'DB' in given ? undefined : await openDatabase(root),
    KV: createKv(),
    FILES: createFiles(),
    ...given,
    ASSETS: createStatic(join(out, 'client')),
  }
  globalThis[Symbol.for('pragma.env')] = env
  const cookies = createCookies()

  async function inContext(run) {
    const pending = []
    const result = await run({ waitUntil: (promise) => void pending.push(promise) })
    for (const promise of pending) await promise
    return result
  }

  async function request(path, { headers, ...init } = {}) {
    const url = new URL(path, origin)
    const sent = new Headers({ accept: 'text/html', 'sec-fetch-site': 'same-origin', ...Object.fromEntries(new Headers(headers)) })
    const cookie = cookies.header()
    if (cookie && !sent.has('cookie')) sent.set('cookie', cookie)
    return inContext(async (ctx) => {
      const response = await worker.fetch(new Request(url, { ...init, headers: sent, redirect: 'manual' }), env, ctx)
      cookies.store(response.headers.getSetCookie())
      return response
    })
  }

  async function answer(response, key) {
    const { status } = response
    const text = await response.text()
    if ((response.headers.get('content-type') ?? '').includes('ndjson')) {
      return { status, [key]: text.split('\n').filter((line) => line.trim()).map((line) => JSON.parse(line)), error: null, redirect: null }
    }
    const body = parseBody(text)
    const redirect = body?.redirect?.location && Object.keys(body).length === 1 ? body.redirect : null
    if (redirect) return { status, [key]: null, error: null, redirect }
    if (!response.ok) return { status, [key]: null, error: body?.error ?? body, redirect: null }
    return { status, [key]: key === 'data' ? body?.data ?? null : body, error: null, redirect: null }
  }

  function fire(name, source) {
    if (!worker[name]) throw new Error(`routes/_worker.server.js does not export ${name}`)
    return inContext((ctx) => worker[name](source, env, ctx))
  }

  const inside = (prefix, path) => {
    const url = new URL(path, origin)
    return prefix + url.pathname.replace(/\/$/, '') + url.search
  }

  return {
    env,
    cookies,
    request,
    load: async (path) => answer(await request(inside('/_data', path), { headers: { accept: 'application/json' } }), 'data'),
    async call(path, action, input) {
      const { pathname } = new URL(path, origin)
      const { body, headers } = pack(input)
      return answer(await request(`/_action${pathname.replace(/\/$/, '')}/${action}`, { method: 'POST', body, headers: { accept: 'application/json', ...headers } }), 'result')
    },
    scheduled: ({ cron = '* * * * *', time = new Date() } = {}) => fire('scheduled', { cron, scheduledTime: Number(time), noRetry() {} }),
    email: (message) => fire('email', message),
    queue: (bodies, queue = 'test') =>
      fire('queue', {
        queue,
        messages: bodies.map((body, i) => ({ id: String(i), body, attempts: 1, timestamp: new Date(), ack() {}, retry() {} })),
        ackAll() {},
        retryAll() {},
      }),
  }
}
