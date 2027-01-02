//! What helps to write the texts of alignments, membrane proteins and phylogenies: what can stand at the
//! caret, how the parts are written, and where a mistake is (`notation-source`).

use std::ops::Range;

#[cfg(feature = "alignments")]
use super::Alignment;
#[cfg(feature = "membrane-proteins")]
use super::Membrane;
use super::NotationError;
#[cfg(feature = "phylogenies")]
use super::Phylogeny;
use crate::model::base::aid::{Aid, Entry, Say, at_place, hints, whole_line};
use crate::model::base::{SourceHint, SourceMistake, SourceOption};

/// The word before the crossings in the text of a membrane protein.
pub(super) const TOPOLOGY: &str = "topology:";
/// How long a helix through a membrane usually is, and how many residues lie before the next one.
const HELIX: usize = 21;
const LOOP: usize = 10;

/// The sequences of a text in the format FASTA: the number of the line with the name, and how many
/// residues follow.
fn sequences(text: &str) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (number, line) in text.lines().enumerate() {
        if line.trim_start().starts_with('>') {
            out.push((number + 1, 0));
        } else if let Some((_, count)) = out.last_mut() {
            *count += line.chars().filter(|c| !c.is_whitespace()).count();
        }
    }
    out
}

#[cfg(feature = "alignments")]
impl Alignment {
    /// What can stand at the byte `caret` of a text in the format FASTA, which may have mistakes elsewhere.
    /// `say` gives the details in the language of the user, such as
    /// [`NotationMessages::say`](crate::view::messages::NotationMessages::say).
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        let Some(mut aid) = Aid::at(text, caret, say) else {
            return Vec::new();
        };
        let here = aid.here();
        let line = aid.line();
        if line.starts_with('>') {
            return Vec::new();
        }
        let before = sequences(aid.before);
        if let Some(own) = before.len().checked_sub(1).filter(|own| *own > 0) {
            // The rest of the line behind the caret counts too.
            let all = sequences(text);
            let missing = all[0].1.saturating_sub(all[own].1);
            if missing > 0 {
                let gaps = "-".repeat(missing);
                aid.add(
                    &here,
                    "- - -",
                    "gaps up to the length of the first sequence",
                    &gaps,
                );
            }
        }
        if !before.is_empty() {
            aid.add(&here, "-", "a gap", "-");
        }
        let end = if line.is_empty() { "" } else { "\n" };
        aid.add(&here, ">", "a new sequence", &format!("{end}>‸\n"));
        aid.done()
    }

    /// How a text in the format FASTA is written, for the help beside it.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        const LINES: [(&str, &str); 4] = [
            (">Human_β", "begins a sequence; the first word is its name"),
            (
                "VHLTPEEKSAVTALWGKV",
                "its residues, in as many lines as you like",
            ),
            (
                "VHLT--EEK",
                "gaps, so that all sequences have the same length",
            ),
            ("ACGTTGCA", "bases of DNA, or of RNA with U"),
        ];
        hints(&LINES, say)
    }
}

#[cfg(feature = "membrane-proteins")]
impl Membrane {
    /// Reads a protein and its crossings from one text: lines with residues, and a line such as
    /// `topology: o5-12i` as [`Membrane::parse`] takes it. A line that begins with `>` is a name and
    /// does not count.
    ///
    /// # Errors
    ///
    /// Those of [`Membrane::parse`], with the line and character in this text.
    pub fn read(text: &str) -> Result<Membrane, NotationError> {
        super::readable(text)?;
        let mut residues = String::new();
        let mut topology = None;
        for (number, line) in text.lines().enumerate() {
            if let Some(own) = line.trim_start().strip_prefix(TOPOLOGY) {
                topology = Some((number + 1, line.len() - own.trim_start().len(), own));
            } else if !line.trim_start().starts_with('>') {
                residues.push_str(line);
            }
        }
        let end = text.lines().count().max(1);
        let missing = NotationError::Syntax {
            line: end,
            column: text.lines().last().map_or(0, |l| l.chars().count()) + 1,
        };
        let (line, before, own) = topology.ok_or(missing)?;
        Membrane::parse(&residues, own).map_err(|error| match error {
            NotationError::Syntax { column, .. } => NotationError::Syntax {
                line,
                column: column + before,
            },
            error => error,
        })
    }

    /// What can stand at the byte `caret` of a text for [`Membrane::read`], as [`Alignment::suggest`] says
    /// it for sequences.
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        let Some(mut aid) = Aid::at(text, caret, say) else {
            return Vec::new();
        };
        let here = aid.here();
        let line = aid.line();
        let Some(own) = line.trim_start().strip_prefix(TOPOLOGY) else {
            let typed = aid.word(char::is_lowercase);
            if line.len() == typed.len() && !text.contains(TOPOLOGY) {
                aid.add(
                    &typed,
                    TOPOLOGY,
                    "where it crosses the membrane",
                    "topology: ",
                );
            }
            return aid.done();
        };
        let own = own.trim_start();
        let Some(side) = own.chars().next_back() else {
            let gap = if line.ends_with(TOPOLOGY) { " " } else { "" };
            aid.add(&here, "o", "begins outside", &format!("{gap}o"));
            aid.add(&here, "i", "begins inside", &format!("{gap}i"));
            return aid.done();
        };
        let outside = own.chars().rev().find(|c| c.is_ascii_alphabetic());
        let (next, means) = if matches!(outside, Some('o' | 'O')) {
            ("i", "then it is inside")
        } else {
            ("o", "then it is outside")
        };
        if side.is_ascii_alphabetic() {
            let numbers = own.split(|c: char| !c.is_ascii_digit());
            let last: usize = numbers
                .filter_map(|n| n.parse().ok())
                .next_back()
                .unwrap_or(0);
            let from = last.saturating_add(LOOP);
            let whole = format!("{from}-{}{next}", from.saturating_add(HELIX - 1));
            aid.add(
                &here,
                &whole,
                "the next crossing, from residue to residue",
                &whole,
            );
        } else if side.is_ascii_digit() {
            let ends = own.rsplit(|c: char| c.is_ascii_alphabetic()).next();
            if ends.is_some_and(|last| last.contains('-')) {
                aid.add(&here, next, means, next);
            } else {
                aid.add(&here, "-", "up to", "-");
            }
        }
        aid.done()
    }

    /// How a text for [`Membrane::read`] is written, for the help beside it.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        const LINES: [(&str, &str); 4] = [
            (
                "QAQITGRPEWIWLALGTALMG",
                "the residues, in as many lines as you like",
            ),
            (
                "topology: o10-29i",
                "outside, a crossing from residue 10 to 29, then inside",
            ),
            ("44-62o", "a further crossing, back to the outside"),
            (">name", "a name, which is not drawn"),
        ];
        hints(&LINES, say)
    }
}

/// The names of a tree in the format Newick, without those with other signs.
fn is_name(c: char) -> bool {
    c.is_alphanumeric() || "_-.+/|".contains(c)
}

#[cfg(feature = "phylogenies")]
impl Phylogeny {
    /// What can stand at the byte `caret` of a text in the format Newick, as [`Alignment::suggest`] says it
    /// for sequences.
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        const BEGIN: [Entry; 2] = [
            ("(A, B)", "an ancestor with two branches", "(A‸,B)"),
            ("(…)", "an ancestor with branches", "(‸)"),
        ];
        let Some(mut aid) = Aid::at(text, caret, say) else {
            return Vec::new();
        };
        let here = aid.here();
        let quotes = aid.before.matches('\'').count();
        if quotes % 2 == 1 || aid.before.rfind('[') > aid.before.rfind(']') {
            return Vec::new();
        }
        let typed = aid.word(is_name);
        let sign = aid.before[..typed.start].trim_end().chars().next_back();
        let open = aid.before.matches('(').count() > aid.before.matches(')').count();
        match sign {
            _ if !typed.is_empty() => {}
            None | Some('(' | ',') => {
                aid.all(&here, &BEGIN);
                return aid.done();
            }
            Some(':') => {
                aid.add(&here, "1", "the length of the branch", "1");
                return aid.done();
            }
            Some(';') => return aid.done(),
            _ => {}
        }
        if sign != Some(':') {
            aid.add(&here, ":", "the length of the branch", ":");
        }
        if open {
            aid.add(&here, ",", "a further branch", ",");
            aid.add(&here, ")", "the end of the branches", ")");
        } else {
            aid.add(&here, ";", "the end of the tree", ";");
        }
        aid.done()
    }

    /// How a text in the format Newick is written, for the help beside it.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        const LINES: [(&str, &str); 6] = [
            ("(Human,Chimp)", "two that share an ancestor"),
            ("(Human,Chimp)Hominini", "the ancestor has a name"),
            ("Human:6.5", "the length of the branch to it"),
            ("Homo_sapiens", "a name with a space"),
            ("(A,B)95", "how sure this ancestor is"),
            (
                "((A:1,B:1):2,C:3);",
                "a whole tree, which ends with a semicolon",
            ),
        ];
        hints(&LINES, say)
    }
}

/// The bytes of a residue, counted from 1 among those of its sequence.
fn residue(text: &str, index: usize, place: usize) -> Option<Range<usize>> {
    let (mut now, mut seen, mut from) = (None, 0, 0);
    for line in text.split_inclusive('\n') {
        let own = line.trim_start();
        if own.starts_with('>') {
            now = Some(now.map_or(0, |n: usize| n + 1));
        } else if now.unwrap_or(0) == index && !own.starts_with(TOPOLOGY) {
            for (at, c) in line.char_indices().filter(|(_, c)| !c.is_whitespace()) {
                // The reader counts bytes.
                if (seen + 1..=seen + c.len_utf8()).contains(&place) {
                    return Some(from + at..from + at + c.len_utf8());
                }
                seen += c.len_utf8();
            }
        }
        from += line.len();
    }
    None
}

/// The bytes of a crossing in the line of them.
fn stretch(text: &str, index: usize) -> Option<Range<usize>> {
    let start = text.find(TOPOLOGY)? + TOPOLOGY.len();
    let line = text[start..].split('\n').next()?;
    let mut from = start;
    let mut count = 0;
    for part in line.split(['o', 'O', 'i', 'I']) {
        if !part.trim().is_empty() {
            if count == index {
                return Some(from..from + part.trim_end().len());
            }
            count += 1;
        }
        from += part.len() + 1;
    }
    None
}

impl NotationError {
    /// The error in words, with the bytes of `text` that it is about: a text in the format FASTA or Newick,
    /// or one for [`Membrane::read`]. `say` gives the words in the language of the user.
    pub fn mistake(&self, text: &str, say: Say<'_>) -> SourceMistake {
        let name = |index: usize| {
            let line = sequences(text).get(index).map(|(line, _)| *line);
            line.map(|line| whole_line(text, line))
        };
        let (at, words) = match *self {
            NotationError::Syntax { line, column } => (
                Some(at_place(text, line, column)),
                "This cannot stand here, or something is missing before it.",
            ),
            NotationError::Empty => (None, "There is nothing to draw yet."),
            NotationError::UnknownResidue { index, place } => {
                (residue(text, index, place), "This letter is no residue.")
            }
            NotationError::UnequalLength { index } => (
                name(index),
                "This sequence is not as long as the first one. Fill it with gaps.",
            ),
            NotationError::Duplicate { index } => (name(index), "This name is there already."),
            NotationError::InvalidStretch { index } => (
                stretch(text, index),
                "This crossing does not fit: it has 3 to 60 residues, lies within the sequence, and begins after the one before.",
            ),
            NotationError::LimitExceeded { .. } => (None, "This is too much to draw."),
            NotationError::Unknown { .. }
            | NotationError::Cycle { .. }
            | NotationError::InvalidNumber { .. } => {
                (None, "Something is named that does not fit the rest.")
            }
        };
        SourceMistake {
            at,
            words: say(words),
            drawn: false,
        }
    }
}
