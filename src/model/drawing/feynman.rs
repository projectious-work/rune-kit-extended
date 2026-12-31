//! Feynman diagrams: particles as lines and the points where they meet (`feynman-diagrams@v1`).

mod arrange;
mod look;
mod strokes;
#[cfg(test)]
mod tests;
mod text;

use std::collections::BTreeMap;

use super::sketch::{Picture, Sketch, Tone};
use crate::model::base::{Id, ModelError};

/// The most vertices of a Feynman diagram, with its ends.
pub const MOST_VERTICES: usize = 200;
/// The most lines of a Feynman diagram.
pub const MOST_PARTICLES: usize = 400;
/// The farthest column or row of a vertex, to each side.
pub const FARTHEST_VERTEX: f32 = 100.0;

/// What a line of a [`FeynmanDiagram`] stands for, and so how it looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Particle {
    /// Matter such as an electron or a quark: a line with an arrow. For an antiparticle the arrow
    /// points against its way, so the line goes from where the antiparticle arrives.
    #[default]
    Fermion,
    /// A fermion that is its own antiparticle: two arrows that point at each other.
    Majorana,
    /// Light: a wave.
    Photon,
    /// Another boson without a charge, such as Z: a wave.
    Boson,
    /// A boson with a charge, such as W: a wave with an arrow.
    ChargedBoson,
    /// A gluon: a coil.
    Gluon,
    /// A particle without spin, such as the Higgs boson: a dashed line.
    Scalar,
    /// A particle without spin and with a charge: a dashed line with an arrow.
    ChargedScalar,
    /// A ghost, which only calculations need: a dotted line with an arrow.
    Ghost,
    /// A graviton: a double wave.
    Graviton,
    /// The partner of a photon or boson in supersymmetry: a wave with a line through it.
    Gaugino,
    /// The partner of a gluon in supersymmetry: a coil with a line through it.
    Gluino,
    /// A line that says nothing about its kind.
    Plain,
}

impl Particle {
    /// All kinds.
    pub const ALL: [Particle; 13] = [
        Particle::Fermion,
        Particle::Majorana,
        Particle::Photon,
        Particle::Boson,
        Particle::ChargedBoson,
        Particle::Gluon,
        Particle::Scalar,
        Particle::ChargedScalar,
        Particle::Ghost,
        Particle::Graviton,
        Particle::Gaugino,
        Particle::Gluino,
        Particle::Plain,
    ];

    /// Whether the line has one arrow, so that its direction means something.
    pub fn is_directed(self) -> bool {
        matches!(
            self,
            Particle::Fermion | Particle::ChargedBoson | Particle::ChargedScalar | Particle::Ghost
        )
    }
}

/// How a vertex looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VertexLook {
    /// A dot, which tells a vertex from two lines that only cross.
    #[default]
    Dot,
    /// Nothing but the lines that meet.
    Bare,
    /// A small square.
    Square,
    /// A circle with a cross: a counterterm, or a mass that is put in.
    Crossed,
    /// A large circle for all that is not drawn in detail.
    Blob,
}

/// Where a vertex stands in the process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    Incoming,
    Inner,
    Outgoing,
}

/// A point of a [`FeynmanDiagram`]: where particles meet, or where one comes in or goes out.
#[derive(Clone, Debug, PartialEq)]
pub struct FeynmanVertex {
    id: Id,
    name: String,
    role: Role,
    look: VertexLook,
    place: Option<[f32; 2]>,
}

impl FeynmanVertex {
    fn with(id: impl Into<String>, name: impl Into<String>, role: Role) -> FeynmanVertex {
        FeynmanVertex {
            id: Id::new(id),
            name: name.into(),
            role,
            look: VertexLook::Dot,
            place: None,
        }
    }

    /// A point where particles meet.
    pub fn new(id: impl Into<String>) -> FeynmanVertex {
        FeynmanVertex::with(id, "", Role::Inner)
    }

    /// The end of a particle that comes in, with its name. These stand at the left, in the order in
    /// which they come.
    pub fn incoming(id: impl Into<String>, name: impl Into<String>) -> FeynmanVertex {
        FeynmanVertex::with(id, name, Role::Incoming)
    }

    /// The end of a particle that goes out, with its name. These stand at the right, in the order in
    /// which they come.
    pub fn outgoing(id: impl Into<String>, name: impl Into<String>) -> FeynmanVertex {
        FeynmanVertex::with(id, name, Role::Outgoing)
    }

    /// The same with a name beside it.
    #[must_use]
    pub fn named(mut self, name: impl Into<String>) -> FeynmanVertex {
        self.name = name.into();
        self
    }

    /// The same with another look. The end of a particle has none.
    #[must_use]
    pub fn look(mut self, look: VertexLook) -> FeynmanVertex {
        self.look = look;
        self
    }

    /// Its column and row, which may lie between two. Without them for all vertices, the diagram is
    /// arranged by itself.
    #[must_use]
    pub fn at(mut self, column: f32, row: f32) -> FeynmanVertex {
        self.place = Some([column, row]);
        self
    }

    /// Its identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// Its name; empty without one.
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// A particle between two points of a [`FeynmanDiagram`].
#[derive(Clone, Debug, PartialEq)]
pub struct FeynmanLine {
    id: Id,
    particle: Particle,
    from: Id,
    to: Id,
    name: String,
    /// The momentum, and whether it points from the first to the last point.
    momentum: Option<(String, bool)>,
    bend: Option<f32>,
    tone: Tone,
    strong: bool,
}

impl FeynmanLine {
    /// A particle from one point to another. The arrow, if its kind has one, points there.
    pub fn new(
        id: impl Into<String>,
        particle: Particle,
        from: impl Into<String>,
        to: impl Into<String>,
    ) -> FeynmanLine {
        FeynmanLine {
            id: Id::new(id),
            particle,
            from: Id::new(from),
            to: Id::new(to),
            name: String::new(),
            momentum: None,
            bend: None,
            tone: Tone::Ink,
            strong: false,
        }
    }

    /// The same with a name beside it.
    #[must_use]
    pub fn named(mut self, name: impl Into<String>) -> FeynmanLine {
        self.name = name.into();
        self
    }

    /// The same with a momentum, which an arrow beside it shows from its first to its last point.
    #[must_use]
    pub fn momentum(mut self, name: impl Into<String>) -> FeynmanLine {
        self.momentum = Some((name.into(), true));
        self
    }

    /// The same with a momentum from its last to its first point.
    #[must_use]
    pub fn momentum_back(mut self, name: impl Into<String>) -> FeynmanLine {
        self.momentum = Some((name.into(), false));
        self
    }

    /// Leaves the straight way by so many degrees, to its left for a positive number; 90 makes half a
    /// circle and 150 is the most. Without it the line is straight, and several lines between the
    /// same points bend by themselves.
    #[must_use]
    pub fn bend(mut self, degrees: f32) -> FeynmanLine {
        self.bend = Some(degrees);
        self
    }

    /// The same in another color.
    #[must_use]
    pub fn tone(mut self, tone: Tone) -> FeynmanLine {
        self.tone = tone;
        self
    }

    /// The same, stronger than the others.
    #[must_use]
    pub fn strong(mut self) -> FeynmanLine {
        self.strong = true;
        self
    }

    /// Its identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// Its kind.
    pub fn particle(&self) -> Particle {
        self.particle
    }

    /// Its name; empty without one.
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// Particles that come in, meet and go out, with time from left to right.
#[derive(Clone, Debug, PartialEq)]
pub struct FeynmanDiagram {
    vertices: Vec<FeynmanVertex>,
    lines: Vec<FeynmanLine>,
    /// The two points of each line.
    ends: Vec<[usize; 2]>,
    /// The places in columns and rows, given or arranged.
    places: Vec<[f32; 2]>,
    formulas: bool,
}

impl FeynmanDiagram {
    /// Checks points and lines, and arranges the points unless all of them have a place. Whether
    /// physics allows the process is not checked.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] above [`MOST_VERTICES`] or [`MOST_PARTICLES`],
    /// [`ModelError::DuplicateId`] for an identity that two points or lines have,
    /// [`ModelError::UnknownId`] for a line of a point that is not there,
    /// [`ModelError::NonFinite`] for a place or a bend that is no number, and
    /// [`ModelError::InvalidDomain`] for a place beyond [`FARTHEST_VERTEX`], or if a particle that
    /// comes in or goes out has not exactly one line.
    pub fn new(
        vertices: Vec<FeynmanVertex>,
        lines: Vec<FeynmanLine>,
    ) -> Result<FeynmanDiagram, ModelError> {
        if vertices.len() > MOST_VERTICES {
            return Err(ModelError::LimitExceeded { limit: "vertices" });
        }
        if lines.len() > MOST_PARTICLES {
            return Err(ModelError::LimitExceeded { limit: "particles" });
        }
        // Points and lines share their identities, because both are parts of one drawing.
        let mut known = BTreeMap::new();
        let ids = vertices.iter().map(|v| &v.id);
        for (index, id) in ids.chain(lines.iter().map(|l| &l.id)).enumerate() {
            if known.insert(id, index).is_some() {
                return Err(ModelError::DuplicateId { id: id.clone() });
            }
        }
        let places = vertices.iter().map(|v| v.place.unwrap_or_default());
        let bends = lines.iter().map(|l| [l.bend.unwrap_or_default(), 0.0]);
        for (index, [a, b]) in places.chain(bends).enumerate() {
            if !a.is_finite() || !b.is_finite() {
                return Err(ModelError::NonFinite { index });
            }
        }
        let mut given = vertices.iter().filter_map(|v| v.place).flatten();
        if given.any(|v| v.abs() > FARTHEST_VERTEX) {
            return Err(ModelError::InvalidDomain);
        }
        let find = |id: &Id| {
            let found = known.get(id).copied().filter(|at| *at < vertices.len());
            found.ok_or_else(|| ModelError::UnknownId { id: id.clone() })
        };
        let ends = lines.iter().map(|l| Ok([find(&l.from)?, find(&l.to)?]));
        let ends = ends.collect::<Result<Vec<_>, ModelError>>()?;
        let mut meet = vec![0_usize; vertices.len()];
        ends.iter().flatten().for_each(|at| meet[*at] += 1);
        let alone = |(v, count): (&FeynmanVertex, &usize)| v.role != Role::Inner && *count != 1;
        if vertices.iter().zip(&meet).any(alone) {
            return Err(ModelError::InvalidDomain);
        }
        let given: Option<Vec<_>> = vertices.iter().map(|v| v.place).collect();
        let places = given.unwrap_or_else(|| {
            let roles: Vec<_> = vertices.iter().map(|v| v.role).collect();
            arrange::places(&roles, &ends)
        });
        Ok(FeynmanDiagram {
            vertices,
            lines,
            ends,
            places,
            formulas: false,
        })
    }

    /// Reads names with dollar signs as formulas in the notation of TeX, such as `$\bar\nu_e$`, if the
    /// feature `math` is on. Without this a name is shown as it is written.
    #[must_use]
    pub fn formulas(mut self, on: bool) -> FeynmanDiagram {
        self.formulas = on;
        self
    }

    /// Its points, with the ends of the particles.
    pub fn vertices(&self) -> &[FeynmanVertex] {
        &self.vertices
    }

    /// Its lines.
    pub fn lines(&self) -> &[FeynmanLine] {
        &self.lines
    }

    /// The column and row of a point, given or arranged.
    pub fn place(&self, id: &Id) -> Option<[f32; 2]> {
        let at = self.vertices.iter().position(|v| v.id == *id)?;
        Some(self.places[at])
    }

    /// The number of its independent loops: 0 for a tree.
    pub fn loops(&self) -> usize {
        // Every line either joins two groups of points or closes a loop.
        let mut group: Vec<usize> = (0..self.vertices.len()).collect();
        let mut loops = 0;
        for [a, b] in &self.ends {
            let (a, b) = (group[*a], group[*b]);
            if a == b {
                loops += 1;
            } else {
                group.iter_mut().filter(|g| **g == b).for_each(|g| *g = a);
            }
        }
        loops
    }
}

impl Picture for FeynmanDiagram {
    fn sketch(&self, pen: &mut Sketch<'_>) {
        look::draw(self, pen);
    }
}
