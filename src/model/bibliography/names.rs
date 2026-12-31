//! The names of people and organizations.

use super::latex::plain;

/// Somebody who wrote or edited a work.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Person {
    /// The family name, or the whole name of an organization.
    pub family: String,
    /// The given names; empty for an organization.
    pub given: String,
    /// The words before the family name, such as `van der`.
    pub particle: String,
    /// What follows the name, such as `Jr.`.
    pub suffix: String,
}

/// The parts of a value between a separator that stands outside of braces.
fn parts(value: &str, separates: impl Fn(&str) -> Option<usize>) -> Vec<&str> {
    let (mut out, mut depth, mut start, mut at) = (Vec::new(), 0_usize, 0, 0);
    while let Some(c) = value[at..].chars().next() {
        match c {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            _ if depth == 0 => {
                if let Some(length) = separates(&value[at..]) {
                    out.push(&value[start..at]);
                    at += length;
                    start = at;
                    continue;
                }
            }
            _ => {}
        }
        at += c.len_utf8();
    }
    out.push(&value[start..]);
    out
}

/// The length of a space with ` and ` or, for words, of any space.
fn conjunction(rest: &str) -> Option<usize> {
    let inner = rest.trim_start_matches(|c: char| c.is_ascii_whitespace());
    let word = inner.get(..3)?.eq_ignore_ascii_case("and");
    let ends = inner[3..].starts_with(|c: char| c.is_ascii_whitespace());
    // The space after the word stays, so that `and and` is seen too.
    (word && ends && inner.len() < rest.len()).then(|| rest.len() - inner.len() + 3)
}

fn space(rest: &str) -> Option<usize> {
    let next = rest.chars().next()?;
    (next.is_whitespace() || next == '~').then(|| next.len_utf8())
}

/// Whether a word starts with a small letter, outside of braces. Of a command, the letter that it makes
/// counts, not its name.
fn is_small(word: &str) -> bool {
    let mut letters = word.chars();
    let first = letters.find(|c| c.is_alphabetic() || matches!(c, '{' | '\\'));
    if first == Some('\\') {
        let letter = plain(word).chars().find(|c| c.is_alphabetic());
        return letter.is_some_and(char::is_lowercase);
    }
    first.is_some_and(char::is_lowercase)
}

fn joined(words: &[&str]) -> String {
    plain(&words.join(" "))
}

/// The people of a field, and whether it ends with `and others`.
pub(super) fn people(value: &str, most: usize) -> (Vec<Person>, bool) {
    // `parts` looks for the word at each space, so a run of spaces must be short.
    let value = value.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
    let names = parts(&value, conjunction);
    let mut others = names.len() > most;
    let mut people = Vec::new();
    for name in names.into_iter().take(most) {
        if name.trim().eq_ignore_ascii_case("others") {
            others = true;
        } else {
            let person = Person::written(name);
            people.extend((!person.family.is_empty()).then_some(person));
        }
    }
    (people, others)
}

impl Person {
    /// A person with a given and a family name.
    pub fn new(given: impl Into<String>, family: impl Into<String>) -> Person {
        Person {
            family: family.into(),
            given: given.into(),
            ..Person::default()
        }
    }

    /// An organization, whose name has no parts.
    pub fn organization(name: impl Into<String>) -> Person {
        Person::new("", name)
    }

    /// Reads a name in the notation of BibTeX: `Given Family`, `Family, Given` or
    /// `Family, Suffix, Given`. Small words before the family name belong to it, and braces hold an
    /// organization together.
    pub fn written(name: &str) -> Person {
        let name = name.trim();
        let commas = parts(name, |rest| rest.starts_with(',').then_some(1));
        let words = |part: &'_ str| -> Vec<String> {
            let words = parts(part, space).into_iter();
            words.filter(|w| !w.is_empty()).map(str::to_owned).collect()
        };
        let first = words(commas.first().copied().unwrap_or_default());
        let first: Vec<&str> = first.iter().map(String::as_str).collect();
        let last = first.len().saturating_sub(1);
        if commas.len() > 1 {
            // Up to the last small word before the family name.
            let small = first[..last].iter().rposition(|w| is_small(w));
            let from = small.map_or(0, |at| at + 1);
            let (suffix, given) = match &commas[1..] {
                [suffix, given, ..] => (*suffix, *given),
                [given] => ("", *given),
                [] => ("", ""),
            };
            return Person {
                particle: joined(&first[..from]),
                family: joined(&first[from..]),
                given: plain(given),
                suffix: plain(suffix),
            };
        }
        let small = first[..last].iter().position(|w| is_small(w));
        let given = small.unwrap_or(last);
        let from = first[..last].iter().rposition(|w| is_small(w));
        let from = from.map_or(given, |at| at + 1);
        Person {
            given: joined(&first[..given]),
            particle: joined(&first[given..from]),
            family: joined(&first[from..]),
            suffix: String::new(),
        }
    }

    /// The family name with the words before it.
    pub fn short(&self) -> String {
        spaced(&[&self.particle, &self.family])
    }

    /// The first letters of the given names, such as `J.-P.`.
    pub fn initials(&self) -> String {
        let mut out = String::new();
        for name in self.given.split(' ').filter(|name| !name.is_empty()) {
            if !out.is_empty() {
                out.push(' ');
            }
            let halves = name.split('-').filter_map(|half| half.chars().next());
            let halves = halves.map(|letter| format!("{letter}."));
            out.push_str(&halves.collect::<Vec<_>>().join("-"));
        }
        out
    }

    /// The whole name, with the family name first if `inverted`.
    pub(super) fn whole(&self, inverted: bool, initials: bool) -> String {
        let given = if initials {
            self.initials()
        } else {
            self.given.clone()
        };
        let short = self.short();
        let after = [&self.suffix, &given].map(|part| part.trim().to_owned());
        if inverted {
            let parts = std::iter::once(short).chain(after);
            return parts
                .filter(|p| !p.is_empty())
                .collect::<Vec<_>>()
                .join(", ");
        }
        spaced(&[&given, &short, &self.suffix])
    }

    /// The name in the notation of BibTeX.
    pub(super) fn source(&self) -> String {
        use super::latex::written;
        let family = written(&self.family);
        if self.given.is_empty() && self.particle.is_empty() && self.suffix.is_empty() {
            return format!("{{{family}}}");
        }
        let family = spaced(&[&written(&self.particle), &format!("{{{family}}}")]);
        let mut out = family;
        if !self.suffix.is_empty() {
            out.push_str(&format!(", {{{}}}", written(&self.suffix)));
        }
        out.push_str(&format!(", {{{}}}", written(&self.given)));
        out
    }
}

fn spaced(parts: &[&str]) -> String {
    let parts = parts.iter().filter(|part| !part.is_empty());
    parts.copied().collect::<Vec<_>>().join(" ")
}
