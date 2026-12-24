# pragma roadmap to v1.0.0

Current baseline: `v0.5.2`. This document tracks the milestones from `v0.5.2` to `v1.0.0`.
The guiding principles remain unchanged: closed deterministic syntax, zero bloat, agent-first DX
and runtime behavior, and strict semver stability once `v1.0.0` ships.

Decisions and rationale live in [DECISIONS.md](DECISIONS.md). The current contract is
[SPEC.md](SPEC.md) (plus [proposals/kernel-per-route.md](proposals/kernel-per-route.md)).

## v0.6.0 — Pre-v1 minor (compiler speed, DX, Workers & reliability)

- [x] Fast `pragma check` via `Mode::Check` (skips QuickJS prerender, app chunking, brotli/gzip
  compression, and disk writes; reuses a persistent temp npm cache).
- [x] Structured `--json` output for `pragma check` and `pragma build` (composable with `--explain`).
- [x] Native Cloudflare Workers exports via `routes/_worker.server.js` (Durable Objects,
  `WorkerEntrypoint`, `WorkflowEntrypoint`, and `scheduled`/`queue`/`email`/`tail` handlers).
- [x] `css/missing-file` warning for root-relative `url(/...)` missing from `public/` (respecting
  endpoints and middleware).
- [x] Fix relative `.pragma/` imports in `.server.js` when copied to `dist/server/core/`.
- [x] Deduplicate brotli/gzip compression in `pragma build` (reuse compressed sizes from `Writer`).
- [x] `103 Early Hints` for `<link rel="preload" as="font">` alongside stylesheets in
  `server/handler.js`.
- [x] `PRAGMA_ORIGIN` env/option in `server/node.mjs` for TLS reverse proxies.
- [x] `Set`-backed `modulepreload` tracking in `router.js`.
- [x] Fail-closed SHA-256 checksum verification in `install.sh`.
- [x] CI test gate (`cargo xtask test quick`) in `build.yml` and `release.yml`.
- [x] CLI help tagline and docs alignment (`deploys.md` `<if page.update>`, `cli.md`, `data.md`,
  `css.md`, `site/routes/guide.html`).

## v0.7.0 — Routing, static generation & build scale

- [ ] Catch-all routes `[...rest]` (pages and endpoints).
- [ ] Data-driven SSG (`entries()` in `.server.js`) for 0-JS static blogs, docs, and catalogs.
- [ ] Automatic Cloudflare Worker output when static apps have `[param]` routes or `_404.html`
  (removing the `public/index.md` workaround).
- [ ] SSR shell deduplication in `dist/server/worker.js` (extract shared inline CSS and common
  layout shell once).
- [ ] Parallel route compilation and incremental `pragma dev` rebuilds.
- [ ] Extend `js/undefined-name` to page, component, and store scripts.
- [ ] CSS lint warning for selectors targeting stripped directive attributes (`[data-prop-*]`,
  `[data-text]`, `[data-on-*]`).
- [ ] Disconnected reactive reader cleanup in `dom.js` / `state.js` on `H.remove`.
- [ ] Review `platform.js` (`db`, `kv`, `files`) for essential additions (`db.batch`, `kv.list`,
  `files.list`) before the v1 freeze.

## v1.0.0 — Stability & contract freeze

- [ ] Consolidate `core/SPEC.md` into the v1.0 contract (incorporating
  `proposals/kernel-per-route.md`, updating `core/` → `.pragma/`, removing v0 notes).
- [ ] Formal semver and `.pragma/` compatibility policy for `1.x`.
- [ ] Portable Linux release binaries (evaluate static `musl` or older-glibc builds with a clean
  migration path so existing `pragma self-update` clients keep working) plus Windows `install.ps1`
  and `aarch64-pc-windows-msvc`.
- [ ] Remove or formally sunset the legacy `core/` fallback and ignored `budgets` key in
  `pragma.json`.
- [ ] Full Playwright (`client`, `overlays`, `e2e`) and mobile Lighthouse verification gate before
  tagging `v1.0.0`.

## Explicitly out of v1.0.0

- Imperative WebMCP API (`document.modelContext.registerTool`).
- Built-in i18n framework.
- In-place deploy skew swap without reload.
- Built-in image or video transcoding pipeline.
