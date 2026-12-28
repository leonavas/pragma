use crate::a11y::has;
use crate::actions::{CallAt, Calls};
use crate::directive::did_you_mean;
use crate::html::{self, Element, Node, each_element};
use crate::project::{Page, Project, rel_str};
use pragma_diag::{Diagnostic, Severity};
use pragma_jslint::inputs::{Contract, Inputs, Sent, read};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

const RULE: &str = "app/inputs";
const RULE_SENT: &str = "js/action-input";
const NOT_SENT: &[&str] = &["submit", "reset", "button", "image"];
const NATIVELY_REQUIRED: &[&str] = &["", "text", "email", "url", "tel", "search", "password", "date", "time", "datetime-local", "number", "file"];

type Site = (PathBuf, u32, u32, &'static str, String);

#[derive(Default)]
pub struct Checks {
    read: HashMap<PathBuf, Option<Inputs>>,
    found: BTreeMap<Site, bool>,
}

struct FormFields<'a> {
    fields: Vec<&'a Element>,
    complete: bool,
}

fn kind_of(e: &Element) -> String {
    e.value("type").unwrap_or("").to_ascii_lowercase()
}

fn fields_of(form: &Element) -> FormFields<'_> {
    let mut out = FormFields { fields: Vec::new(), complete: !form.has("id") };
    each_element(&form.children, &mut |e| {
        if !["input", "select", "textarea"].iter().any(|t| e.is(t)) || NOT_SENT.contains(&kind_of(e).as_str()) {
            return;
        }
        if e.has("data-attr-name") || e.value("name").is_some_and(|n| n.contains('{')) {
            out.complete = false;
        } else if e.has("name") {
            out.fields.push(e);
        }
    });
    out
}

fn forms_of<'a>(body: &'a [Node], files: &[PathBuf], origin: &PathBuf, function: &str) -> Vec<&'a Element> {
    let mut out = Vec::new();
    each_element(body, &mut |e| {
        let calls = |v: &str| v == function || v.strip_prefix(function).is_some_and(|rest| rest.starts_with('('));
        if e.is("form") && files[e.pos.file as usize] == *origin && e.value("data-on-submit").is_some_and(calls) {
            out.push(e);
        }
    });
    out
}

impl Checks {
    fn add(&mut self, file: PathBuf, line: u32, col: u32, rule: &'static str, message: String, error: bool) {
        self.found.insert((file, line, col, rule, message), error);
    }

    fn contracts(&mut self, server: &PathBuf, src: &str) {
        if self.read.contains_key(server) {
            return;
        }
        let inputs = read(src);
        if let Some(inputs) = &inputs {
            let at = |offset: u32| html::line_col(src, offset as usize);
            for (offset, message) in &inputs.problems {
                let (line, col) = at(*offset);
                self.add(server.clone(), line, col, RULE, message.clone(), true);
            }
            if let Some(actions) = pragma_jslint::action_names(src) {
                for (name, offset, _) in &inputs.contracts {
                    if !actions.contains(name) {
                        let (line, col) = at(*offset);
                        let hint = did_you_mean(name, actions.iter().map(String::as_str)).map_or("add it to `export const actions`, or remove it".to_string(), |n| format!("did you mean `{n}`?"));
                        self.add(server.clone(), line, col, RULE, format!("inputs.{name} has no action `{name}`: {hint}"), true);
                    }
                }
            }
        }
        self.read.insert(server.clone(), inputs);
    }

    pub fn page(&mut self, p: &Project, page: &Page, modules: &[&PathBuf], body: &[Node], calls: &Calls, sources: &HashMap<PathBuf, String>) {
        let Some(server) = &page.server else { return };
        let Some(src) = sources.get(server) else { return };
        self.contracts(server, src);
        let Some(Some(inputs)) = self.read.get(server) else { return };
        let contracts: HashMap<String, Contract> = inputs.contracts.iter().map(|(name, _, c)| (name.clone(), c.clone())).collect();
        for module in modules {
            for site in calls.get(*module).into_iter().flatten() {
                let Some(contract) = contracts.get(&site.call.action).filter(|c| c.complete) else { continue };
                let whole = format!("inputs.{} ({})", site.call.action, rel_str(server));
                match &site.call.sent {
                    Sent::Form => self.form(p, module, site, contract, &whole, body),
                    Sent::Unknown => {}
                    Sent::Nothing => self.sent_object(module, site, contract, &whole, true),
                    Sent::Object { complete, .. } => self.sent_object(module, site, contract, &whole, *complete),
                }
            }
        }
    }

    fn sent_object(&mut self, module: &PathBuf, site: &CallAt, contract: &Contract, whole: &str, complete: bool) {
        for (key, line, col) in &site.keys {
            if !contract.fields.iter().any(|f| f.name == *key) {
                self.add(module.clone(), *line, *col, RULE_SENT, dropped(key, contract, whole), true);
            }
        }
        for field in contract.fields.iter().filter(|f| complete && f.required) {
            if !site.keys.iter().any(|(key, ..)| *key == field.name) {
                self.add(module.clone(), site.line, site.col, RULE_SENT, format!("`{}` is required in {whole}, and this call does not send it", field.name), true);
            }
        }
    }

    fn form(&mut self, p: &Project, module: &PathBuf, site: &CallAt, contract: &Contract, whole: &str, body: &[Node]) {
        let Some(function) = &site.call.function else { return };
        let origin = if p.files.iter().any(|f| f == p.origin(module)) { p.origin(module).to_path_buf() } else { module.with_extension("html") };
        for form in forms_of(body, &p.files, &origin, function) {
            let sent = fields_of(form);
            for e in &sent.fields {
                let name = e.value("name").unwrap_or_default();
                let file = p.files[e.pos.file as usize].clone();
                let Some(field) = contract.fields.iter().find(|f| f.name == name) else {
                    self.add(file, e.pos.line, e.pos.col, RULE_SENT, dropped(name, contract, whole), true);
                    continue;
                };
                let kind = kind_of(e);
                if field.kind.as_deref().is_some_and(|k| (k == "file") != (kind == "file")) {
                    let want = if kind == "file" { "write type: 'file' in the contract" } else { "write type=\"file\" in the field, or change the contract" };
                    self.add(file.clone(), e.pos.line, e.pos.col, RULE_SENT, format!("`{name}` is a file on only one side of {whole}: {want}"), true);
                }
                if field.required && !e.is("select") && NATIVELY_REQUIRED.contains(&kind.as_str()) && !has(e, "required") {
                    self.add(file, e.pos.line, e.pos.col, RULE_SENT, format!("`{name}` is required in {whole}: add `required` to the field, so the browser asks for it before the request"), false);
                }
            }
            for field in contract.fields.iter().filter(|f| sent.complete && f.required) {
                if !sent.fields.iter().any(|e| e.value("name") == Some(&field.name)) {
                    let file = p.files[form.pos.file as usize].clone();
                    self.add(file, form.pos.line, form.pos.col, RULE_SENT, format!("`{}` is required in {whole}, and this form has no field with that name", field.name), true);
                }
            }
        }
    }

    pub fn diags(self) -> Vec<Diagnostic> {
        self.found
            .into_iter()
            .map(|((file, line, col, rule, message), error)| {
                let mut d = Diagnostic::warning(file, line, col, rule, message);
                if error {
                    d.severity = Severity::Error;
                }
                d
            })
            .collect()
    }
}

fn dropped(name: &str, contract: &Contract, whole: &str) -> String {
    let hint = did_you_mean(name, contract.fields.iter().map(|f| f.name.as_str())).map_or("add it to the contract, or do not send it".to_string(), |n| format!("did you mean `{n}`?"));
    format!("`{name}` is not in {whole}, so the server drops it: {hint}")
}
