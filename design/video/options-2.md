# pragma explainer: round 2 (D, E, F)

Feedback from round 1:
- Every narrator sounded dead and synthetic. The video must sound like **a real person presenting
  an idea**, not like an AI voice-over.
- Visual direction: **C (particle field, cinematic) as the base, with A's real UI** (editor,
  terminal, DevTools) floating inside it.

What changes in all three options:
- The narration is written to be **spoken**, not read: contractions, short sentences, asides,
  questions, a laugh, a "look". Each one has a point of view.
- The voice is designed with `eleven_ttv_v3` (the expressive model), with a description of a
  person and a situation, not of a "narrator". TTS later with `eleven_v4`, stability 0.25–0.35
  (more variation), and audio tags only where they help.
- Visual system (shared): dark ground, lime `#c8f560` particles and light, shallow depth of field.
  Real UI panels (editor, terminal, DevTools, Lighthouse) float in the particle space as glass
  cards. The Pipe p forms from the particles at the reveal.

Shared pacing, mix and tooling rules from `options.md` still apply.

---

## Option D: "The Founder's Pitch"

**Concept.** The creator of pragma talks to you, first person: "this bugged me, so I built
pragma". A demo-day pitch, not an ad. Honest, a bit of humor, real conviction. The particle field
is "the idea space"; UI cards appear as proof of each claim.

**Feel.** Warm and alive. Medium-fast pace, small pauses for emphasis, a smile in the voice. The
energy goes up after the reveal and ends personal.

### Narration (≈ 480 words, ~3:15)

> **[0:00 Hook]**
> Okay. Quick experiment. Ask any AI to build you a website. [short pause] Most of the time? React.
> It's what they've seen the most. Sometimes you get one big HTML file instead. [laughs softly] And
> here's the funny part: the HTML file is the fast one.
>
> **[Problem]**
> I've built for the web for years, and this one bugs me. We ship a whole framework to the browser
> before the user sees anything. A runtime, a virtual DOM, hydration. Tens of kilobytes of
> JavaScript… for a button and a form. On a cheap phone, people just sit there. Waiting.
>
> **[Best frameworks]**
> And look, the best frameworks get it. Astro sends zero JavaScript, until you need one interactive
> thing, and then React walks back in through an island. SvelteKit is way leaner, but every page
> still carries a runtime and hydration. So you're always picking. Light, or reactive. [short
> pause] Why not both?
>
> **[HTML doesn't scale]**
> Plain HTML, CSS and JavaScript is still the fastest thing we have. But it doesn't scale. No
> components, so you copy the header everywhere and it slowly drifts. No state, so you wire every
> click by hand. No build, so every page drags everything along. And when an agent writes it? Every
> file comes out a little different.
>
> **[Reveal]** *(music opens, 1.5 s)*
> So I built pragma. [short pause] It's plain HTML, CSS and JavaScript… that scales. A component is
> just an HTML file. A `let` is state, a function is an action, and the page updates itself. Every
> page ships only what it uses. The starter page? Twelve and a half kilobytes of JavaScript, router
> included. And it shows up ready, on the very first paint.
>
> **[Rust]**
> The whole thing is one binary, written in Rust. It compiles, checks, serves and bundles. No Vite.
> No esbuild. No config. You install it, and that's it. And there's a linter built in, also in
> Rust, that reads your JavaScript, HTML, CSS and accessibility. Unknown class? Unclosed tag? A
> button with no label? [short pause] Nope. It won't build.
>
> **[Agents]**
> And this is the part I'm proudest of. pragma is made for agents. Every app comes with an
> AGENTS.md and the full docs, right inside. One clear way to do each thing. When the agent slips,
> pragma tells it the file, the line, the rule, and the fix. It fixes it, checks again, done. The
> rules aren't a suggestion in a prompt. They're in the binary. [short pause] So any agent, every
> time, ships a site that's fast and accessible.
>
> **[Close]**
> That's pragma. The speed of plain HTML, with everything you need to scale. Grab it with one line,
> or just hand the prompt to your agent. [short pause] Honestly? I can't wait to see what you build.

### Voice

- Voice Design (`eleven_ttv_v3`): *"A real software developer in his early 30s presenting his own
  open source project at a demo day. Excited but relaxed, genuinely proud, speaks like he's talking
  to friends, natural breaths, small smiles in the voice, varied pitch, quick rhythm with
  deliberate pauses, slight warmth and rasp. American English. Not a narrator, not an announcer."*
- TTS: `eleven_v4`, stability 0.3, similarity 0.75.
- Best result for this option: **your own voice** (or a clone of it). The pitch is "I built
  this", and the creator's real voice sells it best. The script can be recorded directly.

### Music

Warm indie electronic, uplifting, human. Muted guitar plucks, soft Rhodes, light claps, round
bass. 104 BPM, G major. Instrumental. Optimistic from the start, never sad.

| Chunk | Time | Styles |
|---|---|---|
| Intro | 0:00–0:15 | muted guitar pluck motif, soft shaker, curious, light |
| Problem | 0:15–0:40 | add soft kick and low Rhodes chords, slightly restrained |
| Trade-off | 0:40–1:05 | plucks + light syncopation, a question in the melody |
| HTML | 1:05–1:35 | filter rise, claps build, short stop before the reveal |
| Reveal | 1:35–2:10 | full groove, bright synth lead with the guitar motif, claps, open and happy |
| Rust | 2:10–2:35 | groove with tight percussive stabs on the beat |
| Agents | 2:35–3:05 | layered, warm pads, steady forward motion |
| Outro | 3:05–3:20 | back to the guitar motif alone, soft final chord |

Negative styles: vocals, epic orchestra, dark, aggressive.

### SFX (sparse, organic)

| Where | Prompt |
|---|---|
| Hook prompt typed | "Soft laptop keyboard typing, close, natural, short" |
| Card appears | "Very soft glassy whoosh, short, airy" |
| "Waiting" on the phone | "Faint clock ticking, intimate, quiet" |
| Header drift | "Subtle soft paper slide and glitch, short" |
| Reveal | "Warm soft swell into a gentle low impact, hopeful" |
| Linter "Nope" | "Soft wooden knock, single, dry" |
| Zero errors | "Gentle bright chime, single, warm" |

### Visual

- **Hook:** a single prompt line in the dark; particles drift. Two glass cards slide out: a
  `node_modules` tree that never ends, and one `index.html`.
- **Problem:** a DevTools waterfall card; the particles around it turn grey and slow while the
  page "waits". A phone card with a spinner.
- **Trade-off:** three cards (Astro, Astro + island, SvelteKit), each with a JS counter rolling;
  the particles tilt like a scale between "light" and "reactive".
- **HTML:** header cards duplicate into a grid; one goes off-colour; the field gets noisy.
- **Reveal:** black, then the particles converge into the lime Pipe p. The counter component types
  in on a glass editor card.
- **Rust:** tool name chips (Vite, esbuild, config…) dissolve into particles that collapse into one
  bright point: the binary. A terminal card runs `new → dev → check → build`.
- **Agents:** an agent card writes code; the linter line pins in lime (`file:line:col rule → fix`);
  the code fixes itself; the field settles into a calm grid.
- **Close:** grid pulls back into the logo; install line; URL.

**Effort:** medium-high (particle shader in fframes + UI cards).

---

## Option E: "Same Prompt, Two Agents"

**Concept.** A live challenge, told in present tense. Same prompt, two agents, side by side: one
free (it picks React), one with pragma. While they build, the presenter explains the problem. Then
the results land: size, Lighthouse, and the moment the pragma agent makes a mistake and the linter
catches it. Show, don't tell.

**Feel.** Energetic tech-creator style, like a great YouTube dev channel. Fast but clear. A timer on
screen keeps the tension.

**Production note.** This option needs a real recording of two agents building the same app
(credibility depends on it). The particle field is the background between and around the two
screens.

### Narration (≈ 450 words, ~3:05)

> **[0:00 Hook]**
> Same prompt. Two agents. [short pause] One can use whatever it wants. The other one gets pragma.
> Let's see what ships.
>
> **[Start]**
> "Build a landing page with a signup form." Go. [short pause] And… the first agent reaches for
> React. Of course it does. It's what it's seen the most.
>
> **[Problem, while they build]**
> And that's the problem. React means a runtime, a virtual DOM, hydration, all shipped to the
> browser before anything shows up. For a signup form. The fancy fixes don't really get you out of
> it either. Astro sends zero JavaScript, until you want something interactive, and then the
> framework comes back in an island. SvelteKit is smaller, but every page still carries a runtime.
> Light, or reactive. Pick one.
>
> **[HTML aside]**
> The funny thing? If you ask for plain HTML, CSS and JavaScript, you get the fastest page of all.
> It just falls apart the moment the site grows. No components, no state, no build, no rules.
>
> **[The catch]**
> Oh, look at this. The pragma agent just made a mistake. It used a CSS class that doesn't exist.
> [short pause] And pragma check caught it. File, line, column, the rule… and the fix. The agent
> reads it, fixes it, runs it again. Zero errors. Nobody had to tell it anything.
>
> **[Results]** *(music hit)*
> Time's up. Let's look. [short pause] React: [measure] kilobytes of JavaScript. pragma: twelve and a
> half. Router included. Lighthouse… [short pause] there it is.
>
> **[How]**
> So how? A pragma component is just an HTML file. A `let` is state, a function is an action. Every
> page ships only the JavaScript and CSS it uses, and it arrives ready on the first paint. And the
> whole thing is one binary, in Rust: compiler, linter, dev server, bundler. No Vite, no esbuild, no
> config.
>
> **[Why agents win]**
> And the agent didn't win because it's smarter. It won because pragma gave it clear instructions,
> an AGENTS.md and the full docs inside the project, one way to do each thing, and a linter in the
> binary that it can't argue with.
>
> **[Close]**
> pragma. Give your agent rules it can't bend, and it ships a fast site. Every time. Try the prompt
> yourself. Link's below.

### Voice

- Voice Design (`eleven_ttv_v3`): *"An energetic tech YouTuber in her late 20s, reacting live to a
  coding challenge on screen. Quick, playful, curious, laughs lightly, real excitement when
  something works, natural breaths and small reactions, varied pitch. American English. Sounds like
  a real person talking, not a voice-over."*
- TTS: `eleven_v4`, stability 0.25 (most variation), similarity 0.75.

### Music

Modern punchy electronic with a clock-like pulse. Tight drums, ticking hi-hats, plucky synth,
deep sub. 120 BPM, E minor → E major at the results. Instrumental. Game-show tension without the
cheese.

| Chunk | Time | Styles |
|---|---|---|
| Hook | 0:00–0:10 | single synth stab, ticking clock hi-hat, suspense |
| Start | 0:10–0:25 | beat kicks in, countdown energy, playful |
| Building | 0:25–1:20 | steady driving groove, ticking hats, plucks, light tension, no big changes |
| The catch | 1:20–1:45 | groove filters down, quirky stop-start, then back |
| Results | 1:45–2:10 | big clean hit, switch to major, bright and triumphant groove |
| How / agents | 2:10–2:55 | confident groove, extra melodic layer |
| Outro | 2:55–3:05 | stab + final hit, clean stop |

Negative styles: vocals, orchestral, cheesy game show, dubstep.

### SFX

| Where | Prompt |
|---|---|
| "Go" | "Short starting whistle blip, digital, clean" |
| Timer | "Soft digital timer ticking, subtle" (loop) |
| Agent picks React | "Comedic soft record scratch, very short" |
| The catch | "Soft alert ping, curious" |
| Fixed | "Bright success chime, short" |
| Results reveal | "Punchy impact with a rising shimmer, triumphant" |
| Numbers counting | "Fast soft digital counter ticks" |

### Visual

- **Layout:** two screens side by side floating in the particle field, a lime timer between them.
  Left agent's particles are grey and heavy; right agent's are lime and light.
- **Problem:** the left screen zooms out into a heavy cloud of blocks (runtime, virtual DOM,
  hydration); Astro and SvelteKit cards fly in and out.
- **HTML aside:** a single `index.html` card that cracks into fragments.
- **The catch:** zoom into the right terminal; the error line glows lime; the fix types itself.
- **Results:** two big counters roll up (JS kB), then two Lighthouse rings fill.
- **How:** the counter component on a glass card; tool chips collapse into one binary point.
- **Close:** the right screen pulls into the Pipe p; prompt + URL on screen.

**Effort:** medium. The real recording is work, but the motion graphics are simpler than D.

---

## Option F: "The Manifesto"

**Concept.** A spoken manifesto, like the opening of a keynote: a strong point of view about the
web, said with conviction. Short sentences, rhythm, repetition ("No runtime. No hydration. No
waiting."). The particle field is the stage; words appear as big type; UI cards are quick proof
shots between statements.

**Feel.** Passionate and inspiring, not corporate. Builds from quiet frustration to confidence.
The most emotional of the three.

### Narration (≈ 430 words, ~3:00)

> **[0:00 Hook]**
> The web was fast once. [short pause] One file. HTML, CSS, a little JavaScript. You clicked, and
> it was there.
>
> **[Problem]**
> Then we got clever. We started shipping whole frameworks to the browser. A runtime. A virtual
> DOM. Hydration. Tens of kilobytes of JavaScript before you see a single button. And somewhere, on
> a cheap phone, on a slow connection, someone is still waiting.
>
> **[Best frameworks]**
> The best of us tried to fix it. Astro sends nothing… until you need it to do something. Then the
> framework comes back. SvelteKit sends less… but it still sends a runtime to every page. Every time,
> the same trade. Light, or alive. [short pause] Never both.
>
> **[LLMs]**
> And now, machines write the web. Ask an agent for a site, and it gives you React. Or it gives you
> plain HTML. Fast. Honest. [short pause] And impossible to grow. No components. No state. No
> build. No rules. Every page a little different from the last.
>
> **[Reveal]** *(silence, then swell)*
> We think the web deserves better. [short pause] This is pragma.
> HTML, CSS and JavaScript. Native. Nothing in between. A component is one file. A `let` is state.
> A function is an action. Each page carries only what it uses. Twelve and a half kilobytes. And it
> arrives finished, on the first paint.
>
> **[Rust]**
> One binary. Written in Rust. It compiles. It checks. It serves. It bundles. No toolchain. No
> config. No excuses. A linter in the core that reads every line. A missing class. An open tag. A
> button nobody can read. [short pause] It doesn't ship.
>
> **[Agents]**
> And it was made for the ones who write the web now. Every app tells its agent exactly how it
> works. An AGENTS.md. The full docs. One way to do each thing. When the agent is wrong, pragma
> says where, and how to fix it. Not a suggestion in a prompt. A rule in the binary. [short pause]
> A rule it can't bend.
>
> **[Close]**
> Fast, like the web used to be. Built to scale, like it never was. [short pause] pragma. Give it to
> your agent.

### Voice

- Voice Design (`eleven_ttv_v3`): *"A woman in her mid 30s giving the opening talk of a tech
  conference she believes in. Warm, grounded, passionate, quiet intensity that grows, clear
  articulation, deliberate pauses, a hint of a smile on the hopeful lines, natural breaths, human
  imperfections. American English. A speaker on a stage, not an announcer."*
- TTS: `eleven_v4`, stability 0.35, similarity 0.8.

### Music

Cinematic pulse with heart: felt piano motif, low synth pulse, then big warm drums and a wide synth
and string swell. 95 BPM, D minor → F major at the reveal. Instrumental. Builds like a keynote
opener.

| Chunk | Time | Styles |
|---|---|---|
| Hook | 0:00–0:15 | felt piano motif, nostalgic, intimate |
| Problem | 0:15–0:45 | low synth pulse, distant drums, growing unease |
| Trade-off / LLMs | 0:45–1:35 | pulse tightens, strings rise, toms build, cut to silence |
| Reveal | 1:35–2:10 | key change, wide warm swell, big confident drums, hopeful |
| Rust | 2:10–2:30 | rhythmic, punchy percussion hits on each short sentence |
| Agents | 2:30–2:50 | full band, uplifting, controlled |
| Outro | 2:50–3:00 | piano motif returns in major, single final hit |

Negative styles: vocals, choir, trailer horns, EDM drop.

### SFX

| Where | Prompt |
|---|---|
| "You clicked" | "Single soft vintage mouse click, warm" |
| Problem build | "Low rising tension drone, subtle" |
| Big words land | "Deep soft thump, short, cinematic" |
| Before reveal | "Reverse swell into silence" |
| Reveal | "Warm wide cinematic impact with a soft shimmer tail" |
| Rust staccato | "Tight dry percussive hit" ×4 |
| Close | "Soft airy whoosh resolving into silence" |

### Visual

- **Hook:** a lone old-web page (plain HTML, 1999 vibe) glowing softly in the dark particle field.
- **Problem:** heavy blocks and code fragments pile on top of it; the light dims; a phone with a
  spinner in the distance.
- **Trade-off:** big typographic words: "LIGHT." / "ALIVE." / "NEVER BOTH." each landing with a
  thump; particles split.
- **LLMs:** a prompt line spawns two paths of particles; one collapses into a heavy React block, the
  other into fragile paper fragments that drift apart.
- **Reveal:** total black, 1 s; particles converge into the lime Pipe p; the counter component
  appears on a glass card.
- **Rust:** four staccato cuts on "It compiles. It checks. It serves. It bundles", each a terminal
  card; then the linter line in lime.
- **Agents:** an agent cursor writes; the rule pins; the field becomes an ordered grid.
- **Close:** the old-web glow from the hook returns, now as a modern pragma page; logo; URL.

**Effort:** medium-high. Mostly particles and type, few UI cards.

---

## Comparison

| | D: Founder's Pitch | E: Same Prompt, Two Agents | F: The Manifesto |
|---|---|---|---|
| Voice | creator, first person ("I built") | tech creator reacting live | keynote speaker |
| Sounds like | demo day | YouTube challenge | conference opener |
| Proof | claims + UI cards | real recorded demo | statements + quick UI shots |
| Length | ~3:15 | ~3:05 | ~3:00 |
| Music | warm indie electronic, 104 BPM | punchy electronic, 120 BPM | cinematic pulse, 95 BPM |
| Effort | medium-high | medium (+ real recording) | medium-high |
| Risk | depends on a believable voice | needs a demo that wins on camera | can feel grand if the voice is flat |

**Recommendation:** **D with your own voice.** "I built this" from the real creator is what makes
it sound like an idea and not an ad. E's "the catch" moment (the linter catching the agent live)
can go inside D's agents beat as real footage.
