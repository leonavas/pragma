//! `pragma build --explain`: the construct that pulled each runtime module into a route, and the
//! chunks of its first load.
use crate::kernel::{Origin, Uses};
use crate::project::Project;
use crate::{PageOut, html};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pull {
    /// `kernel` or a runtime file (`list.js`, `overlay.js`).
    pub module: String,
    pub file: PathBuf,
    /// 0: the file as a whole.
    pub line: u32,
    pub construct: String,
}

#[derive(Debug, Clone, Default)]
pub struct ChunkReport {
    pub url: String,
    pub gzip_bytes: u64,
    /// What it bundles: `kernel`, runtime files (`list.js`) and app or npm modules by path.
    pub contents: Vec<String>,
}

const KERNEL_FILES: &[&str] = &["page.js", "dom.js", "state.js"];

/// Names of bundled modules: the kernel files as one `kernel`, other runtime files by name.
pub fn contents(framework: &Path, modules: &[PathBuf]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for m in modules {
        let name = match m.strip_prefix(framework) {
            Ok(f) if KERNEL_FILES.iter().any(|k| f == Path::new(k)) => "kernel".to_string(),
            Ok(f) => crate::project::rel_str(f),
            Err(_) => crate::project::rel_str(m),
        };
        if !out.contains(&name) {
            out.push(name);
        }
    }
    out
}

fn at(p: &Project, module: &str, o: &Origin) -> Pull {
    Pull { module: module.into(), file: p.files[o.pos.file as usize].clone(), line: o.pos.line, construct: o.construct.clone() }
}

fn whole(module: &str, file: &Path, construct: impl Into<String>) -> Pull {
    Pull { module: module.into(), file: file.to_path_buf(), line: 0, construct: construct.into() }
}

/// First `<dialog>` or `[popover]`: they make the route load `overlay.js` at start.
pub fn overlay_origin(nodes: &[html::Node]) -> Option<Origin> {
    nodes.iter().find_map(|n| {
        let html::Node::Element(e) = n else { return None };
        if e.is("dialog") {
            return Some(Origin { pos: e.pos, construct: "<dialog>".into() });
        }
        if let Some(a) = e.attrs.iter().find(|a| a.name.eq_ignore_ascii_case("popover")) {
            return Some(Origin { pos: a.pos, construct: format!("<{} popover>", e.name) });
        }
        overlay_origin(&e.children)
    })
}

/// The kernel, then each per-use module in the order of the entry, then `overlay.js`.
pub fn pulls(p: &Project, o: &PageOut, uses: &Uses, stores: &[(String, PathBuf, bool)]) -> Vec<Pull> {
    let origins = &o.scan.origins;
    let kernel = origins
        .get("kernel")
        .map(|x| at(p, "kernel", x))
        .or_else(|| o.page.module.as_ref().map(|m| whole("kernel", p.origin(m), "page <script>")))
        .or_else(|| o.exp.components.values().find_map(|c| c.module.as_ref().map(|m| whole("kernel", p.origin(m), format!("<{}> <script>", c.name)))))
        .or_else(|| stores.first().map(|(name, f, _)| whole("kernel", f, format!("shared.{name}"))))
        .or_else(|| o.page.server.as_ref().filter(|_| o.loader).map(|f| whole("kernel", f, "export load")))
        .or_else(|| origins.get("overlay.js").map(|x| at(p, "kernel", x)));
    let mut out: Vec<Pull> = kernel.into_iter().collect();
    for (_, file) in uses.modules() {
        let pull = match file {
            "motion.js" => origins.get("branch.js").or_else(|| origins.get("list.js")).map(|x| {
                let mut pull = at(p, file, x);
                pull.construct.push_str(" + CSS with data-entering/data-leaving");
                pull
            }),
            "persist.js" => stores.iter().find(|s| s.2).map(|(_, f, _)| whole(file, f, "export persist")),
            "net.js" => match (&o.page.server, &p.layout_server) {
                (Some(f), _) if o.loader => Some(whole(file, f, "export load")),
                (_, Some(f)) => Some(whole(file, f, "layout data")),
                _ => None,
            },
            _ => origins.get(file).map(|x| at(p, file, x)),
        };
        out.extend(pull);
    }
    if o.overlays
        && let Some(x) = origins.get("overlay.js")
    {
        out.push(at(p, "overlay.js", x));
    }
    out
}
