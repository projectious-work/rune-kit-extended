//! What a catalog knows about a resource.

use crate::model::base::Id;

/// How a resource does. The order is the one in which an operator wants to see them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum ResourceStatus {
    /// It does not work.
    Failed,
    /// It works with limits.
    Degraded,
    /// It starts, stops or gets another version.
    Changing,
    /// Nobody could ask it.
    Unknown,
    /// It does its work.
    Healthy,
    /// It is off on purpose.
    Stopped,
}

impl ResourceStatus {
    /// All, from what needs help first.
    pub const ALL: [ResourceStatus; 6] = [
        ResourceStatus::Failed,
        ResourceStatus::Degraded,
        ResourceStatus::Changing,
        ResourceStatus::Unknown,
        ResourceStatus::Healthy,
        ResourceStatus::Stopped,
    ];
}

/// How close a use is to its limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum UsageLevel {
    /// Below both limits.
    Usual,
    /// From the first limit on.
    High,
    /// From the second limit on.
    Critical,
}

/// How much of something a resource uses.
#[derive(Clone, Debug, PartialEq)]
pub struct Usage {
    /// Of what, such as memory.
    pub label: String,
    /// The share of what there is, from 0 to 1. `None`, and any value that is not finite, is not
    /// known.
    pub share: Option<f64>,
    /// The figure as the host wants it to be read, such as `3.1 of 4 GB`.
    pub value: String,
    /// The shares from which a use is high and critical.
    pub limits: [f64; 2],
}

impl Usage {
    /// A use that is high from 75 % and critical from 90 % on.
    pub fn new(label: impl Into<String>, share: f64, value: impl Into<String>) -> Usage {
        Usage {
            label: label.into(),
            share: Some(share),
            value: value.into(),
            limits: [0.75, 0.9],
        }
    }

    /// A use that could not be measured.
    pub fn unknown(label: impl Into<String>) -> Usage {
        Usage {
            share: None,
            ..Usage::new(label, 0.0, "")
        }
    }

    /// Other limits.
    #[must_use]
    pub fn limits(mut self, high: f64, critical: f64) -> Usage {
        self.limits = [high, critical];
        self
    }

    /// The share that is drawn, if it is known: a resource can use more than it should.
    pub(super) fn drawn(&self) -> Option<f64> {
        let share = self.share.filter(|share| share.is_finite())?;
        Some(share.clamp(0.0, 1.0))
    }

    /// How close the use is to its limit; `None` if it is not known.
    pub fn level(&self) -> Option<UsageLevel> {
        let share = self.share.filter(|share| share.is_finite())?;
        let [high, critical] = self.limits;
        Some(if share >= critical {
            UsageLevel::Critical
        } else if share >= high {
            UsageLevel::High
        } else {
            UsageLevel::Usual
        })
    }
}

/// Something that runs: a service, a database, a machine.
#[derive(Clone, Debug, PartialEq)]
pub struct Resource {
    /// Unique in the catalog.
    pub id: Id,
    /// Its name.
    pub name: String,
    /// What it is, such as `Database`.
    pub kind: String,
    /// Where it is or whom it belongs to; empty if that says nothing.
    pub place: String,
    /// How it does.
    pub status: ResourceStatus,
    /// Why it does so, or since when; empty if there is nothing to say.
    pub note: String,
    /// What it uses. A card shows the first three.
    pub usage: Vec<Usage>,
}

impl Resource {
    /// A resource without a place, a note and figures.
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        kind: impl Into<String>,
        status: ResourceStatus,
    ) -> Resource {
        Resource {
            id: Id::new(id),
            name: name.into(),
            kind: kind.into(),
            place: String::new(),
            status,
            note: String::new(),
            usage: Vec::new(),
        }
    }

    /// Where it is or whom it belongs to.
    #[must_use]
    pub fn place(mut self, place: impl Into<String>) -> Resource {
        self.place = place.into();
        self
    }

    /// Why it does as it does.
    #[must_use]
    pub fn note(mut self, note: impl Into<String>) -> Resource {
        self.note = note.into();
        self
    }

    /// Adds a figure.
    #[must_use]
    pub fn usage(mut self, usage: Usage) -> Resource {
        self.usage.push(usage);
        self
    }
}
