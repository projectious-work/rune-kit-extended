//! Finite automata: states, transitions and a run over a word, drawn as in textbooks (`drawings`).

mod text;

use std::collections::{BTreeMap, BTreeSet};

use super::links::{Form, Link, Ways, completed, draw, pitch, places};
use super::sketch::{Anchor, Paint, Picture, Sketch, Stroke, Tip, Tone, Type, Weight};
use crate::model::base::{Id, ModelError};

/// The most states of an automaton.
pub const MOST_STATES: usize = 500;
/// The most transitions of an automaton.
pub const MOST_TRANSITIONS: usize = 5_000;
/// The room between the two rings of an accepting state.
const RINGS: f32 = 3.5;
/// The part of a column or row in which a state moves when the user drags it.
const STEP: f32 = 0.25;
/// How long the arrow of a start is.
const START: f32 = 28.0;

/// A state of an [`Automaton`].
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    id: Id,
    name: String,
    start: bool,
    accepting: bool,
    place: Option<[f32; 2]>,
}

impl State {
    /// A state with a name, which stands in its circle.
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> State {
        State {
            id: Id::new(id),
            name: name.into(),
            start: false,
            accepting: false,
            place: None,
        }
    }

    /// A run begins here; an arrow from nowhere shows it.
    #[must_use]
    pub fn start(mut self) -> State {
        self.start = true;
        self
    }

    /// A word that ends here is accepted; a second ring shows it.
    #[must_use]
    pub fn accepting(mut self) -> State {
        self.accepting = true;
        self
    }

    /// Its column and row, which may lie between two. Without them for all states, the automaton is
    /// arranged from left to right.
    #[must_use]
    pub fn at(mut self, column: f32, row: f32) -> State {
        self.place = Some([column, row]);
        self
    }

    /// Its identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// Its name.
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// A transition of an [`Automaton`]: from one state to another for some symbols.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transition {
    from: Id,
    to: Id,
    symbols: Vec<String>,
}

impl Transition {
    /// A transition for one symbol. Several between the same states show as one arrow.
    pub fn new(
        from: impl Into<String>,
        to: impl Into<String>,
        symbol: impl Into<String>,
    ) -> Transition {
        Transition {
            from: Id::new(from),
            to: Id::new(to),
            symbols: vec![symbol.into()],
        }
    }

    /// The same for one symbol more.
    #[must_use]
    pub fn or(mut self, symbol: impl Into<String>) -> Transition {
        self.symbols.push(symbol.into());
        self
    }
}

/// States and transitions, with the states in which a run is.
#[derive(Clone, Debug, PartialEq)]
pub struct Automaton {
    states: Vec<State>,
    /// The symbols between two states, in the order of the host.
    links: Vec<([usize; 2], Vec<String>)>,
    active: BTreeSet<usize>,
    /// The links that the last step took.
    taken: BTreeSet<usize>,
}

impl Automaton {
    /// Checks states and transitions. A run is at the start.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] above [`MOST_STATES`] or [`MOST_TRANSITIONS`],
    /// [`ModelError::DuplicateId`] for an identity that two states have,
    /// [`ModelError::UnknownId`] for a transition of a state that is not there, and
    /// [`ModelError::NonFinite`] for a place that is no number.
    pub fn new(states: Vec<State>, transitions: &[Transition]) -> Result<Automaton, ModelError> {
        if states.len() > MOST_STATES {
            return Err(ModelError::LimitExceeded { limit: "states" });
        }
        let symbols = transitions.iter().map(|t| t.symbols.len());
        if symbols.fold(0, usize::saturating_add) > MOST_TRANSITIONS {
            return Err(ModelError::LimitExceeded {
                limit: "transitions",
            });
        }
        let mut by_id = BTreeMap::new();
        for (index, state) in states.iter().enumerate() {
            if state
                .place
                .is_some_and(|p| p.iter().any(|v| !v.is_finite()))
            {
                return Err(ModelError::NonFinite { index });
            }
            if by_id.insert(state.id.clone(), index).is_some() {
                let id = state.id.clone();
                return Err(ModelError::DuplicateId { id });
            }
        }
        let find = |id: &Id| {
            let found = by_id.get(id).copied();
            found.ok_or_else(|| ModelError::UnknownId { id: id.clone() })
        };
        let mut links: Vec<([usize; 2], Vec<String>)> = Vec::new();
        let mut known = BTreeMap::new();
        for transition in transitions {
            let ends = [find(&transition.from)?, find(&transition.to)?];
            let at = *known.entry(ends).or_insert_with(|| {
                links.push((ends, Vec::new()));
                links.len() - 1
            });
            for symbol in &transition.symbols {
                if !links[at].1.contains(symbol) {
                    links[at].1.push(symbol.clone());
                }
            }
        }
        let mut automaton = Automaton {
            states,
            links,
            active: BTreeSet::new(),
            taken: BTreeSet::new(),
        };
        automaton.restart();
        Ok(automaton)
    }

    /// Its states.
    pub fn states(&self) -> &[State] {
        &self.states
    }

    /// The symbols of its transitions, each once, in the order in which they come.
    pub fn symbols(&self) -> Vec<&str> {
        let mut seen = BTreeSet::new();
        let all = self.links.iter().flat_map(|(_, symbols)| symbols);
        all.map(String::as_str)
            .filter(|s| seen.insert(*s))
            .collect()
    }

    /// Puts a run at its start.
    pub fn restart(&mut self) {
        let starts = self.states.iter().enumerate().filter(|(_, s)| s.start);
        self.active = starts.map(|(at, _)| at).collect();
        self.taken.clear();
    }

    /// Takes all transitions for a symbol from the states in which the run is. Without any the run is
    /// nowhere, and `false` comes back.
    pub fn step(&mut self, symbol: &str) -> bool {
        let fits = |(_, ([from, _], symbols)): &(usize, &([usize; 2], Vec<String>))| {
            self.active.contains(from) && symbols.iter().any(|s| s == symbol)
        };
        let taken = self.links.iter().enumerate().filter(fits);
        let taken: Vec<_> = taken.map(|(at, ([_, to], _))| (at, *to)).collect();
        self.active = taken.iter().map(|(_, to)| *to).collect();
        self.taken = taken.iter().map(|(at, _)| *at).collect();
        !self.active.is_empty()
    }

    /// The states in which the run is.
    pub fn active(&self) -> impl Iterator<Item = &State> {
        self.active.iter().map(|at| &self.states[*at])
    }

    /// Whether the word of the run so far is accepted.
    pub fn accepts(&self) -> bool {
        self.active().any(|state| state.accepting)
    }

    fn detail(&self, at: usize, pen: &Sketch<'_>) -> String {
        let state = &self.states[at];
        let mut said = Vec::new();
        for (is, word) in [
            (state.start, "start"),
            (state.accepting, "accepting"),
            (self.active.contains(&at), "active"),
        ] {
            if is {
                said.push(pen.words(word, &[]));
            }
        }
        let own = self.links.iter().filter(|([from, _], _)| *from == at);
        let mut ways = own.map(|([_, to], symbols)| {
            let (label, name) = (symbols.join(", "), self.states[*to].name.as_str());
            pen.words(
                "{label} leads to {name}",
                &[("label", &label), ("name", name)],
            )
        });
        match ways.next() {
            Some(first) => {
                said.push(first);
                said.extend(ways);
            }
            None => said.push(pen.words("no transition leaves it", &[])),
        }
        said.join("; ")
    }
}

impl Picture for Automaton {
    fn sketch(&self, pen: &mut Sketch<'_>) {
        let space = pen.spacing();
        let widest = self
            .states
            .iter()
            .map(|s| pen.measure(&s.name, Type::Label)[0]);
        let widest = widest.fold(0.0, f32::max);
        let ring = if self.states.iter().any(|s| s.accepting) {
            RINGS
        } else {
            0.0
        };
        // All states have one size; a single letter does not make them small.
        let radius = (widest / 2.0 + space.related).max(space.node * 0.65) + ring;
        let links = self.links.iter().enumerate().map(|(at, (ends, symbols))| {
            let taken = self.taken.contains(&at);
            let (tone, weight) = if taken {
                (Tone::Series(0), Weight::Data)
            } else {
                (Tone::Ink, Weight::Line)
            };
            Link {
                ends: *ends,
                words: symbols.join(", "),
                stroke: Stroke::new(tone, weight).tip(Tip::Arrow),
                tone,
            }
        });
        let links: Vec<Link> = links.collect();
        let given = completed(self.states.iter().map(|s| s.place));
        let forms = vec![Form::Disc(radius); self.states.len()];
        // The input was checked, and its limits are below those of the arrangement.
        let Ok(nodes) = places(&given, &forms, &links, pen) else {
            return;
        };
        if given.iter().all(Option::is_some) {
            let unit = pitch(&forms, &links, pen);
            for state in &self.states {
                pen.movable(&state.id, unit, STEP);
            }
        }
        let mut ways = Ways::new(&nodes);
        for (at, state) in self.states.iter().enumerate() {
            if state.start {
                ways.take(at, 180.0);
            }
        }
        let lines = ways.lead(&links);
        draw(&links, &lines, &nodes, pen);
        for (at, (state, node)) in self.states.iter().zip(&nodes).enumerate() {
            let active = self.active.contains(&at);
            if state.start {
                let end = node.form.point(node.at, 180.0);
                let stroke = Stroke::new(Tone::Ink, Weight::Line).tip(Tip::Arrow);
                pen.line([[end[0] - START, end[1]], end], stroke);
            }
            let paint = if active {
                Paint::full(Tone::Series(0)).with(Stroke::new(Tone::Series(0), Weight::Outline))
            } else {
                Paint::node(Tone::Series(0))
            };
            pen.circle(node.at, radius, paint);
            if state.accepting {
                let tone = if active {
                    Tone::Ground
                } else {
                    Tone::Series(0)
                };
                let inner = Paint::outline(Stroke::new(tone, Weight::Outline));
                pen.circle(node.at, radius - RINGS, inner);
            }
            let tone = if active { Tone::Ground } else { Tone::Ink };
            pen.text(node.at, Anchor::Middle, &state.name, Type::Label, tone);
        }
        for (at, (state, node)) in self.states.iter().zip(&nodes).enumerate() {
            let detail = self.detail(at, pen);
            pen.part(
                &state.id,
                state.name.clone(),
                detail,
                node.form.area(node.at),
            );
        }
        for ((ends, symbols), line) in self.links.iter().zip(lines) {
            let [from, to] = ends.map(|at| &self.states[at]);
            let id = Id::new(format!("{}>{}", from.id.as_str(), to.id.as_str()));
            let values = [("from", from.name.as_str()), ("to", &to.name)];
            let name = pen.words("{from} to {to}", &values);
            pen.part(&id, name, symbols.join(", "), super::Area::Along(line));
        }
        let values = [
            ("states", self.states.len().to_string()),
            ("transitions", self.links.len().to_string()),
        ];
        let values = values
            .each_ref()
            .map(|(name, value)| (*name, value.as_str()));
        pen.summarize(pen.words("States: {states}, transitions: {transitions}", &values));
    }
}
