//! The page `state-machines`: finite automata that read a word, and Petri nets that fire.

use std::collections::BTreeSet;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::drawing::{Automaton, PetriNet};
use rune_kit_extended::view::graph::DrawingState;
use rune_kit_extended::view::patterns::SourceDraft;

use super::written::Written;
use super::{Action, Sample, Shelf, Source};

/// The most buttons for symbols or transitions.
const MOST_SYMBOLS: usize = 12;
/// The most letters of a button.
const MOST_LETTERS: usize = 24;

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

/// Two processes that share one key.
const PROCESSES: &str = "place idle1 \"Idle 1\" tokens 1 at 0, 0
place busy1 \"Working 1\" at 2, 0
place key \"Key\" tokens 1 at 1, 1
place idle2 \"Idle 2\" tokens 1 at 0, 2
place busy2 \"Working 2\" at 2, 2

transition take1 \"Take 1\" at 1, 0
transition give1 \"Return 1\" at 1, -1
transition take2 \"Take 2\" at 1, 2
transition give2 \"Return 2\" at 1, 3

idle1 -> take1
key -> take1
take1 -> busy1
busy1 -> give1
give1 -> idle1
give1 -> key

idle2 -> take2
key -> take2
take2 -> busy2
busy2 -> give2
give2 -> idle2
give2 -> key
";

/// Hydrogen and oxygen become water.
const BURNING: &str = "place h2 \"Hydrogen\" tokens 6 at 0, 0
place o2 \"Oxygen\" tokens 3 at 0, 1
place water \"Water\" room 6 at 2, 0.5
transition burn \"Burn\" at 1, 0.5

h2 -> burn: 2
o2 -> burn
burn -> water: 2
";

/// What the identities of the buttons for symbols and transitions begin with. They can have any name.
const READ: &str = "read/";
const FIRE: &str = "fire/";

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
    /// The texts of the nets.
    texts: [Written; 2],
}

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    let automata = [Machine::new(WORDS)?, Machine::new(ORDER)?];
    let (mut processes, first) = Written::new::<PetriNet>("net-processes", PROCESSES)?;
    processes.draft = processes.draft.with_help();
    let (burning, second) = Written::new::<PetriNet>("net-burning", BURNING)?;
    let nets = [
        PetriNet::parse(PROCESSES).ok()?,
        PetriNet::parse(BURNING).ok()?,
    ];
    let samples = [
        Sample::new(
            "Words",
            DrawingState::new("machine-words", automata[0].automaton.clone()),
        ),
        Sample::new(
            "Order",
            DrawingState::new("machine-order", automata[1].automaton.clone()),
        ),
        Sample::new("Two processes", first),
        Sample::new("Burning", second),
    ];
    Some(Box::new(Machines {
        samples,
        automata,
        nets,
        texts: [processes, burning],
    }))
}

/// A name as it stands on a button. A text can have a very long one.
fn short(name: &str) -> String {
    match name.char_indices().nth(MOST_LETTERS) {
        Some((end, _)) => format!("{}…", &name[..end]),
        None => name.to_owned(),
    }
}

impl Machines {
    fn fire(&mut self, net: usize, gate: &str) -> Option<String> {
        let shown = &mut self.nets[net];
        if !shown.fire(&Id::new(gate)) {
            return Some("This transition cannot fire now.".into());
        }
        self.samples[net + 2].state.set_picture(shown.clone());
        let mut gates = shown.transitions().iter();
        let name = gates.find(|one| one.id().as_str() == gate)?.name();
        Some(format!("Fired: {}", short(name)))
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
                    label: format!("Read {}", short(symbol)),
                    enabled: machine.automaton.clone().step(symbol),
                });
            return read.take(MOST_SYMBOLS).chain([again]).collect();
        }
        let net = &self.nets[shown - 2];
        let can: BTreeSet<_> = net.enabled().collect();
        let own = net.transitions().iter().take(MOST_SYMBOLS);
        let own = own.map(|gate| Action {
            id: format!("{FIRE}{}", gate.id()),
            label: short(gate.name()),
            enabled: can.contains(gate.id()),
        });
        own.chain([again]).collect()
    }

    fn act(&mut self, shown: usize, id: &str) -> Option<String> {
        if shown > 1 {
            if let Some(gate) = id.strip_prefix(FIRE) {
                return self.fire(shown - 2, gate);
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
        if let Some(net) = shown.checked_sub(2) {
            return Some(self.texts.get(net)?.source());
        }
        Some(Source {
            label: "States and transitions",
            draft: &self.automata.get(shown)?.draft,
            suggest: |text, caret| Automaton::suggest(text, caret, &str::to_owned),
            guide: Automaton::hints(&str::to_owned),
        })
    }

    fn source_mut(&mut self, shown: usize) -> Option<&mut SourceDraft> {
        if let Some(net) = shown.checked_sub(2) {
            return Some(&mut self.texts.get_mut(net)?.draft);
        }
        Some(&mut self.automata.get_mut(shown)?.draft)
    }

    /// The changed automaton reads the same word again, so that a run goes on. A changed net begins with
    /// the tokens that its text gives.
    fn typed(&mut self, shown: usize) -> Option<String> {
        if let Some(net) = shown.checked_sub(2) {
            let text = self.texts.get_mut(net)?;
            if !text.draw(&mut self.samples[shown].state) {
                return None;
            }
            self.nets[net] = PetriNet::parse(text.draft.text()).ok()?;
            return Some("The tokens are as the text says.".into());
        }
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
        let mut gates = self.nets[net].transitions().iter();
        let gate = gates.any(|gate| gate.id().as_str() == part);
        gate.then(|| self.fire(net, part)).flatten()
    }
}
