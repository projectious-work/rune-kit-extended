//! What the list says about a work.

use super::compose::{Label, cut, makers};
use super::entry::{Bibliography, Entry, EntryKind};
use super::names::Person;
use super::style::{CitationLabel, CitationStyle, CitationWords, filled};
use crate::model::base::unseen::is_unseen;

/// A part of the text of a work.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    /// The words.
    pub text: String,
    /// Whether they are the title of something that stands alone, which is written in italics.
    pub title: bool,
    /// The address that the words stand for. It comes from the file.
    pub link: Option<String>,
}

/// The most letters of a field that are shown.
const FIELD: usize = 1_000;

#[derive(Default)]
struct Line {
    pieces: Vec<Piece>,
}

impl Line {
    fn last(&self) -> Option<char> {
        self.pieces.last().and_then(|p| p.text.chars().next_back())
    }

    fn add(&mut self, text: &str, title: bool, link: Option<String>) {
        if text.is_empty() {
            return;
        }
        match self.pieces.last_mut() {
            Some(last) if last.title == title && last.link.is_none() && link.is_none() => {
                last.text.push_str(text);
            }
            _ => self.pieces.push(Piece {
                text: text.into(),
                title,
                link,
            }),
        }
    }

    fn words(&mut self, text: &str) {
        self.add(text, false, None);
    }

    /// Ends the sentence before the next one, unless a sign ended it already.
    fn stop(&mut self) {
        if let Some(last) = self.last()
            && !matches!(last, '.' | '?' | '!' | '…' | ' ')
        {
            self.words(".");
        }
    }

    /// Starts the next sentence.
    fn sentence(&mut self) {
        self.stop();
        self.space();
    }

    fn space(&mut self) {
        if self.last().is_some_and(|c| c != ' ') {
            self.words(" ");
        }
    }
}

struct Work<'a> {
    works: &'a Bibliography,
    entry: &'a Entry,
    label: &'a Label,
    style: &'a CitationStyle,
    words: &'a CitationWords,
}

impl Work<'_> {
    fn field(&self, name: &str) -> Option<String> {
        let text = self.works.field(self.entry, name)?;
        Some(cut(text, FIELD))
    }

    fn people(&self, (people, more): (&[Person], bool), inverted: bool) -> String {
        let most = self.style.names_in_list.max(1);
        let more = more || people.len() > most;
        // Of a long list only the first names stand there.
        let count = if people.len() > most { 1 } else { people.len() };
        let names = people.iter().take(count).enumerate().map(|(at, person)| {
            let name = person.whole(inverted && at == 0, self.style.initials);
            cut(&name, 200)
        });
        let names: Vec<String> = names.collect();
        match &names[..] {
            [] => String::new(),
            names if more => format!("{} {}", names.join(", "), self.words.others),
            [one] => one.clone(),
            [first @ .., last] => {
                // With the family name first a comma keeps the first person together.
                let comma = if first.len() > 1 || inverted { "," } else { "" };
                format!("{}{comma} {} {last}", first.join(", "), self.words.and)
            }
        }
    }

    fn title(&self) -> Option<String> {
        let title = self.field("title")?;
        let Some(subtitle) = self.entry.field("subtitle") else {
            return Some(title);
        };
        let between = if title.ends_with(['?', '!', '.', ':']) {
            " "
        } else {
            ": "
        };
        Some(format!("{title}{between}{}", cut(subtitle, FIELD)))
    }

    fn year(&self) -> Option<String> {
        let date = self.works.date(self.entry);
        let known = !date.is_empty() && self.style.label != CitationLabel::AuthorYear;
        known.then(|| match self.entry.kind() {
            EntryKind::Online | EntryKind::Software | EntryKind::Dataset | EntryKind::Other => {
                self.words.date(date)
            }
            _ => date.shown.clone(),
        })
    }

    /// Who made it, and with names and years also when.
    fn head(&self, line: &mut Line) {
        let (people, more) = makers(self.works, self.entry);
        let names = self.people((people, more), self.style.by_name());
        line.words(&names);
        if self.entry.authors.is_empty() && !people.is_empty() {
            let one = people.len() == 1 && !more;
            line.space();
            line.words(if one {
                &self.words.editor
            } else {
                &self.words.editors
            });
        }
        if self.style.label == CitationLabel::AuthorYear && !people.is_empty() {
            line.space();
            line.words(&format!("({})", self.label.year));
        }
    }

    fn name(&self, line: &mut Line) {
        let entry = self.entry;
        let title = self.title().unwrap_or_else(|| entry.key().into());
        let quoted = matches!(
            entry.kind(),
            EntryKind::Article | EntryKind::Chapter | EntryKind::Paper | EntryKind::Thesis
        );
        if quoted {
            let words = self.words;
            line.words(&format!("{}{title}{}", words.quote_open, words.quote_close));
        } else {
            line.add(&title, true, None);
        }
        let nobody = makers(self.works, entry).0.is_empty();
        if self.style.label == CitationLabel::AuthorYear && nobody {
            line.words(&format!(" ({})", self.label.year));
        }
    }

    /// The journal with its number and pages.
    fn journal(&self, line: &mut Line) {
        if let Some(journal) = self.field("journaltitle") {
            line.sentence();
            line.words(&self.words.inside);
            line.space();
            line.add(&journal, true, None);
        }
        let number = [self.field("volume"), self.field("number")];
        let number: Vec<String> = number.into_iter().flatten().collect();
        if !number.is_empty() {
            line.space();
            line.words(&number.join("."));
        }
        if let Some(year) = self.year() {
            line.space();
            line.words(&format!("({year})"));
        }
        self.pages(line);
    }

    fn pages(&self, line: &mut Line) {
        if let Some(pages) = self.field("pages") {
            line.words(", ");
            line.words(&self.words.of_pages(&pages));
        }
    }

    /// The book that contains the work.
    fn book(&self, line: &mut Line) {
        let Some(title) = self.field("booktitle") else {
            return;
        };
        line.sentence();
        line.words(&self.words.inside);
        line.space();
        line.add(&title, true, None);
        let editors = self.works.editors(self.entry);
        if !editors.0.is_empty() && !self.entry.authors.is_empty() {
            line.sentence();
            line.words(&self.words.edited_by);
            line.space();
            line.words(&self.people(editors, false));
        }
    }

    fn edition(&self, line: &mut Line) {
        if let Some(edition) = self.field("edition") {
            line.sentence();
            match edition.parse() {
                Ok(number) => {
                    let number = self.words.ordinal(number);
                    line.words(&filled(&self.words.edition, &[("number", &number)]));
                }
                Err(_) => line.words(&edition),
            }
        }
        if let Some(volume) = self.field("volume") {
            line.sentence();
            line.words(&filled(&self.words.volume, &[("number", &volume)]));
        }
        if let Some(series) = self.field("series") {
            line.sentence();
            line.words(&series);
            if let Some(number) = self.field("number") {
                line.words(&format!(" {number}"));
            }
        }
    }

    /// The kind of a thesis or report.
    fn sort(&self, line: &mut Line) {
        let named = self.field("type");
        let sort = match (named.as_deref(), self.entry.kind()) {
            (Some("phdthesis"), _) => self.words.doctoral.clone(),
            (Some("mathesis" | "mastersthesis"), _) => self.words.master.clone(),
            (Some("techreport") | None, EntryKind::Report) => self.words.report.clone(),
            (Some(own), _) => own.into(),
            (None, _) => return,
        };
        line.sentence();
        line.words(&sort);
        if self.entry.kind() == EntryKind::Report
            && let Some(number) = self.field("number")
        {
            line.words(&format!(" {number}"));
        }
    }

    /// Where, by whom and when it was published.
    fn publisher(&self, line: &mut Line) {
        let names = ["publisher", "institution", "organization", "howpublished"];
        let publisher = names.iter().find_map(|name| self.field(name));
        let place = self.field("location").filter(|_| publisher.is_some());
        let mut parts = Vec::new();
        parts.extend(match (place, publisher) {
            (Some(place), Some(publisher)) => Some(format!("{place}: {publisher}")),
            (_, publisher) => publisher,
        });
        parts.extend(self.year());
        if !parts.is_empty() {
            line.sentence();
            line.words(&parts.join(", "));
        }
        if self.field("pages").is_some() {
            if parts.is_empty() {
                line.sentence();
                let pages = self.field("pages").unwrap_or_default();
                line.words(&self.words.of_pages(&pages));
            } else {
                self.pages(line);
            }
        }
    }

    /// Where to find it on the web.
    fn addresses(&self, line: &mut Line) {
        let mut found = false;
        if let Some(number) = self.entry.field("doi").and_then(doi) {
            line.sentence();
            line.words("DOI: ");
            line.add(&number, false, address("https://doi.org/", &number));
            found = true;
        }
        if let Some(number) = self.entry.field("eprint") {
            let sort = self.entry.field("eprinttype").unwrap_or("arXiv");
            let arxiv = sort.eq_ignore_ascii_case("arxiv");
            let sort = if arxiv { "arXiv".into() } else { cut(sort, 60) };
            let number = cut(number, 200);
            line.sentence();
            line.words(&format!("{sort}: "));
            let link = address("https://arxiv.org/abs/", &number).filter(|_| arxiv);
            found |= link.is_some();
            line.add(&number, false, link);
        }
        if let Some(url) = self.entry.field("url").filter(|_| !found) {
            line.sentence();
            line.add(&cut(url, FIELD), false, web(url));
            if let Some(day) = self.entry.field("urldate") {
                let day = self.words.date(&super::date::EntryDate::read(day));
                let visited = filled(&self.words.visited, &[("date", &cut(&day, 60))]);
                line.words(&format!(" ({visited})"));
            }
        }
    }
}

/// The number of a work, without the address that some files put before it.
fn doi(text: &str) -> Option<String> {
    let start = text.find("10.")?;
    let before = text[..start].to_ascii_lowercase();
    let known = ["", "doi:", "doi: "].contains(&before.as_str()) || before.ends_with("doi.org/");
    let number = &text[start..];
    let clean = !number.contains(|c: char| c.is_whitespace() || is_unseen(c));
    (known && clean && number.len() <= 300).then(|| number.into())
}

/// An address made of a safe start and a number of a file.
fn address(start: &str, number: &str) -> Option<String> {
    let mut out = start.to_owned();
    for c in number.chars() {
        if c.is_ascii_alphanumeric() || "-._/:();".contains(c) {
            out.push(c);
        } else if c.is_whitespace() || is_unseen(c) {
            return None;
        } else {
            for byte in c.to_string().bytes() {
                out.push_str(&format!("%{byte:02X}"));
            }
        }
    }
    Some(out)
}

/// An address of a file, if it is one of the web and shows all of itself.
fn web(url: &str) -> Option<String> {
    let start = url.get(..8)?.to_ascii_lowercase();
    let known = start.starts_with("https://") || start.starts_with("http://");
    let clean =
        !url.contains(|c: char| c.is_whitespace() || is_unseen(c) || "<>\"\\^`{|}".contains(c));
    (known && clean && url.len() <= FIELD).then(|| url.into())
}

/// What the list says about a work.
pub(super) fn pieces(
    works: &Bibliography,
    entry: &Entry,
    label: &Label,
    style: &CitationStyle,
    words: &CitationWords,
) -> Vec<Piece> {
    let work = Work {
        works,
        entry,
        label,
        style,
        words,
    };
    let mut line = Line::default();
    work.head(&mut line);
    line.sentence();
    work.name(&mut line);
    match entry.kind() {
        EntryKind::Article => work.journal(&mut line),
        kind => {
            work.book(&mut line);
            if matches!(kind, EntryKind::Report | EntryKind::Thesis) {
                work.sort(&mut line);
            } else {
                work.edition(&mut line);
            }
            work.publisher(&mut line);
        }
    }
    if let Some(note) = work.field("note") {
        line.sentence();
        line.words(&note);
    }
    work.addresses(&mut line);
    line.stop();
    line.pieces
}
