use crate::directive::{self, Dir};
use crate::html::{Element, Node, each_element, elements};
use pragma_css::prune::{Ancestor, Markup, OwnSelector};
use std::collections::{BTreeSet, HashMap, HashSet};

pub type Owned = HashMap<String, BTreeSet<OwnSelector>>;

pub fn visit_scopes(nodes: &[Node], visit: &mut impl FnMut(&str)) {
    each_element(nodes, &mut |el| {
        for scope in el.value("data-s").unwrap_or("").split_ascii_whitespace() {
            visit(scope);
        }
    });
}

pub fn blocks_using(bodies: &[Element], scopes: &HashSet<String>) -> Vec<String> {
    let mut ids = Vec::new();
    for b in bodies {
        let mut uses_scope = false;
        visit_scopes(&b.children, &mut |s| uses_scope |= scopes.contains(s));
        if uses_scope {
            if let Some(id) = b.value("data-tpl") {
                ids.push(id.to_owned());
            } else if let Some(id) = b.value("data-def") {
                ids.push(format!("@{id}"));
            }
        }
    }
    ids
}

pub fn classes(el: &Element) -> Vec<String> {
    let mut out: Vec<String> = el.attrs.iter().filter(|a| a.name.eq_ignore_ascii_case("class")).flat_map(|a| a.value.as_deref().unwrap_or("").split_whitespace().map(str::to_string)).collect();
    out.extend(el.attrs.iter().filter_map(|a| match directive::parse(&a.name.to_ascii_lowercase()) {
        Some(Some(Dir::Class(n))) => Some(n.to_string()),
        _ => None,
    }));
    out
}

pub fn markup_of(nodes: &[Node], out: &mut Markup) {
    for n in nodes {
        let Node::Element(e) = n else { continue };
        out.tags.insert(e.name.to_ascii_lowercase());
        out.classes.extend(classes(e));
        markup_of(&e.children, out);
    }
}

pub fn painted_markup(nodes: &[Node], out: &mut Markup) {
    for n in nodes {
        let Node::Element(e) = n else { continue };
        out.tags.insert(e.name.to_ascii_lowercase());
        out.classes.extend(classes(e));
        if !e.is("dialog") && !e.has("popover") {
            painted_markup(&e.children, out);
        }
    }
}

pub type Written = Option<(String, Vec<String>)>;

pub fn root_of(tree: &[Node]) -> Written {
    let e = elements(tree).next()?;
    let plain = !directive::is_component_tag(&e.name) && !e.is("slot") && !e.is("template");
    plain.then(|| (e.name.to_ascii_lowercase(), classes(e)))
}

fn written(nodes: &[Node], root: &dyn Fn(&str) -> Written, out: &mut Vec<Written>) {
    for n in nodes {
        let Node::Element(e) = n else { continue };
        if directive::is_component_tag(&e.name) {
            if e.has("class") {
                out.push(root(&e.name).map(|(tag, mut cls)| {
                    cls.extend(classes(e));
                    (tag, cls)
                }));
            }
        } else if !e.is("slot") && !directive::is_block(e) {
            out.push(Some((e.name.to_ascii_lowercase(), classes(e))));
        }
        written(&e.children, root, out);
    }
}

pub fn unmatched(css: &str, tree: &[Node], root: &dyn Fn(&str) -> Written) -> Vec<(usize, String, String)> {
    let mut own = Vec::new();
    written(tree, root, &mut own);
    pragma_css::prune::scoped_subjects(css)
        .into_iter()
        .filter(|s| !s.own.tag.as_deref().is_some_and(|t| ["html", "body", "head"].contains(&t)))
        .filter(|s| !own.iter().any(|w| w.as_ref().is_none_or(|(tag, cls)| s.own.matches(tag, &|c| cls.iter().any(|x| x == c)))))
        .map(|s| (s.offset, s.selector, s.global))
        .collect()
}

pub fn trim(body: &mut [Node], owned: &Owned) {
    let mut markup = Markup::default();
    markup_of(body, &mut markup);
    walk(body, &mut Vec::new(), owned, &markup);
}

fn push(e: &Element, stack: &mut Vec<Ancestor>) -> usize {
    if directive::is_block(e) {
        return 0;
    }
    stack.push(if e.is("template") { Ancestor::Unknown } else { Ancestor::Element { tag: e.name.clone(), classes: classes(e) } });
    1
}

fn walk(nodes: &mut [Node], stack: &mut Vec<Ancestor>, owned: &Owned, markup: &Markup) {
    for n in nodes {
        let Node::Element(e) = n else { continue };
        if let Some(at) = e.attrs.iter().position(|a| a.name == "data-s") {
            let own = classes(e);
            let tokens: Vec<String> = e.attrs[at].value.as_deref().unwrap_or("").split_whitespace().filter(|t| owned.get(*t).is_none_or(|sels| sels.iter().any(|s| s.may_match(&e.name, &own, stack, markup)))).map(str::to_string).collect();
            if tokens.is_empty() {
                e.attrs.remove(at);
            } else {
                e.attrs[at].value = Some(tokens.join(" "));
            }
        }
        let pushed = push(e, stack);
        walk(&mut e.children, stack, owned, markup);
        stack.truncate(stack.len() - pushed);
    }
}
