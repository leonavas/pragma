# Explainer video: where we stopped (2026-11-30)

Handoff for the next agent. Read this, then `README.md` (files, build, rules) and `index.html` (decisions page).

## Current state

- Full draft: `out/pragma-explainer-draft.mp4` (2:58, 1080p30, audio mixed at -14 LUFS).
- Direction D "The Founder's Pitch": the creator, first person, "this bugged me, so I built pragma".
- English only. Narration in `prod/narration.txt` (8 paragraphs = 8 scenes).
- Voice: ElevenLabs `pragma founder` (`IW7e8k2nNbazFK3S37xC`), `eleven_v4`, stability 0.3, similarity 0.75.
  - `prod/voice-full/`: one take of all 8 paragraphs. Paragraphs 1–7 come from here. Its paragraph 8 is the OLD close and is not used.
  - `prod/voice-p3/`, `prod/voice-p5/` (2026-11-30): paragraphs 3 and 5 alone, with `--previous-text`/`--next-text`. They replace those paragraphs of the full take.
  - `prod/voice-close/`: the new close (paragraph 8), made with `--previous-text` = paragraph 7.
- Music: Eleven Music "epic build" (`music/epic/eleven/`, plan in `music/epic/plan.json`), hybrid cinematic, 96 BPM, one crescendo.
  Shifted so its stop + hit (82.8 s in the track) lands on the reveal; faded before the final logo, then the track's last hit (195.35 s) is placed on `FINAL`.
- Visual: fframes project `film/` (particles in SkSL `film/src/particles.sksl`, glass UI cards as SVG). Scenes 1–5 in `film/src/lib.rs`, 6–8 in `film/src/finale.rs`.
- SFX: ElevenLabs, `prod/sfx/<name>/`. Cue list in `prod/mix_audio.py`.

## Scenes (video time ≈)

1. 0:00 Hook: prompt "Build me a website" → React card (node_modules) vs `index.html` card → "fast".
2. 0:18 Problem: "this one bugs me." → framework.js into the browser → DevTools bars → "tens of kB" → phone "Waiting…".
3. 0:36 Trade-off: Astro (0 kB → island + React runtime) and SvelteKit (app boot on every page) → seesaw Light / Reactive → "Light + Reactive".
4. 0:55 Plain HTML doesn't scale: one fast file → 9 pages, copied headers drift, hand wiring, styles.css/app.js drag, jitter, implode to black.
5. 1:15 Reveal on the music hit: particles form the real logo, "pragma" types in; `lib/components/counter/counter.html` (state, actions), preview with two `<c-counter>` instances, `pragma build --explain`, 5.0 kB (counter page) → 0 kB (static / SSR page), "first paint = final state".
6. 1:40 One Rust binary: config cloud sucked into the binary tile, compiles/checks/serves/bundles, Vite/esbuild/config struck, install terminal; linter scan, 3 real diagnostics, "Nope."
7. 2:04 Made for agents: AGENTS.md + docs, real `pragma check` diagnostic lit as file / line / rule / fix, agent adds `aria-label`, "no problems found"; prompt note falls, "the rules live in the binary"; 3 agents → fast + accessible.
8. 2:31 Close: logo + "The speed of plain HTML. Everything you need to scale." + chips (components, reactive state, one Rust binary, built-in linter); "Give it a try" prompt returns, deploy → page lands, "first load"; black, last music hit, logo + "the web framework for agents".

## Decisions already made

- Real logo only (`design/logo/pipe.svg`, drawn in `mark()`); AI-drawn marks were rejected (`frames/rejected/`).
- No guessed numbers. On screen only: "0 kB" for Astro (from the narration) and 12.5 kB (README). The Astro/SvelteKit JS bars have no numbers.
- `pragma check` lines on screen are real output (captured from a `pragma new` app).
- No URL in the final frame (removed on request).
- Close CTA: "Give it a try. Ask your agent to build with it. Then deploy it, and feel the difference from the very first load."
- Temporary review HTML pages are deleted after use; only `index.html` stays.

## Open: decide next

1. **Done 2026-11-30: SvelteKit vs our 12.5 kB (contradiction).** Scene 3 now says "SvelteKit is way leaner, but by default every page boots the app, even one with nothing to click" (chips: app boot, every page). Scene 5 now says "A page with a counter? About five kilobytes of JavaScript. A page that only shows content, even one rendered on the server? Zero." On screen: 5.0 kB → 0 kB, chips "router loads later, when idle" and "static or server-rendered: no runtime"; terminal shows `/ JS 5.0 KB gzip`, `/about static (0 B)`. Measured with pragma 0.4.1 (`pragma build --explain`, first-load JS, gzip): h1 + counter page 5.0 KB, starter page 5.1 KB (overlay right after start, router and log when idle), static page 0 B. SSR with no JS = 0 B per `core/docs/performance.md`.
   Old notes: Scene 3 says SvelteKit "still carries a runtime and hydration"; scene 5 shows "12.5 kB, router + runtime included". Proposal (not done yet):
   - Scene 3: keep Astro; change the SvelteKit line to something true that leads to our edge, e.g. "SvelteKit is way leaner, but you still bring the toolchain, the config and the conventions an agent can bend." Needs a new voice take for that sentence (or paragraph 3).
   - Scene 5: keep 12.5 kB as an absolute number; drop "runtime" from the chip.
   - Or measure SvelteKit / Astro + React island / pragma on the same page first, and compare only if pragma wins.
   - **Measured 2026-11-23** (JS gzip loaded by `/`, fresh projects):
     - pragma 0.2.5 starter (`pragma new` + `pragma build`): 12.3 KB. HEAD starter: 8.5 KB before interactive (prod `define __pragmaDev=false`; router 2.6 KB and overlay 1.7 KB load by `import()` right after mount, not modulepreloaded). With those: 12.9 KB in total. (An earlier "10.5 KB" came from a stale 0.1.0 binary: wrong.) README/site say 12.5 kB: outdated.
     - SvelteKit 3.2 + Svelte 5.57, `sv create --template minimal`, adapter-static, hello world (+ one `$state` counter): 35.5 KB in 9 files.
     - So pragma does ship a runtime (router + boot). Do not blame SvelteKit for "a runtime"; compare size: ~3x less JS, and the pragma starter page does more.
     - Same page (h1 + one interactive counter), static build, JS gzip on first load (script: `prod/measure_js.py <dist>`, follows script src, modulepreload and static imports; matches `pragma build`):
       - pragma HEAD starter: 8.5 KB before interactive, 12.9 KB with router + overlay right after (and the starter page does more than a counter)
       - Core JS by module (gzip, minified, 0.2.5 core with the define): directives 3.8, router 2.6, page 2.4, overlay 1.7 (lazy chunk; the starter page uses confirm), contract 1.4, loader 1.1, state 1.0, log 0.9, boot 0.3. Core is already one chunk; better minifiers save ~0.2 KB. Router and overlay now load after mount; log stays (it catches errors from the first ms).
       - SvelteKit 3.2 / Svelte 5.57: 35.4 KB
       - Nuxt 4.6: 49.3 KB
       - Astro 7.4 + one React 19 island (`client:load`): 67.4 KB (Astro with no island: 0 kB)
       - React Router 8.5 (prerender, `ssr: false`): 111.4 KB
       - Next.js 16.4 (App Router, `output: 'export'`): 170.2 KB
2. **Components in the narration.** Now only shown on screen (scene 5 + close chips); the voice only says "A component is just an HTML file".
3. **"The fix" claim.** Scene 7 says check returns the fix. True for `a11y/accessible-name` ("add text, {path} or aria-label"), not for `css/unknown-class`.
4. "build stopped · 2 errors, 1 warning" (scene 6) assumes `pragma build` stops on errors: not verified.
5. Git: nothing in `design/video/` is committed. Decide what goes in (code, scripts, md) and what goes to `.gitignore` (mp3, jpg, mp4, `film/frames/`, `prod/mix.wav`, `out/`).

## Gotchas learned

- ElevenLabs timestamps can be off by ~0.3 s at paragraph ends. Cuts are placed in the real silence of the audio (`silence_cut` in `prod/timeline.py`). Never cut at the timestamp midpoint again: it leaked "That's" and "And" from the next paragraph.
- `HIT` is computed from "So I built pragma" (−1.45 s), not from paragraph 4's timestamp end.
- Changing a cut or a gap moves every later mark: run `prod/timeline.py`, rebuild and re-render (≈2 min), then mix.
- Martian Mono advance = 0.70 em (used for code indentation, highlights and squiggles). The font family name is "Martian Mono SemiExpanded".
- `film/Cargo.lock` is copied from `febrafar/videos/videos/ecossistema-2027`: without it cargo picks `fframes-media` 1.4.1, which does not build with fframes 1.3.0.
- Shared target dir: binary at `/home/leonavas/.cache/cargo-target/fframes/release/pragma-explainer`. Never `cargo clean` without `-p`.
- Skills used live in `/home/leonavas/projects/febrafar/videos/.claude/skills/` (run them from that directory: the API keys are in its `.env`).
