//! An automaton as text: one line for each state and each transition (`edit-beside`).

use std::ops::Range;

use super::super::links::completed;
use super::super::notation::{
    self, Kind, NotationError, Word, before_caret, exact, lines, number, option, quotes, written,
};
use super::{Automaton, MOST_STATES, MOST_TRANSITIONS, State, Transition};
use crate::model::base::{Id, MOST_AIDED, SourceHint, SourceOption};

type Say<'a> = &'a dyn Fn(&str) -> String;

/// The farthest column and row that can be written.
const FARTHEST: f32 = 1_000.0;

const NO_STATE: &str = "Write a state, such as: q0 start";

/// The help: how it is written, and what it means.
const HINTS: [(&str, &str); 7] = [
    ("q0", "a state with this name"),
    ("q0 \"Ready\"", "a state that shows another text"),
    ("q0 start", "a run begins here"),
    ("q0 accepting", "a word that ends here is accepted"),
    (
        "q0 at 1, 0.5",
        "its column and row; or drag it in the drawing",
    ),
    ("q0 -> q1: a, b", "a transition for these symbols"),
    ("# note", "only for the reader"),
];

impl Automaton {
    /// Reads an automaton from a text with one line for each state and each transition:
    ///
    /// ```
    /// # use rune_kit_extended::model::drawing::Automaton;
    /// let text = r#"
    /// idle "Idle" start at 0, 0
    /// busy "Busy" accepting at 1, 0
    /// idle -> busy: begin
    /// busy -> idle: end, fail
    /// "#;
    /// let automaton = Automaton::parse(text)?;
    /// assert_eq!(automaton.states().len(), 2);
    /// # Ok::<(), rune_kit_extended::model::drawing::NotationError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`NotationError`] with the place and the reason.
    pub fn parse(text: &str) -> Result<Automaton, NotationError> {
        let lines = lines(text)?;
        let (mut states, mut links) = (Vec::new(), Vec::new());
        let mut names = std::collections::BTreeSet::new();
        let mut symbols = 0;
        for line in &lines {
            let words = line.words.as_slice();
            if words.iter().any(|w| w.is("->")) {
                let link = transition(words, line.at.end)?;
                symbols += link.2.symbols.len();
                if symbols > MOST_TRANSITIONS {
                    return Err(NotationError::new(line.at.clone(), "Too many transitions."));
                }
                links.push(link);
            } else {
                if states.len() == MOST_STATES {
                    return Err(NotationError::new(line.at.clone(), "Too many states."));
                }
                let state = state(words, line.at.end)?;
                if !names.insert(state.id.clone()) {
                    let at = words[0].at.clone();
                    return Err(NotationError::new(
                        at,
                        "There is a state with this name already.",
                    ));
                }
                states.push(state);
            }
        }
        if states.is_empty() {
            return Err(NotationError::new(text.len()..text.len(), NO_STATE));
        }
        for (from, to, link) in &links {
            for (at, id) in [(from, &link.from), (to, &link.to)] {
                if !names.contains(id) {
                    let words = "There is no state with this name. Give it a line of its own.";
                    return Err(NotationError::new(at.clone(), words));
                }
            }
        }
        let links: Vec<_> = links.into_iter().map(|(_, _, link)| link).collect();
        // Names, places and limits are checked above.
        Automaton::new(states, &links)
            .map_err(|_| NotationError::new(0..0, "This cannot be drawn."))
    }

    /// The automaton as text, which [`Automaton::parse`] reads as the same one. It refuses the text of an
    /// automaton without a state, with a state whose name is empty, with a place farther out than 1,000,
    /// or that is longer than [`MOST_NOTATION_BYTES`](crate::model::drawing::MOST_NOTATION_BYTES).
    pub fn write(&self) -> String {
        let mut out = String::new();
        for state in &self.states {
            out.push_str(&written(state.id.as_str()));
            if state.name != state.id.as_str() {
                out.push(' ');
                out.push_str(&quotes(&state.name));
            }
            if state.start {
                out.push_str(" start");
            }
            if state.accepting {
                out.push_str(" accepting");
            }
            if let Some([column, row]) = state.place {
                out.push_str(&format!(" at {}, {}", exact(column), exact(row)));
            }
            out.push('\n');
        }
        if !self.links.is_empty() {
            out.push('\n');
        }
        for ([from, to], symbols) in &self.links {
            let [from, to] = [from, to].map(|at| written(self.states[*at].id.as_str()));
            let symbols: Vec<_> = symbols.iter().map(|s| written(s)).collect();
            out.push_str(&format!("{from} -> {to}: {}\n", symbols.join(", ")));
        }
        out
    }

    /// The change of a text that moves the state `id` by columns and rows, after the user dragged it:
    /// the bytes to replace, and by what. A state without a place gets one if others have one. `None` if
    /// the library arranges all of them.
    pub fn moved(text: &str, id: &Id, by: [f32; 2]) -> Option<(Range<usize>, String)> {
        let lines = lines(text).ok()?;
        let own = lines
            .iter()
            .map(|line| line.words.as_slice())
            .find(|words| {
                words[0].name() == Some(id.as_str()) && !words.iter().any(|w| w.is("->"))
            })?;
        let place = |from: f32, by: f32| {
            let value = (from + by).clamp(-FARTHEST, FARTHEST);
            value.is_finite().then(|| number(value))
        };
        let mut words = own.iter().skip(1);
        let Some(at) = words.position(|w| w.kind == Kind::Plain && w.is("at")) else {
            let states = Automaton::parse(text).ok()?.states;
            let own_at = states.iter().position(|s| s.id == *id)?;
            let [x, y] = completed(states.iter().map(|s| s.place))[own_at]?;
            let end = own.last()?.at.end;
            let words = format!(" at {}, {}", place(x, by[0])?, place(y, by[1])?);
            return Some((end..end, words));
        };
        let [x, _, y] = own.get(at + 2..at + 5)? else {
            return None;
        };
        let read = |word: &Word| word.text.parse::<f32>().ok();
        let place = format!("{}, {}", place(read(x)?, by[0])?, place(read(y)?, by[1])?);
        Some((x.at.start..y.at.end, place))
    }

    /// What can stand at the byte `caret` of the text of an automaton. `say` gives the details in the
    /// language of the user, such as
    /// [`DrawingMessages::say`](crate::view::messages::DrawingMessages::say).
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        if text.len() > MOST_AIDED {
            return Vec::new();
        }
        let Some((words, typed)) = before_caret(text, caret) else {
            return Vec::new();
        };
        let known = known(text, &typed);
        let put = |label: &str, detail: &str, insert: &str| {
            option(text, &typed, label, say(detail), insert)
        };
        let after = |label: &str, detail: &str, insert: &str| {
            option(text, &(caret..caret), label, say(detail), insert)
        };
        let states = |detail| known.iter().map(move |name| (written(name), detail));
        let arrow = words.iter().position(|w| w.is("->"));
        let mut out = Vec::new();
        match (words.as_slice(), arrow) {
            ([], _) => {
                out.extend(
                    states("a transition from this state").map(|(name, detail)| {
                        put(&format!("{name} ->"), detail, &format!("{name} -> "))
                    }),
                );
                if typed.is_empty() {
                    let count = known.len();
                    let free = (count..)
                        .map(|n| format!("q{n}"))
                        .find(|n| !known.contains(n));
                    let free = free.unwrap_or_else(|| "q".into());
                    out.push(put(&free, "a new state", &free));
                } else {
                    out.extend(looks(&[], &after));
                    out.push(after("->", "a transition to another state", "-> "));
                }
            }
            (_, Some(at)) if at + 1 == words.len() => {
                out.extend(states("a state").map(|(name, detail)| put(&name, detail, &name)));
                if !typed.is_empty() {
                    out.push(after(":", "the symbols", ": "));
                }
            }
            (words, Some(_)) => {
                let last = words.last();
                if last.is_some_and(|w| w.is(":") || w.is(",")) {
                    if !typed.is_empty() {
                        out.push(after(",", "one more symbol", ", "));
                    }
                } else if words.iter().any(|w| w.is(":")) {
                    out.push(put(",", "one more symbol", ", "));
                } else {
                    out.push(put(":", "the symbols", ": "));
                }
            }
            (words, None) => {
                let place = words.iter().skip(1).any(|w| w.is("at"));
                if !place {
                    out.extend(looks(words, &put));
                }
                if words.len() == 1 && typed.is_empty() {
                    out.push(put("->", "a transition to another state", "-> "));
                }
            }
        }
        out
    }

    /// How an automaton is written, for the help beside its text.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        let hint = |(write, means): &(&str, &str)| {
            SourceHint::new(*write, say(means)).insert(format!("{write}\n"))
        };
        HINTS.iter().map(hint).collect()
    }
}

/// What a state can still have.
fn looks(words: &[Word], put: &dyn Fn(&str, &str, &str) -> SourceOption) -> Vec<SourceOption> {
    let has = |name: &str| words.iter().skip(1).any(|w| w.is(name));
    let mut out = Vec::new();
    if words.len() < 2 {
        out.push(put("\"…\"", "the text that it shows", "\"\"").back(1));
    }
    for (name, detail) in [
        ("start", "a run begins here"),
        ("accepting", "a word that ends here is accepted"),
    ] {
        if !has(name) {
            out.push(put(name, detail, name));
        }
    }
    out.push(put("at", "its column and row", "at 0, 0"));
    out
}

/// The names of the states that have a line, but not the one that is being typed.
fn known(text: &str, typed: &Range<usize>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut from = 0;
    for line in text.split_inclusive('\n') {
        // A line with a mistake does not hide the others.
        let words = notation::lines(line).unwrap_or_default().into_iter().next();
        if let Some(line) = words
            && !line.words.iter().any(|w| w.is("->"))
            && let Some(name) = line.words[0].name()
            && from + line.words[0].at.start != typed.start
        {
            out.push(name.to_owned());
        }
        from += line.len();
    }
    out
}

fn missing(at: usize, words: &'static str) -> NotationError {
    NotationError::new(at..at, words)
}

/// A column or a row.
fn coordinate(word: Option<&Word>, end: usize, form: &'static str) -> Result<f32, NotationError> {
    let word = word.ok_or_else(|| missing(end, form))?;
    let value = word.text.parse::<f32>().ok();
    let good = value.filter(|v| v.abs() <= FARTHEST);
    good.ok_or_else(|| NotationError::new(word.at.clone(), "Write a number from -1000 to 1000."))
}

fn state(words: &[Word], end: usize) -> Result<State, NotationError> {
    let first = &words[0];
    let Some(name) = first.name().filter(|name| !name.is_empty()) else {
        return Err(NotationError::new(first.at.clone(), NO_STATE));
    };
    let mut state = State::new(name, name);
    let mut rest = words[1..].iter().peekable();
    if let Some(label) = rest.next_if(|w| w.kind == Kind::Quoted) {
        state.name.clone_from(&label.text);
    }
    while let Some(word) = rest.next() {
        match word.text.as_str() {
            "start" if word.kind == Kind::Plain => state.start = true,
            "accepting" if word.kind == Kind::Plain => state.accepting = true,
            // A drag changes the one place that there is.
            "at" if word.kind == Kind::Plain && state.place.is_some() => {
                let words = "This state has a place already.";
                return Err(NotationError::new(word.at.clone(), words));
            }
            "at" if word.kind == Kind::Plain => {
                let place = "Write a column and a row, such as: at 1, 0";
                let column = coordinate(rest.next(), end, place)?;
                let comma = rest.next().ok_or_else(|| missing(end, place))?;
                if !comma.is(",") {
                    return Err(NotationError::new(comma.at.clone(), place));
                }
                state.place = Some([column, coordinate(rest.next(), end, place)?]);
            }
            _ => {
                let words = "A state can have a text in quotes, start, accepting and at.";
                return Err(NotationError::new(word.at.clone(), words));
            }
        }
    }
    Ok(state)
}

type Placed = (Range<usize>, Range<usize>, Transition);

fn transition(words: &[Word], end: usize) -> Result<Placed, NotationError> {
    let form = "Write a transition as: q0 -> q1: a, b";
    let name = |at: usize| {
        let word = words.get(at).ok_or_else(|| missing(end, form))?;
        let name = word.name().filter(|name| !name.is_empty());
        let name = name.ok_or_else(|| NotationError::new(word.at.clone(), form))?;
        Ok::<_, NotationError>((word.at.clone(), name.to_owned()))
    };
    let (from_at, from) = name(0)?;
    match words.get(1) {
        Some(arrow) if arrow.is("->") => {}
        Some(other) => return Err(NotationError::new(other.at.clone(), form)),
        None => return Err(missing(end, form)),
    }
    let (to_at, to) = name(2)?;
    let symbols = "Write the symbols behind a colon, such as: a, b";
    match words.get(3) {
        Some(colon) if colon.is(":") => {}
        Some(other) => return Err(NotationError::new(other.at.clone(), symbols)),
        None => return Err(missing(end, symbols)),
    }
    let mut all = Vec::new();
    let mut rest = words[4..].iter();
    loop {
        let word = rest.next().ok_or_else(|| missing(end, symbols))?;
        let symbol = word.name();
        let symbol = symbol.ok_or_else(|| NotationError::new(word.at.clone(), symbols))?;
        all.push(symbol.to_owned());
        match rest.next() {
            None => break,
            Some(comma) if comma.is(",") => {}
            Some(other) => return Err(NotationError::new(other.at.clone(), symbols)),
        }
    }
    let link = Transition {
        from: Id::new(from),
        to: Id::new(to),
        symbols: all,
    };
    Ok((from_at, to_at, link))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "q0 \"q₀\" start at 0, 0\nq1 at 1, 0 # middle\nq2 accepting at 2, 0.5\n\nq0 -> q1: a, \"b c\"\nq1 -> q2: b\n";

    #[test]
    fn a_text_reads_the_same_after_it_was_written() {
        let automaton = Automaton::parse(TEXT).unwrap();
        assert_eq!(automaton.states()[0].name(), "q₀");
        assert_eq!(automaton.states()[2].place, Some([2.0, 0.5]));
        let again = automaton.write();
        assert_eq!(Automaton::parse(&again).unwrap(), automaton);
        assert!(again.contains("q0 -> q1: a, \"b c\""), "{again}");
    }

    #[test]
    fn names_and_places_come_back_as_they_were() {
        let states = vec![
            State::new("a\nb", "one\r\ntwo").at(1.0 / 3.0, -0.1),
            State::new("a b", "a b").at(1e-7, 1_000.0),
            State::new("at", "start").start(),
        ];
        let links = [Transition::new("a\nb", "at", "->").or("")];
        let automaton = Automaton::new(states, &links).unwrap();
        assert_eq!(Automaton::parse(&automaton.write()).unwrap(), automaton);
    }

    #[test]
    fn a_dragged_state_gets_its_new_place_in_the_text() {
        let (range, place) = Automaton::moved(TEXT, &Id::new("q2"), [-0.5, 1.25]).unwrap();
        assert_eq!((&TEXT[range], place.as_str()), ("2, 0.5", "1.5, 1.75"));
        assert_eq!(Automaton::moved("q0", &Id::new("q0"), [1.0, 0.0]), None);
        // A state without a place stands below the others, and gets its own by the drag.
        let text = "a at 1, 0\nb \"B\" # new\nc at 2, 1.5";
        let (range, place) = Automaton::moved(text, &Id::new("b"), [0.5, 0.0]).unwrap();
        assert_eq!((range, place.as_str()), (15..15, " at 1.5, 2.5"));
        assert_eq!(Automaton::moved(TEXT, &Id::new("q9"), [1.0, 0.0]), None);
    }

    #[test]
    fn mistakes_say_where_they_are() {
        for (text, wrong) in [
            ("", ""),
            ("q0\nq0", "q0"),
            ("q0 begin", "begin"),
            ("q0 at 1 2", "2"),
            ("q0 at x, 2", "x"),
            ("q0 at 1, 2000", "2000"),
            ("q0 at 1, NaN", "NaN"),
            ("q0 at 1, 2 at 3, 4", "at"),
            ("q0 \"a\" \"b\"", "\"b\""),
            ("q0\nq0 -> q7: a", "q7"),
            ("q0\nq0 -> q0", ""),
            ("q0\nq0 -> q0: a b", "b"),
            ("q0\n-> q0: a", "->"),
            ("q0 \"open", "\"open"),
        ] {
            let error = Automaton::parse(text).unwrap_err();
            assert_eq!(&text[error.at.clone()], wrong, "{text}: {error}");
        }
    }

    #[test]
    fn the_options_follow_the_line() {
        let labels = |marked: &str| -> Vec<String> {
            let caret = marked.find('¦').unwrap();
            let text = marked.replace('¦', "");
            let options = Automaton::suggest(&text, caret, &str::to_owned);
            options.into_iter().map(|o| o.label).collect()
        };
        assert_eq!(labels("q0\n¦"), ["q0 ->", "q1"]);
        assert_eq!(labels("q0 ¦"), ["\"…\"", "start", "accepting", "at", "->"]);
        assert_eq!(labels("q0 start ¦"), ["accepting", "at"]);
        assert_eq!(labels("q0\nq1\nq0 -> ¦"), ["q0", "q1"]);
        assert_eq!(labels("q0\nq0 -> q0 ¦"), [":"]);
        assert_eq!(labels("q0\nq0 -> q0: a¦"), [","]);
        assert!(labels("q0 # a ¦").is_empty() && labels("q0 \"a¦").is_empty());
    }

    #[test]
    fn every_option_and_line_of_the_help_can_be_read() {
        for hint in Automaton::hints(&str::to_owned) {
            let line = hint.insert.unwrap();
            let text = if line.contains("->") || line.starts_with('#') {
                format!("q0\nq1\n{line}")
            } else {
                line
            };
            assert!(Automaton::parse(&text).is_ok(), "{text}");
        }
        for caret in 0..=TEXT.len() {
            for option in Automaton::suggest(TEXT, caret, &str::to_owned) {
                let mut next = TEXT.to_owned();
                next.replace_range(option.replace.clone(), &option.insert);
                assert!(next.is_char_boundary(option.replace.start + option.caret));
                let _ = Automaton::parse(&next);
            }
        }
    }
}
