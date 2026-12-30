//! The page `circuits`: circuits, logic gates and block diagrams.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::drawing::{
    Circuit, CircuitPart, DeviceKind, GateKind, GridPoint, Logic, LogicKind, LogicPart, Norm,
    PartKind, Signal, Turn,
};
use rune_kit_extended::view::graph::DrawingState;

use super::{Action, Sample, Shelf};

/// What can be changed in a sample.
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

    fn sample(&self, name: &'static str, key: &str) -> Sample {
        let state = match self {
            Shown::Circuit(circuit) => DrawingState::new(key, circuit.clone()),
            Shown::Logic(logic) => DrawingState::new(key, logic.clone()),
        };
        Sample::new(name, state)
    }
}

struct Circuits {
    samples: Vec<Sample>,
    /// Beside the first samples, what is drawn there. Those after them only show something.
    shown: Vec<Shown>,
}

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    let mut store_values = flip_flop()?;
    store(&mut store_values);
    let shown = vec![
        Shown::Circuit(lamp()?),
        Shown::Circuit(amplifier()?),
        Shown::Logic(adder()?),
        Shown::Logic(latch()?),
        Shown::Logic(store_values),
    ];
    let names = [
        ("Lamp", "circuit-lamp"),
        ("Amplifier", "circuit-amplifier"),
        ("Adder", "logic-adder"),
        ("Latch", "logic-latch"),
        ("Flip-flop", "logic-flip-flop"),
    ];
    let samples = names.iter().zip(&shown);
    let samples = samples.map(|((name, key), shown)| shown.sample(name, key));
    Some(Box::new(Circuits {
        samples: samples.collect(),
        shown,
    }))
}

fn part(id: &str, kind: PartKind, from: GridPoint, to: GridPoint) -> CircuitPart {
    CircuitPart::between(id, kind, from, to).named(id.to_uppercase())
}

fn ground(id: &str, at: GridPoint) -> CircuitPart {
    CircuitPart::at(id, DeviceKind::Ground, at)
}

/// A battery that feeds a light and a motor through a switch.
fn lamp() -> Option<Circuit> {
    let parts = vec![
        part("u1", PartKind::Battery, [0, 0], [0, 5]).value("9 V"),
        part("s1", PartKind::OpenSwitch, [0, 0], [4, 0]),
        part("r1", PartKind::Resistor, [4, 0], [9, 0])
            .value("330 Ω")
            .current("I1"),
        part("c1", PartKind::Capacitor, [9, 0], [9, 5]).value("100 µF"),
        part("h1", PartKind::Led, [14, 0], [14, 5]).voltage("U2"),
        part("r2", PartKind::Resistor, [14, 0], [19, 0])
            .value("1 kΩ")
            .adjustable(),
        part("m1", PartKind::Motor, [19, 0], [19, 5]),
        ground("ground", [9, 5]),
    ];
    Circuit::new(parts, vec![vec![[9, 0], [14, 0]], vec![[0, 5], [19, 5]]]).ok()
}

/// Two transistors that make a small signal larger.
fn amplifier() -> Option<Circuit> {
    let resistor = |id, from, to, value: &str| part(id, PartKind::Resistor, from, to).value(value);
    let supply = |id, at| CircuitPart::at(id, DeviceKind::Supply, at).named("+10 V");
    let parts = vec![
        CircuitPart::at("in", DeviceKind::Terminal, [0, 4]).named("Input"),
        part("c1", PartKind::Capacitor, [0, 4], [4, 4]).value("1 µF"),
        resistor("r1", [4, 4], [4, 8], "1 MΩ").flipped(),
        supply("supply-1", [7, 0]),
        resistor("r2", [7, 0], [7, 3], "10 kΩ"),
        CircuitPart::at("q1", DeviceKind::Nmos, [7, 4]).named("Q1"),
        resistor("r3", [7, 5], [7, 8], "5 kΩ"),
        part("c2", PartKind::Capacitor, [11, 5], [11, 8]).value("10 µF"),
        supply("supply-2", [16, 0]),
        CircuitPart::at("q2", DeviceKind::Npn, [16, 3]).named("Q2"),
        resistor("r4", [16, 4], [16, 8], "9.3 kΩ"),
        CircuitPart::at("out", DeviceKind::Terminal, [20, 4])
            .named("Output")
            .turned(Turn::Half),
        ground("ground-1", [4, 8]),
        ground("ground-2", [7, 8]),
        ground("ground-3", [11, 8]),
        ground("ground-4", [16, 8]),
    ];
    let wires = vec![
        vec![[4, 4], [6, 4]],
        vec![[7, 5], [11, 5]],
        vec![[7, 3], [15, 3]],
        vec![[16, 0], [16, 2]],
        vec![[16, 4], [20, 4]],
    ];
    Circuit::new(parts, wires).ok()
}

fn adder() -> Option<Logic> {
    Logic::new(vec![
        LogicPart::input("a", "A").holding([true]),
        LogicPart::input("b", "B").holding([true]),
        LogicPart::input("c", "C").holding([false]),
        LogicPart::gate("differ", GateKind::Xor, ["a", "b"]),
        LogicPart::gate("odd", GateKind::Xor, ["differ", "c"]),
        LogicPart::gate("one", GateKind::And, ["differ", "c"]),
        LogicPart::gate("both", GateKind::And, ["a", "b"]),
        LogicPart::gate("any", GateKind::Or, ["one", "both"]),
        LogicPart::output("sum", "Sum", "odd"),
        LogicPart::output("carry", "Carry", "any"),
    ])
    .ok()
}

fn latch() -> Option<Logic> {
    Logic::new(vec![
        LogicPart::input("r", "R").holding([false]),
        LogicPart::input("s", "S").holding([true]),
        LogicPart::gate("upper", GateKind::Nor, ["r", "lower"]),
        LogicPart::gate("lower", GateKind::Nor, ["upper", "s"]),
        LogicPart::output("q", "Q", "upper"),
        LogicPart::output("not-q", "Q\u{305}", "lower"),
    ])
    .ok()
}

fn flip_flop() -> Option<Logic> {
    let pins = [("S", "set"), (">C", "enable"), ("R", "reset")];
    Logic::new(vec![
        LogicPart::input("d", "D").holding([true]),
        LogicPart::input("enable", "Enable").holding([true]),
        LogicPart::gate("set", GateKind::And, ["d", "enable"]),
        LogicPart::gate("turned", GateKind::Not, ["d"]),
        LogicPart::gate("reset", GateKind::And, ["turned", "enable"]),
        LogicPart::block("store", "Store", pins, ["Q", "Q\u{305}"]),
        LogicPart::output("q", "Q", "store"),
        LogicPart::output("not-q", "Q\u{305}", Signal::of("store").output("Q\u{305}")),
    ])
    .ok()
}

/// What the block of the flip-flop does: the host knows it, not the library.
fn store(logic: &mut Logic) {
    let id = Id::new("store");
    if logic.part(&id).is_none() {
        return;
    }
    let on = |id: &str| logic.value(&Id::new(id)) == Some(true);
    let next = match (on("enable"), on("set"), on("reset")) {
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

    fn toggle(&mut self, at: usize, input: &str) -> Option<String> {
        let Shown::Logic(logic) = self.shown.get_mut(at)? else {
            return None;
        };
        if !logic.toggle(&Id::new(input)) {
            return None;
        }
        store(logic);
        let told = told(logic);
        self.draw(at);
        Some(told)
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
        let Some(shown) = self.shown.get(shown) else {
            return Vec::new();
        };
        let mut actions = Vec::new();
        if let Shown::Logic(logic) = shown {
            let inputs = logic
                .parts()
                .iter()
                .filter(|part| part.kind() == LogicKind::Input);
            actions.extend(inputs.map(|part| {
                let on = logic.value(part.id()) == Some(true);
                Action {
                    id: part.id().as_str().into(),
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
        if id != "norm" {
            return self.toggle(shown, id);
        }
        let own = self.shown.get_mut(shown)?;
        let (norm, told) = match own.norm() {
            Norm::Iec => (Norm::Us, "Shown as usual in the United States"),
            Norm::Us => (Norm::Iec, "Shown after IEC 60617"),
        };
        match own {
            Shown::Circuit(circuit) => circuit.set_norm(norm),
            Shown::Logic(logic) => logic.set_norm(norm),
        }
        self.draw(shown);
        Some(told.into())
    }

    fn activated(&mut self, shown: usize, part: &str) -> Option<String> {
        self.toggle(shown, part)
    }
}
