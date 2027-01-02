//! Counts what gets a number.

use std::collections::HashMap;

use super::marks::is_meant;
use super::{ReferenceKind, ReferenceRules};

/// The most labels of a document. Those after them are no targets.
const TARGETS: usize = 20_000;

/// The most faults that are kept.
const FAULTS: usize = 100;

/// The most letters of a title that stands for a number.
const TITLE: usize = 80;

/// Something that a reference can lead to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReferenceTarget {
    /// The name that a reference uses.
    pub label: String,
    /// What it is.
    pub kind: ReferenceKind,
    /// Its number, such as `3` or `2.1`; empty if it has none.
    pub number: String,
    /// Its title or caption, shortened; empty if it has none.
    pub title: String,
}

/// What an author should correct. Its texts are labels, which hold no more than letters, digits and
/// a few signs.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ReferenceFault {
    /// A reference to a label that nothing has. It stays as it is written.
    Unknown(String),
    /// A label that stands in the document twice. References lead to the first.
    Twice(String),
}

/// The numbers of a document.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct References {
    pub(super) targets: Vec<ReferenceTarget>,
    by_label: HashMap<String, usize>,
    faults: Vec<ReferenceFault>,
}

impl References {
    /// Everything with a label, in the order of the document.
    pub fn targets(&self) -> &[ReferenceTarget] {
        &self.targets
    }

    /// What has this label.
    pub fn get(&self, label: &str) -> Option<&ReferenceTarget> {
        self.targets.get(*self.by_label.get(label)?)
    }

    /// What an author should correct, at most the first hundred.
    pub fn faults(&self) -> &[ReferenceFault] {
        &self.faults
    }

    fn fault(&mut self, fault: ReferenceFault) {
        if self.faults.len() < FAULTS && !self.faults.contains(&fault) {
            self.faults.push(fault);
        }
    }

    /// Notes labels that nothing has, unless they may mean something else, such as a person.
    /// `sure` says that they can only be labels.
    pub(crate) fn miss(&mut self, labels: &[String], sure: bool) {
        for label in labels {
            if self.get(label).is_none() && (sure || is_meant(label)) {
                self.fault(ReferenceFault::Unknown(label.clone()));
            }
        }
    }
}

/// Gives numbers to the parts of a document, which come in their order.
#[derive(Debug)]
pub struct Numbering<'a> {
    rules: &'a ReferenceRules,
    counts: HashMap<ReferenceKind, usize>,
    /// The levels of the headings above, each with its number.
    levels: Vec<(u8, usize)>,
    /// The number of the highest heading above, for numbers within it.
    section: usize,
    /// The level of the heading that is the title of the document; it has no number.
    title: Option<u8>,
    references: References,
}

impl<'a> Numbering<'a> {
    /// A document whose headings have these levels, in their order. One heading above all others at
    /// its start is the title and has no number.
    pub fn new(rules: &'a ReferenceRules, headings: impl IntoIterator<Item = u8>) -> Numbering<'a> {
        let mut headings = headings.into_iter();
        let first = headings.next();
        let mut rest = headings.peekable();
        let title = first.filter(|first| rest.peek().is_some() && rest.all(|level| level > *first));
        Numbering {
            rules,
            counts: HashMap::new(),
            levels: Vec::new(),
            section: 0,
            title,
            references: References::default(),
        }
    }

    /// The number of a heading; empty for the title, and if headings have none.
    pub fn heading(&mut self, level: u8, label: Option<&str>, title: &str) -> String {
        if self.title == Some(level) {
            self.title = None;
            self.note(ReferenceKind::Section, label, "", title);
            return String::new();
        }
        let mut last = 0;
        while let Some(&(above, count)) = self.levels.last()
            && above > level
        {
            last = count;
            self.levels.pop();
        }
        match self.levels.last_mut() {
            Some((above, count)) if *above == level => *count += 1,
            // A lower heading before the first of this level counts on, so that no number stands twice.
            _ => self.levels.push((level, last + 1)),
        }
        if self.levels.len() == 1 {
            self.section = self.levels[0].1;
            if self.rules.by_section {
                self.counts.clear();
            }
        }
        let number = if self.rules.headings {
            let levels = self.levels.iter().map(|(_, count)| count.to_string());
            levels.collect::<Vec<_>>().join(".")
        } else {
            String::new()
        };
        self.note(ReferenceKind::Section, label, &number, title);
        number
    }

    /// The number of anything else; empty for a proof.
    pub fn count(&mut self, kind: ReferenceKind, label: Option<&str>, title: &str) -> String {
        if kind == ReferenceKind::Proof {
            self.note(kind, label, "", title);
            return String::new();
        }
        let together = self.rules.together && kind.is_statement();
        let counted = if together {
            ReferenceKind::Theorem
        } else {
            kind
        };
        let count = self.counts.entry(counted).or_default();
        *count += 1;
        let number = if self.rules.by_section {
            format!("{}.{count}", self.section)
        } else {
            count.to_string()
        };
        self.note(kind, label, &number, title);
        number
    }

    /// A formula with a number that its author gave.
    pub fn tagged(&mut self, label: Option<&str>, tag: &str) {
        self.note(ReferenceKind::Formula, label, tag, "");
    }

    fn note(&mut self, kind: ReferenceKind, label: Option<&str>, number: &str, title: &str) {
        let Some(label) = label else { return };
        if self.references.by_label.contains_key(label) {
            self.references
                .fault(ReferenceFault::Twice(label.to_owned()));
            return;
        }
        if self.references.targets.len() >= TARGETS {
            return;
        }
        let at = self.references.targets.len();
        self.references.by_label.insert(label.to_owned(), at);
        self.references.targets.push(ReferenceTarget {
            label: label.to_owned(),
            kind,
            number: number.to_owned(),
            title: brief(title),
        });
    }

    /// How many labels there are so far.
    #[cfg(feature = "document-reader")]
    pub(crate) fn targets(&self) -> usize {
        self.references.targets.len()
    }

    /// The numbers of the whole document.
    pub fn finish(self) -> References {
        self.references
    }
}

/// The start of a title on one line.
fn brief(title: &str) -> String {
    let words = title
        .split_whitespace()
        .flat_map(|word| [" ", word])
        .skip(1);
    let mut out = String::new();
    for (count, c) in words.flat_map(str::chars).enumerate() {
        if count == TITLE {
            out.truncate(out.trim_end().len());
            out.push('…');
            break;
        }
        out.push(c);
    }
    out
}
