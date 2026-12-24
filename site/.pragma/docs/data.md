# Data: load, server actions, skeleton, SSR, middleware, endpoints

| File | Export | Purpose |
|---|---|---|
| `x.server.js` | `load(context)` | Return value becomes `data` in HTML and page `<script>`. |
| `x.server.js` | `actions.name({ input, ...context })` | Invoked via `call('name', input)` or `stream('name', input)` from `'pragma'`. |
| `x.server.js` | `ssr = true` | Renders `data` into the first HTML (SEO, link previews, LCP). |
| `x.server.js` without `x.html` | `GET`, `POST`, `PUT`, `PATCH`, `DELETE` | Endpoint: returns a `Response` (files, streams, webhooks, WebSockets). |
| `routes/_middleware.server.js` | `handle({ ...context, next })` | Runs before every request. |
| `routes/_worker.server.js` | `scheduled`, `queue`, `email`, `tail`, classes | Extra Cloudflare Workers handlers and Durable Object / entrypoint exports. |
| `_name.server.js` | helpers | Private to the folder; imported only by `.server.js` files. |

`routes/shop/[id].server.js`:
```js
import { findProduct } from './_catalog.server.js'

const likes = new Map()

export async function load({ params }) {
  return { product: findProduct(params.id) }
}

export const actions = {
  async like({ params, log }) {
    const total = (likes.get(params.id) ?? 0) + 1
    likes.set(params.id, total)
    log.info('product liked', { 'product.id': params.id })
    return { likes: total }
  },
}
```

`<script>` of `routes/shop/[id].html`:
```html
<script>
  import { data, params, call, log } from 'pragma'

  let sending = false
  let error = ''

  async function like() {
    sending = true
    try {
      data.product.likes = (await call('like')).likes
    } catch (failure) {
      log.error('product like failed', { 'product.id': params.id, 'exception.message': failure.message })
      error = 'Could not save right now.'
    } finally {
      sending = false
    }
  }
</script>
```

- `data` is reactive: assigning `data.product.likes` updates the page.
- `call` and `stream` run an action of the current page's `.server.js`. A component that calls `call('like')` needs `like` in the actions of every route that shows it (`js/unknown-action`).

## Action requests: same origin, JSON only

`POST /_action/...` (`call` and `stream`) is protected against CSRF with no config:

- 403: `Sec-Fetch-Site` is `cross-site` or `same-site` (`same-origin` and `none` pass). Without that header: an `Origin` whose host is not the request host, so a proxy must keep `Host` (nginx `proxy_set_header Host $host;`).
- 415: `Content-Type` is not `application/json`. A raw client must send it: `curl -X POST -H 'content-type: application/json' -d '{"qty":2}' $URL/_action/shop/7/like`.
- A request without both headers (curl, scripts, agents) passes. Authenticate it in middleware or in the action.
- Endpoints are not checked: check `Origin` yourself in an endpoint that writes.

## Server context

`load`, actions, endpoints, and middleware receive one context object:

| Key | Value |
|---|---|
| `request` | The `Request`. |
| `url` | Page URL as a `URL`. For `/_data` and `/_action` requests it is the page path, not the internal path. |
| `params`, `query` | Route params and query, as strings. |
| `env`, `db`, `kv`, `files` | Bindings and secrets (`cli.md`, Deploy). |
| `log` | Server logger (`logs.md`). |
| `cookies` | `get(name)`, `getAll()`, `set(name, value, options)`, `delete(name, options)`. |
| `locals` | Object for the request. Middleware fills it (`locals.user`); `load` and actions read it. |
| `setHeaders({ name: value })` | Adds response headers. Use `cookies.set` for cookies. |
| `waitUntil(promise)` | Work after the response (email, audit). Workers: `ctx.waitUntil`. Node: runs in the background and logs a rejection. |

`cookies.set` defaults: `path: '/'`, `httpOnly: true`, `sameSite: 'lax'`, `secure: true` (not on plain `http://localhost`). Options: `maxAge` (seconds), `expires`, `path`, `domain`, `httpOnly`, `secure`, `sameSite`, `partitioned`. `__Host-` names always get `Secure` and `Path=/` and reject `domain`. Cookies and headers also apply to a `Response` you return.

## Redirects and errors

```js
import { redirect, error } from 'pragma/server'

export async function load({ locals, params }) {
  if (!locals.user) redirect(303, '/login')
  const order = await findOrder(params.id)
  if (!order) error(404, 'Order not found')
  return { order }
}
```

- `redirect(status, location)`: status 301, 302, 303, 307, or 308. Use 303 after an action.
- `error(status, body)`: status 400-599. `body` is a message string or an object with `message`.
- Both throw. Use them in `load`, actions, endpoints, and middleware. `'pragma/server'` works only in `.server.js` files.

| Request | `redirect` | `error` |
|---|---|---|
| Page load (`/_data`) or `call()` (`/_action`) | HTTP 200 `{"redirect":{"status":303,"location":"/x"}}`; the browser navigates. | Its status with `{"error": body}`; `page.error` or `call()` throws. |
| Full page (SSR or prebuilt page behind middleware) | Real 30x with `Location`. | SSR page: its status with `page.error`. Otherwise 404 serves `_404.html`, other statuses a plain text response. |
| Endpoint | Real 30x with `Location`. | Its status with `{"error": body}`. |

## Middleware

`routes/_middleware.server.js` (one per app) runs before every request: pages (also prebuilt ones), `/_data`, `/_action`, and endpoints. It does not run for `/assets/*`, `/_pragma/*`, `/_otel`, a GET/HEAD for `/.well-known/*` or a file from `public/`, and an action request refused with 403 or 415.

```js
import { redirect } from 'pragma/server'
import { findSession } from './_session.server.js'

export async function handle({ url, cookies, locals, env, next }) {
  locals.user = await findSession(env, cookies.get('__Host-session'))
  if (url.pathname.startsWith('/app') && !locals.user) redirect(303, '/login')
  const response = await next()
  response.headers.set('x-frame-options', 'DENY')
  return response
}
```

- `next()` returns the `Response`. Return it, change it, or return another `Response`.
- Check `url.pathname` to choose the protected paths. `url` is the page path also for `/_data` and `/_action`.
- A redirect also works for client navigation: the address bar shows `/login`.

## Worker exports

On Cloudflare Workers, export Durable Object classes, `WorkerEntrypoint` / `WorkflowEntrypoint` subclasses, or non-`fetch` handlers (`scheduled`, `queue`, `email`, `tail`) from `routes/_worker.server.js`:

```js
export class MailboxRoom {
  constructor(state, env) {
    this.state = state
    this.env = env
  }
}

export async function scheduled(controller, env, ctx) {
  ctx.waitUntil(cleanup(env))
}

export async function email(message, env, ctx) {
  ctx.waitUntil(ingest(message, env))
}
```

- pragma owns `fetch`: exporting `default` or `fetch` from `routes/_worker.server.js` is an `app/worker` error.
- Non-handler named exports (Durable Objects, entrypoints) are re-exported from `dist/server/worker.js`; handler exports (`scheduled`, `queue`, `email`, `tail`) are attached to its default export alongside `fetch`.

## Endpoints

A `.server.js` without a sibling `.html` is an endpoint. `routes/files/[name].server.js` serves `/files/:name` with the same param rules as pages.

```js
import { error } from 'pragma/server'

export async function GET({ params, files, request }) {
  if (!files) error(503, 'File storage unavailable')
  const ranged = request.headers.has('range')
  const file = await files.get(params.name, ranged ? { range: request.headers } : undefined)
  if (!file) error(404, 'File not found')
  const headers = new Headers({
    'content-type': file.httpMetadata?.contentType ?? 'application/octet-stream',
    'accept-ranges': 'bytes',
    'etag': file.httpEtag
  })
  if (ranged && file.range) {
    const { suffix, offset, length } = file.range
    const start = typeof suffix === 'number' ? Math.max(0, file.size - suffix) : (offset ?? 0)
    const count = length ?? file.size - start
    headers.set('content-range', `bytes ${start}-${start + count - 1}/${file.size}`)
    headers.set('content-length', String(count))
    return new Response(file.body, { status: 206, headers })
  }
  headers.set('content-length', String(file.size))
  return new Response(file.body, { headers })
}
```

- A video or audio file needs this endpoint on Workers: Safari plays media only with `206` answers, and Workers static assets ignore `Range`. Each range form matters: `bytes=0-`, `bytes=100-199`, and the suffix `bytes=-500`.
- Export only uppercase method handlers. `HEAD` uses `GET` without a body. Other methods get 405 with `Allow`.
- Every handler returns a `Response`: binary bodies, `206` ranges, `ReadableStream` streams, redirects.
- WebSocket: return `new Response(null, { status: 101, webSocket: client })` from `GET`. Only on Workers (`wrangler dev`, deploy), not on Node (`pragma dev`, `pragma serve`).
- Do not create `/api/...` routes or endpoints for page data or writes from your pages: use `load` and actions. `Response.json(...)` gives the warning `app/endpoint-json`.

## Errors and redirects in the page

| Server result | `call` | `stream` | `load` |
|---|---|---|---|
| Value | Resolves to it | Yields it once | `data` |
| Error (4xx/5xx) | Throws `ActionError` | Throws `ActionError` | `page.error` (`status` + body fields) |
| Redirect | Navigates (new history entry), resolves to `undefined` | Navigates, yields nothing | Navigates, replaces the history entry |
| A deploy removed the action, or its chunk (`deploys.md`) | Reloads into the new build and replays the event: the promise never settles | Same | Reloads into the new build |

`ActionError` is an `Error` with `status` (HTTP status) and `body` (the error body the server sent, or its text). `message` is `body.message` when present.

When that reload is refused (one per new build), `call` and `stream` throw `StaleError` (`code: 'stale'`) and the update notice shows: "the app was updated", not "no connection" (`deploys.md`).

```js
async function book(day) {
  try {
    await call('book', { day })
  } catch (failure) {
    if (failure.status === 409) taken = failure.body.slots
    else error = failure.message
  }
}
```

- Do not read the result after a redirecting action: the navigation comes first.
- Show `page.error.message`; branch on `page.error.status` (`<if $notFound>` with `const notFound = () => page.error?.status === 404`).

## Streaming (NDJSON)

An action can return a `Response`. Its body and headers reach the client untouched, so a `ReadableStream` streams chunk by chunk:

```js
export const actions = {
  async chat({ input, env }) {
    const lines = await startAnswer(env, input.text)
    return new Response(lines, { headers: { 'content-type': 'application/x-ndjson' } })
  },
}
```

With `application/x-ndjson` (one JSON value per line), read it with `stream`:

```js
import { stream } from 'pragma'

let messages = []
let controller = null

async function send(text) {
  messages.push({ role: 'user', text }, { role: 'assistant', text: '' })
  const reply = messages.at(-1)
  controller = new AbortController()
  try {
    for await (const chunk of stream('chat', { text }, { signal: controller.signal })) {
      if (chunk.type === 'delta') reply.text += chunk.text
    }
  } catch (failure) {
    if (failure.name !== 'AbortError') reply.text = failure.message
  } finally {
    controller = null
  }
}

const stop = () => controller?.abort()
```

- Each line arrives as the server writes it; `stream` joins lines split across chunks.
- Read the item back from state (`messages.at(-1)`) before writing to it: the object you pushed is not reactive.
- `controller.abort()` stops the request and throws `AbortError` in the loop. `break` also stops it.
- A JSON response (not NDJSON) yields its value once, or navigates if it is a redirect.

## Skeleton (page with `load`, without `ssr`)

```html
<h1 class="text-3xl font-semibold">Shop</h1>
<if page.loading>
  <ul aria-busy="true" aria-label="Loading products">
    <li class="skeleton h-48 rounded-2xl"></li>
  </ul>
</if>
<else-if page.error>
  <p role="alert">{page.error.message}</p>
</else-if>
<else>
  <ul>
    <for p in data.products key=p.id>
      <li class="card">{p.name}</li>
    </for>
  </ul>
</else>
```

Keep titles, back links, and filters outside `<if page.loading>`. Match the skeleton shape to the final content.

## Prebuilt HTML and SSR

Page and component scripts run once outside the browser, so the first HTML already has their initial `let`s, props, derived values, and the `<if>`/`<for>` blocks they decide (layout included):

- **Default (no `ssr`)**: at `pragma build`, without a request. The first paint is the same as after boot; the browser renders the skeleton and what depends on `data`.
- **`ssr = true`**: on the server, once per request. Use it when crawlers, link previews, or data-bound `<head>`/JSON-LD tags need server data (`routes.md`).

| In a page or component script | At build | With `ssr` |
|---|---|---|
| Top-level `let`, props, derived functions, slot content | Rendered | Rendered |
| `data`, `layout`, `params`, `query`, `page`, and the bindings that read them | Left to the browser | Rendered, read-only |
| `shared`, `call`, `stream`, `navigate`, `open`, `close`, `confirm`; top-level `window`, `document`, `localStorage`; imports of `.pragma/`; a prop passed from a store | Script deferred | Script deferred |
| `Date`, `Math.random()`, `toLocaleString()`, `localeCompare()` | Script deferred (the value changes per visit and locale) | Runs on the server |
| Imports of npm packages | Run; deferred if the package throws (DOM, `window`) | Run; deferred if the package throws |
| `mount(el)`, events | Browser only | Browser only |

A deferred script runs only in the browser: its `$x` bindings fill at boot and the rest of the page stays rendered. To get a value into the first paint, keep it in a top-level `let` or a prop. Keep browser-only code in `mount(el)` and actions.

An `ssr` route that only reads `data`, `params`, `query`, `layout` and `page` (no script, `@event`, `:model`, store or overlay, layout included) ships no JS (`performance.md`). The server renders all of it, `page.error` included. A path that is not in `data` is a server error on that route, so return every key the page reads (`{ article: null }`).

## Rules

- Throwing in `load` sets `page.error` and returns HTTP 500. Use `error(404, 'message')` for another status, or return `{ product: null }` for not-found states.
- Put every write and every secret-using operation in a server action. Update `data` or a `let` after the call.
- Read `data` inside functions only (`js/top-level-data`). Without `ssr`, `data` is undefined until `load` finishes.
- Load data from `fetch` with secrets from `env`, a database via `env`, or `import products from './_products.json' with { type: 'json' }`.
- Do not fetch data in `mount` or client actions. Do not return secrets from `load`. `env` exists only on the server.
- Put auth checks in `routes/_middleware.server.js` and keep the user in `locals`. Store sessions in `__Host-` cookies.
