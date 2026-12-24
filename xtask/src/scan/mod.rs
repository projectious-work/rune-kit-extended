//! Textual scanning of Rust source (`scan` in the specification): the paths that the source names.

mod lex;

pub use lex::{Tok, Token, strip, tokens};

/// A path found in the source: its segments and the line of its first segment. `absolute` is set
/// for paths that begin with `::`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Path {
    /// The segments, such as `["crate", "view", "grid"]`.
    pub segments: Vec<String>,
    /// The line of the first segment.
    pub line: usize,
    /// Whether the path began with `::`.
    pub absolute: bool,
    /// Whether the path ends in `::{`, a grouped import.
    pub grouped: bool,
    /// Whether the path ends in `::*`, or is a `*` inside a group, a glob import.
    pub glob: bool,
}

/// All maximal paths `a::b::c` in the tokens. A path does not start after `::` or `.`, so that
/// `x.canvas` and `a::b` yield no extra paths. Groups `a::{b, c::d}` expand to `a::b` and `a::c::d`.
pub fn paths(toks: &[Token]) -> Vec<Path> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < toks.len() {
        // Keywords and the names of lifetimes, as in `&'a ::std::fs::File`, begin no path.
        let lifetime = toks[i].ident().is_some() && before(toks, i, 1) == Some(&Tok::Punct('\''));
        if lifetime || toks[i].ident().is_some_and(is_keyword) {
            i += 1;
            continue;
        }
        let starts_absolute = toks[i].tok == Tok::PathSep && !follows_segment(toks, i);
        let start = if starts_absolute { i + 1 } else { i };
        if (starts_absolute || !continues_something(toks, i))
            && toks.get(start).and_then(Token::ident).is_some()
        {
            let (end, found) = collect_path(toks, start, Vec::new(), starts_absolute);
            out.extend(found);
            i = end.max(i + 1);
        } else {
            i += 1;
        }
    }
    out
}

/// The token `back` places before `i`.
fn before(toks: &[Token], i: usize, back: usize) -> Option<&Tok> {
    i.checked_sub(back).map(|p| &toks[p].tok)
}

/// Whether the `::` at `i` continues a path, so that it does not begin an absolute one. The name of
/// a lifetime is not a segment.
fn follows_segment(toks: &[Token], i: usize) -> bool {
    match before(toks, i, 1) {
        Some(Tok::Ident(w)) => !is_keyword(w) && before(toks, i, 2) != Some(&Tok::Punct('\'')),
        // `Vec<u8>::new`, but not the arrows of `-> ::std::fs::File` and `_ => ::std::process::exit`.
        Some(Tok::Punct('>')) => !matches!(before(toks, i, 2), Some(Tok::Punct('-' | '='))),
        _ => false,
    }
}

/// Whether the name at `i` is a later segment of a path or a member after `.`. It is neither after
/// the `..` of a range or struct update, as in `0..std::thread::available_parallelism()`, nor after
/// the `>` that compares with an absolute path, as in `a > ::std::process::id()`.
fn continues_something(toks: &[Token], i: usize) -> bool {
    match before(toks, i, 1) {
        Some(Tok::PathSep) => before(toks, i, 2) != Some(&Tok::Punct('>')),
        Some(Tok::Punct('.')) => before(toks, i, 2) != Some(&Tok::Punct('.')),
        _ => false,
    }
}

/// Keywords that cannot be a segment of a path, so that `use ::std::fs` is the absolute path
/// `::std::fs` and not a path that begins with `use`. `crate`, `self`, `super` and `Self` are
/// segments.
fn is_keyword(word: &str) -> bool {
    matches!(
        word,
        "use"
            | "pub"
            | "in"
            | "as"
            | "return"
            | "let"
            | "mut"
            | "const"
            | "static"
            | "if"
            | "else"
            | "match"
            | "while"
            | "for"
            | "loop"
            | "impl"
            | "dyn"
            | "where"
            | "break"
            | "continue"
            | "move"
            | "ref"
            | "unsafe"
            | "async"
            | "await"
            | "fn"
            | "struct"
            | "enum"
            | "trait"
            | "type"
            | "mod"
            | "extern"
    )
}

/// Collects the path that starts at `start` with the given prefix, expanding groups. Returns the
/// index after the path and the paths found.
fn collect_path(
    toks: &[Token],
    start: usize,
    prefix: Vec<String>,
    absolute: bool,
) -> (usize, Vec<Path>) {
    let line = toks[start].line;
    let mut segs = prefix;
    let mut i = start;
    while let Some(name) = toks.get(i).and_then(Token::ident) {
        segs.push(name.to_string());
        if toks.get(i + 1).map(|t| &t.tok) != Some(&Tok::PathSep) {
            return (
                i + 1,
                vec![Path {
                    segments: segs,
                    line,
                    absolute,
                    grouped: false,
                    glob: false,
                }],
            );
        }
        i += 2;
    }
    if toks.get(i).map(|t| &t.tok) == Some(&Tok::Punct('*')) {
        return (
            i + 1,
            vec![Path {
                segments: segs,
                line,
                absolute,
                grouped: false,
                glob: true,
            }],
        );
    }
    if toks.get(i).map(|t| &t.tok) == Some(&Tok::Punct('{')) {
        let mut found = vec![Path {
            segments: segs.clone(),
            line,
            absolute,
            grouped: true,
            glob: false,
        }];
        let end = collect_group(toks, i + 1, &segs, absolute, &mut found);
        return (end, found);
    }
    (
        i,
        vec![Path {
            segments: segs,
            line,
            absolute,
            grouped: false,
            glob: false,
        }],
    )
}

/// Collects the paths of the group whose `{` is just before `i`, each with `prefix`. Returns the
/// index after the closing `}`.
fn collect_group(
    toks: &[Token],
    mut i: usize,
    prefix: &[String],
    absolute: bool,
    found: &mut Vec<Path>,
) -> usize {
    while i < toks.len() && toks[i].tok != Tok::Punct('}') {
        if toks[i].tok == Tok::Punct('*') {
            found.push(Path {
                segments: prefix.to_vec(),
                line: toks[i].line,
                absolute,
                grouped: false,
                glob: true,
            });
            i += 1;
        } else if toks[i].tok == Tok::Punct('{') {
            i = collect_group(toks, i + 1, prefix, absolute, found);
        } else if toks[i].ident() == Some("as") {
            // The alias after `as` names nothing that is used.
            i += 2;
        } else if toks[i].ident().is_some() {
            let (end, inner) = collect_path(toks, i, prefix.to_vec(), absolute);
            found.extend(inner);
            i = end;
        } else {
            i += 1;
        }
    }
    i + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn segs(src: &str) -> Vec<Vec<String>> {
        paths(&tokens(&strip(src)))
            .into_iter()
            .filter(|p| !p.grouped)
            .map(|p| p.segments)
            .collect()
    }

    #[test]
    fn globs_are_marked() {
        let globs = |src: &str| -> Vec<Vec<String>> {
            paths(&tokens(&strip(src)))
                .into_iter()
                .filter(|p| p.glob)
                .map(|p| p.segments)
                .collect()
        };
        assert_eq!(globs("pub use rune::a::*;"), vec![vec!["rune", "a"]]);
        assert_eq!(
            globs("pub use rune_kit::{self, *};"),
            vec![vec!["rune_kit"]]
        );
        assert_eq!(
            globs("use a::{b::{c, *}, d};"),
            vec![vec!["a".to_string(), "b".into()]]
        );
        assert!(globs("let x = a * b;").is_empty());
    }

    #[test]
    fn paths_are_maximal_and_groups_expand() {
        assert_eq!(
            segs("use crate::view::grid::X;"),
            vec![vec!["crate", "view", "grid", "X"]]
        );
        let abs = paths(&tokens(&strip("use ::std::{fs};")));
        assert!(
            abs.iter()
                .any(|p| p.absolute && p.segments == ["std", "fs"]),
            "a keyword is no segment: {abs:?}"
        );
        let g = segs("use super::{grid, charts::{A, B}};");
        assert!(g.contains(&vec!["super".into(), "grid".into()]), "{g:?}");
        assert!(
            g.contains(&vec!["super".into(), "charts".into(), "B".into()]),
            "{g:?}"
        );
        assert!(
            !segs("x.canvas()").contains(&vec!["canvas".to_string()]),
            "method after dot is no path start"
        );
        let abs = paths(&tokens(&strip("let a = ::rune::Kit;")));
        assert!(
            abs.iter()
                .any(|p| p.absolute && p.segments == ["rune", "Kit"]),
            "{abs:?}"
        );
    }
}
