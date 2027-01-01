//! A chain of steps as text: one line for each step, and a line before the steps of each branch
//! (`diagram-texts`).

use std::collections::{BTreeMap, BTreeSet};

use super::super::notation::{Line, NotationError, Word, before_caret, lines, quotes};
use super::super::parts::{Aid, NOT_DRAWN, Reader, Say, apart, guide, readable};
#[cfg(test)]
use super::super::parts::{helps, offered};
use super::{
    Chain, ChainBranch, ChainStep, Course, MOST_CHAIN_BRANCHES, MOST_CHAIN_STEPS, StepShape,
    StepState,
};
use crate::model::base::{MOST_AIDED, SourceHint, SourceOption};
use crate::model::graph::Direction;

/// The words that begin a line.
const MEANT: [&str; 2] = ["course", "branch"];

const NOTHING: &str = "Write a step, such as: offer \"Write offer\"";
const COURSE: &str = "Write how the steps follow each other: right, down, circle or rows 4";
const BRANCH: &str = "Write a branch as: branch check -> send";
const LOOKS: &str =
    "A step can have a text in quotes, a shape, done, current or ahead, via, detail and series.";
const TEXT: &str = "Write a text in quotes, such as: \"yes\"";

/// The shapes with their words and what they mean.
const SHAPES: [(&str, StepShape, &str); 8] = [
    ("box", StepShape::Box, "something is done"),
    ("round", StepShape::Round, "the chain starts or ends"),
    ("diamond", StepShape::Diamond, "something is decided"),
    ("hexagon", StepShape::Hexagon, "something has happened"),
    ("cylinder", StepShape::Cylinder, "something is stored"),
    ("document", StepShape::Document, "a document"),
    (
        "signal",
        StepShape::Signal,
        "a band that fits into the next one",
    ),
    ("arrow", StepShape::Arrow, "a wide arrow to the next step"),
];

const STATES: [(&str, StepState, &str); 3] = [
    ("done", StepState::Done, "it is finished"),
    (
        "current",
        StepState::Current,
        "it is the one that is worked on",
    ),
    ("ahead", StepState::Ahead, "it has not begun"),
];

const HINTS: [(&str, &str); 10] = [
    (
        "course down",
        "how they follow each other: right, down, circle or rows 4",
    ),
    (
        "offer \"Write offer\"",
        "a step; the next line is the next step",
    ),
    (
        "check \"Correct?\" diamond",
        "a decision; there are more shapes",
    ),
    ("send via \"yes\"", "what the arrow to this step says"),
    ("pack detail \"Warehouse\"", "a line below its name"),
    ("ship current", "how far it is: done, current or ahead"),
    ("bill series 1", "another color"),
    (
        "branch check -> ship",
        "the steps below this line leave at one step and come back at another",
    ),
    (
        "branch check opposite",
        "a branch on the other side, which does not come back",
    ),
    ("# note", "only for the reader"),
];

/// A branch while its steps are read.
struct Open<'l> {
    line: &'l Line,
    from: &'l Word,
    into: Option<&'l Word>,
    opposite: bool,
    steps: Vec<ChainStep>,
}

impl Chain {
    /// Reads a chain from a text with one line for each step. The lines behind `branch` belong to a branch:
    ///
    /// ```
    /// # use rune_kit_extended::model::drawing::Chain;
    /// let text = r#"
    /// course right
    /// offer "Write offer"
    /// check "Correct?" diamond
    /// send "Send" via "yes"
    ///
    /// branch check -> send
    /// again "Change" via "no"
    /// "#;
    /// assert_eq!(Chain::parse(text)?.steps().len(), 4);
    /// # Ok::<(), rune_kit_extended::model::drawing::NotationError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`NotationError`] with the place and the reason.
    pub fn parse(text: &str) -> Result<Chain, NotationError> {
        let lines = lines(text)?;
        let mut course: Option<Course> = None;
        let mut steps = Vec::new();
        let mut branches: Vec<Open<'_>> = Vec::new();
        let mut names = BTreeSet::new();
        for line in &lines {
            let mut reader = Reader::of(line);
            if reader.takes("course") {
                if course.is_some() {
                    let words = "The text says already how the steps follow each other.";
                    return Err(NotationError::new(line.at.clone(), words));
                }
                course = Some(read_course(reader)?);
            } else if reader.takes("branch") {
                if branches.len() == MOST_CHAIN_BRANCHES {
                    return Err(NotationError::new(line.at.clone(), "Too many branches."));
                }
                branches.push(branch(line, reader)?);
            } else {
                if names.len() == MOST_CHAIN_STEPS {
                    return Err(NotationError::new(line.at.clone(), "Too many steps."));
                }
                let name = reader.name(NOTHING)?;
                if !names.insert(name.text.as_str()) {
                    let words = "There is a step with this name already.";
                    return Err(NotationError::new(name.at.clone(), words));
                }
                let step = step(name, reader)?;
                branches
                    .last_mut()
                    .map_or(&mut steps, |b| &mut b.steps)
                    .push(step);
            }
        }
        if names.is_empty() {
            return Err(NotationError::new(text.len()..text.len(), NOTHING));
        }
        let course = course.unwrap_or_default();
        let places = steps
            .iter()
            .map(|s: &ChainStep| s.id.as_str().to_owned())
            .zip(0_usize..);
        let places: BTreeMap<String, usize> = places.collect();
        let mut made = Vec::with_capacity(branches.len());
        for open in branches {
            if !matches!(course, Course::Line(_)) {
                let words = "Only a chain in one line has branches: course right or course down.";
                return Err(NotationError::new(open.line.at.clone(), words));
            }
            let place = |word: &Word| {
                let words = "There is no step with this name before the first branch.";
                let place = places.get(&word.text);
                place.ok_or_else(|| NotationError::new(word.at.clone(), words))
            };
            let from = place(open.from)?;
            if let Some(into) = open.into
                && place(into)? <= from
            {
                let words = "A branch comes back at a later step than the one at which it leaves.";
                return Err(NotationError::new(into.at.clone(), words));
            }
            if open.steps.is_empty() {
                let end = open.line.at.end;
                let words = "Write the steps of this branch below it.";
                return Err(NotationError::new(end..end, words));
            }
            let mut branch = ChainBranch::new(&open.from.text, open.steps);
            branch.before = open.opposite;
            made.push(match open.into {
                Some(into) => branch.into(&into.text),
                None => branch,
            });
        }
        Chain::new(course, steps, made).map_err(|_| NotationError::new(0..0, NOT_DRAWN))
    }

    /// The chain as text, which [`Chain::parse`] reads as the same one. It refuses the text of a chain
    /// without a step, with a step whose identity is empty, or that is longer than
    /// [`MOST_NOTATION_BYTES`](crate::model::drawing::MOST_NOTATION_BYTES).
    pub fn write(&self) -> String {
        let mut out = match self.course {
            Course::Line(Direction::Right) => "course right\n\n".to_owned(),
            Course::Line(Direction::Down) => "course down\n\n".to_owned(),
            Course::Rows(count) => format!("course rows {count}\n\n"),
            Course::Circle => "course circle\n\n".to_owned(),
        };
        let name = |at: usize| apart(self.steps[at].id.as_str(), &MEANT);
        for at in 0..self.trunk {
            out.push_str(&written(&self.steps[at]));
        }
        for side in &self.sides {
            out.push_str(&format!("\nbranch {}", name(side.from)));
            if let Some(into) = side.into {
                out.push_str(&format!(" -> {}", name(into)));
            }
            out.push_str(if side.before { " opposite\n" } else { "\n" });
            for at in side.steps.clone() {
                out.push_str(&written(&self.steps[at]));
            }
        }
        out
    }

    /// What can stand at the byte `caret` of the text of a chain. `say` gives the details in the language of
    /// the user, such as [`DrawingMessages::say`](crate::view::messages::DrawingMessages::say).
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        if text.len() > MOST_AIDED {
            return Vec::new();
        }
        let Some((words, typed)) = before_caret(text, caret) else {
            return Vec::new();
        };
        let known = Known::of(text, typed.start);
        let mut aid = Aid::new(text, typed, caret, say);
        match words.as_slice() {
            [] => {
                if aid.is_typing() {
                    aid.behind = true;
                    looks(&[], &mut aid);
                } else {
                    let mut all = (known.steps.len() + 1..).map(|n| format!("step{n}"));
                    let free = all.find(|name| !known.steps.contains(name));
                    aid.names(free.iter(), "a new step");
                }
                if known.course && !known.trunk.is_empty() {
                    aid.put("branch", "steps beside the chain", "branch ", 0);
                }
                if !known.has_course {
                    aid.put("course", "how the steps follow each other", "course ", 0);
                }
            }
            [first] if first.is("course") => {
                for (word, detail) in [
                    ("right", "from left to right"),
                    ("down", "from top to bottom"),
                    ("circle", "on a circle, clockwise"),
                    ("rows", "in rows of so many steps"),
                ] {
                    let insert = if word == "rows" { "rows 4" } else { word };
                    aid.put(word, detail, insert, 0);
                }
            }
            [first, ..] if first.is("course") => {}
            [first] if first.is("branch") => {
                aid.names(&known.trunk, "the step at which it leaves");
            }
            [first, rest @ ..] if first.is("branch") => {
                let from = rest[0].name().map(|name| apart(name, &MEANT));
                if rest.last().is_some_and(|w| w.is("->")) {
                    let from = known
                        .trunk
                        .iter()
                        .position(|name| Some(name) == from.as_ref());
                    let later = known.trunk.iter().skip(from.map_or(0, |at| at + 1));
                    aid.names(later, "the step at which it comes back");
                } else if !rest.iter().any(|w| w.is("opposite")) {
                    if rest.len() == 1 {
                        aid.put("->", "it comes back at a later step", "-> ", 0);
                    }
                    aid.put("opposite", "on the other side of the chain", "opposite", 0);
                }
            }
            [_, rest @ ..] => looks(rest, &mut aid),
        }
        aid.out
    }

    /// How a chain is written, for the help beside its text.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        guide(&HINTS, say)
    }
}

/// What a text says besides the word that is being typed.
struct Known {
    /// The names of all steps and of those before the first branch, as they are written.
    steps: BTreeSet<String>,
    trunk: Vec<String>,
    has_course: bool,
    /// Whether the course takes branches.
    course: bool,
}

impl Known {
    fn of(text: &str, typed: usize) -> Known {
        let mut known = Known {
            steps: BTreeSet::new(),
            trunk: Vec::new(),
            has_course: false,
            course: true,
        };
        let mut branch = false;
        for words in readable(text) {
            if words[0].at.start == typed {
                continue;
            }
            if words[0].is("course") {
                known.has_course = true;
                known.course = !words.iter().any(|w| w.is("circle") || w.is("rows"));
            } else if words[0].is("branch") {
                branch = true;
            } else if let Some(name) = words[0].name() {
                let name = apart(name, &MEANT);
                if known.steps.insert(name.clone()) && !branch {
                    known.trunk.push(name);
                }
            }
        }
        known
    }
}

/// What a step can still have.
fn looks(rest: &[Word], aid: &mut Aid<'_>) {
    let has = |name: &str| rest.iter().any(|w| w.is(name));
    if ["via", "detail", "series"]
        .iter()
        .any(|word| rest.last().is_some_and(|w| w.is(word)))
    {
        return;
    }
    if rest.is_empty() {
        aid.more("\"…\"", "the text that it shows", "\"\"", 1);
    }
    if !has("via") {
        aid.more("via", "what the arrow to it says", "via \"\"", 1);
    }
    if !has("detail") {
        aid.more("detail", "a line below its name", "detail \"\"", 1);
    }
    if !STATES.iter().any(|(word, ..)| has(word)) {
        for (word, _, detail) in STATES {
            aid.more(word, detail, word, 0);
        }
    }
    if !SHAPES.iter().any(|(word, ..)| has(word)) {
        for (word, _, detail) in SHAPES {
            aid.more(word, detail, word, 0);
        }
    }
    if !has("series") {
        aid.more("series", "another color", "series 1", 0);
    }
}

fn written(step: &ChainStep) -> String {
    let id = step.id.as_str();
    let mut out = apart(id, &MEANT);
    if step.name != id {
        out.push_str(&format!(" {}", quotes(&step.name)));
    }
    if step.shape != StepShape::Box
        && let Some((word, ..)) = SHAPES.iter().find(|(_, shape, _)| *shape == step.shape)
    {
        out.push_str(&format!(" {word}"));
    }
    for (word, text) in [("via", &step.via), ("detail", &step.detail)] {
        if let Some(text) = text {
            out.push_str(&format!(" {word} {}", quotes(text)));
        }
    }
    if step.series > 0 {
        out.push_str(&format!(" series {}", step.series));
    }
    if let Some((word, ..)) = STATES
        .iter()
        .find(|(_, state, _)| Some(*state) == step.state)
    {
        out.push_str(&format!(" {word}"));
    }
    out.push('\n');
    out
}

fn read_course(mut reader: Reader<'_>) -> Result<Course, NotationError> {
    let course = if reader.takes("right") {
        Course::Line(Direction::Right)
    } else if reader.takes("down") {
        Course::Line(Direction::Down)
    } else if reader.takes("circle") {
        Course::Circle
    } else if reader.takes("rows") {
        Course::Rows(reader.number(|n| *n > 0, "Write a whole number, such as: 2")?)
    } else {
        return Err(reader.fail(COURSE));
    };
    if reader.is_done() {
        Ok(course)
    } else {
        Err(reader.fail(COURSE))
    }
}

fn branch<'l>(line: &'l Line, mut reader: Reader<'l>) -> Result<Open<'l>, NotationError> {
    let from = reader.name(BRANCH)?;
    let into = if reader.takes("->") {
        Some(reader.name(BRANCH)?)
    } else {
        None
    };
    let opposite = reader.takes("opposite");
    if !reader.is_done() {
        return Err(reader.fail("Behind a branch stand only -> with a step, and opposite."));
    }
    Ok(Open {
        line,
        from,
        into,
        opposite,
        steps: Vec::new(),
    })
}

fn step(name: &Word, mut reader: Reader<'_>) -> Result<ChainStep, NotationError> {
    let label = reader.quoted().unwrap_or(&name.text);
    let mut step = ChainStep::new(&name.text, label);
    let mut shaped = false;
    while let Some(word) = reader.peek() {
        if reader.once("via")? {
            step.via = Some(reader.text(TEXT)?.to_owned());
        } else if reader.once("detail")? {
            step.detail = Some(reader.text(TEXT)?.to_owned());
        } else if reader.once("series")? {
            step.series = reader.number(|_| true, "Write a whole number, such as: 2")?;
        } else if let Some((_, state, _)) = STATES.iter().find(|(name, ..)| word.is(name)) {
            if step.state.replace(*state).is_some() {
                return Err(reader.fail("This step is done, current or ahead already."));
            }
            reader.take();
        } else if let Some((_, shape, _)) = SHAPES.iter().find(|(name, ..)| word.is(name)) {
            if std::mem::replace(&mut shaped, true) {
                return Err(reader.fail("This step has a shape already."));
            }
            step.shape = *shape;
            reader.take();
        } else {
            return Err(reader.fail(LOOKS));
        }
    }
    Ok(step)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "course down\nstart \"Order\" round\nstock \"In stock?\" diamond # ask\npack via yes detail \"Ware\\\"house\" current\n\nbranch stock -> pack\nbuy \"Buy\" via \"no\" series 2 ahead\nbranch start opposite\nmail hexagon\n";

    #[test]
    fn a_text_reads_the_same_after_it_was_written() {
        let chain = Chain::parse(TEXT).unwrap();
        assert_eq!((chain.trunk, chain.sides.len()), (3, 2));
        assert_eq!((chain.sides[0].from, chain.sides[0].into), (1, Some(2)));
        assert!(chain.sides[1].before);
        assert_eq!(
            Chain::parse(&chain.write()).unwrap(),
            chain,
            "{}",
            chain.write()
        );
        for course in [
            Course::Rows(3),
            Course::Circle,
            Course::Line(Direction::Right),
        ] {
            let steps = ["course", "branch", "a\nb", "->", "done"];
            let steps = steps.map(|id| ChainStep::new(id, "").via("").detail("$\\n$ \\"));
            let shapes = steps
                .into_iter()
                .zip(SHAPES)
                .map(|(s, (_, shape, _))| s.shape(shape));
            let chain = Chain::new(course, shapes.collect(), Vec::new()).unwrap();
            assert_eq!(
                Chain::parse(&chain.write()).unwrap(),
                chain,
                "{}",
                chain.write()
            );
        }
    }

    #[test]
    fn mistakes_say_where_they_are() {
        for (text, wrong) in [
            ("", ""),
            ("course right", ""),
            ("course left", "left"),
            ("course rows 0", "0"),
            ("course down\ncourse down", "course down"),
            ("a\na", "a"),
            ("a round box", "box"),
            ("a done ahead", "ahead"),
            ("a via \"x\" via \"y\"", "via"),
            ("a wide", "wide"),
            ("a series x", "x"),
            ("a\nbranch b\nc", "b"),
            ("a\nbranch a", ""),
            ("a\nb\nbranch b -> a\nc", "a"),
            ("a\nbranch a\nb\nbranch b\nc", "b"),
            ("a\nbranch a beside", "beside"),
            ("course circle\na\nbranch a\nb", "branch a"),
            ("-> a", "->"),
        ] {
            let error = Chain::parse(text).unwrap_err();
            assert_eq!(&text[error.at.clone()], wrong, "{text}: {error}");
        }
        let many: String = (0..=MOST_CHAIN_STEPS).map(|n| format!("s{n}\n")).collect();
        assert!(Chain::parse(&many).is_err());
        let many = format!("a\n{}", "branch a\n".repeat(MOST_CHAIN_BRANCHES + 1));
        assert_eq!(Chain::parse(&many).unwrap_err().words, "Too many branches.");
    }

    #[test]
    fn the_options_follow_the_line() {
        let at = |marked: &str| offered(marked, Chain::suggest);
        assert_eq!(at("¦"), ["step1", "course"]);
        assert_eq!(at("course right\na\n¦"), ["step2", "branch"]);
        assert_eq!(at("course ¦"), ["right", "down", "circle", "rows"]);
        assert_eq!(at("a\nb\nbranch ¦"), ["a", "b"]);
        assert_eq!(at("a\nb\nc\nbranch a -> ¦"), ["b", "c"]);
        assert_eq!(at("a\nbranch a ¦"), ["->", "opposite"]);
        assert_eq!(at("a \"A\" box current ¦"), ["via", "detail", "series"]);
        assert!(at("a via ¦").is_empty());
    }

    #[test]
    fn every_option_and_line_of_the_help_can_be_read() {
        let around = |line: &str| {
            if line.starts_with("branch") {
                format!("check\nship\n{line}again")
            } else {
                format!("{line}last")
            }
        };
        helps(TEXT, around, Chain::suggest, Chain::hints, |text| {
            Chain::parse(text).map(drop)
        });
    }
}
