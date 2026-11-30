use crate::{Finding, LineIndex, legacy, parse_valid};
use oxc_allocator::Allocator;
use oxc_ast::ast::{
    ArrayExpressionElement, ArrowFunctionExpression, AssignmentExpression, AssignmentTargetPropertyIdentifier, AwaitExpression,
    BinaryExpression, BindingPattern, CallExpression, ConditionalExpression, Declaration, DoWhileStatement, ExportDefaultDeclarationKind,
    Expression, ForOfStatement, ForStatement, FormalParameters, Function, IdentifierReference, IfStatement, ImportDeclarationSpecifier,
    LogicalExpression, MemberExpression, ModuleExportName, ObjectProperty, Program, Statement, StaticMemberExpression, TemplateLiteral,
    UnaryExpression, UnaryOperator, UpdateExpression, VariableDeclaration, VariableDeclarationKind, VariableDeclarator, WhileStatement,
};
use oxc_ast_visit::{Visit, walk};
use oxc_semantic::{Scoping, SemanticBuilder};
use oxc_span::{GetSpan, Span};
use oxc_syntax::scope::ScopeFlags;
use oxc_syntax::symbol::SymbolId;
use pragma_diag::Diagnostic;
use std::collections::{HashMap, HashSet};
use std::path::Path;

const RULE_LEGACY: &str = "js/legacy-api";
const RULE_PROP_WRITE: &str = "js/prop-write";
const RULE_SCRIPT: &str = "js/component-script";
const RULE_TOP_LEVEL_DATA: &str = "js/top-level-data";
const RULE_STALE: &str = "js/stale-derived";
const RULE_DERIVED_CALL: &str = "js/derived-call";
const RULE_DOLLAR: &str = "js/dollar-in-script";
const RULE_CURRENT_TARGET: &str = "js/current-target";

pub const PRAGMA_EXPORTS: &[&str] = &["shared", "data", "layout", "params", "query", "page", "log", "call", "stream", "navigate", "open", "close", "confirm", "frame", "reload"];
const MUTATORS: &[&str] = &["push", "pop", "shift", "unshift", "splice", "sort", "reverse", "fill", "copyWithin", "set", "add", "delete", "clear"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScriptKind {
    Page,
    Component,
    Store,
}

#[derive(Debug, Default, Clone)]
pub struct ScriptInfo {
    pub lets: Vec<String>,
    pub props: Vec<String>,
    pub consts: Vec<String>,
    pub functions: Vec<String>,
    pub mutated_consts: Vec<(String, u32, u32)>,
    pub persist: Vec<String>,
    pub unread_lets: Vec<(String, u32, u32)>,
    pub services: Vec<String>,
    pub incomplete: bool,
}

impl ScriptInfo {
    pub fn declares(&self, name: &str) -> bool {
        [&self.lets, &self.props, &self.consts, &self.functions].iter().any(|v| v.iter().any(|n| n == name))
    }

    pub fn is_function(&self, name: &str) -> bool {
        self.functions.iter().any(|n| n == name)
    }

    pub fn callable(&self, name: &str) -> bool {
        self.is_function(name) || self.consts.iter().any(|n| n == name)
    }

    pub fn callables(&self) -> impl Iterator<Item = &str> {
        self.functions.iter().chain(&self.consts).map(String::as_str)
    }
}

pub struct Script {
    pub code: String,
    pub info: ScriptInfo,
    pub diags: Vec<Diagnostic>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Sym {
    State,
    Prop,
    Const,
    Function,
    Pragma(&'static str),
}

struct Transform<'s> {
    source: &'s str,
    lines: LineIndex<'s>,
    kind: ScriptKind,
    edits: Vec<(u32, u32, String)>,
    found: Vec<Finding>,
    info: ScriptInfo,
    imports: Vec<String>,
    exposed: Vec<String>,
    syms: HashMap<SymbolId, Sym>,
    persist_at: Option<u32>,
    // after the leading imports, which stay in place so import diagnostics keep their positions
    open_at: u32,
    leading: bool,
    // removed even when the script has errors, or the module graph reports them a second time
    pragma_imports: Vec<Span>,
    candidates: HashMap<SymbolId, (String, bool, Span, Option<String>)>,
}

pub fn transform(path: &Path, source: &str, kind: ScriptKind) -> Script {
    let allocator = Allocator::default();
    let Some(ret) = parse_valid(&allocator, source) else {
        return Script { code: source.to_string(), info: ScriptInfo { incomplete: true, ..ScriptInfo::default() }, diags: Vec::new() };
    };
    let semantic = SemanticBuilder::new().build(&ret.program).semantic;
    let scoping = semantic.scoping();
    let mut t = Transform {
        source,
        lines: LineIndex::new(source),
        kind,
        edits: Vec::new(),
        found: Vec::new(),
        info: ScriptInfo::default(),
        imports: Vec::new(),
        exposed: Vec::new(),
        syms: HashMap::new(),
        persist_at: None,
        open_at: 0,
        leading: true,
        pragma_imports: Vec::new(),
        candidates: HashMap::new(),
    };
    t.top_level(&ret.program);
    t.reserved(scoping);
    let mut refs = Refs { t: &mut t, scoping, depth: 0, init: None, handler_params: HashSet::new() };
    refs.visit_program(&ret.program);
    t.stale(scoping);
    if kind == ScriptKind::Store {
        t.unread_lets(scoping);
    }
    if let Some(at) = t.persist_at {
        for key in &t.info.persist {
            if !t.info.lets.contains(key) {
                t.found.push((at, RULE_SCRIPT, format!("persist lists \"{key}\", which is not a top-level let of the store")));
            }
        }
    }
    let failed = !t.found.is_empty();
    t.info.incomplete = t.found.iter().any(|f| f.1 == RULE_LEGACY);
    let diags = t.lines.diagnostics(path, std::mem::take(&mut t.found));
    let code = if failed { t.without_pragma_imports() } else { t.assemble() };
    Script { code, info: t.info, diags }
}

fn binding_names<'a>(p: &'a BindingPattern<'a>) -> Vec<(&'a str, Option<SymbolId>)> {
    p.get_binding_identifiers().into_iter().map(|b| (b.name.as_str(), b.symbol_id.get())).collect()
}

fn is_function_expr(e: &Expression) -> bool {
    matches!(e.without_parentheses(), Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_))
}

impl Transform<'_> {
    fn text(&self, span: Span) -> &str {
        &self.source[span.start as usize..span.end as usize]
    }

    fn edit(&mut self, start: u32, end: u32, text: impl Into<String>) {
        self.edits.push((start, end, text.into()));
    }

    fn line_breaks(&self, span: Span) -> String {
        self.text(span).chars().filter(|c| *c == '\n').collect()
    }

    // keeps the line breaks so later lines keep their numbers
    fn remove(&mut self, span: Span) {
        let blank = self.line_breaks(span);
        self.edit(span.start, span.end, blank);
    }

    fn err(&mut self, at: u32, rule: &'static str, message: impl Into<String>) {
        self.found.push((at, rule, message.into()));
    }

    fn top_level(&mut self, program: &Program) {
        for stmt in &program.body {
            if !matches!(stmt, Statement::ImportDeclaration(_)) {
                self.leading = false;
            }
            match stmt {
                Statement::ImportDeclaration(d) => {
                    if d.source.value.as_str() == Some("pragma") {
                        for s in d.specifiers.iter().flatten() {
                            match s {
                                ImportDeclarationSpecifier::ImportSpecifier(s) => {
                                    let imported = match &s.imported {
                                        ModuleExportName::IdentifierName(n) => n.name.as_str(),
                                        ModuleExportName::IdentifierReference(n) => n.name.as_str(),
                                        ModuleExportName::StringLiteral(l) => l.value.as_str().unwrap_or_default(),
                                    };
                                    match PRAGMA_EXPORTS.iter().find(|n| **n == imported) {
                                        Some(n) => {
                                            self.info.services.push(n.to_string());
                                            if let Some(id) = s.local.symbol_id.get() {
                                                self.syms.insert(id, Sym::Pragma(n));
                                            }
                                        }
                                        None => self.err(s.span.start, RULE_SCRIPT, format!("'pragma' has no `{imported}`; it exports {}", PRAGMA_EXPORTS.join(", "))),
                                    }
                                }
                                _ => self.err(s.span().start, RULE_SCRIPT, "import names from 'pragma': `import { data, log } from 'pragma'`"),
                            }
                        }
                        self.pragma_imports.push(d.span);
                        self.remove(d.span);
                    } else if d.source.value.as_str().is_some_and(|s| s.ends_with(legacy::STATE_MODULE)) {
                        self.err(d.span.start, RULE_LEGACY, "old API: /core/state.js `store()` → a store is plain top-level `let` values and functions; persist fields with `export const persist = ['field']`");
                    } else if !self.leading {
                        self.imports.push(self.text(d.span).split_whitespace().collect::<Vec<_>>().join(" "));
                        self.remove(d.span);
                    }
                    if self.leading {
                        self.open_at = d.span.end;
                    }
                }
                Statement::VariableDeclaration(d) => self.declaration(d),
                Statement::FunctionDeclaration(f) => self.function(f),
                Statement::ClassDeclaration(c) => {
                    if let Some(id) = &c.id {
                        self.info.consts.push(id.name.to_string());
                        self.exposed.push(id.name.to_string());
                    }
                }
                Statement::ExportDeclaration(e) => self.export(&e.declaration, e.span),
                Statement::ExportDefaultDeclaration(e) => {
                    let is_store_call = matches!(&e.declaration, ExportDefaultDeclarationKind::CallExpression(c) if matches!(&c.callee, Expression::Identifier(i) if i.name == "store"));
                    if is_store_call {
                        self.err(e.span.start, RULE_LEGACY, "old API: `export default store({...})` → top-level `let` values and functions; persist fields with `export const persist = ['field']`");
                    } else {
                        self.err(e.span.start, RULE_SCRIPT, "no `export default`: the top-level script is the component itself");
                    }
                }
                Statement::ExportNamedDeclaration(_) | Statement::ExportAllDeclaration(_) | Statement::ExportFromDeclaration(_) => {
                    self.err(stmt.span().start, RULE_SCRIPT, self.export_message())
                }
                _ => {}
            }
        }
    }

    fn export_message(&self) -> &'static str {
        match self.kind {
            ScriptKind::Component => "`export` only declares props: `export let name = default`",
            ScriptKind::Page => "a page script exports nothing (pages have no props; use `params` and `query` from 'pragma')",
            ScriptKind::Store => "a store exports only `export const persist = ['field']`; everything else is reached through `shared`",
        }
    }

    fn function(&mut self, f: &Function) {
        if let Some(id) = &f.id {
            self.info.functions.push(id.name.to_string());
            self.exposed.push(id.name.to_string());
            if let Some(sym) = id.symbol_id.get() {
                self.syms.insert(sym, Sym::Function);
            }
        }
    }

    fn candidate(&mut self, decl: &VariableDeclarator, is_let: bool) {
        if let (BindingPattern::BindingIdentifier(id), Some(init)) = (&decl.id, &decl.init)
            && !is_function_expr(init)
            && let Some(sym) = id.symbol_id.get()
        {
            self.candidates.insert(sym, (id.name.to_string(), is_let, decl.span, None));
        }
    }

    fn declaration(&mut self, d: &VariableDeclaration) {
        match d.kind {
            VariableDeclarationKind::Let => {
                for (i, decl) in d.declarations.iter().enumerate() {
                    let BindingPattern::BindingIdentifier(id) = &decl.id else {
                        self.err(decl.span.start, RULE_SCRIPT, "a top-level `let` declares one state value per name; destructure inside a function, or use `const`");
                        self.info.lets.extend(binding_names(&decl.id).into_iter().map(|(n, _)| n.to_string()));
                        continue;
                    };
                    self.info.lets.push(id.name.to_string());
                    if let Some(sym) = id.symbol_id.get() {
                        self.syms.insert(sym, Sym::State);
                    }
                    self.candidate(decl, true);
                    if i == 0 {
                        self.edit(d.span.start, id.span.start, "");
                    }
                    let value = if decl.init.is_some() { format!("$.{}", id.name) } else { format!("$.{} = undefined", id.name) };
                    self.edit(id.span.start, id.span.end, value);
                }
            }
            VariableDeclarationKind::Const => {
                for decl in &d.declarations {
                    let function = matches!(decl.id, BindingPattern::BindingIdentifier(_)) && decl.init.as_ref().is_some_and(is_function_expr);
                    for (name, sym) in binding_names(&decl.id) {
                        if function { self.info.functions.push(name.to_string()) } else { self.info.consts.push(name.to_string()) }
                        self.exposed.push(name.to_string());
                        if let Some(sym) = sym {
                            self.syms.insert(sym, if function { Sym::Function } else { Sym::Const });
                        }
                    }
                    self.candidate(decl, false);
                }
            }
            _ => {
                self.err(d.span.start, RULE_SCRIPT, "use `let` (state) or `const`, not `var`");
                self.info.lets.extend(d.declarations.iter().flat_map(|x| binding_names(&x.id)).map(|(n, _)| n.to_string()));
            }
        }
    }

    fn stale(&mut self, scoping: &Scoping) {
        for (sym, (name, is_let, span, read)) in &self.candidates {
            let Some(read) = read else { continue };
            let written = *is_let && scoping.get_resolved_references(*sym).any(|r| r.is_write());
            if written {
                continue;
            }
            let init = span.source_text(self.source).split_once('=').map_or("", |(_, v)| v.trim());
            self.found.push((
                span.start,
                RULE_STALE,
                format!("`{name}` reads `{read}` once, when the script starts, and never updates: make it a function (`const {name} = () => {init}`) and use `${name}` in HTML, `{name}()` in JS; or assign it in an action to change it"),
            ));
        }
    }

    fn unread_lets(&mut self, scoping: &Scoping) {
        let mut unread: Vec<(String, u32, u32)> = self
            .syms
            .iter()
            .filter(|(_, kind)| **kind == Sym::State)
            .filter(|(sym, _)| {
                let mut references = scoping.get_resolved_references(**sym);
                let mut written = false;
                let read = references.any(|r| {
                    written |= r.is_write();
                    r.is_read() && !r.is_write()
                });
                written && !read
            })
            .map(|(sym, _)| {
                let (line, column) = self.lines.position(scoping.symbol_span(*sym).start);
                (scoping.symbol_name(*sym).to_string(), line, column)
            })
            .collect();
        unread.sort_by_key(|u| (u.1, u.2));
        self.info.unread_lets = unread;
    }

    fn without_pragma_imports(&self) -> String {
        let mut out = self.source.to_string();
        for span in self.pragma_imports.iter().rev() {
            out.replace_range(span.start as usize..span.end as usize, &self.line_breaks(*span));
        }
        out
    }

    fn export(&mut self, decl: &Declaration, span: Span) {
        match decl {
            Declaration::VariableDeclaration(d) => {
                let names: Vec<String> = d.declarations.iter().flat_map(|x| binding_names(&x.id)).map(|(n, _)| n.to_string()).collect();
                if let Some(old) = names.iter().find(|n| matches!(n.as_str(), "state" | "actions" | "mount")) {
                    self.err(span.start, RULE_LEGACY, legacy_export(old));
                } else if d.kind == VariableDeclarationKind::Let && self.kind == ScriptKind::Component {
                    self.props(d, span.start);
                } else if self.kind == ScriptKind::Store && d.kind == VariableDeclarationKind::Const && names == ["persist"] {
                    self.persist(d, span);
                } else {
                    self.err(span.start, RULE_SCRIPT, self.export_message());
                }
            }
            Declaration::FunctionDeclaration(f) => match f.id.as_ref().map(|i| i.name.as_str()) {
                Some(old @ ("state" | "mount")) => self.err(span.start, RULE_LEGACY, legacy_export(old)),
                _ => self.err(span.start, RULE_SCRIPT, self.export_message()),
            },
            _ => self.err(span.start, RULE_SCRIPT, self.export_message()),
        }
    }

    fn props(&mut self, d: &VariableDeclaration, start: u32) {
        for (i, decl) in d.declarations.iter().enumerate() {
            let BindingPattern::BindingIdentifier(id) = &decl.id else {
                self.err(decl.span.start, RULE_SCRIPT, "a prop is one name: `export let name = default`");
                continue;
            };
            self.info.props.push(id.name.to_string());
            if let Some(sym) = id.symbol_id.get() {
                self.syms.insert(sym, Sym::Prop);
            }
            let from = if i == 0 { start } else { decl.span.start };
            match &decl.init {
                Some(init) => {
                    self.edit(from, init.span().start, format!("$pragma.prop({:?}, ", id.name.as_str()));
                    self.edit(init.span().end, init.span().end, ")");
                }
                None => self.edit(from, decl.span.end, format!("$pragma.prop({:?}, undefined)", id.name.as_str())),
            }
        }
    }

    fn persist(&mut self, d: &VariableDeclaration, span: Span) {
        self.persist_at = Some(span.start);
        let keys = d.declarations[0].init.as_ref().and_then(|init| match init.without_parentheses() {
            Expression::ArrayExpression(a) => a
                .elements
                .iter()
                .map(|e| match e {
                    ArrayExpressionElement::StringLiteral(s) => s.value.as_str().map(str::to_string),
                    _ => None,
                })
                .collect::<Option<Vec<String>>>(),
            _ => None,
        });
        match keys {
            Some(keys) => self.info.persist = keys,
            None => self.err(span.start, RULE_SCRIPT, "persist is a list of field names: `export const persist = ['items']`"),
        }
        self.remove(span);
    }

    fn reserved(&mut self, scoping: &Scoping) {
        let taken = scoping.symbol_names().any(|n| n == "$" || n == "$pragma")
            || scoping.root_unresolved_references().keys().any(|n| n.as_str() == "$" || n.as_str() == "$pragma");
        if taken {
            self.err(0, RULE_SCRIPT, "`$` and `$pragma` are reserved in page, component and store scripts; rename that variable");
        }
    }

    fn assemble(&mut self) -> String {
        let mut hoisted = String::new();
        for i in &self.imports {
            hoisted.push_str(i.trim_end_matches(';'));
            hoisted.push_str("; ");
        }
        let mut open = String::from(if self.open_at > 0 { "; " } else { "" });
        if !self.info.persist.is_empty() {
            open.push_str(&format!("export const persist = {:?}; ", self.info.persist));
        }
        open.push_str("export default function ($, $pragma) {");
        let mut edits = vec![(0, 0, hoisted), (self.open_at, self.open_at, open)];
        edits.append(&mut self.edits);
        edits.sort_by_key(|e| (e.0, e.1));
        let mut body = String::with_capacity(self.source.len() + 256);
        let mut at = 0usize;
        for (start, end, text) in &edits {
            let (start, end) = (*start as usize, *end as usize);
            if start < at {
                continue;
            }
            body.push_str(&self.source[at..start]);
            body.push_str(text);
            at = end;
        }
        body.push_str(&self.source[at..]);
        let exposed = self.exposed.join(", ");
        format!("{body}\n;return {{ {exposed} }}\n}}\n")
    }
}

fn legacy_export(name: &str) -> &'static str {
    match name {
        "state" => "old API: `export const state` → declare each value as a top-level `let` (`let count = 0`); props are `export let step = 1`",
        "actions" => "old API: `export const actions` → write top-level functions (`function add() {…}`) and call them from HTML (`@click=\"add\"`, `@change=\"toggle(task)\"`)",
        _ => "old API: `export function mount(ctx)` → `function mount() { …; return cleanup }` without export; services come from `import { … } from 'pragma'`",
    }
}

fn member_root<'a, 'b>(mut e: &'b Expression<'a>) -> Option<&'b IdentifierReference<'a>> {
    loop {
        match e {
            Expression::Identifier(id) => return Some(id),
            Expression::StaticMemberExpression(m) => e = &m.object,
            Expression::ComputedMemberExpression(m) => e = &m.object,
            Expression::PrivateFieldExpression(m) => e = &m.object,
            _ => return None,
        }
    }
}

struct Refs<'t, 's, 'c> {
    t: &'t mut Transform<'s>,
    scoping: &'c Scoping,
    depth: u32,
    init: Option<SymbolId>,
    handler_params: HashSet<SymbolId>,
}

impl Refs<'_, '_, '_> {
    fn symbol(&self, id: &IdentifierReference) -> Option<SymbolId> {
        self.scoping.get_reference(id.reference_id.get()?).symbol_id()
    }

    fn sym(&self, id: &IdentifierReference) -> Option<Sym> {
        self.t.syms.get(&self.symbol(id)?).copied()
    }

    fn uncalled(&mut self, e: &Expression) {
        if let Expression::Identifier(id) = e.without_parentheses()
            && self.sym(id) == Some(Sym::Function)
        {
            let name = &id.name;
            self.t.err(id.span.start, RULE_DERIVED_CALL, format!("`{name}` is a function (a derived value): call it in JS: `{name}()` (`${name}` without `()` is only for HTML)"));
        }
    }

    fn is_write(&self, id: &IdentifierReference) -> bool {
        id.reference_id.get().is_some_and(|r| self.scoping.get_reference(r).is_write())
    }

    fn replacement(&self, id: &IdentifierReference) -> Option<String> {
        match self.sym(id)? {
            Sym::State | Sym::Prop => Some(format!("$.{}", id.name)),
            Sym::Pragma(n) => Some(format!("$pragma.{n}")),
            Sym::Const | Sym::Function => None,
        }
    }

    fn prop_write(&mut self, id: &IdentifierReference) {
        if self.sym(id) == Some(Sym::Prop) && self.is_write(id) {
            self.t.err(id.span.start, RULE_PROP_WRITE, format!("`{}` is a prop: props are read-only; copy it into a `let` (`let current = {}`) and change that", id.name, id.name));
        }
    }

    fn note_handler_param(&mut self, params: &FormalParameters) {
        if self.depth == 0
            && let Some(first) = params.items.first()
            && let BindingPattern::BindingIdentifier(id) = &first.pattern
            && let Some(sym) = id.symbol_id.get()
        {
            self.handler_params.insert(sym);
        }
    }

    fn reads_handler_param(&self, id: &IdentifierReference) -> bool {
        self.symbol(id).is_some_and(|s| self.handler_params.contains(&s))
    }

    fn mutated_root(&mut self, root: &IdentifierReference) {
        if self.sym(root) != Some(Sym::Const) {
            return;
        }
        let name = root.name.as_str();
        if self.t.info.mutated_consts.iter().any(|(n, _, _)| n == name) || self.t.info.is_function(name) {
            return;
        }
        let Some(decl) = self.symbol(root).map(|s| self.scoping.symbol_span(s)) else { return };
        let (line, col) = self.t.lines.position(decl.start);
        self.t.info.mutated_consts.push((name.to_string(), line, col));
    }

    fn mutated_member(&mut self, member: Option<&MemberExpression>) {
        if let Some(root) = member.and_then(|m| member_root(m.object())) {
            self.mutated_root(root);
        }
    }
}

impl<'a> Visit<'a> for Refs<'_, '_, '_> {
    fn visit_identifier_reference(&mut self, it: &IdentifierReference<'a>) {
        self.prop_write(it);
        let sym = self.sym(it);
        if self.depth == 0 && sym == Some(Sym::Pragma("data")) {
            self.t.err(it.span.start, RULE_TOP_LEVEL_DATA, "`data` is read when the script starts, before the loader is done: read it inside a function (`const products = () => data.products`)");
        }
        if self.depth == 0
            && matches!(sym, Some(Sym::State | Sym::Prop))
            && let Some(c) = self.init
            && let Some(entry) = self.t.candidates.get_mut(&c)
        {
            entry.3.get_or_insert_with(|| it.name.to_string());
        }
        if let Some(plain) = it.name.strip_prefix('$').filter(|n| !n.is_empty() && *n != "pragma")
            && self.symbol(it).is_none()
        {
            let hint = if self.t.info.declares(plain) { format!("write `{plain}`") } else { format!("write the name without `$` (`{plain}`)") };
            self.t.err(it.span.start, RULE_DOLLAR, format!("`${plain}` is HTML only; in <script> {hint}"));
        }
        if let Some(text) = self.replacement(it) {
            self.t.edit(it.span.start, it.span.end, text);
        }
    }

    fn visit_variable_declarator(&mut self, it: &VariableDeclarator<'a>) {
        let candidate = it.id.get_binding_identifier().and_then(|b| b.symbol_id.get()).filter(|s| self.depth == 0 && self.t.candidates.contains_key(s));
        let outer = self.init;
        self.init = candidate.or(outer);
        walk::walk_variable_declarator(self, it);
        self.init = outer;
    }

    fn visit_if_statement(&mut self, it: &IfStatement<'a>) {
        self.uncalled(&it.test);
        walk::walk_if_statement(self, it);
    }

    fn visit_conditional_expression(&mut self, it: &ConditionalExpression<'a>) {
        self.uncalled(&it.test);
        walk::walk_conditional_expression(self, it);
    }

    fn visit_logical_expression(&mut self, it: &LogicalExpression<'a>) {
        self.uncalled(&it.left);
        self.uncalled(&it.right);
        walk::walk_logical_expression(self, it);
    }

    fn visit_binary_expression(&mut self, it: &BinaryExpression<'a>) {
        self.uncalled(&it.left);
        self.uncalled(&it.right);
        walk::walk_binary_expression(self, it);
    }

    fn visit_template_literal(&mut self, it: &TemplateLiteral<'a>) {
        for e in &it.expressions {
            self.uncalled(e);
        }
        walk::walk_template_literal(self, it);
    }

    fn visit_while_statement(&mut self, it: &WhileStatement<'a>) {
        self.uncalled(&it.test);
        walk::walk_while_statement(self, it);
    }

    fn visit_do_while_statement(&mut self, it: &DoWhileStatement<'a>) {
        self.uncalled(&it.test);
        walk::walk_do_while_statement(self, it);
    }

    fn visit_for_statement(&mut self, it: &ForStatement<'a>) {
        if let Some(test) = &it.test {
            self.uncalled(test);
        }
        walk::walk_for_statement(self, it);
    }

    fn visit_object_property(&mut self, it: &ObjectProperty<'a>) {
        if it.shorthand
            && let Expression::Identifier(id) = &it.value
            && let Some(text) = self.replacement(id)
        {
            self.t.edit(it.span.start, it.span.end, format!("{}: {text}", id.name));
            return;
        }
        walk::walk_object_property(self, it);
    }

    fn visit_assignment_target_property_identifier(&mut self, it: &AssignmentTargetPropertyIdentifier<'a>) {
        self.prop_write(&it.binding);
        match self.replacement(&it.binding) {
            Some(text) => {
                self.t.edit(it.binding.span.start, it.binding.span.end, format!("{}: {text}", it.binding.name));
                if let Some(init) = &it.init {
                    self.visit_expression(init);
                }
            }
            None => walk::walk_assignment_target_property_identifier(self, it),
        }
    }

    fn visit_call_expression(&mut self, it: &CallExpression<'a>) {
        if let Expression::StaticMemberExpression(m) = &it.callee
            && MUTATORS.contains(&m.property.name.as_str())
            && let Some(root) = member_root(&m.object)
        {
            self.mutated_root(root);
        }
        walk::walk_call_expression(self, it);
    }

    fn visit_assignment_expression(&mut self, it: &AssignmentExpression<'a>) {
        self.mutated_member(it.left.as_member_expression());
        walk::walk_assignment_expression(self, it);
    }

    fn visit_update_expression(&mut self, it: &UpdateExpression<'a>) {
        self.mutated_member(it.argument.as_member_expression());
        walk::walk_update_expression(self, it);
    }

    fn visit_unary_expression(&mut self, it: &UnaryExpression<'a>) {
        if it.operator == UnaryOperator::Delete {
            self.mutated_member(it.argument.as_member_expression());
        }
        if !matches!(it.operator, UnaryOperator::Typeof | UnaryOperator::Delete | UnaryOperator::Void) {
            self.uncalled(&it.argument);
        }
        walk::walk_unary_expression(self, it);
    }

    fn visit_function(&mut self, it: &Function<'a>, flags: ScopeFlags) {
        self.note_handler_param(&it.params);
        self.depth += 1;
        walk::walk_function(self, it, flags);
        self.depth -= 1;
    }

    fn visit_arrow_function_expression(&mut self, it: &ArrowFunctionExpression<'a>) {
        self.note_handler_param(&it.params);
        self.depth += 1;
        walk::walk_arrow_function_expression(self, it);
        self.depth -= 1;
    }

    fn visit_await_expression(&mut self, it: &AwaitExpression<'a>) {
        if self.depth == 0 {
            self.t.err(it.span.start, RULE_SCRIPT, "no top-level `await`: the script runs for each instance; await inside `mount()` or a function");
        }
        walk::walk_await_expression(self, it);
    }

    fn visit_for_of_statement(&mut self, it: &ForOfStatement<'a>) {
        if it.r#await && self.depth == 0 {
            self.t.err(it.span.start, RULE_SCRIPT, "no top-level `for await`: await inside `mount()` or a function");
        }
        walk::walk_for_of_statement(self, it);
    }

    fn visit_static_member_expression(&mut self, it: &StaticMemberExpression<'a>) {
        if it.property.name == "currentTarget"
            && let Expression::Identifier(obj) = &it.object
            && self.reads_handler_param(obj)
        {
            let name = &obj.name;
            self.t.err(it.span.start, RULE_CURRENT_TARGET, format!("`{name}.currentTarget` is the page root, not the element: the runtime listens once on the root; pass the element: `@click=\"move({name}, el)\"` and `function move({name}, el)`"));
        }
        if let Expression::Identifier(obj) = &it.object
            && obj.name == "ctx"
        {
            match it.property.name.as_str() {
                "$" => self.t.err(it.span.start, RULE_LEGACY, "old API: `ctx.$.x` → use the top-level `let x` or the prop `x` directly"),
                "update" => self.t.err(it.span.start, RULE_LEGACY, "old API: `ctx.update(fn)` → assign the top-level `let` directly; renders are batched"),
                _ => {}
            }
        }
        walk::walk_static_member_expression(self, it);
    }
}
