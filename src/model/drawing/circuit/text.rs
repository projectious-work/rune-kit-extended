//! A circuit as text: one line for each part and each wire (`figure-texts`).

use std::ops::Range;

use super::{
    Circuit, CircuitPart, DeviceKind, GridPoint, MOST_CIRCUIT_PARTS, MOST_CIRCUIT_POINTS, PartKind,
    Stand, Turn,
};
use crate::model::base::{SourceHint, SourceOption};
use crate::model::drawing::norms::Norm;
use crate::model::drawing::norms::{SYMBOLS, norm, with_symbols, written_norm};
use crate::model::drawing::notation::{NotationError, quotes};
use crate::model::drawing::phrase::{
    Extra, Form, Read, Say, Scale, Slot, Speech, Start, TONES, Value, add_text, add_words, point,
    points, text, tone, written_tone,
};

const GRID: Scale = Scale {
    whole: true,
    least: -1_000.0,
    most: 1_000.0,
    mistake: "Write whole numbers from -1000 to 1000: steps to the right and steps down.",
};

const SHORT: &str = "The ends of a part stand at least two steps apart.";
const FAR: &str = "This part reaches farther than 1000 steps.";
const PARTS: &str = "There are too many parts.";
const POINTS: &str = "The wires have too many points.";

const BETWEEN: &[Extra] = &[
    Extra::new("value", "its value with the unit").with(&[Slot::Text]),
    Extra::new("current", "an arrow with the name of the current").with(&[Slot::Text]),
    Extra::new("voltage", "an arrow with the name of the voltage").with(&[Slot::Text]),
    Extra::new("adjustable", "with an arrow across it"),
    Extra::new("flipped", "mirrored"),
];
const AT: &[Extra] = &[
    Extra::new("turned", "turned clockwise, in degrees").with(&[Slot::Choice(&[
        ("90", "a quarter"),
        ("180", "half a turn"),
        ("270", "three quarters"),
    ])]),
    Extra::new("value", "its value with the unit").with(&[Slot::Text]),
    Extra::new("flipped", "mirrored"),
];
const NAME: &str = "the name that it shows";

const fn between(word: &'static str, means: &'static str) -> Form {
    Form::new(word, means, Start::New(1))
        .with(&[Slot::Way(&GRID, 2)])
        .label(NAME)
        .can(&[BETWEEN, TONES])
}

const fn device(word: &'static str, means: &'static str) -> Form {
    Form::new(word, means, Start::New(1))
        .with(&[
            Slot::Word(
                "at",
                "the point where it stands",
                "Write at and a point, such as: at 4, 0",
            ),
            Slot::Point(&GRID),
        ])
        .label(NAME)
        .can(&[AT, TONES])
}

/// The words of the kinds, those with two ends in the order of [`PartKind::ALL`] and then those at one
/// point in the order of [`DeviceKind::ALL`].
static FORMS: [Form; 34] = [
    between("resistor", "a resistor"),
    between("fuse", "a fuse"),
    between("capacitor", "a capacitor"),
    between("polarized-capacitor", "a capacitor with a positive end"),
    between("inductor", "a coil"),
    between("crystal", "a crystal"),
    between("diode", "a diode"),
    between("zener", "a Zener diode"),
    between("led", "a diode that gives light"),
    between("photodiode", "a diode that light changes"),
    between("voltage-source", "a source of voltage"),
    between("current-source", "a source of current"),
    between("ac-source", "a source of alternating voltage"),
    between("battery", "a battery"),
    between("lamp", "a lamp"),
    between("motor", "a motor"),
    between("generator", "a generator"),
    between("voltmeter", "a meter for voltage"),
    between("ammeter", "a meter for current"),
    between("ohmmeter", "a meter for resistance"),
    between("switch", "an open switch"),
    between("closed-switch", "a closed switch"),
    between("push-button", "a switch to press"),
    device("ground", "a connection to ground"),
    device("supply", "a connection to a supply"),
    device("terminal", "an open end of a wire"),
    device("npn", "an NPN transistor"),
    device("pnp", "a PNP transistor"),
    device("nmos", "a field-effect transistor with an n channel"),
    device("pmos", "a field-effect transistor with a p channel"),
    device("op-amp", "an operational amplifier"),
    device("transformer", "a transformer"),
    Form::new("wire", "a wire through points", Start::Word).with(&[Slot::Way(&GRID, usize::MAX)]),
    SYMBOLS,
];

pub(super) static SPEECH: Speech = Speech {
    forms: &FORMS,
    name: ("R", "a new part"),
    empty: "Write a part, such as: R1 resistor 0, 0 -> 4, 0",
    kind: "Write what this part is, such as: resistor",
    unknown: "There is no part with this name. Give it a line of its own.",
    joins: true,
};

/// The help: how it is written, and what it means.
pub(super) const HINTS: [(&str, &str); 9] = [
    (
        "R1 resistor 0, 0 -> 4, 0",
        "a part between two points: steps to the right, steps down",
    ),
    (
        "R1 resistor 0, 0 -> 4, 0 \"R₁\" value \"330 Ω\"",
        "with another name and its value",
    ),
    (
        "R1 resistor 0, 0 -> 4, 0 current \"I₁\"",
        "with an arrow for the current",
    ),
    ("Q1 npn at 4, 2", "a part at one point"),
    (
        "out terminal at 8, 2 \"Output\" turned 180",
        "turned clockwise by 90, 180 or 270 degrees",
    ),
    ("gnd ground at 4, 4", "a connection to ground"),
    (
        "wire 4, 0 -> 8, 0 -> 8, 2",
        "a wire through points; wires join where one ends",
    ),
    ("symbols us", "the symbols of the United States"),
    ("# note", "only for the reader"),
];

#[cfg(test)]
const SAID: [&str; 4] = [SHORT, FAR, PARTS, POINTS];

impl Circuit {
    /// Reads a circuit from a text with one line for each part and each wire:
    ///
    /// ```
    /// # use rune_kit_extended::model::drawing::Circuit;
    /// let text = r#"
    /// U1 battery 0, 0 -> 0, 4 value "9 V"
    /// H1 lamp 6, 0 -> 6, 4
    /// wire 0, 0 -> 6, 0
    /// wire 0, 4 -> 6, 4
    /// "#;
    /// let circuit = Circuit::parse(text)?;
    /// assert_eq!(circuit.parts().len(), 2);
    /// # Ok::<(), rune_kit_extended::model::drawing::NotationError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`NotationError`] with the place and the reason.
    pub fn parse(text: &str) -> Result<Circuit, NotationError> {
        let lines = SPEECH.read(text)?;
        let (mut parts, mut wires) = (Vec::new(), Vec::new());
        let mut count = 0;
        for line in &lines {
            match line.form.word {
                "symbols" => {}
                "wire" => {
                    let wire: Vec<_> = points(&line.values).map(grid).collect();
                    count += wire.len();
                    if count > MOST_CIRCUIT_POINTS {
                        return Err(line.wrong(POINTS));
                    }
                    wires.push(wire);
                }
                _ if parts.len() == MOST_CIRCUIT_PARTS => return Err(line.wrong(PARTS)),
                _ => parts.push(part(line)?),
            }
        }
        let circuit = Circuit::new(parts, wires);
        // Names, places and limits are checked above.
        let circuit = circuit.map_err(|_| NotationError::new(0..0, "This cannot be drawn."))?;
        Ok(circuit.norm(norm(&lines)?))
    }

    /// The circuit as text, which [`Circuit::parse`] reads as the same one. What a part at one point
    /// does not show, such as a current, is left out. `parse` refuses the text of a
    /// circuit without anything, with a part whose identity is empty, or that is longer than
    /// [`MOST_NOTATION_BYTES`](crate::model::drawing::MOST_NOTATION_BYTES).
    pub fn write(&self) -> String {
        let mut out = written_norm(self.norm);
        for part in &self.parts {
            out.push_str(&written(part));
        }
        for wire in &self.wires {
            let points: Vec<_> = wire.iter().map(|[x, y]| format!("{x}, {y}")).collect();
            out.push_str(&format!("wire {}\n", points.join(" -> ")));
        }
        out
    }

    /// The change of a text that uses these symbols: the bytes to replace, and by what. `None` if the
    /// text cannot be read.
    pub fn with_symbols(text: &str, norm: Norm) -> Option<(Range<usize>, String)> {
        with_symbols(&SPEECH, text, norm)
    }

    /// What can stand at the byte `caret` of the text of a circuit. `say` gives the details in the
    /// language of the user, such as
    /// [`DrawingMessages::say`](crate::view::messages::DrawingMessages::say).
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        SPEECH.suggest(text, caret, say)
    }

    /// How a circuit is written, for the help beside its text.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        SPEECH.hints(&HINTS, say)
    }
}

/// The scale lets only whole numbers through that fit.
fn grid(point: [f64; 2]) -> GridPoint {
    point.map(|v| v as i32)
}

/// Whether a part shows its identity as its name unless it says another one. Only connections do not.
fn is_named(shape: Stand) -> bool {
    !matches!(
        shape,
        Stand::At(
            DeviceKind::Ground | DeviceKind::Supply | DeviceKind::Terminal,
            ..
        )
    )
}

fn part(line: &Read) -> Result<CircuitPart, NotationError> {
    let word = line.form.word;
    let at = FORMS.iter().position(|form| form.word == word).unwrap_or(0);
    let id = line.id.name.as_str();
    let mut part = if let Some(kind) = PartKind::ALL.get(at) {
        let mut ends = points(&line.values).map(grid);
        let (from, to) = (
            ends.next().unwrap_or_default(),
            ends.next().unwrap_or_default(),
        );
        let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
        if dx * dx + dy * dy < 4 {
            return Err(line.wrong(SHORT));
        }
        CircuitPart::between(id, *kind, from, to)
    } else {
        let kind = DeviceKind::ALL.get(at - PartKind::ALL.len());
        let place = point(&line.values).map(grid).unwrap_or_default();
        let turn = match line.extra("turned") {
            [Value::Chosen(0)] => Turn::Quarter,
            [Value::Chosen(1)] => Turn::Half,
            [Value::Chosen(_)] => Turn::ThreeQuarters,
            _ => Turn::None,
        };
        CircuitPart::at(id, kind.copied().unwrap_or(DeviceKind::Terminal), place).turned(turn)
    };
    part.name = match &line.label {
        Some(name) => name.clone(),
        None if is_named(part.shape) => id.to_owned(),
        None => String::new(),
    };
    text(line.extra("value")).clone_into(&mut part.value);
    text(line.extra("current")).clone_into(&mut part.current);
    text(line.extra("voltage")).clone_into(&mut part.voltage);
    part.adjustable = line.has("adjustable");
    part.flipped = line.has("flipped");
    part.tone = tone(line);
    let far = |v: &i32| f64::from(v.abs()) > GRID.most;
    if part.terminals().iter().flatten().any(far) {
        return Err(line.wrong(FAR));
    }
    Ok(part)
}

fn written(part: &CircuitPart) -> String {
    let id = part.id.as_str();
    let word = |at: Option<usize>| at.and_then(|at| FORMS.get(at)).map_or("", |f| f.word);
    let mut out = SPEECH.id(id);
    match part.shape {
        Stand::Between(kind, [ax, ay], [bx, by]) => {
            let word = word(PartKind::ALL.iter().position(|k| *k == kind));
            out.push_str(&format!(" {word} {ax}, {ay} -> {bx}, {by}"));
        }
        Stand::At(kind, [x, y], _) => {
            let at = DeviceKind::ALL.iter().position(|k| *k == kind);
            let word = word(at.map(|at| at + PartKind::ALL.len()));
            out.push_str(&format!(" {word} at {x}, {y}"));
        }
    }
    let usual = if is_named(part.shape) { id } else { "" };
    if part.name != usual {
        out.push_str(&format!(" {}", quotes(&part.name)));
    }
    add_text(&mut out, "value", &part.value);
    match part.shape {
        Stand::Between(..) => {
            add_text(&mut out, "current", &part.current);
            add_text(&mut out, "voltage", &part.voltage);
            add_words(&mut out, &[("adjustable", part.adjustable)]);
        }
        Stand::At(_, _, Turn::None) => {}
        Stand::At(_, _, turn) => out.push_str(&format!(" turned {}", 90 * turn as u32)),
    }
    add_words(&mut out, &[("flipped", part.flipped)]);
    out.push_str(&written_tone(part.tone));
    out.push('\n');
    out
}

#[cfg(test)]
impl Circuit {
    /// Every text of the notation that a user can see, for a test of the translations.
    pub(crate) fn said() -> Vec<&'static str> {
        let mut all = SPEECH.said();
        all.extend(SAID);
        all.extend(HINTS.map(|(_, means)| means));
        all.extend(crate::model::drawing::norms::SAID);
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::drawing::phrase::tests::{Tried, offered, wrong};

    const TEXT: &str = r#"symbols us # first
U1 battery 0, 0 -> 0, 5 value "9 V"
S1 switch 0, 0 -> 4, 0 flipped bad
R1 "R₁" resistor-like-name 4, 0
"#;

    const GOOD: &str = r#"symbols us # first
U1 battery 0, 0 -> 0, 5 value "9 V"
S1 switch 0, 0 -> 4, 0 flipped bad
R1 resistor "R₁" 4, 0 -> 9, 0 value 330 current I1 adjustable color 2
M motor 9, 0 -> 9, 5 "" voltage "U2" mixed 1, 40
Q1 npn at 12, 4 turned 270 flipped
"wire" terminal at -3, 4 "In put"
gnd ground at 9, 5
wire 9, 0 -> 14, 0 -> 14, 3
wire 0, 5 -> 9, 5
"#;

    #[test]
    fn a_circuit_is_read_as_it_is_written() {
        Tried {
            speech: &SPEECH,
            hints: &HINTS,
            parse: Circuit::parse,
            write: Circuit::write,
            text: GOOD,
        }
        .holds();
        for kind in PartKind::ALL {
            let part = CircuitPart::between("a b", kind, [0, 0], [0, -2]);
            let circuit = Circuit::new(vec![part], Vec::new()).unwrap();
            assert_eq!(Circuit::parse(&circuit.write()).unwrap(), circuit);
        }
        for kind in DeviceKind::ALL {
            let part = CircuitPart::at("wire", kind, [3, 3])
                .turned(Turn::Half)
                .flipped();
            let circuit = Circuit::new(vec![part], Vec::new()).unwrap();
            assert_eq!(Circuit::parse(&circuit.write()).unwrap(), circuit);
        }
    }

    #[test]
    fn a_part_shows_its_name_and_a_connection_does_not() {
        let circuit = Circuit::parse(GOOD).unwrap();
        let names: Vec<_> = circuit.parts().iter().map(CircuitPart::name).collect();
        assert_eq!(names, ["U1", "S1", "R₁", "", "Q1", "In put", ""]);
    }

    #[test]
    fn mistakes_say_where_they_are() {
        for (text, at, words) in [
            ("", "", SPEECH.empty),
            (TEXT, "\"R₁\"", SPEECH.kind),
            ("R1", "", SPEECH.kind),
            (
                "R1 resistor 0, 0 -> 1, 0",
                "R1 resistor 0, 0 -> 1, 0",
                SHORT,
            ),
            ("R1 resistor 0, 0.5 -> 4, 0", "0.5", GRID.mistake),
            ("R1 resistor 0, 0 -> 4, 1001", "1001", GRID.mistake),
            ("Q1 op-amp at 999, 0", "Q1 op-amp at 999, 0", FAR),
            (
                "symbols us\nsymbols us",
                "symbols us",
                crate::model::drawing::norms::SAID[0],
            ),
        ] {
            assert_eq!(wrong(Circuit::parse, text), (at.into(), words), "{text}");
        }
        for (text, at) in [
            ("R1 resistor 0, 0 -> 4, 0 -> 8, 0", "->"),
            ("R1 resistor 0, 0 4, 0", "4"),
            ("R1 resistor 0, 0 -> 4, 0 value 1 value 2", "value"),
            ("R1 resistor 0, 0 -> 4, 0 good bad", "bad"),
            ("R1 fuse 0, 0 -> 4, 0\nR1 fuse 0, 0 -> 4, 0", "R1"),
            ("Q1 npn at 4, 4 turned 45", "45"),
            ("wire 0, 0", ""),
        ] {
            assert_eq!(wrong(Circuit::parse, text).0, at, "{text}");
        }
    }

    #[test]
    fn the_symbols_change_in_the_text() {
        let us = Circuit::parse(GOOD).unwrap();
        let (range, by) = Circuit::with_symbols(GOOD, Norm::Iec).unwrap();
        let mut text = GOOD.to_owned();
        text.replace_range(range, &by);
        assert!(text.starts_with("symbols iec # first\n"));
        assert_eq!(Circuit::parse(&text).unwrap(), us.norm(Norm::Iec));
        let first = Circuit::with_symbols("a lamp 0, 0 -> 4, 0", Norm::Us);
        assert_eq!(first, Some((0..0, "symbols us\n".into())));
        assert_eq!(Circuit::with_symbols("a", Norm::Us), None);
    }

    #[test]
    fn the_options_follow_the_line() {
        let ask = |marked: &str| offered(&SPEECH, marked);
        assert_eq!(ask("R1 lamp 0, 0 -> 4, 0\n¦"), ["R2", "wire", "symbols"]);
        assert_eq!(ask("a volt¦"), ["voltage-source", "voltmeter"]);
        assert_eq!(ask("a lamp 0, 0 ¦"), ["->"]);
        // Where other parts end, lines join.
        assert_eq!(ask("a lamp 0, 0 -> 4, 0\nwire ¦"), ["0, 0", "4, 0"]);
        assert_eq!(ask("a lamp 0, 0 -> 4, 0\nwire 4¦"), ["4, 0", ","]);
        // No point where the part has no room.
        let start = "a lamp 0, 0 -> 4, 0\nb lamp 4, 1 -> ";
        assert_eq!(ask(&format!("{start}¦")), ["0, 0"]);
        assert_eq!(ask("b lamp 0, 0 -> ¦"), ["4, 0"]);
        assert_eq!(ask("b lamp 4, 0 -> 4, ¦"), ["4"]);
        assert_eq!(ask("b lamp 4, 0 -> 0, ¦"), ["0"]);
        assert_eq!(ask("a lamp 0, 0 -> 4, 0\nwire 4, 1 -> ¦"), ["0, 0", "4, 0"]);
        assert_eq!(ask("Q1 npn at 0, 0 turned ¦"), ["90", "180", "270"]);
        assert!(ask("a lamp 0, 0 -> 4, 0 \"¦").is_empty());
        let after = ask("a lamp 0, 0 -> 4, 0 good ¦");
        assert!(
            after.contains(&"value".into()) && !after.contains(&"bad".into()),
            "{after:?}"
        );
    }
}
