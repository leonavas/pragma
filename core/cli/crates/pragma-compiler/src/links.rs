use crate::directive::distance;
use crate::html::{Element, Node};
use crate::project::{Project, rel_str};
use pragma_diag::Diagnostic;
use std::collections::HashSet;
use std::path::PathBuf;

pub const RULE: &str = "html/broken-link";

pub struct Routes {
    patterns: Vec<String>,
    public: HashSet<String>,
    rewritten: bool,
    middleware_paths: Vec<String>,
}

impl Routes {
    pub fn new(p: &Project) -> Self {
        let patterns = p.pages.iter().map(|pg| pg.pattern.clone()).chain(p.endpoints.iter().map(|e| e.pattern.clone())).collect();
        let public = p.public_files.iter().filter_map(|f| f.strip_prefix("public").ok()).map(|f| format!("/{}", rel_str(f))).collect();
        let middleware_paths = p.middleware.as_deref().and_then(|m| p.read(m)).map(|src| pragma_jslint::string_literals(&src)).unwrap_or_default();
        Routes { patterns, public, rewritten: p.middleware.is_some(), middleware_paths }
    }

    fn resolves(&self, path: &str) -> bool {
        let segs: Vec<&str> = path.split('/').collect();
        [path.to_string(), format!("{path}.html"), format!("{}/index.html", path.trim_end_matches('/'))].iter().any(|f| self.public.contains(f))
            || self.patterns.iter().any(|pattern| {
                let want: Vec<&str> = pattern.split('/').collect();
                want.len() == segs.len() && want.iter().zip(&segs).all(|(w, s)| w == s || (w.starts_with(':') && !s.is_empty()))
            })
    }

    fn named_in_middleware(&self, path: &str) -> bool {
        self.middleware_paths.iter().any(|lit| {
            lit.starts_with('/') && (lit.trim_end_matches('/') == path || (lit.len() > 1 && lit.ends_with('/') && path.starts_with(lit.as_str())))
        })
    }

    fn nearest(&self, path: &str) -> Option<&str> {
        self.patterns.iter().chain(&self.public).map(|r| (distance(path, r), r.as_str())).min().map(|(_, r)| r)
    }

    pub fn check(&self, files: &[PathBuf], nodes: &[Node], out: &mut Vec<Diagnostic>) {
        for n in nodes {
            let Node::Element(e) = n else { continue };
            let target = match e.name.as_str() {
                "a" => e.attr("href"),
                "form" => e.attr("action"),
                _ => None,
            };
            if let Some(a) = target
                && let Some(path) = a.value.as_deref().and_then(local_path)
                && !self.resolves(&path)
                && !self.named_in_middleware(&path)
            {
                out.push(self.diag(files, e, a.pos, &path));
            }
            self.check(files, &e.children, out);
        }
    }

    fn diag(&self, files: &[PathBuf], e: &Element, pos: crate::html::Pos, path: &str) -> Diagnostic {
        let hint = self.nearest(path).map(|r| format!("did you mean {r}? Otherwise ")).unwrap_or_default();
        let msg = format!("<{}> points to {path}, which is no route, endpoint or file in public/; {hint}fix the path or add the route", e.name);
        let file = files[pos.file as usize].clone();
        if self.rewritten {
            Diagnostic::warning(file, pos.line, pos.col, RULE, format!("{msg} (routes/_middleware.server.js may answer it)"))
        } else {
            Diagnostic::error(file, pos.line, pos.col, RULE, msg)
        }
    }
}

fn local_path(href: &str) -> Option<String> {
    if !href.starts_with('/') || href.starts_with("//") || href.contains('{') {
        return None;
    }
    let path = &href[..href.find(['?', '#']).unwrap_or(href.len())];
    if path.starts_with("/_") || path.starts_with("/assets/") {
        return None;
    }
    let path = crate::percent_decode(path);
    let trimmed = path.trim_end_matches('/');
    Some(if trimmed.is_empty() { "/".to_string() } else { trimmed.to_string() })
}
