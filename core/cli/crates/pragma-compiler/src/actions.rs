use crate::directive::did_you_mean;
use crate::html;
use crate::project::{Page, rel_str};
use pragma_diag::Diagnostic;
use pragma_jslint::inputs::{self, Call, Sent};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

pub const RULE: &str = "js/unknown-action";

pub struct CallAt {
    pub call: Call,
    pub line: u32,
    pub col: u32,
    pub keys: Vec<(String, u32, u32)>,
}

pub type Calls = HashMap<PathBuf, Vec<CallAt>>;

pub fn calls(src: &str) -> Vec<CallAt> {
    inputs::calls(src)
        .into_iter()
        .map(|call| {
            let (line, col) = html::line_col(src, call.at as usize);
            let keys = match &call.sent {
                Sent::Object { keys, .. } => keys
                    .iter()
                    .map(|(name, at)| {
                        let (line, col) = html::line_col(src, *at as usize);
                        (name.clone(), line, col)
                    })
                    .collect(),
                _ => Vec::new(),
            };
            CallAt { call, line, col, keys }
        })
        .collect()
}

type CallSite = (PathBuf, u32, u32, String);

#[derive(Default)]
pub struct Missing(BTreeMap<CallSite, Vec<(String, Option<String>)>>);

impl Missing {
    pub fn page<'a>(&mut self, page: &Page, modules: impl Iterator<Item = &'a PathBuf>, calls: &Calls, sources: &HashMap<PathBuf, String>) {
        let (names, route) = match &page.server {
            None => (Vec::new(), format!("{} (no .server.js)", page.pattern)),
            Some(s) => match sources.get(s).and_then(|src| pragma_jslint::action_names(src)) {
                Some(names) => (names, format!("{} ({})", page.pattern, rel_str(s))),
                None => return,
            },
        };
        for m in modules {
            for CallAt { call, line, col, .. } in calls.get(m).into_iter().flatten() {
                let name = &call.action;
                if !names.contains(name) {
                    let near = did_you_mean(name, names.iter().map(String::as_str)).map(str::to_string);
                    self.0.entry((m.clone(), *line, *col, name.clone())).or_default().push((route.clone(), near));
                }
            }
        }
    }

    pub fn diags(self) -> Vec<Diagnostic> {
        self.0
            .into_iter()
            .map(|((file, line, col, name), routes)| {
                let list = routes.iter().map(|r| r.0.as_str()).collect::<Vec<_>>().join(", ");
                let (what, hint) = match routes.as_slice() {
                    [(_, Some(near))] => ("route", format!("did you mean \"{near}\"? Otherwise add")),
                    [_] => ("route", "add".to_string()),
                    _ => ("routes", "add".to_string()),
                };
                Diagnostic::error(
                    file,
                    line,
                    col,
                    RULE,
                    format!("\"{name}\" is not an action of {what} {list}: call() and stream() run an action of the current page's .server.js; {hint} `{name}` to its `export const actions`, or call it only from pages that have it"),
                )
            })
            .collect()
    }
}
