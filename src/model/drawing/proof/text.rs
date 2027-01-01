//! A proof as text: one line for each statement, with what it follows from (`diagram-texts`).

use std::collections::{BTreeMap, BTreeSet};

use super::super::notation::{NotationError, Word, before_caret, lines, quotes};
use super::super::parts::{Aid, NOT_DRAWN, Reader, Say, apart, guide, readable};
#[cfg(test)]
use super::super::parts::{helps, offered};
use super::{MOST_STEPS, Proof, ProofLine, ProofStep};
use crate::model::base::{MOST_AIDED, ModelError, SourceHint, SourceOption};

const NOTHING: &str = "Write a statement, such as: a \"$A$\"";
const FROM: &str = "Write the names of statements behind from, such as: from a, b";
const LOOKS: &str = "A statement can have a text in quotes, from, by, double, dashed and bare.";

const LINES: [(&str, ProofLine, &str); 3] = [
    (
        "double",
        ProofLine::Double,
        "two lines: several steps in one",
    ),
    ("dashed", ProofLine::Dashed, "a step that is left out"),
    ("bare", ProofLine::None, "no line above it"),
];

const HINTS: [(&str, &str); 7] = [
    (
        "a \"$A \\land B$\"",
        "a statement; a formula stands between $ and $",
    ),
    ("b \"$B$\" from a", "follows from the statement a"),
    (
        "c \"$C$\" from a, b",
        "follows from both, from left to right",
    ),
    (
        "d \"$B$\" from a by \"$\\land E$\"",
        "the name of the rule, beside the line",
    ),
    (
        "e \"$A \\vdash A$\" by \"Ax\"",
        "an axiom: a rule, and nothing before it",
    ),
    (
        "f \"$D$\" from a double",
        "the line above it: double, dashed or bare",
    ),
    ("# note", "only for the reader"),
];

impl Proof {
    /// Reads a proof from a text with one line for each statement, in any order. What stands between dollar
    /// signs is a formula, as with [`Proof::formulas`]:
    ///
    /// ```
    /// # use rune_kit_extended::model::drawing::Proof;
    /// let text = r#"
    /// both "$A \land B$"
    /// one "$A$" from both by "$\land E$"
    /// "#;
    /// assert_eq!(Proof::parse(text)?.conclusion().unwrap().id().as_str(), "one");
    /// # Ok::<(), rune_kit_extended::model::drawing::NotationError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`NotationError`] with the place and the reason.
    pub fn parse(text: &str) -> Result<Proof, NotationError> {
        let lines = lines(text)?;
        if lines.is_empty() {
            return Err(NotationError::new(text.len()..text.len(), NOTHING));
        }
        if let Some(line) = lines.get(MOST_STEPS) {
            return Err(NotationError::new(line.at.clone(), "Too many statements."));
        }
        let mut names = BTreeMap::new();
        let mut steps = Vec::with_capacity(lines.len());
        for line in &lines {
            let mut reader = Reader::of(line);
            let name = reader.name(NOTHING)?;
            if names.insert(name.text.as_str(), name).is_some() {
                let words = "There is a statement with this name already.";
                return Err(NotationError::new(name.at.clone(), words));
            }
            steps.push(step(name, reader)?);
        }
        let mut used = BTreeSet::new();
        for word in steps.iter().flat_map(|(_, from)| from) {
            let fail = |words| Err(NotationError::new(word.at.clone(), words));
            if !names.contains_key(word.text.as_str()) {
                return fail("There is no statement with this name. Give it a line of its own.");
            }
            if !used.insert(word.text.as_str()) {
                return fail(
                    "Something follows from this statement already. Write it once more with another name.",
                );
            }
        }
        // In the order of the lines.
        let mut last = lines.iter().map(|line| &line.words[0]);
        let mut last = last.by_ref().filter(|w| !used.contains(w.text.as_str()));
        if let (Some(first), Some(_)) = (last.next(), last.next()) {
            let words = "Nothing follows from this statement yet. Name it behind from; only one is the last.";
            return Err(NotationError::new(first.at.clone(), words));
        }
        let steps = steps.into_iter().map(|(step, _)| step).collect();
        let proof = Proof::new(steps).map_err(|error| {
            let words = match error {
                ModelError::LimitExceeded { .. } => "Too many statements stand above each other.",
                ModelError::InvalidDomain => "Some statements follow from each other in a circle.",
                _ => NOT_DRAWN,
            };
            NotationError::new(0..0, words)
        })?;
        Ok(proof.formulas())
    }

    /// The proof as text, which [`Proof::parse`] reads as the same one with formulas. It refuses the text of
    /// a proof without a step, with a step whose identity is empty, or that is longer than
    /// [`MOST_NOTATION_BYTES`](crate::model::drawing::MOST_NOTATION_BYTES).
    pub fn write(&self) -> String {
        let mut out = String::new();
        for step in &self.steps {
            let id = step.id.as_str();
            out.push_str(&apart(id, &[]));
            if step.words != id {
                out.push_str(&format!(" {}", quotes(&step.words)));
            }
            if !step.premises.is_empty() {
                let names = step.premises.iter().map(|id| apart(id.as_str(), &[]));
                out.push_str(&format!(" from {}", names.collect::<Vec<_>>().join(", ")));
            }
            if let Some(rule) = &step.rule {
                out.push_str(&format!(" by {}", quotes(rule)));
            }
            if let Some((word, ..)) = LINES.iter().find(|(_, line, _)| *line == step.line) {
                out.push_str(&format!(" {word}"));
            }
            out.push('\n');
        }
        out
    }

    /// What can stand at the byte `caret` of the text of a proof. `say` gives the details in the language of
    /// the user, such as [`DrawingMessages::say`](crate::view::messages::DrawingMessages::say).
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        if text.len() > MOST_AIDED {
            return Vec::new();
        }
        let Some((words, typed)) = before_caret(text, caret) else {
            return Vec::new();
        };
        let mut aid = Aid::new(text, typed, caret, say);
        let Some((own, rest)) = words.split_first() else {
            if aid.is_typing() {
                aid.behind = true;
                looks(&[], &mut aid);
            } else {
                let count = readable(text).count() + 1;
                let known: BTreeSet<_> =
                    readable(text).map(|words| words[0].text.clone()).collect();
                let free = (count..)
                    .map(|n| format!("s{n}"))
                    .find(|n| !known.contains(n));
                aid.names(free.iter(), "a new statement");
            }
            return aid.out;
        };
        let last = rest.last();
        let from = rest.iter().position(|w| w.is("from"));
        if last.is_some_and(|w| w.is("from") || w.is(",")) {
            aid.names(&open(text, own, aid.typed.start), "not used yet");
            if aid.is_typing() {
                aid.add(",", "one more statement", ", ", 0);
            }
        } else if last.is_some_and(|w| w.is("by")) {
            for rule in rules(text) {
                aid.put(&rule, "the name of a rule", &quotes(&rule), 0);
            }
            aid.put("\"…\"", "the name of a rule", "\"\"", 1);
        } else {
            // Only names stand between `from` and the caret.
            let names = from.is_some_and(|at| {
                rest[at..]
                    .iter()
                    .all(|w| !w.is("by") && !LINES.iter().any(|(word, ..)| w.is(word)))
            });
            if names && !aid.is_typing() {
                aid.put(",", "one more statement", ", ", 0);
            }
            looks(rest, &mut aid);
        }
        aid.out
    }

    /// How a proof is written, for the help beside its text.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        guide(&HINTS, say)
    }
}

/// What a statement can still have.
fn looks(rest: &[Word], aid: &mut Aid<'_>) {
    let has = |name: &str| rest.iter().any(|w| w.is(name));
    if rest.is_empty() {
        aid.more("\"…\"", "the statement in words", "\"\"", 1);
        aid.more("\"$…$\"", "the statement as a formula", "\"$$\"", 2);
    }
    if !has("from") {
        aid.more("from", "what it follows from", "from ", 0);
    }
    if !has("by") {
        aid.more("by", "the name of the rule", "by ", 0);
    }
    if !LINES.iter().any(|(word, ..)| has(word)) {
        for (word, _, detail) in LINES {
            aid.more(word, detail, word, 0);
        }
    }
}

/// The names of the statements from which nothing follows, the last ones first. `own` is the statement
/// that is being written, and at the byte `typed` begins the word that is being typed.
fn open(text: &str, own: &Word, typed: usize) -> Vec<String> {
    let (mut names, mut used) = (Vec::new(), BTreeSet::new());
    for words in readable(text) {
        if words[0].at.start != own.at.start
            && let Some(name) = words[0].name()
        {
            names.push(name.to_owned());
        }
        let from = words.iter().skip_while(|w| !w.is("from")).skip(1);
        let mut from = from.peekable();
        while let Some(word) = from.next() {
            if word.at.start != typed {
                used.insert(word.text.clone());
            }
            if from.next_if(|w| w.is(",")).is_none() {
                break;
            }
        }
    }
    let free = names.into_iter().rev().filter(|name| !used.contains(name));
    free.map(|name| apart(&name, &[])).collect()
}

/// The names of the rules of a text, each once.
fn rules(text: &str) -> BTreeSet<String> {
    let named = readable(text).filter_map(|words| {
        let mut rest = words.into_iter().skip_while(|w| !w.is("by")).skip(1);
        rest.next()?.name().map(str::to_owned)
    });
    named.filter(|name| !name.is_empty()).collect()
}

fn step<'l>(
    name: &Word,
    mut reader: Reader<'l>,
) -> Result<(ProofStep, Vec<&'l Word>), NotationError> {
    let words = reader.quoted().unwrap_or(&name.text);
    let mut step = ProofStep::new(&name.text, words);
    let mut from = Vec::new();
    while let Some(word) = reader.peek() {
        if reader.once("from")? {
            from.push(reader.name(FROM)?);
            while reader.takes(",") {
                from.push(reader.name(FROM)?);
            }
        } else if reader.once("by")? {
            let rule = reader.text("Write the name of the rule in quotes, such as: by \"Ax\"")?;
            step.rule = Some(rule.to_owned());
        } else if let Some((_, line, _)) = LINES.iter().find(|(name, ..)| word.is(name)) {
            if step.line != ProofLine::Solid {
                return Err(reader.fail("This stands in the line already."));
            }
            step.line = *line;
            reader.take();
        } else {
            return Err(reader.fail(LOOKS));
        }
    }
    Ok((step.from(from.iter().map(|w| w.text.as_str())), from))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "a \"$[A \\land B]^1$\"\nb \"$B$\" from a by \"$\\land E_2$\" # and\nc by Ax\nd \"D\" from b, c double\n";

    #[test]
    fn a_text_reads_the_same_after_it_was_written() {
        let proof = Proof::parse(TEXT).unwrap();
        assert_eq!(proof.steps[0].words, r"$[A \land B]^1$");
        assert_eq!(proof.premises[3], [1, 2]);
        assert_eq!(
            Proof::parse(&proof.write()).unwrap(),
            proof,
            "{}",
            proof.write()
        );
        let steps = vec![
            ProofStep::new("from", "").rule(""),
            ProofStep::new("a, b", "say \"$x\"").line(ProofLine::None),
            ProofStep::new("by", "\\")
                .from(["from", "a, b"])
                .line(ProofLine::Dashed),
        ];
        let proof = Proof::new(steps).unwrap().formulas();
        assert_eq!(
            Proof::parse(&proof.write()).unwrap(),
            proof,
            "{}",
            proof.write()
        );
    }

    #[test]
    fn mistakes_say_where_they_are() {
        for (text, wrong) in [
            ("", ""),
            ("a\na", "a"),
            ("a from", ""),
            ("a from b", "b"),
            ("a\nb from a,", ""),
            ("a\nb from a\nc from a", "a"),
            ("a\nb", "a"),
            ("a from b\nb from a", ""),
            ("a by", ""),
            ("a by x by y", "by"),
            ("a double bare", "bare"),
            ("a thick", "thick"),
            (", a", ","),
        ] {
            let error = Proof::parse(text).unwrap_err();
            assert_eq!(&text[error.at.clone()], wrong, "{text}: {error}");
        }
        let deep = |many: usize| -> String {
            (1..many).fold("s0\n".into(), |text, n| {
                format!("{text}s{n} from s{}\n", n - 1)
            })
        };
        assert!(Proof::parse(&deep(200)).is_ok());
        assert!(
            Proof::parse(&deep(201))
                .unwrap_err()
                .words
                .contains("above")
        );
        assert!(
            Proof::parse(&deep(MOST_STEPS + 1))
                .unwrap_err()
                .words
                .contains("many")
        );
    }

    #[test]
    fn the_options_follow_the_line() {
        let at = |marked: &str| offered(marked, Proof::suggest);
        assert_eq!(at("a\n¦"), ["s2"]);
        assert_eq!(at("a\nb\nc from b\nd \"D\" from ¦"), ["c", "a"]);
        assert_eq!(at("a\nb from a ¦"), [",", "by", "double", "dashed", "bare"]);
        assert_eq!(at("a by \"x y\"\nb by ¦"), ["x y", "\"…\""]);
        assert_eq!(at("a \"A\" from b by c bare ¦"), [""; 0]);
    }

    #[test]
    fn every_option_and_line_of_the_help_can_be_read() {
        let around = |line: &str| {
            let (own, from) = line.split_at(1);
            match (own, from.contains(", "), from.contains("from")) {
                ("#", ..) => format!("a\n{line}"),
                (_, true, _) => format!("a\nb\n{line}"),
                (_, _, true) => format!("a\n{line}"),
                _ => line.to_owned(),
            }
        };
        helps(TEXT, around, Proof::suggest, Proof::hints, |text| {
            Proof::parse(text).map(drop)
        });
    }
}
