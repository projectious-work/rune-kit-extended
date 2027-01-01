//! A mind map as text: one line for each concept, deeper in than the one that it hangs on
//! (`diagram-texts`).

use std::collections::BTreeSet;
use std::ops::Range;

use super::super::notation::{MOST_NOTATION_BYTES, NotationError, quoted, quotes};
use super::super::parts::{Aid, NOT_DRAWN, Say, as_one, free, guide};
#[cfg(test)]
use super::super::parts::{helps, offered};
use super::{MOST_CONCEPTS, Mindmap};
use crate::model::base::{Id, MOST_AIDED, SourceHint, SourceOption};
use crate::model::graph::TreeItem;

/// A place where a word may be broken. It cannot be seen, so that it is written as `\-`.
const SOFT: char = '\u{AD}';
/// The signs before the lines of a list, as Markdown has them.
const LISTS: [char; 3] = ['-', '*', '+'];
/// How many columns a tab goes on at most.
const TAB: usize = 4;

const NOTHING: &str = "Write what stands in the middle, such as: Trip";
const LOOKS: &str = "Between the brackets can stand .quiet, detail=\"…\" and #name.";

const HINTS: [(&str, &str); 7] = [
    ("Trip", "the first line stands in the middle"),
    (
        "  Stay",
        "deeper in: it hangs on the line above that is less deep",
    ),
    ("  - Eat", "a list from elsewhere is read too"),
    ("  Tent {.quiet}", "paler, such as an idea for later"),
    (
        "  Hotel {detail=\"two nights\"}",
        "what is said about it besides its name",
    ),
    ("  Straw\\-berries", "the word may be broken here"),
    ("# note", "only for the reader"),
];

/// A line that names a concept.
struct Entry {
    /// How far in it stands.
    column: usize,
    name: String,
    id: Option<String>,
    quiet: bool,
    detail: Option<String>,
    at: std::ops::Range<usize>,
}

impl Mindmap {
    /// Reads a mind map from an indented list, such as an outline in Markdown or from another program:
    ///
    /// ```
    /// # use rune_kit_extended::model::drawing::Mindmap;
    /// let text = "
    /// Trip to Rome
    ///   Where to stay
    ///   What to see
    ///     Forum {.quiet}
    /// ";
    /// let map = Mindmap::parse(text)?;
    /// assert_eq!(map.concepts().items()[3].parent().unwrap().as_str(), "What to see");
    /// # Ok::<(), rune_kit_extended::model::drawing::NotationError>(())
    /// ```
    ///
    /// The identity of a concept is its name, with a number behind it where others have the same one, or
    /// what `{#name}` says.
    ///
    /// # Errors
    ///
    /// [`NotationError`] with the place and the reason.
    pub fn parse(text: &str) -> Result<Mindmap, NotationError> {
        let end = text.len()..text.len();
        if text.len() > MOST_NOTATION_BYTES {
            return Err(NotationError::new(end, "This text is too long."));
        }
        let mut entries = Vec::new();
        let mut from = 0;
        for line in text.split_inclusive('\n') {
            if let Some(entry) = entry(line, from)? {
                if entries.len() == MOST_CONCEPTS {
                    return Err(NotationError::new(entry.at, "Too many concepts."));
                }
                entries.push(entry);
            }
            from += line.len();
        }
        if entries.is_empty() {
            return Err(NotationError::new(end, NOTHING));
        }
        let mut taken = BTreeSet::new();
        for entry in &entries {
            if let Some(id) = &entry.id
                && !taken.insert(id.clone())
            {
                let words = "There is a concept with this name in brackets already.";
                return Err(NotationError::new(entry.at.clone(), words));
            }
        }
        let mut items = Vec::with_capacity(entries.len());
        let mut quiet = BTreeSet::new();
        // The way from the middle to the last concept, with the columns of all on it.
        let mut way: Vec<(usize, String)> = Vec::new();
        for entry in entries {
            let id = entry.id;
            let id = id.unwrap_or_else(|| free(&mut taken, &own_id(&entry.name)));
            while way
                .last()
                .is_some_and(|(column, _)| *column >= entry.column)
            {
                way.pop();
            }
            let mut item = TreeItem::new(&id, entry.name);
            match way.last() {
                Some((_, above)) => item = item.below(above),
                None if items.is_empty() => {}
                None => {
                    let words =
                        "Only one concept stands in the middle. Put spaces before this one.";
                    return Err(NotationError::new(entry.at, words));
                }
            }
            if let Some(detail) = entry.detail {
                item = item.detail(detail);
            }
            if entry.quiet {
                quiet.insert(id.clone());
            }
            items.push(item);
            way.push((entry.column, id));
        }
        let map = Mindmap::new(items).map_err(|_| NotationError::new(0..0, NOT_DRAWN))?;
        Ok(quiet.into_iter().fold(map, Mindmap::quiet))
    }

    /// The mind map as text, each concept before those that hang on it. [`Mindmap::parse`] reads it as the
    /// same one again, with the concepts in this order, which can be another one than that of the host. It refuses a text that is longer than
    /// [`MOST_NOTATION_BYTES`].
    pub fn write(&self) -> String {
        let tree = &self.concepts;
        let mut out = String::new();
        for (at, _) in self.outwards() {
            let item = &tree.items()[at];
            let id = item.id().as_str();
            out.push_str(&"  ".repeat(tree.level(at)));
            let name = escaped(item.name());
            if name.starts_with(LISTS) {
                out.push_str("- ");
            }
            out.push_str(&name);
            let mut looks = Vec::new();
            if own_id(item.name()) != id {
                let plain = !id.is_empty()
                    && !id.contains(|c: char| c.is_whitespace() || "}\"\\$".contains(c));
                looks.push(if plain {
                    format!("#{id}")
                } else {
                    format!("id={}", quotes(id))
                });
            }
            if self.quiet.contains(item.id()) {
                looks.push(".quiet".to_owned());
            }
            if let Some(detail) = item.second_line() {
                looks.push(format!("detail={}", quotes(detail)));
            }
            // Without a name there is no line.
            if !looks.is_empty() || name.is_empty() {
                // One more space would put a line without a name deeper in.
                if !name.is_empty() {
                    out.push(' ');
                }
                out.push_str(&format!("{{{}}}", looks.join(" ")));
            }
            out.push('\n');
        }
        out
    }

    /// The change of a text that hangs a concept, with all that hangs on it, on another one, after the user
    /// dropped it there: the bytes to replace, and by what. It becomes the last one there. `None` if one of
    /// them is not there, if it hangs there already, or if the other one hangs on it.
    pub fn moved_onto(text: &str, id: &Id, onto: &Id) -> Option<(Range<usize>, String)> {
        let map = Mindmap::parse(text).ok()?;
        let tree = map.concepts();
        // The concepts stand in the order of their lines.
        let number = |id: &Id| tree.items().iter().position(|item| item.id() == id);
        let (own, target) = (number(id)?, number(onto)?);
        let end = |of: usize| {
            let deeper =
                (of + 1..tree.items().len()).take_while(|at| tree.level(*at) > tree.level(of));
            deeper.last().unwrap_or(of)
        };
        let last = end(own);
        if tree.parent(own).is_none_or(|parent| parent == target) || (own..=last).contains(&target)
        {
            return None;
        }
        // Each line that names a concept, without its end.
        let (mut lines, mut from) = (Vec::new(), 0);
        for line in text.split_inclusive('\n') {
            if let Ok(Some(_)) = entry(line, from) {
                lines.push(from..from + line.trim_end_matches(['\n', '\r']).len());
            }
            from += line.len();
        }
        let space = |at: usize| {
            let line = &text[lines[at].clone()];
            let line = line.trim_start_matches('\u{feff}');
            &line[..line.len() - line.trim_start().len()]
        };
        // As deep as the last one there, or a little deeper than what it hangs on.
        let to = match tree.children(target).last() {
            Some(beside) => space(*beside).to_owned(),
            None if space(target).contains('\t') => format!("{}\t", space(target)),
            None => format!("{}  ", space(target)),
        };
        let block = lines[own].start..lines[last].end;
        let before = column(space(own));
        let lines_of = || text[block.clone()].lines();
        // Tabs stay tabs; where both are mixed, only spaces keep what stands below what.
        let tabs = |space: &str| space.chars().all(|c| c == '\t');
        let start = |line: &str| line.len() - line.trim_start().len();
        let tabs = tabs(&to) && lines_of().all(|line| tabs(&line[..start(line)]));
        let (sign, wide) = if tabs { ("\t", TAB) } else { (" ", 1) };
        let mut moved = String::new();
        for line in lines_of() {
            let content = line.trim_start();
            let deep = column(&to) + column(line).saturating_sub(before);
            let line = match content {
                "" => String::new(),
                _ => format!("{}{content}", sign.repeat(deep / wide)),
            };
            moved.push_str(&format!("\n{line}"));
        }
        let at = lines[end(target)].end;
        // The line goes with its end, or with the one before it if it is the last one.
        let behind = text[block.end..].find('\n').map(|n| block.end + n + 1);
        let gone = match behind {
            Some(behind) => block.start..behind,
            None => text[..block.start].rfind('\n')?..block.end,
        };
        let changes = if gone.start < at && at < gone.end {
            // It stays where it is, and only stands less deep.
            vec![(block, moved[1..].to_owned())]
        } else {
            vec![(at..at, moved), (gone, String::new())]
        };
        let change = as_one(text, changes)?;
        let mut next = text.to_owned();
        next.replace_range(change.0.clone(), &change.1);
        Mindmap::parse(&next).ok().map(|_| change)
    }

    /// What can stand at the byte `caret` of the text of a mind map: where a new line begins, and what a
    /// concept can have. `say` gives the details in the language of the user, such as
    /// [`DrawingMessages::say`](crate::view::messages::DrawingMessages::say).
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        let Some(before) = text.get(..caret).filter(|_| text.len() <= MOST_AIDED) else {
            return Vec::new();
        };
        let from = before.rfind('\n').map_or(0, |at| at + 1);
        let line = &before[from..];
        let rest = text[caret..].split('\n').next().unwrap_or_default();
        if line.trim_start().starts_with('#') || !rest.trim().is_empty() {
            return Vec::new();
        }
        let mut aid = Aid::new(text, caret..caret, caret, say);
        if line.trim().is_empty() {
            let own = column(line);
            let way = way(&before[..from]);
            let Some((deepest, name)) = way.last() else {
                aid.put("Trip", "what stands in the middle", "Trip", 0);
                return aid.out;
            };
            // From the last concept outwards; the middle has none beside it.
            let mut places: Vec<_> = way
                .iter()
                .skip(1)
                .rev()
                .map(|(c, name)| (*c, name.clone(), "beside this concept"))
                .collect();
            places.insert(
                places.len().min(1),
                (deepest + 2, format!("{name} ›"), "a branch of this concept"),
            );
            for (column, label, detail) in places {
                if column > own {
                    let insert = " ".repeat(column - own);
                    let detail = say(detail);
                    aid.out
                        .push(SourceOption::new(label, detail, caret..caret, insert));
                }
            }
            return aid.out;
        }
        let Some(open) = opened(line) else {
            aid.put(
                "{.quiet}",
                "paler, such as an idea for later",
                "{.quiet}",
                0,
            );
            aid.put(
                "{detail=…}",
                "what is said about it besides its name",
                "{detail=\"\"}",
                2,
            );
            return aid.out;
        };
        let looks = &line[open + 1..];
        // Within a text in quotes, or behind the brackets.
        if looks.contains('}') || looks.matches('"').count() % 2 == 1 {
            return Vec::new();
        }
        let mut spaces = looks.char_indices().rev();
        let space = spaces.find(|(_, c)| c.is_whitespace());
        let start = space.map_or(0, |(at, c)| at + c.len_utf8());
        aid.typed = from + open + 1 + start..caret;
        for (label, detail, insert, back) in [
            (".quiet", "paler, such as an idea for later", ".quiet", 0),
            (
                "detail=",
                "what is said about it besides its name",
                "detail=\"\"",
                1,
            ),
        ] {
            if !looks[..start].contains(label) {
                let made = SourceOption::new(label, say(detail), aid.typed.clone(), insert);
                aid.out.push(made.back(back));
            }
        }
        aid.out.push(SourceOption::new(
            "}",
            say("the end of the brackets"),
            caret..caret,
            "}",
        ));
        aid.out
    }

    /// How a mind map is written, for the help beside its text.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        guide(&HINTS, say)
    }
}

/// The identity that a name gives.
fn own_id(name: &str) -> String {
    let id: String = name.chars().filter(|c| *c != SOFT).collect();
    if id.is_empty() { "concept".into() } else { id }
}

/// The columns and names on the way from the middle to the last concept of a text.
fn way(text: &str) -> Vec<(usize, String)> {
    let mut way: Vec<(usize, String)> = Vec::new();
    for line in text.split_inclusive('\n') {
        // A line with a mistake does not hide the others.
        let Ok(Some(entry)) = entry(line, 0) else {
            continue;
        };
        while way
            .last()
            .is_some_and(|(column, _)| *column >= entry.column)
        {
            way.pop();
        }
        way.push((entry.column, own_id(&entry.name)));
    }
    way
}

/// How far in the first letter of a line stands.
fn column(line: &str) -> usize {
    let space = line.chars().take_while(|c| c.is_whitespace());
    space.fold(0, |at, c| {
        if c == '\t' {
            (at / TAB + 1) * TAB
        } else {
            at + 1
        }
    })
}

/// The byte of the bracket that begins what a concept has besides its name.
fn opened(line: &str) -> Option<usize> {
    let mut letters = line.char_indices();
    while let Some((at, c)) = letters.next() {
        match c {
            '\\' => drop(letters.next()),
            '{' => return Some(at),
            _ => {}
        }
    }
    None
}

/// Reads a line that begins at the byte `from`; none if it is empty or a comment.
fn entry(line: &str, from: usize) -> Result<Option<Entry>, NotationError> {
    let whole = line.len();
    let line = line.trim_start_matches('\u{feff}');
    let from = from + whole - line.len();
    let content = line.trim_start();
    let column = column(line);
    let mut start = line.len() - content.len();
    if content.is_empty() || content.starts_with('#') {
        return Ok(None);
    }
    if content.starts_with(LISTS) && content[1..].starts_with([' ', '\t']) {
        start += content.len() - content[1..].trim_start().len();
        if line[start..].is_empty() {
            return Ok(None);
        }
    }
    let line = line.trim_end_matches(['\n', '\r']);
    let open = opened(line).unwrap_or(line.len());
    let mut entry = Entry {
        column,
        name: name(&line[start.min(open)..open]),
        id: None,
        quiet: false,
        detail: None,
        at: from + start..from + line.trim_end().len(),
    };
    if open < line.len() {
        looks(line, open + 1, from, &mut entry)?;
    }
    Ok(Some(entry))
}

/// What stands between the brackets, from the byte `at` of the line on.
fn looks(line: &str, mut at: usize, from: usize, entry: &mut Entry) -> Result<(), NotationError> {
    let fail = |at: std::ops::Range<usize>, words| {
        Err(NotationError::new(from + at.start..from + at.end, words))
    };
    loop {
        let rest = &line[at..];
        at += rest.len() - rest.trim_start().len();
        let rest = &line[at..];
        if let Some(behind) = rest.strip_prefix('}') {
            let at = at + 1 + behind.len() - behind.trim_start().len();
            return if behind.trim().is_empty() {
                Ok(())
            } else {
                fail(
                    at..line.trim_end().len(),
                    "Nothing can stand behind the brackets.",
                )
            };
        }
        if rest.is_empty() {
            return fail(at..at, "Nothing closes this bracket.");
        }
        let texts = [("id=\"", true), ("detail=\"", false)];
        if let Some((key, is_id)) = texts.into_iter().find(|(key, _)| rest.starts_with(key)) {
            let begin = at;
            at += key.len() - 1;
            let text = quoted(line, &mut at, from)?;
            let place = if is_id {
                &mut entry.id
            } else {
                &mut entry.detail
            };
            if place.replace(text).is_some() {
                return fail(begin..at, "This stands in the line already.");
            }
            continue;
        }
        let ends = |c: char| c.is_whitespace() || c == '}';
        let word = &rest[..rest.find(ends).unwrap_or(rest.len())];
        match word.strip_prefix('#') {
            Some(id) if !id.is_empty() && entry.id.is_none() => entry.id = Some(id.to_owned()),
            _ if word == ".quiet" => entry.quiet = true,
            _ => return fail(at..at + word.len(), LOOKS),
        }
        at += word.len();
    }
}

/// Reads a name with its signs.
fn name(written: &str) -> String {
    let mut out = String::with_capacity(written.len());
    // What stays when the spaces at the end go.
    let mut keep = 0;
    let mut letters = written.chars();
    while let Some(c) = letters.next() {
        let letter = if c == '\\' { letters.next() } else { None };
        out.push(match letter {
            Some('-') => SOFT,
            Some('n') => '\n',
            Some('r') => '\r',
            Some(letter) => letter,
            None => c,
        });
        if letter.is_some() || !c.is_whitespace() {
            keep = out.len();
        }
    }
    out.truncate(keep);
    out
}

/// Writes a name so that [`name`] reads it again.
fn escaped(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let last = name.trim_end().len();
    let first = name.len() - name.trim_start().len();
    for (at, c) in name.char_indices() {
        match c {
            SOFT => out.push_str("\\-"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\\' | '{' => out.extend(['\\', c]),
            '#' | '\u{feff}' if at == 0 => out.extend(['\\', c]),
            _ if c.is_whitespace() && (at < first || at >= last) => out.extend(['\\', c]),
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "Garden\n  Spring\n    - Roses {.quiet detail=\"in \\\"March\\\"\"}\n\t* Straw\\-berries\n# note\n  Autumn {#fall}\n    Roses\n";

    #[test]
    fn a_concept_goes_to_another_one_with_what_hangs_on_it() {
        let after = |text: &str, id: &str, onto: &str| {
            let (range, with) = Mindmap::moved_onto(text, &Id::new(id), &Id::new(onto))?;
            let mut text = text.to_owned();
            text.replace_range(range, &with);
            Some(text)
        };
        let text = "T\n  A\n    a\n      deep\n  # note\n  B\n    b\n  C";
        for (id, onto, then) in [
            (
                "a",
                "B",
                "T\n  A\n  # note\n  B\n    b\n    a\n      deep\n  C",
            ),
            (
                "A",
                "C",
                "T\n  # note\n  B\n    b\n  C\n    A\n      a\n        deep",
            ),
            (
                "C",
                "b",
                "T\n  A\n    a\n      deep\n  # note\n  B\n    b\n      C",
            ),
            (
                "deep",
                "T",
                "T\n  A\n    a\n  # note\n  B\n    b\n  C\n  deep",
            ),
            (
                "deep",
                "A",
                "T\n  A\n    a\n    deep\n  # note\n  B\n    b\n  C",
            ),
        ] {
            assert_eq!(after(text, id, onto).as_deref(), Some(then), "{id} {onto}");
        }
        // Neither the middle, nor to where it hangs, nor on itself.
        for (id, onto) in [
            ("T", "A"),
            ("A", "T"),
            ("A", "deep"),
            ("A", "A"),
            ("x", "A"),
        ] {
            assert_eq!(after(text, id, onto), None, "{id} {onto}");
        }
        // Those before it can stand deeper than the last one.
        let uneven = "T\n\tA\n\t\t\ta\n\t\tb\n\tB\n";
        let moved = after(uneven, "B", "A").unwrap();
        assert_eq!(moved, "T\n\tA\n\t\t\ta\n\t\tb\n\t\tB\n");
    }

    #[test]
    fn an_outline_is_read_and_written() {
        let map = Mindmap::parse(TEXT).unwrap();
        let shown: Vec<_> = map
            .concepts()
            .items()
            .iter()
            .map(|i| (i.id().as_str(), i.parent().map_or("", |p| p.as_str())))
            .collect();
        let expected = [
            ("Garden", ""),
            ("Spring", "Garden"),
            ("Roses", "Spring"),
            ("Strawberries", "Spring"),
            ("fall", "Garden"),
            ("Roses 2", "fall"),
        ];
        assert_eq!(shown, expected);
        assert_eq!(
            map.concepts().items()[2].second_line(),
            Some("in \"March\"")
        );
        assert_eq!(map.concepts().items()[3].name(), "Straw\u{AD}berries");
        assert_eq!(
            Mindmap::parse(&map.write()).unwrap(),
            map,
            "{}",
            map.write()
        );
    }

    #[test]
    fn every_name_comes_back() {
        let names = [
            "",
            " a ",
            "- b",
            "-",
            "#c",
            "# c",
            "{x}",
            "\\-",
            "a\nb\r",
            "\u{a0}",
            "\u{feff}x",
            "+ y",
            "é\\",
            "\u{AD}",
            "1. z",
        ];
        for id in ["", "a b", "}\"", "$x$", "\\", "ok", "#", "a\nb"] {
            for name in names {
                let items = vec![
                    TreeItem::new("top", "top"),
                    TreeItem::new(id, name).below("top").detail(name),
                    TreeItem::new("last", name).below(id),
                ];
                let map = Mindmap::new(items).unwrap().quiet("last");
                let text = map.write();
                assert_eq!(Mindmap::parse(&text).as_ref(), Ok(&map), "{text}");
            }
        }
    }

    #[test]
    fn a_concept_without_a_name_stays_at_its_place() {
        let text = "a\n  b\n  {id=\"x\"}\n    c\n";
        let map = Mindmap::parse(text).unwrap();
        assert_eq!(map.concepts().items()[2].parent().unwrap().as_str(), "a");
        assert_eq!(Mindmap::parse(&map.write()).unwrap(), map);
    }

    #[test]
    fn letters_of_several_bytes_keep_the_places() {
        // A space that is longer than a byte stands before the caret.
        let text = "a {\u{a0}x";
        assert!(!Mindmap::suggest(text, text.len(), &str::to_owned).is_empty());
        let error = Mindmap::parse("\u{feff}a{").unwrap_err();
        assert_eq!(error.at, 5..5);
    }

    #[test]
    fn mistakes_say_where_they_are() {
        for (text, wrong) in [
            ("", ""),
            ("a\nb", "b"),
            ("  a\n b", "b"),
            ("a {", ""),
            ("a {.loud}", ".loud"),
            ("a {#}", "#"),
            ("a {.quiet} b", "b"),
            ("a {detail=\"x", "\"x"),
            ("a {id=\"x\" id=\"y\"}", "id=\"y\""),
            ("a {#x}\n b {#x}", "b {#x}"),
        ] {
            let error = Mindmap::parse(text).unwrap_err();
            assert_eq!(&text[error.at.clone()], wrong, "{text}: {error}");
        }
        let many = format!("a\n{}", " b\n".repeat(MOST_CONCEPTS));
        assert!(Mindmap::parse(&many).is_err());
        assert!(Mindmap::parse(&"a".repeat(MOST_NOTATION_BYTES + 1)).is_err());
    }

    #[test]
    fn the_options_follow_the_line() {
        let at = |marked: &str| offered(marked, Mindmap::suggest);
        assert_eq!(at("¦"), ["Trip"]);
        assert_eq!(at("a\n¦"), ["a ›"]);
        assert_eq!(at("a\n  b\n    c\n¦"), ["c", "c ›", "b"]);
        assert_eq!(at("a\n  b\n    c\n  ¦"), ["c", "c ›"]);
        assert_eq!(at("a¦"), ["{.quiet}", "{detail=…}"]);
        assert_eq!(at("a {.quiet ¦"), ["detail=", "}"]);
        assert!(at("# a¦").is_empty() && at("a {detail=\"x¦").is_empty() && at("a¦b").is_empty());
    }

    #[test]
    fn every_option_and_line_of_the_help_can_be_read() {
        helps(
            TEXT,
            |line| {
                format!(
                    "Top\n{}{line}",
                    if line.starts_with(' ') { "" } else { "  " }
                )
            },
            Mindmap::suggest,
            Mindmap::hints,
            |text| Mindmap::parse(text).map(drop),
        );
    }
}
