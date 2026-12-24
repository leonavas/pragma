use pragma_compiler::BuildReport;
use pragma_diag::{Diagnostic, Severity};
use serde_json::Value;
use std::io::IsTerminal;
use std::fmt::Write;
use std::path::Path;

#[derive(Clone, Copy)]
pub struct Paint {
    color: bool,
}

pub fn out() -> Paint {
    Paint { color: std::io::stdout().is_terminal() }
}

pub fn err() -> Paint {
    Paint { color: std::io::stderr().is_terminal() }
}

impl Paint {
    fn paint(self, code: &str, text: &str) -> String {
        if self.color { format!("\x1b[{code}m{text}\x1b[0m") } else { text.to_owned() }
    }

    pub fn red(self, text: &str) -> String {
        self.paint("31", text)
    }

    pub fn yellow(self, text: &str) -> String {
        self.paint("33", text)
    }

    pub fn cyan(self, text: &str) -> String {
        self.paint("36", text)
    }

    pub fn dim(self, text: &str) -> String {
        self.paint("2", text)
    }
}

fn relative<'a>(root: &Path, file: &'a Path) -> &'a Path {
    file.strip_prefix(root).unwrap_or(file)
}

pub fn print_diagnostics(root: &Path, diagnostics: &[Diagnostic]) {
    let paint = err();
    for d in diagnostics {
        let level = match d.severity {
            Severity::Error => paint.red(d.severity.as_str()),
            Severity::Warning => paint.yellow(d.severity.as_str()),
        };
        let rel = relative(root, &d.file);
        eprintln!("{}:{}:{} {level} {} {}", rel.display(), d.line, d.column, paint.dim(&format!("[{}]", d.rule)), d.message);
        let source = std::fs::read_to_string(root.join(rel)).ok();
        if let Some(line) = source.as_deref().and_then(|s| s.lines().nth(d.line.saturating_sub(1) as usize))
            && d.line > 0
        {
            let number = d.line.to_string();
            let pad = " ".repeat(number.len());
            let caret = " ".repeat(line.chars().take(d.column.saturating_sub(1) as usize).map(|c| if c == '\t' { 4 } else { 1 }).sum());
            eprintln!("{}", paint.dim(&format!(" {number} | {}", line.replace('\t', "    "))));
            eprintln!("{}", paint.dim(&format!(" {pad} | {caret}^")));
        }
    }
    let errors = diagnostics.iter().filter(|d| d.severity == Severity::Error).count();
    let warnings = diagnostics.len() - errors;
    if !diagnostics.is_empty() {
        eprintln!("{errors} error(s), {warnings} warning(s)");
    }
}

fn diagnostic_value(root: &Path, d: &Diagnostic) -> Value {
    serde_json::json!({
        "file": relative(root, &d.file).display().to_string(),
        "line": d.line,
        "column": d.column,
        "rule": d.rule,
        "message": d.message,
        "severity": d.severity.as_str(),
    })
}

pub fn diagnostics_json(root: &Path, diagnostics: &[Diagnostic]) -> String {
    let items: Vec<_> = diagnostics.iter().map(|d| diagnostic_value(root, d)).collect();
    Value::Array(items).to_string()
}

pub fn check_json(root: &Path, diagnostics: &[Diagnostic]) -> String {
    let errors = diagnostics.iter().filter(|d| d.severity == Severity::Error).count();
    let warnings = diagnostics.len() - errors;
    let items: Vec<_> = diagnostics.iter().map(|d| diagnostic_value(root, d)).collect();
    serde_json::json!({
        "ok": errors == 0,
        "errors": errors,
        "warnings": warnings,
        "diagnostics": items,
    })
    .to_string()
}

pub fn build_error_json(root: &Path, diagnostics: &[Diagnostic]) -> String {
    let items: Vec<_> = diagnostics.iter().map(|d| diagnostic_value(root, d)).collect();
    serde_json::json!({
        "ok": false,
        "diagnostics": items,
    })
    .to_string()
}

pub fn build_json(root: &Path, report: &BuildReport, duration_ms: u128, route: Option<&str>) -> Result<String, String> {
    let pages: Vec<_> = report.pages.iter().filter(|p| route.is_none_or(|r| p.pattern == r)).collect();
    if let (Some(r), true) = (route, pages.is_empty()) {
        let all: Vec<&str> = report.pages.iter().map(|p| p.pattern.as_str()).collect();
        return Err(format!("no route '{r}'; routes: {}", all.join(", ")));
    }
    let warnings: Vec<_> = report.warnings.iter().map(|d| diagnostic_value(root, d)).collect();
    let pages_json: Vec<_> = pages
        .into_iter()
        .map(|p| {
            let fonts: Vec<_> = p.fonts.iter().map(|(url, bytes)| serde_json::json!({ "url": url, "bytes": bytes })).collect();
            let pulls: Vec<_> = p
                .pulls
                .iter()
                .map(|pull| serde_json::json!({ "module": pull.module, "file": pull.file.display().to_string(), "line": pull.line, "construct": pull.construct }))
                .collect();
            let chunks: Vec<_> = p
                .chunks
                .iter()
                .map(|chunk| serde_json::json!({ "url": chunk.url, "gzip_bytes": chunk.gzip_bytes, "contents": chunk.contents }))
                .collect();
            serde_json::json!({
                "pattern": p.pattern,
                "js_raw_bytes": p.js_raw_bytes,
                "js_gzip_bytes": p.js_gzip_bytes,
                "js_brotli_bytes": p.js_brotli_bytes,
                "css_gzip_bytes": p.css_gzip_bytes,
                "critical_css_gzip_bytes": p.critical_css_gzip_bytes,
                "fonts": fonts,
                "pulls": pulls,
                "chunks": chunks,
            })
        })
        .collect();
    Ok(serde_json::json!({
        "ok": true,
        "duration_ms": duration_ms,
        "has_server": report.has_server,
        "css_gzip_bytes": report.css_gzip_bytes,
        "warnings": warnings,
        "pages": pages_json,
    })
    .to_string())
}

const INLINE_CSS_MAX: u64 = 14 * 1024;
const PRELOADED_FONTS_MAX: u64 = 100 * 1024;

fn kb(bytes: u64) -> String {
    format!("{:.1} KB", bytes as f64 / 1024.0)
}

pub fn print_summary(report: &BuildReport) {
    let width = report.pages.iter().map(|p| p.pattern.chars().count()).max().unwrap_or(0).max(6);
    println!("{:width$}  {:>8}  {:>8}  {:>8}  {:>8}  {:>8}", "page", "JS raw", "JS gzip", "JS br", "CSS gzip", "Fonts");
    for page in &report.pages {
        let blocking = if page.critical_css_gzip_bytes != page.css_gzip_bytes {
            let delivery = if page.critical_css_gzip_bytes > INLINE_CSS_MAX { "render-blocking stylesheet" } else { "inline" };
            format!("  first paint: {} gzip, {delivery}", kb(page.critical_css_gzip_bytes))
        } else if page.critical_css_gzip_bytes > INLINE_CSS_MAX {
            "  > 14 KB: render-blocking stylesheet".to_string()
        } else {
            String::new()
        };
        println!(
            "{:width$}  {:>8}  {:>8}  {:>8}  {:>8}  {:>8}{blocking}",
            page.pattern,
            kb(page.js_raw_bytes),
            kb(page.js_gzip_bytes),
            kb(page.js_brotli_bytes),
            kb(page.css_gzip_bytes),
            kb(font_bytes(&page.fonts))
        );
    }
    let server = if report.has_server { ", with server" } else { "" };
    println!("{} page(s){server}", report.pages.len());
    for warning in font_warnings(report) {
        eprintln!("{} {warning}", err().yellow("warning"));
    }
}

fn font_bytes(fonts: &[(String, u64)]) -> u64 {
    fonts.iter().map(|(_, bytes)| bytes).sum()
}

fn font_warnings(report: &BuildReport) -> Vec<String> {
    let mut heavy: Vec<(&[(String, u64)], Vec<&str>)> = Vec::new();
    for page in report.pages.iter().filter(|p| font_bytes(&p.fonts) > PRELOADED_FONTS_MAX) {
        match heavy.iter_mut().find(|(fonts, _)| *fonts == page.fonts.as_slice()) {
            Some((_, routes)) => routes.push(page.pattern.as_str()),
            None => heavy.push((page.fonts.as_slice(), vec![page.pattern.as_str()])),
        }
    }
    heavy
        .into_iter()
        .map(|(fonts, routes)| {
            let files: Vec<String> = fonts.iter().map(|(url, bytes)| format!("{url} {}", kb(*bytes))).collect();
            format!(
                "{} of preloaded fonts, more than {}, delay the first paint\n  pages: {}\n  files: {}\n  Do not remove, replace or subset a font on your own. Show this to the user and let them decide: keep the fonts, use fewer weights, or subset the files.",
                kb(font_bytes(fonts)),
                kb(PRELOADED_FONTS_MAX),
                routes.join(", "),
                files.join(", ")
            )
        })
        .collect()
}

pub fn explain(report: &BuildReport, route: Option<&str>) -> Result<String, String> {
    let pages: Vec<_> = report.pages.iter().filter(|p| route.is_none_or(|r| p.pattern == r)).collect();
    if let (Some(r), true) = (route, pages.is_empty()) {
        let all: Vec<&str> = report.pages.iter().map(|p| p.pattern.as_str()).collect();
        return Err(format!("no route '{r}'; routes: {}", all.join(", ")));
    }
    let mut out = String::new();
    for page in pages {
        if page.chunks.is_empty() {
            writeln!(out, "{}  static (0 B)", page.pattern).unwrap();
            continue;
        }
        writeln!(out, "{}  JS {} gzip", page.pattern, kb(page.js_gzip_bytes)).unwrap();
        let width = page.pulls.iter().map(|p| p.module.len()).max().unwrap_or(0);
        for p in &page.pulls {
            let at = if p.line > 0 { format!("{}:{}", p.file.display(), p.line) } else { p.file.display().to_string() };
            writeln!(out, "  {:width$}  ← {at}  {}", p.module, p.construct).unwrap();
        }
        out.push_str("  chunks\n");
        let width = page.chunks.iter().map(|c| c.url.len()).max().unwrap_or(0);
        for (i, c) in page.chunks.iter().enumerate() {
            let mut contents = c.contents.clone();
            if i == 0 {
                contents.insert(0, "route entry".into());
            }
            writeln!(out, "    {:width$}  {:>8}  {}", c.url, kb(c.gzip_bytes), contents.join(", ")).unwrap();
        }
    }
    Ok(out)
}

pub fn format_log(line: &str, paint: Paint) -> String {
    let Ok(Value::Object(rec)) = serde_json::from_str::<Value>(line) else { return line.to_owned() };
    let Some(level) = rec.get("severityText").and_then(Value::as_str) else { return line.to_owned() };
    let body = rec.get("body").map(text).unwrap_or_default();
    let label = format!("{level:5}");
    let painted = match level {
        "ERROR" | "FATAL" => paint.red(&label),
        "WARN" => paint.yellow(&label),
        "DEBUG" | "TRACE" => paint.dim(&label),
        _ => paint.cyan(&label),
    };
    let mut out = format!("{painted} {body}");
    let mut stack = None;
    for (key, value) in attributes(rec.get("attributes")) {
        if key == "exception.stacktrace" {
            stack = Some(value);
        } else {
            out.push_str(&paint.dim(&format!(" {key}={value}")));
        }
    }
    let service = match rec.get("resource") {
        Some(Value::Object(r)) => r.get("service.name").map(text),
        _ => None,
    };
    if let Some(service) = service {
        out.push_str(&paint.dim(&format!(" ({service})")));
    }
    if let Some(stack) = stack {
        out.push('\n');
        out.push_str(&paint.dim(&stack));
    }
    out
}

pub fn print_client_logs(body: &[u8]) {
    let Ok(Value::Object(batch)) = serde_json::from_slice::<Value>(body) else { return };
    let resource = batch.get("resource").cloned().unwrap_or_else(|| serde_json::json!({ "service.name": "pragma-client" }));
    for record in batch.get("logs").and_then(Value::as_array).into_iter().flatten() {
        let mut record = record.clone();
        if let Value::Object(map) = &mut record {
            map.insert("resource".into(), resource.clone());
        }
        println!("{}", format_log(&record.to_string(), out()));
    }
}

fn attributes(value: Option<&Value>) -> Vec<(String, String)> {
    match value {
        Some(Value::Object(map)) => map.iter().map(|(k, v)| (k.clone(), text(v))).collect(),
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|kv| Some((kv.get("key")?.as_str()?.to_owned(), text(kv.get("value")?))))
            .collect(),
        _ => Vec::new(),
    }
}

fn text(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Object(map) if map.len() == 1 => {
            let (_, inner) = map.iter().next().unwrap();
            text(inner)
        }
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explains_routes_and_rejects_unknown_ones() {
        use pragma_compiler::{ChunkReport, PageReport, Pull};
        let todos = PageReport {
            pattern: "/todos".into(),
            js_gzip_bytes: 3072,
            pulls: vec![
                Pull { module: "kernel".into(), file: "routes/_layout.html".into(), line: 14, construct: "@click=\"toggleMenu\"".into() },
                Pull { module: "net.js".into(), file: "routes/todos.server.js".into(), line: 0, construct: "export load".into() },
            ],
            chunks: vec![
                ChunkReport { url: "/assets/routes/todos-1.js".into(), gzip_bytes: 1024, contents: vec!["routes/todos.js".into()] },
                ChunkReport { url: "/assets/chunks/page-2.js".into(), gzip_bytes: 2048, contents: vec!["kernel".into(), "net.js".into()] },
            ],
            ..PageReport::default()
        };
        let about = PageReport { pattern: "/about".into(), ..PageReport::default() };
        let report = BuildReport { pages: vec![todos, about], ..BuildReport::default() };
        let all = explain(&report, None).unwrap();
        assert_eq!(
            all,
            "/todos  JS 3.0 KB gzip\n  kernel  ← routes/_layout.html:14  @click=\"toggleMenu\"\n  net.js  ← routes/todos.server.js  export load\n  chunks\n    /assets/routes/todos-1.js    1.0 KB  route entry, routes/todos.js\n    /assets/chunks/page-2.js     2.0 KB  kernel, net.js\n/about  static (0 B)\n"
        );
        assert_eq!(explain(&report, Some("/about")).unwrap(), "/about  static (0 B)\n");
        assert_eq!(explain(&report, Some("/nope")).unwrap_err(), "no route '/nope'; routes: /todos, /about");
    }

    #[test]
    fn formats_otel_record() {
        let line = r#"{"timeUnixNano":"1","severityNumber":9,"severityText":"INFO","body":"GET /shop","attributes":{"http.response.status_code":200},"resource":{"service.name":"app"}}"#;
        let formatted = format_log(line, out());
        assert!(formatted.contains("GET /shop"));
        assert!(formatted.contains("http.response.status_code=200"));
        assert!(formatted.contains("(app)"));
        assert_eq!(format_log("plain text", out()), "plain text");
    }
}
