//! A text with its citations and the list of the works that it cites.

use std::collections::{BTreeSet, HashMap};
use std::ops::Range;

use super::compose::{Label, by_name, cut, labels};
use super::entry::{Bibliography, Entry};
use super::format::{Piece, pieces};
use super::scan::{Form, Found, Item, citations};
use super::style::{CitationLabel, CitationStyle, CitationWords};
use crate::model::base::ModelError;

/// The most works in the list of a text.
const REFERENCES: usize = 5_000;
/// The most citations of a text.
const CITATIONS: usize = 50_000;
/// The most bytes that the labels and the list may have together.
const BYTES: usize = 8_388_608;
/// The most letters of the words around a key.
const NOTE: usize = 300;

/// A work in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    /// The name of its entry.
    pub key: String,
    /// The number or the letters in brackets before it; empty with names and years.
    pub mark: String,
    /// What the list says about it.
    pub pieces: Vec<Piece>,
    /// The citations of it, as places in [`Cited::places`]. A work may have none.
    pub places: Vec<usize>,
}

impl Reference {
    /// The words of the list, without the mark.
    pub fn plain(&self) -> String {
        self.pieces
            .iter()
            .map(|piece| piece.text.as_str())
            .collect()
    }

    /// The same as Markdown.
    pub fn markdown(&self) -> String {
        let mut out = String::new();
        for piece in &self.pieces {
            let text = escaped(&piece.text);
            match &piece.link {
                Some(link) => {
                    let link = link.replace('(', "%28").replace(')', "%29");
                    out.push_str(&format!("[{text}](<{link}>)"));
                }
                None if piece.title => {
                    // A space inside of the stars would end the italics.
                    let inner = text.trim();
                    let start = text.len() - text.trim_start().len();
                    let end = text.trim_end().len().max(start);
                    out.push_str(&format!("{}*{inner}*{}", &text[..start], &text[end..]));
                }
                None => out.push_str(&text),
            }
        }
        out
    }
}

/// A citation in the text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CitedPlace {
    /// Its bytes in [`Cited::markdown`].
    pub span: Range<usize>,
    /// The works in the list that it names.
    pub references: Vec<usize>,
    /// Whether it names a work that the bibliography does not have.
    pub missing: bool,
}

/// A text whose citations have their labels, with the list of its works.
///
/// ```
/// # use rune_kit_extended::model::bibliography::{
/// #     Bibliography, CitationStyle, CitationWords, Cited, Entry, EntryKind, Person,
/// # };
/// let mut works = Bibliography::new();
/// works.add(
///     Entry::new("knuth84", EntryKind::Book)
///         .author(Person::new("Donald E.", "Knuth"))
///         .date("1984")
///         .with("title", "The TeXbook"),
/// )?;
/// let text = "Typesetting is an art [@knuth84, p. 3].";
/// let words = CitationWords::default();
/// let cited = Cited::read(text, &works, &CitationStyle::numbers(), &words)?;
/// assert_eq!(cited.references()[0].plain(), "Donald E. Knuth. The TeXbook. 1984.");
/// assert!(cited.markdown().contains("[1](#cite-0-0), p. 3"));
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cited {
    markdown: String,
    unlinked: String,
    places: Vec<CitedPlace>,
    references: Vec<Reference>,
    missing: Vec<String>,
}

/// Text in which no sign means anything to Markdown.
fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\n' => out.push(' '),
            // A backslash before a bracket would start a formula where the reader knows them.
            '(' | ')' | '[' | ']' => out.push_str(&format!("&#{};", u32::from(c))),
            '.' | ',' | ';' | '\'' | '"' | '/' | '?' | '%' => out.push(c),
            c if c.is_ascii_punctuation() => out.extend(['\\', c]),
            c => out.push(c),
        }
    }
    out
}

/// The same for people who read the Markdown itself: other readers know no formula behind a backslash.
fn readable(escaped: &str) -> String {
    let signs = [
        ("&#40;", "("),
        ("&#41;", ")"),
        ("&#91;", r"\["),
        ("&#93;", r"\]"),
    ];
    let text = escaped.to_owned();
    signs
        .iter()
        .fold(text, |text, (code, sign)| text.replace(code, sign))
}

fn above(limit: &'static str) -> ModelError {
    ModelError::LimitExceeded { limit }
}

impl Cited {
    /// Reads the citations of a Markdown text and writes their labels.
    ///
    /// `[see @key, p. 12; @other]`, `@key` and `[-@key]` count as in Pandoc, and `\cite[12]{key}` with
    /// `\parencite`, `\citep`, `\textcite`, `\citet`, `\citeauthor`, `\citeyear` and `\nocite` as in LaTeX;
    /// `\nocite{*}` puts all works into the list. Code is left alone. A name in brackets or in a command
    /// that the bibliography does not have is written with a question mark; a bare `@name` stays, because
    /// it can mean a person. So do brackets with only names such as `fig:way`, which mean a place in the
    /// same document.
    pub fn read(
        source: &str,
        works: &Bibliography,
        style: &CitationStyle,
        words: &CitationWords,
    ) -> Result<Cited, ModelError> {
        let mut found = citations(source);
        // A bare name of nobody is no citation.
        found.retain(|f| f.form != Form::Inside || !bare(source, f) || known(works, f));
        // `[@fig:way]` means a place in the document and not a work.
        found.retain(|f| !inner(source, f) || known(works, f));
        if found.len() > CITATIONS {
            return Err(above("citations"));
        }
        let entries = listed(works, &found, style)?;
        let labels = labels(works, &entries, style, words);
        let numbers = entries.iter().enumerate().map(|(at, e)| (e.key(), at));
        let mut writer = Writer {
            numbers: numbers.collect(),
            labels: &labels,
            style,
            words,
            out: Cited::default(),
            added: 0,
            missing: BTreeSet::new(),
        };
        let mut from = 0;
        for found in &found {
            writer.both(&source[from..found.span.start]);
            from = found.span.end;
            writer.citation(found);
            if writer.added > BYTES {
                return Err(above("citation_bytes"));
            }
        }
        writer.both(&source[from..]);
        let (mut added, mut out) = (writer.added, writer.out);
        for (entry, label) in entries.iter().zip(&labels) {
            let pieces = pieces(works, entry, label, style, words);
            added += pieces.iter().map(|p| p.text.len()).sum::<usize>();
            if added > BYTES {
                return Err(above("citation_bytes"));
            }
            out.references.push(Reference {
                key: entry.key().into(),
                mark: label.mark.clone(),
                pieces,
                places: Vec::new(),
            });
        }
        for (at, place) in out.places.iter().enumerate() {
            for reference in &place.references {
                let own = &mut out.references[*reference].places;
                if own.last() != Some(&at) {
                    own.push(at);
                }
            }
        }
        Ok(out)
    }

    /// The Markdown text with the labels. Each is a link to `#cite-<place>-<reference>`, both counted
    /// from 0; [`Cited::target`] reads it.
    pub fn markdown(&self) -> &str {
        &self.markdown
    }

    /// The Markdown text with the labels and without links, to export or copy.
    pub fn unlinked(&self) -> &str {
        &self.unlinked
    }

    /// The citations in the order of the text.
    pub fn places(&self) -> &[CitedPlace] {
        &self.places
    }

    /// The works that the text cites, in the order of the list.
    pub fn references(&self) -> &[Reference] {
        &self.references
    }

    /// The names that the bibliography does not have, in the order of the text.
    pub fn missing(&self) -> &[String] {
        &self.missing
    }

    /// The place and the work that a link of [`Cited::markdown`] means, from its target without the
    /// `#`. A link of another kind means none.
    pub fn target(&self, anchor: &str) -> Option<(usize, usize)> {
        let (place, reference) = anchor.strip_prefix("cite-")?.split_once('-')?;
        let (place, reference): (usize, usize) = (place.parse().ok()?, reference.parse().ok()?);
        let own = self.places.get(place)?;
        own.references
            .contains(&reference)
            .then_some((place, reference))
    }

    /// The list in plain text, a work on each line.
    pub fn list(&self) -> String {
        let lines = self.references.iter().map(|reference| {
            let text = reference.plain();
            if reference.mark.is_empty() {
                text
            } else {
                format!("[{}] {text}", reference.mark)
            }
        });
        lines.collect::<Vec<_>>().join("\n")
    }
}

fn bare(source: &str, found: &Found<'_>) -> bool {
    source[found.span.start..].starts_with('@')
}

/// The words before a colon that Pandoc's cross-references use for places in the same document.
const INNER: [&str; 20] = [
    "thm", "lem", "prp", "prop", "cor", "cnj", "clm", "axm", "asm", "def", "exm", "ex", "exr",
    "rem", "eq", "fig", "tbl", "tab", "lst", "sec",
];

/// Whether brackets hold only names of places in the document.
fn inner(source: &str, found: &Found<'_>) -> bool {
    let of_place = |key: &str| {
        key.split_once(':')
            .is_some_and(|(word, _)| INNER.contains(&word))
    };
    source[found.span.start..].starts_with('[') && found.items.iter().all(|item| of_place(item.key))
}

fn known(works: &Bibliography, found: &Found<'_>) -> bool {
    found.items.iter().any(|item| works.get(item.key).is_some())
}

/// The works of the list in its order.
fn listed<'a>(
    works: &'a Bibliography,
    found: &[Found<'_>],
    style: &CitationStyle,
) -> Result<Vec<&'a Entry>, ModelError> {
    let (mut seen, mut entries) = (BTreeSet::new(), Vec::new());
    let mut all = false;
    let (silent, loud): (Vec<_>, Vec<_>) = found.iter().partition(|f| f.form == Form::Silent);
    for item in loud.into_iter().chain(silent).flat_map(|f| &f.items) {
        all |= item.key == "*";
        if let Some(entry) = works.get(item.key)
            && seen.insert(entry.key())
        {
            entries.push(entry);
        }
    }
    if all {
        let others = works.entries().iter();
        entries.extend(others.filter(|entry| !seen.contains(entry.key())));
    }
    if entries.len() > REFERENCES {
        return Err(above("references"));
    }
    if style.by_name() {
        let order = by_name(works, &entries);
        entries = order.into_iter().map(|at| entries[at]).collect();
    }
    Ok(entries)
}

struct Writer<'a> {
    numbers: HashMap<&'a str, usize>,
    labels: &'a [Label],
    style: &'a CitationStyle,
    words: &'a CitationWords,
    out: Cited,
    /// The bytes of the labels.
    added: usize,
    missing: BTreeSet<String>,
}

/// An item with its work, if there is one.
type Cite<'a> = (&'a Item<'a>, Option<usize>);

impl Writer<'_> {
    fn both(&mut self, text: &str) {
        self.out.markdown.push_str(text);
        self.out.unlinked.push_str(text);
    }

    /// Words of a label.
    fn words(&mut self, text: &str) {
        let marked = escaped(text);
        self.added += marked.len() + text.len();
        self.out.markdown.push_str(&marked);
        self.out.unlinked.push_str(&readable(&marked));
    }

    fn link(&mut self, text: &str, reference: usize) {
        let place = self.out.places.len();
        let marked = escaped(text);
        let link = format!("[{marked}](#cite-{place}-{reference})");
        self.added += link.len() + marked.len();
        self.out.markdown.push_str(&link);
        self.out.unlinked.push_str(&readable(&marked));
    }

    /// A name that the bibliography does not have.
    fn unknown(&mut self, key: &str) {
        let shown = cut(key, 60);
        self.both("**");
        self.words(&format!("{shown}?"));
        self.both("**");
        if self.missing.insert(shown.clone()) {
            self.out.missing.push(shown);
        }
    }

    fn citation(&mut self, found: &Found<'_>) {
        let numbers = &self.numbers;
        let mut cites: Vec<Cite<'_>> = found
            .items
            .iter()
            .map(|item| (item, numbers.get(item.key).copied()))
            .filter(|(item, _)| item.key != "*")
            .collect();
        // The same work twice in a row says nothing new.
        cites.dedup_by(|(next, own), (last, before)| {
            own.is_some()
                && own == before
                && next.year_only == last.year_only
                && [last.after, next.before, next.after]
                    .iter()
                    .all(|note| note.is_empty())
        });
        if cites.is_empty() {
            return;
        }
        let missing = cites.iter().any(|(_, reference)| reference.is_none());
        if found.form == Form::Silent {
            // It says nothing, but a wrong name must not go unseen.
            for (item, _) in cites.iter().filter(|(_, r)| r.is_none()) {
                let shown = cut(item.key, 60);
                if self.missing.insert(shown.clone()) {
                    self.out.missing.push(shown);
                }
            }
            return;
        }
        let start = self.out.markdown.len();
        match found.form {
            Form::Beside => self.beside(&cites),
            form => {
                for (at, (item, reference)) in cites.iter().enumerate() {
                    if at > 0 {
                        self.both("; ");
                    }
                    self.inside(form, item, *reference);
                }
            }
        }
        self.out.places.push(CitedPlace {
            span: start..self.out.markdown.len(),
            references: cites.iter().filter_map(|(_, r)| *r).collect(),
            missing,
        });
    }

    /// The words behind a label: a place in the work.
    fn after(&self, item: &Item<'_>) -> String {
        let note = item.after.split_whitespace().collect::<Vec<_>>().join(" ");
        let note = cut(&note, NOTE);
        let named = ["pp.", "p.", "S."]
            .iter()
            .find_map(|w| note.strip_prefix(w));
        let place = named.map_or(note.as_str(), str::trim_start);
        let number = place.starts_with(|c: char| c.is_ascii_digit())
            && place
                .chars()
                .all(|c| c.is_ascii_digit() || " ,-–.f".contains(c));
        if number {
            self.words.of_pages(place)
        } else {
            note
        }
    }

    /// A part of the sentence.
    fn inside(&mut self, form: Form, item: &Item<'_>, reference: Option<usize>) {
        let Some(label) = reference.and_then(|at| self.labels.get(at)) else {
            return self.unknown(item.key);
        };
        let reference = reference.unwrap_or_default();
        let after = self.after(item);
        let after = if after.is_empty() {
            after
        } else {
            format!(", {after}")
        };
        match form {
            Form::Names => self.link(&label.names, reference),
            Form::Year => self.link(&label.year, reference),
            _ => {
                let [open, close] = self.signs();
                self.link(&label.names, reference);
                self.words(&format!(" {open}"));
                let mark = if label.mark.is_empty() {
                    &label.year
                } else {
                    &label.mark
                };
                self.link(mark, reference);
                self.words(&format!("{after}{close}"));
            }
        }
    }

    fn signs(&self) -> [&'static str; 2] {
        match self.style.label {
            CitationLabel::AuthorYear => ["(", ")"],
            _ => ["[", "]"],
        }
    }

    /// In brackets beside a sentence.
    fn beside(&mut self, cites: &[Cite<'_>]) {
        let [open, close] = self.signs();
        self.words(open);
        let plain = |(item, _): &Cite<'_>| item.before.is_empty() && item.after.is_empty();
        let known: Option<Vec<usize>> = cites.iter().map(|(_, reference)| *reference).collect();
        match known.filter(|_| cites.iter().all(plain)) {
            Some(mut numbers) if self.style.label == CitationLabel::Number => {
                numbers.sort_unstable();
                numbers.dedup();
                self.numbers(&numbers);
            }
            _ => self.each(cites),
        }
        self.words(close);
    }

    /// Numbers, of which three in a row become a range.
    fn numbers(&mut self, numbers: &[usize]) {
        let mut at = 0;
        while let Some(&first) = numbers.get(at) {
            let row = numbers[at..].iter().zip(first..);
            let row = row.take_while(|(number, next)| *number == next).count();
            if at > 0 {
                self.words(", ");
            }
            self.link(&(first + 1).to_string(), first);
            if row >= 3 {
                let last = first + row - 1;
                self.words("–");
                self.link(&(last + 1).to_string(), last);
                at += row;
            } else {
                at += 1;
            }
        }
    }

    fn each(&mut self, cites: &[Cite<'_>]) {
        // Whose names the last label had, if nothing stood behind it.
        let mut last: Option<String> = None;
        for (at, (item, reference)) in cites.iter().enumerate() {
            let before = item.before.split_whitespace().collect::<Vec<_>>().join(" ");
            let before = cut(&before, NOTE);
            let label = reference.and_then(|at| self.labels.get(at)).cloned();
            let names = label.as_ref().map(|label| label.names.clone());
            let years = self.style.label == CitationLabel::AuthorYear;
            let again = years && before.is_empty() && names.is_some() && names == last;
            if at > 0 {
                self.words(if again { ", " } else { "; " });
            }
            if !before.is_empty() {
                self.words(&format!("{before} "));
            }
            match (label, reference) {
                (Some(label), Some(reference)) => {
                    let text = if !label.mark.is_empty() {
                        label.mark
                    } else if item.year_only || again {
                        label.year
                    } else {
                        format!("{} {}", label.names, label.year)
                    };
                    self.link(&text, *reference);
                }
                _ => self.unknown(item.key),
            }
            let after = self.after(item);
            last = names.filter(|_| after.is_empty());
            if !after.is_empty() {
                self.words(&format!(", {after}"));
            }
        }
    }
}
