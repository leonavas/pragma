# Data: load, server actions, skeleton, SSR, middleware, endpoints

| File | Export | Purpose |
|---|---|---|
| `x.server.js` | `load(context)` | Return value becomes `data` in HTML and page `<script>`. |
| `x.server.js` | `actions.name({ input, ...context })` | Invoked via `call('name', input)` or `stream('name', input)` from `'pragma'`. |
| `x.server.js` | `inputs.name` | What the action accepts. The server refuses anything else (see Action inputs). |
| `x.server.js` | `ssr = true` | Renders `data` into the first HTML (SEO, link previews, LCP). |
| `x.server.js` without `x.html` | `GET`, `POST`, `PUT`, `PATCH`, `DELETE` | Endpoint: returns a `Response` (files, streams, webhooks, WebSockets). |
| `routes/_middleware.server.js` | `handle({ ...context, next })` | Runs before every request. |
| `routes/_worker.server.js` | `scheduled`, `email`, `queue`, classes | Cron, e-mail, queues, Durable Objects (see Worker events). |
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

## Action inputs

`export const inputs` declares the input of each action, with the names of the HTML constraint attributes. The server checks it before the action runs, so the action does not check types by hand.

`routes/book/index.server.js`:
```js
export const inputs = {
  book: {
    day: { type: 'date', required: true },
    seats: { type: 'number', min: 1, max: 8, step: 1, required: true },
    note: { maxlength: 500 },
    photo: { type: 'file', accept: 'image/*', maxsize: 5_000_000 },
  },
}

export const actions = {
  async book({ input, db }) {
    return db.get('INSERT INTO bookings (day, seats) VALUES (?, ?) RETURNING id', input.day, input.seats)
  },
}
```

`routes/book/index.html`:
```html
<script>
  import { call } from 'pragma'

  let problems = {}

  async function book(event) {
    try {
      await call('book', event.target)
    } catch (failure) {
      problems = failure.body?.fields ?? {}
    }
  }
</script>
<form toolname="book_table" tooldescription="Book a table for a given day" @submit="book">
  <label>Day <input name="day" type="date" required></label>
  <label>Seats <input name="seats" type="number" min="1" max="8" required></label>
  <button>Book</button>
</form>
```

| Rule | Applies to |
|---|---|
| `type` | `text` (default), `email`, `url`, `date`, `time`, `datetime-local`, `number`, `checkbox`, `file`, `object`. |
| `required: true` | Any field. A field is optional without it. A required `checkbox` must be checked. |
| `min`, `max` | Numbers and dates. `step: 1` accepts only whole numbers. |
| `minlength`, `maxlength`, `pattern` | Text. `pattern` must match the whole value. |
| `options: ['a', 'b']` | The value must be in the list. |
| `multiple: true` | The value is an array, at most 100 items (10 files). `multiple: 5` sets the limit. |
| `accept`, `maxsize` | Files. `maxsize` is in bytes (default 10 MB). |
| `fields: { … }` | The fields of an `object`. Without it, any object passes. |

- `call('book', event.target)` sends the fields of the form: a number field arrives as a number, a checkbox as a boolean. A plain object works too.
- An optional field without a value is not in `input` (`[]` with `multiple`, `false` for a `checkbox`, `''` for an empty text field). A field that is not declared is dropped.
- Wrong input answers 422. `call` throws an `ActionError` with `body.fields`: the path of each wrong field and the rule it breaks (`{ seats: 'max', 'items.0.id': 'required' }`; `type` when the value has another type). Write the text for the user in the page.
- `pragma check` compares the contract with each `call()` and with the fields of the form it sends (`js/action-input`).
- The JSON of an action can have up to 10 MB; a larger body answers 413. Send files in a `file` field.
- An action without `inputs` gets the JSON as the client sent it. Declare `inputs` for every action that reads `input`.
- The contract checks the shape. Check permissions and what is in the database in the action.

## File upload

Declare a field with `type: 'file'` and send the form, or an object with a `File`. The action receives a `File`:

```js
async function attach(event) {
  const [photo] = event.target.files
  await call('attach', { photo }, { progress: ratio => { sent = ratio } })
}
```

```js
export const inputs = { attach: { photo: { type: 'file', accept: 'image/*', required: true } } }

export const actions = {
  async attach({ input, files }) {
    const key = crypto.randomUUID()
    await files.put(key, input.photo.stream(), { httpMetadata: { contentType: input.photo.type } })
    return { key }
  },
}
```

- `call(name, input, { signal, progress })`: `signal` cancels the request, `progress` receives a number from 0 to 1.
- Do not send files as base64 and do not write an endpoint for them. An endpoint has no CSRF protection.
- An action with no `file` field refuses files (415). Files over the declared total answer 413.
- `accept` compares the type and the name that the browser sends. Do not trust them as proof of the content.
- The Worker keeps the files of a request in memory (128 MB for the isolate). For larger files, sign an R2 upload URL in an action.

## Action requests: same origin, JSON or declared files

`POST /_action/...` (`call` and `stream`) is protected against CSRF with no config:

- 403: `Sec-Fetch-Site` is `cross-site` or `same-site` (`same-origin` and `none` pass). Without that header: an `Origin` whose host is not the request host, so a proxy must keep `Host` (nginx `proxy_set_header Host $host;`).
- 415: `Content-Type` is not `application/json`, or `multipart/form-data` from `call` (it sends the header `x-pragma-action`, which another site cannot send without a preflight). A raw client must send it: `curl -X POST -H 'content-type: application/json' -d '{"qty":2}' $URL/_action/shop/7/like`.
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
| Full page (SSR or prebuilt page behind middleware) | Real 30x with `Location`. | SSR page: its status with `page.error`. Otherwise 404 serves `_404.html`, other statuses `_error.html`, or plain text without it (`routes.md`). |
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
- Check `url.pathname` to choose the protected paths. `url` is the page path also for `/_data` and `/_action`, in one spelling: `//admin`, `/%61dmin` and `/admin/` all arrive as `/admin`. A `%2F` inside a segment stays `%2F`.
- Do not check `request.url`: it is the address as the client wrote it.
- A redirect also works for client navigation: the address bar shows `/login`.

## Security headers

Every response has `x-content-type-options: nosniff`. HTML also has `referrer-policy: strict-origin-when-cross-origin` and `x-frame-options: SAMEORIGIN`. A header that the middleware sets wins. To let another site show the app in a frame, set `content-security-policy: frame-ancestors https://other.example` in the middleware: `x-frame-options` is then not sent. An endpoint gets only `nosniff`. An app with no server code (`dist/client/` on a static host) sends the headers of its host.

`"csp"` in `pragma.json` turns on a Content Security Policy (`structure.md`).

## Worker events

`routes/_worker.server.js` holds what Cloudflare calls without a page: cron, e-mail, queues and classes. Do not write a `worker.js` around `dist/`.

```js
import { DurableObject } from 'cloudflare:workers'

export class Room extends DurableObject {}

export async function scheduled({ cron, db, log }) {
  await db.run('DELETE FROM sessions WHERE expires_at < unixepoch()')
  log.info('sessions purged', { cron })
}
```

| Export | Receives, with `env`, `db`, `kv`, `files`, `log`, `waitUntil` |
|---|---|
| `scheduled` | `cron`, `time` (a `Date`), `controller` |
| `email` | `message` |
| `queue` | `batch` |
| A class | Durable Object, `WorkerEntrypoint` or Workflow, exported by name |

- An error is logged and thrown again, so Cloudflare marks the run as failed or sends the message again.
- `fetch` is not allowed here: use pages, endpoints and the middleware.
- Add the matching `triggers`, `queues`, `durable_objects` and `migrations` to the root `wrangler.jsonc` (`cli.md`).
- They run only on Workers. Run one in `pragma test` (`testing.md`), or with `npx wrangler@4 dev --test-scheduled`.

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

- Throwing in `load` sets `page.error` and returns HTTP 500. The browser gets `Internal error` and the log gets the real message (`pragma dev` shows it in both). For text that the user must read, use `error(status, 'message')`, also in actions and endpoints. Use `error(404, 'message')` for another status, or return `{ product: null }` for not-found states.
- Put every write and every secret-using operation in a server action. Update `data` or a `let` after the call.
- Read `data` inside functions only (`js/top-level-data`). Without `ssr`, `data` is undefined until `load` finishes.
- Load data from `fetch` with secrets from `env`, a database via `env`, or `import products from './_products.json' with { type: 'json' }`.
- Do not fetch data in `mount` or client actions. Do not return secrets from `load`. `env` exists only on the server.
- Put auth checks in `routes/_middleware.server.js` and keep the user in `locals`. Store sessions in `__Host-` cookies.
