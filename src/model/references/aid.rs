//! What helps to write a Markdown text with labels and references (`notation-source`).

use super::{ReferenceFault, References};
use crate::model::base::aid::{Aid, Entry, Say, hints, short};
use crate::model::base::{SourceHint, SourceMistake, SourceOption};

const BLOCKS: [Entry; 12] = [
    ("# ", "a heading; ## stands one level lower", "# "),
    ("- ", "an item of a list", "- "),
    ("1. ", "an item with a number", "1. "),
    ("- [ ] ", "a task", "- [ ] "),
    ("> ", "a quotation", "> "),
    ("```", "lines of code", "```\n‸\n```\n"),
    ("| … | … |", "a table", "| ‸ |  |\n| --- | --- |\n|  |  |\n"),
    ("$$", "a formula on a line of its own", "$$\n‸\n$$\n"),
    (
        "> [!theorem]",
        "a theorem with a label",
        "> [!theorem] {#thm:‸}\n> ",
    ),
    ("> [!proof]", "a proof", "> [!proof]\n> "),
    ("![…](…)", "a picture", "![‸]()"),
    ("---", "a line across", "---\n"),
];
const WORDS: [Entry; 7] = [
    ("**…**", "bold", "**‸**"),
    ("*…*", "italic", "*‸*"),
    ("`…`", "code within a line", "`‸`"),
    ("[…](…)", "a link", "[‸]()"),
    ("$…$", "a formula within a line", "$‸$"),
    ("~~…~~", "struck out", "~~‸~~"),
    ("@…", "a reference to a label", "@‸"),
];
const STATEMENTS: [(&str, &str); 13] = [
    ("theorem", "a theorem"),
    ("lemma", "a lemma"),
    ("proposition", "a proposition"),
    ("corollary", "a corollary"),
    ("conjecture", "a conjecture"),
    ("claim", "a claim"),
    ("axiom", "an axiom"),
    ("assumption", "an assumption"),
    ("definition", "a definition"),
    ("example", "an example"),
    ("exercise", "an exercise"),
    ("remark", "a remark"),
    ("proof", "a proof"),
];

/// The labels of a text, each with the words of its line.
fn labels(text: &str) -> impl Iterator<Item = (&str, &str)> {
    let braces = text.match_indices("{#").filter_map(|(at, sign)| {
        let inner = &text[at + sign.len()..];
        let label = inner.split(['}', ' ', '\n']).next()?;
        let words = text[..at].rsplit('\n').next()?;
        let words = words.trim_start_matches(['#', '>', ' ', '-', '*']);
        let words = words.strip_prefix("[!").map_or(words, |rest| {
            rest.split_once(']').map_or("", |(_, title)| title)
        });
        Some((label, words.trim_start_matches(": ")))
    });
    let commands = text.match_indices(r"\label{").filter_map(|(at, sign)| {
        let label = text[at + sign.len()..].split(['}', '\n']).next()?;
        Some((label, ""))
    });
    braces
        .chain(commands)
        .filter(|(label, _)| super::marks::is_label(label))
}

impl References {
    /// What can stand at the byte `caret` of a Markdown text with labels and references: the signs of
    /// blocks at the start of a line, those of words within it, kinds of theorems, and after an `@` the
    /// labels that the text has. `say` gives the details in the language of the user, such as
    /// [`NotationMessages::say`](crate::view::messages::NotationMessages::say).
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        const MOST: usize = 300;
        let Some(mut aid) = Aid::at(text, caret, say) else {
            return Vec::new();
        };
        let (line, here) = (aid.line(), aid.here());
        let start = line.trim_start_matches([' ', '>']);
        let typed = aid.word(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | ':' | '.' | '-'));
        let own = &aid.before[..typed.start];
        if let Some(kind) = start.strip_prefix("[!").filter(|kind| !kind.contains(']')) {
            let typed = caret - kind.len()..caret;
            for (name, means) in STATEMENTS {
                aid.add(&typed, name, means, &format!("{name}] "));
            }
            return aid.done();
        }
        let command = [r"\ref{", r"\cref{", r"\eqref{"];
        let refers = own.ends_with('@') || command.iter().any(|sign| own.ends_with(sign));
        if refers {
            let mut seen: Vec<&str> = Vec::new();
            for (label, words) in labels(text).take(MOST) {
                if !seen.contains(&label) {
                    aid.add_said(&typed, label, short(words), label);
                    seen.push(label);
                }
            }
            return aid.done();
        }
        if own.ends_with("{#") {
            for (sign, means) in [
                ("thm:", "a theorem"),
                ("eq:", "a formula"),
                ("fig:", "a picture"),
                ("tbl:", "a table"),
                ("sec:", "a heading"),
            ] {
                aid.add(&typed, sign, means, sign);
            }
            return aid.done();
        }
        if aid
            .before
            .lines()
            .filter(|line| line.trim_start().starts_with("```"))
            .count()
            % 2
            == 1
        {
            return aid.done();
        }
        #[cfg(feature = "formulas")]
        if line
            .replace("$$", "")
            .replace(r"\$", "")
            .matches('$')
            .count()
            % 2
            == 1
        {
            let inner = line.rsplit('$').next().unwrap_or_default();
            crate::model::math::aid::offer(&mut aid, inner);
            return aid.done();
        }
        if start.is_empty() {
            aid.all(&here, &BLOCKS);
            aid.all(&here, &WORDS);
        } else if line.ends_with([' ', '(']) {
            aid.all(&here, &WORDS);
        }
        aid.done()
    }

    /// How a Markdown text with labels and references is written, for the help beside it.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        const LINES: [(&str, &str); 9] = [
            ("## Heading {#sec:name}", "a heading with a label"),
            ("**bold**, *italic*, `code`", "words that stand out"),
            ("- one", "a list; 1. counts, - [ ] is a task"),
            (
                "> [!theorem] {#thm:name}",
                "a theorem with a label; its lines begin with >",
            ),
            ("$$ a^2 $$ {#eq:name}", "a formula with a label"),
            ("@thm:name", "a reference: its word and its number"),
            ("[@thm:a; @thm:b]", "two references at once"),
            ("-@thm:name", "the number alone"),
            ("| a | b |", "a table; a line of | --- | follows its head"),
        ];
        hints(&LINES, say)
    }
}

impl ReferenceFault {
    /// The mistake with the bytes of `text` that it is about. `say` gives the words in the language of
    /// the user.
    pub fn mistake(&self, text: &str, say: Say<'_>) -> SourceMistake {
        let (at, words) = match self {
            ReferenceFault::Unknown(label) => {
                let all = super::mentions(text);
                let own = all
                    .into_iter()
                    .find(|mention| mention.labels.contains(label));
                (own.map(|own| own.range), "Nothing has this label.")
            }
            ReferenceFault::Twice(label) => {
                let mut places = labels(text).filter(|(own, _)| own == label);
                let second = places.nth(1).map(|(own, _)| {
                    // The label is a part of the text, so its place is known.
                    let from = own.as_ptr() as usize - text.as_ptr() as usize;
                    from..from + own.len()
                });
                (
                    second,
                    "This label is there twice. References lead to the first one.",
                )
            }
        };
        let mistake = match at {
            Some(at) => SourceMistake::new(at, say(words)),
            None => SourceMistake::anywhere(say(words)),
        };
        // The document shows everything else.
        mistake.still_drawn()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_and_signs_are_offered_where_they_can_stand() {
        let say = |text: &str| text.to_owned();
        let options = |text: &str| References::suggest(text, text.len(), &say);
        let first = |text: &str| {
            options(text)
                .first()
                .map(|o| (o.label.clone(), o.detail.clone()))
        };
        let text = "## Angles {#sec:angles}\n\n> [!theorem] Sum {#thm:sum}\n> All.\n\nSee @";
        assert_eq!(first(text), Some(("sec:angles".into(), "Angles".into())));
        assert_eq!(options(text)[1].detail, "Sum");
        assert_eq!(first("> [!le").map(|o| o.0), Some("theorem".into()));
        assert_eq!(first("a\n").map(|o| o.0), Some("# ".into()));
        assert_eq!(first("```\nx"), None);
        assert_eq!(first("word"), None);
    }

    #[test]
    fn a_fault_has_its_place() {
        let say = |text: &str| text.to_owned();
        let text = "a {#thm:a}\n\nb {#thm:a}\n\n@thm:c";
        let at = |fault: ReferenceFault| fault.mistake(text, &say).at.unwrap();
        assert_eq!(at(ReferenceFault::Twice("thm:a".into())), 16..21);
        assert_eq!(&text[at(ReferenceFault::Unknown("thm:c".into()))], "@thm:c");
    }
}
