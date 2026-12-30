//! The page `state-machines`: finite automata that read a word, and Petri nets that fire.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::drawing::{
    Automaton, NetArc, NetPlace, NetTransition, PetriNet, State, Transition,
};
use rune_kit_extended::view::graph::DrawingState;

use super::{Action, Sample, Shelf};

struct Machines {
    /// Beside each sample, what moves in it.
    samples: [Sample; 4],
    /// Words that end in "ab", with their nondeterministic automaton, and an order.
    automata: [(Automaton, String); 2],
    nets: [PetriNet; 2],
}

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    let automata = [words()?, order()?];
    let nets = [readers()?, burning()?];
    let samples = [
        Sample::new(
            "Words",
            DrawingState::new("machine-words", automata[0].clone()),
        ),
        Sample::new(
            "Order",
            DrawingState::new("machine-order", automata[1].clone()),
        ),
        Sample::new(
            "Two processes",
            DrawingState::new("net-processes", nets[0].clone()),
        ),
        Sample::new("Burning", DrawingState::new("net-burning", nets[1].clone())),
    ];
    Some(Box::new(Machines {
        samples,
        automata: automata.map(|automaton| (automaton, String::new())),
        nets,
    }))
}

/// Which words over a and b end in "ab".
fn words() -> Option<Automaton> {
    let states = vec![
        State::new("q0", "q₀").start().at(0.0, 0.0),
        State::new("q1", "q₁").at(1.0, 0.0),
        State::new("q2", "q₂").accepting().at(2.0, 0.0),
    ];
    let links = [
        Transition::new("q0", "q0", "b"),
        Transition::new("q0", "q1", "a"),
        Transition::new("q1", "q1", "a"),
        Transition::new("q1", "q2", "b"),
        Transition::new("q2", "q1", "a"),
        Transition::new("q2", "q0", "b"),
    ];
    Automaton::new(states, &links).ok()
}

/// The way of an order through a shop.
fn order() -> Option<Automaton> {
    let states = vec![
        State::new("new", "New").start(),
        State::new("paid", "Paid"),
        State::new("sent", "Sent"),
        State::new("done", "Done").accepting(),
        State::new("off", "Off").accepting(),
    ];
    let links = [
        Transition::new("new", "paid", "pay"),
        Transition::new("paid", "sent", "send"),
        Transition::new("sent", "done", "arrive"),
        Transition::new("sent", "paid", "return"),
        Transition::new("new", "off", "cancel"),
        Transition::new("paid", "off", "cancel"),
    ];
    Automaton::new(states, &links).ok()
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
        let named: &[(&str, &str)] = match shown {
            0 => &[("a", "Read a"), ("b", "Read b")],
            1 => &[
                ("pay", "Pay"),
                ("send", "Send"),
                ("arrive", "Arrive"),
                ("return", "Return"),
                ("cancel", "Cancel"),
            ],
            2 => &[
                ("take1", "Take 1"),
                ("give1", "Return 1"),
                ("take2", "Take 2"),
                ("give2", "Return 2"),
            ],
            _ => &[("burn", "Burn")],
        };
        let enabled = |id: &str| match shown {
            0 | 1 => {
                let mut next = self.automata[shown].0.clone();
                next.step(id)
            }
            _ => self.nets[shown - 2]
                .enabled()
                .any(|gate| gate.as_str() == id),
        };
        let own = named.iter().map(|(id, label)| Action {
            id: (*id).into(),
            label: (*label).into(),
            enabled: enabled(id),
        });
        let again = Action {
            id: "again".into(),
            label: "Start again".into(),
            enabled: true,
        };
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
        let (automaton, read) = &mut self.automata[shown];
        if id == "again" {
            automaton.restart();
            read.clear();
        } else {
            automaton.step(id);
            if shown == 1 && !read.is_empty() {
                read.push_str(", ");
            }
            read.push_str(id);
        }
        self.samples[shown].state.set_picture(automaton.clone());
        Some(if read.is_empty() {
            "Nothing read yet".into()
        } else if automaton.accepts() {
            format!("Read: {read}. Accepted.")
        } else {
            format!("Read: {read}. Not accepted yet.")
        })
    }

    fn activated(&mut self, shown: usize, part: &str) -> Option<String> {
        let net = shown.checked_sub(2)?;
        let gate = self.actions(shown).iter().any(|a| a.id == part);
        gate.then(|| self.fire(net, part)).flatten()
    }
}
