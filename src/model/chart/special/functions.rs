//! Functions as text, one on each line, for a chart of points and functions (`function-text`).
//!
//! A line is `name = formula of x`; without a name the formula is the name. Two formulas of `t` with a
//! comma between them make a course. Behind a `;` stands where it is drawn and where it is filled. A
//! line that begins with `#` is a note.

use std::ops::Range;

use super::{Formula, FormulaError, XySeries};
use crate::model::base::{MOST_AIDED, SourceHint, SourceMistake, SourceOption};

type Say<'a> = &'a dyn Fn(&str) -> String;

/// The most bytes of a text of functions.
const MOST_BYTES: usize = 20_000;
/// The most functions in one chart: each of them is computed at many places with each key.
const MOST_FUNCTIONS: usize = 20;
/// The farthest end that can be written.
const FARTHEST: f64 = 1e12;

const EMPTY: &str = "Write a function, such as: sin(x)";
const NO_FORMULA: &str = "Write a formula here, such as: sin(x)";
const UNKNOWN: &str = "There is no function or variable with this name.";
const UNEXPECTED: &str = "The formula cannot be read here.";
const FOR: &str = "Write two ends, such as: for 0 to 2 pi";
const FILL: &str = "Write two ends, such as: fill 0 to pi";
const ENDS: &str = "The first end must be smaller than the second one.";
const AFTER: &str = "Behind a semicolon stands: for 0 to 10, or: fill 0 to 1";

/// The help: how it is written, and what it means.
const HINTS: [(&str, &str); 6] = [
    ("sin(x)", "a function of x"),
    ("Wave = 2 sin(x) + 1", "a function with a name"),
    (
        "Part = x^2; for 0 to 3",
        "drawn from one place to another only",
    ),
    (
        "Area = cos(x); fill 0 to pi / 2",
        "with the area between it and zero",
    ),
    (
        "Circle = cos(t), sin(t)",
        "a curve: x and y while t goes from 0 to 2 pi",
    ),
    ("# note", "only for the reader"),
];

/// The names that a formula knows, with what they mean, the most used ones first.
const NAMES: [(&str, &str); 22] = [
    ("sin", "sine"),
    ("cos", "cosine"),
    ("exp", "power of e"),
    ("sqrt", "square root"),
    ("ln", "logarithm to the base e"),
    ("log", "logarithm to the base 10"),
    ("abs", "without its sign"),
    ("pi", "3.14159"),
    ("e", "2.71828"),
    ("tan", "tangent"),
    ("asin", "arc sine"),
    ("acos", "arc cosine"),
    ("atan", "arc tangent"),
    ("sinh", "hyperbolic sine"),
    ("cosh", "hyperbolic cosine"),
    ("tanh", "hyperbolic tangent"),
    ("min", "the smallest of some values"),
    ("max", "the largest of some values"),
    ("floor", "the whole number below"),
    ("ceil", "the whole number above"),
    ("round", "the nearest whole number"),
    ("sign", "-1, 0 or 1"),
];

/// Why a text of functions cannot be read. The text itself is not part of the error (`RKA-060`).
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{words} (at byte {})", at.start)]
pub struct FunctionTextError {
    /// The bytes that it is about. An empty range is a place where something is missing.
    pub at: Range<usize>,
    /// What is wrong, in English; the texts of the charts have it in other languages.
    pub words: &'static str,
}

impl FunctionTextError {
    fn new(at: Range<usize>, words: &'static str) -> FunctionTextError {
        FunctionTextError { at, words }
    }

    /// The error for an editor. `say` gives the words in the language of the user, such as
    /// [`FunctionMessages::say`](crate::view::messages::FunctionMessages::say).
    pub fn mistake(&self, say: &dyn Fn(&str) -> String) -> SourceMistake {
        SourceMistake::new(self.at.clone(), say(self.words))
    }
}

/// What a line draws.
#[derive(Clone, Debug, PartialEq)]
enum Rule {
    /// A height for each `x`.
    Height(Formula),
    /// A place for each `t`.
    Course([Formula; 2]),
}

/// A line that was read.
#[derive(Clone, Debug, PartialEq)]
struct Named {
    name: String,
    rule: Rule,
    within: Option<[f64; 2]>,
    filled: Option<[f64; 2]>,
}

/// Functions that were read from a text.
///
/// ```
/// use rune_kit_extended::model::chart::{Functions, Xy};
///
/// let text = "Wave = sin(x); fill 0 to pi\nCircle = cos(t), sin(t)";
/// let functions = Functions::parse(text)?;
/// assert_eq!(functions.names().collect::<Vec<_>>(), ["Wave", "Circle"]);
/// assert!(Xy::new(functions.series()).is_ok());
/// # Ok::<(), rune_kit_extended::model::chart::FunctionTextError>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Functions(Vec<Named>);

impl Functions {
    /// Reads a text with one function on each line.
    ///
    /// # Errors
    ///
    /// [`FunctionTextError`] with the place and the reason, also for more than 20,000 bytes or 20
    /// functions.
    pub fn parse(text: &str) -> Result<Functions, FunctionTextError> {
        let end = text.len();
        if end > MOST_BYTES {
            return Err(FunctionTextError::new(end..end, "This text is too long."));
        }
        let mut all: Vec<Named> = Vec::new();
        for part in lines(text) {
            let one = named(part)?;
            let at = part.trim().range();
            if all.len() == MOST_FUNCTIONS {
                return Err(FunctionTextError::new(at, "Too many functions."));
            }
            if all.iter().any(|other| other.name == one.name) {
                let words = "There is a function with this name already.";
                return Err(FunctionTextError::new(at, words));
            }
            all.push(one);
        }
        if all.is_empty() {
            return Err(FunctionTextError::new(end..end, EMPTY));
        }
        Ok(Functions(all))
    }

    /// The names, in the order of the lines.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(|one| one.name.as_str())
    }

    /// The series for a chart. The name of each is its identity too.
    pub fn series(&self) -> Vec<XySeries> {
        let series = |one: &Named| match &one.rule {
            Rule::Height(formula) => {
                let formula = formula.clone();
                let mut series = XySeries::function(&*one.name, &*one.name, move |x| formula.at(x));
                if let Some([from, to]) = one.within {
                    series = series.within(from, to);
                }
                if let Some([from, to]) = one.filled {
                    series = series.filled(from, to);
                }
                series
            }
            Rule::Course(both) => {
                let both = both.clone();
                let ends = one.within.unwrap_or([0.0, std::f64::consts::TAU]);
                XySeries::course(&*one.name, &*one.name, ends, move |t| {
                    [both[0].at(t), both[1].at(t)]
                })
            }
        };
        self.0.iter().map(series).collect()
    }

    /// What can stand at the byte `caret` of a text of functions. `say` gives the details in the
    /// language of the user, such as
    /// [`FunctionMessages::say`](crate::view::messages::FunctionMessages::say).
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        let Some(before) = text.get(..caret).filter(|_| text.len() <= MOST_AIDED) else {
            return Vec::new();
        };
        let line = &before[before.rfind('\n').map_or(0, |at| at + 1)..];
        if line.trim_start().starts_with('#') {
            return Vec::new();
        }
        let typed = line.len() - line.trim_end_matches(char::is_alphabetic).len();
        let typed = caret - typed..caret;
        let word = &text[typed.clone()];
        // What stands before the word decides what it can be.
        let head = &line[..line.len() - word.len()];
        let put = |label: &str, detail: &str, insert: &str| {
            SourceOption::new(label, say(detail), typed.clone(), insert)
        };
        let after = |label: &str, detail: &str, insert: &str| {
            SourceOption::new(label, say(detail), caret..caret, insert)
        };
        let filled = "with the area between it and zero";
        let part = "drawn from one place to another only";
        let mut out = Vec::new();
        if let Some((rule, rest)) = head.rsplit_once(';') {
            // Two ends without a variable.
            if rest.trim().is_empty() {
                out.push(put("for", part, "for 0 to 10"));
                if !is_course(rule) {
                    out.push(put("fill", filled, "fill 0 to 1"));
                }
            } else {
                out.extend(put_names(&put, &["pi", "e"]));
                if !rest.contains(" to ") && word.is_empty() {
                    let gap = if rest.ends_with(' ') { "" } else { " " };
                    out.push(after("to", "the second end", &format!("{gap}to ")));
                }
            }
            return out;
        }
        let known = ["x", "t"].contains(&word) || NAMES[7..9].iter().any(|(name, _)| *name == word);
        let ends = head
            .trim_end()
            .ends_with(|c: char| c.is_ascii_digit() || c == ')');
        if known || (word.is_empty() && ends) {
            if !head.contains('=') && !known {
                out.push(after("=", "what stands before it is the name", " = "));
            }
            out.push(after("; for", part, "; for 0 to 10"));
            if !is_course(head) {
                out.push(after("; fill", filled, "; fill 0 to 1"));
            }
            return out;
        }
        if is_course(head) {
            out.push(put("t", "goes from 0 to 2 pi", "t"));
        } else {
            out.push(put("x", "the place on the axis", "x"));
        }
        if !word.is_empty() && !head.contains('=') {
            out.push(after("=", "what stands before it is the name", " = "));
        }
        let all: Vec<&str> = NAMES.iter().map(|(name, _)| *name).collect();
        out.extend(put_names(&put, &all));
        out
    }

    /// How functions are written, for the help beside their text.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        let hint = |(write, means): &(&str, &str)| {
            SourceHint::new(*write, say(means)).insert(format!("{write}\n"))
        };
        HINTS.iter().map(hint).collect()
    }
}

/// These names of a formula as options. A function gets its brackets with the caret in them.
fn put_names(put: &dyn Fn(&str, &str, &str) -> SourceOption, wanted: &[&str]) -> Vec<SourceOption> {
    let known = NAMES.iter().filter(|(name, _)| wanted.contains(name));
    let option = |(name, means): &(&str, &str)| match *name {
        "pi" | "e" => put(name, means, name),
        _ => put(name, means, &format!("{name}()")).back(1),
    };
    known.map(option).collect()
}

/// A piece of the text that knows its place.
#[derive(Clone, Copy)]
struct Piece<'t> {
    text: &'t str,
    from: usize,
}

impl<'t> Piece<'t> {
    fn range(self) -> Range<usize> {
        self.from..self.from + self.text.len()
    }

    fn trim(self) -> Piece<'t> {
        let text = self.text.trim_start();
        Piece {
            from: self.from + self.text.len() - text.len(),
            text: text.trim_end(),
        }
    }

    /// What stands before the byte `at`, and what behind the `long` bytes there.
    fn split(self, at: usize, long: usize) -> [Piece<'t>; 2] {
        let rest = at + long;
        [
            Piece {
                text: &self.text[..at],
                from: self.from,
            },
            Piece {
                text: &self.text[rest..],
                from: self.from + rest,
            },
        ]
    }
}

/// The lines that say something.
fn lines(text: &str) -> impl Iterator<Item = Piece<'_>> {
    let mut from = 0;
    let all = text.split_inclusive('\n').map(move |line| {
        let piece = Piece { text: line, from };
        from += line.len();
        piece
    });
    all.filter(|line| !matches!(line.text.trim_start().chars().next(), None | Some('#')))
}

/// Where a comma stands outside of all brackets.
fn comma(text: &str) -> Option<usize> {
    let mut deep = 0_usize;
    text.char_indices().find_map(|(at, c)| {
        match c {
            '(' => deep += 1,
            ')' => deep = deep.saturating_sub(1),
            ',' if deep == 0 => return Some(at),
            _ => {}
        }
        None
    })
}

/// Whether a line, or its beginning, has two formulas.
fn is_course(line: &str) -> bool {
    comma(line.split_once('=').map_or(line, |(_, rule)| rule)).is_some()
}

fn named(line: Piece<'_>) -> Result<Named, FunctionTextError> {
    let (rule, mut rest) = match line.text.find(';') {
        Some(at) => {
            let [rule, rest] = line.split(at, 1);
            (rule, Some(rest))
        }
        None => (line, None),
    };
    let (name, rule) = match rule.text.find('=') {
        Some(at) => {
            let [name, rule] = rule.split(at, 1);
            (Some(name.trim()), rule.trim())
        }
        None => (None, rule.trim()),
    };
    if let Some(name) = name.filter(|name| name.text.is_empty()) {
        return Err(FunctionTextError::new(
            name.range(),
            "Write a name before the equals sign.",
        ));
    }
    let name = name.map_or(rule.text, |name| name.text).to_owned();
    let rule = match comma(rule.text) {
        Some(at) => {
            let [x, y] = rule.split(at, 1);
            Rule::Course([formula(x, &["t"])?, formula(y, &["t"])?])
        }
        None => Rule::Height(formula(rule, &["x"])?),
    };
    let mut one = Named {
        name,
        rule,
        within: None,
        filled: None,
    };
    while let Some(piece) = rest.take() {
        let piece = match piece.text.find(';') {
            Some(at) => {
                let [piece, more] = piece.split(at, 1);
                rest = Some(more);
                piece
            }
            None => piece,
        };
        looks(&mut one, piece.trim())?;
    }
    Ok(one)
}

/// Reads `for 0 to 10` or `fill 0 to 1`.
fn looks(one: &mut Named, piece: Piece<'_>) -> Result<(), FunctionTextError> {
    let wrong = |words| Err(FunctionTextError::new(piece.range(), words));
    let first = piece.text.split_whitespace().next().unwrap_or("");
    let (place, form) = match first {
        "for" => (&mut one.within, FOR),
        "fill" if matches!(one.rule, Rule::Course(_)) => {
            return wrong("Only a function of x can be filled.");
        }
        "fill" => (&mut one.filled, FILL),
        _ => return wrong(AFTER),
    };
    if place.is_some() {
        return wrong("This stands here twice.");
    }
    let [_, ends] = piece.split(first.len(), 0);
    let Some(at) = ends.text.find(" to ") else {
        return wrong(form);
    };
    let [from, to] = ends.split(at, 4).map(|end| {
        let end = end.trim();
        if end.text.is_empty() {
            return Err(FunctionTextError::new(end.range(), form));
        }
        let value = formula(end, &[])?.value(&[]);
        if value.abs() <= FARTHEST {
            Ok(value)
        } else {
            let words = "This end is too far away or no number.";
            Err(FunctionTextError::new(end.range(), words))
        }
    });
    let ends = [from?, to?];
    if ends[0] >= ends[1] {
        return wrong(ENDS);
    }
    *place = Some(ends);
    Ok(())
}

fn formula(piece: Piece<'_>, variables: &[&str]) -> Result<Formula, FunctionTextError> {
    Formula::with(piece.text, variables).map_err(|error| {
        let bytes = |at: usize| {
            let byte = piece.text.char_indices().nth(at);
            byte.map_or(piece.text.len(), |(byte, _)| byte)
        };
        let at = |from: usize, to: usize| piece.from + from..piece.from + to;
        match error {
            FormulaError::Empty => FunctionTextError::new(piece.trim().range(), NO_FORMULA),
            FormulaError::UnknownName { at: start } => {
                let from = bytes(start);
                let rest = &piece.text[from..];
                let long = rest.find(|c: char| !c.is_alphanumeric() && c != '_');
                let to = from + long.unwrap_or(rest.len());
                FunctionTextError::new(at(from, to), UNKNOWN)
            }
            FormulaError::Unexpected { at: start } => {
                FunctionTextError::new(at(bytes(start), bytes(start + 1)), UNEXPECTED)
            }
            FormulaError::TooDeep => {
                let words = "This formula has too many parts within each other.";
                FunctionTextError::new(piece.range(), words)
            }
            FormulaError::TooLong => {
                FunctionTextError::new(piece.range(), "This formula is too long.")
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::chart::Xy;

    const TEXT: &str = "# waves\nsin x = sin(x); fill 0 to pi\ncos(x)\n\nTeil é = x^2 / 4; for -1 to 3\nCircle = cos(t), min(sin(t), 1)\n";

    #[test]
    fn a_text_becomes_series() {
        let functions = Functions::parse(TEXT).unwrap();
        let names: Vec<_> = functions.names().collect();
        assert_eq!(names, ["sin x", "cos(x)", "Teil é", "Circle"]);
        let series = functions.series();
        assert_eq!(series[0].area(), Some([0.0, std::f64::consts::PI]));
        assert_eq!(series[1].at(0.0), Some(1.0));
        assert_eq!((series[2].at(2.0), series[2].at(4.0)), (Some(1.0), None));
        assert!(!series[3].is_function());
        assert!(Xy::new(series).is_ok());
    }

    #[test]
    fn mistakes_say_where_they_are() {
        for (text, wrong) in [
            ("", ""),
            ("# only a note", ""),
            ("a = ", ""),
            (" = x", ""),
            ("é = 2 + sine(x)", "sine"),
            ("a = t", "t"),
            ("a = x, t", "x"),
            ("a = cos(t), ", ""),
            ("a = 2 $ x", "$"),
            ("a = sin(x", ""),
            ("a = x\na = 2x", "a = 2x"),
            ("x; fill", "fill"),
            ("x; for 1", "for 1"),
            ("x; for 1 to ", "for 1 to"),
            ("x; for x to 2", "x"),
            ("x; for 3 to 2", "for 3 to 2"),
            ("x; for 1/0 to 2", "1/0"),
            ("x; for 0 to 1; for 0 to 2", "for 0 to 2"),
            ("cos(t), t; fill 0 to 1", "fill 0 to 1"),
            ("x; red", "red"),
        ] {
            let error = Functions::parse(text).unwrap_err();
            assert_eq!(&text[error.at.clone()], wrong, "{text}: {error}");
        }
    }

    /// What was read is drawn, also with ends that hardly differ and with values out of every scale.
    #[test]
    fn what_is_read_is_taken_by_the_chart() {
        let mut lost = Vec::new();
        for ends in [
            "0 to 1e-300",
            "0 to 1e-30",
            "1e12 - 0.001 to 1e12",
            "1 to 1 + 1e-15",
            "1 to 1 + 1e-6",
            "-1e12 to 1e12",
            "1e12 - 1 to 1e12",
            "-1e-300 to 1e-300",
            "1e12 - 1000 to 1e12",
        ] {
            for rule in [
                "x; for",
                "x; fill",
                "1; for",
                "exp(x); for",
                "1/x; fill",
                "t, t; for",
                "1, 1; for",
                "exp(exp(t)), t; for",
                "1/0, 1/0; for",
                "x; fill 0 to 1; for",
            ] {
                for other in [
                    "",
                    "\nother = 1e300 x",
                    "\nother = 5, 1e300 t",
                    "\nother = x; for 1e12 - 1 to 1e12",
                ] {
                    let text = format!("a = {rule} {ends}{other}");
                    if let Ok(functions) = Functions::parse(&text)
                        && Xy::new(functions.series()).is_err()
                    {
                        lost.push(text);
                    }
                }
            }
        }
        assert!(lost.is_empty(), "{} {lost:#?}", lost.len());
    }

    #[test]
    fn long_texts_are_refused() {
        let many: String = (0..=MOST_FUNCTIONS).map(|n| format!("x + {n}\n")).collect();
        assert!(Functions::parse(&many).is_err());
        assert!(Functions::parse(&"#".repeat(MOST_BYTES + 1)).is_err());
        assert!(Functions::parse(&"(".repeat(400)).is_err());
        assert!(Functions::parse(&"x".repeat(600)).is_err());
    }

    fn labels(marked: &str) -> Vec<String> {
        let caret = marked.find('¦').unwrap();
        let text = marked.replace('¦', "");
        let options = Functions::suggest(&text, caret, &str::to_owned);
        options.into_iter().map(|o| o.label).collect()
    }

    #[test]
    fn the_options_follow_the_line() {
        assert_eq!(labels("a = ¦")[..3], ["x", "sin", "cos"]);
        assert_eq!(labels("a = cos(t), ¦")[..2], ["t", "sin"]);
        assert_eq!(labels("a = max(1, ¦")[..2], ["x", "sin"]);
        assert_eq!(labels("a = sin(x)¦"), ["; for", "; fill"]);
        assert_eq!(labels("a = sin(x); ¦"), ["for", "fill"]);
        assert_eq!(labels("a = t, 2 t; ¦"), ["for"]);
        assert_eq!(labels("a = x; for 0 ¦"), ["pi", "e", "to"]);
        assert!(labels("Wave¦").contains(&"=".to_owned()));
        assert!(labels("# si¦").is_empty());
    }

    #[test]
    fn every_line_of_the_help_can_be_read_and_every_option_put_in() {
        for hint in Functions::hints(&str::to_owned) {
            let line = hint.insert.unwrap();
            assert!(Functions::parse(&format!("x\n{line}")).is_ok(), "{line}");
        }
        for caret in (0..=TEXT.len()).filter(|&at| TEXT.is_char_boundary(at)) {
            for option in Functions::suggest(TEXT, caret, &str::to_owned) {
                assert_eq!(option.replace.end, caret);
                let mut next = TEXT.to_owned();
                next.replace_range(option.replace.clone(), &option.insert);
                assert!(next.is_char_boundary(option.replace.start + option.caret));
                let _ = Functions::parse(&next);
            }
        }
    }
}
