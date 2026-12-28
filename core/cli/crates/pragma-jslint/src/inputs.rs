use crate::{parse_valid, static_specifier};
use oxc_allocator::Allocator;
use oxc_ast::ast::{
    Argument, BindingIdentifier, CallExpression, Declaration, Expression, Function, NewExpression, ObjectExpression, ObjectPropertyKind, Program, Statement,
    VariableDeclarator,
};
use oxc_ast_visit::{Visit, walk};
use oxc_span::GetSpan;
use oxc_syntax::module_record::{ExportExportName, ImportImportName};
use oxc_syntax::scope::ScopeFlags;

pub const TYPES: &[&str] = &["text", "email", "url", "date", "time", "datetime-local", "number", "checkbox", "file", "object"];
const KEYS: &[&str] = &["type", "required", "multiple", "options", "min", "max", "step", "minlength", "maxlength", "pattern", "accept", "maxsize", "fields"];

#[derive(Debug, Clone, Default)]
pub struct Field {
    pub name: String,
    pub kind: Option<String>,
    pub required: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Contract {
    pub fields: Vec<Field>,
    /// False when a spread, a computed key or a variable hides part of the contract.
    pub complete: bool,
}

#[derive(Debug, Default)]
pub struct Inputs {
    pub contracts: Vec<(String, u32, Contract)>,
    pub complete: bool,
    pub problems: Vec<(u32, String)>,
}

fn exported<'a, 'b>(program: &'b Program<'a>, name: &str) -> Option<&'b Expression<'a>> {
    program.body.iter().find_map(|s| match s {
        Statement::ExportDeclaration(e) => match &e.declaration {
            Declaration::VariableDeclaration(v) => v.declarations.iter().find(|d| d.id.get_identifier_name().is_some_and(|n| n == name)).and_then(|d| d.init.as_ref()),
            _ => None,
        },
        _ => None,
    })
}

type Entries<'a, 'b> = Vec<(String, u32, &'b Expression<'a>)>;

fn entries<'a, 'b>(object: &'b ObjectExpression<'a>) -> (Entries<'a, 'b>, bool) {
    let mut complete = true;
    let mut out = Vec::new();
    for p in &object.properties {
        match p {
            ObjectPropertyKind::ObjectProperty(p) if !p.computed => match p.key.static_name().and_then(|n| n.as_str().map(str::to_string)) {
                Some(name) => out.push((name, p.key.span().start, &p.value)),
                None => complete = false,
            },
            _ => complete = false,
        }
    }
    (out, complete)
}

fn nearest<'n>(name: &str, known: &[&'n str]) -> Option<&'n str> {
    let lower = name.to_ascii_lowercase().replace(['-', '_'], "");
    known.iter().copied().find(|k| *k == lower || (lower.len() > 3 && (k.starts_with(&lower) || lower.starts_with(k))))
}

fn contract(object: &ObjectExpression, problems: &mut Vec<(u32, String)>) -> Contract {
    let (list, complete) = entries(object);
    let mut out = Contract { fields: Vec::new(), complete };
    for (name, at, value) in list {
        let mut field = Field { name: name.clone(), ..Field::default() };
        match value.without_parentheses() {
            Expression::ObjectExpression(rule) => {
                let (keys, whole) = entries(rule);
                if whole {
                    field.kind = Some("text".into());
                }
                for (key, key_at, value) in keys {
                    let value = value.without_parentheses();
                    if !KEYS.contains(&key.as_str()) {
                        let hint = nearest(&key, KEYS).map_or(format!("use {}", KEYS.join(", ")), |k| format!("did you mean `{k}`?"));
                        problems.push((key_at, format!("`{key}` is not a rule of an input field: {hint}")));
                        continue;
                    }
                    match (key.as_str(), value) {
                        ("type", Expression::StringLiteral(s)) => {
                            let kind = s.value.as_str().unwrap_or_default();
                            if !TYPES.contains(&kind) {
                                problems.push((value.span().start, format!("unknown type \"{kind}\": use {}", TYPES.join(", "))));
                            }
                            field.kind = Some(kind.to_string());
                        }
                        ("type", _) => field.kind = None,
                        ("required", Expression::BooleanLiteral(b)) => field.required = b.value,
                        ("fields", Expression::ObjectExpression(inner)) => {
                            contract(inner, problems);
                        }
                        _ => {}
                    }
                }
            }
            Expression::Identifier(_) | Expression::StaticMemberExpression(_) | Expression::CallExpression(_) => {}
            _ => problems.push((at, format!("`{name}` must be an object of rules: `{name}: {{ type: 'text', required: true }}`"))),
        }
        out.fields.push(field);
    }
    out
}

pub fn read(source: &str) -> Option<Inputs> {
    let allocator = Allocator::default();
    let ret = parse_valid(&allocator, source)?;
    let record = &ret.module_record;
    let is_inputs = |e: &ExportExportName| matches!(e, ExportExportName::Name(n) if n.name == "inputs");
    if !record.local_export_entries.iter().chain(&record.indirect_export_entries).any(|e| is_inputs(&e.export_name)) {
        return None;
    }
    let mut out = Inputs::default();
    let Some(Expression::ObjectExpression(object)) = exported(&ret.program, "inputs").map(|e| e.without_parentheses()) else { return Some(out) };
    let (list, complete) = entries(object);
    out.complete = complete;
    for (name, at, value) in list {
        match value.without_parentheses() {
            Expression::ObjectExpression(fields) => {
                let found = contract(fields, &mut out.problems);
                out.contracts.push((name, at, found));
            }
            Expression::Identifier(_) | Expression::StaticMemberExpression(_) | Expression::CallExpression(_) => out.contracts.push((name, at, Contract::default())),
            _ => out.problems.push((at, format!("`{name}` must be an object of fields: `{name}: {{ title: {{ type: 'text', required: true }} }}`"))),
        }
    }
    Some(out)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sent {
    Nothing,
    Object { keys: Vec<(String, u32)>, complete: bool },
    Form,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct Call {
    pub action: String,
    pub at: u32,
    pub sent: Sent,
    /// The outermost named function around the call: the handler of a form.
    pub function: Option<String>,
}

fn is_event_form(e: &Expression) -> bool {
    matches!(e.without_parentheses(), Expression::StaticMemberExpression(m) if matches!(m.property.name.as_str(), "target" | "currentTarget") && matches!(&m.object, Expression::Identifier(_)))
}

fn is_form_data(e: &NewExpression) -> bool {
    matches!(&e.callee, Expression::Identifier(id) if id.name == "FormData") && e.arguments.first().and_then(Argument::as_expression).is_some_and(is_event_form)
}

fn sent(call: &CallExpression) -> Sent {
    let Some(arg) = call.arguments.get(1) else { return Sent::Nothing };
    let Some(e) = arg.as_expression() else { return Sent::Unknown };
    match e.without_parentheses() {
        Expression::ObjectExpression(object) => {
            let (list, complete) = entries(object);
            Sent::Object { keys: list.into_iter().map(|(name, at, _)| (name, at)).collect(), complete }
        }
        e if is_event_form(e) => Sent::Form,
        Expression::NewExpression(new) if is_form_data(new) => Sent::Form,
        Expression::CallExpression(c) => {
            let from_entries = matches!(&c.callee, Expression::StaticMemberExpression(m) if m.property.name == "fromEntries" && matches!(&m.object, Expression::Identifier(id) if id.name == "Object"));
            match c.arguments.first().and_then(Argument::as_expression) {
                Some(Expression::NewExpression(new)) if from_entries && is_form_data(new) => Sent::Form,
                _ => Sent::Unknown,
            }
        }
        _ => Sent::Unknown,
    }
}

struct Calls<'s> {
    locals: Vec<&'s str>,
    function: Option<String>,
    out: Vec<Call>,
}

impl Calls<'_> {
    fn inside(&mut self, name: Option<&BindingIdentifier>, visit: impl FnOnce(&mut Self)) {
        let outer = self.function.is_none();
        if outer {
            self.function = name.map(|n| n.name.to_string());
        }
        visit(self);
        if outer {
            self.function = None;
        }
    }
}

impl<'a> Visit<'a> for Calls<'_> {
    fn visit_function(&mut self, it: &Function<'a>, flags: ScopeFlags) {
        self.inside(it.id.as_ref(), |v| walk::walk_function(v, it, flags));
    }

    fn visit_variable_declarator(&mut self, it: &VariableDeclarator<'a>) {
        let function = matches!(it.init, Some(Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_)));
        let name = it.id.get_binding_identifier().filter(|_| function);
        self.inside(name, |v| walk::walk_variable_declarator(v, it));
    }

    fn visit_call_expression(&mut self, it: &CallExpression<'a>) {
        if let Expression::Identifier(id) = &it.callee
            && self.locals.contains(&id.name.as_str())
            && let Some(arg) = it.arguments.first().and_then(|a| a.as_expression())
            && let Some(name) = static_specifier(arg)
        {
            self.out.push(Call { action: name.to_string(), at: arg.span().start, sent: sent(it), function: self.function.clone() });
        }
        walk::walk_call_expression(self, it);
    }
}

pub fn calls(source: &str) -> Vec<Call> {
    let allocator = Allocator::default();
    let Some(ret) = parse_valid(&allocator, source) else { return Vec::new() };
    let locals = ret
        .module_record
        .import_entries
        .iter()
        .filter(|e| e.module_request.name == "pragma" && matches!(&e.import_name, ImportImportName::Name(n) if n.name == "call" || n.name == "stream"))
        .map(|e| e.local_name.name.as_str())
        .collect::<Vec<_>>();
    if locals.is_empty() {
        return Vec::new();
    }
    let mut found = Calls { locals, function: None, out: Vec::new() };
    found.visit_program(&ret.program);
    found.out
}
