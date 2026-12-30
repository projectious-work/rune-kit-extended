//! Circuit diagrams: electrical parts on a grid, the wires between them and the joints that follow
//! (`circuit-drawings`).
//!
//! The host places the parts, as an author of circuits does: a part with two ends runs from one grid
//! point to another, the others stand at one point. Where wires join, and which parts share a wire,
//! follows from the places.

use std::collections::BTreeMap;

use super::Tone;
use super::gates::Norm;
use crate::model::base::{Id, ModelError};

mod look;
mod nets;
mod symbols;
#[cfg(test)]
mod tests;
pub(super) mod words;
pub(super) mod write;

pub use words::CircuitWords;

/// The most parts of a [`Circuit`].
pub const MOST_CIRCUIT_PARTS: usize = 500;
/// The most points of all wires of a [`Circuit`] together.
pub const MOST_CIRCUIT_POINTS: usize = 2_000;
/// The farthest grid point from the origin.
pub const FARTHEST_GRID_POINT: i32 = 1_000;

/// A point of the grid: steps to the right and steps down. A step is 24 points long.
pub type GridPoint = [i32; 2];

/// A part with two ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PartKind {
    /// A resistor.
    Resistor,
    /// A fuse.
    Fuse,
    /// A capacitor.
    Capacitor,
    /// A capacitor whose first end has to be the positive one.
    PolarizedCapacitor,
    /// A coil.
    Inductor,
    /// A crystal.
    Crystal,
    /// A diode, which lets current pass from its first end to its second one.
    Diode,
    /// A Zener diode.
    Zener,
    /// A diode that gives light.
    Led,
    /// A diode that light changes.
    Photodiode,
    /// A source of voltage; its first end is the positive one.
    VoltageSource,
    /// A source of current, from its first end to its second one.
    CurrentSource,
    /// A source of alternating voltage.
    AcSource,
    /// A battery; its first end is the positive one.
    Battery,
    /// A lamp.
    Lamp,
    /// A motor.
    Motor,
    /// A generator.
    Generator,
    /// A meter for voltage.
    Voltmeter,
    /// A meter for current.
    Ammeter,
    /// A meter for resistance.
    Ohmmeter,
    /// A switch that is open until it is used.
    OpenSwitch,
    /// A switch that is closed until it is used.
    ClosedSwitch,
    /// A switch that is closed only as long as it is pressed.
    PushButton,
}

impl PartKind {
    /// Every kind.
    pub const ALL: [PartKind; 23] = [
        PartKind::Resistor,
        PartKind::Fuse,
        PartKind::Capacitor,
        PartKind::PolarizedCapacitor,
        PartKind::Inductor,
        PartKind::Crystal,
        PartKind::Diode,
        PartKind::Zener,
        PartKind::Led,
        PartKind::Photodiode,
        PartKind::VoltageSource,
        PartKind::CurrentSource,
        PartKind::AcSource,
        PartKind::Battery,
        PartKind::Lamp,
        PartKind::Motor,
        PartKind::Generator,
        PartKind::Voltmeter,
        PartKind::Ammeter,
        PartKind::Ohmmeter,
        PartKind::OpenSwitch,
        PartKind::ClosedSwitch,
        PartKind::PushButton,
    ];
}

/// A part that stands at one point.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DeviceKind {
    /// The connection to ground, at its point.
    Ground,
    /// The connection to a supply, at its point.
    Supply,
    /// An open end of a wire, at its point.
    Terminal,
    /// An NPN transistor. Its terminals are base, collector and emitter, one step from its point.
    Npn,
    /// A PNP transistor. Its terminals are base, collector and emitter.
    Pnp,
    /// A field-effect transistor with an n channel. Its terminals are gate, drain and source.
    Nmos,
    /// A field-effect transistor with a p channel. Its terminals are gate, drain and source.
    Pmos,
    /// An operational amplifier. Its terminals are the inverting input, the other input and the
    /// output, two steps from its point.
    OpAmp,
    /// A transformer. Its terminals are the two ends of the first coil and those of the second one.
    Transformer,
}

impl DeviceKind {
    /// Every kind.
    pub const ALL: [DeviceKind; 9] = [
        DeviceKind::Ground,
        DeviceKind::Supply,
        DeviceKind::Terminal,
        DeviceKind::Npn,
        DeviceKind::Pnp,
        DeviceKind::Nmos,
        DeviceKind::Pmos,
        DeviceKind::OpAmp,
        DeviceKind::Transformer,
    ];

    /// Its terminals, in steps from its point, as it stands without being turned.
    fn terminals(self) -> &'static [GridPoint] {
        match self {
            DeviceKind::Ground | DeviceKind::Supply | DeviceKind::Terminal => &[[0, 0]],
            DeviceKind::Npn | DeviceKind::Nmos => &[[-1, 0], [0, -1], [0, 1]],
            // The emitter or source of these is at the more positive side, which stands above.
            DeviceKind::Pnp | DeviceKind::Pmos => &[[-1, 0], [0, 1], [0, -1]],
            DeviceKind::OpAmp => &[[-2, -1], [-2, 1], [2, 0]],
            DeviceKind::Transformer => &[[-1, -1], [-1, 1], [1, -1], [1, 1]],
        }
    }
}

/// How far a [`CircuitPart`] at one point is turned, clockwise.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Turn {
    /// Not at all: inputs at the left, ground down, supplies up, open ends to the left.
    #[default]
    None,
    /// By 90 degrees.
    Quarter,
    /// By 180 degrees.
    Half,
    /// By 270 degrees.
    ThreeQuarters,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Between(PartKind, GridPoint, GridPoint),
    At(DeviceKind, GridPoint, Turn),
}

/// One part of a [`Circuit`].
#[derive(Clone, Debug, PartialEq)]
pub struct CircuitPart {
    id: Id,
    shape: Shape,
    name: String,
    value: String,
    current: String,
    voltage: String,
    adjustable: bool,
    flipped: bool,
    tone: Tone,
}

impl CircuitPart {
    fn new(id: impl Into<String>, shape: Shape) -> CircuitPart {
        CircuitPart {
            id: Id::new(id),
            shape,
            name: String::new(),
            value: String::new(),
            current: String::new(),
            voltage: String::new(),
            adjustable: false,
            flipped: false,
            tone: Tone::Ink,
        }
    }

    /// A part with two ends, at least two steps apart.
    pub fn between(
        id: impl Into<String>,
        kind: PartKind,
        from: GridPoint,
        to: GridPoint,
    ) -> CircuitPart {
        CircuitPart::new(id, Shape::Between(kind, from, to))
    }

    /// A part at one point.
    pub fn at(id: impl Into<String>, kind: DeviceKind, at: GridPoint) -> CircuitPart {
        CircuitPart::new(id, Shape::At(kind, at, Turn::None))
    }

    /// Its name, such as `R1`.
    #[must_use]
    pub fn named(mut self, name: impl Into<String>) -> CircuitPart {
        self.name = name.into();
        self
    }

    /// Its value with the unit, such as `4.7 kΩ`.
    #[must_use]
    pub fn value(mut self, value: impl Into<String>) -> CircuitPart {
        self.value = value.into();
        self
    }

    /// An arrow on the wire before a part with two ends, with the name of the current. It needs a
    /// part of four steps or more.
    #[must_use]
    pub fn current(mut self, name: impl Into<String>) -> CircuitPart {
        self.current = name.into();
        self
    }

    /// An arrow beside a part with two ends, from the first to the second, with the name of the
    /// voltage.
    #[must_use]
    pub fn voltage(mut self, name: impl Into<String>) -> CircuitPart {
        self.voltage = name.into();
        self
    }

    /// Shows with an arrow across that it can be adjusted.
    #[must_use]
    pub fn adjustable(mut self) -> CircuitPart {
        self.adjustable = true;
        self
    }

    /// Mirrored: the texts of a part with two ends change sides, and the inputs of an operational
    /// amplifier or the collector and emitter of a transistor change places.
    #[must_use]
    pub fn flipped(mut self) -> CircuitPart {
        self.flipped = !self.flipped;
        self
    }

    /// Turns a part at one point clockwise; one with two ends has its direction from them.
    #[must_use]
    pub fn turned(mut self, turn: Turn) -> CircuitPart {
        if let Shape::At(_, _, own) = &mut self.shape {
            *own = turn;
        }
        self
    }

    /// A color that makes it stand out.
    #[must_use]
    pub fn tone(mut self, tone: Tone) -> CircuitPart {
        self.tone = tone;
        self
    }

    /// Its identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// Its name; empty if it has none.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Where wires join it, in the order that its kind names.
    pub fn terminals(&self) -> Vec<GridPoint> {
        match self.shape {
            Shape::Between(_, from, to) => vec![from, to],
            Shape::At(kind, at, turn) => {
                let own = kind.terminals().iter();
                own.map(|[x, y]| {
                    let y = if self.flipped { -y } else { *y };
                    let [x, y] = turned([*x, y], turn);
                    [at[0].saturating_add(x), at[1].saturating_add(y)]
                })
                .collect()
            }
        }
    }
}

fn turned([x, y]: GridPoint, turn: Turn) -> GridPoint {
    match turn {
        Turn::None => [x, y],
        Turn::Quarter => [-y, x],
        Turn::Half => [-x, -y],
        Turn::ThreeQuarters => [y, -x],
    }
}

/// A circuit diagram.
///
/// Wires join where one ends on another, or on a terminal; there a dot shows as soon as three lines
/// meet. Two wires that only cross stay apart.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Circuit {
    parts: Vec<CircuitPart>,
    wires: Vec<Vec<GridPoint>>,
    by_id: BTreeMap<Id, usize>,
    joints: Vec<GridPoint>,
    /// The number of the wire net at each terminal of each part.
    nets: Vec<Vec<usize>>,
    norm: Norm,
    words: CircuitWords,
}

impl Circuit {
    /// Checks the parts and the wires, each a line through grid points.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] above [`MOST_CIRCUIT_PARTS`] or [`MOST_CIRCUIT_POINTS`] or
    /// beyond [`FARTHEST_GRID_POINT`], [`ModelError::DuplicateId`] for an identity that two parts
    /// have, and [`ModelError::InvalidDomain`] for a part whose ends are less than two steps apart.
    pub fn new(parts: Vec<CircuitPart>, wires: Vec<Vec<GridPoint>>) -> Result<Circuit, ModelError> {
        let limit = |limit| Err(ModelError::LimitExceeded { limit });
        if parts.len() > MOST_CIRCUIT_PARTS {
            return limit("circuit_parts");
        }
        if wires.iter().map(Vec::len).sum::<usize>() > MOST_CIRCUIT_POINTS {
            return limit("circuit_points");
        }
        let far = |v: &i32| !(-FARTHEST_GRID_POINT..=FARTHEST_GRID_POINT).contains(v);
        let mut by_id = BTreeMap::new();
        for (at, part) in parts.iter().enumerate() {
            if part.terminals().iter().flatten().any(far) {
                return limit("grid_point");
            }
            if let Shape::Between(_, [ax, ay], [bx, by]) = part.shape {
                let (dx, dy) = (bx - ax, by - ay);
                if dx * dx + dy * dy < 4 {
                    return Err(ModelError::InvalidDomain);
                }
            }
            if by_id.insert(part.id.clone(), at).is_some() {
                let id = part.id.clone();
                return Err(ModelError::DuplicateId { id });
            }
        }
        if wires.iter().flatten().flatten().any(far) {
            return limit("grid_point");
        }
        let nets::Found { joints, nets } = nets::find(&parts, &wires);
        Ok(Circuit {
            parts,
            wires,
            by_id,
            joints,
            nets,
            norm: Norm::default(),
            words: CircuitWords::default(),
        })
    }

    /// Whose symbols it uses.
    #[must_use]
    pub fn norm(mut self, norm: Norm) -> Circuit {
        self.norm = norm;
        self
    }

    /// Changes whose symbols it uses.
    pub fn set_norm(&mut self, norm: Norm) {
        self.norm = norm;
    }

    /// Whose symbols it uses now.
    pub fn current_norm(&self) -> Norm {
        self.norm
    }

    /// The words for assistive technology and for a selected part.
    #[must_use]
    pub fn words(mut self, words: CircuitWords) -> Circuit {
        self.words = words;
        self
    }

    /// Its parts, in the host's order.
    pub fn parts(&self) -> &[CircuitPart] {
        &self.parts
    }

    /// The part with this identity.
    pub fn part(&self, id: &Id) -> Option<&CircuitPart> {
        self.by_id.get(id).map(|at| &self.parts[*at])
    }

    /// Its wires.
    pub fn wires(&self) -> &[Vec<GridPoint>] {
        &self.wires
    }

    /// The points that get a dot, because three lines or more join there.
    pub fn joints(&self) -> &[GridPoint] {
        &self.joints
    }

    /// The parts that share a wire or a terminal with this one, in the host's order.
    pub fn connected(&self, id: &Id) -> Vec<&Id> {
        let Some(at) = self.by_id.get(id).copied() else {
            return Vec::new();
        };
        self.joined(at).map(|other| &self.parts[other].id).collect()
    }

    fn joined(&self, at: usize) -> impl Iterator<Item = usize> {
        let own = &self.nets[at];
        let shares = move |nets: &[usize]| nets.iter().any(|net| own.contains(net));
        let others = (0..self.parts.len()).filter(move |other| *other != at);
        others.filter(move |other| shares(&self.nets[*other]))
    }
}
