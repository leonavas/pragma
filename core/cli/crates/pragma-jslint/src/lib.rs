use oxc_allocator::Allocator;
use oxc_ast::ast::Expression;
use oxc_parser::{Parser, ParserReturn};
use oxc_span::SourceType;
use pragma_diag::Diagnostic;
use std::path::Path;

pub mod inputs;
pub mod legacy;
mod lint;
mod module;
pub mod script;
mod specifier;
mod undefined;

pub use lint::{RULE_IMPORT, RULE_NAME, RULE_PACKAGE, SHORT_OK, lint};
pub use module::{Imported, action_names, alias_package_imports, exported_names, imported_bindings, minify_with_imports, package_alias, string_literals};
pub use specifier::{is_node_builtin, is_package, is_workers_module, node_builtin_message, package_name, workers_module_message};

type Finding = (u32, &'static str, String);

fn parse<'a>(allocator: &'a Allocator, source: &'a str) -> ParserReturn<'a> {
    Parser::new(allocator, source, SourceType::mjs()).parse()
}

fn parse_valid<'a>(allocator: &'a Allocator, source: &'a str) -> Option<ParserReturn<'a>> {
    Some(parse(allocator, source)).filter(|ret| !ret.diagnostics.has_errors())
}

fn syntax_errors<'r>(ret: &'r ParserReturn) -> impl Iterator<Item = (u32, &'r str)> {
    ret.diagnostics.errors().map(|e| (e.labels.first().map_or(0, |l| l.offset()), e.message.as_ref()))
}

fn static_specifier<'e>(source: &'e Expression) -> Option<&'e str> {
    match source {
        Expression::StringLiteral(lit) => Some(lit.value.as_str().unwrap_or_default()),
        Expression::TemplateLiteral(t) if t.expressions.is_empty() => Some(t.quasis[0].value.raw.as_str()),
        _ => None,
    }
}

struct LineIndex<'s> {
    source: &'s str,
    starts: Vec<usize>,
}

impl<'s> LineIndex<'s> {
    fn new(source: &'s str) -> Self {
        let starts = std::iter::once(0).chain(source.match_indices('\n').map(|(i, _)| i + 1)).collect();
        Self { source, starts }
    }

    fn position(&self, offset: u32) -> (u32, u32) {
        let offset = (offset as usize).min(self.source.len());
        let line = self.starts.partition_point(|&s| s <= offset) - 1;
        let column = self.source[self.starts[line]..offset].chars().count() + 1;
        (line as u32 + 1, column as u32)
    }

    fn diagnostics(&self, path: &Path, mut found: Vec<Finding>) -> Vec<Diagnostic> {
        found.sort_by_key(|f| f.0);
        found
            .into_iter()
            .map(|(offset, rule, message)| {
                let (line, column) = self.position(offset);
                Diagnostic::error(path, line, column, rule, message)
            })
            .collect()
    }
}
