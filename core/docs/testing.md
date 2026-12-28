# Tests: `pragma test`

`pragma check` proves that the code follows the rules. `pragma test` proves that `load`, actions, endpoints, middleware and Worker events do what the user asked. Write tests only when the user asks for them.

`tests/book.test.js`:
```js
import { assert, start, test } from 'pragma/test'

test('books a table', async () => {
  const app = await start()
  const reply = await app.call('/book', 'book', { day: '2026-12-31', seats: 4 })
  assert.equal(reply.result.id, 1)
  const page = await app.load('/book')
  assert.equal(page.data.bookings.length, 1)
})

test('refuses nine seats', async () => {
  const app = await start()
  const reply = await app.call('/book', 'book', { day: '2026-12-31', seats: 9 })
  assert.equal(reply.status, 422)
  assert.deepEqual(reply.error.fields, { seats: 'max' })
})
```

- Test files are `tests/**/*.test.js`. `pragma test book` runs the files whose path contains `book`. `--json` prints `{ ok, passed, failed, skipped, failures }`, each failure with `name`, `file`, `line`, `message`, `expected` and `actual`.
- The command builds the app, then runs each file in its own process with the Node test runner. It needs Node 22.15 or newer. Install nothing.
- A request goes through the real server code: middleware, `inputs`, cookies, redirects, errors. No port, no browser.

## `start({ env, origin })`

Each `start()` gives an app with empty storage and its own cookies.

| Member | Result |
|---|---|
| `load(path)` | `{ status, data, error, redirect }` |
| `call(path, action, input)` | `{ status, result, error, redirect }`. `input` can hold `File` values. For an NDJSON action, `result` is the array of lines. |
| `request(path, init)` | The `Response` of a page or an endpoint. Redirects are not followed. |
| `cookies` | `get(name)`, `set(name, value)`, `delete(name)`. Cookies the app sets are sent with the next request. |
| `env` | The bindings and variables the server receives. |
| `scheduled({ cron, time })`, `email(message)`, `queue(bodies)` | Runs the event of `routes/_worker.server.js`. |

- `error` and `redirect` are values, not exceptions. Work given to `waitUntil` ends before the call returns.
- `DB` is an in-memory SQLite with the D1 interface. It runs `migrations/*.sql` in name order, or `schema.sql` when there is no `migrations/`. `KV` and `FILES` are in memory (no expiration, no ranges).
- Give secrets, variables and other bindings in `env`: `start({ env: { API_KEY: 'test' } })`.
- Replace calls to other services: `mock.method(globalThis, 'fetch', async () => Response.json({ ok: true }))`.
- `pragma/test` also exports `mock`, `before`, `after`, `beforeEach` and `afterEach`. `assert` is the strict `node:assert`.
- Module state (a top-level `Map` in a `.server.js`) is shared by all the tests of one file.
- A test can import pure functions from `utils/` and `.server.js` helpers.
