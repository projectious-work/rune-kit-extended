//! What the version history remembers, and the comparison that the host hands to it.

use std::fmt;
use std::sync::Arc;

use rune_kit::diff::{DiffMode, DiffState, FileDiff};

use crate::model::base::effort::too_many_marks;
use crate::model::base::{Applied, Id, Loadable, ModelError, RequestId};
use crate::model::form::{ComparedField, RecordField, compare_records};

/// The most bytes of a line that Rune draws.
pub(super) const LINE_BYTES: usize = 4096;

/// The largest text that is compared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VersionLimits {
    /// Bytes of each of the two texts.
    pub document_bytes: usize,
}

impl Default for VersionLimits {
    fn default() -> VersionLimits {
        VersionLimits {
            document_bytes: 8_388_608,
        }
    }
}

/// How far two texts are alike.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Alike {
    /// Every byte.
    Whole,
    /// Every line, but not the characters that end the lines.
    Lines,
    /// Some line differs.
    No,
}

enum Compared {
    Text { alike: Alike, file: Box<FileDiff> },
    Record(Arc<[ComparedField]>),
}

/// An earlier version compared with the present one. Its debug output leaves the content out.
pub struct VersionComparison(Compared);

impl fmt::Debug for VersionComparison {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.0 {
            Compared::Text { .. } => "VersionComparison::Text",
            Compared::Record(_) => "VersionComparison::Record",
        })
    }
}

impl VersionComparison {
    /// Compares two texts line by line, and changed lines word by word.
    ///
    /// Above a limit nothing is compared, and neither is a text with far more marks over and under its
    /// letters than any language has (`paragraph_effort`). Large texts take a moment, so a host may do this away
    /// from the thread that draws.
    pub fn of_text(
        earlier: &str,
        present: &str,
        limits: &VersionLimits,
    ) -> Result<VersionComparison, ModelError> {
        if earlier.len().max(present.len()) > limits.document_bytes {
            return Err(ModelError::LimitExceeded {
                limit: "document_bytes",
            });
        }
        if [earlier, present]
            .iter()
            .any(|t| too_many_marks(t, LINE_BYTES))
        {
            return Err(ModelError::LimitExceeded {
                limit: "paragraph_effort",
            });
        }
        // Rune takes a text with this character for a binary file and shows nothing of it.
        let shown = |text: &str| text.replace('\0', "\u{2400}");
        let file = if earlier.contains('\0') || present.contains('\0') {
            FileDiff::from_texts("", &shown(earlier), &shown(present))
        } else {
            FileDiff::from_texts("", earlier, present)
        };
        let alike = if earlier == present {
            Alike::Whole
        } else if file.hunks.is_empty() {
            Alike::Lines
        } else {
            Alike::No
        };
        Ok(VersionComparison(Compared::Text {
            alike,
            file: Box::new(file),
        }))
    }

    /// Compares two records field by field, see [`compare_records`].
    pub fn of_record(
        earlier: &[RecordField],
        present: &[RecordField],
    ) -> Result<VersionComparison, ModelError> {
        let fields = compare_records(earlier, present)?;
        Ok(VersionComparison(Compared::Record(fields.into())))
    }

    /// Whether the user would see no difference: the same text, or the same value in every field.
    pub fn is_equal(&self) -> bool {
        match &self.0 {
            Compared::Text { alike, .. } => *alike == Alike::Whole,
            Compared::Record(fields) => fields.iter().all(ComparedField::is_same),
        }
    }
}

/// What the comparison shows. A text is in [`VersionHistoryState::text`].
pub(super) enum Shown {
    Text(Alike),
    Record(Arc<[ComparedField]>),
}

/// How restoring a version stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Restoring {
    /// Nobody asked for it.
    No,
    /// The user has to confirm it.
    Asking,
    /// The host is at it. The text is the time of the version.
    Waiting(String),
    /// It is done.
    Done(String),
    /// It failed, with the reason.
    Failed(String, String),
}

/// The state of a [`VersionHistory`](super::VersionHistory): the chosen version, its comparison and
/// the question before restoring. The host keeps it.
pub struct VersionHistoryState {
    pub(super) key: String,
    pub(super) chosen: Option<Id>,
    /// The request for the comparison of the chosen version, until it is answered.
    pub(super) request: Option<RequestId>,
    last_request: u64,
    pub(super) shown: Loadable<Shown>,
    /// Always there, because Rune's view borrows it; empty unless a text is shown.
    pub(super) text: DiffState,
    pub(super) two_columns: bool,
    pub(super) unfolded: bool,
    pub(super) restoring: Restoring,
    /// Counts the changes of what the rows show.
    pub(super) version: u64,
}

impl fmt::Debug for VersionHistoryState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VersionHistoryState")
            .field("key", &self.key)
            .field("chosen", &self.chosen)
            .field("two_columns", &self.two_columns)
            .field("unfolded", &self.unfolded)
            .finish_non_exhaustive()
    }
}

impl VersionHistoryState {
    /// A state without a chosen version. `key` starts the keys of the elements.
    pub fn new(key: impl Into<String>) -> VersionHistoryState {
        VersionHistoryState {
            key: key.into(),
            chosen: None,
            request: None,
            last_request: 0,
            shown: Loadable::Loading,
            text: DiffState::new(Vec::new()),
            two_columns: false,
            unfolded: false,
            restoring: Restoring::No,
            version: 0,
        }
    }

    /// The chosen version.
    pub fn chosen(&self) -> Option<&Id> {
        self.chosen.as_ref()
    }

    /// Chooses a version and opens the request for its comparison, which is loading until
    /// [`VersionHistoryState::show`] answers it. A request that was open is stale from now on.
    ///
    /// The view does this for a choice of the user. The host does it to compare the chosen version
    /// again after the present one has changed.
    pub fn choose(&mut self, version: Id) -> RequestId {
        self.clear();
        self.chosen = Some(version);
        self.last_request += 1;
        let request = RequestId(self.last_request);
        self.request = Some(request);
        request
    }

    /// Chooses no version.
    pub fn clear(&mut self) {
        self.chosen = None;
        self.request = None;
        self.shown = Loadable::Loading;
        self.text = DiffState::new(Vec::new());
        self.unfolded = false;
        // A version that the host is restoring stays known, so that its answer finds its place.
        if !matches!(self.restoring, Restoring::Waiting(_)) {
            self.restoring = Restoring::No;
        }
        self.version += 1;
    }

    /// Answers a request with the comparison, or with the reason why there is none. If the request
    /// was replaced or answered before, nothing changes. `Loading` leaves it open.
    pub fn show(&mut self, request: RequestId, comparison: Loadable<VersionComparison>) -> Applied {
        if self.request != Some(request) {
            return Applied::Stale;
        }
        if !matches!(comparison, Loadable::Loading) {
            self.request = None;
        }
        self.text = DiffState::new(Vec::new());
        self.shown = match comparison {
            Loadable::Loading => Loadable::Loading,
            Loadable::Empty => Loadable::Empty,
            Loadable::Failed(reason) => Loadable::Failed(reason),
            Loadable::Ready(VersionComparison(Compared::Record(fields))) => {
                Loadable::Ready(Shown::Record(fields))
            }
            Loadable::Ready(VersionComparison(Compared::Text { alike, file })) => {
                self.text = DiffState::new(vec![*file]);
                self.text.set_wrap(true);
                self.set_two_columns(self.two_columns);
                Loadable::Ready(Shown::Text(alike))
            }
        };
        self.version += 1;
        Applied::Accepted
    }

    /// Whether a text shows its versions beside each other instead of in one column.
    pub fn two_columns(&self) -> bool {
        self.two_columns
    }

    /// Shows the versions of a text beside each other, or in one column.
    pub fn set_two_columns(&mut self, on: bool) {
        self.two_columns = on;
        self.text.set_mode(if on {
            DiffMode::Split
        } else {
            DiffMode::Unified
        });
    }

    /// Whether what is alike in both versions is shown too.
    pub fn unfolded(&self) -> bool {
        self.unfolded
    }

    /// Shows or hides what is alike in both versions.
    pub fn set_unfolded(&mut self, on: bool) {
        self.unfolded = on;
        self.text.set_gaps_expanded(on);
        self.version += 1;
    }

    /// Whether the user may ask for restoring: the comparison shows, and no other version is being
    /// restored.
    pub(super) fn may_restore(&self) -> bool {
        matches!(self.shown, Loadable::Ready(_)) && !self.restoring()
    }

    /// Whether the host has yet to answer a [`Restore`](super::VersionHistoryEvent::Restore).
    pub fn restoring(&self) -> bool {
        matches!(self.restoring, Restoring::Waiting(_))
    }

    /// The host restored the version. No version is chosen any more. Without an open request
    /// nothing changes.
    pub fn restored(&mut self) -> Applied {
        let Restoring::Waiting(time) = &self.restoring else {
            return Applied::Stale;
        };
        let time = time.clone();
        self.restoring = Restoring::No;
        self.clear();
        self.restoring = Restoring::Done(time);
        Applied::Accepted
    }

    /// The host did not restore the version; `reason` is for the user. Without an open request
    /// nothing changes.
    pub fn restore_failed(&mut self, reason: impl Into<String>) -> Applied {
        let Restoring::Waiting(time) = &self.restoring else {
            return Applied::Stale;
        };
        self.restoring = Restoring::Failed(time.clone(), reason.into());
        Applied::Accepted
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn text(earlier: &str, present: &str) -> VersionComparison {
        VersionComparison::of_text(earlier, present, &VersionLimits::default()).unwrap()
    }

    fn alike(comparison: &VersionComparison) -> Alike {
        match &comparison.0 {
            Compared::Text { alike, .. } => *alike,
            Compared::Record(_) => Alike::No,
        }
    }

    #[test]
    fn vhi020_equal_means_every_byte() {
        assert_eq!(alike(&text("a\nb\n", "a\nb\n")), Alike::Whole);
        assert_eq!(alike(&text("a\r\nb\r\n", "a\nb\n")), Alike::Lines);
        assert!(!text("a\r\n", "a\n").is_equal());
        assert_eq!(alike(&text("a\nb\n", "a\nc\n")), Alike::No);
        assert_eq!(alike(&text("a\n", "a")), Alike::No, "the last line break");
        assert_eq!(alike(&text("", "a")), Alike::No);
    }

    #[test]
    fn vhi021_a_null_character_hides_no_difference() {
        let compared = text("a\0\nb\n", "a\0\nc\n");
        assert_eq!(alike(&compared), Alike::No);
        assert!(!text("a\0", "a").is_equal());
    }

    #[test]
    fn vhi023_a_host_can_compare_in_a_thread_of_its_own() {
        fn movable<T: Send + 'static>(_: T) {}
        movable(text("a", "b"));
    }

    #[test]
    fn vhi022_a_text_above_the_limit_is_refused_on_either_side() {
        let limits = VersionLimits { document_bytes: 3 };
        assert!(VersionComparison::of_text("abc", "abd", &limits).is_ok());
        for (earlier, present) in [("abcd", "a"), ("a", "abcd")] {
            let error = VersionComparison::of_text(earlier, present, &limits).unwrap_err();
            assert_eq!(error.code(), "limit_exceeded");
            assert!(!error.to_string().contains("abcd"));
        }
    }

    #[test]
    fn vhi031_only_the_open_request_can_be_answered() {
        let ready = || Loadable::Ready(text("x", "y"));
        let mut state = VersionHistoryState::new("h");
        let first = state.choose(Id::new("a"));
        let second = state.choose(Id::new("b"));
        let third = state.choose(Id::new("a"));
        assert!(first < second && second < third);
        assert_eq!(state.show(first, ready()), Applied::Stale);
        assert!(matches!(state.shown, Loadable::Loading));
        assert_eq!(state.show(third, Loadable::Loading), Applied::Accepted);
        assert_eq!(state.show(third, ready()), Applied::Accepted);
        assert!(matches!(
            state.shown,
            Loadable::Ready(Shown::Text(Alike::No))
        ));
        let again = state.show(third, Loadable::Failed("late".into()));
        assert_eq!(again, Applied::Stale, "answered before");
        state.clear();
        assert_eq!(state.show(third, ready()), Applied::Stale);
    }

    #[test]
    fn vhi044_only_an_open_request_can_be_answered() {
        let mut state = VersionHistoryState::new("h");
        assert_eq!(state.restored(), Applied::Stale);
        assert_eq!(state.restore_failed("no"), Applied::Stale);
        state.choose(Id::new("a"));
        state.restoring = Restoring::Waiting("Monday".into());
        state.choose(Id::new("b"));
        assert!(state.restoring(), "another choice does not lose it");
        assert_eq!(state.restored(), Applied::Accepted);
        assert_eq!(state.restoring, Restoring::Done("Monday".into()));
        assert_eq!(state.chosen(), None);
    }

    #[test]
    fn vhi061_debug_output_holds_no_content() {
        let mut state = VersionHistoryState::new("h");
        let request = state.choose(Id::new("a"));
        let compared = text("secret one", "secret two");
        assert!(!format!("{compared:?}").contains("secret"));
        let _ = state.show(request, Loadable::Ready(compared));
        state.restoring = Restoring::Waiting("secret".into());
        assert!(!format!("{state:?}").contains("secret"));
    }
}
