//! What is wrong with a translation file, in words for the one who writes it.

use crate::{
    fill::names,
    forms::Forms,
    po::{Entry, Po},
};

/// The hint of a text that has values its English words do without.
pub const ALSO: &str = "It may also use: ";

/// Everything that would show in the window as a mistake. `code` is the name of the file.
pub fn check(code: &str, po: &Po) -> Vec<String> {
    let mut out = Vec::new();
    match po.field("Language") {
        Some(l) if same_code(l, code) => {}
        Some(l) => out.push(format!("the file is named {code}.po, but its Language line says «{l}»")),
        None => out.push(format!("the header has no line «Language: {code}»")),
    }
    let forms = match po.field("Plural-Forms").map(Forms::parse) {
        Some(Ok(f)) => f,
        Some(Err(e)) => {
            out.push(format!("Plural-Forms: {e}"));
            Forms::default()
        }
        None => {
            out.push("the header has no Plural-Forms line".to_owned());
            Forms::default()
        }
    };
    for e in po.entries.iter().filter(|e| e.done()) {
        entry(e, forms.count, &mut |what| out.push(format!("«{}»: {what}", e.id)));
    }
    out
}

fn entry(e: &Entry, forms: usize, say: &mut dyn FnMut(String)) {
    if e.plural.is_some() && e.text.len() != forms {
        say(format!("has {} forms, and the header promises {forms}", e.text.len()));
    }
    let wanted = names(e.plural.as_deref().unwrap_or(&e.id));
    let also: Vec<&str> = e.hints.iter().filter_map(|h| h.strip_prefix(ALSO)).flat_map(names).collect();
    let edge = |s: &str| (s.starts_with(char::is_whitespace), s.ends_with(char::is_whitespace));
    for t in &e.text {
        let has = names(t);
        // `{}`s without names may be numbered to change their order.
        let numbered = wanted.contains(&"");
        let known = |n: &&&str| {
            wanted.contains(n) || also.contains(n) || (numbered && n.parse().is_ok_and(|i: usize| i < 9))
        };
        for n in has.iter().filter(|n| !known(n)) {
            say(format!("«{t}» has {{{n}}}, which the text does not know"));
        }
        // One form of a plural may say its number in words.
        if e.plural.is_none() && also.is_empty() {
            for n in wanted.iter().filter(|n| !has.contains(n) && (!n.is_empty() || !has.iter().any(|h| h.parse::<usize>().is_ok()))) {
                say(format!("«{t}» has lost {{{n}}}"));
            }
        }
        // The text is joined to another one there.
        if edge(t) != edge(&e.id) {
            say(format!("«{t}» must begin and end with a space where the English text does, and only there"));
        }
    }
}

/// `pt_BR` is `pt-BR`.
pub fn same_code(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.chars().zip(b.chars()).all(|(a, b)| flat(a) == flat(b))
}

fn flat(c: char) -> char {
    if c == '_' { '-' } else { c.to_ascii_lowercase() }
}
