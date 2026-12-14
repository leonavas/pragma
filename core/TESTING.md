# pragma tests

> **When to run:** automated tests do not run on every change. Agents run them only when they
> recommend it and the author accepts. Exception: tests the request itself asked to create or fix.

Run from `core/cli/` with `cargo xtask test [target]`:

| Target | Runs |
|---|---|
| `quick` (default) | `rust` + `server` |
| `rust` | crates: css, jslint, compiler (incl. a11y), cli |
| `server` | handler, SSR, OTel logs, Node adapter |
| `client` | directives, router, loader, stores (Chromium) |
| `overlays` | modal, alert, dropdown, back, scroll lock (Chromium and Firefox) |
| `e2e` | full example app under `pragma serve` and `pragma dev` |
| `all` | all of the above except `packages` |
| `packages` | **opt-in, not in `all`**: compiler with real npm packages (date-fns, @date-fns/tz, es-toolkit, valibot, fuse.js, chart.js, dayjs, lodash). Prod: `check --strict`, deterministic `build` (two clean builds identical), 1 entry per package in `assets/npm/`, exact per-page `modulepreload`, gzip caps per page, tree-shaking, lodash shared once. Chromium and Firefox under `pragma serve` and `pragma dev`: values, interactions (chart update, valibot, fuse, debounce, pt-BR + time zone, dayjs plugin), zero errors. Dev live reload: new import, `npm install` via `package.json`, error overlay and recovery. Rejections (`js/import`, `app/package`). Needs network the first time |

- Implemented in `core/cli/xtask/` (standard `cargo xtask`; alias in `core/cli/.cargo/config.toml`).
- First browser test run installs Playwright in `~/.cache/pragma-tools` (outside the repo) and
  browsers in `~/.cache/ms-playwright`. `PRAGMA_TOOLS_DIR` overrides the folder.
- `e2e` and `packages` build `pragma` to `<target dir>/release/pragma` (`/work/cargo-target/pragma` locally, see `core/cli/.cargo/config.toml`) and use that binary.
- `packages` lives in `core/cli/xtask/packages/`: fixture app (`app/`, versions pinned in
  `package-lock.json`) and `packages.test.mjs`. `node_modules` is fetched with `npm ci` the first
  time into `~/.cache/pragma-tools/packages/<lockfile hash>/`, with a private npm cache (`npm-cache/`)
  that also holds `ms`, installed with `npm install --offline` by the live reload test; changing the
  lockfile refetches. `BROWSERS=chromium` limits the browsers.

Manual testing:

```sh
cd core/example
pragma dev            # http://127.0.0.1:5180, live reload
pragma check --strict # errors + accessibility warnings
pragma build && pragma serve
```

## Mobile performance

The Build workflow compares the Linux binary with the latest stable release when
`core/runtime`, `core/cli`, `core/starter`, `core/bench` or the performance workflow changes.
Run Build manually to repeat the comparison. Release runs it before publishing.
Neither `pragma build` nor `pragma check` starts a browser.

For a local comparison, use Node 22.19 or newer and two release binaries.
Pass the stable binary first. From the repository root, run

```sh
cd core/bench
npm ci --ignore-scripts
node_modules/.bin/puppeteer browsers install chrome
node run.mjs "$STABLE" "$CANDIDATE"
node report.mjs
```

Each binary creates a fresh app with its embedded runtime, builds the same fixtures
and serves the production output. The runner alternates order between rounds on
the same machine. It runs three rounds by default. Set `ROUNDS=5` to investigate
an apparent regression. The lockfile pins Lighthouse and Puppeteer's Chrome version.

| Scenario | Work after load |
|---|---|
| Landing with video | Play a local clip, then navigate to the dashboard via the SPA router |
| Dashboard | Filter six 52-bar charts down to three |
| Keyed list | Reverse 2,000 rows, check node identity and scroll to the end |
| SSR chat | Render 40 messages with Markdown emphasis and code, then stream 20 chunks |
| Components | Increment one of 300 counters, open and close a modal, check state |

Each navigation uses a fresh browser context and Lighthouse's mobile defaults.
A separate context measures interactions at 4× CPU slowdown. Dispatch measures
synchronous work inside a scripted click. Action latency includes the wait for
the expected DOM change and two animation frames. The stream duration includes
the server's 20 ms pacing. These lab measurements do not estimate field INP.

`results/` is replaced on each run. It contains production build sizes, individual
Lighthouse JSON reports and traces, raw samples and a Markdown summary with
medians, ranges and candidate deltas. CI publishes the summary and keeps the
artifact for seven days.

Aim for a score of 100, TBT below 50 ms, LCP below 1.5 s and zero CLS.
Scores are advisory. A broken scenario or missing measurement fails the job.
Before setting any regression gate, measure run-to-run noise with the same
binary on both sides and reproduce the regression in another run.
