//! What can stand at the caret: the walk along the words before it, with the names of the other lines.

use std::collections::{BTreeMap, BTreeSet};

use super::walk::{Expect, far_enough};
use super::{
    Group, Read, Say, SourceOption, Speech, Start, Value, Walk, Word, before_caret, lines,
    notation, option,
};
use crate::model::drawing::figure::FUNCTIONS;

pub(super) const POINT: &str = "to the right and down";
pub(super) const JOINT: &str = "a point of another line";
pub(super) const VARIABLE: &str = "the variable";
pub(super) const FUNCTION: &str = "a function";
pub(super) const HERE: &str = "a number to the right and one upwards or down";

/// The most points of other lines that are offered.
const MOST_POINTS: usize = 200;

/// What the lines beside that of the caret have.
#[derive(Default)]
struct Known {
    /// Names in the order of the text, with their groups and what they stand for.
    names: Vec<(String, Group, &'static str)>,
    outputs: BTreeMap<String, Vec<String>>,
    points: Vec<[i64; 2]>,
}

impl Known {
    fn has(&self, name: &str) -> bool {
        self.names.iter().any(|(own, ..)| own == name)
    }

    fn add(&mut self, read: &Read, joins: bool) {
        for value in &read.values {
            match value {
                Value::Outputs(outputs) => {
                    let names = outputs.iter().map(|(named, _)| named.name.clone());
                    self.outputs.insert(read.id.name.clone(), names.collect());
                }
                Value::Numbers(numbers) if joins && self.points.len() < MOST_POINTS => {
                    let (points, _) = numbers.as_chunks::<2>();
                    let whole = points.iter().map(|p| p.map(|v| v as i64));
                    self.points.extend(whole);
                }
                _ => {}
            }
        }
    }
}

impl Speech {
    /// What can stand at the byte `caret`. `say` gives the details in the language of the user.
    pub(in crate::model::drawing) fn suggest(
        &self,
        text: &str,
        caret: usize,
        say: Say<'_>,
    ) -> Vec<SourceOption> {
        if text.len() > super::MOST_AIDED {
            return Vec::new();
        }
        let Some((mut words, typed)) = before_caret(text, caret) else {
            return Vec::new();
        };
        let known = self.known(text, caret);
        let mut out = Vec::new();
        let letters = &text[typed.clone()];
        let expect = self.expect(text, &words, typed.start);
        // A name that is not there yet is still being typed, so that nothing follows it.
        let bare = letters.trim_start_matches('!');
        let unknown = expect.iter().any(|e| matches!(e, Expect::Names(..)))
            && !expect.iter().any(|e| matches!(e, Expect::New))
            && !known.has(bare);
        for expect in &expect {
            self.options(expect, &known, &words, letters, &mut |label, means, put| {
                // In a formula only the letters at its end are the word.
                let from = if matches!(expect, Expect::Formula) {
                    let rest = letters.trim_end_matches(|c: char| c.is_ascii_alphabetic());
                    typed.start + rest.len()
                } else {
                    typed.start
                };
                let new = if from == typed.start {
                    option(text, &(from..caret), label, say(means), put)
                } else {
                    SourceOption::new(label, say(means), from..caret, put)
                };
                out.push(new);
            });
        }
        if !typed.is_empty() && !unknown {
            words.push(Word {
                kind: notation::Kind::Plain,
                text: letters.to_owned(),
                at: typed.clone(),
            });
            for expect in &self.expect(text, &words, caret) {
                if matches!(expect, Expect::Formula) {
                    continue;
                }
                self.options(expect, &known, &words, "", &mut |label, means, put| {
                    out.push(option(text, &(caret..caret), label, say(means), put));
                });
            }
        }
        // Where the caret goes within quotes.
        let quotes = |option: SourceOption| {
            let back =
                usize::from(option.insert.ends_with("\"\"") || option.insert.ends_with("()"));
            option.back(back)
        };
        let mut seen = BTreeSet::new();
        out.retain(|o| seen.insert((o.replace.start, o.label.clone())));
        out.into_iter().map(quotes).collect()
    }

    fn expect(&self, text: &str, words: &[Word], end: usize) -> Vec<Expect> {
        let mut walk = Walk::new(self, text, words, end);
        // What is missing at the end is what can follow.
        let _ = walk.line();
        walk.expect
    }

    /// The names, outputs and points of all lines but that of the caret.
    fn known(&self, text: &str, caret: usize) -> Known {
        let mut known = Known::default();
        let mut from = 0;
        for line in text.split_inclusive('\n') {
            let to = from + line.len();
            let own = (from..to).contains(&caret) || (caret == to && !line.ends_with('\n'));
            from = to;
            // A line with a mistake does not hide the others.
            let read = lines(line).unwrap_or_default().into_iter().next();
            let Some(read) = read.filter(|_| !own) else {
                continue;
            };
            let words = read.words.as_slice();
            if let [first, second, ..] = words
                && let Some(name) = first.name()
                && let Some((form, group)) = self.forms.iter().find_map(|form| match form.start {
                    Start::New(group) if second.is(form.word) => Some((form, group)),
                    _ => None,
                })
            {
                known.names.push((name.to_owned(), group, form.means));
            }
            if let Ok(read) = Walk::new(self, line, words, read.at.end).line() {
                known.add(&read, self.joins);
            }
        }
        known.points.sort_unstable();
        known.points.dedup();
        known
    }

    /// The options for one thing that can stand here, each with its meaning and what it puts there.
    fn options(
        &self,
        expect: &Expect,
        known: &Known,
        words: &[Word],
        typed: &str,
        put: &mut dyn FnMut(&str, &str, &str),
    ) {
        match expect {
            Expect::Word(word, means, insert) => put(word, means, insert),
            Expect::New => {
                let (prefix, means) = self.name;
                let mut free = (1..).map(|n| format!("{prefix}{n}"));
                if let Some(name) = free.find(|name| !known.has(name)) {
                    put(&name, means, &format!("{name} "));
                }
            }
            Expect::Form(form) => {
                let first = words.first().map_or("", |word| word.text.as_str());
                // A name that is there already begins no new line.
                if matches!(form.start, Start::Known(_)) == known.has(first) {
                    let space = if form.args.is_empty() { "" } else { " " };
                    put(form.word, form.means, &format!("{}{space}", form.word));
                }
            }
            Expect::Names(group, sign) => {
                let turned = if typed.starts_with('!') { "!" } else { "" };
                for (name, own, means) in &known.names {
                    if own & group == 0 {
                        continue;
                    }
                    let name = format!("{turned}{}", signal(name));
                    if sign.is_empty() {
                        put(&name, means, &name);
                    } else {
                        put(&format!("{name} {sign}"), means, &format!("{name} {sign} "));
                    }
                }
            }
            // Not a place, but two numbers of another kind.
            Expect::Point(scale, _) if scale.least >= 0.0 => {
                put("1, 40", super::walk::DIGIT, "1, 40");
            }
            Expect::Point(_, near) => {
                let free = |at: &[i64; 2]| far_enough(at.map(|v| v as f64), *near);
                let others: Vec<_> = known.points.iter().filter(|at| free(at)).collect();
                for [x, y] in &others {
                    let point = format!("{x}, {y}");
                    put(&point, JOINT, &point);
                }
                if others.is_empty() {
                    let at = if free(&[0, 0]) { "0, 0" } else { "4, 0" };
                    put(at, if self.joins { POINT } else { HERE }, at);
                }
            }
            Expect::Output(name, colon) => {
                for output in known.outputs.get(name).into_iter().flatten() {
                    let output = notation::written(output);
                    if *colon {
                        put(
                            &format!(":{output}"),
                            super::walk::OUT,
                            &format!(":{output}"),
                        );
                    } else {
                        put(&output, super::walk::OUT, &output);
                    }
                }
            }
            Expect::Formula => {
                put("x", VARIABLE, "x");
                for name in FUNCTIONS {
                    put(&format!("{name}()"), FUNCTION, &format!("{name}()"));
                }
            }
        }
    }
}

/// A name where a sign before it would mean something else.
pub(in crate::model::drawing) fn signal(name: &str) -> String {
    if name.starts_with('!') {
        return notation::quotes(name);
    }
    notation::written(name)
}
