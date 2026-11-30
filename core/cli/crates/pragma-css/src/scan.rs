fn skip_string_or_comment(s: &str, i: usize) -> Option<usize> {
    let b = s.as_bytes();
    match b[i] {
        quote @ (b'"' | b'\'') => {
            let mut j = i + 1;
            while j < b.len() {
                match b[j] {
                    b'\\' => j += 2,
                    c if c == quote => return Some(j + 1),
                    _ => j += 1,
                }
            }
            Some(b.len())
        }
        b'/' if b.get(i + 1) == Some(&b'*') => Some(s[i + 2..].find("*/").map_or(b.len(), |k| i + 2 + k + 2)),
        _ => None,
    }
}

pub(crate) fn top_level(s: &str) -> impl Iterator<Item = (usize, u8)> + '_ {
    let b = s.as_bytes();
    let (mut i, mut depth) = (0, 0i32);
    std::iter::from_fn(move || {
        while i < b.len() {
            if let Some(next) = skip_string_or_comment(s, i) {
                i = next;
                continue;
            }
            let (at, c) = (i, b[i]);
            i += 1;
            match c {
                b'(' | b'[' => {
                    depth += 1;
                    if depth == 1 {
                        return Some((at, c));
                    }
                }
                b')' | b']' => depth -= 1,
                _ if depth == 0 => return Some((at, c)),
                _ => {}
            }
        }
        None
    })
}

pub(crate) fn find_top(s: &str, chars: &[char]) -> Option<usize> {
    top_level(s).find(|(_, c)| chars.contains(&(*c as char))).map(|(i, _)| i)
}

pub(crate) fn split_top(s: &str, sep: char) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut rest = s;
    while let Some(i) = find_top(rest, &[sep]) {
        parts.push(&rest[..i]);
        rest = &rest[i + 1..];
    }
    parts.push(rest);
    parts
}

pub(crate) enum Item<'a> {
    Text(&'a str),
    Statement(&'a str),
    Block { prelude: &'a str, body: &'a str, closed: bool },
}

pub(crate) fn items(css: &str) -> Vec<Item<'_>> {
    let mut out = Vec::new();
    let mut rest = css;
    while !rest.is_empty() {
        let ws = rest.len() - rest.trim_start().len();
        if ws > 0 {
            out.push(Item::Text(&rest[..ws]));
            rest = &rest[ws..];
            continue;
        }
        let Some(open) = find_top(rest, &['{', ';']) else {
            out.push(Item::Text(rest));
            break;
        };
        if rest.as_bytes()[open] == b';' {
            out.push(Item::Statement(&rest[..=open]));
            rest = &rest[open + 1..];
            continue;
        }
        let close = block_end(rest, open);
        out.push(Item::Block { prelude: &rest[..open], body: &rest[open + 1..close.min(rest.len())], closed: close < rest.len() });
        rest = &rest[(close + 1).min(rest.len())..];
    }
    out
}

pub(crate) fn block_end(s: &str, open: usize) -> usize {
    open + 1 + block_end_with(&s[open + 1..], '{', '}')
}

pub(crate) fn block_end_with(s: &str, open: char, close: char) -> usize {
    let b = s.as_bytes();
    let (mut depth, mut i) = (0i32, 0);
    while i < b.len() {
        if let Some(next) = skip_string_or_comment(s, i) {
            i = next;
            continue;
        }
        if b[i] as char == open {
            depth += 1;
        } else if b[i] as char == close {
            if depth == 0 {
                return i;
            }
            depth -= 1;
        }
        i += 1;
    }
    b.len()
}

pub(crate) fn compounds(s: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = None::<usize>;
    for (i, c) in top_level(s) {
        if matches!(c, b' ' | b'\t' | b'\n' | b'>' | b'+' | b'~') {
            if let Some(from) = start.take() {
                out.push((from, i));
            }
        } else {
            start.get_or_insert(i);
        }
    }
    if let Some(from) = start {
        out.push((from, s.len()));
    }
    out
}

pub(crate) fn at_name(prelude: &str) -> Option<String> {
    let at = prelude.trim_start().strip_prefix('@')?;
    Some(at.split(|c: char| c.is_whitespace() || c == '{' || c == '(').next().unwrap_or("").to_ascii_lowercase())
}

pub(crate) fn strip_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(i) = rest.find("/*") {
        out.push_str(&rest[..i]);
        rest = rest[i + 2..].find("*/").map_or("", |j| &rest[i + 2 + j + 2..]);
    }
    out.push_str(rest);
    out
}

pub(crate) fn var_names(css: &str) -> impl Iterator<Item = &str> {
    css.match_indices("var(").map(|(i, _)| {
        let after = css[i + 4..].trim_start();
        let len = after.find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_')).unwrap_or(after.len());
        &after[..len]
    })
}
