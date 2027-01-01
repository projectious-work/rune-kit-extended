//! Petri nets: places with tokens, transitions that fire, and the arcs between them (`drawings`).

use std::collections::BTreeMap;

use super::links::{Form, Link, Ways, completed, draw, pitch, places};
use super::sketch::{Anchor, Area, Paint, Picture, Sketch, Stroke, Tip, Tone, Type, Weight};
use crate::model::base::{Id, ModelError};

mod text;

/// The most places and transitions together.
pub const MOST_PLACES: usize = 500;
/// The most arcs of a net.
pub const MOST_ARCS: usize = 5_000;
/// The radius of a token and the most tokens that show as dots; more show as a number.
const TOKEN: f32 = 3.5;
const DOTS: u32 = 9;
/// The part of a column or a row in which a place or a transition moves.
const STEP: f32 = 0.25;

/// A place of a [`PetriNet`], which holds tokens.
#[derive(Clone, Debug, PartialEq)]
pub struct NetPlace {
    id: Id,
    name: String,
    tokens: u32,
    room: Option<u32>,
    place: Option<[f32; 2]>,
}

impl NetPlace {
    /// An empty place with a name, which stands below it.
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> NetPlace {
        NetPlace {
            id: Id::new(id),
            name: name.into(),
            tokens: 0,
            room: None,
            place: None,
        }
    }

    /// The number of its tokens at first.
    #[must_use]
    pub fn tokens(mut self, tokens: u32) -> NetPlace {
        self.tokens = tokens;
        self
    }

    /// The most tokens that it takes.
    #[must_use]
    pub fn room(mut self, room: u32) -> NetPlace {
        self.room = Some(room);
        self
    }

    /// Its column and row; see [`State::at`](super::State::at).
    #[must_use]
    pub fn at(mut self, column: f32, row: f32) -> NetPlace {
        self.place = Some([column, row]);
        self
    }
}

/// A transition of a [`PetriNet`], which takes tokens and gives others.
#[derive(Clone, Debug, PartialEq)]
pub struct NetTransition {
    id: Id,
    name: String,
    place: Option<[f32; 2]>,
}

impl NetTransition {
    /// A transition with a name, which stands below it.
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> NetTransition {
        NetTransition {
            id: Id::new(id),
            name: name.into(),
            place: None,
        }
    }

    /// Its column and row; see [`State::at`](super::State::at).
    #[must_use]
    pub fn at(mut self, column: f32, row: f32) -> NetTransition {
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

/// An arc of a [`PetriNet`] between a place and a transition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NetArc {
    from: Id,
    to: Id,
    tokens: u32,
    blocks: bool,
}

impl NetArc {
    /// An arc that takes or gives one token.
    pub fn new(from: impl Into<String>, to: impl Into<String>) -> NetArc {
        NetArc {
            from: Id::new(from),
            to: Id::new(to),
            tokens: 1,
            blocks: false,
        }
    }

    /// The number of tokens that it takes or gives.
    #[must_use]
    pub fn tokens(mut self, tokens: u32) -> NetArc {
        self.tokens = tokens;
        self
    }

    /// An arc from a place that takes nothing: the transition fires only while the place is empty.
    #[must_use]
    pub fn blocks(mut self) -> NetArc {
        self.blocks = true;
        self
    }
}

/// An arc by the positions of its ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Way {
    place: usize,
    gate: usize,
    /// Whether it leads from the place to the transition.
    takes: bool,
    tokens: u32,
    blocks: bool,
}

/// Places, transitions and arcs, with the tokens as they are now.
#[derive(Clone, Debug, PartialEq)]
pub struct PetriNet {
    places: Vec<NetPlace>,
    gates: Vec<NetTransition>,
    ways: Vec<Way>,
    now: Vec<u32>,
}

impl PetriNet {
    /// Checks a net.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] above [`MOST_PLACES`] or [`MOST_ARCS`],
    /// [`ModelError::DuplicateId`] for an identity that two of its places and transitions have,
    /// [`ModelError::UnknownId`] for an arc whose end is not there or that does not lead between a
    /// place and a transition, [`ModelError::NonFinite`] for a place on the sheet that is no
    /// number, and [`ModelError::InvalidDomain`] for an arc without tokens, one that blocks and leads
    /// to a place, and more tokens than there is room for.
    pub fn new(
        places: Vec<NetPlace>,
        gates: Vec<NetTransition>,
        arcs: &[NetArc],
    ) -> Result<PetriNet, ModelError> {
        if places.len().saturating_add(gates.len()) > MOST_PLACES {
            return Err(ModelError::LimitExceeded { limit: "places" });
        }
        if arcs.len() > MOST_ARCS {
            return Err(ModelError::LimitExceeded { limit: "arcs" });
        }
        let mut by_id = BTreeMap::new();
        let all = places.iter().map(|p| (&p.id, p.place));
        let all = all.chain(gates.iter().map(|g| (&g.id, g.place)));
        for (index, (id, place)) in all.enumerate() {
            if place.is_some_and(|p| p.iter().any(|v| !v.is_finite())) {
                return Err(ModelError::NonFinite { index });
            }
            if by_id.insert(id.clone(), index).is_some() {
                return Err(ModelError::DuplicateId { id: id.clone() });
            }
        }
        if places.iter().any(|p| p.room.is_some_and(|r| r < p.tokens)) {
            return Err(ModelError::InvalidDomain);
        }
        let unknown = |id: &Id| ModelError::UnknownId { id: id.clone() };
        let mut ways = Vec::with_capacity(arcs.len());
        for arc in arcs {
            let from = *by_id.get(&arc.from).ok_or_else(|| unknown(&arc.from))?;
            let to = *by_id.get(&arc.to).ok_or_else(|| unknown(&arc.to))?;
            let count = places.len();
            let (place, gate, takes) = match (from < count, to < count) {
                (true, false) => (from, to - count, true),
                (false, true) => (to, from - count, false),
                _ => return Err(unknown(&arc.to)),
            };
            if arc.tokens == 0 || (arc.blocks && !takes) {
                return Err(ModelError::InvalidDomain);
            }
            ways.push(Way {
                place,
                gate,
                takes,
                tokens: arc.tokens,
                blocks: arc.blocks,
            });
        }
        let now = places.iter().map(|p| p.tokens).collect();
        Ok(PetriNet {
            places,
            gates,
            ways,
            now,
        })
    }

    /// Its transitions, in the order of the host.
    pub fn transitions(&self) -> &[NetTransition] {
        &self.gates
    }

    /// The tokens of a place now.
    pub fn tokens(&self, place: &Id) -> Option<u32> {
        let at = self.places.iter().position(|p| p.id == *place)?;
        Some(self.now[at])
    }

    /// Puts the tokens back as they were at first.
    pub fn restart(&mut self) {
        self.now = self.places.iter().map(|p| p.tokens).collect();
    }

    /// The tokens after a transition has fired; none where it cannot.
    fn after(&self, gate: usize) -> Option<Vec<u32>> {
        let mut now = self.now.clone();
        let own = || self.ways.iter().filter(|w| w.gate == gate);
        for way in own().filter(|w| w.takes) {
            if way.blocks {
                if self.now[way.place] > 0 {
                    return None;
                }
            } else {
                now[way.place] = now[way.place].checked_sub(way.tokens)?;
            }
        }
        for way in own().filter(|w| !w.takes) {
            now[way.place] = now[way.place].checked_add(way.tokens)?;
        }
        let full = |(p, n): (&NetPlace, &u32)| p.room.is_some_and(|room| *n > room);
        (!self.places.iter().zip(&now).any(full)).then_some(now)
    }

    /// The transitions that can fire now.
    pub fn enabled(&self) -> impl Iterator<Item = &Id> {
        let gates = self.gates.iter().enumerate();
        gates.filter_map(|(at, gate)| self.after(at).map(|_| &gate.id))
    }

    /// Lets a transition fire. `false` if it cannot, or is not there.
    pub fn fire(&mut self, gate: &Id) -> bool {
        let at = self.gates.iter().position(|g| g.id == *gate);
        match at.and_then(|at| self.after(at)) {
            Some(now) => {
                self.now = now;
                true
            }
            None => false,
        }
    }

    /// The names of the places that a transition is tied to in one way.
    fn names(&self, gate: usize, pen: &Sketch<'_>, fits: impl Fn(&Way) -> bool) -> String {
        let own = self.ways.iter().filter(|w| w.gate == gate && fits(w));
        let named = own.map(|way| {
            let name = self.places[way.place].name.as_str();
            if way.tokens == 1 {
                return name.to_owned();
            }
            let count = way.tokens.to_string();
            pen.words("{count} from {name}", &[("count", &count), ("name", name)])
        });
        named.collect::<Vec<_>>().join(", ")
    }

    fn gate_detail(&self, gate: usize, can: bool, pen: &Sketch<'_>) -> String {
        let mut said = vec![pen.words(if can { "can fire" } else { "cannot fire" }, &[])];
        for (words, names) in [
            (
                "takes from {names}",
                self.names(gate, pen, |w| w.takes && !w.blocks),
            ),
            (
                "needs {names} to be empty",
                self.names(gate, pen, |w| w.blocks),
            ),
            ("gives to {names}", self.names(gate, pen, |w| !w.takes)),
        ] {
            if !names.is_empty() {
                said.push(pen.words(words, &[("names", &names)]));
            }
        }
        said.join("; ")
    }

    fn place_detail(&self, at: usize, pen: &Sketch<'_>) -> String {
        let count = self.now[at].to_string();
        let mut said = match self.now[at] {
            0 => pen.words("no token", &[]),
            1 => pen.words("one token", &[]),
            _ => pen.words("{count} tokens", &[("count", &count)]),
        };
        if let Some(room) = self.places[at].room {
            let room = room.to_string();
            said.push_str("; ");
            said.push_str(&pen.words("room for {count}", &[("count", &room)]));
        }
        said
    }
}

/// Where the tokens of a place stand from its middle: on lines of one, two or three.
fn dots(count: u32) -> Vec<[f32; 2]> {
    let rows: &[u32] = match count {
        0 => &[],
        1 => &[1],
        2 => &[2],
        3 => &[1, 2],
        4 => &[2, 2],
        5 => &[2, 1, 2],
        6 => &[3, 3],
        7 => &[2, 3, 2],
        8 => &[3, 2, 3],
        _ => &[3, 3, 3],
    };
    let step = TOKEN * 2.6;
    let mut out = Vec::new();
    for (row, count) in rows.iter().enumerate() {
        let y = (row as f32 - (rows.len() as f32 - 1.0) / 2.0) * step;
        for column in 0..*count {
            out.push([(column as f32 - (*count as f32 - 1.0) / 2.0) * step, y]);
        }
    }
    out
}

impl PetriNet {
    /// How much there is of each, for those who do not see the drawing.
    fn summary(&self, pen: &Sketch<'_>) -> String {
        let tokens: u64 = self.now.iter().map(|n| u64::from(*n)).sum();
        let values = [
            ("places", self.places.len().to_string()),
            ("transitions", self.gates.len().to_string()),
            ("tokens", tokens.to_string()),
        ];
        let values = values
            .each_ref()
            .map(|(name, value)| (*name, value.as_str()));
        let said = "Places: {places}, transitions: {transitions}, tokens: {tokens}";
        pen.words(said, &values)
    }
}

impl Picture for PetriNet {
    fn sketch(&self, pen: &mut Sketch<'_>) {
        let space = pen.spacing();
        let radius = space.node * 0.65;
        let side = space.node * 0.42;
        let forms = std::iter::repeat_n(Form::Disc(radius), self.places.len());
        let forms: Vec<_> = forms
            .chain(std::iter::repeat_n(Form::Rect([side; 2]), self.gates.len()))
            .collect();
        let count = self.places.len();
        let links = self.ways.iter().map(|way| {
            let (place, gate) = (way.place, count + way.gate);
            let tip = if way.blocks { Tip::Ring } else { Tip::Arrow };
            Link {
                ends: if way.takes {
                    [place, gate]
                } else {
                    [gate, place]
                },
                words: if way.tokens == 1 {
                    String::new()
                } else {
                    way.tokens.to_string()
                },
                stroke: Stroke::new(Tone::Ink, Weight::Line).tip(tip),
                tone: Tone::Ink,
            }
        });
        let links: Vec<Link> = links.collect();
        let given = self.places.iter().map(|p| p.place);
        let given = completed(given.chain(self.gates.iter().map(|g| g.place)));
        // The input was checked, and its limits are below those of the arrangement.
        let Ok(nodes) = places(&given, &forms, &links, pen) else {
            return;
        };
        if given.iter().all(Option::is_some) {
            let unit = pitch(&forms, &links, pen);
            let ids = self.places.iter().map(|p| &p.id);
            for id in ids.chain(self.gates.iter().map(|g| &g.id)) {
                pen.movable(id, unit, STEP);
            }
        }
        let mut ways = Ways::new(&nodes);
        let lines = ways.lead(&links);
        draw(&links, &lines, &nodes, pen);
        let (held, gates) = nodes.split_at(count);
        for (at, (place, node)) in self.places.iter().zip(held).enumerate() {
            let [x, y] = node.at;
            pen.circle(node.at, radius, Paint::node(Tone::Series(0)));
            if self.now[at] <= DOTS {
                for [dx, dy] in dots(self.now[at]) {
                    pen.circle([x + dx, y + dy], TOKEN, Paint::full(Tone::Ink));
                }
            } else {
                let words = self.now[at].to_string();
                pen.text(node.at, Anchor::Middle, &words, Type::Label, Tone::Ink);
            }
            let (side, way) = ways.side(at);
            pen.text(
                node.form.point(node.at, way),
                side,
                &place.name,
                Type::Small,
                Tone::Ink,
            );
            let detail = self.place_detail(at, pen);
            pen.part(
                &place.id,
                place.name.clone(),
                detail,
                Area::Disc(node.at, radius),
            );
        }
        for (at, (gate, node)) in self.gates.iter().zip(gates).enumerate() {
            let can = self.after(at).is_some();
            let area = node.form.area(node.at);
            let rect = area.bounds();
            // What can fire is filled, so that the color is not the only sign.
            let paint = if can {
                Paint::full(Tone::Series(1)).with(Stroke::new(Tone::Series(1), Weight::Outline))
            } else {
                Paint::node(Tone::Quiet)
            };
            pen.rect(rect, 2.0, paint);
            let (beside, way) = ways.side(count + at);
            let tone = if can { Tone::Ink } else { Tone::Quiet };
            pen.text(
                node.form.point(node.at, way),
                beside,
                &gate.name,
                Type::Small,
                tone,
            );
            let detail = self.gate_detail(at, can, pen);
            pen.part(&gate.id, gate.name.clone(), detail, area);
        }
        pen.summarize(self.summary(pen));
    }
}
