//! Quantum circuits: wires, the steps that act on them, and what frames and joins them
//! (`quantum-circuits`).
//!
//! The host lists the steps in the order in which they happen. Each one moves as far to the left as
//! its wires allow, so that steps that do not touch each other stand in one column. Nothing is
//! simulated.

use std::collections::BTreeMap;

use super::Tone;
use crate::model::base::{Id, ModelError};

mod arrange;
mod look;
#[cfg(test)]
mod tests;
mod text;

/// The most wires of a [`QuantumCircuit`].
pub const MOST_QUANTUM_WIRES: usize = 100;
/// The most steps of a [`QuantumCircuit`].
pub const MOST_QUANTUM_STEPS: usize = 2_000;
/// The most wires of all steps of a [`QuantumCircuit`] together: those that they act on, their
/// controls, those that run through a box, and all of them where steps are left out.
pub const MOST_QUANTUM_LINKS: usize = 8_000;
/// The most frames, and the most brackets, of a [`QuantumCircuit`].
pub const MOST_QUANTUM_FRAMES: usize = 200;

/// What a wire carries at a place of the circuit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Carries {
    /// Qubits: one line.
    Qubits,
    /// Classical bits, such as a result: two lines.
    Bits,
    /// Nothing: no line. Only a prepared state can follow.
    Nothing,
}

/// A wire of a [`QuantumCircuit`].
#[derive(Clone, Debug, PartialEq)]
pub struct QuantumWire {
    id: Id,
    name: String,
    end: String,
    many: String,
    start: Carries,
    omitted: bool,
}

impl QuantumWire {
    fn new(id: impl Into<String>, name: impl Into<String>, start: Carries) -> QuantumWire {
        QuantumWire {
            id: Id::new(id),
            name: name.into(),
            end: String::new(),
            many: String::new(),
            start,
            omitted: false,
        }
    }

    /// A wire for a qubit, with the name or the state that stands before it, such as `|0⟩`.
    pub fn qubit(id: impl Into<String>, name: impl Into<String>) -> QuantumWire {
        QuantumWire::new(id, name, Carries::Qubits)
    }

    /// A wire for a classical bit, which measurements can write to.
    pub fn bit(id: impl Into<String>, name: impl Into<String>) -> QuantumWire {
        QuantumWire::new(id, name, Carries::Bits)
    }

    /// Dots in place of wires that are left out. No step can act on them.
    pub fn omitted(id: impl Into<String>) -> QuantumWire {
        QuantumWire {
            omitted: true,
            ..QuantumWire::new(id, "", Carries::Nothing)
        }
    }

    /// The text behind its end, such as the state that comes out.
    #[must_use]
    pub fn ending(mut self, text: impl Into<String>) -> QuantumWire {
        self.end = text.into();
        self
    }

    /// Stands for several wires; a stroke through it shows how many, such as `n`.
    #[must_use]
    pub fn many(mut self, count: impl Into<String>) -> QuantumWire {
        self.many = count.into();
        self
    }

    /// Begins only where a state is prepared on it.
    #[must_use]
    pub fn later(mut self) -> QuantumWire {
        self.start = Carries::Nothing;
        self
    }

    /// Its identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// Its name; may be empty.
    pub fn name(&self) -> &str {
        &self.name
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    Gate,
    Not,
    Phase,
    Swap,
    Measure,
    Prepare,
    Discard,
    Slice,
    Omitted,
}

impl Act {
    /// Whether it reaches over all wires without acting on one.
    fn is_across(self) -> bool {
        matches!(self, Act::Slice | Act::Omitted)
    }
}

/// A step of a [`QuantumCircuit`].
#[derive(Clone, Debug, PartialEq)]
pub struct QuantumStep {
    id: Id,
    act: Act,
    name: String,
    note: String,
    on: Vec<Id>,
    /// The wires that control it, and whether they do so with 1.
    controls: Vec<(Id, bool)>,
    into: Option<Id>,
    inputs: Vec<String>,
    outputs: Vec<String>,
    tone: Tone,
}

fn ids(wires: impl IntoIterator<Item = impl Into<String>>) -> Vec<Id> {
    // One more than a circuit may have is enough to refuse it.
    let wires = wires.into_iter().take(MOST_QUANTUM_LINKS + 1);
    wires.map(Id::new).collect()
}

impl QuantumStep {
    fn new(id: impl Into<String>, act: Act, name: impl Into<String>, on: Vec<Id>) -> QuantumStep {
        QuantumStep {
            id: Id::new(id),
            act,
            name: name.into(),
            note: String::new(),
            on,
            controls: Vec::new(),
            into: None,
            inputs: Vec::new(),
            outputs: Vec::new(),
            tone: Tone::Ink,
        }
    }

    /// A gate: a box with a name over its wires. A wire between them that it does not act on runs
    /// through the box.
    pub fn gate(
        id: impl Into<String>,
        name: impl Into<String>,
        wires: impl IntoIterator<Item = impl Into<String>>,
    ) -> QuantumStep {
        QuantumStep::new(id, Act::Gate, name, ids(wires))
    }

    /// A NOT, drawn as a plus in a circle on each of its wires; with a control it is the CNOT.
    pub fn not(
        id: impl Into<String>,
        wires: impl IntoIterator<Item = impl Into<String>>,
    ) -> QuantumStep {
        QuantumStep::new(id, Act::Not, "", ids(wires))
    }

    /// A phase: a dot, with its angle beside it. Without an angle and with a control it is the
    /// controlled Z.
    pub fn phase(
        id: impl Into<String>,
        angle: impl Into<String>,
        wire: impl Into<String>,
    ) -> QuantumStep {
        QuantumStep::new(id, Act::Phase, angle, ids([wire]))
    }

    /// Two wires change places.
    pub fn swap(
        id: impl Into<String>,
        one: impl Into<String>,
        other: impl Into<String>,
    ) -> QuantumStep {
        let on = vec![Id::new(one), Id::new(other)];
        QuantumStep::new(id, Act::Swap, "", on)
    }

    /// A measurement. Its wires carry bits from here on, unless the result goes
    /// [into](QuantumStep::into_bit) another wire.
    pub fn measure(
        id: impl Into<String>,
        wires: impl IntoIterator<Item = impl Into<String>>,
    ) -> QuantumStep {
        QuantumStep::new(id, Act::Measure, "", ids(wires))
    }

    /// A state that a wire has from here on, whatever it carried before.
    pub fn prepare(
        id: impl Into<String>,
        state: impl Into<String>,
        wire: impl Into<String>,
    ) -> QuantumStep {
        QuantumStep::new(id, Act::Prepare, state, ids([wire]))
    }

    /// A wire ends here, because nobody looks at it any more.
    pub fn discard(id: impl Into<String>, wire: impl Into<String>) -> QuantumStep {
        QuantumStep::new(id, Act::Discard, "", ids([wire]))
    }

    /// A dashed line across all wires, with a name above it. No step moves past it.
    pub fn slice(id: impl Into<String>, name: impl Into<String>) -> QuantumStep {
        QuantumStep::new(id, Act::Slice, name, Vec::new())
    }

    /// Dots on all wires in place of steps that are left out.
    pub fn omitted(id: impl Into<String>) -> QuantumStep {
        QuantumStep::new(id, Act::Omitted, "", Vec::new())
    }

    /// Acts only where these wires are 1; a filled dot stands on each. A wire with bits is joined by
    /// two lines.
    #[must_use]
    pub fn controlled_by(
        mut self,
        wires: impl IntoIterator<Item = impl Into<String>>,
    ) -> QuantumStep {
        let more = ids(wires).into_iter().map(|wire| (wire, true));
        self.controls.extend(more);
        self
    }

    /// Acts only where these wires are 0; an open dot stands on each.
    #[must_use]
    pub fn controlled_by_zero(
        mut self,
        wires: impl IntoIterator<Item = impl Into<String>>,
    ) -> QuantumStep {
        let more = ids(wires).into_iter().map(|wire| (wire, false));
        self.controls.extend(more);
        self
    }

    /// Writes the result of a measurement to a wire with bits; the measured wires keep carrying
    /// qubits.
    #[must_use]
    pub fn into_bit(mut self, wire: impl Into<String>) -> QuantumStep {
        self.into = Some(Id::new(wire));
        self
    }

    /// Texts within a gate beside its wires, in the order of these: what goes in and what comes
    /// out. An empty text leaves a place free.
    #[must_use]
    pub fn ports(
        mut self,
        inputs: impl IntoIterator<Item = impl Into<String>>,
        outputs: impl IntoIterator<Item = impl Into<String>>,
    ) -> QuantumStep {
        let most = self.on.len();
        self.inputs = inputs.into_iter().take(most).map(Into::into).collect();
        self.outputs = outputs.into_iter().take(most).map(Into::into).collect();
        self
    }

    /// A small text above it.
    #[must_use]
    pub fn noted(mut self, note: impl Into<String>) -> QuantumStep {
        self.note = note.into();
        self
    }

    /// A color that makes it stand out.
    #[must_use]
    pub fn tone(mut self, tone: Tone) -> QuantumStep {
        self.tone = tone;
        self
    }

    /// Its identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// Its name; may be empty.
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// A frame with a name around steps that belong together.
#[derive(Clone, Debug, PartialEq)]
pub struct QuantumFrame {
    id: Id,
    name: String,
    first: Id,
    last: Id,
    tone: Tone,
}

impl QuantumFrame {
    /// Around the steps from the first to the last of these two, in the order of the host.
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        first: impl Into<String>,
        last: impl Into<String>,
    ) -> QuantumFrame {
        QuantumFrame {
            id: Id::new(id),
            name: name.into(),
            first: Id::new(first),
            last: Id::new(last),
            tone: Tone::Ink,
        }
    }

    /// Its color.
    #[must_use]
    pub fn tone(mut self, tone: Tone) -> QuantumFrame {
        self.tone = tone;
        self
    }
}

/// A curly bracket with a name that joins neighboring wires at one of their ends.
#[derive(Clone, Debug, PartialEq)]
pub struct QuantumBracket {
    name: String,
    wires: [Id; 2],
    after: bool,
}

impl QuantumBracket {
    /// Before the wires from one to another.
    pub fn before(
        name: impl Into<String>,
        from: impl Into<String>,
        to: impl Into<String>,
    ) -> QuantumBracket {
        QuantumBracket {
            name: name.into(),
            wires: [Id::new(from), Id::new(to)],
            after: false,
        }
    }

    /// Behind the wires from one to another.
    pub fn after(
        name: impl Into<String>,
        from: impl Into<String>,
        to: impl Into<String>,
    ) -> QuantumBracket {
        QuantumBracket {
            after: true,
            ..QuantumBracket::before(name, from, to)
        }
    }
}

/// A quantum circuit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuantumCircuit {
    wires: Vec<QuantumWire>,
    steps: Vec<QuantumStep>,
    frames: Vec<QuantumFrame>,
    brackets: Vec<(QuantumBracket, [usize; 2])>,
    rows: BTreeMap<Id, usize>,
    by_id: BTreeMap<Id, usize>,
    plan: arrange::Plan,
    formulas: bool,
}

impl QuantumCircuit {
    /// Checks the wires, from above to below, and the steps in the order in which they happen.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] above [`MOST_QUANTUM_WIRES`], [`MOST_QUANTUM_STEPS`] or
    /// [`MOST_QUANTUM_LINKS`], [`ModelError::DuplicateId`] for an identity that two of them have,
    /// [`ModelError::UnknownId`] for a wire that is not there, and [`ModelError::InvalidDomain`] for
    /// a step without a wire, one that names a wire twice, acts on a wire that carries nothing, has
    /// controls although it cannot have any, or writes a result to a wire without bits.
    pub fn new(
        wires: Vec<QuantumWire>,
        steps: Vec<QuantumStep>,
    ) -> Result<QuantumCircuit, ModelError> {
        let limit = |limit| Err(ModelError::LimitExceeded { limit });
        if wires.len() > MOST_QUANTUM_WIRES {
            return limit("quantum_wires");
        }
        if steps.len() > MOST_QUANTUM_STEPS {
            return limit("quantum_steps");
        }
        let links = steps.iter().map(|step| step.on.len() + step.controls.len());
        if links.fold(0, usize::saturating_add) > MOST_QUANTUM_LINKS {
            return limit("quantum_links");
        }
        let mut rows = BTreeMap::new();
        for (row, wire) in wires.iter().enumerate() {
            if rows.insert(wire.id.clone(), row).is_some() {
                let id = wire.id.clone();
                return Err(ModelError::DuplicateId { id });
            }
        }
        let mut by_id = BTreeMap::new();
        for (at, step) in steps.iter().enumerate() {
            if rows.contains_key(&step.id) || by_id.insert(step.id.clone(), at).is_some() {
                let id = step.id.clone();
                return Err(ModelError::DuplicateId { id });
            }
        }
        let plan = arrange::plan(&wires, &steps, &rows, &[])?;
        let crossed = steps.iter().zip(&plan.steps);
        let crossed = crossed.map(|(step, placed)| match step.act {
            Act::Gate | Act::Measure => placed.own()[1] - placed.own()[0] + 1 + step.controls.len(),
            Act::Omitted => wires.len(),
            _ => step.on.len() + step.controls.len(),
        });
        if crossed.sum::<usize>() > MOST_QUANTUM_LINKS {
            return limit("quantum_links");
        }
        Ok(QuantumCircuit {
            wires,
            steps,
            frames: Vec::new(),
            brackets: Vec::new(),
            rows,
            by_id,
            plan,
            formulas: false,
        })
    }

    /// The same with frames around some of its steps. The steps of a frame stand together: others
    /// on its wires come before or after it.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] above [`MOST_QUANTUM_FRAMES`], [`ModelError::DuplicateId`] for
    /// an identity that is taken, [`ModelError::UnknownId`] for a step that is not there, and
    /// [`ModelError::InvalidDomain`] for a frame without a step on a wire, one that ends before it
    /// begins, and frames that share a step.
    pub fn framed(mut self, frames: Vec<QuantumFrame>) -> Result<QuantumCircuit, ModelError> {
        if frames.len() > MOST_QUANTUM_FRAMES {
            return Err(ModelError::LimitExceeded {
                limit: "quantum_frames",
            });
        }
        let step = |id: &Id| {
            let unknown = || ModelError::UnknownId { id: id.clone() };
            self.by_id.get(id).copied().ok_or_else(unknown)
        };
        let mut seen = BTreeMap::new();
        let mut spans = Vec::with_capacity(frames.len());
        for frame in &frames {
            let id = &frame.id;
            let taken = self.rows.contains_key(id) || self.by_id.contains_key(id);
            if taken || seen.insert(id.clone(), ()).is_some() {
                return Err(ModelError::DuplicateId { id: id.clone() });
            }
            let span = [step(&frame.first)?, step(&frame.last)?];
            let inside = self.steps.get(span[0]..=span[1]).unwrap_or_default();
            if !inside.iter().any(|step| !step.act.is_across()) {
                return Err(ModelError::InvalidDomain);
            }
            spans.push(span);
        }
        let mut sorted = spans.clone();
        sorted.sort_unstable();
        if sorted.windows(2).any(|pair| pair[1][0] <= pair[0][1]) {
            return Err(ModelError::InvalidDomain);
        }
        self.plan = arrange::plan(&self.wires, &self.steps, &self.rows, &spans)?;
        self.frames = frames;
        Ok(self)
    }

    /// The same with brackets before or behind some of its wires.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] above [`MOST_QUANTUM_FRAMES`], and [`ModelError::UnknownId`]
    /// for a wire that is not there.
    pub fn bracketed(
        mut self,
        brackets: Vec<QuantumBracket>,
    ) -> Result<QuantumCircuit, ModelError> {
        if brackets.len() > MOST_QUANTUM_FRAMES {
            return Err(ModelError::LimitExceeded {
                limit: "quantum_brackets",
            });
        }
        let row = |id: &Id| {
            let unknown = || ModelError::UnknownId { id: id.clone() };
            self.rows.get(id).copied().ok_or_else(unknown)
        };
        let mut placed = Vec::with_capacity(brackets.len());
        for bracket in brackets {
            let [a, b] = [row(&bracket.wires[0])?, row(&bracket.wires[1])?];
            placed.push((bracket, [a.min(b), a.max(b)]));
        }
        self.brackets = placed;
        Ok(self)
    }

    /// Reads formulas between dollar signs in its texts, such as `$R_z(\theta)$`. It needs the
    /// feature `math`; without it the texts stay as they are written.
    #[must_use]
    pub fn formulas(mut self) -> QuantumCircuit {
        self.formulas = true;
        self
    }

    /// Its wires, from above to below.
    pub fn wires(&self) -> &[QuantumWire] {
        &self.wires
    }

    /// Its steps, in the order of the host.
    pub fn steps(&self) -> &[QuantumStep] {
        &self.steps
    }

    /// The step with this identity.
    pub fn step(&self, id: &Id) -> Option<&QuantumStep> {
        self.by_id.get(id).map(|at| &self.steps[*at])
    }

    /// How many columns its steps take.
    pub fn columns(&self) -> usize {
        self.plan.columns
    }

    /// The column of a step, counted from 0.
    pub fn column(&self, id: &Id) -> Option<usize> {
        self.by_id.get(id).map(|at| self.plan.steps[*at].column)
    }

    /// What a wire carries before the steps of a column; behind the last column it is what comes
    /// out.
    pub fn carries(&self, wire: &Id, column: usize) -> Option<Carries> {
        let row = self.rows.get(wire)?;
        Some(self.plan.carries(*row, column))
    }
}
