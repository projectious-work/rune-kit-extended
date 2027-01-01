//! The page `circuits`: circuits and logic gates.

use std::ops::Range;

use rune_kit_extended::model::base::{Id, SourceHint, SourceMistake, SourceOption};
use rune_kit_extended::model::drawing::{Circuit, Logic, LogicKind, Norm};
use rune_kit_extended::view::graph::DrawingState;
use rune_kit_extended::view::patterns::SourceDraft;

use super::written::say;
use super::{Action, Goal, Sample, Shelf, Source};

/// A battery that feeds a light and a motor through a switch.
const LAMP: &str = r#"U1 battery 0, 0 -> 0, 5 value "9 V"
S1 switch 0, 0 -> 4, 0
R1 resistor 4, 0 -> 9, 0 value "330 Ω" current "I1"
C1 capacitor 9, 0 -> 9, 5 value "100 µF"
H1 led 14, 0 -> 14, 5 voltage "U2"
R2 resistor 14, 0 -> 19, 0 value "1 kΩ" adjustable
M1 motor 19, 0 -> 19, 5
ground ground at 9, 5

wire 9, 0 -> 14, 0
wire 0, 5 -> 19, 5
"#;

/// Two transistors that make a small signal larger.
const AMPLIFIER: &str = r#"in terminal at 0, 4 "Input"
C1 capacitor 0, 4 -> 4, 4 value "1 µF"
R1 resistor 4, 4 -> 4, 8 value "1 MΩ" flipped
supply-1 supply at 7, 0 "+10 V"
R2 resistor 7, 0 -> 7, 3 value "10 kΩ"
Q1 nmos at 7, 4
R3 resistor 7, 5 -> 7, 8 value "5 kΩ"
C2 capacitor 11, 5 -> 11, 8 value "10 µF"
supply-2 supply at 16, 0 "+10 V"
Q2 npn at 16, 3
R4 resistor 16, 4 -> 16, 8 value "9.3 kΩ"
out terminal at 20, 4 "Output" turned 180
ground-1 ground at 4, 8
ground-2 ground at 7, 8
ground-3 ground at 11, 8
ground-4 ground at 16, 8

wire 4, 4 -> 6, 4
wire 7, 5 -> 11, 5
wire 7, 3 -> 15, 3
wire 16, 0 -> 16, 2
wire 16, 4 -> 20, 4
"#;

const ADDER: &str = r#"A input 1
B input 1
C input 0

differ xor A, B
odd xor differ, C
one and differ, C
both and A, B
any or one, both

sum output odd "Sum"
carry output any "Carry"
"#;

const LATCH: &str = "R input 0
S input 1

upper nor R, lower
lower nor upper, S

Q output upper
not-Q output lower \"Q\u{305}\"
";

const FLIP_FLOP: &str = "D input 1
Enable input 1

set and D, Enable
turned not D
reset and turned, Enable
store block \"Store\" S: set, >C: Enable, R: reset -> Q, Q\u{305}

Q output store
not-Q output store:Q\u{305} \"Q\u{305}\"
";

/// The most buttons for inputs; a text can have more of them.
const MOST_INPUTS: usize = 8;
/// What the identity of a button for an input begins with.
const SET: &str = "set/";
/// The answer to a button while the drawing does not show the text.
const WRONG: &str = "Correct the text first";

/// What a sample shows.
enum Shown {
    Circuit(Circuit),
    Logic(Logic),
}

impl Shown {
    fn norm(&self) -> Norm {
        match self {
            Shown::Circuit(circuit) => circuit.current_norm(),
            Shown::Logic(logic) => logic.current_norm(),
        }
    }

    /// Reads a text of the same kind.
    fn read(&self, text: &str) -> Result<Shown, SourceMistake> {
        let read = match self {
            Shown::Circuit(_) => Circuit::parse(text).map(Shown::Circuit),
            Shown::Logic(old) => Logic::parse(text).map(|new| Shown::Logic(followed(old, new))),
        };
        read.map_err(|error| error.mistake(&say))
    }
}

struct Circuits {
    samples: Vec<Sample>,
    /// Beside each sample its text and what is drawn there.
    drafts: Vec<SourceDraft>,
    shown: Vec<Shown>,
}

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    let mut flip_flop = Logic::parse(FLIP_FLOP).ok()?;
    store(&mut flip_flop);
    let circuit = |text| Circuit::parse(text).ok().map(Shown::Circuit);
    let logic = |text| Logic::parse(text).ok().map(Shown::Logic);
    let all = [
        ("Lamp", "circuit-lamp", LAMP, circuit(LAMP)?),
        (
            "Amplifier",
            "circuit-amplifier",
            AMPLIFIER,
            circuit(AMPLIFIER)?,
        ),
        ("Adder", "logic-adder", ADDER, logic(ADDER)?),
        ("Latch", "logic-latch", LATCH, logic(LATCH)?),
        (
            "Flip-flop",
            "logic-flip-flop",
            FLIP_FLOP,
            Shown::Logic(flip_flop),
        ),
    ];
    let mut page = Circuits {
        samples: Vec::new(),
        drafts: Vec::new(),
        shown: Vec::new(),
    };
    for (name, key, text, shown) in all {
        let state = match &shown {
            Shown::Circuit(circuit) => DrawingState::new(key, circuit.clone()),
            Shown::Logic(logic) => DrawingState::new(key, logic.clone()),
        };
        page.samples.push(Sample::new(name, state));
        page.drafts.push(SourceDraft::new(text).with_help());
        page.shown.push(shown);
    }
    Some(Box::new(page))
}

/// The new diagram with what the old one remembers: a latch keeps its value while only inputs
/// change, and so does the block of the flip-flop, unless the text gives it a value.
fn followed(old: &Logic, mut new: Logic) -> Logic {
    let mut same = old.clone();
    same.set_norm(new.current_norm());
    for part in new.parts() {
        if part.kind() == LogicKind::Input && same.value(part.id()) != new.value(part.id()) {
            same.toggle(part.id());
        }
        same.set_place(part.id(), part.place());
    }
    let mut blocks = new.parts().iter().filter(|p| p.kind() == LogicKind::Block);
    let told = blocks.any(|part| new.value(part.id()).is_some());
    if !told && without_blocks(&same) == new.write() {
        new = same;
    }
    store(&mut new);
    new
}

/// The text of a diagram whose blocks hold nothing.
fn without_blocks(logic: &Logic) -> String {
    let mut bare = logic.clone();
    for part in logic.parts() {
        if part.kind() == LogicKind::Block {
            bare.set(part.id(), &vec![None; part.output_names().len()]);
        }
    }
    bare.write()
}

/// What the block of the flip-flop does: the host knows it, not the library.
fn store(logic: &mut Logic) {
    let id = Id::new("store");
    if logic.part(&id).is_none() {
        return;
    }
    let on = |id: &str| logic.value(&Id::new(id)) == Some(true);
    let next = match (on("Enable"), on("set"), on("reset")) {
        (true, true, _) => true,
        (true, _, true) => false,
        _ => return,
    };
    logic.set(&id, &[Some(next), Some(!next)]);
}

/// The outputs of a logic diagram with their values.
fn told(logic: &Logic) -> String {
    let outputs = logic
        .parts()
        .iter()
        .filter(|part| part.kind() == LogicKind::Output);
    let told = outputs.map(|part| {
        let name = match part.name().strip_suffix('\u{305}') {
            Some(name) => format!("not {name}"),
            None => part.name().to_owned(),
        };
        let value = match logic.value(part.id()) {
            Some(value) => u8::from(value).to_string(),
            None => "not known".into(),
        };
        format!("{name} {value}")
    });
    told.collect::<Vec<_>>().join(", ")
}

impl Circuits {
    fn draw(&mut self, at: usize) {
        let state = &mut self.samples[at].state;
        match &self.shown[at] {
            Shown::Circuit(circuit) => state.set_picture(circuit.clone()),
            Shown::Logic(logic) => state.set_picture(logic.clone()),
        }
    }

    /// Changes the text as one step of undo and draws it.
    fn write(&mut self, at: usize, change: Option<(Range<usize>, String)>) -> Option<()> {
        let (range, by) = change?;
        self.drafts[at].replace(range, &by).then_some(())?;
        self.typed(at).map(|_| ())
    }

    fn toggle(&mut self, at: usize, input: &str) -> Option<String> {
        let id = Id::new(input);
        let Shown::Logic(logic) = self.shown.get(at)? else {
            return None;
        };
        if logic.part(&id)?.kind() != LogicKind::Input {
            return None;
        }
        if self.drafts[at].mistake().is_some() {
            return Some(WRONG.into());
        }
        let on = logic.value(&id) == Some(true);
        let change = Logic::with_value(self.drafts[at].text(), &id, !on);
        self.write(at, change)?;
        match &self.shown[at] {
            Shown::Logic(logic) => Some(told(logic)),
            Shown::Circuit(_) => None,
        }
    }
}

impl Shelf for Circuits {
    fn samples(&self) -> &[Sample] {
        &self.samples
    }

    fn samples_mut(&mut self) -> &mut [Sample] {
        &mut self.samples
    }

    fn actions(&self, shown: usize) -> Vec<Action> {
        let shown = &self.shown[shown];
        let mut actions = Vec::new();
        if let Shown::Logic(logic) = shown {
            let inputs = logic
                .parts()
                .iter()
                .filter(|part| part.kind() == LogicKind::Input);
            actions.extend(inputs.take(MOST_INPUTS).map(|part| {
                let on = logic.value(part.id()) == Some(true);
                Action {
                    id: format!("{SET}{}", part.id().as_str()),
                    label: format!("{} to {}", part.name(), u8::from(!on)),
                    enabled: true,
                }
            }));
        }
        let label = match shown.norm() {
            Norm::Iec => "Symbols of the US",
            Norm::Us => "Symbols of the IEC",
        };
        actions.push(Action {
            id: "norm".into(),
            label: label.into(),
            enabled: true,
        });
        actions
    }

    fn act(&mut self, shown: usize, id: &str) -> Option<String> {
        if let Some(input) = id.strip_prefix(SET) {
            return self.toggle(shown, input);
        }
        if self.drafts[shown].mistake().is_some() {
            return Some(WRONG.into());
        }
        let (norm, told) = match self.shown[shown].norm() {
            Norm::Iec => (Norm::Us, "Shown as usual in the United States"),
            Norm::Us => (Norm::Iec, "Shown after IEC 60617"),
        };
        let text = self.drafts[shown].text();
        let change = match &self.shown[shown] {
            Shown::Circuit(_) => Circuit::with_symbols(text, norm),
            Shown::Logic(_) => Logic::with_symbols(text, norm),
        };
        self.write(shown, change)?;
        Some(told.into())
    }

    fn moved(&mut self, shown: usize, part: &Id, to: Goal<'_>) -> bool {
        let Goal::By(by) = to else { return false };
        let text = self.drafts[shown].text();
        let change = match &self.shown[shown] {
            Shown::Circuit(_) => Circuit::moved(text, part, by),
            Shown::Logic(_) => Logic::moved(text, part, by),
        };
        change.is_some_and(|(range, by)| self.drafts[shown].replace(range, &by))
    }

    fn activated(&mut self, shown: usize, part: &str) -> Option<String> {
        self.toggle(shown, part)
    }

    fn source(&self, shown: usize) -> Option<Source<'_>> {
        type Help = (
            &'static str,
            fn(&str, usize) -> Vec<SourceOption>,
            Vec<SourceHint>,
        );
        let (label, suggest, guide): Help = match &self.shown[shown] {
            Shown::Circuit(_) => (
                "Parts and wires",
                |text, caret| Circuit::suggest(text, caret, &say),
                Circuit::hints(&say),
            ),
            Shown::Logic(_) => (
                "Inputs, gates and outputs",
                |text, caret| Logic::suggest(text, caret, &say),
                Logic::hints(&say),
            ),
        };
        Some(Source {
            label,
            draft: &self.drafts[shown],
            suggest,
            guide,
        })
    }

    fn source_mut(&mut self, shown: usize) -> Option<&mut SourceDraft> {
        self.drafts.get_mut(shown)
    }

    fn typed(&mut self, shown: usize) -> Option<String> {
        let read = self.shown[shown].read(self.drafts[shown].text());
        let (new, mistake) = match read {
            Ok(new) => (Some(new), None),
            Err(mistake) => (None, Some(mistake)),
        };
        self.drafts[shown].set_mistake(mistake);
        self.shown[shown] = new?;
        self.draw(shown);
        Some("Drawn from the text".into())
    }
}
