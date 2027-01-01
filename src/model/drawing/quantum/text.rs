//! A quantum circuit as text: one line for each wire, step, frame and bracket (`figure-texts`).

use super::{
    Act, Carries, MOST_QUANTUM_FRAMES, MOST_QUANTUM_STEPS, MOST_QUANTUM_WIRES, QuantumBracket,
    QuantumCircuit, QuantumFrame, QuantumStep, QuantumWire,
};
use crate::model::base::{Id, ModelError, SourceHint, SourceOption};
use crate::model::drawing::notation::{NotationError, quotes, written};
use crate::model::drawing::phrase::{
    AGAIN, Extra, Form, Read, Say, Slot, Speech, Start, TONES, Value, add_text, add_words,
    first_wrong, listed, names, text, tone, written_tone,
};

/// The groups of names.
const WIRE: u8 = 1;
const STEP: u8 = 2;
const GAP: u8 = 4;

const WIRES: &str = "There are too many wires.";
const STEPS: &str = "There are too many steps.";
const LINKS: &str = "The steps reach over too many wires.";
const TWO: &str = "Two different wires change places.";
const SAME: &str = "This step names a wire twice.";
const BITS: &str = "The result goes to a wire that carries bits.";
const NOTHING: &str = "A wire carries nothing at this step. It needs a state from prepare first.";
const FRAMES: &str = "There are too many frames or brackets.";
const FRAME: &str =
    "A frame goes from a step to a later one, holds a step on a wire and shares none.";

const WIRE_EXTRAS: &[Extra] = &[
    Extra::new("end", "the text behind its end").with(&[Slot::Text]),
    Extra::new("many", "stands for so many wires").with(&[Slot::Text]),
    Extra::new("later", "begins only where a state is prepared"),
];
const NOTE: &[Extra] = &[Extra::new("note", "a small text above it").with(&[Slot::Text])];
const CONTROLS: &[Extra] = &[
    Extra::new("if", "only where these wires are 1")
        .with(&[Slot::Names(WIRE)])
        .one_of(AGAIN),
    Extra::new("if-not", "only where these wires are 0")
        .with(&[Slot::Names(WIRE)])
        .one_of(AGAIN),
];
const PORTS: &[Extra] =
    &[Extra::new("ports", "what goes in and comes out beside each wire").with(&[Slot::Ports])];
const INTO: &[Extra] =
    &[Extra::new("into", "the wire with bits that gets the result").with(&[Slot::Name(WIRE)])];

const NAME: &str = "the name that it shows";
const ON: Slot = Slot::Word(
    "on",
    "the wires that it acts on",
    "Write on and its wires, such as: on q1",
);

const fn step(word: &'static str, means: &'static str) -> Form {
    Form::new(word, means, Start::New(STEP))
}

static FORMS: [Form; 14] = [
    Form::new("qubit", "a wire for a qubit", Start::New(WIRE))
        .label("the name or state before it")
        .can(&[WIRE_EXTRAS]),
    Form::new("bit", "a wire for a classical bit", Start::New(WIRE))
        .label("the name or state before it")
        .can(&[WIRE_EXTRAS]),
    Form::new("wires-left-out", "dots in place of wires", Start::New(GAP))
        .label("the name or state before it")
        .can(&[WIRE_EXTRAS]),
    step("gate", "a box with a name on its wires")
        .with(&[ON, Slot::Names(WIRE)])
        .label(NAME)
        .can(&[CONTROLS, NOTE, TONES, PORTS]),
    step("not", "a plus in a circle; with if it is the CNOT")
        .with(&[ON, Slot::Names(WIRE)])
        .can(&[CONTROLS, NOTE, TONES]),
    step(
        "phase",
        "a dot with its angle; with if it is the controlled Z",
    )
    .with(&[ON, Slot::Name(WIRE)])
    .label("the angle")
    .can(&[CONTROLS, NOTE, TONES]),
    step("swap", "two wires change places")
        .with(&[ON, Slot::Names(WIRE)])
        .can(&[CONTROLS, NOTE, TONES]),
    step("measure", "a measurement; its wires carry bits then")
        .with(&[ON, Slot::Names(WIRE)])
        .can(&[CONTROLS, INTO, NOTE, TONES]),
    step("prepare", "a state that a wire has from here on")
        .with(&[ON, Slot::Name(WIRE)])
        .label("the state")
        .can(&[NOTE, TONES]),
    step("discard", "a wire ends here")
        .with(&[ON, Slot::Name(WIRE)])
        .can(&[NOTE, TONES]),
    step("slice", "a dashed line across all wires")
        .label("the name above it")
        .can(&[NOTE, TONES]),
    step("steps-left-out", "dots in place of steps").can(&[NOTE, TONES]),
    Form::new("frame", "a frame from one step to another", Start::New(8))
        .with(&[
            Slot::Word(
                "from",
                "its first step",
                "Write from and to, such as: from h1 to m1",
            ),
            Slot::Name(STEP),
            Slot::Word(
                "to",
                "its last step",
                "Write from and to, such as: from h1 to m1",
            ),
            Slot::Name(STEP),
        ])
        .label(NAME)
        .can(&[TONES]),
    Form::new("bracket", "a bracket beside wires", Start::Word)
        .with(&[
            Slot::Choice(&[
                ("before", "where the wires begin"),
                ("after", "where the wires end"),
            ]),
            Slot::Name(WIRE | GAP),
            Slot::Word(
                "to",
                "the last wire",
                "Write to and the last wire, such as: q1 to q3",
            ),
            Slot::Name(WIRE | GAP),
        ])
        .label(NAME),
];

pub(super) static SPEECH: Speech = Speech {
    forms: &FORMS,
    name: ("s", "a new wire or step"),
    empty: "Write a wire, such as: q1 qubit",
    kind: "Write what this is, such as: qubit, gate or measure",
    unknown: "There is no wire or step like this. Give it a line of its own.",
    joins: false,
};

/// The help: how it is written, and what it means.
pub(super) const HINTS: [(&str, &str); 14] = [
    (
        "q1 qubit \"$|0\\rangle$\"",
        "a wire for a qubit, with the state before it",
    ),
    ("c bit", "a wire for a classical bit"),
    (
        "H gate on q1",
        "a box with its name on a wire, or on several: on q1, q2",
    ),
    (
        "u gate \"$U_f$\" on q1, q2",
        "a box that shows another name",
    ),
    (
        "cx not on q2 if q1",
        "the CNOT: only where q1 is 1; if-not for 0",
    ),
    (
        "cz phase on q2 if q1",
        "the controlled Z; with an angle in quotes a phase",
    ),
    ("sw swap on q1, q2", "two wires change places"),
    (
        "m measure on q1",
        "a measurement; with into c the result goes to another wire",
    ),
    ("z prepare \"$|0\\rangle$\" on q1", "a state from here on"),
    ("d discard on q1", "a wire ends here"),
    ("part slice \"Part 1\"", "a dashed line across all wires"),
    (
        "bell frame \"Bell\" from H to cx color 1",
        "a frame around steps",
    ),
    (
        "bracket before q1 to q2 \"Pair\"",
        "a bracket beside wires; after stands at their ends",
    ),
    ("# note", "only for the reader"),
];

#[cfg(test)]
const SAID: [&str; 9] = [WIRES, STEPS, LINKS, TWO, SAME, BITS, NOTHING, FRAMES, FRAME];

impl QuantumCircuit {
    /// Reads a circuit from a text with one line for each wire, step, frame and bracket. The steps stand
    /// in the order in which they happen:
    ///
    /// ```
    /// # use rune_kit_extended::model::drawing::QuantumCircuit;
    /// let text = r#"
    /// q1 qubit "$|0\rangle$"
    /// q2 qubit "$|0\rangle$"
    ///
    /// H gate on q1
    /// cx not on q2 if q1
    /// "#;
    /// let circuit = QuantumCircuit::parse(text)?;
    /// assert_eq!(circuit.columns(), 2);
    /// # Ok::<(), rune_kit_extended::model::drawing::NotationError>(())
    /// ```
    ///
    /// Names with dollar signs are [formulas](QuantumCircuit::formulas).
    ///
    /// # Errors
    ///
    /// [`NotationError`] with the place and the reason.
    pub fn parse(text: &str) -> Result<QuantumCircuit, NotationError> {
        let lines = SPEECH.read(text)?;
        let of = |groups: u8| {
            let own = move |line: &&Read| match line.form.start {
                Start::New(group) => group & groups != 0,
                _ => groups == 0,
            };
            lines.iter().filter(own).collect::<Vec<_>>()
        };
        let (wires, steps, frames, brackets) = (of(WIRE | GAP), of(STEP), of(8), of(0));
        let most = |lines: &[&Read], most: usize, words| match lines.get(most) {
            Some(line) => Err(line.wrong(words)),
            None => Ok(()),
        };
        most(&wires, MOST_QUANTUM_WIRES, WIRES)?;
        most(&steps, MOST_QUANTUM_STEPS, STEPS)?;
        most(&frames, MOST_QUANTUM_FRAMES, FRAMES)?;
        most(&brackets, MOST_QUANTUM_FRAMES, FRAMES)?;
        let all: Vec<_> = wires.iter().map(|line| wire(line)).collect();
        let done = steps.iter().map(|line| step_of(line));
        let done = done.collect::<Result<Vec<_>, _>>()?;
        let circuit = |count: usize| QuantumCircuit::new(all.clone(), done[..count].to_vec());
        let own = circuit(done.len()).map_err(|_| {
            // The first step with which it cannot be drawn is the wrong one.
            let at = first_wrong(done.len(), |count| circuit(count).is_ok());
            let words = match (circuit(at + 1), done.get(at)) {
                (Err(ModelError::LimitExceeded { .. }), _) => LINKS,
                (_, Some(step)) if step.into.is_some() && lacks_bits(&circuit(at), step) => BITS,
                _ => NOTHING,
            };
            steps
                .get(at)
                .map_or_else(|| NotationError::new(0..0, words), |line| line.wrong(words))
        })?;
        let framed: Vec<_> = frames.iter().map(|line| frame(line)).collect();
        let own = match own.clone().framed(framed.clone()) {
            Ok(own) => own,
            Err(_) => {
                let works = |count: usize| own.clone().framed(framed[..count].to_vec()).is_ok();
                let line = frames.get(first_wrong(framed.len(), works));
                let at = line.map_or(0..0, |line| line.at.clone());
                return Err(NotationError::new(at, FRAME));
            }
        };
        let own = own.bracketed(brackets.iter().map(|line| bracket(line)).collect());
        // Names and limits are checked above.
        let own = own.map_err(|_| NotationError::new(0..0, "This cannot be drawn."))?;
        Ok(own.formulas())
    }

    /// The circuit as text, which [`QuantumCircuit::parse`] reads as the same one, with formulas.
    /// `parse` refuses the text of a circuit without a wire and a step, with an identity that is empty, or
    /// that is longer than
    /// [`MOST_NOTATION_BYTES`](crate::model::drawing::MOST_NOTATION_BYTES).
    pub fn write(&self) -> String {
        let mut out = String::new();
        let mut part = |lines: Vec<String>| {
            if !out.is_empty() && !lines.is_empty() {
                out.push('\n');
            }
            for line in lines {
                out.push_str(&line);
                out.push('\n');
            }
        };
        part(self.wires.iter().map(written_wire).collect());
        part(self.steps.iter().map(written_step).collect());
        let frames = self.frames.iter().map(|frame| {
            let id = frame.id.as_str();
            let [first, last] = [&frame.first, &frame.last].map(|id| written(id.as_str()));
            let name = named(&frame.name, id);
            let tone = written_tone(frame.tone);
            format!("{} frame{name} from {first} to {last}{tone}", SPEECH.id(id))
        });
        part(frames.collect());
        let brackets = self.brackets.iter().map(|(bracket, _)| {
            let side = if bracket.after { "after" } else { "before" };
            let [first, last] = [0, 1].map(|at| written(bracket.wires[at].as_str()));
            format!(
                "bracket {side} {first} to {last}{}",
                named(&bracket.name, "")
            )
        });
        part(brackets.collect());
        out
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

/// Whether the wire for the result of a step carries no bits behind the steps before it.
fn lacks_bits(before: &Result<QuantumCircuit, ModelError>, step: &QuantumStep) -> bool {
    let (Ok(before), Some(into)) = (before, &step.into) else {
        return false;
    };
    before.carries(into, usize::MAX) != Some(Carries::Bits)
}

fn wire(line: &Read) -> QuantumWire {
    let id = line.id.name.as_str();
    let name = line.label.as_deref();
    let mut wire = match line.form.word {
        "qubit" => QuantumWire::qubit(id, name.unwrap_or(id)),
        "bit" => QuantumWire::bit(id, name.unwrap_or(id)),
        _ => QuantumWire {
            name: name.unwrap_or_default().to_owned(),
            ..QuantumWire::omitted(id)
        },
    };
    text(line.extra("end")).clone_into(&mut wire.end);
    text(line.extra("many")).clone_into(&mut wire.many);
    if line.has("later") {
        wire = wire.later();
    }
    wire
}

fn step_of(line: &Read) -> Result<QuantumStep, NotationError> {
    let id = line.id.name.as_str();
    let on: Vec<Id> = names(&line.values).into_iter().map(Id::new).collect();
    let (act, usual) = match line.form.word {
        "gate" => (Act::Gate, id),
        "not" => (Act::Not, ""),
        "phase" => (Act::Phase, ""),
        "swap" if on.len() != 2 => return Err(line.wrong(TWO)),
        "swap" => (Act::Swap, ""),
        "measure" => (Act::Measure, ""),
        "prepare" => (Act::Prepare, ""),
        "discard" => (Act::Discard, ""),
        "slice" => (Act::Slice, ""),
        _ => (Act::Omitted, ""),
    };
    let name = line.label.as_deref().unwrap_or(usual);
    let mut step = QuantumStep::new(id, act, name, on).tone(tone(line));
    text(line.extra("note")).clone_into(&mut step.note);
    for (word, values) in line.extras() {
        if let Some(one) = [("if", true), ("if-not", false)]
            .iter()
            .find(|(w, _)| *w == word)
        {
            let wires = names(values).into_iter();
            step.controls
                .extend(wires.map(|wire| (Id::new(wire), one.1)));
        }
    }
    step.into = names(line.extra("into")).first().copied().map(Id::new);
    if let [Value::Texts(inputs), Value::Texts(outputs)] = line.extra("ports") {
        step = step.ports(inputs, outputs);
    }
    let controls = step.controls.iter().map(|(id, _)| id);
    let mut all: Vec<_> = step.on.iter().chain(controls).chain(&step.into).collect();
    all.sort_unstable();
    if all.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(line.wrong(SAME));
    }
    Ok(step)
}

fn frame(line: &Read) -> QuantumFrame {
    let id = line.id.name.as_str();
    let ends = names(&line.values);
    let [first, last] = [0, 1].map(|at| ends.get(at).copied().unwrap_or_default());
    QuantumFrame::new(id, line.label.as_deref().unwrap_or(id), first, last).tone(tone(line))
}

fn bracket(line: &Read) -> QuantumBracket {
    let ends = names(&line.values);
    let [first, last] = [0, 1].map(|at| ends.get(at).copied().unwrap_or_default());
    let name = line.label.as_deref().unwrap_or_default();
    match line.values.first() {
        Some(Value::Chosen(1)) => QuantumBracket::after(name, first, last),
        _ => QuantumBracket::before(name, first, last),
    }
}

/// A name in quotes, if it is not the usual one.
fn named(name: &str, usual: &str) -> String {
    let own = (name != usual).then(|| format!(" {}", quotes(name)));
    own.unwrap_or_default()
}

fn written_wire(wire: &QuantumWire) -> String {
    let id = wire.id.as_str();
    let (word, usual) = match wire.start {
        _ if wire.omitted => ("wires-left-out", ""),
        Carries::Bits => ("bit", id),
        _ => ("qubit", id),
    };
    let mut out = format!("{} {word}{}", SPEECH.id(id), named(&wire.name, usual));
    add_text(&mut out, "end", &wire.end);
    add_text(&mut out, "many", &wire.many);
    let later = !wire.omitted && wire.start == Carries::Nothing;
    add_words(&mut out, &[("later", later)]);
    out
}

fn written_step(step: &QuantumStep) -> String {
    let id = step.id.as_str();
    let word = match step.act {
        Act::Gate => "gate",
        Act::Not => "not",
        Act::Phase => "phase",
        Act::Swap => "swap",
        Act::Measure => "measure",
        Act::Prepare => "prepare",
        Act::Discard => "discard",
        Act::Slice => "slice",
        Act::Omitted => "steps-left-out",
    };
    let usual = if step.act == Act::Gate { id } else { "" };
    let mut out = format!("{} {word}{}", SPEECH.id(id), named(&step.name, usual));
    if !step.on.is_empty() {
        out.push_str(&format!(" on {}", listed(step.on.iter().map(Id::as_str))));
    }
    for same in step.controls.chunk_by(|a, b| a.1 == b.1) {
        let word = if same[0].1 { "if" } else { "if-not" };
        let wires = listed(same.iter().map(|(wire, _)| wire.as_str()));
        out.push_str(&format!(" {word} {wires}"));
    }
    if let Some(into) = &step.into {
        out.push_str(&format!(" into {}", written(into.as_str())));
    }
    add_text(&mut out, "note", &step.note);
    out.push_str(&written_tone(step.tone));
    if !step.inputs.is_empty() || !step.outputs.is_empty() {
        let [inputs, outputs] =
            [&step.inputs, &step.outputs].map(|texts| listed(texts.iter().map(String::as_str)));
        out.push_str(&format!(" ports {inputs} -> {outputs}"));
    }
    out
}

#[cfg(test)]
impl QuantumCircuit {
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
q1 qubit "$|0\rangle$" end "$|1\rangle$"
more wires-left-out
q2 qubit "" many "$n$"
s qubit later
c bit

H gate on q1
u gate "$U_f$" on q1, q2 note "box" color 1 ports "$x$", "" -> "$x$", y
cx not on q2 if q1
cz phase "$\pi$" on q2 if q1 if-not c bad
cc not on q1 if-not q2 if c
sw swap on q1, q2
cut slice "Part"
z prepare "$|0\rangle$" on s
m measure on q1 into c
m2 measure on q2, s
rest steps-left-out
gone discard on q1

bell frame "Bell" from H to cx good
later frame from sw to m

bracket before q1 to q2 "Pair"
bracket after q2 to more
"#;

    #[test]
    fn a_circuit_is_read_as_it_is_written() {
        Tried {
            speech: &SPEECH,
            hints: &HINTS,
            parse: QuantumCircuit::parse,
            write: QuantumCircuit::write,
            text: TEXT,
        }
        .holds();
        let circuit = QuantumCircuit::parse(TEXT).unwrap();
        assert_eq!(circuit.steps()[0].name(), "H");
        assert_eq!(circuit.wires()[2].name(), "");
    }

    #[test]
    fn mistakes_say_where_they_are() {
        let start = "a qubit\nb qubit\nc bit\nd qubit later\ng gate on a\n";
        for (line, at, words) in [
            ("x swap on a", "x swap on a", TWO),
            ("x not on a if a", "x not on a if a", SAME),
            ("x gate on d", "x gate on d", NOTHING),
            ("x measure on a into b", "x measure on a into b", BITS),
            ("x gate on g", "g", SPEECH.unknown),
            ("x frame from y to g", "y", SPEECH.unknown),
            (
                "x frame from g to g\ny frame from g to g",
                "y frame from g to g",
                FRAME,
            ),
            (
                "y discard on a\nx gate on a\nz gate on b",
                "x gate on a",
                NOTHING,
            ),
        ] {
            let text = format!("{start}{line}");
            assert_eq!(
                wrong(QuantumCircuit::parse, &text),
                (at.into(), words),
                "{line}"
            );
        }
        let many = format!("{start}{}", "wire\n".repeat(2));
        assert_eq!(wrong(QuantumCircuit::parse, &many).0, "");
    }

    #[test]
    fn the_options_follow_the_line() {
        let ask = |marked: &str| offered(&SPEECH, marked);
        let start = "a qubit\nmore wires-left-out\nH gate on a\n";
        assert_eq!(ask(&format!("{start}x gate on ¦")), ["a"]);
        assert_eq!(ask(&format!("{start}x frame from ¦")), ["H"]);
        assert_eq!(ask(&format!("{start}bracket before ¦")), ["a", "more"]);
        assert_eq!(ask(&format!("{start}x me¦")), ["measure", "frame"]);
        assert_eq!(ask(&format!("{start}x gate ¦")), ["\"…\"", "on"]);
        let after = ask(&format!("{start}x not on a if a ¦"));
        assert!(
            after.starts_with(&[",".into(), "if".into(), "if-not".into()]),
            "{after:?}"
        );
    }
}
