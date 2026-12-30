//! A ring in which every counted thing is one segment, such as the answers of a survey.

use super::{PARTS, limit, unique};
use crate::model::base::{Id, ModelError};

/// What a group means, which decides its color.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TallyTone {
    /// The color of its place, for groups without an order.
    #[default]
    Plain,
    /// The best answer.
    Best,
    /// A good answer.
    Good,
    /// Neither good nor bad.
    Neutral,
    /// A bad answer.
    Bad,
    /// The worst answer.
    Worst,
    /// No answer: an empty segment.
    Open,
}

/// Counted things under one name.
#[derive(Clone, Debug, PartialEq)]
pub struct TallyGroup {
    /// Its identity, unique within its chart.
    pub id: Id,
    /// Its name.
    pub title: String,
    /// How many there are.
    pub count: u32,
    /// What it means.
    pub tone: TallyTone,
}

impl TallyGroup {
    /// A group in the color of its place.
    pub fn new(id: impl Into<String>, title: impl Into<String>, count: u32) -> TallyGroup {
        TallyGroup {
            id: Id::new(id),
            title: title.into(),
            count,
            tone: TallyTone::default(),
        }
    }

    /// Says what the group means.
    #[must_use]
    pub fn tone(mut self, tone: TallyTone) -> TallyGroup {
        self.tone = tone;
        self
    }
}

/// Groups of counted things as one ring, in the host's order from the top and clockwise.
///
/// ```
/// use rune_kit_extended::model::chart::{SpecialSpec, Tally, TallyGroup, TallyTone};
///
/// let groups = vec![
///     TallyGroup::new("yes", "In favor", 14).tone(TallyTone::Good),
///     TallyGroup::new("no", "Against", 5).tone(TallyTone::Bad),
///     TallyGroup::new("none", "No vote", 6).tone(TallyTone::Open),
/// ];
/// let vote = Tally::new(groups)?.of("members");
/// assert_eq!(vote.total(), 25);
/// let spec = SpecialSpec::new("Vote of the board", vote);
/// # let _ = spec;
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Tally {
    groups: Vec<TallyGroup>,
    noun: String,
    total: u64,
}

impl Tally {
    /// These groups. One without anything keeps its name in the chart.
    ///
    /// # Errors
    ///
    /// [`ModelError::DuplicateId`] and [`ModelError::LimitExceeded`] for more than 100 groups.
    pub fn new(groups: Vec<TallyGroup>) -> Result<Tally, ModelError> {
        limit(groups.len(), PARTS, "special.parts")?;
        unique(groups.iter().map(|g| &g.id))?;
        let total = groups.iter().map(|g| u64::from(g.count)).sum();
        Ok(Tally {
            groups,
            noun: String::new(),
            total,
        })
    }

    /// What is counted, such as `participants`; it stands below the number in the middle.
    #[must_use]
    pub fn of(mut self, noun: impl Into<String>) -> Tally {
        self.noun = noun.into();
        self
    }

    /// The groups.
    pub fn groups(&self) -> &[TallyGroup] {
        &self.groups
    }

    /// What is counted.
    pub fn noun(&self) -> &str {
        &self.noun
    }

    /// How many there are in all groups.
    pub fn total(&self) -> u64 {
        self.total
    }

    /// The share of a group, from 0 to 1; `None` while there is nothing at all.
    pub fn share(&self, group: usize) -> Option<f64> {
        let count = self.groups.get(group)?.count;
        (self.total > 0).then(|| f64::from(count) / self.total as f64)
    }

    /// Where a group begins and ends on the ring, in turns.
    pub(crate) fn turns(&self, group: usize) -> [f32; 2] {
        let before = self.groups.iter().take(group).map(|g| u64::from(g.count));
        let from: u64 = before.sum();
        let count = self.groups.get(group).map_or(0, |g| u64::from(g.count));
        let turn = |n: u64| (n as f64 / self.total.max(1) as f64) as f32;
        [turn(from), turn(from + count)]
    }
}
