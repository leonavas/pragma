//! Static images: hashed `/assets/` URLs, intrinsic `width`/`height`, and `perf/*` warnings.
use crate::a11y::has;
use crate::directive::is_block;
use crate::html::{Attr, Element, Node};
use crate::{PublicAssets, Writer};
use pragma_diag::Diagnostic;
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn rewrite(nodes: &mut [Node], assets: &mut PublicAssets, w: &mut Writer, prod: bool) {
    for n in nodes {
        let Node::Element(e) = n else { continue };
        if e.is("img") {
            add_size(e, assets);
        }
        if prod && (e.is("img") || e.is("source") || e.is("video")) {
            for a in &mut e.attrs {
                let Some(value) = &a.value else { continue };
                let hashed = match a.name.to_ascii_lowercase().as_str() {
                    "src" | "poster" => assets.url(value, w),
                    "srcset" => srcset(value, |url| assets.url(url, w)),
                    _ => None,
                };
                if hashed.is_some() {
                    a.value = hashed;
                }
            }
        }
        rewrite(&mut e.children, assets, w, prod);
    }
}

fn srcset(value: &str, mut map: impl FnMut(&str) -> Option<String>) -> Option<String> {
    let mut changed = false;
    let candidates: Vec<String> = value
        .split(',')
        .map(|c| {
            let c = c.trim();
            let (url, descriptor) = c.split_at(c.find(char::is_whitespace).unwrap_or(c.len()));
            match map(url) {
                Some(hashed) => {
                    changed = true;
                    format!("{hashed}{descriptor}")
                }
                None => c.to_string(),
            }
        })
        .collect();
    changed.then(|| candidates.join(", "))
}

fn add_size(e: &mut Element, assets: &PublicAssets) {
    let (width, height) = (has(e, "width"), has(e, "height"));
    if (width && height) || e.has("data-attr-src") {
        return;
    }
    let Some((w, h)) = e.value("src").and_then(|src| assets.file(src)).and_then(|f| intrinsic_size(&f)) else { return };
    let declared = |name: &str| e.value(name).and_then(|v| v.trim().parse::<f64>().ok()).filter(|v| *v > 0.0);
    let (add_w, add_h) = match (width, height) {
        (false, false) => (Some(w), Some(h)),
        (true, false) => (None, declared("width").map(|dw| dw * h / w)),
        _ => (declared("height").map(|dh| dh * w / h), None),
    };
    for (name, value) in [("width", add_w), ("height", add_h)] {
        if let Some(v) = value {
            e.attrs.push(Attr { name: name.into(), value: Some(format!("{}", v.round().max(1.0) as u64)), pos: e.pos });
        }
    }
}

fn intrinsic_size(file: &Path) -> Option<(f64, f64)> {
    let size = if file.extension().is_some_and(|x| x.eq_ignore_ascii_case("svg")) {
        svg_size(&fs::read_to_string(file).ok()?)?
    } else {
        let s = imagesize::size(file).ok()?;
        (s.width as f64, s.height as f64)
    };
    (size.0 > 0.0 && size.1 > 0.0).then_some(size)
}

fn svg_size(src: &str) -> Option<(f64, f64)> {
    let start = src.find("<svg")?;
    let tag = &src[start..start + src[start..].find('>')?];
    let px = |name: &str| tag_attr(tag, name).and_then(|v| v.trim().trim_end_matches("px").parse::<f64>().ok()).filter(|v| *v > 0.0);
    let view_box = tag_attr(tag, "viewBox").and_then(|v| {
        let n: Vec<f64> = v.split([' ', ',', '\t', '\n']).filter(|s| !s.is_empty()).map(str::parse).collect::<Result<_, _>>().ok()?;
        (n.len() == 4 && n[2] > 0.0 && n[3] > 0.0).then(|| (n[2], n[3]))
    });
    match (px("width"), px("height"), view_box) {
        (Some(w), Some(h), _) => Some((w, h)),
        (Some(w), None, Some((vw, vh))) => Some((w, w * vh / vw)),
        (None, Some(h), Some((vw, vh))) => Some((h * vw / vh, h)),
        (None, None, Some(v)) => Some(v),
        _ => None,
    }
}

fn tag_attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let key = format!("{name}=");
    let mut from = 0;
    while let Some(i) = tag[from..].find(&key).map(|i| from + i) {
        let value = &tag[i + key.len()..];
        if tag[..i].ends_with(char::is_whitespace)
            && let Some(quote) = value.chars().next().filter(|c| *c == '"' || *c == '\'')
        {
            return value[1..].split(quote).next();
        }
        from = i + key.len();
    }
    None
}

pub(crate) fn check(files: &[PathBuf], nodes: &[Node]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let warn = |out: &mut Vec<Diagnostic>, e: &Element, rule: &'static str, msg: &str| out.push(Diagnostic::warning(files[e.pos.file as usize].clone(), e.pos.line, e.pos.col, rule, msg));
    each_element(nodes, &mut |e| {
        if e.is("img") && e.has("data-attr-src") && !(has(e, "width") && has(e, "height")) {
            warn(&mut out, e, "perf/img-dimensions", "<img :src> without width and height: the page shifts when the image loads; write width and height with the image size (or its aspect ratio, CSS sets the rendered size)");
        }
        if e.is("video") && has(e, "autoplay") && !(has(e, "muted") && has(e, "playsinline")) {
            warn(&mut out, e, "html/video-autoplay", "<video autoplay> without muted and playsinline: mobile browsers do not autoplay it (iOS opens it fullscreen); add muted and playsinline, or remove autoplay and start it from a button");
        }
    });
    if let Some(img) = find_main(nodes).and_then(|m| first_static_img(&m.children))
        && img.value("loading").is_some_and(|v| v.trim().eq_ignore_ascii_case("lazy"))
        && !img.value("fetchpriority").is_some_and(|v| v.trim().eq_ignore_ascii_case("low"))
    {
        warn(&mut out, img, "perf/lcp-lazy", "the first <img> of the page has loading=\"lazy\": it is often the largest paint (LCP) and lazy delays it; remove loading=\"lazy\" here and keep it on images below the fold, or add fetchpriority=\"low\" when this image is far below the fold and is not the LCP");
    }
    out
}

fn each_element(nodes: &[Node], f: &mut impl FnMut(&Element)) {
    for n in nodes {
        if let Node::Element(e) = n {
            f(e);
            each_element(&e.children, f);
        }
    }
}

fn find_main(nodes: &[Node]) -> Option<&Element> {
    nodes.iter().find_map(|n| match n {
        Node::Element(e) if e.is("main") && e.has("data-page") => Some(e),
        Node::Element(e) => find_main(&e.children),
        _ => None,
    })
}

fn first_static_img(nodes: &[Node]) -> Option<&Element> {
    nodes.iter().find_map(|n| match n {
        Node::Element(e) if e.is("template") && (is_block(e) || e.has("data-def")) => None,
        Node::Element(e) if e.is("img") && !e.has("data-attr-src") && !e.has("data-attr-srcset") => Some(e),
        Node::Element(e) => first_static_img(&e.children),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::{srcset, svg_size};

    #[test]
    fn srcset_rewrites_each_candidate() {
        let map = |url: &str| url.starts_with("/i/").then(|| format!("/assets{url}-h"));
        assert_eq!(srcset("/i/a.png 1x, /i/b.png 2x", map).as_deref(), Some("/assets/i/a.png-h 1x, /assets/i/b.png-h 2x"));
        assert_eq!(srcset("https://x/a.png 1x,/i/b.png 640w", map).as_deref(), Some("https://x/a.png 1x, /assets/i/b.png-h 640w"));
        assert_eq!(srcset("https://x/a.png 1x", map), None);
    }

    #[test]
    fn svg_size_needs_clear_dimensions() {
        assert_eq!(svg_size("<?xml version=\"1.0\"?><svg xmlns=\"x\" width=\"40\" height=\"20px\">"), Some((40.0, 20.0)));
        assert_eq!(svg_size("<svg\n viewBox=\"0 0 120 60\" width=\"100%\">"), Some((120.0, 60.0)));
        assert_eq!(svg_size("<svg viewBox=\"0,0,10,5\" width=\"30\">"), Some((30.0, 15.0)));
        assert_eq!(svg_size("<svg width=\"2em\" height=\"1em\">"), None);
        assert_eq!(svg_size("<svg><rect width=\"1\" height=\"1\"/></svg>"), None);
    }
}
