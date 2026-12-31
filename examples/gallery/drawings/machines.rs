//! The page `state-machines`: finite automata that read a word, and Petri nets that fire.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::drawing::{Automaton, NetArc, NetPlace, NetTransition, PetriNet};
use rune_kit_extended::view::graph::DrawingState;
use rune_kit_extended::view::patterns::SourceDraft;

use super::{Action, Sample, Shelf, Source};

/// The most buttons for symbols.
const MOST_SYMBOLS: usize = 12;

/// Which words over a and b end in "ab".
const WORDS: &str = "q0 \"q₀\" start at 0, 0
q1 \"q₁\" at 1, 0
q2 \"q₂\" accepting at 2, 0

q0 -> q0: b
q0 -> q1: a
q1 -> q1: a
q1 -> q2: b
q2 -> q1: a
q2 -> q0: b
";

/// The way of an order through a shop.
const ORDER: &str = "new \"New\" start at 0, 0
paid \"Paid\" at 1, 0
sent \"Sent\" at 2, 0
done \"Done\" accepting at 3, 0
off \"Off\" accepting at 1, 1

new -> paid: pay
paid -> sent: send
sent -> done: arrive
sent -> paid: return
new -> off: cancel
paid -> off: cancel
";

/// What the identities of the buttons for symbols begin with. A symbol can have any name.
const READ: &str = "read/";

/// An automaton with its text and the word that it has read.
struct Machine {
    draft: SourceDraft,
    automaton: Automaton,
    read: Vec<String>,
}

impl Machine {
    fn new(text: &str) -> Option<Machine> {
        Some(Machine {
            draft: SourceDraft::new(text).with_help(),
            automaton: Automaton::parse(text).ok()?,
            read: Vec::new(),
        })
    }

    fn said(&self) -> String {
        // Single letters make a word, longer symbols a list.
        let apart = self.read.iter().any(|symbol| symbol.chars().count() > 1);
        let read = self.read.join(if apart { ", " } else { "" });
        if read.is_empty() {
            "Nothing read yet".into()
        } else if self.automaton.accepts() {
            format!("Read: {read}. Accepted.")
        } else {
            format!("Read: {read}. Not accepted yet.")
        }
    }
}

struct Machines {
    /// Beside each sample, what moves in it.
    samples: [Sample; 4],
    automata: [Machine; 2],
    nets: [PetriNet; 2],
}

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    let automata = [Machine::new(WORDS)?, Machine::new(ORDER)?];
    let nets = [readers()?, burning()?];
    let samples = [
        Sample::new(
            "Words",
            DrawingState::new("machine-words", automata[0].automaton.clone()),
        ),
        Sample::new(
            "Order",
            DrawingState::new("machine-order", automata[1].automaton.clone()),
        ),
        Sample::new(
            "Two processes",
            DrawingState::new("net-processes", nets[0].clone()),
        ),
        Sample::new("Burning", DrawingState::new("net-burning", nets[1].clone())),
    ];
    Some(Box::new(Machines {
        samples,
        automata,
        nets,
    }))
}

/// Two processes that share one key.
fn readers() -> Option<PetriNet> {
    let places = vec![
        NetPlace::new("idle1", "Idle 1").tokens(1).at(0.0, 0.0),
        NetPlace::new("busy1", "Working 1").at(2.0, 0.0),
        NetPlace::new("key", "Key").tokens(1).at(1.0, 1.0),
        NetPlace::new("idle2", "Idle 2").tokens(1).at(0.0, 2.0),
        NetPlace::new("busy2", "Working 2").at(2.0, 2.0),
    ];
    let gates = vec![
        NetTransition::new("take1", "Take 1").at(1.0, 0.0),
        NetTransition::new("give1", "Return 1").at(1.0, -1.0),
        NetTransition::new("take2", "Take 2").at(1.0, 2.0),
        NetTransition::new("give2", "Return 2").at(1.0, 3.0),
    ];
    let mut arcs = Vec::new();
    for (idle, take, busy, give) in [
        ("idle1", "take1", "busy1", "give1"),
        ("idle2", "take2", "busy2", "give2"),
    ] {
        arcs.extend([
            NetArc::new(idle, take),
            NetArc::new("key", take),
            NetArc::new(take, busy),
            NetArc::new(busy, give),
            NetArc::new(give, idle),
            NetArc::new(give, "key"),
        ]);
    }
    PetriNet::new(places, gates, &arcs).ok()
}

/// Hydrogen and oxygen become water.
fn burning() -> Option<PetriNet> {
    let places = vec![
        NetPlace::new("h2", "Hydrogen").tokens(6).at(0.0, 0.0),
        NetPlace::new("o2", "Oxygen").tokens(3).at(0.0, 1.0),
        NetPlace::new("water", "Water").room(6).at(2.0, 0.5),
    ];
    let gates = vec![NetTransition::new("burn", "Burn").at(1.0, 0.5)];
    let arcs = [
        NetArc::new("h2", "burn").tokens(2),
        NetArc::new("o2", "burn"),
        NetArc::new("burn", "water").tokens(2),
    ];
    PetriNet::new(places, gates, &arcs).ok()
}

impl Machines {
    fn fire(&mut self, net: usize, gate: &str) -> Option<String> {
        let shown = &mut self.nets[net];
        if !shown.fire(&Id::new(gate)) {
            return Some("This transition cannot fire now.".into());
        }
        self.samples[net + 2].state.set_picture(shown.clone());
        let actions = self.actions(net + 2);
        let label = actions.into_iter().find(|a| a.id == gate)?.label;
        Some(format!("Fired: {label}"))
    }
}

impl Shelf for Machines {
    fn samples(&self) -> &[Sample] {
        &self.samples
    }

    fn samples_mut(&mut self) -> &mut [Sample] {
        &mut self.samples
    }

    fn actions(&self, shown: usize) -> Vec<Action> {
        let again = Action {
            id: "again".into(),
            label: "Start again".into(),
            enabled: true,
        };
        if let Some(machine) = self.automata.get(shown) {
            // The text may have other symbols by now.
            let read = machine
                .automaton
                .symbols()
                .into_iter()
                .map(|symbol| Action {
                    id: format!("{READ}{symbol}"),
                    label: format!("Read {symbol}"),
                    enabled: machine.automaton.clone().step(symbol),
                });
            return read.take(MOST_SYMBOLS).chain([again]).collect();
        }
        let named: &[(&str, &str)] = match shown {
            2 => &[
                ("take1", "Take 1"),
                ("give1", "Return 1"),
                ("take2", "Take 2"),
                ("give2", "Return 2"),
            ],
            _ => &[("burn", "Burn")],
        };
        let enabled = |id: &str| {
            let mut gates = self.nets[shown - 2].enabled();
            gates.any(|gate| gate.as_str() == id)
        };
        let own = named.iter().map(|(id, label)| Action {
            id: (*id).into(),
            label: (*label).into(),
            enabled: enabled(id),
        });
        own.chain([again]).collect()
    }

    fn act(&mut self, shown: usize, id: &str) -> Option<String> {
        if shown > 1 {
            if id != "again" {
                return self.fire(shown - 2, id);
            }
            let net = &mut self.nets[shown - 2];
            net.restart();
            self.samples[shown].state.set_picture(net.clone());
            return Some("The tokens are back at their places.".into());
        }
        let machine = &mut self.automata[shown];
        if id == "again" {
            machine.automaton.restart();
            machine.read.clear();
        } else if let Some(symbol) = id.strip_prefix(READ) {
            machine.automaton.step(symbol);
            machine.read.push(symbol.to_owned());
        }
        let picture = machine.automaton.clone();
        let said = machine.said();
        self.samples[shown].state.set_picture(picture);
        Some(said)
    }

    fn source(&self, shown: usize) -> Option<Source<'_>> {
        Some(Source {
            label: "States and transitions",
            draft: &self.automata.get(shown)?.draft,
            suggest: |text, caret| Automaton::suggest(text, caret, &str::to_owned),
            guide: Automaton::hints(&str::to_owned),
        })
    }

    fn source_mut(&mut self, shown: usize) -> Option<&mut SourceDraft> {
        Some(&mut self.automata.get_mut(shown)?.draft)
    }

    /// The changed automaton reads the same word again, so that a run goes on.
    fn typed(&mut self, shown: usize) -> Option<String> {
        let machine = self.automata.get_mut(shown)?;
        let read = Automaton::parse(machine.draft.text());
        let mistake = read.as_ref().err();
        let mistake = mistake.map(|error| error.mistake(&str::to_owned));
        machine.draft.set_mistake(mistake);
        machine.automaton = read.ok()?;
        for symbol in &machine.read {
            machine.automaton.step(symbol);
        }
        let picture = machine.automaton.clone();
        let said = machine.said();
        self.samples[shown].state.set_picture(picture);
        Some(said)
    }

    fn moved(&mut self, shown: usize, part: &Id, by: [f32; 2]) {
        let Some(machine) = self.automata.get_mut(shown) else {
            return;
        };
        if let Some((place, words)) = Automaton::moved(machine.draft.text(), part, by) {
            machine.draft.replace(place, &words);
        }
    }

    fn activated(&mut self, shown: usize, part: &str) -> Option<String> {
        let net = shown.checked_sub(2)?;
        let gate = self.actions(shown).iter().any(|a| a.id == part);
        gate.then(|| self.fire(net, part)).flatten()
    }
}
