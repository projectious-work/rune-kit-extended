//! The labels of the works that a text cites, and their order.

use std::collections::{BTreeSet, HashMap};

use super::accents::folded;
use super::entry::{Bibliography, Entry};
use super::names::Person;
use super::style::{CitationLabel, CitationStyle, CitationWords};

/// The people whom a citation names: the authors, else the editors.
pub(super) fn makers<'a>(works: &'a Bibliography, entry: &'a Entry) -> (&'a [Person], bool) {
    if entry.authors.is_empty() {
        works.editors(entry)
    } else {
        (&entry.authors, entry.others[0])
    }
}

/// The names of the people for the order; more of them never matter.
const NAMES: usize = 20;
/// The most letters of a title that stands for the names, and of a name in a citation.
const SHORT: usize = 60;

/// The first letters of a text; a longer one ends at a word where it can.
pub(super) fn cut(text: &str, letters: usize) -> String {
    let Some((end, _)) = text.char_indices().nth(letters) else {
        return text.into();
    };
    let start = &text[..end];
    let word = start.rfind(' ').filter(|at| *at > end / 2);
    format!("{}…", start[..word.unwrap_or(end)].trim_end())
}

fn sort_key(works: &Bibliography, entry: &Entry) -> (String, i32, String) {
    let title = folded(&cut(entry.field("title").unwrap_or(entry.key()), 200));
    let people = makers(works, entry).0.iter().take(NAMES);
    let people = people.map(|p| format!("{}\u{1}{}", folded(&p.family), folded(&p.given)));
    let people = people.collect::<Vec<_>>().join("\u{2}");
    let names = if people.is_empty() {
        title.clone()
    } else {
        people
    };
    (names, works.date(entry).year.unwrap_or(i32::MAX), title)
}

/// The places of `entries` in the order by name.
pub(super) fn by_name(works: &Bibliography, entries: &[&Entry]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..entries.len()).collect();
    order.sort_by_cached_key(|at| sort_key(works, entries[*at]));
    order
}

/// The label of a work.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Label {
    /// Who made it, short.
    pub(super) names: String,
    /// When, with a letter where two works would look the same.
    pub(super) year: String,
    /// What stands in square brackets: the number or the letters; empty for names and years.
    pub(super) mark: String,
}

/// `a`, `b`, …, `z`, `aa`, …
pub(super) fn letter(mut at: usize) -> String {
    let mut out = Vec::new();
    loop {
        out.push(char::from(b'a' + u8::try_from(at % 26).unwrap_or(0)));
        if at < 26 {
            break;
        }
        at = at / 26 - 1;
    }
    out.iter().rev().collect()
}

/// Family names that belong to several people among the cited works.
fn shared<'a>(works: &'a Bibliography, entries: &[&'a Entry]) -> BTreeSet<String> {
    let mut given: HashMap<String, BTreeSet<String>> = HashMap::new();
    for entry in entries {
        if let Some(first) = makers(works, entry).0.first() {
            let own = given.entry(first.short()).or_default();
            own.extend(first.given.chars().next().map(String::from));
        }
    }
    let several = given.into_iter().filter(|(_, given)| given.len() > 1);
    several.map(|(family, _)| family).collect()
}

fn names(
    (people, more): (&[Person], bool),
    entry: &Entry,
    shared: &BTreeSet<String>,
    style: &CitationStyle,
    words: &CitationWords,
) -> String {
    let short = |person: &Person| {
        let short = person.short();
        if shared.contains(&short) && !person.given.is_empty() {
            let initials = person.initials();
            let first = initials.split(' ').next().unwrap_or_default();
            return cut(&format!("{first} {short}"), SHORT);
        }
        cut(&short, SHORT)
    };
    let most = style.names_in_text.max(1);
    match people {
        [] => {
            let title = entry.field("shorttitle").or(entry.field("title"));
            cut(title.unwrap_or(entry.key()), SHORT)
        }
        [one] if !more => short(one),
        [first, ..] if more || people.len() > most => format!("{} {}", short(first), words.others),
        [first @ .., last] => {
            let first = first.iter().map(short).collect::<Vec<_>>().join(", ");
            format!("{first} {} {}", words.and, short(last))
        }
    }
}

/// The letters of a work, such as `Knu84` or `KLR90`.
fn letters((people, more): (&[Person], bool), entry: &Entry, year: Option<i32>) -> String {
    let big = |text: &str, count: usize| -> String {
        let letters = text.chars().filter(|c| c.is_alphanumeric());
        letters.take(count).collect()
    };
    let mut out = match people {
        [] => big(entry.field("title").unwrap_or(entry.key()), 3),
        [one] => big(&one.family, 3),
        _ => {
            let some = people.iter().take(3).map(|p| big(&p.family, 1));
            some.collect()
        }
    };
    if more || people.len() > 3 {
        out.push('+');
    }
    if let Some(year) = year {
        out.push_str(&format!("{:02}", year.rem_euclid(100)));
    }
    out
}

/// The labels of works in the order of their list.
pub(super) fn labels(
    works: &Bibliography,
    entries: &[&Entry],
    style: &CitationStyle,
    words: &CitationWords,
) -> Vec<Label> {
    let shared = shared(works, entries);
    let mut out: Vec<Label> = Vec::with_capacity(entries.len());
    for (at, entry) in entries.iter().enumerate() {
        let people = makers(works, entry);
        let date = works.date(entry);
        let year = if date.is_empty() {
            words.no_date.clone()
        } else {
            cut(&date.shown, SHORT)
        };
        out.push(Label {
            names: names(people, entry, &shared, style, words),
            year,
            mark: match style.label {
                CitationLabel::Number => (at + 1).to_string(),
                CitationLabel::AuthorYear => String::new(),
                CitationLabel::Letters => letters(people, entry, date.year),
            },
        });
    }
    // Works that look the same get a letter, in the order of the list.
    let same = |label: &Label| match style.label {
        CitationLabel::Number => String::new(),
        CitationLabel::AuthorYear => format!("{}\u{1}{}", label.names, label.year),
        CitationLabel::Letters => label.mark.clone(),
    };
    if style.label == CitationLabel::Number {
        return out;
    }
    let mut counts: HashMap<String, usize> = HashMap::new();
    for label in &out {
        *counts.entry(same(label)).or_default() += 1;
    }
    let mut next: HashMap<String, usize> = HashMap::new();
    for label in &mut out {
        let name = same(label);
        if counts.get(&name).is_none_or(|count| *count < 2) {
            continue;
        }
        let at = next.entry(name).or_default();
        let end = letter(*at);
        *at += 1;
        if style.label == CitationLabel::Letters {
            label.mark.push_str(&end);
        } else if label.year.ends_with(|c: char| c.is_ascii_digit()) {
            label.year.push_str(&end);
        } else {
            label.year.push_str(&format!("-{end}"));
        }
    }
    out
}
