//! pragma explainer, direction D "The Founder's Pitch" (design/video/index.html).
//! Scenes 1–5 (hook, problem, trade-off, plain HTML doesn't scale, reveal). Particle field in SkSL
//! (particles.sksl) + glass UI cards drawn here as SVG, timed to the narration (timeline.rs, from
//! prod/timeline.py). Audio is mixed after the render (prod/mix_audio.py).
use fframes::{AudioMap, Color, Duration, FFramesContext, Frame, Shader, ShaderUniforms, Svgr, Video, include_media_dir};

mod timeline;
use timeline::*;
mod finale;

include_media_dir!(pub struct VideoMedia, "media");

pub const WIDTH: usize = 1920;
pub const HEIGHT: usize = 1080;
const W: f32 = WIDTH as f32;
const H: f32 = HEIGHT as f32;

const SANS: &str = "Inter";
const MONO: &str = "Martian Mono SemiExpanded";
const RETO: &str = "Pragma Reto";
const LIME: &str = "#c8f560";
const LIME_INK: &str = "#1a2005";
const INK: &str = "#eef1f4";
const MUTED: &str = "#8b939c";
const ASH: &str = "#5d646c";
const CARD: &str = "#0d1116";
const TAG: &str = "#a9c97a";
const WARN: &str = "#e0a955";

pub struct Explainer<'a> {
    pub media: &'a VideoMedia,
    particles: Shader,
}

impl<'a> Explainer<'a> {
    pub fn new(media: &'a VideoMedia) -> Self {
        Self { media, particles: Shader::sksl(include_str!("particles.sksl")) }
    }
}

impl std::fmt::Debug for Explainer<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Explainer").finish()
    }
}

// ---------- time and easing ----------

fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}
fn prog(t: f32, start: f32, dur: f32) -> f32 {
    clamp01((t - start) / dur)
}
fn ease_out(x: f32) -> f32 {
    1.0 - (1.0 - x).powi(3)
}
fn ease_in(x: f32) -> f32 {
    x * x * x
}
fn ease_in_out(x: f32) -> f32 {
    if x < 0.5 { 4.0 * x * x * x } else { 1.0 - (-2.0 * x + 2.0).powi(3) / 2.0 }
}
fn ease_expo(x: f32) -> f32 {
    if x >= 1.0 { 1.0 } else { 1.0 - 2f32.powf(-10.0 * x) }
}
fn ease_back(x: f32) -> f32 {
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (x - 1.0).powi(3) + c1 * (x - 1.0).powi(2)
}
fn lerp(a: f32, b: f32, x: f32) -> f32 {
    a + (b - a) * x
}
/// 0..1..0 inside [start, start+dur].
fn bump(t: f32, start: f32, dur: f32) -> f32 {
    let p = (t - start) / dur;
    if (0.0..1.0).contains(&p) { (p * std::f32::consts::PI).sin() } else { 0.0 }
}
fn rnd(i: usize, salt: f32) -> f32 {
    let x = ((i as f32 + 1.0) * 12.9898 + salt * 78.233).sin() * 43758.547;
    x - x.floor()
}

/// Pop-in from `start`: (opacity, scale) with a small overshoot.
fn pop(t: f32, start: f32, dur: f32) -> (f32, f32) {
    let p = prog(t, start, dur);
    (clamp01(p * 2.5), lerp(0.86, 1.0, ease_back(p)))
}
/// Entrance from `start` over 0.55 s: (opacity, offset 0..1 still to travel).
fn appear(t: f32, start: f32) -> (f32, f32) {
    let p = prog(t, start, 0.55);
    (clamp01(p * 2.0), 1.0 - ease_expo(p))
}

// ---------- transforms ----------

fn scale_at(cx: f32, cy: f32, s: f32) -> String {
    format!("translate({cx} {cy}) scale({s}) translate({} {})", -cx, -cy)
}
/// Gentle float for cards (y offset and a hair of rotation).
fn bob(t: f32, seed: f32, cx: f32, cy: f32) -> String {
    let dy = 7.0 * (t * 1.05 + seed).sin();
    let rot = 0.35 * (t * 0.8 + seed * 1.7).sin();
    format!("translate(0 {dy}) rotate({rot} {cx} {cy})")
}
fn shake(t: f32, start: f32, amp: f32) -> String {
    let k = (1.0 - prog(t, start, 0.45)) * if t >= start { 1.0 } else { 0.0 };
    let dx = (t * 83.0).sin() * amp * k;
    let dy = (t * 61.0).cos() * amp * 0.6 * k;
    format!("translate({dx} {dy})")
}

// ---------- primitives ----------

fn group<'a>(transform: String, op: f32, child: Svgr<'a>) -> Svgr<'a> {
    if op <= 0.001 {
        return Svgr::empty();
    }
    fframes::svgr!(<g transform={transform} opacity={op.min(1.0)}>{child}</g>)
}

fn all<'a>(v: Vec<Svgr<'a>>) -> Svgr<'a> {
    v.into_iter().collect()
}

#[allow(clippy::too_many_arguments)]
fn text<'a>(s: impl Into<String>, x: f32, y: f32, size: f32, font: &'a str, weight: &'a str, fill: &'a str, anchor: &'a str, op: f32) -> Svgr<'a> {
    let s: String = s.into();
    if op <= 0.001 || s.is_empty() {
        return Svgr::empty();
    }
    fframes::svgr!(
        <text x={x} y={y} font-family={font} font-size={size} font-weight={weight} fill={fill} text-anchor={anchor} opacity={op}>{s}</text>
    )
}

/// Monospace line: leading spaces become an x offset (svg text trims them).
fn code<'a>(s: &str, x: f32, y: f32, size: f32, fill: &'a str, op: f32) -> Svgr<'a> {
    let indent = s.len() - s.trim_start().len();
    text(s.trim_start().to_string(), x + indent as f32 * size * 0.7, y, size, MONO, "400", fill, "start", op)
}

fn rect<'a>(x: f32, y: f32, w: f32, h: f32, r: f32, fill: &'a str, op: f32) -> Svgr<'a> {
    if op <= 0.001 || w <= 0.0 || h <= 0.0 {
        return Svgr::empty();
    }
    fframes::svgr!(<rect x={x} y={y} width={w} height={h} rx={r} fill={fill} opacity={op} />)
}

#[allow(clippy::too_many_arguments)]
fn outline<'a>(x: f32, y: f32, w: f32, h: f32, r: f32, stroke: &'a str, sw: f32, op: f32) -> Svgr<'a> {
    if op <= 0.001 {
        return Svgr::empty();
    }
    fframes::svgr!(<rect x={x} y={y} width={w} height={h} rx={r} fill="none" stroke={stroke} stroke-width={sw} opacity={op} />)
}

fn circle<'a>(cx: f32, cy: f32, r: f32, fill: &'a str, op: f32) -> Svgr<'a> {
    if op <= 0.001 || r <= 0.0 {
        return Svgr::empty();
    }
    fframes::svgr!(<circle cx={cx} cy={cy} r={r} fill={fill} opacity={op} />)
}

fn ring<'a>(cx: f32, cy: f32, r: f32, stroke: &'a str, w: f32, op: f32) -> Svgr<'a> {
    if op <= 0.001 || r <= 0.0 {
        return Svgr::empty();
    }
    fframes::svgr!(<circle cx={cx} cy={cy} r={r} fill="none" stroke={stroke} stroke-width={w} opacity={op} />)
}

#[allow(clippy::too_many_arguments)]
fn line<'a>(x1: f32, y1: f32, x2: f32, y2: f32, stroke: &'a str, w: f32, op: f32) -> Svgr<'a> {
    if op <= 0.001 {
        return Svgr::empty();
    }
    fframes::svgr!(<line x1={x1} y1={y1} x2={x2} y2={y2} stroke={stroke} stroke-width={w} stroke-linecap="round" opacity={op} />)
}

fn path<'a>(d: String, stroke: &'a str, w: f32, op: f32) -> Svgr<'a> {
    if op <= 0.001 {
        return Svgr::empty();
    }
    fframes::svgr!(<path d={d} fill="none" stroke={stroke} stroke-width={w} stroke-linecap="round" stroke-linejoin="round" opacity={op} />)
}

fn blur<'a>(id: &str, std: f32, child: Svgr<'a>) -> Svgr<'a> {
    let url = format!("url(#{id})");
    fframes::svgr!(
        <g>
            <defs><filter id={id.to_string()} x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation={std} /></filter></defs>
            <g filter={url}>{child}</g>
        </g>
    )
}

/// Ring burst: an expanding, fading ring from `start`.
#[allow(clippy::too_many_arguments)]
fn burst<'a>(t: f32, start: f32, cx: f32, cy: f32, r0: f32, r1: f32, color: &'a str) -> Svgr<'a> {
    let p = prog(t, start, 0.8);
    if p <= 0.0 || p >= 1.0 {
        return Svgr::empty();
    }
    ring(cx, cy, lerp(r0, r1, ease_out(p)), color, lerp(6.0, 1.0, p), 0.8 * (1.0 - p))
}

/// A diagonal light sweep across a box, from `start` (0.8 s).
#[allow(clippy::too_many_arguments)]
fn sweep<'a>(id: &str, t: f32, start: f32, x: f32, y: f32, w: f32, h: f32, r: f32) -> Svgr<'a> {
    let p = prog(t, start, 0.8);
    if p <= 0.0 || p >= 1.0 {
        return Svgr::empty();
    }
    let sx = lerp(x - 260.0, x + w + 60.0, ease_in_out(p));
    let clip = format!("sw-{id}");
    let url = format!("url(#{clip})");
    let d = format!("M{sx} {y} l120 0 l-160 {h} l-120 0 Z");
    fframes::svgr!(
        <g>
            <defs><clipPath id={clip.clone()}><rect x={x} y={y} width={w} height={h} rx={r} /></clipPath></defs>
            <g clip-path={url}><path d={d} fill="#ffffff" opacity="0.10" /></g>
        </g>
    )
}

/// Glass card: dark translucent body, thin light edge, soft shadow, optional lime glow edge.
#[allow(clippy::too_many_arguments)]
fn glass<'a>(id: &str, x: f32, y: f32, w: f32, h: f32, r: f32, glow: f32, title: &str, body: Svgr<'a>) -> Svgr<'a> {
    let clip = format!("clip-{id}");
    let clip_url = format!("url(#{clip})");
    let head = 58.0;
    fframes::svgr!(
        <g>
            {blur(&format!("sh-{id}"), 30.0, rect(x + 10.0, y + 30.0, w - 20.0, h, r, "#000000", 0.55))}
            {if glow > 0.0 { blur(&format!("gl-{id}"), 26.0, outline(x, y, w, h, r, LIME, 10.0, 0.55 * glow)) } else { Svgr::empty() }}
            <rect x={x} y={y} width={w} height={h} rx={r} fill={CARD} opacity="0.84" />
            <rect x={x} y={y} width={w} height={head} rx={r} fill="#ffffff" opacity="0.035" />
            <defs><clipPath id={clip.clone()}><rect x={x} y={y + head} width={w} height={h - head} rx={r} /></clipPath></defs>
            <g clip-path={clip_url}>{body}</g>
            {dots(x + 28.0, y + head / 2.0)}
            {text(title.to_string(), x + w / 2.0, y + head / 2.0 + 8.0, 22.0, MONO, "400", MUTED, "middle", 1.0)}
            <rect x={x} y={y} width={w} height={h} rx={r} fill="none" stroke="#ffffff" stroke-width="1.5" opacity="0.14" />
            {outline(x, y, w, h, r, LIME, 2.5, glow)}
        </g>
    )
}

fn dots<'a>(x: f32, y: f32) -> Svgr<'a> {
    (0..3)
        .map(|i| {
            let cx = x + i as f32 * 22.0;
            fframes::svgr!(<circle cx={cx} cy={y} r="6.5" fill="#ffffff" opacity="0.16" />)
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn chip<'a>(s: &str, cx: f32, cy: f32, fill: &'a str, ink: &'a str, op: f32, sc: f32) -> Svgr<'a> {
    if op <= 0.001 {
        return Svgr::empty();
    }
    let w = s.chars().count() as f32 * 13.5 + 40.0;
    let body = fframes::svgr!(
        <g>
            <rect x={cx - w / 2.0} y={cy - 22.0} width={w} height="44" rx="22" fill={fill} />
            {text(s.to_string(), cx, cy + 8.0, 22.0, SANS, "600", ink, "middle", 1.0)}
        </g>
    );
    group(scale_at(cx, cy, sc), op, body)
}

/// Big kinetic line of type, popping in at `start` and out at `end`.
#[allow(clippy::too_many_arguments)]
fn kinetic<'a>(s: &str, t: f32, start: f32, end: f32, y: f32, size: f32, fill: &'a str) -> Svgr<'a> {
    let (op, sc) = pop(t, start, 0.45);
    let out = prog(t, end - 0.35, 0.35);
    if op <= 0.0 || out >= 1.0 {
        return Svgr::empty();
    }
    group(scale_at(960.0, y, sc * (1.0 + 0.04 * out)), op * (1.0 - out), text(s.to_string(), 960.0, y, size, SANS, "800", fill, "middle", 1.0))
}

fn skeleton<'a>(x: f32, y: f32, w: f32, shade: f32) -> Svgr<'a> {
    let rows = [(0.55, 34.0), (0.9, 18.0), (0.8, 18.0), (0.65, 18.0)];
    let mut v = Vec::new();
    let mut yy = y;
    for (i, (fw, hh)) in rows.iter().enumerate() {
        v.push(rect(x, yy, w * fw, *hh, hh / 2.0, "#ffffff", 0.07 + 0.05 * shade));
        yy += hh + if i == 0 { 34.0 } else { 18.0 };
    }
    v.push(rect(x, yy + 18.0, w, 90.0, 14.0, "#ffffff", 0.05 + 0.03 * shade));
    all(v)
}

fn spinner<'a>(cx: f32, cy: f32, r: f32, t: f32, color: &'a str, op: f32) -> Svgr<'a> {
    if op <= 0.0 {
        return Svgr::empty();
    }
    let a = t * 300.0;
    let dash = format!("{} {}", r * 1.6, r * 10.0);
    fframes::svgr!(
        <g opacity={op}>
            <circle cx={cx} cy={cy} r={r} fill="none" stroke="#ffffff" stroke-width="5" opacity="0.10" />
            <circle cx={cx} cy={cy} r={r} fill="none" stroke={color} stroke-width="5" stroke-linecap="round" stroke-dasharray={dash} transform={format!("rotate({a} {cx} {cy})")} />
        </g>
    )
}

/// Horizontal meter: track + fill (0..1) with a moving shimmer on the fill.
#[allow(clippy::too_many_arguments)]
fn meter<'a>(id: &str, t: f32, x: f32, y: f32, w: f32, fill: f32, color: &'a str, op: f32) -> Svgr<'a> {
    if op <= 0.001 {
        return Svgr::empty();
    }
    let fw = (w * fill).max(0.0);
    let sx = x + ((t * 260.0) % (w + 200.0)) - 100.0;
    let clip = format!("mt-{id}");
    let url = format!("url(#{clip})");
    fframes::svgr!(
        <g opacity={op}>
            <rect x={x} y={y} width={w} height="26" rx="6" fill="#ffffff" opacity="0.06" />
            <rect x={x} y={y} width={fw} height="26" rx="6" fill={color} opacity="0.85" />
            <defs><clipPath id={clip.clone()}><rect x={x} y={y} width={fw.max(0.1)} height="26" rx="6" /></clipPath></defs>
            <g clip-path={url}><rect x={sx} y={y} width="60" height="26" fill="#ffffff" opacity="0.25" /></g>
        </g>
    )
}

/// The real pragma mark (design/logo/pipe.svg): a bar and a chevron above its middle, a "p".
fn mark<'a>(id: &str, cx: f32, cy: f32, height: f32, glow: f32) -> Svgr<'a> {
    // pipe.svg units: bar x 8..12, y 4..28; chevron M16 8 L21 13 L16 18 (stroke 4). Bounds 8..23 x 4..28.
    let k = height / 24.0;
    let tr = format!("translate({cx} {cy}) scale({k}) translate(-15.5 -16)");
    let shape = || {
        fframes::svgr!(
            <g transform={tr.clone()}>
                <path d="M8 4H12V28H8Z" fill={LIME} />
                <path d="M16 8L21 13L16 18" fill="none" stroke={LIME} stroke-width="4" stroke-linecap="square" />
            </g>
        )
    };
    fframes::svgr!(
        <g>
            {if glow > 0.0 { group(String::new(), glow.min(1.0), blur(&format!("mg-{id}"), height * 0.12, shape())) } else { Svgr::empty() }}
            {shape()}
        </g>
    )
}

// ---------- scene 1: the hook ----------

const PROMPT: &str = "Build me a website";

fn prompt_bar<'a>(t: f32) -> Svgr<'a> {
    let (op, sc0) = pop(t, OKAY - 0.3, 0.6);
    if op <= 0.0 {
        return Svgr::empty();
    }
    let up = ease_in_out(prog(t, REACT - 0.55, 0.7));
    let cy = lerp(540.0, 168.0, up);
    let sent = ASK + 1.55;
    let s = lerp(1.0, 0.82, up) * sc0 * (1.0 + 0.03 * bump(t, sent, 0.3));
    let n = ((t - ASK) / 1.5 * PROMPT.len() as f32).clamp(0.0, PROMPT.len() as f32) as usize;
    let typed = &PROMPT[..n];
    let typing = t > ASK && t < sent;
    let caret_on = typing || (t * 2.2).fract() < 0.55;
    let w = 860.0;
    let x = 960.0 - w / 2.0;
    let tx = x + 112.0;
    let caret_x = tx + n as f32 * 17.6;
    let edge = 0.16 + 0.5 * bump(t, sent, 0.6);
    let body = fframes::svgr!(
        <g>
            {blur("sh-prompt", 28.0, rect(x + 10.0, cy - 30.0, w - 20.0, 92.0, 46.0, "#000000", 0.6))}
            <rect x={x} y={cy - 46.0} width={w} height="92" rx="46" fill={CARD} opacity="0.88" />
            <rect x={x} y={cy - 46.0} width={w} height="92" rx="46" fill="none" stroke={LIME} stroke-width="2" opacity={edge} />
            {circle(x + 58.0, cy, 24.0 + 6.0 * bump(t, sent, 0.4), LIME, 0.14 + 0.3 * bump(t, sent, 0.5))}
            {text("AI", x + 58.0, cy + 8.0, 20.0, SANS, "800", LIME, "middle", 1.0)}
            {text(typed.to_string(), tx, cy + 13.0, 36.0, SANS, "400", INK, "start", 1.0)}
            {text(if n == 0 { "Ask anything" } else { "" }, tx, cy + 13.0, 36.0, SANS, "400", ASH, "start", 1.0)}
            {rect(caret_x + 4.0, cy - 22.0, 3.0, 44.0, 1.5, LIME, if caret_on && t < REACT { 1.0 } else { 0.0 })}
        </g>
    );
    fframes::svgr!(
        <g>
            {group(scale_at(960.0, cy, s), op, body)}
            {burst(t, sent, 960.0, cy, 60.0, 520.0, LIME)}
        </g>
    )
}

const TREE: [&str; 22] = [
    "node_modules/", "  react/", "  react-dom/", "  scheduler/", "  @babel/runtime/", "  loose-envify/",
    "  js-tokens/", "  react-router/", "  @remix-run/router/", "  react-router-dom/", "  @tanstack/query-core/",
    "  @tanstack/react-query/", "  clsx/", "  zustand/", "  use-sync-external-store/", "  react-hook-form/",
    "  zod/", "  @types/react/", "  csstype/", "  prop-types/", "  object-assign/", "  react-is/",
];

fn react_card<'a>(t: f32, dim: f32) -> Svgr<'a> {
    let (op, off) = appear(t, REACT);
    if op <= 0.0 {
        return Svgr::empty();
    }
    let (x, y, w, h) = (210.0, 300.0, 680.0, 590.0);
    let dt = (t - REACT).max(0.0);
    let scroll = dt * 52.0 + dt * dt * 6.0;
    let lh = 40.0;
    let total = TREE.len() as f32 * lh;
    let lines: Svgr = (0..TREE.len() * 3)
        .filter_map(|i| {
            let ly = y + 110.0 + i as f32 * lh - (scroll % total);
            if ly < y + 40.0 || ly > y + h + 40.0 {
                return None;
            }
            let s = TREE[i % TREE.len()];
            let folder = !s.starts_with("  ");
            Some(code(s, x + 44.0, ly, 24.0, if folder { INK } else { MUTED }, if folder { 0.9 } else { 0.75 }))
        })
        .collect();
    // the card gets heavier: it sinks a little while the tree grows
    let sink = 26.0 * ease_in_out(prog(t, REACT + 0.5, 8.0));
    let card = glass("react", x, y + sink, w, h, 22.0, 0.0, "my-app / App.jsx", lines);
    let label = text("React", x + w / 2.0, y + h + 70.0 + sink, 34.0, SANS, "600", MUTED, "middle", 1.0);
    let tr = format!("translate({} 0) {}", -110.0 * off, bob(t, 0.3, x + w / 2.0, y + h / 2.0));
    group(tr, op * lerp(1.0, 0.38, dim), fframes::svgr!(<g>{card}{label}</g>))
}

const HTML_LINES: [(&str, bool); 9] = [
    ("<!doctype html>", true), ("<html>", true), ("  <style>", true), ("    h1 { font: 600 3rem system-ui }", false),
    ("  </style>", true), ("  <h1>Hello</h1>", true), ("  <script>", true), ("    // a little JavaScript", false), ("  </script>", true),
];

fn html_card<'a>(t: f32, glow: f32) -> Svgr<'a> {
    let (op, off) = appear(t, HTML);
    if op <= 0.0 {
        return Svgr::empty();
    }
    let (x, y, w, h) = (1030.0, 300.0, 680.0, 590.0);
    let lines: Svgr = HTML_LINES
        .iter()
        .enumerate()
        .map(|(i, (s, tag))| {
            let lop = prog(t, HTML + 0.15 + i as f32 * 0.07, 0.25);
            code(s, x + 44.0, y + 120.0 + i as f32 * 46.0, 24.0, if *tag { TAG } else { MUTED }, lop)
        })
        .collect();
    let lift = -14.0 * glow;
    let card = glass("html", x, y + lift, w, h, 22.0, glow, "index.html", lines);
    let label_col = if glow > 0.5 { LIME } else { MUTED };
    let label = text("plain HTML", x + w / 2.0, y + h + 70.0, 34.0, SANS, "600", label_col, "middle", 1.0);
    let (fop, fsc) = pop(t, FAST + 0.1, 0.4);
    let fast = chip("fast", x + w - 70.0, y + h - 46.0 + lift, LIME, LIME_INK, fop, fsc);
    let tr = format!("translate({} 0) {}", 110.0 * off, bob(t, 2.1, x + w / 2.0, y + h / 2.0));
    group(
        tr,
        op,
        fframes::svgr!(<g>{card}{sweep("html", t, FAST, x, y + lift, w, h, 22.0)}{fast}{label}{burst(t, FAST, x + w / 2.0, y + h / 2.0, 200.0, 620.0, LIME)}</g>),
    )
}

fn scene1<'a>(t: f32) -> Svgr<'a> {
    if t > S2 + 0.2 {
        return Svgr::empty();
    }
    let fast = ease_out(prog(t, FAST, 0.5));
    let out = ease_in(prog(t, S2 - 0.9, 0.7));
    let push = 1.0 + 0.03 * prog(t, OKAY, S2 - OKAY) + 0.12 * out;
    let layer = fframes::svgr!(
        <g>
            {prompt_bar(t)}
            {react_card(t, fast)}
            {html_card(t, fast)}
        </g>
    );
    group(scale_at(960.0, 560.0, push), 1.0 - out, layer)
}

// ---------- scene 2: the problem ----------

fn browser<'a>(t: f32) -> Svgr<'a> {
    let (op, off) = appear(t, SHIP - 0.35);
    if op <= 0.0 {
        return Svgr::empty();
    }
    let side = ease_in_out(prog(t, FRAMEWORK + 0.9, 0.7));
    let (w, h) = (lerp(980.0, 860.0, side), lerp(640.0, 600.0, side));
    let x = lerp(960.0 - 490.0, 150.0, side);
    let y = lerp(230.0, 250.0, side) + 50.0 * off;
    let waiting = 1.0 - prog(t, PHONE - 0.6, 0.5);
    let form = ease_out(prog(t, BUTTON, 0.5));
    let fy = y + 420.0;
    let land = FRAMEWORK + 0.78;
    let body = fframes::svgr!(
        <g>
            {skeleton(x + 60.0, y + 110.0, w - 120.0, 0.0)}
            {spinner(x + w - 70.0, y + 110.0, 18.0, t, MUTED, 0.8)}
            {outline(x + 60.0, fy, 300.0, 46.0, 10.0, LIME, 2.0, form)}
            {outline(x + 60.0, fy + 62.0, 300.0, 46.0, 10.0, LIME, 2.0, form)}
            {rect(x + 380.0, fy + 62.0, 130.0, 46.0, 23.0, LIME, 0.85 * form)}
            {text("Sign up", x + 445.0, fy + 93.0, 20.0, SANS, "600", LIME_INK, "middle", form)}
        </g>
    );
    let card = glass("browser", x, y, w, h, 20.0, 0.0, "my-app.com", body);
    let flash = rect(x, y, w, h, 20.0, "#ffffff", 0.18 * bump(t, land, 0.35));
    let note = text("a button and a form", x + 60.0, fy + 160.0, 26.0, SANS, "600", LIME, "start", form);
    let tr = format!("{} {}", shake(t, land, 14.0), bob(t, 1.2, x + w / 2.0, y + h / 2.0));
    group(tr, op * waiting, fframes::svgr!(<g>{card}{flash}{note}{burst(t, BUTTON + 0.1, x + 210.0, fy + 55.0, 30.0, 240.0, LIME)}</g>))
}

/// The framework bundle flying into the browser, with a short trail.
fn bundle<'a>(t: f32) -> Svgr<'a> {
    let start = FRAMEWORK - 0.2;
    let p = prog(t, start, 1.0);
    if p <= 0.0 || p >= 1.0 {
        return Svgr::empty();
    }
    let at = |p: f32| -> (f32, f32) {
        let e = ease_in_out(p);
        (lerp(-460.0, 760.0, e), lerp(1.0, 0.25, ease_in(p)))
    };
    let mut v = Vec::new();
    for k in (1..5).rev() {
        let (tx, ts) = at((p - k as f32 * 0.04).max(0.0));
        v.push(group(scale_at(tx + 190.0, 540.0, ts), 0.10 * (5 - k) as f32 / 4.0, rect(tx, 390.0, 380.0, 300.0, 18.0, "#9aa3ad", 1.0)));
    }
    let (x, s) = at(p);
    let block = fframes::svgr!(
        <g>
            <rect x={x} y="390" width="380" height="300" rx="18" fill="#2a3037" />
            <rect x={x} y="390" width="380" height="300" rx="18" fill="none" stroke="#ffffff" stroke-width="2" opacity="0.18" />
            {text("framework.js", x + 190.0, 552.0, 34.0, MONO, "400", INK, "middle", 1.0)}
        </g>
    );
    v.push(group(scale_at(x + 190.0, 540.0, s), 1.0 - prog(t, FRAMEWORK + 0.6, 0.2), block));
    all(v)
}

fn devtools<'a>(t: f32) -> Svgr<'a> {
    let (op, off) = appear(t, FRAMEWORK + 1.1);
    if op <= 0.0 {
        return Svgr::empty();
    }
    let (x, y, w, h) = (1080.0, 250.0, 690.0, 600.0);
    let rows = [("runtime", RUNTIME, 0.0, 0.42), ("virtual DOM", VDOM, 0.22, 0.38), ("hydration", HYDRATION, 0.46, 0.44)];
    let bx = x + 250.0;
    let bw = w - 300.0;
    let mut v: Vec<Svgr> = Vec::new();
    v.push(text("Network · Performance", x + 40.0, y + 105.0, 20.0, MONO, "400", ASH, "start", 1.0));
    for (i, (name, at, start, len)) in rows.iter().enumerate() {
        let p = ease_out(prog(t, *at, 0.7));
        let ry = y + 170.0 + i as f32 * 74.0;
        let (lop, lsc) = pop(t, *at, 0.4);
        v.push(group(scale_at(x + 40.0, ry, lsc), lop, text(name.to_string(), x + 40.0, ry + 8.0, 24.0, MONO, "400", INK, "start", 1.0)));
        v.push(meter(&format!("r{i}"), t, bx + bw * start, ry - 14.0, bw * len, p, "#9aa3ad", clamp01(p * 3.0)));
    }
    let tp = ease_out(prog(t, TENS, 1.2));
    let ty = y + 430.0;
    v.push(rect(x + 40.0, ty - 50.0, w - 80.0, 1.5, 0.0, "#ffffff", 0.12 * clamp01(tp * 3.0)));
    v.push(text("JavaScript", x + 40.0, ty + 8.0, 24.0, MONO, "400", INK, "start", clamp01(tp * 3.0)));
    v.push(meter("js", t, bx, ty - 14.0, bw, tp, "#d9dee3", clamp01(tp * 3.0)));
    let (kop, ksc) = pop(t, TENS + 0.6, 0.45);
    v.push(group(scale_at(bx + bw, ty + 60.0, ksc * (1.0 + 0.08 * bump(t, TENS + 0.6, 0.5))), kop, text("tens of kB", bx + bw, ty + 70.0, 34.0, SANS, "800", INK, "end", 1.0)));
    v.push(text("before the page can respond", bx + bw, ty + 108.0, 22.0, SANS, "400", MUTED, "end", prog(t, TENS + 0.9, 0.4)));
    let card = glass("devtools", x, y, w, h, 20.0, 0.0, "DevTools", all(v));
    let waiting = 1.0 - prog(t, PHONE - 0.6, 0.5);
    let tr = format!("translate({} 0) {}", 90.0 * off, bob(t, 3.7, x + w / 2.0, y + h / 2.0));
    group(tr, op * waiting, card)
}

fn phone<'a>(t: f32) -> Svgr<'a> {
    let (op, sc) = pop(t, PHONE - 0.15, 0.6);
    if op <= 0.0 {
        return Svgr::empty();
    }
    let (w, h) = (390.0, 790.0);
    let x = 960.0 - w / 2.0;
    let y = 110.0;
    let push = sc * (1.0 + 0.06 * prog(t, PHONE, S3 - PHONE));
    let dots_n = ((t - WAITING).max(0.0) * 2.5) as usize % 4;
    let clip_url = "url(#clip-phone)";
    // shimmer passing over the skeleton, again and again
    let sh = ((t - PHONE) * 0.7).fract();
    let shx = lerp(x - 200.0, x + w + 100.0, sh);
    let ph = fframes::svgr!(
        <g>
            {blur("sh-phone", 34.0, rect(x + 14.0, y + 40.0, w - 28.0, h, 56.0, "#000000", 0.6))}
            <rect x={x} y={y} width={w} height={h} rx="56" fill="#07090c" />
            <rect x={x} y={y} width={w} height={h} rx="56" fill="none" stroke="#ffffff" stroke-width="2" opacity="0.18" />
            <defs><clipPath id="clip-phone"><rect x={x + 14.0} y={y + 14.0} width={w - 28.0} height={h - 28.0} rx="44" /></clipPath></defs>
            <g clip-path={clip_url}>
                <rect x={x + 14.0} y={y + 14.0} width={w - 28.0} height={h - 28.0} fill="#11161c" />
                {skeleton(x + 46.0, y + 110.0, w - 92.0, 0.5)}
                <rect x={shx} y={y} width="110" height={h} fill="#ffffff" opacity="0.05" />
                {spinner(960.0, y + 560.0, 34.0, t, LIME, 0.9)}
            </g>
            <rect x={960.0 - 50.0} y={y + 28.0} width="100" height="26" rx="13" fill="#000000" />
        </g>
    );
    // "Waiting" stays centred; the dots grow to its right
    let lop = prog(t, WAITING, 0.3);
    let ly = y + h + 78.0;
    let label = fframes::svgr!(
        <g>
            {text("Waiting", 960.0 + 30.0, ly, 32.0, MONO, "400", MUTED, "end", lop)}
            {text(".".repeat(dots_n), 960.0 + 32.0, ly, 32.0, MONO, "400", MUTED, "start", lop)}
        </g>
    );
    let out = ease_in(prog(t, S3 - 0.8, 0.6));
    group(format!("{} {}", scale_at(960.0, 540.0, push + 0.1 * out), bob(t, 0.9, 960.0, 540.0)), op * (1.0 - out), fframes::svgr!(<g>{ph}{label}</g>))
}

fn scene2<'a>(t: f32) -> Svgr<'a> {
    if t < S2 - 0.5 || t > S3 + 0.2 {
        return Svgr::empty();
    }
    fframes::svgr!(
        <g>
            {kinetic("this one bugs me.", t, BUGS - 0.05, SHIP - 0.1, 560.0, 92.0, INK)}
            {browser(t)}
            {devtools(t)}
            {bundle(t)}
            {phone(t)}
        </g>
    )
}

// ---------- scene 3: the best frameworks, and the trade-off ----------

#[allow(clippy::too_many_arguments)]
fn site_card<'a>(id: &str, t: f32, start: f32, x: f32, y: f32, title: &str, name: &str, js: f32, island: f32, tags: f32, tags_list: &[&str]) -> Svgr<'a> {
    let (op, sc) = pop(t, start, 0.6);
    if op <= 0.0 {
        return Svgr::empty();
    }
    let (w, h) = (660.0, 560.0);
    let mut v = vec![skeleton(x + 50.0, y + 100.0, w - 100.0, 0.0)];
    // the interactive bit + its island
    if island >= 0.0 {
        let btn = ease_out(prog(t, UNTIL + 0.2, 0.5));
        let bx = x + 50.0;
        let by = y + 360.0;
        v.push(rect(bx, by, 170.0, 50.0, 25.0, LIME, 0.9 * btn));
        v.push(text("Add to cart", bx + 85.0, by + 33.0, 20.0, SANS, "600", LIME_INK, "middle", btn));
        v.push(burst(t, UNTIL + 0.3, bx + 85.0, by + 25.0, 20.0, 160.0, LIME));
        if island > 0.0 {
            let dash = "10 8";
            v.push(fframes::svgr!(<rect x={bx - 18.0} y={by - 18.0} width="206" height="86" rx="18" fill="none" stroke={WARN} stroke-width="2.5" stroke-dasharray={dash} opacity={island} />));
            v.push(text("island", bx + 210.0, by + 32.0, 22.0, MONO, "400", WARN, "start", island));
        }
    }
    let my = y + h - 70.0;
    v.push(text("JS", x + 50.0, my + 20.0, 22.0, MONO, "400", MUTED, "start", 1.0));
    v.push(meter(id, t, x + 110.0, my, w - 170.0, js, if js > 0.5 { WARN } else { "#9aa3ad" }, 1.0));
    if js < 0.01 && island >= 0.0 {
        v.push(text("0 kB", x + w - 60.0, my - 14.0, 22.0, MONO, "400", LIME, "end", 1.0));
    }
    for (i, tg) in tags_list.iter().enumerate() {
        let (cop, csc) = pop(t, tags + i as f32 * 0.25, 0.4);
        v.push(chip(tg, x + w - 130.0 - (tags_list.len() - 1 - i) as f32 * 170.0, my - 40.0, "#2a3037", INK, cop, csc));
    }
    let card = glass(id, x, y, w, h, 22.0, 0.0, title, all(v));
    let label = text(name.to_string(), x + w / 2.0, y + h + 66.0, 36.0, SANS, "800", INK, "middle", 1.0);
    group(format!("{} {}", scale_at(x + w / 2.0, y + h / 2.0, sc), bob(t, x * 0.01, x + w / 2.0, y + h / 2.0)), op, fframes::svgr!(<g>{card}{label}</g>))
}

/// React block docking into the Astro island.
fn react_dock<'a>(t: f32, tx: f32, ty: f32) -> Svgr<'a> {
    let p = prog(t, ISLAND, 0.9);
    if p <= 0.0 {
        return Svgr::empty();
    }
    let e = ease_in_out(p);
    let x = lerp(tx - 520.0, tx, e);
    let y = lerp(ty - 300.0, ty, e);
    let s = lerp(1.0, 0.55, e);
    let op = 1.0 - prog(t, ISLAND + 0.85, 0.2);
    let block = fframes::svgr!(
        <g>
            <rect x={x - 130.0} y={y - 60.0} width="260" height="120" rx="16" fill="#2a3037" />
            <rect x={x - 130.0} y={y - 60.0} width="260" height="120" rx="16" fill="none" stroke={WARN} stroke-width="2" opacity="0.6" />
            {text("React runtime", x, y + 10.0, 24.0, MONO, "400", INK, "middle", 1.0)}
        </g>
    );
    group(scale_at(x, y, s), op, block)
}

fn seesaw<'a>(t: f32) -> Svgr<'a> {
    let (op, sc) = pop(t, PICK - 0.1, 0.5);
    if op <= 0.0 {
        return Svgr::empty();
    }
    let (cx, cy) = (960.0, 700.0);
    // swings while "picking", dips to each side on the words, levels on "both"
    let swing = 7.0 * (t * 2.6).sin() * (1.0 - prog(t, LIGHT - 0.2, 0.3));
    let pick = -9.0 * ease_in_out(prog(t, LIGHT, 0.35)) + 18.0 * ease_in_out(prog(t, REACTIVE, 0.35));
    let level = ease_in_out(prog(t, BOTH, 0.6));
    let ang = (swing + pick) * (1.0 - level);
    let half = 470.0;
    let rad = ang.to_radians();
    let (lx, ly) = (cx - half * rad.cos(), cy - half * rad.sin());
    let (rx, ry) = (cx + half * rad.cos(), cy + half * rad.sin());
    // on "both" the two words travel to the centre
    let lxx = lerp(lx, cx - 250.0, level);
    let rxx = lerp(rx, cx + 250.0, level);
    let lyy = lerp(ly - 60.0, cy - 170.0, level);
    let ryy = lerp(ry - 60.0, cy - 170.0, level);
    let lcol = if (t > LIGHT && t < REACTIVE) || level > 0.5 { LIME } else { INK };
    let rcol = if t > REACTIVE || level > 0.5 { LIME } else { INK };
    let body = fframes::svgr!(
        <g>
            <path d={format!("M{} {} L{} {} L{} {} Z", cx, cy + 10.0, cx - 46.0, cy + 90.0, cx + 46.0, cy + 90.0)} fill="#2a3037" />
            {line(lx, ly, rx, ry, "#c9ced4", 8.0, 1.0 - level)}
            {circle(cx, cy, 10.0, LIME, 1.0 - level)}
            {text("Light", lxx, lyy, 64.0, SANS, "800", lcol, "middle", 1.0)}
            {text("Reactive", rxx, ryy, 64.0, SANS, "800", rcol, "middle", 1.0)}
            {text("+", cx, cy - 170.0, 64.0, SANS, "800", LIME, "middle", level)}
        </g>
    );
    let out = ease_in(prog(t, S4 - 0.8, 0.6));
    group(scale_at(cx, cy, sc + 0.1 * out), op * (1.0 - out), fframes::svgr!(<g>{body}{burst(t, BOTH + 0.5, cx, cy - 190.0, 80.0, 640.0, LIME)}</g>))
}

fn scene3<'a>(t: f32) -> Svgr<'a> {
    if t < S3 - 0.5 || t > S4 + 0.2 {
        return Svgr::empty();
    }
    let island = ease_out(prog(t, ISLAND + 0.6, 0.5));
    let astro_js = ease_out(prog(t, ISLAND + 0.8, 1.2)) * 0.7;
    let svelte_js = ease_out(prog(t, SVELTE + 0.6, 1.2)) * 0.36;
    let away = ease_in_out(prog(t, PICK - 0.4, 0.6));
    let cards = fframes::svgr!(
        <g>
            {site_card("astro", t, ASTRO - 0.2, 230.0, 160.0, "astro-site.com", "Astro", astro_js, island, f32::MAX, &[])}
            {react_dock(t, 230.0 + 50.0 + 85.0, 160.0 + 360.0 + 25.0)}
            {site_card("svelte", t, SVELTE - 0.2, 1030.0, 160.0, "sveltekit-site.com", "SvelteKit", svelte_js, -1.0, SV_RT, &["app boot", "every page"])}
        </g>
    );
    fframes::svgr!(
        <g>
            {kinetic("the best frameworks get it.", t, S3 + 0.4, ASTRO - 0.1, 560.0, 84.0, INK)}
            {group(format!("translate(0 {}) {}", -120.0 * away, scale_at(960.0, 400.0, 1.0 - 0.35 * away)), 1.0 - 0.75 * away, cards)}
            {seesaw(t)}
        </g>
    )
}

// ---------- scene 4: plain HTML doesn't scale ----------

const PAGES: [&str; 9] = ["index", "about", "pricing", "blog", "docs", "contact", "login", "careers", "faq"];

fn scene4<'a>(t: f32) -> Svgr<'a> {
    if t < S4 - 0.5 || t > HIT + 0.1 {
        return Svgr::empty();
    }
    let mut v: Vec<Svgr> = Vec::new();
    // the single fast file
    let (op1, sc1) = pop(t, S4 - 0.1, 0.6);
    let split = ease_in_out(prog(t, NOSCALE - 0.1, 0.8));
    let implode = ease_in(prog(t, DIFFERENT + 0.25, 1.0));
    if split < 1.0 {
        let (x, y, w, h) = (680.0, 300.0, 560.0, 420.0);
        let body = all(HTML_LINES.iter().take(6).enumerate().map(|(i, (s, tag))| code(s, x + 40.0, y + 110.0 + i as f32 * 44.0, 22.0, if *tag { TAG } else { MUTED }, 1.0)).collect());
        let glow = 1.0 - split;
        let card = glass("one", x, y, w, h, 22.0, glow, "index.html", body);
        let (cop, csc) = pop(t, FASTEST, 0.4);
        v.push(group(
            format!("{} {}", scale_at(960.0, 510.0, sc1), bob(t, 0.5, 960.0, 510.0)),
            op1 * (1.0 - split),
            fframes::svgr!(<g>{card}{sweep("one", t, FASTEST + 0.1, x, y, w, h, 22.0)}{chip("fastest", x + w - 90.0, y + h - 44.0, LIME, LIME_INK, cop, csc)}</g>),
        ));
    }
    // nine pages
    let drift = ease_in_out(prog(t, DRIFT - 0.2, 1.2));
    let agent = ease_in_out(prog(t, AGENT, 1.4));
    let sag = ease_in_out(prog(t, DRAGS, 0.8));
    let mut pages = Vec::new();
    let mut centers = Vec::new();
    for (i, name) in PAGES.iter().enumerate() {
        let (col, row) = ((i % 3) as f32, (i / 3) as f32);
        let (w, h) = (380.0, 220.0);
        let cx = 520.0 + col * 440.0;
        let cy = 210.0 + row * 260.0 + 34.0 * sag * (0.6 + 0.4 * rnd(i, 4.0));
        centers.push((cx, cy));
        let ap = ease_out(prog(t, NOSCALE + 0.1 + i as f32 * 0.05, 0.6));
        if ap <= 0.0 {
            continue;
        }
        let px = lerp(960.0, cx, ap) - w / 2.0;
        let py = lerp(510.0, cy, ap) - h / 2.0;
        let id = format!("pg{i}");
        let mut body = vec![skeleton(px + 26.0, py + 96.0, w - 52.0, 0.0)];
        // the copied header, which drifts page by page
        let hp = ease_out(prog(t, NOCOMP + 0.5 + i as f32 * 0.09, 0.35));
        let dw = 1.0 - drift * 0.28 * rnd(i, 1.0);
        let hcol = if drift > 0.5 && i % 4 == 2 { WARN } else if drift > 0.5 && i % 3 == 1 { "#9aa3ad" } else { LIME };
        body.push(rect(px + 26.0, py + 70.0 + drift * 8.0 * (rnd(i, 2.0) - 0.5), (w - 52.0) * dw * hp, 14.0, 7.0, hcol, 0.85 * hp));
        // hand-wired clicks
        let wp = prog(t, WIRE + i as f32 * 0.08, 0.3);
        body.push(code("querySelector(…).addEventListener", px + 26.0, py + h - 22.0, 13.0, WARN, wp * 0.9));
        let card = glass(&id, px, py, w, h, 16.0, 0.0, &format!("{name}.html"), all(body));
        let rot = agent * (rnd(i, 7.0) - 0.5) * 9.0 + drift * (rnd(i, 3.0) - 0.5) * 2.0;
        let jit = agent * 4.0 * (t * 40.0 + i as f32).sin();
        pages.push(group(format!("translate({jit} 0) rotate({rot} {} {}) {}", px + w / 2.0, py + h / 2.0, bob(t, i as f32, px + w / 2.0, py + h / 2.0)), clamp01(ap * 2.0), card));
        if i > 0 {
            // copy ghost: the header flies from index.html to each page
            let gp = prog(t, NOCOMP + 0.2 + i as f32 * 0.09, 0.35);
            if gp > 0.0 && gp < 1.0 {
                let (x0, y0) = (centers[0].0 - 164.0, centers[0].1 - 40.0);
                let gx = lerp(x0, px + 26.0, ease_in_out(gp));
                let gy = lerp(y0, py + 70.0, ease_in_out(gp));
                pages.push(rect(gx, gy, 328.0, 14.0, 7.0, LIME, 0.6 * (1.0 - gp)));
            }
        }
    }
    // wires between pages (state wired by hand)
    let wires: Vec<Svgr> = (0..10)
        .map(|k| {
            let a = (k * 4) % 9;
            let b = (k * 7 + 2) % 9;
            let wp = ease_out(prog(t, WIRE + 0.2 + k as f32 * 0.12, 0.5));
            if a == b || wp <= 0.0 || centers.len() < 9 {
                return Svgr::empty();
            }
            let (x1, y1) = centers[a];
            let (x2, y2) = centers[b];
            let (mx, my) = ((x1 + x2) / 2.0, (y1 + y2) / 2.0 - 120.0);
            let ex = lerp(x1, x2, wp);
            let ey = lerp(y1, y2, wp);
            let qx = lerp(x1, mx, wp);
            let qy = lerp(y1, my, wp);
            path(format!("M{x1} {y1} Q{qx} {qy} {ex} {ey}"), WARN, 2.0, 0.45)
        })
        .collect();
    // the shared files every page drags along
    let bp = ease_out(prog(t, NOBUILD + 0.2, 0.6));
    let mut drag = Vec::new();
    if bp > 0.0 && centers.len() == 9 {
        for (k, (name, bx)) in [("styles.css", 640.0), ("app.js", 1280.0)].iter().enumerate() {
            let by = 1010.0;
            drag.push(group(scale_at(*bx, by, lerp(0.8, 1.0, ease_back(bp))), bp, fframes::svgr!(
                <g>
                    <rect x={bx - 150.0} y={by - 34.0} width="300" height="68" rx="16" fill="#2a3037" />
                    {text(name.to_string(), *bx, by + 9.0, 26.0, MONO, "400", INK, "middle", 1.0)}
                </g>
            )));
            for (i, (cx, cy)) in centers.iter().enumerate() {
                let lp = ease_out(prog(t, DRAGS - 0.3 + (i + k) as f32 * 0.04, 0.4));
                drag.push(line(*bx, by - 34.0, lerp(*bx, *cx, lp), lerp(by - 34.0, cy + 110.0, lp), "#9aa3ad", 1.5, 0.35 * lp));
            }
        }
    }
    let grid = fframes::svgr!(<g>{all(wires)}{all(drag)}{all(pages)}</g>);
    v.push(group(scale_at(960.0, 540.0, 1.0 - 0.9 * implode), 1.0 - implode, grid));
    all(v)
}

// ---------- scene 5: the reveal ----------

const COUNTER: [&str; 14] = [
    "<script>",
    "  let count = 0",
    "  export let label = 'Count'",
    "  function decrease() { count -= 1 }",
    "  function increase() { count += 1 }",
    "</script>",
    "",
    "<div role=\"group\">",
    "  <button @click=\"decrease\">−</button>",
    "  <output>{$count}</output>",
    "  <button @click=\"increase\">+</button>",
    "</div>",
    "",
    "<style> output { font-weight: 600 } </style>",
];

/// Particles flying in to form the mark at the hit.
fn converge<'a>(t: f32, hit: f32, cx: f32, cy: f32) -> Svgr<'a> {
    let start = hit - 1.1;
    let p = prog(t, start, 1.1);
    if p <= 0.0 || t > hit + 0.4 {
        return Svgr::empty();
    }
    let v: Vec<Svgr> = (0..220)
        .map(|i| {
            let a = rnd(i, 1.0) * std::f32::consts::TAU;
            let d = lerp(500.0, 1200.0, rnd(i, 2.0));
            let delay = rnd(i, 3.0) * 0.35;
            let q = ease_in(clamp01((p - delay) / (1.0 - delay)));
            // target: a point on the mark (bar or chevron); mark height 300 centred on (cx, cy)
            let (tx, ty) = if i % 2 == 0 {
                (cx - 93.75 + rnd(i, 5.0) * 50.0, cy - 150.0 + rnd(i, 6.0) * 300.0)
            } else {
                let s = rnd(i, 7.0);
                if s < 0.5 { (cx + 6.0 + s * 125.0, cy - 100.0 + s * 125.0) } else { (cx + 6.0 + (1.0 - s) * 125.0, cy - 100.0 + s * 125.0) }
            };
            let x = lerp(cx + a.cos() * d, tx, q);
            let y = lerp(cy + a.sin() * d, ty, q);
            circle(x, y, lerp(3.5, 1.5, q), LIME, 0.9 * clamp01(q * 4.0) * (1.0 - prog(t, hit, 0.3)))
        })
        .collect();
    all(v)
}

fn scene5<'a>(t: f32) -> Svgr<'a> {
    if t < HIT - 1.2 || t > PARA[5] + 0.2 {
        return Svgr::empty();
    }
    let exit = ease_in(prog(t, PARA[5] - 0.8, 0.7));
    group(scale_at(960.0, 540.0, 1.0 + 0.12 * exit), 1.0 - exit, scene5_body(t))
}

fn scene5_body<'a>(t: f32) -> Svgr<'a> {
    let mut v: Vec<Svgr> = Vec::new();
    // logo: centre, then up to the top-left corner when the code arrives
    let corner = ease_in_out(prog(t, COMPONENT - 0.4, 0.8));
    let (mcx, mcy) = (lerp(640.0, 90.0, corner), lerp(500.0, 92.0, corner));
    let mh = lerp(300.0, 64.0, corner);
    let in_p = prog(t, HIT, 0.5);
    let msc = lerp(1.25, 1.0, ease_expo(in_p)) * (1.0 + 0.02 * (t * 1.3).sin() * (1.0 - corner));
    let glow = (1.0 - prog(t, HIT, 2.5)) * 0.9 + 0.35;
    let gone = ease_in(prog(t, READY - 0.5, 0.4));
    v.push(converge(t, HIT, 640.0, 500.0));
    if t >= HIT {
        v.push(group(scale_at(mcx, mcy, msc), clamp01(in_p * 3.0) * (1.0 - gone), mark("reveal", mcx, mcy, mh, glow)));
    }
    // word: types in letter by letter next to the mark
    let word = "pragma";
    let wn = ((t - PRAGMA - 0.6) / 0.07).clamp(0.0, 6.0) as usize;
    let wsize = lerp(170.0, 44.0, corner);
    v.push(text(word[..wn].to_string(), mcx + mh * 0.42, mcy + wsize * 0.33, wsize, RETO, "400", INK, "start", 1.0 - gone));
    v.push(burst(t, HIT, 640.0, 500.0, 120.0, 900.0, LIME));
    v.push(burst(t, HIT + 0.15, 640.0, 500.0, 80.0, 600.0, INK));
    // subtitle
    let (sop, ssc) = pop(t, SCALES - 0.1, 0.5);
    v.push(group(scale_at(960.0, 790.0, ssc), sop * (1.0 - corner), text("plain HTML, CSS and JavaScript — that scales", 960.0, 790.0, 40.0, SANS, "600", MUTED, "middle", 1.0)));

    // the component, typed in
    let cards_out = ease_in(prog(t, STARTER - 0.3, 0.6));
    let (eop, eoff) = appear(t, COMPONENT);
    if eop > 0.0 && cards_out < 1.0 {
        let (x, y, w, h) = (110.0, 180.0, 900.0, 780.0);
        let mut lines = Vec::new();
        for (i, s) in COUNTER.iter().enumerate() {
            let lop = prog(t, COMPONENT + 0.2 + i as f32 * 0.09, 0.2);
            let ly = y + 112.0 + i as f32 * 44.0;
            let hl_let = i == 1 && t > LET;
            let hl_fn = (i == 3 || i == 4) && t > FUNC;
            if hl_let || hl_fn {
                let at = if hl_let { LET } else { FUNC };
                let hp = ease_out(prog(t, at, 0.35));
                lines.push(rect(x + 26.0, ly - 30.0, (w - 52.0) * hp, 42.0, 8.0, LIME, 0.14));
            }
            let col = if s.trim_start().starts_with('<') { TAG } else { INK };
            lines.push(code(s, x + 44.0, ly, 23.0, col, lop));
        }
        let card = glass("editor", x, y, w, h, 22.0, 0.0, "lib/components/counter/counter.html", all(lines));
        let (l0, s0) = pop(t, COMPONENT + 0.5, 0.4);
        let (l1, s1) = pop(t, LET + 0.1, 0.4);
        let (l2, s2) = pop(t, FUNC + 0.1, 0.4);
        let notes = fframes::svgr!(
            <g>
                {chip("one component = one HTML file", x + w / 2.0, y + h + 50.0, LIME, LIME_INK, l0, s0)}
                {chip("state", x + w - 110.0, y + 112.0 + 44.0 - 10.0, LIME, LIME_INK, l1, s1)}
                {chip("actions", x + w - 110.0, y + 112.0 + 3.5 * 44.0 - 10.0, LIME, LIME_INK, l2, s2)}
            </g>
        );
        v.push(group(format!("translate({} 0) {}", -120.0 * eoff, bob(t, 0.2, x + w / 2.0, y + h / 2.0)), eop * (1.0 - cards_out), fframes::svgr!(<g>{card}{notes}</g>)));
    }
    // live preview: the page updates itself
    let (pop_, poff) = appear(t, UPDATES - 0.3);
    if pop_ > 0.0 && cards_out < 1.0 {
        let (x, y, w, h) = (1080.0, 180.0, 700.0, 380.0);
        // the component used twice on a page: each instance keeps its own state
        let row = |label: &str, ry: f32, t0: f32, every: f32| -> Svgr<'a> {
            let clicks = ((t - t0) / every).floor().max(0.0) as i32;
            let count = if t > t0 { (clicks + 1).min(9) } else { 0 };
            let click_t = t0 + clicks as f32 * every;
            let press = if t > t0 { bump(t, click_t, 0.18) } else { 0.0 };
            let on = if t > t0 { 1.0 } else { 0.0 };
            let bx = x + w - 330.0;
            fframes::svgr!(
                <g>
                    {text(label.to_string(), x + 50.0, ry + 12.0, 30.0, SANS, "600", INK, "start", 1.0)}
                    <rect x={bx} y={ry - 30.0} width="60" height="60" rx="16" fill="#2a3037" />
                    {text("−", bx + 30.0, ry + 11.0, 32.0, SANS, "600", INK, "middle", 1.0)}
                    {group(scale_at(bx + 130.0, ry, 1.0 + 0.2 * press), 1.0, text(count.to_string(), bx + 130.0, ry + 20.0, 56.0, SANS, "800", INK, "middle", 1.0))}
                    <rect x={bx + 200.0} y={ry - 30.0 + 3.0 * press} width="60" height="60" rx="16" fill={LIME} />
                    {text("+", bx + 230.0, ry + 12.0 + 3.0 * press, 36.0, SANS, "800", LIME_INK, "middle", 1.0)}
                    {ring(bx + 230.0, ry, 30.0 + 40.0 * prog(t, click_t, 0.4), LIME, 3.0, 0.6 * (1.0 - prog(t, click_t, 0.4)) * on)}
                </g>
            )
        };
        let body = fframes::svgr!(
            <g>
                {code("<c-counter label=\"Likes\"></c-counter>", x + 50.0, y + 108.0, 19.0, TAG, 1.0)}
                {code("<c-counter label=\"Stars\"></c-counter>", x + 50.0, y + 138.0, 19.0, TAG, 1.0)}
                {rect(x + 40.0, y + 162.0, w - 80.0, 1.5, 0.0, "#ffffff", 0.12)}
                {row("Likes", y + 225.0, UPDATES, 0.55)}
                {row("Stars", y + 315.0, UPDATES + 0.3, 0.9)}
            </g>
        );
        let card = glass("preview", x, y, w, h, 22.0, 0.0, "routes/index.html · preview", body);
        v.push(group(format!("translate({} 0) {}", 120.0 * poff, bob(t, 1.4, x + w / 2.0, y + h / 2.0)), pop_ * (1.0 - cards_out), card));
    }
    // build output
    let (top, toff) = appear(t, SHIPS - 0.2);
    if top > 0.0 && cards_out < 1.0 {
        let (x, y, w, h) = (1080.0, 610.0, 700.0, 350.0);
        let out = [("$ pragma build --explain", INK, 0.0), ("✓ checked: 0 errors", LIME, 0.5), ("/        JS 5.0 KB gzip", MUTED, 0.9), ("/about   static (0 B)", MUTED, 1.2)];
        let lines = all(out.iter().enumerate().map(|(i, (s, c, d))| code(s, x + 40.0, y + 120.0 + i as f32 * 48.0, 23.0, c, prog(t, SHIPS + d, 0.2))).collect());
        let card = glass("term", x, y, w, h, 22.0, 0.0, "terminal", lines);
        v.push(group(format!("translate({} 0) {}", 120.0 * toff, bob(t, 2.6, x + w / 2.0, y + h / 2.0)), top * (1.0 - cards_out), card));
    }
    // 5.0 kB on a page with a counter, then 0 on a static or server-rendered page (pragma 0.4.1, measured)
    let kp = prog(t, KB - 0.1, 1.3);
    let zp = ease_in_out(prog(t, ZERO - 0.35, 0.6));
    let kout = ease_in(prog(t, READY - 0.4, 0.5));
    if kp > 0.0 && kout < 1.0 {
        let val = 5.0 * ease_out(kp) * (1.0 - zp);
        let (kop, ksc) = pop(t, KB - 0.2, 0.5);
        let num = if zp >= 1.0 { "0".to_string() } else { format!("{val:.1}") };
        let cap = ease_in_out(prog(t, CONTENT - 0.1, 0.5));
        let big = fframes::svgr!(
            <g>
                {text(num, 1010.0, 600.0, 260.0, SANS, "800", LIME, "end", 1.0)}
                {text("kB", 1040.0, 600.0, 120.0, SANS, "800", LIME, "start", 1.0)}
                {text("of JavaScript on a page with a counter (gzip)", 960.0, 690.0, 36.0, SANS, "600", MUTED, "middle", 1.0 - cap)}
                {text("on a page that only shows content", 960.0, 690.0, 36.0, SANS, "600", MUTED, "middle", cap)}
            </g>
        );
        let (rop, rsc) = pop(t, KB + 1.0, 0.45);
        let rout = ease_in(prog(t, CONTENT - 0.2, 0.3));
        let (sop, ssc) = pop(t, SERVER, 0.45);
        let chips = fframes::svgr!(
            <g>
                {chip("router loads later, when idle", 960.0, 780.0, "#2a3037", INK, rop * (1.0 - rout), rsc)}
                {chip("static or server-rendered: no runtime", 960.0, 780.0, "#2a3037", INK, sop, ssc)}
            </g>
        );
        let thump = 0.04 * bump(t, KB + 1.2, 0.4) + 0.05 * bump(t, ZERO + 0.3, 0.4);
        v.push(group(scale_at(960.0, 520.0, ksc * (1.0 + thump)), kop * (1.0 - kout), fframes::svgr!(<g>{big}{chips}</g>)));
        v.push(burst(t, KB + 1.2, 960.0, 520.0, 150.0, 800.0, LIME));
        v.push(burst(t, ZERO + 0.3, 960.0, 520.0, 150.0, 900.0, LIME));
    }
    // first paint = final state
    let (bop, bsc) = pop(t, READY - 0.1, 0.5);
    if bop > 0.0 {
        let (x, y, w, h) = (460.0, 170.0, 1000.0, 620.0);
        let body = fframes::svgr!(
            <g>
                {text("Hello, pragma", x + 70.0, y + 170.0, 56.0, SANS, "800", INK, "start", 1.0)}
                {text("Rendered at build time. Ready on arrival.", x + 70.0, y + 225.0, 26.0, SANS, "400", MUTED, "start", 1.0)}
                <rect x={x + 70.0} y={y + 280.0} width="220" height="64" rx="32" fill={LIME} />
                {text("Get started", x + 180.0, y + 322.0, 24.0, SANS, "600", LIME_INK, "middle", 1.0)}
                {rect(x + 70.0, y + 400.0, w - 140.0, 120.0, 16.0, "#ffffff", 0.05)}
            </g>
        );
        let card = glass("ready", x, y, w, h, 22.0, prog(t, PAINT, 0.4), "my-app.com", body);
        let (cop, csc) = pop(t, PAINT + 0.2, 0.45);
        let cap = chip("first paint = final state", 960.0, y + h + 70.0, LIME, LIME_INK, cop, csc);
        v.push(group(format!("{} {}", scale_at(960.0, 480.0, bsc), bob(t, 0.7, 960.0, 480.0)), bop, fframes::svgr!(<g>{card}{sweep("ready", t, PAINT, x, y, w, h, 22.0)}{cap}</g>)));
    }
    // the flash at the hit
    v.push(rect(0.0, 0.0, W, H, 0.0, LIME, 0.28 * (1.0 - prog(t, HIT, 0.5)) * if t >= HIT { 1.0 } else { 0.0 }));
    all(v)
}

impl Video for Explainer<'_> {
    const FPS: usize = 30;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::BLACK;

    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(DURATION)
    }

    fn audio(&self) -> AudioMap<'_> {
        AudioMap::none()
    }

    fn render_frame<'a>(&'a self, frame: Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds();
        // grey and slow while the phone waits; jittery when every file differs; dark in the silence
        let grey = ease_in_out(prog(t, PHONE - 0.3, 1.5)) * (1.0 - prog(t, S3 - 0.6, 1.0));
        let tt = t - 0.45 * (t.min(S3) - PHONE).max(0.0) + 1.5 * prog(t, HIT, 2.0);
        let fast = ease_out(prog(t, FAST, 0.6)) * (1.0 - prog(t, S2 - 1.0, 0.8));
        let after = prog(t, HIT, 0.3);
        let dark = ease_in_out(prog(t, DIFFERENT + 0.3, 0.8)) * (1.0 - after)
            + 0.6 * ease_in_out(prog(t, ACCESS + 1.2, 0.5)) * (1.0 - prog(t, THATS, 0.3))
            + 0.7 * ease_in_out(prog(t, FINAL - 1.2, 0.6)) * (1.0 - prog(t, FINAL, 0.3));
        let lift = 0.4 * (1.0 - prog(t, THATS, 3.0)) * if t > THATS { 1.0 } else { 0.0 } + 0.45 * (1.0 - prog(t, FINAL, 3.0)) * if t > FINAL { 1.0 } else { 0.0 };
        let energy = (0.3 + 0.45 * fast - 0.3 * grey + 0.25 * bump(t, BOTH, 2.0) + after * (0.35 + 0.4 * (1.0 - prog(t, HIT, 3.0))) + lift) * (1.0 - dark.min(1.0));
        let jitter = ease_in_out(prog(t, AGENT, 1.0)) * (1.0 - after);
        let fx = lerp(lerp(960.0, 1370.0, fast), 640.0, after);
        let fy = lerp(lerp(540.0, 600.0, fast), 500.0, after);
        let bg = self.particles.draw(
            &frame,
            ShaderUniforms::new()
                .float("tt", tt)
                .float("grey", grey)
                .float("energy", energy.max(0.0))
                .float2("focus", fx, fy)
                .float("converge", bump(t, HIT - 0.4, 1.6))
                .float("jitter", jitter),
        );
        let black = 1.0 - prog(t, 0.0, 0.8) + prog(t, DURATION - 0.8, 0.8) + 0.85 * dark;
        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" viewBox={format!("0 0 {WIDTH} {HEIGHT}")} width={WIDTH} height={HEIGHT}>
                <image href={bg.href()} x="0" y="0" width={W} height={H} />
                {scene1(t)}
                {scene2(t)}
                {scene3(t)}
                {scene4(t)}
                {finale::scene6(t)}
                {finale::scene7(t)}
                <rect x="0" y="0" width={W} height={H} fill="#000000" opacity={clamp01(black)} />
                {scene5(t)}
                {finale::scene8(t)}
            </svg>
        )
    }
}
