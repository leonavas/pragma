//! Scenes 6 (one Rust binary + linter), 7 (made for agents) and 8 (close + call to action).
use super::*;

const TOOLS: [&str; 12] = [
    "vite.config.js", "esbuild", "webpack.config.js", "postcss.config.js", "tsconfig.json", ".eslintrc",
    ".prettierrc", "babel.config.js", "tailwind.config.js", "jest.config.js", "nodemon.json", "rollup.config.js",
];

/// The binary: a rounded tile with the mark inside.
fn binary_tile<'a>(id: &str, cx: f32, cy: f32, size: f32, glow: f32) -> Svgr<'a> {
    let r = size * 0.22;
    let x = cx - size / 2.0;
    let y = cy - size / 2.0;
    fframes::svgr!(
        <g>
            {blur(&format!("bt-sh-{id}"), size * 0.12, rect(x, y + size * 0.08, size, size, r, "#000000", 0.6))}
            {if glow > 0.0 { blur(&format!("bt-gl-{id}"), size * 0.10, outline(x, y, size, size, r, LIME, size * 0.05, 0.6 * glow)) } else { Svgr::empty() }}
            <rect x={x} y={y} width={size} height={size} rx={r} fill="#0b0e12" />
            <rect x={x} y={y} width={size} height={size} rx={r} fill="none" stroke={LIME} stroke-width={size * 0.012} opacity="0.7" />
            {mark(id, cx, cy, size * 0.5, 0.0)}
        </g>
    )
}

// ---------- scene 6: one binary, and the linter ----------

const BAD: [&str; 5] = [
    "<section class=\"flex flex-col gap-6\">",
    "  <h1 class=\"text-4xl font-semibold\">Your app starts here.",
    "  <p class=\"text-lg text-mute\">Edit and save.</p>",
    "  <button type=\"button\" class=\"btn\"></button>",
    "</section>",
];

pub fn scene6<'a>(t: f32) -> Svgr<'a> {
    let s0 = PARA[5];
    if t < s0 - 0.5 || t > PARA[6] + 0.2 {
        return Svgr::empty();
    }
    let mut v: Vec<Svgr> = Vec::new();
    let to_linter = ease_in_out(prog(t, LINTER - 0.5, 0.8));
    // the tool cloud, sucked into the binary
    let suck = ease_in(prog(t, BINARY - 0.2, 0.7));
    if suck < 1.0 {
        for (i, name) in TOOLS.iter().enumerate() {
            let a = i as f32 / TOOLS.len() as f32 * std::f32::consts::TAU + t * 0.25;
            let rad = lerp(330.0, 470.0, rnd(i, 1.0));
            let (x0, y0) = (960.0 + a.cos() * rad * 1.35, 520.0 + a.sin() * rad * 0.85);
            let x = lerp(x0, 960.0, suck);
            let y = lerp(y0, 520.0, suck);
            let (op, sc) = pop(t, s0 - 0.3 + i as f32 * 0.06, 0.4);
            v.push(chip(name, x, y, "#2a3037", MUTED, op * (1.0 - suck), sc * lerp(1.0, 0.3, suck)));
        }
    }
    // the binary tile, centre then aside for the install, then small in the corner
    let tin = prog(t, BINARY, 0.5);
    if tin > 0.0 {
        let side = ease_in_out(prog(t, INSTALL - 0.3, 0.7));
        let cx = lerp(960.0, 560.0, side);
        let cy = lerp(500.0, 480.0, side);
        let size = lerp(300.0, 240.0, side);
        let tsc = lerp(1.3, 1.0, ease_expo(tin)) * (1.0 + 0.03 * bump(t, COMPILES, 0.3) + 0.03 * bump(t, CHECKS, 0.3) + 0.03 * bump(t, SERVES, 0.3) + 0.03 * bump(t, BUNDLES, 0.3));
        let glow = 0.5 + 0.5 * (1.0 - prog(t, BINARY, 2.0));
        let mut tile = vec![binary_tile("bin", cx, cy, size, glow)];
        let (rop, rsc) = pop(t, RUST, 0.45);
        tile.push(group(scale_at(cx, cy + size * 0.5 + 70.0, rsc), rop, text("one binary · written in Rust", cx, cy + size * 0.5 + 80.0, 34.0, SANS, "800", INK, "middle", 1.0)));
        // verbs orbiting the tile
        let verbs = [("compiles", COMPILES, -1.0, -1.0), ("checks", CHECKS, 1.0, -1.0), ("serves", SERVES, -1.0, 1.0), ("bundles", BUNDLES, 1.0, 1.0)];
        for (name, at, dx, dy) in verbs.iter() {
            let (op, sc) = pop(t, *at, 0.4);
            let vx = cx + dx * (size * 0.5 + 150.0);
            let vy = cy + dy * (size * 0.3 + 20.0);
            tile.push(line(cx + dx * size * 0.5, cy + dy * size * 0.2, vx - dx * 70.0, vy, LIME, 2.0, 0.4 * op * (1.0 - side)));
            tile.push(chip(name, vx, vy, LIME, LIME_INK, op * (1.0 - side), sc));
        }
        v.push(group(scale_at(cx, cy, tsc), clamp01(tin * 3.0) * (1.0 - to_linter), all(tile)));
        v.push(burst(t, BINARY, 960.0, 500.0, 120.0, 700.0, LIME));
    }
    // no Vite, no esbuild, no config
    let nos = [("Vite", NOVITE, 640.0), ("esbuild", NOESBUILD, 960.0), ("config", NOCONFIG, 1280.0)];
    let nos_out = ease_in(prog(t, INSTALL - 0.4, 0.4));
    for (name, at, x) in nos.iter() {
        let (op, sc) = pop(t, *at, 0.35);
        let strike = ease_out(prog(t, at + 0.25, 0.3));
        let w = name.len() as f32 * 30.0 + 20.0;
        let y = 900.0;
        let body = fframes::svgr!(
            <g>
                {text(name.to_string(), *x, y, 56.0, SANS, "800", if strike > 0.5 { ASH } else { INK }, "middle", 1.0)}
                {line(x - w / 2.0, y - 18.0, x - w / 2.0 + w * strike, y - 18.0, WARN, 6.0, 1.0)}
            </g>
        );
        v.push(group(scale_at(*x, y, sc), op * (1.0 - nos_out), body));
    }
    // install: a terminal next to the tile
    let (iop, ioff) = appear(t, INSTALL - 0.1);
    if iop > 0.0 && to_linter < 1.0 {
        let (x, y, w, h) = (860.0, 300.0, 900.0, 360.0);
        let lines = [
            ("$ curl -fsSL …/install.sh | sh", INK, 0.0),
            ("$ pragma new my-app", INK, 0.6),
            ("$ cd my-app && pragma dev", INK, 1.1),
            ("ready on localhost:5180", LIME, 1.6),
        ];
        let body = all(lines.iter().enumerate().map(|(i, (s, c, d))| code(s, x + 40.0, y + 120.0 + i as f32 * 50.0, 24.0, c, prog(t, INSTALL + d, 0.2))).collect());
        let card = glass("install", x, y, w, h, 22.0, 0.0, "terminal", body);
        v.push(group(format!("translate({} 0) {}", 120.0 * ioff, bob(t, 0.6, x + w / 2.0, y + h / 2.0)), iop * (1.0 - to_linter), card));
    }
    // the linter reads everything
    let (lop, loff) = appear(t, LINTER - 0.1);
    if lop > 0.0 {
        let (x, y, w, h) = (150.0, 170.0, 1000.0, 470.0);
        let mut lines = Vec::new();
        let squig = [(2usize, UNKNOWN, 23.0 * 0.7 * 23.0, 9.0), (1, UNCLOSED, 23.0 * 0.7 * 50.0, 4.0), (3, NOLABEL, 23.0 * 0.7 * 2.0, 44.0)];
        for (i, s) in BAD.iter().enumerate() {
            let ly = y + 120.0 + i as f32 * 52.0;
            lines.push(code(s, x + 44.0, ly, 23.0, if s.trim_start().starts_with('<') { TAG } else { INK }, prog(t, LINTER + i as f32 * 0.08, 0.2)));
        }
        for (k, (row, at, off, len)) in squig.iter().enumerate() {
            let p = ease_out(prog(t, *at, 0.35));
            let ly = y + 120.0 + *row as f32 * 52.0 + 10.0;
            let sx = x + 44.0 + off;
            let sw = len * 23.0 * 0.7 * p;
            let col = if k == 2 { WARN } else { "#ff6b6b" };
            lines.push(path(format!("M{sx} {ly} q4 6 8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0 t8 0"), col, 2.5, clamp01(p * 3.0) * if sw > 0.0 { 1.0 } else { 0.0 }));
        }
        // scanning line
        let scan = ((t - READS) / 1.6).clamp(0.0, 1.0);
        if scan > 0.0 && scan < 1.0 {
            let sy = lerp(y + 80.0, y + h - 30.0, scan);
            lines.push(rect(x + 20.0, sy, w - 40.0, 3.0, 1.5, LIME, 0.8));
            lines.push(rect(x + 20.0, sy - 40.0, w - 40.0, 40.0, 0.0, LIME, 0.06));
        }
        let card = glass("lint", x, y, w, h, 22.0, 0.0, "routes/index.html", all(lines));
        // what it reads
        let reads = ["JavaScript", "HTML", "CSS", "accessibility"];
        let mut chips = Vec::new();
        for (i, r) in reads.iter().enumerate() {
            let (op, sc) = pop(t, READS + 0.4 + i as f32 * 0.3, 0.4);
            chips.push(chip(r, 1420.0, 260.0 + i as f32 * 70.0, "#2a3037", INK, op * (1.0 - prog(t, UNKNOWN - 0.3, 0.4)), sc));
        }
        // problems
        let probs = [
            ("routes/index.html:2:3 error [html/syntax] <h1> is not closed", "#ff6b6b", UNCLOSED),
            ("routes/index.html:3:6 error [css/unknown-class] class \"text-mute\"…", "#ff6b6b", UNKNOWN),
            ("routes/index.html:4:3 warning [a11y/accessible-name] <button> without…", WARN, NOLABEL),
        ];
        let (px, py, pw, ph) = (150.0, 680.0, 1620.0, 250.0);
        let mut pl = Vec::new();
        for (i, (s, c, at)) in probs.iter().enumerate() {
            pl.push(code(s, px + 40.0, py + 110.0 + i as f32 * 42.0, 20.0, c, prog(t, at + 0.15, 0.25)));
        }
        let pcard = glass("problems", px, py, pw, ph, 18.0, 0.0, "$ pragma build", all(pl));
        let (nop, nsc) = pop(t, NOPE - 0.05, 0.4);
        let nope = fframes::svgr!(
            <g>
                {text("Nope.", 1460.0, 470.0, 140.0, SANS, "800", INK, "middle", 1.0)}
                {chip("build stopped · 2 errors, 1 warning", 1460.0, 540.0, "#ff6b6b", "#1a0505", 1.0, 1.0)}
            </g>
        );
        let exit = ease_in(prog(t, PARA[6] - 0.8, 0.7));
        let tr = format!("translate(0 {}) {}", 60.0 * loff, shake(t, NOPE, 10.0));
        v.push(group(
            format!("{} {}", tr, scale_at(960.0, 540.0, 1.0 + 0.1 * exit)),
            lop * (1.0 - exit),
            fframes::svgr!(<g>{card}{all(chips)}{group(String::new(), prog(t, UNKNOWN - 0.6, 0.4), pcard)}{group(scale_at(1460.0, 470.0, nsc), nop, nope)}</g>),
        ));
        // the binary sits small in the corner while it reads
        let (cop, _) = pop(t, LINTER, 0.5);
        v.push(group(String::new(), cop * (1.0 - exit), fframes::svgr!(<g>{binary_tile("bin-s", 1700.0, 110.0, 90.0, 0.0)}{text("linter · Rust", 1630.0, 120.0, 24.0, MONO, "400", MUTED, "end", 1.0)}</g>)));
    }
    all(v)
}

// ---------- scene 7: made for agents ----------

const TREE7: [(&str, bool); 12] = [
    ("my-app/", false), ("  AGENTS.md", true), ("  .pragma/docs/", false), ("    components.md", false), ("    css.md", false),
    ("    forms.md", false), ("    routes.md", false), ("    state.md", false), ("  routes/", false), ("  lib/", false),
    ("  pragma.json", false), ("", false),
];

const AGENTS_MD: [&str; 9] = [
    "# AGENTS.md",
    "A pragma app uses native HTML, CSS and JS",
    "without a framework.",
    "",
    "## Rules",
    "- Use plain JS (ES modules).",
    "- Do not put HTML in JS.",
    "- Write strict HTML. Close every tag.",
    "- Compute derived values in functions.",
];

pub fn scene7<'a>(t: f32) -> Svgr<'a> {
    let s0 = PARA[6];
    if t < s0 - 0.5 || t > THATS + 0.2 {
        return Svgr::empty();
    }
    let mut v: Vec<Svgr> = Vec::new();
    v.push(kinetic("the part I'm proudest of.", t, PROUD - 0.2, AGENTS - 0.1, 540.0, 80.0, INK));
    // "made for agents" with an agent cursor
    let (aop, asc) = pop(t, AGENTS - 0.05, 0.5);
    let aout = ease_in(prog(t, AGENTSMD - 0.5, 0.4));
    if aop > 0.0 && aout < 1.0 {
        let blink = if (t * 2.4).fract() < 0.55 { 1.0 } else { 0.0 };
        let body = fframes::svgr!(
            <g>
                {text("made for agents", 930.0, 575.0, 110.0, SANS, "800", LIME, "middle", 1.0)}
                {rect(1395.0, 490.0, 8.0, 104.0, 3.0, LIME, blink)}
            </g>
        );
        v.push(group(scale_at(960.0, 540.0, asc * (1.0 + 0.04 * aout)), aop * (1.0 - aout), body));
        v.push(burst(t, AGENTS, 960.0, 540.0, 120.0, 800.0, LIME));
    }
    // the app explains itself: AGENTS.md + docs
    let docs_out = ease_in(prog(t, SLIPS - 0.6, 0.5));
    let (top, toff) = appear(t, AGENTSMD - 0.3);
    if top > 0.0 && docs_out < 1.0 {
        let (x, y, w, h) = (150.0, 170.0, 560.0, 700.0);
        let mut tl = Vec::new();
        for (i, (s, hl)) in TREE7.iter().enumerate() {
            let ly = y + 120.0 + i as f32 * 46.0;
            let is_doc = s.ends_with(".md") && !hl;
            let lit = if *hl { prog(t, AGENTSMD, 0.3) } else if is_doc { prog(t, DOCS + (i as f32 - 3.0) * 0.18, 0.25) } else { 0.0 };
            if lit > 0.0 {
                tl.push(rect(x + 24.0, ly - 30.0, w - 48.0, 42.0, 8.0, LIME, 0.14 * lit));
            }
            tl.push(code(s, x + 44.0, ly, 23.0, if lit > 0.5 { LIME } else if s.ends_with('/') { INK } else { MUTED }, 1.0));
        }
        let tree = glass("tree", x, y, w, h, 22.0, 0.0, "my-app", all(tl));
        v.push(group(format!("translate({} 0) {}", -110.0 * toff, bob(t, 0.4, x + w / 2.0, y + h / 2.0)), top * (1.0 - docs_out), tree));
        let (mop, moff) = appear(t, AGENTSMD + 0.3);
        if mop > 0.0 {
            let (x, y, w, h) = (780.0, 170.0, 990.0, 560.0);
            let ml = all(AGENTS_MD.iter().enumerate().map(|(i, s)| {
                let col = if s.starts_with('#') { LIME } else { INK };
                code(s, x + 44.0, y + 120.0 + i as f32 * 46.0, 23.0, col, prog(t, AGENTSMD + 0.4 + i as f32 * 0.08, 0.2))
            }).collect());
            let card = glass("agentsmd", x, y, w, h, 22.0, 0.0, "AGENTS.md", ml);
            let (cop, csc) = pop(t, ONEWAY, 0.45);
            v.push(group(format!("translate({} 0) {}", 110.0 * moff, bob(t, 1.9, x + w / 2.0, y + h / 2.0)), mop * (1.0 - docs_out), fframes::svgr!(<g>{card}{chip("one clear way to do each thing", x + w / 2.0, y + h + 70.0, LIME, LIME_INK, cop, csc)}</g>)));
        }
    }
    // the loop: the agent slips, the check says where and how, the agent fixes it
    let loop_out = ease_in(prog(t, SUGGEST - 0.5, 0.5));
    let (eop, eoff) = appear(t, SLIPS - 0.3);
    if eop > 0.0 && loop_out < 1.0 {
        let (x, y, w, h) = (150.0, 200.0, 760.0, 360.0);
        let fixed = t > FIXES + 0.2;
        let n_fix = ((t - FIXES - 0.2) / 0.05).clamp(0.0, 20.0) as usize;
        let add = &" aria-label=\"Close\""[..n_fix.min(19)];
        let lines = fframes::svgr!(
            <g>
                {code("<header class=\"flex justify-between\">", x + 40.0, y + 130.0, 22.0, TAG, 1.0)}
                {code("  <h1>my-app</h1>", x + 40.0, y + 176.0, 22.0, TAG, 1.0)}
                {code(&format!("  <button type=\"button\" class=\"btn\"{add}>"), x + 40.0, y + 222.0, 22.0, if fixed { LIME } else { INK }, 1.0)}
                {code("</header>", x + 40.0, y + 268.0, 22.0, TAG, 1.0)}
            </g>
        );
        let card = glass("agent-ed", x, y, w, h, 22.0, if t > DONE { prog(t, DONE, 0.3) } else { 0.0 }, "routes/index.html · agent", lines);
        v.push(group(format!("translate({} 0) {}", -110.0 * eoff, bob(t, 0.8, x + w / 2.0, y + h / 2.0)), eop * (1.0 - loop_out), card));
        // terminal with the real diagnostic, lit part by part
        let (x, y, w, h) = (970.0, 200.0, 800.0, 560.0);
        let mut tl = Vec::new();
        tl.push(code("$ pragma check", x + 40.0, y + 110.0, 22.0, INK, prog(t, SLIPS + 0.2, 0.2)));
        let parts: [(&str, f32, f32, f32); 4] = [
            ("routes/index.html", FILE, 0.0, 215.0),
            (":16:3", LINE, 0.0, 215.0),
            ("warning [a11y/accessible-name]", RULE, 0.0, 265.0),
            ("add text, {path} or aria-label", FIX, 0.0, 315.0),
        ];
        let show = prog(t, SLIPS + 0.6, 0.25);
        let mut cx = x + 40.0;
        for (i, (s, at, _, ly0)) in parts.iter().enumerate() {
            let ly = &(y + ly0);
            if i == 2 || i == 3 {
                cx = x + 40.0;
            }
            let wpx = s.len() as f32 * 22.0 * 0.7;
            let lit = ease_out(prog(t, *at, 0.3));
            tl.push(rect(cx - 4.0, ly - 26.0, (wpx + 8.0) * lit, 36.0, 6.0, LIME, 0.18 * lit));
            tl.push(rect(cx, ly + 8.0, wpx * lit, 3.0, 1.5, LIME, lit));
            let col = if i == 2 { WARN } else if lit > 0.5 { LIME } else { INK };
            tl.push(code(s, cx, *ly, 22.0, col, show));
            cx += wpx;
        }
        let labels = [("file", FILE, x + 40.0 + 8.5 * 22.0 * 0.7, 170.0), ("line", LINE, x + 40.0 + 19.5 * 22.0 * 0.7, 170.0), ("rule", RULE, x + w - 90.0, 265.0), ("fix", FIX, x + w - 90.0, 315.0)];
        for (name, at, lx, ly) in labels.iter() {
            let (op, sc) = pop(t, *at + 0.05, 0.35);
            tl.push(chip(name, *lx, y + ly - 8.0, LIME, LIME_INK, op, sc));
        }
        tl.push(code("$ pragma check", x + 40.0, y + 410.0, 22.0, INK, prog(t, AGAIN, 0.2)));
        tl.push(code("no problems found", x + 40.0, y + 456.0, 22.0, LIME, prog(t, DONE - 0.1, 0.2)));
        let card = glass("check", x, y, w, h, 22.0, 0.0, "terminal", all(tl));
        v.push(group(format!("translate({} 0) {}", 110.0 * eoff, bob(t, 2.2, x + w / 2.0, y + h / 2.0)), eop * (1.0 - loop_out), fframes::svgr!(<g>{card}{burst(t, DONE, x + 240.0, y + 448.0, 30.0, 300.0, LIME)}</g>)));
    }
    // not a suggestion in a prompt: in the binary
    let (sop, ssc) = pop(t, SUGGEST - 0.1, 0.45);
    let sout = ease_in(prog(t, ANY - 0.4, 0.4));
    if sop > 0.0 && sout < 1.0 {
        let gone = ease_in_out(prog(t, INBIN - 0.2, 0.6));
        let note = fframes::svgr!(
            <g>
                <rect x="520" y="380" width="560" height="220" rx="18" fill="#2a3037" />
                {fframes::svgr!(<rect x="520" y="380" width="560" height="220" rx="18" fill="none" stroke="#ffffff" stroke-width="2" stroke-dasharray="10 8" opacity="0.3" />)}
                {text("prompt.txt", 560.0, 430.0, 22.0, MONO, "400", MUTED, "start", 1.0)}
                {text("“please remember to add", 560.0, 500.0, 30.0, SANS, "400", INK, "start", 1.0)}
                {text("aria-labels…”", 560.0, 546.0, 30.0, SANS, "400", INK, "start", 1.0)}
            </g>
        );
        v.push(group(format!("translate({} {}) rotate({} 800 490) {}", -200.0 * gone, 260.0 * gone * gone, -4.0 - 18.0 * gone, scale_at(800.0, 490.0, ssc)), sop * (1.0 - gone) * (1.0 - sout), note));
        let (bop, bsc) = pop(t, INBIN - 0.05, 0.5);
        let tile = fframes::svgr!(
            <g>
                {binary_tile("rules", 1180.0, 490.0, 260.0, 0.6 + 0.4 * bump(t, INBIN, 1.0))}
                {text("the rules live in the binary", 1180.0, 700.0, 34.0, SANS, "800", INK, "middle", 1.0)}
            </g>
        );
        v.push(group(format!("{} {}", scale_at(1180.0, 490.0, lerp(1.3, 1.0, ease_expo(prog(t, INBIN, 0.4))) * bsc), shake(t, INBIN + 0.1, 8.0)), bop * (1.0 - sout), fframes::svgr!(<g>{tile}{burst(t, INBIN + 0.1, 1180.0, 490.0, 140.0, 600.0, LIME)}</g>)));
    }
    // any agent: the same fast, accessible site
    let any_out = ease_in(prog(t, ACCESS + 1.0, 0.5));
    for i in 0..3 {
        let (op, sc) = pop(t, ANY + i as f32 * 0.18, 0.5);
        if op <= 0.0 || any_out >= 1.0 {
            continue;
        }
        let (w, h) = (480.0, 360.0);
        let x = 210.0 + i as f32 * 520.0;
        let y = 300.0;
        let body = fframes::svgr!(
            <g>
                {skeleton(x + 36.0, y + 96.0, w - 72.0, 0.0)}
            </g>
        );
        let card = glass(&format!("any{i}"), x, y, w, h, 18.0, prog(t, ACCESS + i as f32 * 0.1, 0.3), &format!("agent {}", i + 1), body);
        let (c1, s1) = pop(t, ACCESS + i as f32 * 0.1, 0.35);
        let (c2, s2) = pop(t, ACCESS + 0.25 + i as f32 * 0.1, 0.35);
        let badges = fframes::svgr!(
            <g>
                {chip("fast", x + 90.0, y + h + 50.0, LIME, LIME_INK, c1, s1)}
                {chip("accessible", x + 250.0, y + h + 50.0, LIME, LIME_INK, c2, s2)}
            </g>
        );
        v.push(group(format!("{} {}", scale_at(x + w / 2.0, y + h / 2.0, sc), bob(t, i as f32 * 1.3, x + w / 2.0, y + h / 2.0)), op * (1.0 - any_out), fframes::svgr!(<g>{card}{badges}</g>)));
    }
    all(v)
}

// ---------- scene 8: close ----------

const ASK_PROMPT: &str = "Build my site with pragma";

pub fn scene8<'a>(t: f32) -> Svgr<'a> {
    if t < THATS - 1.2 {
        return Svgr::empty();
    }
    let mut v: Vec<Svgr> = Vec::new();
    // logo again, with the tagline
    let up = ease_in_out(prog(t, TRY - 0.5, 0.7));
    let lout = ease_in(prog(t, FINAL - 1.6, 0.5));
    let in_p = prog(t, THATS, 0.5);
    if t >= THATS && lout < 1.0 {
        let (cx, cy) = (lerp(690.0, 850.0, up), lerp(430.0, 150.0, up));
        let mh = lerp(240.0, 90.0, up);
        let sc = lerp(1.25, 1.0, ease_expo(in_p));
        let wsize = lerp(140.0, 56.0, up);
        let logo = fframes::svgr!(
            <g>
                {mark("close", cx, cy, mh, 0.4 + 0.6 * (1.0 - prog(t, THATS, 2.0)))}
                {text("pragma", cx + mh * 0.42, cy + wsize * 0.33, wsize, RETO, "400", INK, "start", 1.0)}
            </g>
        );
        v.push(group(scale_at(cx, cy, sc), clamp01(in_p * 3.0) * (1.0 - lout), logo));
        v.push(burst(t, THATS, 690.0, 430.0, 120.0, 900.0, LIME));
        let (aop, asc) = pop(t, SPEED, 0.45);
        let (bop, bsc) = pop(t, EVERYTHING, 0.45);
        v.push(group(scale_at(960.0, 680.0, asc), aop * (1.0 - up), text("The speed of plain HTML.", 960.0, 690.0, 56.0, SANS, "800", INK, "middle", 1.0)));
        v.push(group(scale_at(960.0, 770.0, bsc), bop * (1.0 - up), text("Everything you need to scale.", 960.0, 780.0, 56.0, SANS, "800", LIME, "middle", 1.0)));
        let feats = ["components", "reactive state", "one Rust binary", "built-in linter"];
        // on screen from "the speed of plain HTML" until "deploy it", so they can be read
        let fout = ease_in(prog(t, DEPLOY - 0.4, 0.4));
        for (i, ft) in feats.iter().enumerate() {
            let (fop, fsc) = pop(t, SPEED + 0.9 + i as f32 * 0.35, 0.45);
            v.push(chip(ft, 510.0 + i as f32 * 300.0, 900.0, "#2a3037", INK, fop * (1.0 - fout), fsc * 1.15));
        }
    }
    v.push(converge(t, THATS, 690.0, 430.0));
    // the call to action: the prompt bar from the start comes back
    let (pop_, psc) = pop(t, TRY - 0.1, 0.5);
    let cta_out = ease_in(prog(t, FINAL - 1.6, 0.5));
    if pop_ > 0.0 && cta_out < 1.0 {
        let cy = 400.0;
        let w = 900.0;
        let x = 960.0 - w / 2.0;
        let n = ((t - ASKAGENT - 0.1) / 1.2 * ASK_PROMPT.len() as f32).clamp(0.0, ASK_PROMPT.len() as f32) as usize;
        let sent = ASKAGENT + 1.4;
        let tx = x + 112.0;
        let edge = 0.16 + 0.6 * bump(t, sent, 0.6);
        let bar = fframes::svgr!(
            <g>
                {blur("sh-cta", 28.0, rect(x + 10.0, cy - 30.0, w - 20.0, 92.0, 46.0, "#000000", 0.6))}
                <rect x={x} y={cy - 46.0} width={w} height="92" rx="46" fill={CARD} opacity="0.9" />
                <rect x={x} y={cy - 46.0} width={w} height="92" rx="46" fill="none" stroke={LIME} stroke-width="2" opacity={edge} />
                {circle(x + 58.0, cy, 24.0, LIME, 0.14 + 0.3 * bump(t, sent, 0.5))}
                {text("AI", x + 58.0, cy + 8.0, 20.0, SANS, "800", LIME, "middle", 1.0)}
                {text(ASK_PROMPT[..n].to_string(), tx, cy + 13.0, 36.0, SANS, "400", INK, "start", 1.0)}
                {text(if n == 0 { "Ask your agent" } else { "" }, tx, cy + 13.0, 36.0, SANS, "400", ASH, "start", 1.0)}
                {rect(tx + n as f32 * 17.6 + 4.0, cy - 22.0, 3.0, 44.0, 1.5, LIME, if t < sent && (t * 2.4).fract() < 0.6 { 1.0 } else { 0.0 })}
            </g>
        );
        let (gop, gsc) = pop(t, TRY, 0.45);
        v.push(group(scale_at(960.0, 290.0, gsc), gop * (1.0 - cta_out), text("Give it a try.", 960.0, 300.0, 64.0, SANS, "800", INK, "middle", 1.0)));
        v.push(group(scale_at(960.0, cy, psc), pop_ * (1.0 - cta_out), bar));
        v.push(burst(t, sent, 960.0, cy, 60.0, 560.0, LIME));
        // deploy: a pill, then the page lands at once
        let (dop, dsc) = pop(t, DEPLOY - 0.1, 0.4);
        let live = t > DEPLOY + 0.7;
        let pill_w = 260.0;
        let pp = ease_in_out(prog(t, DEPLOY, 0.7));
        let pill = fframes::svgr!(
            <g>
                <rect x={960.0 - pill_w / 2.0} y="500" width={pill_w} height="56" rx="28" fill="#2a3037" />
                <rect x={960.0 - pill_w / 2.0} y="500" width={pill_w * pp} height="56" rx="28" fill={LIME} opacity="0.85" />
                {text(if live { "live" } else { "deploying…" }, 960.0, 537.0, 24.0, SANS, "600", if pp > 0.55 { LIME_INK } else { INK }, "middle", 1.0)}
            </g>
        );
        let page_in = pop(t, FEEL - 0.1, 0.45);
        v.push(group(scale_at(960.0, 528.0, dsc), dop * (1.0 - cta_out) * (1.0 - page_in.0), pill));
        if page_in.0 > 0.0 {
            let (x, y, w, h) = (560.0, 500.0, 800.0, 420.0);
            let body = fframes::svgr!(
                <g>
                    {text("my-site", x + 60.0, y + 150.0, 48.0, SANS, "800", INK, "start", 1.0)}
                    {text("Built by an agent. Fast on the first load.", x + 60.0, y + 200.0, 24.0, SANS, "400", MUTED, "start", 1.0)}
                    <rect x={x + 60.0} y={y + 240.0} width="200" height="58" rx="29" fill={LIME} />
                    {text("Get started", x + 160.0, y + 277.0, 22.0, SANS, "600", LIME_INK, "middle", 1.0)}
                    {rect(x + 60.0, y + 330.0, w - 120.0, 60.0, 12.0, "#ffffff", 0.05)}
                </g>
            );
            let card = glass("site", x, y, w, h, 22.0, prog(t, FIRSTLOAD, 0.3), "my-site.com", body);
            let (fop, fsc) = pop(t, FIRSTLOAD, 0.4);
            v.push(group(scale_at(960.0, 710.0, page_in.1), page_in.0 * (1.0 - cta_out), fframes::svgr!(<g>{card}{sweep("site", t, FEEL, x, y, w, h, 22.0)}{chip("first load", x + w - 110.0, y + h - 40.0, LIME, LIME_INK, fop, fsc)}</g>)));
            v.push(burst(t, FEEL, 960.0, 710.0, 100.0, 700.0, LIME));
        }
    }
    // final: black, the last hit, the logo and where to get it
    let fin = prog(t, FINAL, 0.5);
    if t >= FINAL - 1.2 {
        v.push(converge(t, FINAL, 670.0, 470.0));
    }
    if t >= FINAL {
        let sc = lerp(1.3, 1.0, ease_expo(fin)) * (1.0 + 0.015 * (t - FINAL));
        let logo = fframes::svgr!(
            <g>
                {mark("final", 670.0, 470.0, 260.0, 0.5 + 0.5 * (1.0 - prog(t, FINAL, 2.0)))}
                {text("pragma", 670.0 + 260.0 * 0.42, 470.0 + 150.0 * 0.33, 150.0, RETO, "400", INK, "start", 1.0)}
            </g>
        );
        v.push(group(scale_at(960.0, 470.0, sc), clamp01(fin * 3.0), logo));
        let (uop, usc) = pop(t, FINAL + 0.8, 0.5);
        v.push(group(scale_at(960.0, 720.0, usc), uop, fframes::svgr!(
            <g>
                {text("the web framework for agents", 960.0, 740.0, 40.0, SANS, "600", MUTED, "middle", 1.0)}
            </g>
        )));
        v.push(burst(t, FINAL, 960.0, 470.0, 140.0, 1000.0, LIME));
        v.push(burst(t, FINAL + 0.15, 960.0, 470.0, 100.0, 700.0, INK));
        v.push(rect(0.0, 0.0, W, H, 0.0, LIME, 0.25 * (1.0 - prog(t, FINAL, 0.5))));
    }
    // flash on "That's pragma"
    if t >= THATS {
        v.push(rect(0.0, 0.0, W, H, 0.0, LIME, 0.18 * (1.0 - prog(t, THATS, 0.5))));
    }
    all(v)
}
