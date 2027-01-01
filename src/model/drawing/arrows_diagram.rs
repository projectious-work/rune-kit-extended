//! Commutative diagrams: objects on a grid and the arrows between them, drawn as in textbooks of
//! algebra (`notation-diagrams`).

use std::collections::BTreeMap;

use super::sketch::Dash;
use crate::model::base::{Id, ModelError};

mod paint;
#[cfg(test)]
mod tests;
mod text;

/// The most objects of a diagram.
pub const MOST_OBJECTS: usize = 200;
/// The most arrows of a diagram, with those between arrows.
pub const MOST_ARROWS: usize = 500;
/// The last column and the last row, counted from 0.
pub const MOST_COLUMNS: f32 = 100.0;

/// The mark beside an object that is a limit or a colimit of two arrows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Universal {
    Pullback,
    Pushout,
}

/// An object of a [`CommutativeDiagram`].
#[derive(Clone, Debug, PartialEq)]
pub struct DiagramObject {
    id: Id,
    name: String,
    place: [f32; 2],
    universal: Option<Universal>,
}

impl DiagramObject {
    /// An object with a name in a column and a row, both counted from 0. A place may lie between two
    /// columns or rows.
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        column: f32,
        row: f32,
    ) -> DiagramObject {
        DiagramObject {
            id: Id::new(id),
            name: name.into(),
            place: [column, row],
            universal: None,
        }
    }

    /// A right angle beside it says that it is the pullback of the square that begins here.
    #[must_use]
    pub fn pullback(mut self) -> DiagramObject {
        self.universal = Some(Universal::Pullback);
        self
    }

    /// A right angle beside it says that it is the pushout of the square that ends here.
    #[must_use]
    pub fn pushout(mut self) -> DiagramObject {
        self.universal = Some(Universal::Pushout);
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

/// Where the label of an arrow stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LabelSide {
    /// Outside of the diagram if there is room, or where it covers nothing.
    #[default]
    Auto,
    /// To the left of the arrow as one walks along it.
    Left,
    /// To its right.
    Right,
    /// On the arrow, which has a gap there.
    On,
}

/// What an arrow begins with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Start {
    #[default]
    Plain,
    Tail,
    Hook,
    Bar,
}

/// What an arrow ends with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Head {
    #[default]
    One,
    Two,
    None,
}

/// How an arrow looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Look {
    start: Start,
    head: Head,
    dash: Dash,
    /// Two lines instead of one.
    double: bool,
    /// The sign of an isomorphism stands beside it.
    same: bool,
    over: bool,
}

/// An arrow of a [`CommutativeDiagram`] from one object to another. Its looks can be put together: an
/// arrow may be both [`Self::mono`] and [`Self::dashed`].
#[derive(Clone, Debug, PartialEq)]
pub struct DiagramArrow {
    id: Id,
    from: Id,
    to: Id,
    label: String,
    side: LabelSide,
    bend: Option<f32>,
    look: Look,
}

impl DiagramArrow {
    /// An arrow without a label.
    pub fn new(
        id: impl Into<String>,
        from: impl Into<String>,
        to: impl Into<String>,
    ) -> DiagramArrow {
        DiagramArrow {
            id: Id::new(id),
            from: Id::new(from),
            to: Id::new(to),
            label: String::new(),
            side: LabelSide::Auto,
            bend: None,
            look: Look::default(),
        }
    }

    /// Its label.
    #[must_use]
    pub fn label(mut self, words: impl Into<String>) -> DiagramArrow {
        self.label = words.into();
        self
    }

    /// Where its label stands.
    #[must_use]
    pub fn side(mut self, side: LabelSide) -> DiagramArrow {
        self.side = side;
        self
    }

    /// Bends it by so many degrees, at most 80, to its left as one walks along it; a negative number
    /// bends it to its right. 0 keeps it straight also where an object is in its way.
    #[must_use]
    pub fn bend(mut self, degrees: f32) -> DiagramArrow {
        self.bend = Some(degrees);
        self
    }

    /// A monomorphism: the arrow has a tail.
    #[must_use]
    pub fn mono(mut self) -> DiagramArrow {
        self.look.start = Start::Tail;
        self
    }

    /// An inclusion: the arrow begins with a hook.
    #[must_use]
    pub fn inclusion(mut self) -> DiagramArrow {
        self.look.start = Start::Hook;
        self
    }

    /// Where an element goes: the arrow begins with a bar.
    #[must_use]
    pub fn maps_to(mut self) -> DiagramArrow {
        self.look.start = Start::Bar;
        self
    }

    /// An epimorphism: the arrow has two heads.
    #[must_use]
    pub fn epi(mut self) -> DiagramArrow {
        self.look.head = Head::Two;
        self
    }

    /// An isomorphism: its sign stands beside the arrow.
    #[must_use]
    pub fn iso(mut self) -> DiagramArrow {
        self.look.same = true;
        self
    }

    /// An arrow whose existence follows from the others.
    #[must_use]
    pub fn dashed(mut self) -> DiagramArrow {
        self.look.dash = Dash::Dashed;
        self
    }

    /// Both ends are equal: two lines without a head.
    #[must_use]
    pub fn equal(mut self) -> DiagramArrow {
        self.look.double = true;
        self.look.head = Head::None;
        self
    }

    /// The arrow lies above those that it crosses, which have a gap there.
    #[must_use]
    pub fn over(mut self) -> DiagramArrow {
        self.look.over = true;
        self
    }

    /// Its identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// Its label, or its identity without one.
    fn called(&self) -> &str {
        if self.label.is_empty() {
            self.id.as_str()
        } else {
            &self.label
        }
    }
}

/// An arrow from one arrow to another, such as a natural transformation. It is drawn with two lines
/// from the middle of one to the middle of the other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagramCell {
    id: Id,
    from: Id,
    to: Id,
    label: String,
    side: LabelSide,
}

impl DiagramCell {
    /// An arrow between the arrows with these identities.
    pub fn new(
        id: impl Into<String>,
        from: impl Into<String>,
        to: impl Into<String>,
    ) -> DiagramCell {
        DiagramCell {
            id: Id::new(id),
            from: Id::new(from),
            to: Id::new(to),
            label: String::new(),
            side: LabelSide::Auto,
        }
    }

    /// Its label.
    #[must_use]
    pub fn label(mut self, words: impl Into<String>) -> DiagramCell {
        self.label = words.into();
        self
    }

    /// Where its label stands.
    #[must_use]
    pub fn side(mut self, side: LabelSide) -> DiagramCell {
        self.side = side;
        self
    }
}

/// Objects on a grid, the arrows between them and those between arrows. The library does not check
/// that the diagram commutes; [`Self::follow`] shows one way through it.
#[derive(Clone, Debug, PartialEq)]
pub struct CommutativeDiagram {
    objects: Vec<DiagramObject>,
    /// Each arrow with the positions of its ends.
    arrows: Vec<(DiagramArrow, [usize; 2])>,
    cells: Vec<(DiagramCell, [usize; 2])>,
    formulas: bool,
    /// The arrows that stand out, in their order.
    way: Vec<usize>,
}

impl CommutativeDiagram {
    /// Checks objects and arrows.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] above [`MOST_OBJECTS`] or [`MOST_ARROWS`],
    /// [`ModelError::NonFinite`] for a place or a bend that is no number,
    /// [`ModelError::InvalidDomain`] for a place outside of 0 to [`MOST_COLUMNS`],
    /// [`ModelError::DuplicateId`] for an identity that two objects or arrows have, and
    /// [`ModelError::UnknownId`] for an arrow of an object that is not there.
    pub fn new(
        objects: Vec<DiagramObject>,
        arrows: Vec<DiagramArrow>,
    ) -> Result<CommutativeDiagram, ModelError> {
        if objects.len() > MOST_OBJECTS {
            return Err(ModelError::LimitExceeded { limit: "objects" });
        }
        if arrows.len() > MOST_ARROWS {
            return Err(ModelError::LimitExceeded { limit: "arrows" });
        }
        for (index, object) in objects.iter().enumerate() {
            if !object.place.iter().all(|v| v.is_finite()) {
                return Err(ModelError::NonFinite { index });
            }
            if !object
                .place
                .iter()
                .all(|v| (0.0..=MOST_COLUMNS).contains(v))
            {
                return Err(ModelError::InvalidDomain);
            }
        }
        let bends = arrows.iter().map(|a| a.bend);
        if let Some(index) = bends
            .into_iter()
            .position(|b| b.is_some_and(|b| !b.is_finite()))
        {
            return Err(ModelError::NonFinite { index });
        }
        let ids = objects.iter().map(|o| &o.id);
        let known = positions(ids)?;
        let ends = arrows.iter().map(|a| ends(&known, &a.from, &a.to));
        let ends: Vec<_> = ends.collect::<Result<_, _>>()?;
        let diagram = CommutativeDiagram {
            arrows: arrows.into_iter().zip(ends).collect(),
            objects,
            cells: Vec::new(),
            formulas: false,
            way: Vec::new(),
        };
        positions(diagram.ids())?;
        Ok(diagram)
    }

    /// The same with arrows between arrows.
    ///
    /// # Errors
    ///
    /// Those of [`Self::new`] for arrows.
    pub fn cells(mut self, cells: Vec<DiagramCell>) -> Result<CommutativeDiagram, ModelError> {
        if self.arrows.len() + cells.len() > MOST_ARROWS {
            return Err(ModelError::LimitExceeded { limit: "arrows" });
        }
        let known = positions(self.arrows.iter().map(|(a, _)| &a.id))?;
        let ends = cells.iter().map(|c| ends(&known, &c.from, &c.to));
        let ends: Vec<_> = ends.collect::<Result<_, _>>()?;
        self.cells = cells.into_iter().zip(ends).collect();
        positions(self.ids())?;
        Ok(self)
    }

    /// Names and labels have formulas between dollar signs. Without the feature `math` they stay as
    /// they are written.
    #[must_use]
    pub fn formulas(mut self) -> CommutativeDiagram {
        self.formulas = true;
        self
    }

    fn ids(&self) -> impl Iterator<Item = &Id> {
        let arrows = self.arrows.iter().map(|(a, _)| &a.id);
        let cells = self.cells.iter().map(|(c, _)| &c.id);
        self.objects
            .iter()
            .map(|o| &o.id)
            .chain(arrows)
            .chain(cells)
    }

    /// Its objects.
    pub fn objects(&self) -> &[DiagramObject] {
        &self.objects
    }

    /// Its arrows, without those between arrows.
    pub fn arrows(&self) -> impl Iterator<Item = &DiagramArrow> {
        self.arrows.iter().map(|(arrow, _)| arrow)
    }

    /// Lets arrows stand out that follow each other. If one is unknown or does not begin where the one
    /// before ends, or if there are more than [`MOST_ARROWS`], nothing changes and `false` comes back.
    /// No arrows take the way back.
    pub fn follow(&mut self, arrows: &[Id]) -> bool {
        if arrows.len() > MOST_ARROWS {
            return false;
        }
        let find = |id: &Id| self.arrows.iter().position(|(a, _)| a.id == *id);
        let Some(way) = arrows.iter().map(find).collect::<Option<Vec<_>>>() else {
            return false;
        };
        let meet = |pair: &[usize]| self.arrows[pair[0]].1[1] == self.arrows[pair[1]].1[0];
        if !way.windows(2).all(meet) {
            return false;
        }
        self.way = way;
        true
    }

    /// The arrows that stand out, in their order.
    pub fn way(&self) -> impl Iterator<Item = &DiagramArrow> {
        self.way.iter().map(|at| &self.arrows[*at].0)
    }
}

/// The position of each identity.
fn positions<'i>(ids: impl Iterator<Item = &'i Id>) -> Result<BTreeMap<&'i Id, usize>, ModelError> {
    let mut known = BTreeMap::new();
    for (at, id) in ids.enumerate() {
        if known.insert(id, at).is_some() {
            return Err(ModelError::DuplicateId { id: id.clone() });
        }
    }
    Ok(known)
}

fn ends(known: &BTreeMap<&Id, usize>, from: &Id, to: &Id) -> Result<[usize; 2], ModelError> {
    let find = |id: &Id| {
        let found = known.get(id).copied();
        found.ok_or_else(|| ModelError::UnknownId { id: id.clone() })
    };
    Ok([find(from)?, find(to)?])
}
