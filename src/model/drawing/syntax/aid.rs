//! What helps to write rules: what can stand at the caret, how the parts are written, and where a
//! mistake is.

use std::ops::Range;

use super::text::signs::{self, Kind, Sign};
use super::{Grammar, GrammarError, GrammarSpot};
use crate::model::base::{MOST_AIDED, SourceHint, SourceMistake, SourceOption};

/// Says a text by its English form in the language of the user.
type Say<'a> = &'a dyn Fn(&str) -> String;

impl Grammar {
    /// What can stand at the byte `caret` of a text of rules. There may be mistakes elsewhere in it.
    /// The options are written as the text is: with commas as in ISO 14977, or as the W3C does where
    /// the rules have `::=`. Within quotes and comments there are none, nor in a text above
    /// [`MOST_AIDED`] bytes.
    ///
    /// `say` gives the details in the language of the user, such as
    /// [`DrawingMessages::say`](crate::view::messages::DrawingMessages::say).
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        let Some(before) = text.get(..caret).filter(|_| text.len() <= MOST_AIDED) else {
            return Vec::new();
        };
        // An open quote or comment.
        let Ok(mut signs) = signs::read(before) else {
            return Vec::new();
        };
        let all = signs::read(text).unwrap_or_else(|_| signs.clone());
        let wide = text.contains("::=");
        let commas = all.iter().any(|s| s.kind == Kind::Comma);
        let typed = typed(&mut signs, caret, commas);
        let place = Place {
            before,
            caret,
            wide,
            typed: typed.clone(),
            say,
        };
        let mut names = Names::of(&all, commas, &typed);
        let from = signs
            .iter()
            .rposition(|s| matches!(s.kind, Kind::Define { .. }));
        let line = signs.iter().rposition(|s| s.kind == Kind::End);
        let Some(from) = from.filter(|at| line.is_none_or(|end| end < *at)) else {
            return place.rule(&names, &signs, line);
        };
        // A rule seldom names itself first.
        if let Some(own) = signs[..from].last().and_then(Sign::name) {
            let ends = |name: &String| name == own || name.ends_with(&format!(" {own}"));
            names.known.sort_by_key(ends);
        }
        let body = &signs[from + 1..];
        let mut open = Vec::new();
        for sign in body {
            match sign.kind {
                Kind::Open(c) => open.push(c),
                Kind::Close(_) => drop(open.pop()),
                _ => {}
            }
        }
        let begins = body.last().is_none_or(|s| {
            matches!(
                s.kind,
                Kind::Bar | Kind::Comma | Kind::Open(_) | Kind::Minus
            )
        });
        let mut out = Vec::new();
        if begins {
            out.extend(place.parts(&names));
            // A new name is a part too.
            if !typed.is_empty() {
                out.extend(place.after(open.last().copied()));
            }
        } else {
            out.extend(place.after(open.last().copied()));
            if wide {
                out.extend(place.parts(&names));
                // Without a sign at the end of a rule, the next one begins on a line of its own.
                if open.is_empty() && first_on_line(before, typed.start) {
                    let mut rules = place.rule(&names, &signs, line);
                    rules.append(&mut out);
                    out = rules;
                }
            }
        }
        out
    }

    /// How rules are written, for the help beside their text: in the form of the text, as
    /// [`Grammar::suggest`] writes it.
    pub fn hints(text: &str, say: Say<'_>) -> Vec<SourceHint> {
        let wide = text.contains("::=");
        let lines: &[(&str, &str)] = if wide { &W3C } else { &ISO };
        let hint = |(write, means): &(&str, &str)| {
            let end = if wide && write.contains("::=") {
                "\n"
            } else {
                ""
            };
            SourceHint::new(*write, say(means)).insert(format!("{write}{end}"))
        };
        lines.iter().map(hint).collect()
    }
}

/// The help for the form of ISO 14977.
const ISO: [(&str, &str); 10] = [
    (
        "digit = \"0\" | \"1\" ;",
        "a rule: its name, what it is made of, and the end",
    ),
    ("\"yes\"", "exactly these letters"),
    ("digit", "what the rule of this name says"),
    ("a, b", "one after the other"),
    ("a | b", "one of them"),
    ("[ a ]", "may be left out"),
    ("{ a }", "any number of times, also never"),
    ("( a | b )", "belongs together"),
    (
        "? any letter ?",
        "in words, where letters would be too many",
    ),
    ("3 * a", "exactly so many times"),
];

/// The help for the form of the W3C.
const W3C: [(&str, &str); 10] = [
    (
        "digit ::= '0' | '1'",
        "a rule: its name and what it is made of",
    ),
    ("'yes'", "exactly these letters"),
    ("digit", "what the rule of this name says"),
    ("a b", "one after the other"),
    ("a | b", "one of them"),
    ("a?", "may be left out"),
    ("a*", "any number of times, also never"),
    ("a+", "once or more"),
    ("(a | b)", "belongs together"),
    ("[0-9]", "one of these letters"),
];

impl GrammarError {
    /// The error in words, with the bytes of `text` that it is about. `say` gives the words in the
    /// language of the user.
    pub fn mistake(&self, text: &str, say: Say<'_>) -> SourceMistake {
        let words = match self {
            GrammarError::Empty => "Write a rule, such as: digit = \"0\" | \"1\" ;",
            GrammarError::Unexpected { .. } => {
                "This cannot stand here, or something is missing before it."
            }
            GrammarError::Unclosed { .. } => "Nothing closes this.",
            GrammarError::SecondRule { .. } => "There is a rule with this name already.",
            GrammarError::TooDeep { .. } => "Too many brackets stand within each other.",
            GrammarError::LongText { .. } => "This is too long.",
            GrammarError::TooLarge => "These are too many rules.",
        };
        let words = say(words);
        let spot = match self {
            GrammarError::Unexpected { at }
            | GrammarError::Unclosed { at }
            | GrammarError::SecondRule { at }
            | GrammarError::TooDeep { at }
            | GrammarError::LongText { at } => at,
            GrammarError::Empty | GrammarError::TooLarge => return SourceMistake::anywhere(words),
        };
        SourceMistake::new(word_at(text, byte(text, spot)), words)
    }
}

/// The byte of a place.
fn byte(text: &str, spot: &GrammarSpot) -> usize {
    let lines = text.split_inclusive('\n');
    let line: usize = lines.take(spot.line - 1).map(str::len).sum();
    let rest = text.get(line..).unwrap_or_default();
    let column = rest.char_indices().nth(spot.column - 1);
    line + column.map_or(rest.len(), |(at, _)| at)
}

/// The word that begins at a byte, or the sign there.
fn word_at(text: &str, from: usize) -> Range<usize> {
    let rest = text.get(from..).unwrap_or_default();
    let word = rest.len() - rest.trim_start_matches(signs::in_name).len();
    let sign = rest.chars().next().filter(|c| *c != '\n');
    from..from + word.max(sign.map_or(0, char::len_utf8))
}

/// Takes the name that ends at the caret out of the signs, and gives its bytes. With commas between
/// the parts a name can have several words.
fn typed(signs: &mut Vec<Sign>, caret: usize, commas: bool) -> Range<usize> {
    let mut from = caret;
    // Names do not go over the end of a line.
    let mut first = false;
    while let Some(sign) = signs.last() {
        let here = if from == caret {
            sign.to == caret
        } else {
            commas && !first
        };
        if !here || !matches!(sign.kind, Kind::Name(_)) {
            break;
        }
        (from, first) = (sign.from, sign.first);
        signs.pop();
    }
    from..caret
}

/// Whether nothing but spaces stands before a byte in its line.
fn first_on_line(before: &str, at: usize) -> bool {
    let line = before[..at].rsplit('\n').next().unwrap_or_default();
    line.trim().is_empty()
}

/// The names of a text, in the order in which they come first.
struct Names {
    /// Those with a rule, and those without one yet.
    known: Vec<String>,
    missing: Vec<String>,
}

impl Names {
    /// Without the name that is being typed.
    fn of(signs: &[Sign], commas: bool, typed: &Range<usize>) -> Names {
        let (mut known, mut used) = (Vec::new(), Vec::new());
        let mut at = 0;
        while at < signs.len() {
            let count = signs[at..]
                .iter()
                .enumerate()
                .take_while(|(n, s)| s.name().is_some() && (*n == 0 || !s.first))
                .count();
            if count == 0 {
                at += 1;
                continue;
            }
            let run = &signs[at..at + count];
            at += count;
            let words: Vec<&str> = run.iter().filter_map(Sign::name).collect();
            let defines = matches!(signs.get(at).map(|s| &s.kind), Some(Kind::Define { .. }));
            let own = run[0].from <= typed.start && typed.end <= run[count - 1].to;
            if own && !typed.is_empty() {
                continue;
            }
            if defines {
                known.push(words.join(" "));
            } else if commas {
                used.push(words.join(" "));
            } else {
                used.extend(words.into_iter().map(str::to_owned));
            }
        }
        let mut seen: std::collections::BTreeSet<String> = known.iter().cloned().collect();
        used.retain(|name| seen.insert(name.clone()));
        Names {
            known,
            missing: used,
        }
    }
}

/// Where the options go.
struct Place<'a> {
    before: &'a str,
    caret: usize,
    wide: bool,
    /// The bytes of the name that is being typed.
    typed: Range<usize>,
    say: Say<'a>,
}

impl Place<'_> {
    /// An option in place of the typed name, `back` bytes before whose end the caret goes.
    fn part(&self, label: &str, detail: &str, insert: &str, back: usize) -> SourceOption {
        let gap = if self.apart(self.typed.start) {
            ""
        } else {
            " "
        };
        let insert = format!("{gap}{insert}");
        SourceOption::new(label, (self.say)(detail), self.typed.clone(), insert).back(back)
    }

    /// Whether a part can stand directly at this byte.
    fn apart(&self, at: usize) -> bool {
        let last = self.before[..at].chars().next_back();
        last.is_none_or(|c| c.is_whitespace() || matches!(c, '(' | '[' | '{'))
    }

    /// An option behind what is typed.
    fn sign(&self, label: &str, detail: &str, insert: &str) -> SourceOption {
        let at = self.caret..self.caret;
        let insert = if self.before.ends_with(char::is_whitespace) {
            insert.trim_start()
        } else {
            insert
        };
        SourceOption::new(label, (self.say)(detail), at, insert)
    }

    /// At the begin of a rule: the rules that are missing, and a new one.
    fn rule(&self, names: &Names, signs: &[Sign], end: Option<usize>) -> Vec<SourceOption> {
        let (define, close) = if self.wide {
            (" ::= ", "")
        } else {
            (" = ", " ;")
        };
        let whole = !self.typed.is_empty();
        let named = signs[end.map_or(0, |at| at + 1)..].last();
        if !whole && named.is_some_and(|s| s.name().is_some()) && !self.wide {
            return vec![self.sign("=", "what the rule is made of", " =  ;").back(2)];
        }
        let line = if self.typed.start == 0 || self.before[..self.typed.start].ends_with('\n') {
            ""
        } else {
            "\n\n"
        };
        let rule = |name: &str, detail: &str| {
            let insert = format!("{line}{name}{define}{close}");
            let label = format!("{name}{}", define.trim_end());
            let detail = (self.say)(detail);
            SourceOption::new(label, detail, self.typed.clone(), insert).back(close.len())
        };
        let missing = names.missing.iter();
        let mut out: Vec<_> = missing
            .map(|name| rule(name, "a rule that is still missing"))
            .collect();
        if whole {
            let insert = format!("{define}{close}");
            let more = self.sign(define.trim(), "what the rule is made of", &insert);
            out.push(more.back(close.len()));
        } else {
            out.push(rule("name", "a new rule"));
        }
        out
    }

    /// What a part can begin with.
    fn parts(&self, names: &Names) -> Vec<SourceOption> {
        let known = names.known.iter();
        let mut out: Vec<_> = known
            .map(|name| self.part(name, "a rule", name, 0))
            .collect();
        let missing = names.missing.iter();
        out.extend(missing.map(|name| self.part(name, "a rule that is still missing", name, 0)));
        if !self.typed.is_empty() {
            return out;
        }
        if self.wide {
            out.extend([
                self.part("'…'", "exactly these letters", "''", 1),
                self.part("(…)?", "may be left out", "()?", 2),
                self.part("(…)*", "any number of times, also never", "()*", 2),
                self.part("(…)+", "once or more", "()+", 2),
                self.part("(…)", "belongs together", "()", 1),
                self.part("[a-z]", "one of these letters", "[a-z]", 0),
            ]);
        } else {
            out.extend([
                self.part("\"…\"", "exactly these letters", "\"\"", 1),
                self.part("[ … ]", "may be left out", "[  ]", 2),
                self.part("{ … }", "any number of times, also never", "{  }", 2),
                self.part("( … )", "belongs together", "(  )", 2),
                self.part(
                    "? … ?",
                    "in words, where letters would be too many",
                    "?  ?",
                    2,
                ),
            ]);
        }
        out
    }

    /// What can follow a part, within a bracket of this kind.
    fn after(&self, open: Option<char>) -> Vec<SourceOption> {
        let mut out = Vec::new();
        if !self.wide {
            out.push(self.sign(",", "one after the other", ", "));
        }
        out.push(self.sign("|", "or", " | "));
        if self.wide && !self.before.ends_with(char::is_whitespace) {
            out.extend([
                self.sign("?", "may be left out", "?"),
                self.sign("*", "any number of times, also never", "*"),
                self.sign("+", "once or more", "+"),
            ]);
        }
        let gap = if self.wide { "" } else { " " };
        let close = match open {
            Some('(') => Some(")"),
            Some('[') => Some("]"),
            Some('{') => Some("}"),
            _ => None,
        };
        if let Some(close) = close {
            out.push(self.sign(close, "the end of the bracket", &format!("{gap}{close}")));
        } else if !self.wide {
            out.push(self.sign(";", "the end of the rule", " ;\n"));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The labels at the `¦` of a text, and the first option taken.
    fn at(marked: &str) -> (Vec<String>, String) {
        let caret = marked.find('¦').unwrap();
        let text = marked.replace('¦', "");
        let options = Grammar::suggest(&text, caret, &str::to_owned);
        let labels = options.iter().map(|o| o.label.clone()).collect();
        let first = options.first().map_or_else(String::new, |o| {
            let mut text = text.clone();
            let caret = o.replace.start + o.caret;
            text.replace_range(o.replace.clone(), &o.insert);
            text.insert(caret, '¦');
            text
        });
        (labels, first)
    }

    #[test]
    fn a_part_can_be_a_rule_or_a_structure() {
        let (labels, first) = at("a = ¦\nb = \"x\" ;");
        assert_eq!(labels[..3], ["b", "a", "\"…\""]);
        assert!(labels.contains(&"[ … ]".to_owned()));
        assert_eq!(first, "a = b¦\nb = \"x\" ;");
        let (labels, _) = at("a = digit | ¦");
        assert_eq!(
            labels[..2],
            ["a", "digit"],
            "a name without a rule counts too"
        );
    }

    #[test]
    fn names_with_several_words_are_completed_as_one() {
        let text = "number = unsigned in¦, x ;\nunsigned integer = digit ;";
        let (labels, _) = at(text);
        assert!(labels.contains(&"unsigned integer".to_owned()));
        let options = Grammar::suggest(&text.replace('¦', ""), 20, &str::to_owned);
        let found = crate::model::base::fitting(&text.replace('¦', ""), options);
        assert_eq!(found[0].label, "unsigned integer");
        assert_eq!(found[0].replace, 9..20);
    }

    #[test]
    fn after_a_part_come_the_signs_and_the_bracket_that_is_open() {
        let (labels, first) = at("a = [ \"x\"¦");
        assert_eq!(labels, [",", "|", "]"]);
        assert_eq!(first, "a = [ \"x\", ¦");
        let (labels, _) = at("a = \"x\" ¦");
        assert_eq!(labels, [",", "|", ";"]);
    }

    #[test]
    fn after_a_rule_the_missing_ones_come_first() {
        let (labels, first) = at("a = b ;\n¦");
        assert_eq!(labels, ["b =", "name ="]);
        assert_eq!(first, "a = b ;\nb = ¦ ;");
        assert_eq!(at("¦").0, ["name ="]);
        assert_eq!(at("¦").1, "name = ¦ ;");
    }

    #[test]
    fn rules_with_two_colons_are_written_as_the_w3c_does() {
        let (labels, _) = at("a ::= 'x'¦");
        assert_eq!(labels[..4], ["|", "?", "*", "+"]);
        let (labels, first) = at("a ::= b\n¦");
        assert_eq!(labels[..2], ["b ::=", "name ::="]);
        assert_eq!(first, "a ::= b\nb ::= ¦");
        assert!(!at("a ::= ¦").0.contains(&"[ … ]".to_owned()));
    }

    #[test]
    fn quotes_comments_and_long_texts_have_no_options() {
        for text in ["a = \"x¦", "a = (* b¦", "a = ? any ¦"] {
            assert!(at(text).0.is_empty(), "{text}");
        }
        let long = "a".repeat(MOST_AIDED + 1);
        assert!(Grammar::suggest(&long, 1, &str::to_owned).is_empty());
        assert!(Grammar::suggest("é", 1, &str::to_owned).is_empty());
    }

    #[test]
    fn every_option_that_is_taken_can_be_gone_on_from() {
        // Whatever is taken where, no option breaks the reader or stands within a letter.
        let texts = [
            "a = é, [ b | \"x\" ] ;\nb = { a }- ;",
            "a ::= (é | 'x')*\nb ::= [0-9]+ a",
        ];
        for text in texts {
            for caret in 0..=text.len() {
                for option in Grammar::suggest(text, caret, &str::to_owned) {
                    let mut next = text.to_owned();
                    next.replace_range(option.replace.clone(), &option.insert);
                    assert!(next.is_char_boundary(option.replace.start + option.caret));
                    let _ = Grammar::parse(&next);
                }
            }
        }
    }

    #[test]
    fn each_line_of_the_help_can_be_read() {
        for (form, start) in [("", "a = "), ("::=", "a ::= ")] {
            for hint in Grammar::hints(form, &str::to_owned) {
                let write = hint.write;
                let rule = if write.contains(" = ") || write.contains("::=") {
                    write
                } else if form.is_empty() {
                    format!("{start}{write} ;")
                } else {
                    format!("{start}{write}")
                };
                assert!(Grammar::parse(&rule).is_ok(), "{rule}");
            }
        }
    }

    #[test]
    fn a_mistake_has_its_bytes() {
        let text = "é = \"x\" ;\nb = | ) foo ;";
        let mistake = Grammar::parse(text)
            .unwrap_err()
            .mistake(text, &str::to_owned);
        assert_eq!(&text[mistake.at.unwrap()], ")");
        let empty = Grammar::parse("").unwrap_err().mistake("", &str::to_owned);
        assert_eq!(empty.at, None);
        let open = "a = \"x";
        let mistake = Grammar::parse(open)
            .unwrap_err()
            .mistake(open, &str::to_owned);
        assert_eq!(mistake.at, Some(4..5));
    }
}
