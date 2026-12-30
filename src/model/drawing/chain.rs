//! Chains of steps, such as the course of a process (`relations-and-chains`).

mod paint;
mod places;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use super::sketch::{Picture, Sketch};
use crate::model::base::{Id, ModelError};
use crate::model::graph::Direction;

/// The most steps of a chain, those of its branches included.
pub const MOST_CHAIN_STEPS: usize = 500;
/// The most branches of a chain.
pub const MOST_CHAIN_BRANCHES: usize = 100;

/// The shape of a [`ChainStep`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum StepShape {
    /// A rectangle: something is done.
    #[default]
    Box,
    /// A rectangle with round ends: the chain starts or ends.
    Round,
    /// A diamond: something is decided.
    Diamond,
    /// A hexagon: something has happened.
    Hexagon,
    /// A cylinder: something is stored.
    Cylinder,
    /// A sheet with a waved edge: a document.
    Document,
    /// A band with a point that fits into the next one. Several of them stand close together and
    /// need no arrows between them.
    Signal,
    /// A wide arrow that leads from the step before it to the next one.
    Arrow,
}

/// How far a [`ChainStep`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StepState {
    /// It is finished; a check mark says so.
    Done,
    /// It is the one that is worked on; it stands out.
    Current,
    /// It has not begun; its outline is dashed.
    Ahead,
}

/// One step of a [`Chain`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChainStep {
    id: Id,
    name: String,
    detail: Option<String>,
    shape: StepShape,
    state: Option<StepState>,
    series: usize,
    via: Option<String>,
}

impl ChainStep {
    /// A step in a rectangle.
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> ChainStep {
        ChainStep {
            id: Id::new(id),
            name: name.into(),
            detail: None,
            shape: StepShape::Box,
            state: None,
            series: 0,
            via: None,
        }
    }

    /// A line below its name, such as who does it.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> ChainStep {
        self.detail = Some(detail.into());
        self
    }

    /// Its shape.
    #[must_use]
    pub fn shape(mut self, shape: StepShape) -> ChainStep {
        self.shape = shape;
        self
    }

    /// How far it is.
    #[must_use]
    pub fn state(mut self, state: StepState) -> ChainStep {
        self.state = Some(state);
        self
    }

    /// Its color among those of the series, to show which steps belong together.
    #[must_use]
    pub fn series(mut self, series: usize) -> ChainStep {
        self.series = series;
        self
    }

    /// What the arrow to it says, such as the answer to a question.
    #[must_use]
    pub fn via(mut self, words: impl Into<String>) -> ChainStep {
        self.via = Some(words.into());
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

/// How the steps of a [`Chain`] follow each other on the sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Course {
    /// All in one line. Only this course takes branches.
    Line(Direction),
    /// In rows of so many steps, which run to the right and back again in turn.
    Rows(usize),
    /// On a circle, clockwise from the top, where the last step leads to the first one. Bands and
    /// wide arrows are rectangles there.
    Circle,
}

impl Default for Course {
    fn default() -> Course {
        Course::Line(Direction::Right)
    }
}

/// Steps beside the chain, which leave it at one step and may come back at a later one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChainBranch {
    from: Id,
    into: Option<Id>,
    before: bool,
    steps: Vec<ChainStep>,
}

impl ChainBranch {
    /// Steps that leave the chain at the step `from`, below it or to its right.
    pub fn new(from: impl Into<String>, steps: Vec<ChainStep>) -> ChainBranch {
        ChainBranch {
            from: Id::new(from),
            into: None,
            before: false,
            steps,
        }
    }

    /// The step at which it comes back; it stands after the one at which it leaves.
    #[must_use]
    pub fn into(mut self, step: impl Into<String>) -> ChainBranch {
        self.into = Some(Id::new(step));
        self
    }

    /// Puts it on the other side: above the chain or to its left.
    #[must_use]
    pub fn other_side(mut self) -> ChainBranch {
        self.before = true;
        self
    }
}

/// A branch with positions instead of identities.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Side {
    from: usize,
    into: Option<usize>,
    before: bool,
    /// The positions of its steps.
    steps: std::ops::Range<usize>,
}

/// Steps in their order, checked.
///
/// ```
/// use rune_kit_extended::model::drawing::{ChainBranch, Chain, Course, ChainStep, StepShape};
///
/// let chain = Chain::new(
///     Course::default(),
///     vec![
///         ChainStep::new("offer", "Write offer"),
///         ChainStep::new("check", "Correct?").shape(StepShape::Diamond),
///         ChainStep::new("send", "Send").via("yes"),
///     ],
///     vec![ChainBranch::new("check", vec![ChainStep::new("again", "Change").via("no")])],
/// )?;
/// assert_eq!(chain.steps().len(), 4);
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Chain {
    course: Course,
    /// Those of the chain, then those of each branch.
    steps: Vec<ChainStep>,
    trunk: usize,
    sides: Vec<Side>,
}

impl Chain {
    /// Checks the steps and branches.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] above [`MOST_CHAIN_STEPS`] or [`MOST_CHAIN_BRANCHES`], [`ModelError::DuplicateId`] for
    /// an identity that two steps have, [`ModelError::UnknownId`] for a branch at a step that is not
    /// in the chain itself, and [`ModelError::InvalidDomain`] for rows without steps, a branch without
    /// steps, one that comes back before it leaves, and any branch where the course is no line.
    pub fn new(
        course: Course,
        mut steps: Vec<ChainStep>,
        branches: Vec<ChainBranch>,
    ) -> Result<Chain, ModelError> {
        if branches.len() > MOST_CHAIN_BRANCHES {
            return Err(ModelError::LimitExceeded { limit: "branches" });
        }
        if steps.len() + branches.iter().map(|b| b.steps.len()).sum::<usize>() > MOST_CHAIN_STEPS {
            return Err(ModelError::LimitExceeded { limit: "steps" });
        }
        let line = matches!(course, Course::Line(_));
        if course == Course::Rows(0) || (!line && !branches.is_empty()) {
            return Err(ModelError::InvalidDomain);
        }
        let trunk = steps.len();
        let known: BTreeMap<Id, usize> = steps.iter().map(|s| s.id.clone()).zip(0..).collect();
        let find = |id: &Id| {
            let at = known.get(id).copied();
            at.ok_or_else(|| ModelError::UnknownId { id: id.clone() })
        };
        let mut sides = Vec::with_capacity(branches.len());
        for branch in branches {
            let from = find(&branch.from)?;
            let into = branch.into.as_ref().map(find).transpose()?;
            if branch.steps.is_empty() || into.is_some_and(|into| into <= from) {
                return Err(ModelError::InvalidDomain);
            }
            let first = steps.len();
            steps.extend(branch.steps);
            sides.push(Side {
                from,
                into,
                before: branch.before,
                steps: first..steps.len(),
            });
        }
        let mut seen = std::collections::BTreeSet::new();
        for step in &steps {
            if !seen.insert(&step.id) {
                return Err(ModelError::DuplicateId {
                    id: step.id.clone(),
                });
            }
        }
        Ok(Chain {
            course,
            steps,
            trunk,
            sides,
        })
    }

    /// All steps: those of the chain, then those of each branch.
    pub fn steps(&self) -> &[ChainStep] {
        &self.steps
    }

    /// The steps that come right after one, in the chain first and then in its branches.
    fn after(&self, at: usize) -> Vec<usize> {
        let mut after = Vec::new();
        if at + 1 < self.trunk {
            after.push(at + 1);
        } else if at + 1 == self.trunk && at > 0 && self.course == Course::Circle {
            after.push(0);
        }
        for side in &self.sides {
            if side.from == at {
                after.push(side.steps.start);
            }
            if side.steps.contains(&at) {
                let next = Some(at + 1).filter(|next| side.steps.contains(next));
                after.extend(next.or(side.into));
            }
        }
        after
    }

    /// How they follow each other.
    pub fn course(&self) -> Course {
        self.course
    }
}

impl Picture for Chain {
    fn sketch(&self, pen: &mut Sketch<'_>) {
        let count = self.steps.len().to_string();
        pen.summarize(match self.steps.len() {
            1 => pen.words("one step", &[]),
            _ => pen.words("{count} steps", &[("count", &count)]),
        });
        places::Places::of(self, pen).paint(self, pen);
    }
}
