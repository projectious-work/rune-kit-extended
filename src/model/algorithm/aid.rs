//! What helps to write an algorithm: the statements that can stand at the caret (`notation-source`).

use super::source::statement;
use super::{Algorithm, AlgorithmError, AlgorithmFault, StepKind};
use crate::model::base::aid::{Aid, Entry, Say, hints, whole_line};
use crate::model::base::{SourceHint, SourceMistake, SourceOption};
use crate::model::math::aid::offer;

const STATEMENTS: [Entry; 14] = [
    (r"\State", "a statement", r"\State ‸"),
    (
        r"\If{…}",
        "what is done if something holds",
        "\\If{‸}\n\\EndIf\n",
    ),
    (
        r"\For{…}",
        "what is done for a range",
        "\\For{‸}\n\\EndFor\n",
    ),
    (
        r"\ForAll{…}",
        "what is done for each of something",
        "\\ForAll{‸}\n\\EndFor\n",
    ),
    (
        r"\While{…}",
        "what is done as long as something holds",
        "\\While{‸}\n\\EndWhile\n",
    ),
    (
        r"\Repeat",
        "what is done until something holds",
        "\\Repeat\n‸\n\\Until{}\n",
    ),
    (
        r"\Loop",
        "what is done without an end",
        "\\Loop\n‸\n\\EndLoop\n",
    ),
    (r"\Return", "the result", r"\Return ‸"),
    (
        r"\Function{…}{…}",
        "a function: its name and what it takes",
        "\\Function{‸}{}\n\\EndFunction\n",
    ),
    (
        r"\Procedure{…}{…}",
        "a procedure: its name and what it takes",
        "\\Procedure{‸}{}\n\\EndProcedure\n",
    ),
    (r"\Require", "what is given", r"\Require ‸"),
    (r"\Ensure", "what comes out", r"\Ensure ‸"),
    (
        r"\Comment{…}",
        "a remark at the end of the line",
        r"\Comment{‸}",
    ),
    (r"\caption{…}", "the title", "\\caption{‸}\n"),
];

/// The command that closes a block.
fn end(kind: StepKind) -> Option<Entry> {
    Some(match kind {
        StepKind::If => (r"\EndIf", "ends what is open", "\\EndIf\n"),
        StepKind::For | StepKind::ForAll => (r"\EndFor", "ends what is open", "\\EndFor\n"),
        StepKind::While => (r"\EndWhile", "ends what is open", "\\EndWhile\n"),
        StepKind::Repeat => (
            r"\Until{…}",
            "ends what is open with its condition",
            "\\Until{‸}\n",
        ),
        StepKind::Loop => (r"\EndLoop", "ends what is open", "\\EndLoop\n"),
        StepKind::Procedure => (r"\EndProcedure", "ends what is open", "\\EndProcedure\n"),
        StepKind::Function => (r"\EndFunction", "ends what is open", "\\EndFunction\n"),
        _ => return None,
    })
}

/// The block that is open at the end of a text, if there is one.
fn open(text: &str) -> Option<StepKind> {
    let mut open: Vec<StepKind> = Vec::new();
    for part in text.split('\\').skip(1) {
        let name: &str = part.split(|c: char| !c.is_ascii_alphabetic()).next()?;
        match statement(name) {
            Some((kind, _)) if kind.opens() => open.push(kind),
            Some((kind, _)) if kind.only_closes() || kind == StepKind::Until => {
                open.pop();
            }
            _ => {}
        }
    }
    open.pop()
}

impl Algorithm {
    /// What can stand at the byte `caret` of a text in the notation of `algpseudocode`, which may have
    /// mistakes: the end of the open block, statements, and within dollar signs what a formula takes.
    /// `say` gives the details in the language of the user, such as
    /// [`NotationMessages::say`](crate::view::messages::NotationMessages::say).
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        let Some(mut aid) = Aid::at(text, caret, say) else {
            return Vec::new();
        };
        let line = aid.line();
        if line.replace(r"\$", "").matches('$').count() % 2 == 1 {
            let inner = line.rsplit('$').next().unwrap_or_default();
            offer(&mut aid, inner);
            return aid.done();
        }
        let word = aid.word(|c| c.is_ascii_alphabetic());
        let command = aid.before[..word.start].ends_with('\\');
        let typed = if command {
            word.start - 1..word.end
        } else if line.trim().is_empty() || line.ends_with(' ') {
            aid.here()
        } else {
            word
        };
        let block = open(&aid.before[..typed.start]);
        if let Some(end) = block.and_then(end) {
            aid.all(&typed, &[end]);
        }
        if block == Some(StepKind::If) {
            const MORE: [Entry; 2] = [
                (
                    r"\ElsIf{…}",
                    "otherwise, if something else holds",
                    "\\ElsIf{‸}\n",
                ),
                (r"\Else", "otherwise", "\\Else\n"),
            ];
            aid.all(&typed, &MORE);
        }
        if !command {
            aid.add(&typed, "$…$", "a formula", "$‸$");
        }
        aid.all(&typed, &STATEMENTS);
        aid.done()
    }

    /// How an algorithm is written, for the help beside it.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        const LINES: [(&str, &str); 9] = [
            (
                r"\State $x \gets 0$",
                "a statement, with a formula between dollar signs",
            ),
            (
                r"\If{$x > 0$} … \Else … \EndIf",
                "what is done if something holds, and otherwise",
            ),
            (
                r"\For{$i = 1$ to $n$} … \EndFor",
                "what is done for a range",
            ),
            (
                r"\While{$b \neq 0$} … \EndWhile",
                "what is done as long as something holds",
            ),
            (
                r"\Repeat … \Until{$x = y$}",
                "what is done until something holds",
            ),
            (
                r"\Function{Name}{$a, b$} … \EndFunction",
                "a function: its name and what it takes",
            ),
            (r"\State \Return $x$", "the result"),
            (r"\Comment{Text}", "a remark at the end of the line"),
            (r"\Require, \Ensure", "what is given and what comes out"),
        ];
        hints(&LINES, say)
    }
}

impl AlgorithmError {
    /// The line of `text` that the error is about, for a [`SourceMistake`] with the words of
    /// [`AlgorithmMessages::reason`](crate::view::messages::AlgorithmMessages::reason).
    pub fn mistake(&self, text: &str, words: impl Into<String>) -> SourceMistake {
        match self.fault() {
            AlgorithmFault::Empty | AlgorithmFault::TooLong => SourceMistake::anywhere(words),
            _ => SourceMistake::new(whole_line(text, self.line()), words),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_statement_that_is_offered_can_be_read() {
        for (label, _, insert) in STATEMENTS {
            let text = format!("{}\n\\State y", insert.replace('‸', "x"));
            assert!(Algorithm::parse(&text).is_ok(), "{label}");
        }
        for (write, _) in [(r"\Repeat x \Until{y}", ()), (r"\If{a} \Else \EndIf", ())] {
            assert!(Algorithm::parse(write).is_ok());
        }
    }

    #[test]
    fn the_open_block_ends_first() {
        let say = |text: &str| text.to_owned();
        let labels = |text: &str| -> Vec<String> {
            let all = Algorithm::suggest(text, text.len(), &say);
            all.into_iter().map(|o| o.label).collect()
        };
        assert_eq!(
            labels("\\While{x}\n\\If{y}\n  ")[..2],
            [r"\EndIf", r"\ElsIf{…}"]
        );
        assert_eq!(labels("\\While{x}\n\\If{y}\n\\EndIf\n\\E")[0], r"\EndWhile");
        assert!(labels(r"\State $a \le").contains(&r"\leq".to_owned()));
        assert!(!labels(r"\State $a$ ").contains(&r"\leq".to_owned()));
    }
}
