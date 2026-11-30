# pragma explainer: 3 directions

Base: `design/video/roteiro.md` (same 9 beats in every option). Language: English only for now.
Nothing here is produced yet. Pick one option, or mix (for example: narration A + music C + visual B).

## Shared rules (all options)

**Pacing: "not rushed, not static"**
- Narration at 145–155 words per minute. Each option is 430–520 words, so 3:10–3:40 with pauses.
- A visual change every 3–5 s (cut, zoom, new element). No shot stays still longer than 6 s.
- A breath of 0.5–1 s between beats. The music fills it, so there is never dead silence.
- One big moment: the **pragma reveal (~1:45)**. The music drops or opens there, and that is the
  only place where we stop the narration for 1.5–2 s.
- Music hits on beat changes, not in the middle of a sentence.

**Mix**
- Narration at -14 LUFS (the master target of `mux_audio.sh`). Music bed ducks 10–14 dB under the voice
  and comes up in the gaps and at the reveal.
- Every SFX stays under the voice. UI sounds are short (< 0.5 s).

**Brand**
- Lime `#c8f560` (accent), ink dark ground `oklch(0.158 0.006 255)`, light ground
  `oklch(0.985 0.002 255)`. Pragma Reto (logo, titles) and Martian Mono (code).
- Mark: the "Pipe" p (`design/logo/pipe.svg`). It animates in at the reveal and at the end.

**Numbers to measure before the voice-over** (the narration uses them): JS of a React/Next page,
Astro + React island, SvelteKit for the same counter + form page; Lighthouse of plain HTML vs the
generated React app; time of `pragma check` on a real app.

**Tools (from `febrafar/videos/.claude/skills`)**

| Part | Skill |
|---|---|
| Voice | `generate-voice-design-elevenlabs` (custom voice) → `generate-tts-elevenlabs` (`eleven_v4`, audio tags) |
| Music | `generate-music-elevenlabs` with a composition plan (one chunk per beat, exact durations) |
| SFX | `generate-sfx-elevenlabs` (`eleven_text_to_sound_v3`) |
| Visuals | `generate-video-fframes` as the renderer. The template is a shader loop, so the explainer needs a new scene-based fframes project (one SVG per frame, timeline per beat). `generate-image-nano-banana` for still backgrounds. `generate-video-omni` only for option C's live clips. |
| Final mux | `mux_audio.sh` (loudnorm -14 LUFS, AAC 320k) |

---

## Option A: "Terminal Noir"

**Concept.** Everything happens in a dark editor and terminal. Precise, dry, a bit of deadpan
wit. It sells to developers who distrust hype: the proof is on screen, in real output.

**Feel.** Calm confidence. Medium pace. Tension builds through the problem beats and releases into
a tight, driving groove at the reveal.

### Narration (≈ 520 words, ~3:30)

> **[0:00 Hook]**
> Ask an AI to build a website. [short pause] You'll get one of two things. A React app… or a single
> file of plain HTML, CSS and JavaScript. [short pause] One of them is slow. The other one doesn't
> scale.
>
> **[Problem]**
> Most of the web ships a whole framework before it shows a single pixel. A runtime. A virtual DOM.
> Hydration. For a page with one button and one form, your user downloads, parses and runs tens of
> kilobytes of JavaScript. On a mid-range phone, that's seconds of a page that looks ready… [short
> pause] and isn't.
>
> **[Best frameworks]**
> The best frameworks know this. Astro ships zero JavaScript by default. Until you need something
> interactive. Then an island arrives, and it brings React, or Vue, or Svelte with it. SvelteKit
> compiles most of it away, but every page still carries a runtime, a router and hydration. It's
> always a trade. [short pause] Light, or reactive. Pick one.
>
> **[LLMs]**
> Meanwhile, more and more of the web is written by agents. Left alone, they reach for React,
> because that's what they've seen the most. Or they write plain HTML, CSS and JavaScript. And plain
> HTML is the fastest thing on the web. No runtime. No hydration. Just the browser, doing what it
> already does well.
>
> **[Doesn't scale]**
> But plain HTML doesn't scale. No components, so the same header gets copied into ten pages… and
> drifts. No reactive state, so every click is a querySelector and an addEventListener, by hand. No
> build, so every page loads all the CSS and all the JavaScript. And with no rules, every file an
> agent writes looks a little different.
>
> **[Reveal]** *(1.5 s of music only)*
> This is pragma. [short pause] A component is one HTML file. Markup, a script, a style. No JSX. No
> virtual DOM. A `let` is state. A function is an action. The page updates itself. At build time,
> each page gets only the JavaScript and CSS it actually uses. The starter page: twelve and a half
> kilobytes, router and runtime included. And it arrives ready. First paint is the final state.
>
> **[Rust]**
> And all of it is one binary, written in Rust. It compiles. It checks. It serves. It bundles your
> npm packages. No Vite. No esbuild. No config files. Inside it is a linter, also in Rust, that checks
> your JavaScript, HTML, CSS and accessibility in one pass. A class that doesn't exist. A tag left
> open. A button with no label. [short pause] The build says no.
>
> **[Agents]**
> Because pragma was built to be written by agents. Every app ships with an AGENTS.md and the full
> docs, right inside the project. One way to do each thing. Nothing to guess. When the agent gets it
> wrong, pragma check answers with the file, the line, the column, the rule… and the fix. The agent
> reads it, fixes it, runs it again. Until zero errors. The rules don't live in a prompt the agent
> can forget. They live in the binary. [short pause] And it can't bend them. Oh, and every form? It's
> already a tool other agents can call.
>
> **[Close]**
> pragma. The speed of plain HTML. Components, reactivity, and rules your agent can't break. One
> binary. Zero config. Install it with one line… or hand the prompt to your agent.

### Voice

- Voice Design prompt: *"Male narrator in his late 30s, neutral American accent, low-medium pitch,
  calm and precise, dry understated humor, close-mic studio sound, unhurried but never sleepy, like
  a senior engineer explaining something he finds obvious."*
- TTS: `eleven_v4`, stability 0.45, similarity 0.8. Tags only where written above. Fallback premade:
  George.

### Music

Dark minimal electronic. Pulsing analog bass, muted kick, glassy arpeggios, tape texture.
Instrumental. 100 BPM, D minor. Builds through layers, not volume.

Eleven Music composition plan (v2 chunks, total ~3:35):

| Chunk | Time | Styles |
|---|---|---|
| Intro | 0:00–0:15 | dark ambient pad, single sub pulse, sparse clock ticks, no drums, tension |
| Problem | 0:15–0:42 | add muted kick at half time, filtered bass, low tension, minimal |
| Trade-off | 0:42–1:08 | glassy arpeggio enters, slightly unstable, unresolved |
| Agents/HTML | 1:08–1:45 | rising filter, snare roll swell in the last 6 s, riser into a short silence |
| Reveal | 1:45–2:20 | full groove, driving analog bass, crisp hats, bright lime-feeling major lift, confident |
| Rust | 2:20–2:45 | same groove, add punchy percussive stabs on the beat |
| Agents | 2:45–3:20 | groove continues, extra melodic layer, forward motion, no new tension |
| Outro | 3:20–3:35 | strip back to bass + arpeggio, clean ending on the root, no fade |

Negative styles: vocals, epic orchestra, dubstep wobble, EDM drop sirens.

### SFX

| Where | Sound | Prompt |
|---|---|---|
| Typing in the hook | keyboard | "Mechanical keyboard typing, soft tactile switches, close mic, dry" |
| Bundle sizes appear | UI tick | "Short soft UI tick, clean digital, minimal" (0.3 s) |
| Hydration timeline | low hum | "Low electrical hum building slowly, subtle tension" (4 s) |
| Copied header drifts | glitch | "Subtle digital glitch, short data corruption stutter" (0.6 s) |
| Reveal | sub drop + click | "Deep sub bass drop with a crisp click on top, cinematic but restrained" (2 s) |
| Tools struck out | strike | "Quick marker swipe, dry, short" ×6, pitched up each time |
| `pragma check` error | error blip | "Low two-tone error blip, terminal, not harsh" |
| `0 errors` | success | "Bright single soft chime, positive, short" |
| Logo in close | tail | "Short airy whoosh resolving into a soft tone" |

### Visual

- Dark ground, lime as the only accent. Martian Mono for code, Pragma Reto for titles.
- Everything is a real UI: an editor, a terminal, DevTools, a Lighthouse ring. Camera moves with
  slow push-ins (2–4 %) and hard cuts on the music.
- Hook: split terminal, `App.jsx` + a scrolling `node_modules` on the left, one `index.html` on the
  right.
- Problem: DevTools waterfall drawn in real time; the page under it stays grey until "hydrate" ends.
- Trade-off: three panels for the same counter, each with a JS size counter that rolls up.
- Doesn't scale: the same header in ten tabs; one tab flickers red (drift).
- Reveal: screen goes black for 1 s, the Pipe mark draws itself in lime, then the counter component
  types in line by line, with `let count`, `@click`, `{$count}` lit up.
- Rust: a list of tool logos (as plain text names, no logos) gets struck out one by one; a single
  binary icon is left. Then `new → dev → check → build` in one terminal, each step instant.
- Agents: an agent pane writes code; `pragma check` prints `file:line:col rule → fix` in lime; the
  agent fixes it; `0 errors, 0 warnings`.
- Close: final comparison bars, then the install line, then the logo.

**Effort:** low–medium. All of it is typography and UI, easy to draw in fframes.

---

## Option B: "The Weigh-in"

**Concept.** One visual metaphor carries the whole video: **weight**. Every framework is a block
that drops onto a scale. Plain HTML is light but falls apart. pragma is light and holds. Kinetic
typography, bold and playful, made for social feeds as well as the site.

**Feel.** Upbeat, warm, conversational. Faster cuts, more rhythm, a big drop at the reveal.

### Narration (≈ 440 words, ~3:05)

> **[0:00 Hook]**
> You asked an AI for a website. [short pause] It gave you React. Again. [short pause] Or, on a good
> day, one plain HTML file. Here's the thing: the HTML file is faster. A lot faster.
>
> **[Problem]**
> Frameworks are heavy. Before your page shows anything, the browser has to download a runtime,
> build a virtual DOM, and hydrate it all. That's tens of kilobytes of JavaScript for one button and
> one form. Your users feel every one of them. Especially on a phone.
>
> **[Best frameworks]**
> The best frameworks try to slim down. Astro sends no JavaScript at all… until you want a button to
> do something. Then React, Vue or Svelte come along for the ride. SvelteKit is leaner, but every
> page still carries a runtime and hydration. So you choose. Light… or reactive. [short pause] Never
> both.
>
> **[LLMs]**
> And today, a lot of that choosing is done by AI. Agents pick React because it's everywhere. Or
> they write plain HTML, CSS and JavaScript. And honestly? That's the fast one. Nothing extra. Just
> the web.
>
> **[Doesn't scale]**
> Until the site grows. No components, so you copy the same header everywhere. No state, so every
> click is wired by hand. No build, so every page drags all the CSS and all the JavaScript behind
> it. And every file your agent writes comes out a little different.
>
> **[Reveal]** *(2 s, the drop)*
> Meet pragma. [short pause] It's plain HTML, CSS and JavaScript… that scales. A component is one
> HTML file. A `let` is state. A function is an action. The page just updates. Each page ships only
> what it uses. The starter page? Twelve and a half kilobytes of JavaScript. Router included. And
> it's ready on the very first paint.
>
> **[Rust]**
> Here's the best part: it's one binary, built in Rust. It compiles, checks, serves and bundles. No
> Vite, no esbuild, no config. Install it and go. And it has a linter built right in, in Rust too. A
> missing class, an open tag, a button with no label? [short pause] The build won't let it through.
>
> **[Agents]**
> And pragma was made for AI. Every project comes with clear instructions for your agent, and all
> the docs it needs. One way to do things. No guessing. When it makes a mistake, pragma tells it
> exactly where, and exactly how to fix it. The agent fixes it, checks again, and moves on. Any
> agent, same result: a site that's fast, accessible, and clean. Every single time.
>
> **[Close]**
> pragma. Light and reactive. Finally, both. One line to install. Or just give the prompt to your
> agent.

### Voice

- Voice Design prompt: *"Female narrator in her early 30s, warm mid-range voice, light American
  accent, friendly and energetic, smiles while talking, conversational rhythm with clear
  articulation, modern tech-explainer tone, studio quality."*
- TTS: `eleven_v4`, stability 0.35 (more life), similarity 0.75. Add `[playful]` on "Again.",
  `[excited]` on "Here's the best part". Fallback premade: Sarah.

### Music

Modern upbeat electronic with a hip-hop bounce. Punchy kick, clap on 2 and 4, plucked synth hook,
warm sub, vinyl-free clean mix. Instrumental. 112 BPM, F major. The drop at the reveal is the hook of
the whole video.

| Chunk | Time | Styles |
|---|---|---|
| Intro | 0:00–0:12 | plucked synth motif alone, curious, playful, light percussion ticks |
| Problem | 0:12–0:35 | heavy half-time kick, low detuned bass, sluggish, "weighty" feel |
| Trade-off | 0:35–0:58 | tick-tock percussion, back-and-forth stereo pluck, undecided |
| Agents/HTML | 0:58–1:35 | lighter, filtered build, claps enter, riser and a one-bar stop |
| Reveal (drop) | 1:35–2:10 | full bouncy groove, catchy plucked hook, big clean sub, joyful, confident |
| Rust | 2:10–2:32 | groove with stutter edits and short brass-like synth stabs |
| Agents | 2:32–2:55 | hook doubled an octave up, extra energy, steady |
| Outro | 2:55–3:08 | hook alone, final kick hit, clean stop |

Negative styles: vocals, lo-fi crackle, cinematic orchestra, aggressive bass.

### SFX

| Where | Sound | Prompt |
|---|---|---|
| Framework blocks land | heavy thud | "Heavy wooden block dropping on a metal scale, low impact, short" |
| Scale tips | creak | "Metal scale arm creaking and tilting, short" |
| HTML block | light tap | "Light paper card landing on a table, soft tap" |
| HTML falls apart | scatter | "Small wooden blocks tumbling and scattering, playful" |
| Reveal | swoosh + pop | "Fast upward swoosh ending in a bright pop, playful" |
| Tools vanish | pops | "Bubble pop, short, cartoony but clean" ×6 |
| Linter catches error | buzzer | "Short soft game-show wrong buzzer, friendly" |
| Fixed | ding | "Bright bell ding, single, positive" |
| Close | stamp | "Rubber stamp hit, satisfying, dry" |

### Visual

- Light ground (`oklch(0.985 …)`) with ink type; lime for pragma only. Big kinetic words: each key
  word of the narration pops on screen in Pragma Reto ("HEAVY", "PICK ONE", "12.5 kB").
- A 2.5D scale stays in the scene as the recurring object.
- Problem: a "React + runtime + hydration" stack of blocks drops; the scale slams down.
- Trade-off: Astro block is light but has no button; with the island it gets heavier. SvelteKit
  block sits in the middle. The scale wobbles, "Light / Reactive" labels swap.
- LLMs: a chat bubble spits out React (heavy block) or `index.html` (paper card).
- Doesn't scale: paper cards pile up, copies of the same header slide off; the pile collapses.
- Reveal: the drop. A lime block with the Pipe mark lands; the scale rises. Words: "LIGHT. AND
  REACTIVE."
- Rust: a toolbox of tool names empties itself; one small lime binary block stays. Terminal pops in
  as a card.
- Agents: an agent avatar (an abstract cursor, not a brand) writes on a card; a lime underline marks
  the error with "line 12 → fix"; the card fixes itself.
- Close: scale balanced, logo stamps onto the block.

**Effort:** medium. The scale and blocks are simple vector shapes, but the motion design needs
care (easing, bounce, timing to the beat).

---

## Option C: "Agent POV"

**Concept.** The narrator is **a coding agent**. It tells, in first person, what it is like to be
asked for websites all day: it picks React and the site is slow, it writes plain HTML and it turns
into a mess. Then it gets pragma, and for the first time it cannot get it wrong. Cinematic,
emotional, memorable.

**Feel.** Slow-burn cinematic. Fewer, longer shots in the first half; the second half speeds up
with a hybrid-orchestral pulse.

### Narration (≈ 470 words, ~3:20)

> **[0:00 Hook]**
> [calm, thoughtful] I write websites. Thousands a day. [short pause] Someone types "build me a
> landing page"… and I have to choose.
>
> **[Problem]**
> Most of the time, I choose React. It's what I've seen the most. And it works. But every page I
> make ships a runtime, a virtual DOM, and hydration, before it shows a single thing. Tens of
> kilobytes of JavaScript for one button. Somewhere, on a slow phone, someone is waiting for my page.
>
> **[Best frameworks]**
> I know the better options. Astro sends no JavaScript… until I need something interactive, and then
> the framework comes back in an island. SvelteKit is smaller, but every page still carries a
> runtime. It's always a trade. Light, or reactive. [short pause] I've never been allowed both.
>
> **[LLMs]**
> Sometimes I skip all of it, and write plain HTML, CSS and JavaScript. [short pause] Those are my
> fastest pages. No runtime. No hydration. Just the browser.
>
> **[Doesn't scale]**
> But they don't last. No components, so I copy the same header into ten files, and by the tenth,
> they don't match. No state, so I wire every click by hand. No build, so every page carries
> everything. And no rules… so every time, I do it a little differently. [sighs] I don't remember
> what I did yesterday.
>
> **[Reveal]** *(2 s, swell)*
> Then I was given pragma. [short pause] A component is one HTML file. Markup, script, style. A `let`
> is state. A function is an action. The page updates on its own. When I build, each page gets only
> the JavaScript and CSS it uses. Twelve and a half kilobytes, router included. And the first paint
> is already the final state.
>
> **[Rust]**
> It's a single binary, written in Rust. It compiles, checks, serves and bundles. No toolchain for me
> to assemble. No config for me to get wrong. And inside it, a linter, in Rust, reads everything I
> write: JavaScript, HTML, CSS, accessibility. A class that doesn't exist. A tag I forgot to close. A
> button without a label. [short pause] It doesn't let them through.
>
> **[Agents]**
> Every pragma app tells me how it works. An AGENTS.md. The full docs. One way to do each thing. I
> don't have to guess. When I make a mistake, it tells me the file, the line, the column, the rule,
> and the fix. I fix it. I check again. Zero errors. [short pause] The rules aren't in a prompt I can
> forget. They're in the binary. I couldn't break them if I tried. And every form I build is a tool
> another agent like me can use.
>
> **[Close]**
> [warm] For the first time, my fastest pages are also the ones that scale. [short pause] pragma.
> Give it to your agent.
> *(on screen, no voice: install line + URL)*

### Voice

- Voice Design prompt: *"Gender-neutral adult voice, calm and introspective, soft mid-low pitch,
  clear and slightly synthetic clarity without sounding robotic, intimate close-mic, gentle pacing,
  sincere, like an AI telling its own story."*
- TTS: `eleven_v4`, stability 0.5, similarity 0.8. Tags as written; keep them rare.
- Alternative: two voices. The agent (above) plus a short human prompt voice in the hook
  ("build me a landing page") via `generate-dialogue-elevenlabs`.

### Music

Hybrid cinematic: felt piano, low strings, ticking pulse, then hybrid percussion and a wide synth
swell at the reveal. Instrumental. 90 BPM, A minor → C major at the reveal. Emotional arc, never
bombastic.

| Chunk | Time | Styles |
|---|---|---|
| Intro | 0:00–0:15 | solo felt piano, sparse, intimate, room tone, a soft clock-like tick |
| Problem | 0:15–0:45 | low cello drone joins, slow pulse, melancholic |
| Trade-off | 0:45–1:10 | piano ostinato, strings rising and falling, unresolved |
| HTML / scale | 1:10–1:50 | tension grows, ticking pulse faster, string crescendo, cut to silence |
| Reveal | 1:50–2:25 | key change to major, warm synth swell, hybrid drums enter, hopeful, wide |
| Rust | 2:25–2:50 | steady hybrid percussion, pulsing synth bass, forward momentum |
| Agents | 2:50–3:15 | full strings + pulse, uplifting, controlled, no trailer cliché |
| Outro | 3:15–3:30 | back to solo piano with the reveal melody, soft final chord |

Negative styles: vocals, choir, trailer braams in loop, EDM, dubstep.

### SFX

| Where | Sound | Prompt |
|---|---|---|
| Hook prompt arrives | message | "Soft digital message arrival tone, subtle, modern" |
| Agent "thinking" | data | "Faint soft data processing texture, granular, quiet" (loop) |
| Slow phone | heartbeat-like | "Slow muffled low pulse, like waiting, subtle" |
| Header drift | glitch | "Gentle digital glitch and tear, short" |
| Silence before reveal | inhale | "Short reverse swell into silence, cinematic" (1.5 s) |
| Reveal | braam (one only) | "Warm wide cinematic hit, soft braam, hopeful, not aggressive" (4 s) |
| Linter catch | tick | "Precise mechanical tick, clean, short" |
| Zero errors | resolve | "Soft bright shimmer resolving, short" |
| End card | air | "Room tone fading into silence" |

### Visual

- Dark, filmic, shallow depth of field. A visual "agent mind": an abstract field of lime particles
  and code fragments, no robot, no face.
- Hook: one prompt line appears in a void; the particles react and form two paths (React / HTML).
- Problem: the particles build a heavy, dense structure; cut to a phone on a night table, the
  screen stays loading (live clip via `generate-video-omni` or a still from Nano Banana with
  motion).
- Trade-off: the field splits in two, one side light and still, the other side moving but dense.
- Doesn't scale: copies of a header float in a grid; one by one they shift and break; the field
  turns noisy.
- Reveal: black for 1.5 s, then the Pipe mark forms from the particles in lime; the counter
  component types in, clean and sharp, over the calm field.
- Rust: the noisy tool fragments collapse into one bright point (the binary); terminal lines
  stream out of it.
- Agents: the agent writes; a lime line pins the error to `file:line:col`; the fragment repairs
  itself; the field becomes a calm, ordered grid.
- Close: grid pulls back into the logo, then the install line and URL on black.

**Effort:** high. The particle field is a custom SkSL shader in fframes, and the live clips need
AI video. The strongest emotional hook, but the most production risk.

---

## Comparison

| | A: Terminal Noir | B: The Weigh-in | C: Agent POV |
|---|---|---|---|
| Who it wins | senior devs, skeptics | broad dev audience, social | everyone; most memorable |
| Tone | dry, precise | warm, playful | cinematic, sincere |
| Length | ~3:30 | ~3:05 | ~3:20 |
| Pace | medium, steady | fast, rhythmic | slow start, fast finish |
| Music | dark minimal electronic, 100 BPM | bouncy electronic, 112 BPM | hybrid cinematic, 90 BPM |
| Reveal device | sub drop + clean groove | the drop | key change + swell |
| Production effort | low–medium | medium | high |
| Risk | can feel cold | can feel generic if motion is weak | AI clips and shader work |
| Social cutdowns (30–45 s) | good | best | good |

**Recommendation:** narration and concept from **C**, visual system and SFX from **A**, and
B's drop logic in the music. The agent POV is the most original hook for "the framework for agents";
A's real-UI visuals keep it credible and cheap to produce; a clear drop at the reveal keeps it
engaging.
