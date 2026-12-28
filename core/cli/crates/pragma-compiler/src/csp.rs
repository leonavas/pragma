use serde_json::Value;
use sha2::{Digest, Sha256};

pub type Extra = Vec<(String, Vec<String>)>;

const DEFAULTS: &[(&str, &str)] = &[
    ("default-src", "'self'"),
    ("script-src", "'self'"),
    ("style-src", "'self' 'unsafe-inline'"),
    ("img-src", "'self' data: blob:"),
    ("font-src", "'self' data:"),
    ("media-src", "'self' blob:"),
    ("worker-src", "'self' blob:"),
    ("connect-src", "'self'"),
    ("frame-src", "'self'"),
    ("form-action", "'self'"),
    ("base-uri", "'self'"),
    ("object-src", "'none'"),
];

pub fn config(value: &Value) -> Result<Option<Extra>, String> {
    let shape = "\"csp\" must be true, false or an object of extra sources such as { \"connect-src\": [\"https://api.example.com\"] }";
    match value {
        Value::Bool(on) => return Ok(on.then(Vec::new)),
        Value::Object(_) => {}
        _ => return Err(shape.into()),
    }
    let mut extra = Vec::new();
    for (directive, sources) in value.as_object().into_iter().flatten() {
        if !DEFAULTS.iter().any(|(name, _)| name == directive) {
            let known: Vec<&str> = DEFAULTS.iter().map(|d| d.0).collect();
            return Err(format!("\"csp\" has no directive \"{directive}\" (use {}); frame-ancestors and reporting work only as a header: set them in routes/_middleware.server.js", known.join(", ")));
        }
        let list: Option<Vec<String>> = sources.as_array().and_then(|a| a.iter().map(|s| s.as_str().map(str::to_string)).collect());
        let Some(list) = list else { return Err(shape.into()) };
        if let Some(bad) = list.iter().find(|s| s.is_empty() || s.contains(|c: char| c.is_whitespace() || matches!(c, ';' | ',' | '"' | '<' | '>' | '&'))) {
            return Err(format!("\"csp\" source \"{bad}\" in {directive} is invalid: write one source per array item"));
        }
        if directive == "script-src" && list.iter().any(|s| s == "'unsafe-inline'") {
            return Err("\"csp\" script-src cannot have 'unsafe-inline': the build adds the hash of each inline script, and browsers ignore 'unsafe-inline' next to a hash".into());
        }
        extra.push((directive.clone(), list));
    }
    Ok(Some(extra))
}

fn inline_scripts(doc: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = doc;
    while let Some(at) = rest.find("<script") {
        rest = &rest[at + "<script".len()..];
        let Some(open) = rest.find('>') else { break };
        let attrs = &rest[..open];
        rest = &rest[open + 1..];
        let Some(end) = rest.find("</script") else { break };
        let data = attrs.contains("application/");
        if !attrs.contains(" src=") && !data {
            out.push(&rest[..end]);
        }
        rest = &rest[end..];
    }
    out
}

pub fn insert(doc: &mut String, extra: &Extra) {
    let mut hashes: Vec<String> = Vec::new();
    for code in inline_scripts(doc) {
        let source = format!("'sha256-{}'", crate::base64(&Sha256::digest(code.as_bytes())));
        if !hashes.contains(&source) {
            hashes.push(source);
        }
    }
    let policy: Vec<String> = DEFAULTS
        .iter()
        .map(|(directive, base)| {
            let more = extra.iter().find(|(name, _)| name == directive).map(|(_, list)| list.join(" ")).filter(|s| !s.is_empty());
            let mut parts = vec![directive.to_string()];
            if *base != "'none'" || more.is_none() {
                parts.push(base.to_string());
            }
            if *directive == "script-src" {
                parts.extend(hashes.iter().cloned());
            }
            parts.extend(more);
            parts.join(" ")
        })
        .collect();
    let charset = "<meta charset=\"utf-8\">\n";
    if let Some(at) = doc.find(charset) {
        doc.insert_str(at + charset.len(), &format!("<meta http-equiv=\"Content-Security-Policy\" content=\"{}\">\n", policy.join("; ")));
    }
}
