use crate::html::{self, Element, Node};
use crate::project::{Project, rel_str};
use pragma_diag::Diagnostic;
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

const MANIFEST: &str = "pwa/manifest";
const ICON: &str = "pwa/icon";
const THEME_COLOR: &str = "pwa/theme-color";
const REQUIRED_ICONS: [&str; 2] = ["192x192", "512x512"];

#[derive(Default)]
pub struct Manifests(HashMap<PathBuf, Option<String>>);

impl Manifests {
    pub fn page(&mut self, p: &Project, head: &[Node], out: &mut Vec<Diagnostic>) {
        let elements: Vec<&Element> = head.iter().filter_map(|n| if let Node::Element(e) = n { Some(e) } else { None }).collect();
        let is_manifest = |e: &Element| e.is("link") && e.value("rel").is_some_and(|r| r.split_ascii_whitespace().any(|w| w.eq_ignore_ascii_case("manifest")));
        let Some((link, href)) = elements.iter().find(|e| is_manifest(e)).and_then(|e| Some((*e, e.value("href")?))) else { return };
        let Some(file) = public_file(Path::new(""), href) else { return };
        let at = |e: &Element| (p.files[e.pos.file as usize].clone(), e.pos.line, e.pos.col);
        let (lf, ll, lc) = at(link);
        if !p.root.join(&file).is_file() {
            out.push(Diagnostic::error(lf, ll, lc, MANIFEST, format!("the manifest {href} is not in public/: add {} or fix the href", rel_str(&file))));
            return;
        }
        let theme = self.0.entry(file.clone()).or_insert_with(|| validate(&p.root, &file, out)).clone();
        let meta = elements.iter().find(|e| e.is("meta") && e.value("name").is_some_and(|n| n.eq_ignore_ascii_case("theme-color")));
        match (meta, theme) {
            (None, theme) => {
                let color = theme.map(|c| format!("content=\"{c}\"")).unwrap_or_else(|| "content=\"#…\"".into());
                out.push(Diagnostic::error(lf, ll, lc, THEME_COLOR, format!("an installable app needs <meta name=\"theme-color\" {color}> in the layout <head> (it colors the title bar)")));
            }
            (Some(m), Some(theme)) => {
                if let Some(content) = m.value("content").filter(|c| !c.contains('{') && !c.trim().eq_ignore_ascii_case(theme.trim())) {
                    let (mf, ml, mc) = at(m);
                    out.push(Diagnostic::error(mf, ml, mc, THEME_COLOR, format!("theme-color \"{content}\" differs from \"theme_color\": \"{theme}\" in {}; use the same color in both", rel_str(&file))));
                }
            }
            (Some(_), None) => {}
        }
    }
}

fn public_file(base: &Path, url: &str) -> Option<PathBuf> {
    if url.contains("://") || url.starts_with("//") || url.starts_with("data:") || url.contains('{') {
        return None;
    }
    let url = &url[..url.find(['?', '#']).unwrap_or(url.len())];
    let path = match url.strip_prefix('/') {
        Some(abs) => PathBuf::from(abs),
        None => base.join(url.trim_start_matches("./")),
    };
    Some(Path::new("public").join(crate::percent_decode(&rel_str(&path))))
}

fn validate(root: &Path, file: &Path, out: &mut Vec<Diagnostic>) -> Option<String> {
    let text = fs::read_to_string(root.join(file)).unwrap_or_default();
    let obj: Map<String, Value> = match serde_json::from_str::<Value>(&text) {
        Ok(Value::Object(o)) => o,
        Ok(_) => {
            out.push(Diagnostic::error(file, 1, 1, MANIFEST, "the manifest must be a JSON object"));
            return None;
        }
        Err(e) => {
            out.push(Diagnostic::error(file, e.line() as u32, e.column() as u32, MANIFEST, format!("invalid JSON: {e}")));
            return None;
        }
    };
    let line_of = |needle: &str| text.find(needle).map_or(1, |i| html::line_col(&text, i).0);
    let mut err = |line: u32, rule: &'static str, msg: String| out.push(Diagnostic::error(file, line, 1, rule, msg));
    let text_of = |key: &str| obj.get(key).and_then(Value::as_str).filter(|s| !s.trim().is_empty());
    if text_of("name").or(text_of("short_name")).is_none() {
        err(1, MANIFEST, "the manifest needs \"name\" (or \"short_name\"): the name shown when the app is installed".into());
    }
    for (key, example) in [("start_url", "\"/\""), ("display", "\"standalone\"")] {
        if text_of(key).is_none() {
            err(1, MANIFEST, format!("the manifest needs \"{key}\" (e.g. \"{key}\": {example})"));
        }
    }
    let base = file.strip_prefix("public").unwrap_or(file).parent().unwrap_or(Path::new("")).to_path_buf();
    let mut declared: Vec<String> = Vec::new();
    for icon in obj.get("icons").and_then(Value::as_array).into_iter().flatten() {
        let Some(src) = icon.get("src").and_then(Value::as_str) else {
            err(line_of("\"icons\""), ICON, "every icon needs \"src\"".into());
            continue;
        };
        let line = line_of(&format!("\"{src}\""));
        let sizes: Vec<String> = icon.get("sizes").and_then(Value::as_str).unwrap_or_default().split_ascii_whitespace().map(str::to_ascii_lowercase).collect();
        declared.extend(sizes.iter().cloned());
        let Some(path) = public_file(&base, src) else { continue };
        if !root.join(&path).is_file() {
            err(line, ICON, format!("icon {src} is not in public/: add {} or fix \"src\"", rel_str(&path)));
            continue;
        }
        if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("svg")) || sizes.iter().any(|s| s == "any") {
            continue;
        }
        match imagesize::size(root.join(&path)) {
            Ok(size) => {
                let real = format!("{}x{}", size.width, size.height);
                if !sizes.contains(&real) {
                    err(line, ICON, format!("icon {src} is {real} pixels, but its \"sizes\" is \"{}\": export the image at that size or fix \"sizes\"", sizes.join(" ")));
                }
            }
            Err(_) => err(line, ICON, format!("cannot read the size of icon {src}: use a PNG, WebP or SVG file")),
        }
    }
    for want in REQUIRED_ICONS.iter().filter(|w| !declared.iter().any(|d| d == *w)) {
        err(line_of("\"icons\""), ICON, format!("the manifest needs an icon with \"sizes\": \"{want}\" (browsers install an app only with 192x192 and 512x512 icons)"));
    }
    text_of("theme_color").map(str::to_string)
}
