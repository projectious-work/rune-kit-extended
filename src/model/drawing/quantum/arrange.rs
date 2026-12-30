//! Where the steps of a quantum circuit stand, and what each wire carries there.

use std::collections::BTreeMap;
use std::ops::RangeInclusive;

use super::{Act, Carries, QuantumStep, QuantumWire};
use crate::model::base::{Id, ModelError};

/// A step on the sheet.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Placed {
    pub column: usize,
    /// The rows of the wires that it acts on, in the order of the host.
    pub on: Vec<usize>,
    /// The rows of its controls, and whether each is one with 1.
    pub controls: Vec<(usize, bool)>,
    pub into: Option<usize>,
    /// The first and the last row that it touches; all rows for one that reaches across.
    pub rows: [usize; 2],
}

impl Placed {
    /// The first and the last row that it acts on; not those of its controls.
    pub(super) fn own(&self) -> [usize; 2] {
        let ends = self.on.iter().copied();
        match (ends.clone().min(), ends.max()) {
            (Some(first), Some(last)) => [first, last],
            _ => self.rows,
        }
    }
}

/// The columns and rows that a frame takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Framed {
    pub columns: [usize; 2],
    pub rows: [usize; 2],
    pub steps: [usize; 2],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Plan {
    pub steps: Vec<Placed>,
    pub frames: Vec<Framed>,
    pub columns: usize,
    /// For each wire, from which column on it carries what: behind the step in that column.
    changes: Vec<(Carries, Vec<(usize, Carries)>)>,
}

impl Plan {
    /// What a wire carries before the steps of a column.
    pub(super) fn carries(&self, row: usize, column: usize) -> Carries {
        let (start, changes) = &self.changes[row];
        let before = changes.partition_point(|(at, _)| *at < column);
        before.checked_sub(1).map_or(*start, |at| changes[at].1)
    }

    /// The columns behind which a wire carries something else or begins anew.
    pub(super) fn changes(&self, row: usize) -> &[(usize, Carries)] {
        &self.changes[row].1
    }

    /// What a wire carries at its start.
    pub(super) fn start(&self, row: usize) -> Carries {
        self.changes[row].0
    }
}

fn all([first, last]: [usize; 2]) -> RangeInclusive<usize> {
    first..=last
}

/// Finds the rows of a step and refuses one that cannot be.
fn read(
    step: &QuantumStep,
    wires: &[QuantumWire],
    rows: &BTreeMap<Id, usize>,
) -> Result<Placed, ModelError> {
    let row = |id: &Id| {
        let unknown = || ModelError::UnknownId { id: id.clone() };
        rows.get(id).copied().ok_or_else(unknown)
    };
    let on = step.on.iter().map(row).collect::<Result<Vec<_>, _>>()?;
    let controls = step.controls.iter();
    let controls = controls.map(|(id, one)| Ok((row(id)?, *one)));
    let controls = controls.collect::<Result<Vec<_>, ModelError>>()?;
    let into = step.into.as_ref().map(row).transpose()?;
    let alone = matches!(
        step.act,
        Act::Prepare | Act::Discard | Act::Slice | Act::Omitted
    );
    if (alone && !controls.is_empty()) || (into.is_some() && step.act != Act::Measure) {
        return Err(ModelError::InvalidDomain);
    }
    if step.act.is_across() {
        let last = wires
            .len()
            .checked_sub(1)
            .ok_or(ModelError::InvalidDomain)?;
        return Ok(Placed {
            column: 0,
            on,
            controls,
            into,
            rows: [0, last],
        });
    }
    let mut touched = on.clone();
    touched.extend(controls.iter().map(|(row, _)| *row));
    touched.extend(into);
    touched.sort_unstable();
    let twice = touched.windows(2).any(|pair| pair[0] == pair[1]);
    let omitted = touched.iter().any(|row| wires[*row].omitted);
    if on.is_empty() || twice || omitted {
        return Err(ModelError::InvalidDomain);
    }
    let rows = [touched[0], touched[touched.len() - 1]];
    Ok(Placed {
        column: 0,
        on,
        controls,
        into,
        rows,
    })
}

/// Puts every step into the first column in which its wires, and those between them, are free.
/// `frames` holds the first and the last step of each frame; frames share no step.
pub(super) fn plan(
    wires: &[QuantumWire],
    steps: &[QuantumStep],
    rows: &BTreeMap<Id, usize>,
    frames: &[[usize; 2]],
) -> Result<Plan, ModelError> {
    let placed = steps.iter().map(|step| read(step, wires, rows));
    let mut placed = placed.collect::<Result<Vec<_>, _>>()?;
    let mut framed: Vec<Framed> = Vec::with_capacity(frames.len());
    for span in frames {
        let inside = all(*span).filter(|at| !steps[*at].act.is_across());
        let ends = inside.map(|at| placed[at].rows);
        let around = ends.reduce(|a, b| [a[0].min(b[0]), a[1].max(b[1])]);
        framed.push(Framed {
            columns: [0, 0],
            rows: around.ok_or(ModelError::InvalidDomain)?,
            steps: *span,
        });
    }
    let begins: BTreeMap<_, _> = frames.iter().zip(0..).map(|(f, n)| (f[0], n)).collect();
    let ends: BTreeMap<_, _> = frames.iter().zip(0..).map(|(f, n)| (f[1], n)).collect();
    // The first free column of each row.
    let mut free = vec![0_usize; wires.len()];
    let level = |free: &mut [usize], rows: [usize; 2]| {
        let column = free[all(rows)].iter().copied().max().unwrap_or(0);
        free[all(rows)].fill(column);
        column
    };
    let mut state: Vec<Carries> = wires.iter().map(|wire| wire.start).collect();
    let mut changes: Vec<_> = state.iter().map(|start| (*start, Vec::new())).collect();
    for (at, step) in placed.iter_mut().enumerate() {
        if let Some(frame) = begins.get(&at) {
            let frame: &mut Framed = &mut framed[*frame];
            frame.columns[0] = level(&mut free, frame.rows);
        }
        step.column = level(&mut free, step.rows);
        free[all(step.rows)].fill(step.column + 1);
        if let Some(frame) = ends.get(&at) {
            let frame: &mut Framed = &mut framed[*frame];
            frame.columns[1] = level(&mut free, frame.rows).saturating_sub(1);
        }
        let act = steps[at].act;
        let dead = |row: &usize| state[*row] == Carries::Nothing;
        let mut touched = step
            .on
            .iter()
            .chain(step.controls.iter().map(|(row, _)| row));
        let no_bits = step.into.is_some_and(|row| state[row] != Carries::Bits);
        if (act != Act::Prepare && touched.any(dead)) || no_bits {
            return Err(ModelError::InvalidDomain);
        }
        let next = match act {
            Act::Prepare => Carries::Qubits,
            Act::Discard => Carries::Nothing,
            Act::Measure if step.into.is_none() => Carries::Bits,
            _ => continue,
        };
        for row in &step.on {
            state[*row] = next;
            changes[*row].1.push((step.column, next));
        }
    }
    Ok(Plan {
        steps: placed,
        frames: framed,
        columns: free.iter().copied().max().unwrap_or(0),
        changes,
    })
}
