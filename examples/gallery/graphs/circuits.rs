//! The page `circuits`: two circuits and three logic diagrams whose inputs the user changes
//! (`circuit-drawings@v1`).

use rune::El;
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::drawing::{
    Circuit, CircuitPart, DeviceKind, GateKind, GridPoint, Logic, LogicKind, LogicPart, Norm,
    PartKind, Signal, Turn,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::graph::{DrawingEvent, DrawingState, DrawingView};

use super::super::{Gallery, export, layout, shell};
use super::choice;

const SAMPLES: [&str; 5] = ["Lamp", "Amplifier", "Adder", "Latch", "Flip-flop"];
const NORMS: [&str; 2] = ["IEC", "US"];

/// What the page shows.
enum Shown {
    Circuit(Circuit),
    Logic(Logic),
}

/// The state of the page.
pub struct Circuits {
    state: DrawingState,
    shown: Shown,
    sample: usize,
    said: String,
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

fn sample(at: usize) -> Option<Shown> {
    match at {
        0 => lamp().map(Shown::Circuit),
        1 => amplifier().map(Shown::Circuit),
        2 => adder().map(Shown::Logic),
        3 => latch().map(Shown::Logic),
        _ => flip_flop().map(Shown::Logic),
    }
}

/// What can be tried on a sample.
fn hint(sample: usize) -> &'static str {
    if sample < 2 {
        "Select a part to read what it is connected to."
    } else {
        "Turn an input on or off, also with a double press on it."
    }
}

impl Circuits {
    /// The adder, whose inputs can be changed.
    pub fn new() -> Option<Circuits> {
        let mut page = Circuits {
            state: DrawingState::new("circuits", adder()?),
            shown: sample(2)?,
            sample: 2,
            said: hint(2).into(),
        };
        page.show(false);
        Some(page)
    }

    /// Hands what has changed to the view; `new` begins with all of it.
    fn show(&mut self, new: bool) {
        if let Shown::Logic(logic) = &mut self.shown {
            store(logic);
        }
        match &self.shown {
            Shown::Circuit(circuit) => self.state.set_picture(circuit.clone()),
            Shown::Logic(logic) => self.state.set_picture(logic.clone()),
        }
        if new {
            self.state.select(None);
            self.state.show_all();
        }
    }

    fn pick(&mut self, at: usize) {
        let norm = self.norm();
        if let Some(shown) = sample(at) {
            (self.shown, self.sample) = (shown, at);
            self.set_norm(norm);
            self.said = hint(at).into();
            self.show(true);
        }
    }

    fn norm(&self) -> Norm {
        match &self.shown {
            Shown::Circuit(circuit) => circuit.current_norm(),
            Shown::Logic(logic) => logic.current_norm(),
        }
    }

    fn set_norm(&mut self, norm: Norm) {
        match &mut self.shown {
            Shown::Circuit(circuit) => circuit.set_norm(norm),
            Shown::Logic(logic) => logic.set_norm(norm),
        }
        self.show(false);
    }

    fn toggle(&mut self, id: &Id) {
        let Shown::Logic(logic) = &mut self.shown else {
            return;
        };
        if !logic.toggle(id) {
            return;
        }
        self.show(false);
        let Shown::Logic(logic) = &self.shown else {
            return;
        };
        let outputs = logic
            .parts()
            .iter()
            .filter(|p| p.kind() == LogicKind::Output);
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
        self.said = told.collect::<Vec<_>>().join(", ");
    }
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

fn own(g: &Gallery) -> &DrawingState {
    &g.graphs
        .circuits
        .as_ref()
        .unwrap_or_else(|| unreachable!())
        .state
}

fn own_mut(g: &mut Gallery) -> &mut DrawingState {
    &mut g
        .graphs
        .circuits
        .as_mut()
        .unwrap_or_else(|| unreachable!())
        .state
}

/// The switches of the inputs.
fn inputs(page: &Circuits, k: &Kit) -> Vec<El> {
    let Shown::Logic(logic) = &page.shown else {
        return Vec::new();
    };
    let inputs = logic
        .parts()
        .iter()
        .filter(|p| p.kind() == LogicKind::Input);
    let switch = |part: &LogicPart| {
        let id = part.id().clone();
        let on = logic.value(&id) == Some(true);
        shell::switch(k, on)
            .label(part.name())
            .key(format!("circuits/input/{id}"))
            .on_toggle(move |g: &mut Gallery| {
                if let Some(page) = &mut g.graphs.circuits {
                    page.toggle(&id);
                }
            })
            .build(k)
    };
    inputs.map(switch).collect()
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> Option<El> {
    let page = state.graphs.circuits.as_ref()?;
    let samples = choice(
        k,
        "circuits/sample",
        ("Drawing", 92.0),
        &SAMPLES,
        page.sample,
        |g, at| {
            if let Some(page) = &mut g.graphs.circuits {
                page.pick(at);
            }
        },
    );
    let norm = choice(
        k,
        "circuits/norm",
        ("Symbols", 60.0),
        &NORMS,
        usize::from(page.norm() == Norm::Us),
        |g, at| {
            if let Some(page) = &mut g.graphs.circuits {
                page.set_norm([Norm::Iec, Norm::Us][at.min(1)]);
            }
        },
    );
    let controls = [samples, norm].into_iter().chain(inputs(page, k));
    let view = DrawingView::new(SAMPLES[page.sample], own, own_mut)
        .on_event(|g: &mut Gallery, event, _| {
            if let (Some(page), DrawingEvent::Activated(id)) = (&mut g.graphs.circuits, event) {
                page.toggle(&id);
            }
        })
        .build_in(state, k, &mut state.standard.layers.borrow_mut());
    let view = export::on(state, k, "circuits", own, view);
    Some(layout::told(
        k,
        Some(layout::controls(k, controls)),
        layout::status(k, "circuits/said", &page.said),
        layout::panel(k, view),
        None,
    ))
}
