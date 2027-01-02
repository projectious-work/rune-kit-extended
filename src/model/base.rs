//! Module `model.base`: what every model shares.
//!
//! So far: identities, `Loadable` and the errors of the models. `RequestId`, `Applied`, `Limits` and
//! `LinkContext` come with the features that use them.

#[cfg(feature = "patterns")]
use std::borrow::Cow;
use std::fmt;

#[cfg(any(
    feature = "algorithms",
    feature = "bibliography",
    feature = "biology",
    feature = "chemistry",
    feature = "chess",
    feature = "chords",
    feature = "diagrams",
    feature = "document-view",
    feature = "drawings",
    feature = "math",
    feature = "viewers",
))]
// Each notation uses a part of it.
#[cfg_attr(
    not(all(
        feature = "algorithms",
        feature = "biology",
        feature = "chemistry",
        feature = "chess",
        feature = "chords",
        feature = "diagrams",
        feature = "drawings",
        feature = "viewers"
    )),
    allow(dead_code)
)]
pub(crate) mod aid;
mod block;
#[cfg(any(
    feature = "data-grid",
    feature = "diagrams",
    feature = "document-view",
    feature = "patterns"
))]
pub(crate) mod effort;
mod joint;
mod link;
#[cfg(any(feature = "drawings", feature = "viewers"))]
// Only the texts of timing diagrams and bit fields ask for the path.
#[cfg_attr(not(feature = "drawings"), allow(dead_code))]
pub(crate) mod nested;
mod people;
mod presence;
mod rows;
#[cfg(feature = "patterns")]
mod source;
#[cfg(any(feature = "canvas", feature = "document-view"))]
pub(crate) mod target;
pub(crate) mod unseen;

pub use block::{BlockError, BlockFault};
#[cfg(feature = "canvas")]
pub(crate) use joint::CHANGES;
pub use joint::{Edit, Joint, Received, Sent, Shared, Snapshot};
pub use link::{LinkChange, LinkContext, LinkEvent, LinkFilter, LinkRange};
pub use people::{PEOPLE, People, Person};
pub use presence::{Presence, Spot};
pub use rows::{JointRows, RowChange};
#[cfg(feature = "patterns")]
pub use source::{MOST_AIDED, SourceHint, SourceMistake, SourceOption, fitting};

/// The identity of a layer, an item or another member of a collection: an opaque string
/// (`RKA-023`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Id(String);

impl Id {
    /// An identity with this text.
    pub fn new(value: impl Into<String>) -> Id {
        Id(value.into())
    }

    /// The text, unchanged.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The identity as one part of an element key, whose parts `/` separates: without that sign,
    /// so that no identity can make the key of another element.
    #[cfg(feature = "patterns")]
    pub(crate) fn key_part(&self) -> Cow<'_, str> {
        if self.0.contains(['%', '/']) {
            self.0.replace('%', "%25").replace('/', "%2F").into()
        } else {
            self.0.as_str().into()
        }
    }
}

impl fmt::Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(any(feature = "conditions", feature = "data-grid"))]
/// How the parts of a group come together.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Join {
    /// Every part has to hold.
    #[default]
    All,
    /// One part is enough.
    Any,
}

/// The identity of a request to the host. It increases for each view (`RKA-020`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RequestId(pub u64);

/// What a state did with the host's answer to a request (`RKA-021`).
#[must_use = "a stale answer has to be thrown away"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Applied {
    /// It is the answer to the open request.
    Accepted,
    /// The request was replaced or answered before. Nothing changed.
    Stale,
}

/// Data that may not be there yet (`RKA-022`).
#[derive(Clone, Debug, PartialEq)]
pub enum Loadable<T> {
    /// The host is still getting it.
    Loading,
    /// It is there.
    Ready(T),
    /// The host looked and there is none.
    Empty,
    /// Getting it failed; the text is for the user.
    Failed(String),
}

/// Why a model refused data. `index` is the position in the slice, or 0 and 1 for the two
/// arguments of a window.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum ModelError {
    /// A number is not finite.
    #[error("the value at index {index} is not finite")]
    NonFinite {
        /// Where the value is.
        index: usize,
    },
    /// A range or width is empty, reversed or too narrow for its values.
    #[error("the domain is empty or too narrow")]
    InvalidDomain,
    /// Values that must not decrease, or must increase, do not.
    #[error("the value at index {index} is out of order")]
    OutOfOrder {
        /// The first value that is out of order.
        index: usize,
    },
    /// A candle whose open or close is outside its low to high range.
    #[error("the candle at index {index} has a value outside its low to high range")]
    InvalidCandle {
        /// Which candle.
        index: usize,
    },
    /// An interval that ends before it starts.
    #[error("the interval at index {index} ends before it starts")]
    InvalidInterval {
        /// Which interval.
        index: usize,
    },
    /// An identity that occurs twice.
    #[error("the identity {id} occurs twice")]
    DuplicateId {
        /// The repeated identity.
        id: Id,
    },
    /// An identity that the collection does not have.
    #[error("the identity {id} is unknown")]
    UnknownId {
        /// The identity that was asked for.
        id: Id,
    },
    /// An exact number that does not fit.
    #[error("an exact number exceeds the decimal range")]
    Overflow,
    /// Input larger than a limit.
    #[error("the input exceeds the limit {limit}")]
    LimitExceeded {
        /// The name of the limit.
        limit: &'static str,
    },
    /// Text that a column cannot read. The text itself is not part of the error (`RKA-060`).
    #[error("the text at index {index} is no value of its column")]
    InvalidNumber {
        /// Which field, counted row by row.
        index: usize,
    },
    /// A pasted range that does not fit the cells at the cursor.
    #[error("the pasted range does not fit the target cells")]
    PasteShape,
    /// Stored data of a layout that this release does not know.
    #[error("the schema version {version} is not supported")]
    UnsupportedVersion {
        /// The version that was found.
        version: u32,
    },
    /// A time zone name that the built-in database does not have.
    #[error("the time zone is unknown")]
    UnknownZone,
    /// A dependency lag beyond 3,650 days.
    #[error("the lag of the dependency at index {index} is too long")]
    InvalidLag {
        /// Which dependency.
        index: usize,
    },
    /// Dependencies that form a cycle.
    #[error("the dependencies form a cycle")]
    DependencyCycle {
        /// The tasks in it, in its order.
        ids: Vec<Id>,
    },
    /// Tasks that are their own ancestors.
    #[error("the parents of tasks form a cycle")]
    ParentCycle {
        /// The tasks in it.
        ids: Vec<Id>,
    },
    /// A progress outside 0 to 1. A progress that is not a number is [`ModelError::NonFinite`].
    #[error("the progress of the task at index {index} is outside 0 to 1")]
    InvalidProgress {
        /// Which task.
        index: usize,
    },
    /// A resource whose capacity of a day is outside 1 minute to 24 hours.
    #[error("the capacity of the resource at index {index} is out of range")]
    InvalidCapacity {
        /// Which resource.
        index: usize,
    },
    /// An assignment whose work or share is zero or beyond its limit.
    #[error("the units of the assignment at index {index} are out of range")]
    InvalidUnits {
        /// Which assignment.
        index: usize,
    },
}

impl ModelError {
    /// The stable code of the error (`RKA-026`).
    pub fn code(&self) -> &'static str {
        match self {
            ModelError::NonFinite { .. } => "non_finite",
            ModelError::InvalidDomain => "invalid_domain",
            ModelError::OutOfOrder { .. } => "out_of_order",
            ModelError::InvalidCandle { .. } => "invalid_candle",
            ModelError::InvalidInterval { .. } => "invalid_interval",
            ModelError::DuplicateId { .. } => "duplicate_id",
            ModelError::UnknownId { .. } => "unknown_id",
            ModelError::Overflow => "overflow",
            ModelError::LimitExceeded { .. } => "limit_exceeded",
            ModelError::InvalidNumber { .. } => "invalid_number",
            ModelError::PasteShape => "paste_shape",
            ModelError::UnsupportedVersion { .. } => "unsupported_version",
            ModelError::UnknownZone => "unknown_zone",
            ModelError::InvalidLag { .. } => "invalid_lag",
            ModelError::InvalidCapacity { .. } => "invalid_capacity",
            ModelError::InvalidUnits { .. } => "invalid_units",
            ModelError::DependencyCycle { .. } | ModelError::ParentCycle { .. } => {
                "dependency_cycle"
            }
            ModelError::InvalidProgress { .. } => "invalid_domain",
        }
    }
}
