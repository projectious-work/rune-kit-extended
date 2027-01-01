//! What helps to write a file of works and the citations of a text (`notation-source`).

use super::{Bibliography, BibliographyFault, BibliographyProblem, Entry as Work};
use crate::model::base::aid::{Aid, Entry, Say, hints, short, whole_line};
use crate::model::base::{SourceHint, SourceMistake, SourceOption};

const TYPES: [Entry; 9] = [
    (
        "@article",
        "an article in a journal",
        "@article{‸,\n  author = {},\n  title = {},\n  journal = {},\n  year = \n}\n",
    ),
    (
        "@book",
        "a book",
        "@book{‸,\n  author = {},\n  title = {},\n  publisher = {},\n  year = \n}\n",
    ),
    (
        "@inproceedings",
        "a paper of a conference",
        "@inproceedings{‸,\n  author = {},\n  title = {},\n  booktitle = {},\n  year = \n}\n",
    ),
    (
        "@incollection",
        "a part of a book",
        "@incollection{‸,\n  author = {},\n  title = {},\n  booktitle = {},\n  year = \n}\n",
    ),
    (
        "@phdthesis",
        "a thesis",
        "@phdthesis{‸,\n  author = {},\n  title = {},\n  school = {},\n  year = \n}\n",
    ),
    (
        "@techreport",
        "a report",
        "@techreport{‸,\n  author = {},\n  title = {},\n  institution = {},\n  year = \n}\n",
    ),
    (
        "@online",
        "a page on the web",
        "@online{‸,\n  author = {},\n  title = {},\n  url = {},\n  urldate = {}\n}\n",
    ),
    (
        "@misc",
        "anything else",
        "@misc{‸,\n  author = {},\n  title = {},\n  year = \n}\n",
    ),
    (
        "@string",
        "a short word for a long text",
        "@string{‸ = \"\"}\n",
    ),
];
const FIELDS: [(&str, &str); 19] = [
    ("author", "who wrote it, with and between two people"),
    ("title", "the title; braces keep capital letters"),
    ("year", "the year"),
    ("month", "the month"),
    ("journal", "the journal"),
    ("volume", "the volume"),
    ("number", "the number in the volume"),
    ("pages", "the pages, such as 12--34"),
    ("doi", "the lasting address of an article"),
    ("booktitle", "the title of the book around it"),
    ("editor", "who put it together"),
    ("publisher", "the publisher"),
    ("address", "the town of the publisher"),
    ("edition", "the edition"),
    ("series", "the series"),
    ("school", "the university"),
    ("institution", "who gives out the report"),
    ("isbn", "the number of the book"),
    ("url", "the address on the web"),
];

/// Where the caret stands within an entry.
struct Place {
    /// The names of the fields before it.
    fields: Vec<String>,
    /// The field whose value is being written.
    value: Option<String>,
}

/// The place after the last `@`; `None` outside of an entry and within a value in braces or quotes.
fn place(before: &str) -> Option<Place> {
    let (_, own) = before.rsplit_once('@')?;
    let (_, inner) = own.split_once(['{', '('])?;
    let (_, inner) = inner.split_once(',')?;
    let mut out = Place {
        fields: Vec::new(),
        value: None,
    };
    let (mut depth, mut quoted) = (0_usize, false);
    let mut word = String::new();
    for c in inner.chars() {
        match c {
            '{' => depth += 1,
            '}' => depth = depth.checked_sub(1)?,
            '"' if depth == 0 => quoted = !quoted,
            _ if depth > 0 || quoted => {}
            '=' => {
                let name = word.trim().to_ascii_lowercase();
                out.fields.push(name.clone());
                out.value = Some(name);
                word.clear();
            }
            ',' => {
                out.value = None;
                word.clear();
            }
            c => word.push(c),
        }
    }
    (depth == 0 && !quoted).then_some(out)
}

impl Bibliography {
    /// What can stand at the byte `caret` of a file in the notation of BibTeX, which may have mistakes:
    /// types of works, the fields that the work does not have yet, and the words of `@string`. `say` gives
    /// the details in the language of the user, such as
    /// [`NotationMessages::say`](crate::view::messages::NotationMessages::say).
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        let Some(mut aid) = Aid::at(text, caret, say) else {
            return Vec::new();
        };
        let typed = aid.word(|c| c.is_alphanumeric() || matches!(c, '_' | '-'));
        if aid.before[..typed.start].ends_with('@') {
            aid.all(&(typed.start - 1..typed.end), &TYPES);
            return aid.done();
        }
        let Some(place) = place(aid.before) else {
            if aid.line().trim().is_empty() {
                let here = aid.here();
                aid.all(&here, &TYPES);
            }
            return aid.done();
        };
        let own = &aid.before[..typed.start];
        match &place.value {
            Some(name) if own.trim_end().ends_with(['=', '#']) => {
                if name == "month" {
                    for month in [
                        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct",
                        "nov", "dec",
                    ] {
                        aid.add(&typed, month, "", month);
                    }
                }
                if typed.is_empty() {
                    aid.all(&typed, &[("{…}", "a text", "{‸}")]);
                }
                // The case of a word does not count, so the text keeps its own.
                let words = text.split('@').filter_map(|part| {
                    let (kind, rest) = part.split_once('{')?;
                    let (name, value) = rest.split_once('=')?;
                    let known = kind.trim().eq_ignore_ascii_case("string");
                    let value = value.trim().trim_start_matches(['"', '{']);
                    let value = value.split(['"', '}']).next().unwrap_or_default();
                    known.then_some((name.trim(), value))
                });
                for (name, value) in words.take(100) {
                    aid.add_said(&typed, name, short(value), name);
                }
            }
            Some(_) => aid.add(&typed, ",", "the next field", ",\n  "),
            None => {
                let lead = if own.trim_end_matches(' ').ends_with('\n') || own.ends_with(' ') {
                    ""
                } else {
                    "\n  "
                };
                let free = |name: &str| !place.fields.iter().any(|field| field == name);
                for (name, means) in FIELDS.iter().filter(|(name, _)| free(name)) {
                    let bare = matches!(*name, "year" | "month" | "volume" | "number");
                    let value = if bare { "‸" } else { "{‸}" };
                    aid.add(&typed, name, means, &format!("{lead}{name} = {value}"));
                }
            }
        }
        aid.done()
    }

    /// How a file of works is written, for the help beside it.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        const LINES: [(&str, &str); 7] = [
            (
                "@article{name, … }",
                "a work, and the name that citations use",
            ),
            (
                "author = {Knuth, Donald E. and Codd, Edgar F.},",
                "who wrote it, with and between two people",
            ),
            (
                "title = {The {TeX}book},",
                "the title; braces keep capital letters",
            ),
            ("year = 1984,", "a number needs no braces"),
            ("pages = {97--111},", "pages, with two hyphens"),
            (
                "@string{cacm = \"Communications of the ACM\"}",
                "a short word for a long text",
            ),
            ("journal = cacm,", "that word, without braces"),
        ];
        hints(&LINES, say)
    }

    /// What can stand at the byte `caret` of a Markdown text that cites these works: after an `@` or within
    /// `\cite{…}` their names with their titles, elsewhere the ways to cite.
    pub fn suggest_citations(&self, text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        const FORMS: [Entry; 2] = [
            ("[@…]", "cites beside the sentence", "[@‸]"),
            ("@…", "cites as a part of the sentence", "@‸"),
        ];
        let Some(mut aid) = Aid::at(text, caret, say) else {
            return Vec::new();
        };
        let typed = aid.word(super::scan::in_key);
        let own = &aid.before[..typed.start];
        let cites = own
            .rsplit_once("\\cite")
            .is_some_and(|(_, own)| !own.contains('}') && own.contains('{'));
        let begins = own.strip_suffix('@');
        if cites || begins.is_some_and(super::scan::starts) {
            let word = aid.before[typed.clone()].to_lowercase();
            let fits = |work: &&Work| {
                let title = self.field(work, "title").unwrap_or_default().to_lowercase();
                work.key().to_lowercase().contains(&word) || title.contains(&word)
            };
            for work in self.entries().iter().filter(fits).take(200) {
                let title = short(self.field(work, "title").unwrap_or_default());
                aid.add_said(&typed, work.key(), title, work.key());
            }
        } else if own.ends_with([' ', '\n']) || own.is_empty() {
            let here = aid.here();
            aid.all(&here, &FORMS);
        }
        aid.done()
    }

    /// How citations are written in a Markdown text, for the help beside it.
    pub fn citation_hints(say: Say<'_>) -> Vec<SourceHint> {
        const LINES: [(&str, &str); 6] = [
            ("[@knuth84]", "cites beside the sentence"),
            ("@knuth84 wrote", "cites as a part of the sentence"),
            ("[@knuth84, p. 12]", "with a page"),
            (
                "[see @knuth84; @codd70]",
                "with a word before it, and two works at once",
            ),
            ("[-@knuth84]", "the year alone"),
            ("\\cite{knuth84}", "the same as in LaTeX"),
        ];
        hints(&LINES, say)
    }
}

impl BibliographyFault {
    /// The mistake in words, with the line of `text` that it is about. `say` gives the words in the
    /// language of the user.
    pub fn mistake(&self, text: &str, say: Say<'_>) -> SourceMistake {
        let words = match self.problem {
            BibliographyProblem::NoKey => "This work has no name for citations. It is left out.",
            BibliographyProblem::KeyTwice => "This name is there already. The first work counts.",
            BibliographyProblem::Open => {
                "A brace or a quotation mark is still open. This work is left out."
            }
            BibliographyProblem::Separator => "A comma is missing between two fields.",
            BibliographyProblem::Field => {
                "This is no field. A field is written as: name = {value},"
            }
            BibliographyProblem::UnknownWord => {
                "This word stands for no text. Write a text in braces."
            }
            BibliographyProblem::FieldTwice => "This field is there twice. The first one counts.",
            BibliographyProblem::TooManyFields => "This work has too many fields.",
            BibliographyProblem::TooMany => "There are too many mistakes. The rest was not read.",
        };
        // The other works are read.
        SourceMistake::new(whole_line(text, self.line), say(words)).still_drawn()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::bibliography::BibliographyLimits;

    #[test]
    fn a_work_gets_the_fields_that_it_lacks() {
        let say = |text: &str| text.to_owned();
        let labels = |text: &str| -> Vec<String> {
            let all = Bibliography::suggest(text, text.len(), &say);
            all.into_iter().map(|o| o.label).collect()
        };
        assert_eq!(labels("@book{a,\n  author = {B},\n  ")[0], "title");
        assert!(labels("@book{a, title = {x").is_empty());
        assert_eq!(
            labels("@string{ab = \"Abc\"}\n@book{a, journal = "),
            ["{…}", "ab"]
        );
        assert_eq!(labels("@b")[0], "@article");
        assert_eq!(labels("@book{a, month = j")[0], "jan");
    }

    #[test]
    fn every_type_that_is_offered_can_be_read() {
        for (label, _, insert) in TYPES {
            let file = insert
                .replace('‸', "a")
                .replace("year = \n", "year = 1984\n");
            let read = Bibliography::read(&file, &BibliographyLimits::default()).unwrap();
            assert!(read.faults.is_empty(), "{label}: {:?}", read.faults);
        }
    }

    #[test]
    fn citations_know_the_works() {
        let say = |text: &str| text.to_owned();
        let file = "@book{knuth84, title = {Literate}}\n@book{codd70, title = {Tables}}";
        let works = Bibliography::read(file, &BibliographyLimits::default())
            .unwrap()
            .bibliography;
        let labels = |text: &str| -> Vec<String> {
            let all = works.suggest_citations(text, text.len(), &say);
            all.into_iter().map(|o| o.label).collect()
        };
        assert_eq!(labels("As [@"), ["knuth84", "codd70"]);
        assert_eq!(labels("As [@tab"), ["codd70"]);
        assert!(labels("a@b").is_empty());
    }
}
