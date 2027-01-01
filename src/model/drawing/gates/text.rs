//! A logic diagram as text: one line for each part (`figure-texts`).

use std::ops::Range;

use super::arrange::stands;
use super::{
    FARTHEST_LOGIC_COLUMN, FARTHEST_LOGIC_ROW, GateKind, Logic, LogicKind, LogicPart,
    MOST_LOGIC_LINKS, MOST_LOGIC_PARTS, Norm, Signal,
};
use crate::model::base::{Id, SourceHint, SourceOption};
use crate::model::drawing::norms::{SYMBOLS, norm, with_symbols, written_norm};
use crate::model::drawing::notation::{Kind, NotationError, Word, lines, quotes, written};
use crate::model::drawing::parts::{moved, readable};
use crate::model::drawing::phrase::{
    Extra, Form, Read, SIGNAL, Say, Scale, Slot, Speech, Start, Value, Wired, placed, point,
    signal, signals,
};

const SOURCE: Start = Start::New(SIGNAL);
const VALUE: u8 = 1;
const NAME: &str = "the name that it shows";

const PARTS: &str = "There are too many parts.";
const LINKS: &str = "There are too many inputs and outputs.";
const ONE: &str = "This gate takes one signal.";
const NO_OUTPUT: &str = "This block has no output with this name.";
const NONE: &str = "This block has no output.";
const TWICE: &str = "This block has two outputs with the same name.";

/// The numbers of a place. The column is checked on its own.
const PLACE: Scale = Scale {
    whole: false,
    least: -FARTHEST_LOGIC_ROW as f64,
    most: FARTHEST_LOGIC_ROW as f64,
    mistake: "The column and the row are numbers up to 400.",
};
const COLUMN: &str = "The column is a whole number from 0 to 60.";
const AT: &[Extra] = &[Extra::new("at", "its column and row").with(&[Slot::Point(&PLACE)])];

const fn gate(word: &'static str, means: &'static str) -> Form {
    Form::new(word, means, SOURCE)
        .with(&[Slot::Signals])
        .label(NAME)
        .can(&[AT])
}

/// The words of the kinds; the gates stand first, in the order of [`GateKind::ALL`].
static FORMS: [Form; 12] = [
    gate("and", "1 if all inputs are 1"),
    gate("nand", "0 if all inputs are 1"),
    gate("or", "1 if one input is 1 or more are"),
    gate("nor", "0 if one input is 1 or more are"),
    gate("xor", "1 if an odd number of inputs is 1"),
    gate("xnor", "0 if an odd number of inputs is 1"),
    gate("not", "the opposite of its input"),
    gate("buffer", "the same as its input"),
    Form::new("input", "a signal from outside", SOURCE)
        .label(NAME)
        .can(&[
            &[
                Extra::new("1", "it is on").one_of(VALUE),
                Extra::new("0", "it is off").one_of(VALUE),
            ],
            AT,
        ]),
    Form::new("output", "a signal that leaves the circuit", Start::New(2))
        .with(&[Slot::Signal])
        .label(NAME)
        .can(&[AT]),
    Form::new("block", "a box with inputs and outputs", SOURCE)
        .with(&[Slot::Pins, Slot::Outputs])
        .label(NAME)
        .can(&[AT]),
    SYMBOLS,
];

pub(super) static SPEECH: Speech = Speech {
    forms: &FORMS,
    name: ("g", "a new part"),
    empty: "Write a part, such as: a input 1",
    kind: "Write what this part is, such as: and",
    unknown: "There is no signal with this name. Give it a line of its own.",
    joins: false,
};

/// The help: how it is written, and what it means.
pub(super) const HINTS: [(&str, &str); 10] = [
    ("a input 1", "a signal from outside that is on"),
    ("b input \"B\" 0", "one that is off and shows another name"),
    (
        "g1 and a, b",
        "a gate with its signals: and, nand, or, nor, xor, xnor, not, buffer",
    ),
    ("g2 or !a, b", "a signal turned around at the input"),
    ("s output g1 \"Sum\"", "a signal that leaves the circuit"),
    (
        "ff block S: a, R: b -> Q 1, P 0",
        "a box with named inputs and outputs, and the values of these",
    ),
    (
        "p output ff:P",
        "another output of a block than the first one",
    ),
    (
        "g3 not a at 2, 4",
        "a part in column 2 and row 4; or drag it in the drawing",
    ),
    ("symbols us", "the symbols of the United States"),
    ("# note", "only for the reader"),
];

#[cfg(test)]
const SAID: [&str; 7] = [PARTS, LINKS, ONE, NO_OUTPUT, NONE, TWICE, COLUMN];

impl Logic {
    /// Reads a logic diagram from a text with one line for each part:
    ///
    /// ```
    /// # use rune_kit_extended::model::{base::Id, drawing::Logic};
    /// let text = r#"
    /// a input "A" 1
    /// b input "B" 0
    /// both and a, !b
    /// out output both "Out"
    /// "#;
    /// let logic = Logic::parse(text)?;
    /// assert_eq!(logic.value(&Id::new("out")), Some(true));
    /// # Ok::<(), rune_kit_extended::model::drawing::NotationError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`NotationError`] with the place and the reason.
    pub fn parse(text: &str) -> Result<Logic, NotationError> {
        let lines = SPEECH.read(text)?;
        let outputs = |line: &Read| match line.values.get(1) {
            Some(Value::Outputs(outputs)) => outputs.len(),
            _ => 0,
        };
        let blocks = lines.iter().filter(|line| line.form.word == "block");
        let blocks: std::collections::BTreeMap<_, _> =
            blocks.map(|line| (line.id.name.as_str(), line)).collect();
        // That each signal is there; its line tells which outputs it has.
        for wired in lines.iter().flat_map(|line| signals(&line.values)) {
            let block = blocks.get(wired.from.name.as_str());
            let named = wired.output.as_ref();
            let found = block.is_some_and(|block| match block.values.get(1) {
                Some(Value::Outputs(all)) => {
                    named.is_some_and(|named| all.iter().any(|(own, _)| own.name == named.name))
                }
                _ => false,
            });
            if let Some(named) = named.filter(|_| !found) {
                return Err(NotationError::new(named.at.clone(), NO_OUTPUT));
            }
            if block.is_some_and(|block| outputs(block) == 0) {
                return Err(NotationError::new(wired.from.at.clone(), NONE));
            }
        }
        let (mut parts, mut pins) = (Vec::new(), 0);
        for line in lines.iter().filter(|line| line.form.start != Start::Word) {
            if parts.len() == MOST_LOGIC_PARTS {
                return Err(line.wrong(PARTS));
            }
            let mut part = part(line)?;
            if let Some(place) = point(line.extra("at")) {
                if place[0].fract() != 0.0
                    || !(0.0..=FARTHEST_LOGIC_COLUMN as f64).contains(&place[0])
                {
                    return Err(NotationError::new(line.place("at"), COLUMN));
                }
                part.set_place(Some(place.map(|v| v as f32)));
            }
            pins += part.inputs.len() + part.outputs();
            if pins > MOST_LOGIC_LINKS {
                return Err(line.wrong(LINKS));
            }
            parts.push(part);
        }
        // Names, signals and limits are checked above.
        let logic = Logic::new(parts);
        let logic = logic.map_err(|_| NotationError::new(0..0, "This cannot be drawn."))?;
        Ok(logic.norm(norm(&lines)?))
    }

    /// The diagram as text with the values of its inputs and blocks, which [`Logic::parse`] reads as the
    /// same one. Gates that feed back begin anew then. `parse` refuses the text of a diagram without a
    /// part, with an identity that is empty, with a gate without a signal, or that is longer than
    /// [`MOST_NOTATION_BYTES`](crate::model::drawing::MOST_NOTATION_BYTES).
    pub fn write(&self) -> String {
        let mut out = written_norm(self.norm);
        for part in &self.parts {
            out.push_str(&line(part));
        }
        out
    }

    /// The change of a text that gives an input this value, after the user turned it around: the bytes
    /// to replace, and by what. `None` if there is no such input.
    pub fn with_value(text: &str, id: &Id, on: bool) -> Option<(Range<usize>, String)> {
        let lines = lines(text).ok()?;
        let mut words = lines.iter().map(|line| line.words.as_slice());
        let own = words.find(|words| {
            words[0].name() == Some(id.as_str()) && words.get(1).is_some_and(|w| w.is("input"))
        })?;
        let value = if on { "1" } else { "0" };
        let value_of = |w: &&Word| w.kind == Kind::Plain && (w.is("0") || w.is("1"));
        // The numbers of a place are none of its values.
        let place = own
            .iter()
            .position(|w| w.kind == Kind::Plain && w.is("at") && w.at != own[0].at);
        let place = place.map_or(0..0, |at| at..at + 4);
        let words = own.iter().enumerate().skip(2);
        let words = words.filter(|(at, _)| !place.contains(at));
        let old = words.map(|(_, word)| word).find(value_of);
        Some(match old {
            Some(old) => (old.at.clone(), value.into()),
            None => {
                let end = own.last()?.at.end;
                (end..end, format!(" {value}"))
            }
        })
    }

    /// The change of a text that moves the part `id` by columns and rows, after the user dragged it: the
    /// bytes to replace, and by what. Only this part gets a place; the others stay where their signals
    /// lead them. `None` if the text cannot be read or has no such part.
    pub fn moved(text: &str, id: &Id, by: [f32; 2]) -> Option<(Range<usize>, String)> {
        let logic = Logic::parse(text).ok()?;
        let at = *logic.by_id.get(id)?;
        let from = stands(&logic)[at];
        let setting = |words: &[Word]| words[0].kind == Kind::Plain && words[0].is(SYMBOLS.word);
        let own =
            readable(text).find(|words| words[0].name() == Some(id.as_str()) && !setting(words))?;
        let first = if logic.parts[at].inputs.is_empty() {
            0.0
        } else {
            1.0
        };
        let range = [
            [first, FARTHEST_LOGIC_COLUMN as f32],
            [-FARTHEST_LOGIC_ROW, FARTHEST_LOGIC_ROW],
        ];
        // In the steps that the text keeps.
        let by = [by[0].round(), (by[1] * 2.0).round() / 2.0];
        moved(text, [(own, 1)], |_| Some(from), id, by, range)
    }

    /// The change of a text that uses these symbols: the bytes to replace, and by what. `None` if the
    /// text cannot be read.
    pub fn with_symbols(text: &str, norm: Norm) -> Option<(Range<usize>, String)> {
        with_symbols(&SPEECH, text, norm)
    }

    /// What can stand at the byte `caret` of the text of a logic diagram. `say` gives the details in the
    /// language of the user, such as
    /// [`DrawingMessages::say`](crate::view::messages::DrawingMessages::say).
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        SPEECH.suggest(text, caret, say)
    }

    /// How a logic diagram is written, for the help beside its text.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        SPEECH.hints(&HINTS, say)
    }
}

fn taken(wired: &Wired) -> Signal {
    Signal {
        part: Id::new(wired.from.name.as_str()),
        output: wired.output.as_ref().map(|named| named.name.clone()),
        inverted: wired.inverted,
    }
}

fn part(line: &Read) -> Result<LogicPart, NotationError> {
    let id = line.id.name.as_str();
    let wired = signals(&line.values);
    let mut inputs = wired.iter().map(taken);
    let label = line.label.as_deref();
    Ok(match line.form.word {
        "input" => {
            let value = line.has("1").then_some(true);
            let value = value.or(line.has("0").then_some(false));
            LogicPart::input(id, label.unwrap_or(id)).holding([value])
        }
        "output" => {
            let signal = inputs.next().unwrap_or_else(|| Signal::of(""));
            LogicPart::output(id, label.unwrap_or(id), signal)
        }
        "block" => {
            let outputs = match line.values.get(1) {
                Some(Value::Outputs(outputs)) => outputs.as_slice(),
                _ => &[],
            };
            for (at, (named, _)) in outputs.iter().enumerate() {
                if outputs[..at]
                    .iter()
                    .any(|(other, _)| other.name == named.name)
                {
                    return Err(NotationError::new(named.at.clone(), TWICE));
                }
            }
            let pins = wired.iter().map(|w| (w.pin.as_str(), taken(w)));
            let names = outputs.iter().map(|(named, _)| named.name.as_str());
            let values = outputs.iter().map(|(_, value)| *value);
            LogicPart::block(id, label.unwrap_or_default(), pins, names).holding(values)
        }
        word => {
            let at = FORMS.iter().position(|form| form.word == word);
            let kind = at.and_then(|at| GateKind::ALL.get(at)).copied();
            let kind = kind.unwrap_or(GateKind::Buffer);
            if let (GateKind::Not | GateKind::Buffer, Some(second)) = (kind, wired.get(1)) {
                return Err(NotationError::new(second.from.at.clone(), ONE));
            }
            LogicPart::gate(id, kind, inputs).named(label.unwrap_or_default())
        }
    })
}

fn line(part: &LogicPart) -> String {
    let taken = |own: &Signal| {
        let sign = if own.inverted { "!" } else { "" };
        let output = own.output.iter().map(|name| format!(":{}", written(name)));
        format!(
            "{sign}{}{}",
            signal(own.part.as_str()),
            output.collect::<String>()
        )
    };
    let all: Vec<_> = part.inputs.iter().map(taken).collect();
    let value = |value: &Option<bool>| match value {
        None => "",
        Some(true) => " 1",
        Some(false) => " 0",
    };
    let id = part.id.as_str();
    let mut out = SPEECH.id(id);
    let named = |usual: &str| {
        let own = (part.name != usual).then(|| format!(" {}", quotes(&part.name)));
        own.unwrap_or_default()
    };
    match part.kind {
        LogicKind::Input => {
            let held = part.held.first().map_or("", value);
            out.push_str(&format!(" input{}{held}", named(id)));
        }
        LogicKind::Output => out.push_str(&format!(" output {}{}", all.join(", "), named(id))),
        LogicKind::Gate(kind) => {
            let at = GateKind::ALL.iter().position(|own| *own == kind);
            let word = at.map_or("buffer", |at| FORMS[at].word);
            out.push_str(&format!(" {word} {}{}", all.join(", "), named("")));
        }
        LogicKind::Block => {
            out.push_str(&format!(" block{}", named("")));
            let pins = part.input_names.iter().zip(&all);
            let pins: Vec<_> = pins.map(|(n, s)| format!("{}: {s}", written(n))).collect();
            if !pins.is_empty() {
                out.push_str(&format!(" {}", pins.join(", ")));
            }
            let outputs = part.output_names.iter().zip(&part.held);
            let outputs = outputs.map(|(n, held)| format!("{}{}", written(n), value(held)));
            let outputs: Vec<_> = outputs.collect();
            if !outputs.is_empty() {
                out.push_str(&format!(" -> {}", outputs.join(", ")));
            }
        }
    }
    if let Some(place) = part.place {
        out.push_str(&format!(" at {}", placed(place.map(f64::from))));
    }
    out.push('\n');
    out
}

#[cfg(test)]
impl Logic {
    /// Every text of the notation that a user can see, for a test of the translations.
    pub(crate) fn said() -> Vec<&'static str> {
        let mut all = SPEECH.said();
        all.extend(SAID);
        all.extend(HINTS.map(|(_, means)| means));
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::drawing::phrase::tests::{Tried, offered, wrong};

    const TEXT: &str = r#"
a input "A" 1 at 0, -2.5
b input at 1, 0 0 "B"
"!c" input
both and a, !b "Both"
"one of" xor both, !"!c", a
turned not both at 4, 12
ff block "Store" S: both, ">C": !"!c", R: turned -> Q 1, "Q x" 0, P at 7, 1
bare block "" -> Z
q output ff "Out" at 9, 3
p output !ff:"Q x"
"#;

    #[test]
    fn a_logic_diagram_is_read_as_it_is_written() {
        Tried {
            speech: &SPEECH,
            hints: &HINTS,
            parse: Logic::parse,
            write: Logic::write,
            text: TEXT,
        }
        .holds();
        let logic = Logic::parse(TEXT).unwrap();
        assert_eq!(logic.value(&Id::new("both")), Some(true));
        assert_eq!(logic.value(&Id::new("p")), Some(true));
        for kind in GateKind::ALL {
            let parts = vec![
                LogicPart::input("i", "x"),
                LogicPart::gate("g", kind, ["i"]),
            ];
            let logic = Logic::new(parts).unwrap();
            assert_eq!(Logic::parse(&logic.write()).unwrap(), logic);
        }
    }

    const HALF: &str = "a input 1
b input 0
both and a, b
any or a, b
odd xor both, any
s output odd
";

    fn after(text: &str, id: &str, by: [f32; 2]) -> Option<String> {
        let (range, with) = Logic::moved(text, &Id::new(id), by)?;
        let mut text = text.to_owned();
        text.replace_range(range, &with);
        Some(text)
    }

    #[test]
    fn a_drag_gives_a_place_to_one_part_only() {
        let before = stands(&Logic::parse(HALF).unwrap());
        let moved = after(HALF, "any", [1.0, 2.5]).unwrap();
        let at = |n: usize| moved.lines().nth(n).unwrap().to_owned();
        assert!(at(3).starts_with("any or a, b at 2, "), "{moved}");
        assert_eq!(moved.matches(" at ").count(), 1);
        let logic = Logic::parse(&moved).unwrap();
        let now = stands(&logic);
        for at in 0..6 {
            let by = if at == 3 { [1.0, 2.5] } else { [0.0; 2] };
            assert_eq!(
                now[at],
                [before[at][0] + by[0], before[at][1] + by[1]],
                "{at}"
            );
        }
        assert_eq!(logic.value(&Id::new("s")), Some(true));
        // And on from there, back again, and no farther than the first column with a wire before it.
        let back = after(&moved, "any", [-9.0, -2.5]).unwrap();
        assert_eq!(stands(&Logic::parse(&back).unwrap()), before);
        assert_eq!(after(HALF, "none", [1.0, 0.0]), None);
        assert_eq!(after(HALF, "any", [f32::NAN, 0.0]), None);
    }

    #[test]
    fn names_that_are_words_do_not_hide_a_place() {
        let text = "at input 0 at 0, 1\n\"symbols\" and at, at at 2, 0";
        let moved = after(text, "at", [0.0, 1.0]).unwrap();
        assert_eq!(moved, text.replace("0, 1", "0, 2"));
        let moved = after(text, "symbols", [1.0, 0.0]).unwrap();
        assert_eq!(moved, text.replace("2, 0", "3, 0"));
        let (range, by) = Logic::with_value(text, &Id::new("at"), true).unwrap();
        assert_eq!((range, by.as_str()), (9..10, "1"));
        let bare = "at input at 0, 1";
        let (range, by) = Logic::with_value(bare, &Id::new("at"), true).unwrap();
        assert_eq!((range, by.as_str()), (16..16, " 1"));
    }

    #[test]
    fn mistakes_say_where_they_are() {
        for (text, at, words) in [
            ("a input\nb not a, a", "a", ONE),
            ("a input\nb and a, c", "c", SPEECH.unknown),
            ("a input\nb output a\nc and b", "b", SPEECH.unknown),
            ("a input\nb and a:Q", "Q", NO_OUTPUT),
            ("a block D: b -> Q\nb input\nc and a:P", "P", NO_OUTPUT),
            ("a block\nc and !a", "a", NONE),
            ("a block -> Q, Q", "Q", TWICE),
            ("a input at 0.5, 0", "at", COLUMN),
            ("a input at -1, 0", "at", COLUMN),
            ("a input at 1, 401", "401", PLACE.mistake),
        ] {
            assert_eq!(wrong(Logic::parse, text), (at.into(), words), "{text}");
        }
        for (text, at) in [
            ("a and", ""),
            ("a input 1 0", "0"),
            ("a input 2", "2"),
            ("a input\nb block D a", "a"),
            ("a input\nb block D: a, -> Q", "->"),
        ] {
            assert_eq!(wrong(Logic::parse, text).0, at, "{text}");
        }
    }

    #[test]
    fn a_value_changes_in_the_text() {
        let change = |id: &str, on: bool| {
            let (range, by) = Logic::with_value(TEXT, &Id::new(id), on)?;
            let mut text = TEXT.to_owned();
            text.replace_range(range, &by);
            Logic::parse(&text).unwrap().value(&Id::new(id))
        };
        assert_eq!(
            [change("a", false), change("b", true)],
            [Some(false), Some(true)]
        );
        assert_eq!(change("!c", true), Some(true));
        assert_eq!(change("both", true), None);
    }

    #[test]
    fn the_options_follow_the_line() {
        let ask = |marked: &str| offered(&SPEECH, marked);
        let start = "a input\nff block D: a -> Q, P\n";
        assert_eq!(ask(&format!("{start}g and ¦")), ["a", "ff"]);
        assert_eq!(ask(&format!("{start}g and !¦")), ["!a", "!ff"]);
        assert_eq!(ask(&format!("{start}g and a, f¦")), ["ff"]);
        assert_eq!(
            ask(&format!("{start}g and ff¦")),
            [":Q", ":P", ",", "\"…\"", "at"]
        );
        assert_eq!(ask(&format!("{start}g and ff:¦")), ["Q", "P"]);
        assert_eq!(ask("a input ¦"), ["\"…\"", "1", "0", "at"]);
        assert_eq!(ask("a input \"A\" 1 ¦"), ["at"]);
        assert_eq!(ask("a input \"A\" 1 at 0, 0 ¦"), Vec::<String>::new());
        assert_eq!(ask("a block ¦"), ["\"…\"", "D:", "->", "at"]);
    }
}
