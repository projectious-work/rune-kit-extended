//! `no-literal-size` (`design-layer@v3`, `DSL-011`): the view layer outside `view.tokens` writes no
//! number as a distance, corner, line width, text size or duration, and the gallery none as a distance.

use super::{Ctx, Outcome, SourceFile, Violation};
use crate::files::{Entry, entry};
use crate::scan::{Tok, Token};
use std::collections::BTreeSet;

/// Methods of which every argument is a distance. They count in the gallery too.
const DISTANCES: &[&str] = &[
    "gap",
    "gap_x",
    "gap_y",
    "padding",
    "padding_x",
    "padding_y",
    "p",
    "px",
    "py",
    "pt",
    "pb",
    "pl",
    "pr",
    "ps",
    "pe",
    "margin",
    "m",
    "mx",
    "my",
    "mt",
    "mb",
    "ml",
    "mr",
];

/// Further methods of which every argument is a size or a duration.
const EVERY_ARGUMENT: &[&str] = &[
    "radius",
    "radii",
    "rounded",
    "border_width",
    "focus_ring_radius",
    "font_size",
    "text_size",
    "delay",
    "duration",
];

/// Methods and functions that take a color or a curve after their sizes, with how many of the
/// first arguments are sizes.
const FIRST_ARGUMENTS: &[(&str, usize)] = &[
    ("border", 1),
    ("border_sides", 1),
    ("outline", 2),
    ("focus_ring", 2),
    ("focus_ring_always", 2),
    ("tween", 1),
    ("from_millis", 1),
    ("from_secs", 1),
    ("from_secs_f32", 1),
    ("from_secs_f64", 1),
];

fn punct(t: Option<&Token>) -> Option<char> {
    match t.map(|t| &t.tok) {
        Some(Tok::Punct(c)) => Some(*c),
        _ => None,
    }
}

/// The index after the bracket that closes the one at `open`.
fn close(toks: &[Token], open: usize) -> usize {
    let mut depth = 0usize;
    for (i, t) in toks.iter().enumerate().skip(open) {
        match t.tok {
            Tok::Punct('(' | '[' | '{') => depth += 1,
            Tok::Punct(')' | ']' | '}') => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return i + 1;
                }
            }
            _ => {}
        }
    }
    toks.len()
}

/// The tokens without the items under `#[cfg(test)]`.
fn without_tests(toks: &[Token]) -> Vec<Token> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < toks.len() {
        let word = |at: usize| toks.get(at).and_then(Token::ident);
        let is_test = punct(toks.get(i)) == Some('#')
            && punct(toks.get(i + 1)) == Some('[')
            && word(i + 2) == Some("cfg")
            && word(i + 4) == Some("test")
            && punct(toks.get(i + 5)) == Some(')');
        if !is_test {
            out.push(toks[i].clone());
            i += 1;
            continue;
        }
        // Past the attribute, then past the item: to its `;` or over its block.
        i = close(toks, i + 1);
        while i < toks.len() {
            match punct(toks.get(i)) {
                Some(';') => {
                    i += 1;
                    break;
                }
                Some('{') => {
                    i = close(toks, i);
                    break;
                }
                Some('(' | '[') => i = close(toks, i),
                _ => i += 1,
            }
        }
    }
    out
}

/// The names of the constants of type `f32` or `[f32; n]`.
fn constants(toks: &[Token]) -> impl Iterator<Item = String> + '_ {
    (0..toks.len()).filter_map(move |i| {
        let word = |at: usize| toks.get(at).and_then(Token::ident);
        if word(i) != Some("const") || punct(toks.get(i + 2)) != Some(':') {
            return None;
        }
        let array = punct(toks.get(i + 3)) == Some('[');
        let ty = word(if array { i + 4 } else { i + 3 });
        (ty == Some("f32")).then(|| word(i + 1).map(str::to_string))?
    })
}

/// Whether the argument holds a number other than 0. The field of a tuple and an index are none.
fn has_number(arg: &[Token]) -> bool {
    let digit = |at: usize| punct(arg.get(at)).filter(char::is_ascii_digit);
    let mut i = 0;
    while i < arg.len() {
        if digit(i).is_none() {
            i += 1;
            continue;
        }
        let before = i.checked_sub(1).and_then(|p| punct(arg.get(p)));
        let start = i;
        let mut nonzero = false;
        while digit(i).is_some() || punct(arg.get(i)) == Some('.') {
            nonzero |= digit(i).is_some_and(|d| d != '0');
            i += 1;
        }
        let field = before == Some('.') && start >= 2 && punct(arg.get(start - 2)) != Some('.');
        let index = before == Some('[')
            && punct(arg.get(i)) == Some(']')
            && start >= 2
            && arg[start - 2].ident().is_some();
        if nonzero && !field && !index {
            return true;
        }
    }
    false
}

/// The arguments between the parentheses, split at the commas of their own level.
fn arguments(inner: &[Token]) -> Vec<&[Token]> {
    let mut out = Vec::new();
    let (mut from, mut i) = (0, 0);
    while i < inner.len() {
        match punct(inner.get(i)) {
            Some('(' | '[' | '{') => i = close(inner, i),
            Some(',') => {
                out.push(&inner[from..i]);
                i += 1;
                from = i;
            }
            _ => i += 1,
        }
    }
    out.push(&inner[from..]);
    out
}

/// The source of the tokens, close enough to find the call again.
fn written(toks: &[Token]) -> String {
    let mut out = String::new();
    let mut word_before = false;
    for t in toks {
        match &t.tok {
            Tok::Ident(w) => {
                if word_before {
                    out.push(' ');
                }
                out.push_str(w);
            }
            Tok::PathSep => out.push_str("::"),
            Tok::Punct(',') => out.push_str(", "),
            Tok::Punct(c) => out.push(*c),
        }
        word_before = matches!(t.tok, Tok::Ident(_));
    }
    out
}

/// The calls of one file that are given a number or an `f32` constant as a size.
fn check(rel: &str, toks: &[Token], constants: &BTreeSet<String>, scope: Scope) -> Vec<Violation> {
    let mut out = Vec::new();
    for i in 0..toks.len() {
        let Some(name) = toks[i].ident() else {
            continue;
        };
        // A method after `.`, or a function after `::`.
        let called = i > 0
            && (punct(toks.get(i - 1)) == Some('.') || toks[i - 1].tok == Tok::PathSep)
            && punct(toks.get(i + 1)) == Some('(');
        let first = FIRST_ARGUMENTS.iter().find(|(n, _)| *n == name);
        let sizes = match (scope, first) {
            _ if DISTANCES.contains(&name) => usize::MAX,
            (Scope::Gallery, _) => continue,
            (Scope::View, Some((_, n))) => *n,
            (Scope::View, None) if EVERY_ARGUMENT.contains(&name) => usize::MAX,
            (Scope::View, None) => continue,
        };
        if !called {
            continue;
        }
        let end = close(toks, i + 1);
        let inner = &toks[i + 2..end.saturating_sub(1).max(i + 2)];
        let broken = arguments(inner).into_iter().take(sizes).any(|arg| {
            let constant = |t: &Token| t.ident().is_some_and(|w| constants.contains(w));
            has_number(arg) || arg.iter().any(constant)
        });
        if broken {
            let call = format!(".{name}({})", written(inner));
            out.push(Violation::at(rel, toks[i].line, call));
        }
    }
    out
}

/// The example whose distances come from the design layer too (`GAL-010`).
const GALLERY: &str = "examples/gallery";

/// Which sizes count in a file.
#[derive(Clone, Copy, PartialEq)]
enum Scope {
    /// Every size of a component.
    View,
    /// The distances; the sizes of its areas are the gallery's own.
    Gallery,
}

fn scope(file: &SourceFile) -> Option<Scope> {
    if file.rel.starts_with(GALLERY) {
        return Some(Scope::Gallery);
    }
    let view = file.rel.starts_with("src/view/")
        && !file.rel.starts_with("src/view/tokens/")
        && file.rel != "src/view/tokens.rs"
        && !file.rel.ends_with("/tests.rs")
        && !file.rel.contains("/tests/");
    view.then_some(Scope::View)
}

/// `no-literal-size`.
pub fn no_literal_size(ctx: &Ctx) -> Outcome {
    let (mut files, mut out) = ctx.sources()?;
    if !matches!(entry(&ctx.root, GALLERY), Entry::Missing) {
        let (gallery, problems) = ctx.sources_of(GALLERY)?;
        files.extend(gallery);
        out.extend(problems);
    }
    for wanted in [Scope::View, Scope::Gallery] {
        let files: Vec<(&str, Vec<Token>)> = files
            .iter()
            .filter(|f| scope(f) == Some(wanted))
            .map(|f| (f.rel.as_str(), without_tests(&f.tokens)))
            .collect();
        let constants: BTreeSet<String> = files.iter().flat_map(|(_, t)| constants(t)).collect();
        for (rel, toks) in &files {
            out.extend(check(rel, toks, &constants, wanted));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::{strip, tokens};

    fn found(source: &str) -> Vec<String> {
        found_in(source, Scope::View)
    }

    fn found_in(source: &str, scope: Scope) -> Vec<String> {
        let toks = without_tests(&tokens(&strip(source)));
        let constants = constants(&toks).collect();
        let all = check("a.rs", &toks, &constants, scope);
        all.into_iter().map(|v| v.message).collect()
    }

    #[test]
    fn numbers_and_constants_as_sizes_are_found() {
        assert_eq!(found("row().gap(4.0)"), [".gap(4.0)"]);
        assert_eq!(found("row().gap(0.5)"), [".gap(0.5)"]);
        assert_eq!(found("a.pl(f32::from(level) * 12.0)").len(), 1);
        assert_eq!(found("a.border(1.0, edge)").len(), 1);
        assert_eq!(found("a.focus_ring(width, -2.0, c)").len(), 1);
        assert_eq!(found("a.border_sides([0.0, 1.0, 0.0, 0.0], c)").len(), 1);
        assert_eq!(found("Curve::tween(0.2, easing)").len(), 1);
        assert_eq!(found("const PAD: [f32; 2] = x; a.px(PAD[0])").len(), 1);
        assert_eq!(found("const SIGN: f32 = x; a.radius(SIGN / two)").len(), 1);
    }

    #[test]
    fn in_the_gallery_only_distances_count() {
        let source =
            "const GAP: f32 = 8.0; a.gap(GAP / 2.0).px(4.0).radius(6.0).border(1.0, c).w(270.0)";
        assert_eq!(
            found_in(source, Scope::Gallery),
            [".gap(GAP/2.0)", ".px(4.0)"]
        );
    }

    #[test]
    fn a_clean_file_passes() {
        let clean = r#"
            row()
                .gap(space.related)
                .padding(0.0)
                .px(layout.space.s1)
                .pl(f32::from(level) * space.group)
                .py(pad.1)
                .m(sides[1])
                .border(shape.line, kit.c.border_base.alpha(0.5))
                .focus_ring(width, -width, c)
                .size(120.0, 32.0)
                .label("gap(4.0)"); // .gap(4.0)
            #[cfg(test)]
            mod tests {
                fn view() { col().padding(50.0); }
            }
        "#;
        assert_eq!(found(clean), Vec::<String>::new());
    }
}
