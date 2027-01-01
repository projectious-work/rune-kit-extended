//! Logic diagrams: gates, blocks such as flip-flops, their signals and the values on them
//! (`circuit-drawings`).
//!
//! The host names the parts and which signal each input takes. Places and wires follow from that, so
//! that a circuit needs no coordinates.

use std::collections::{BTreeMap, BTreeSet};

use crate::model::base::{Id, ModelError};

mod arrange;
mod look;
mod route;
#[cfg(test)]
mod tests;
mod text;

/// The most parts of a [`Logic`].
pub const MOST_LOGIC_PARTS: usize = 400;
/// The most inputs of all parts of a [`Logic`] together.
pub const MOST_LOGIC_LINKS: usize = 2_000;
/// The last column of a [`Logic`] in which a part can stand.
pub const FARTHEST_LOGIC_COLUMN: usize = 60;
/// How far up and down a part of a [`Logic`] can stand.
pub const FARTHEST_LOGIC_ROW: f32 = 400.0;

/// A signal that an input takes: the output of a part, or a named output of a block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signal {
    part: Id,
    output: Option<String>,
    inverted: bool,
}

impl Signal {
    /// The only output, or the first one, of a part.
    pub fn of(part: impl Into<String>) -> Signal {
        Signal {
            part: Id::new(part),
            output: None,
            inverted: false,
        }
    }

    /// The output of a block with this name.
    #[must_use]
    pub fn output(mut self, name: impl Into<String>) -> Signal {
        self.output = Some(name.into());
        self
    }

    /// Turned around at the input, which shows a small circle.
    #[must_use]
    pub fn inverted(mut self) -> Signal {
        self.inverted = !self.inverted;
        self
    }

    /// The part that it comes from.
    pub fn part(&self) -> &Id {
        &self.part
    }

    /// Whether the input turns it around.
    pub fn is_inverted(&self) -> bool {
        self.inverted
    }
}

impl From<&str> for Signal {
    fn from(part: &str) -> Signal {
        Signal::of(part)
    }
}

/// What a gate does with its inputs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum GateKind {
    /// 1 if all inputs are 1.
    And,
    /// The opposite of [`GateKind::And`].
    Nand,
    /// 1 if at least one input is 1.
    Or,
    /// The opposite of [`GateKind::Or`].
    Nor,
    /// 1 if an odd number of inputs is 1.
    Xor,
    /// The opposite of [`GateKind::Xor`].
    Xnor,
    /// The opposite of its input.
    Not,
    /// Its input.
    Buffer,
}

impl GateKind {
    /// Every kind.
    pub const ALL: [GateKind; 8] = [
        GateKind::And,
        GateKind::Nand,
        GateKind::Or,
        GateKind::Nor,
        GateKind::Xor,
        GateKind::Xnor,
        GateKind::Not,
        GateKind::Buffer,
    ];

    /// Whether its output shows the small circle of a negation.
    pub fn is_negated(self) -> bool {
        matches!(
            self,
            GateKind::Nand | GateKind::Nor | GateKind::Xnor | GateKind::Not
        )
    }

    /// The output for these inputs; `None` stands for a value that is not known, as that of a gate
    /// without inputs is.
    pub fn output(self, inputs: impl IntoIterator<Item = Option<bool>>) -> Option<bool> {
        let mut inputs = inputs.into_iter().peekable();
        inputs.peek()?;
        let plain = match self {
            GateKind::And | GateKind::Nand => decided(inputs, false),
            GateKind::Or | GateKind::Nor => decided(inputs, true),
            GateKind::Xor | GateKind::Xnor => {
                inputs.try_fold(false, |sum, value| value.map(|value| sum ^ value))
            }
            GateKind::Not | GateKind::Buffer => inputs.next().flatten(),
        };
        plain.map(|value| value ^ self.is_negated())
    }
}

/// `by` as soon as one input has that value, its opposite if all have that one.
fn decided(inputs: impl Iterator<Item = Option<bool>>, by: bool) -> Option<bool> {
    let mut all = Some(!by);
    for input in inputs {
        if input == Some(by) {
            return Some(by);
        }
        all = all.and(input);
    }
    all
}

/// What a part of a [`Logic`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LogicKind {
    /// A signal that comes from outside.
    Input,
    /// A signal that leaves the circuit.
    Output,
    /// A gate.
    Gate(GateKind),
    /// A box with named inputs and outputs, such as a flip-flop.
    Block,
}

/// One part of a [`Logic`].
#[derive(Clone, Debug, PartialEq)]
pub struct LogicPart {
    id: Id,
    name: String,
    kind: LogicKind,
    inputs: Vec<Signal>,
    input_names: Vec<String>,
    output_names: Vec<String>,
    held: Vec<Option<bool>>,
    /// The column and the row that the host gave it.
    place: Option<[f32; 2]>,
}

impl LogicPart {
    fn new(id: impl Into<String>, kind: LogicKind, inputs: Vec<Signal>) -> LogicPart {
        LogicPart {
            id: Id::new(id),
            name: String::new(),
            kind,
            inputs,
            input_names: Vec::new(),
            output_names: Vec::new(),
            held: Vec::new(),
            place: None,
        }
    }

    /// A signal from outside, which the drawing shows at the left.
    pub fn input(id: impl Into<String>, name: impl Into<String>) -> LogicPart {
        LogicPart::new(id, LogicKind::Input, Vec::new())
            .named(name)
            .holding([None])
    }

    /// A signal that leaves the circuit at the right.
    pub fn output(
        id: impl Into<String>,
        name: impl Into<String>,
        signal: impl Into<Signal>,
    ) -> LogicPart {
        LogicPart::new(id, LogicKind::Output, vec![signal.into()]).named(name)
    }

    /// A gate. [`GateKind::Not`] and [`GateKind::Buffer`] take the first signal only.
    pub fn gate<S: Into<Signal>>(
        id: impl Into<String>,
        kind: GateKind,
        inputs: impl IntoIterator<Item = S>,
    ) -> LogicPart {
        let most = match kind {
            GateKind::Not | GateKind::Buffer => 1,
            _ => usize::MAX,
        };
        let inputs = inputs.into_iter().take(most).map(Into::into).collect();
        LogicPart::new(id, LogicKind::Gate(kind), inputs)
    }

    /// A box with named inputs, each with its signal, and named outputs. What it does stays with the
    /// host: see [`LogicPart::holding`].
    pub fn block<N: Into<String>, S: Into<Signal>, O: Into<String>>(
        id: impl Into<String>,
        name: impl Into<String>,
        inputs: impl IntoIterator<Item = (N, S)>,
        outputs: impl IntoIterator<Item = O>,
    ) -> LogicPart {
        let (names, signals) = inputs
            .into_iter()
            .map(|(name, signal)| (name.into(), signal.into()))
            .unzip();
        let mut part = LogicPart::new(id, LogicKind::Block, signals).named(name);
        part.input_names = names;
        part.output_names = outputs.into_iter().map(Into::into).collect();
        part.held = vec![None; part.output_names.len()];
        part
    }

    /// Its name, which stands beside it.
    #[must_use]
    pub fn named(mut self, name: impl Into<String>) -> LogicPart {
        self.name = name.into();
        self
    }

    /// The values that an input has or that the outputs of a block have, in their order.
    #[must_use]
    pub fn holding<V: Into<Option<bool>>>(
        mut self,
        values: impl IntoIterator<Item = V>,
    ) -> LogicPart {
        let outputs = match self.kind {
            LogicKind::Input => 1,
            LogicKind::Block => self.output_names.len(),
            _ => 0,
        };
        self.held = values.into_iter().take(outputs).map(Into::into).collect();
        self.held.resize(outputs, None);
        self
    }

    /// Puts it in this column and this row; the other parts stay where they are (`drag-parts`). The
    /// columns are counted from 0 at the left, where the signals from outside stand, and a part that
    /// takes a signal begins at 1. The rows are half as far apart as two inputs of a gate, with half
    /// ones between them, and row 0 is that of the topmost part as it stands without any place. What
    /// lies beyond [`FARTHEST_LOGIC_COLUMN`] or [`FARTHEST_LOGIC_ROW`] goes to there.
    #[must_use]
    pub fn at(mut self, column: usize, row: f32) -> LogicPart {
        self.set_place(Some([column.min(FARTHEST_LOGIC_COLUMN) as f32, row]));
        self
    }

    fn set_place(&mut self, place: Option<[f32; 2]>) {
        let place = place.filter(|place| place.iter().all(|v| v.is_finite()));
        self.place = place.map(|[column, row]| {
            let row = (row * 2.0).round() / 2.0;
            [
                column.round().clamp(0.0, FARTHEST_LOGIC_COLUMN as f32),
                row.clamp(-FARTHEST_LOGIC_ROW, FARTHEST_LOGIC_ROW),
            ]
        });
    }

    /// The column and the row that it was given; `None` where they follow from the signals.
    pub fn place(&self) -> Option<[f32; 2]> {
        self.place
    }

    /// Its identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// Its name; empty if it has none.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// What it is.
    pub fn kind(&self) -> LogicKind {
        self.kind
    }

    /// The signals that it takes.
    pub fn inputs(&self) -> &[Signal] {
        &self.inputs
    }

    /// The names of a block's inputs.
    pub fn input_names(&self) -> &[String] {
        &self.input_names
    }

    /// The names of a block's outputs.
    pub fn output_names(&self) -> &[String] {
        &self.output_names
    }

    fn outputs(&self) -> usize {
        match self.kind {
            LogicKind::Output => 0,
            LogicKind::Block => self.output_names.len(),
            LogicKind::Input | LogicKind::Gate(_) => 1,
        }
    }
}

/// How gates look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Norm {
    /// Rectangles with a sign, after IEC 60617.
    #[default]
    Iec,
    /// The curved shapes that are usual in the United States.
    Us,
}

/// A logic diagram.
///
/// The value of every signal is known as far as the inputs decide it. Gates that feed back into each
/// other, such as those of a latch, keep their values when the inputs no longer decide them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Logic {
    parts: Vec<LogicPart>,
    by_id: BTreeMap<Id, usize>,
    /// The number of the first signal of each part.
    first: Vec<usize>,
    /// Which part each signal comes from.
    source: Vec<usize>,
    /// The signal of each input of each part.
    links: Vec<Vec<usize>>,
    values: Vec<Option<bool>>,
    norm: Norm,
}

impl Logic {
    /// Checks the parts and works out their values.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] above [`MOST_LOGIC_PARTS`] or [`MOST_LOGIC_LINKS`],
    /// [`ModelError::DuplicateId`] for an identity that two parts have or a name that two outputs of a
    /// block have, and [`ModelError::UnknownId`] for a signal of a part or of an output that is not
    /// there.
    pub fn new(parts: Vec<LogicPart>) -> Result<Logic, ModelError> {
        if parts.len() > MOST_LOGIC_PARTS {
            return Err(ModelError::LimitExceeded {
                limit: "logic_parts",
            });
        }
        let pins = |part: &LogicPart| part.inputs.len() + part.outputs();
        if parts.iter().map(pins).sum::<usize>() > MOST_LOGIC_LINKS {
            return Err(ModelError::LimitExceeded {
                limit: "logic_links",
            });
        }
        let (mut by_id, mut first, mut source) = (BTreeMap::new(), Vec::new(), Vec::new());
        for (at, part) in parts.iter().enumerate() {
            if by_id.insert(part.id.clone(), at).is_some() {
                let id = part.id.clone();
                return Err(ModelError::DuplicateId { id });
            }
            let mut names = BTreeSet::new();
            if let Some(name) = part.output_names.iter().find(|name| !names.insert(*name)) {
                let id = Id::new(name.as_str());
                return Err(ModelError::DuplicateId { id });
            }
            first.push(source.len());
            source.resize(source.len() + part.outputs(), at);
        }
        let number = |signal: &Signal| {
            let at = *by_id.get(&signal.part)?;
            let output = match &signal.output {
                None => 0,
                Some(name) => parts[at].output_names.iter().position(|o| o == name)?,
            };
            (output < parts[at].outputs()).then(|| first[at] + output)
        };
        let mut links = Vec::with_capacity(parts.len());
        for part in &parts {
            let signals = part.inputs.iter().map(|signal| {
                let id = signal.part.clone();
                number(signal).ok_or(ModelError::UnknownId { id })
            });
            links.push(signals.collect::<Result<Vec<_>, _>>()?);
        }
        let mut logic = Logic {
            values: vec![None; source.len()],
            parts,
            by_id,
            first,
            source,
            links,
            norm: Norm::default(),
        };
        logic.settle();
        Ok(logic)
    }

    /// How the gates look.
    #[must_use]
    pub fn norm(mut self, norm: Norm) -> Logic {
        self.norm = norm;
        self
    }

    /// Changes how the gates look.
    pub fn set_norm(&mut self, norm: Norm) {
        self.norm = norm;
    }

    /// How the gates look now.
    pub fn current_norm(&self) -> Norm {
        self.norm
    }

    /// Its parts, in the host's order.
    pub fn parts(&self) -> &[LogicPart] {
        &self.parts
    }

    /// The part with this identity.
    pub fn part(&self, id: &Id) -> Option<&LogicPart> {
        self.by_id.get(id).map(|at| &self.parts[*at])
    }

    /// Gives an input its value, or the outputs of a block their values, and works out the others.
    /// Returns whether there is such a part.
    pub fn set(&mut self, id: &Id, values: &[Option<bool>]) -> bool {
        let Some(part) = self.by_id.get(id).map(|at| &mut self.parts[*at]) else {
            return false;
        };
        if part.held.is_empty() {
            return false;
        }
        for (held, value) in part.held.iter_mut().zip(values) {
            *held = *value;
        }
        self.settle();
        true
    }

    /// Turns an input around; one without a value becomes 1. Returns whether there is such an input.
    pub fn toggle(&mut self, id: &Id) -> bool {
        let input = self.part(id).filter(|part| part.kind == LogicKind::Input);
        let Some(value) = input.map(|part| part.held[0]) else {
            return false;
        };
        self.set(id, &[Some(value != Some(true))])
    }

    /// Puts a part in a column and a row, or back to where its signals lead it: see [`LogicPart::at`].
    /// The values stay, also those of gates that feed back. Returns whether there is such a part.
    pub fn set_place(&mut self, id: &Id, place: Option<[f32; 2]>) -> bool {
        let Some(at) = self.by_id.get(id) else {
            return false;
        };
        self.parts[*at].set_place(place);
        true
    }

    /// The value at the output of a part, or at the input of an [`LogicKind::Output`]; for a block
    /// that of its first output. `None` if it is not known or there is no such part.
    pub fn value(&self, id: &Id) -> Option<bool> {
        let at = *self.by_id.get(id)?;
        match self.parts[at].kind {
            LogicKind::Output => self.taken(at, 0),
            _ if self.parts[at].outputs() == 0 => None,
            _ => self.values[self.first[at]],
        }
    }

    /// The value that input `pin` of a part takes, after its negation.
    fn taken(&self, at: usize, pin: usize) -> Option<bool> {
        let value = self.values[self.links[at][pin]]?;
        Some(value ^ self.parts[at].inputs[pin].inverted)
    }

    /// Works out the values from those before. If they do not come to rest, only what the inputs
    /// decide is known.
    fn settle(&mut self) {
        if !self.rest() {
            self.values.fill(None);
            // From nothing known, a value only ever becomes known, so that this comes to rest.
            self.rest();
        }
    }

    fn rest(&mut self) -> bool {
        for _ in 0..=self.parts.len() + 1 {
            let mut moved = false;
            for at in 0..self.parts.len() {
                for output in 0..self.parts[at].outputs() {
                    let value = match self.parts[at].kind {
                        LogicKind::Gate(kind) => {
                            kind.output((0..self.links[at].len()).map(|pin| self.taken(at, pin)))
                        }
                        _ => self.parts[at].held[output],
                    };
                    moved |= self.values[self.first[at] + output] != value;
                    self.values[self.first[at] + output] = value;
                }
            }
            if !moved {
                return true;
            }
        }
        false
    }
}
