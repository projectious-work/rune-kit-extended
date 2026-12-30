//! The version history: the list beside the comparison.

use std::rc::Rc;

use rune::{El, Tx, col, row};
use rune_kit::Kit;

use super::state::{Restoring, VersionHistoryState};
use super::{compared, list, restore};
use crate::model::base::{Id, Loadable, RequestId};
use crate::model::form::Version;
use crate::view::messages::Messages;
use crate::view::tokens::measures;

/// What the user did.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum VersionHistoryEvent {
    /// Chose a version. The host gets its content, compares it with the present one and answers
    /// with [`VersionHistoryState::show`].
    Chosen {
        /// What the answer names.
        request: RequestId,
        /// The chosen version.
        version: Id,
    },
    /// Chose another version before this request was answered. The host can stop its work.
    Cancelled(RequestId),
    /// Confirmed that this version is to replace the present one. The host keeps the present
    /// version, restores this one and answers with [`VersionHistoryState::restored`] or
    /// [`VersionHistoryState::restore_failed`].
    Restore(Id),
}

type Handler<S> = Rc<dyn Fn(&mut S, VersionHistoryEvent, &mut Tx)>;

/// The functions through which the handlers reach the host.
pub(super) struct Link<S> {
    pub(super) state: fn(&S) -> &VersionHistoryState,
    pub(super) state_mut: fn(&mut S) -> &mut VersionHistoryState,
    pub(super) versions: fn(&S) -> &Loadable<Vec<Version>>,
    pub(super) emit: Option<Handler<S>>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            emit: self.emit.clone(),
            ..*self
        }
    }
}

impl<S: 'static> Link<S> {
    /// The chosen version, if the host still has it.
    pub(super) fn chosen<'a>(&self, s: &'a S) -> Option<&'a Version> {
        let chosen = (self.state)(s).chosen.as_ref()?;
        match (self.versions)(s) {
            Loadable::Ready(versions) => versions.iter().find(|v| v.id == *chosen),
            _ => None,
        }
    }

    pub(super) fn choose(&self, s: &mut S, version: Id, tx: &mut Tx) {
        let Some(emit) = &self.emit else {
            return;
        };
        if (self.state)(s).chosen.as_ref() == Some(&version) {
            return;
        }
        let open = (self.state)(s).request;
        let request = (self.state_mut)(s).choose(version.clone());
        if let Some(open) = open {
            emit(s, VersionHistoryEvent::Cancelled(open), tx);
        }
        emit(s, VersionHistoryEvent::Chosen { request, version }, tx);
    }

    /// Asks the host to restore the version that the user confirmed.
    pub(super) fn restore(&self, s: &mut S, tx: &mut Tx) {
        let chosen = self.chosen(s).filter(|v| !v.present);
        let chosen = chosen.map(|v| (v.id.clone(), v.time.clone()));
        let state = (self.state_mut)(s);
        if state.restoring != Restoring::Asking {
            return;
        }
        state.restoring = Restoring::No;
        // The button that asked goes when the host is done, so the focus moves to the list.
        tx.focus(format!("{}/list", state.key), tx.by_keys());
        if let (Some((id, time)), Some(emit)) = (chosen, &self.emit) {
            state.restoring = Restoring::Waiting(time);
            emit(s, VersionHistoryEvent::Restore(id), tx);
        }
    }
}

/// The versions of a record or document, each to compare with the present one and to restore.
/// The host owns the versions and the state, and does what a [`VersionHistoryEvent`] asks for or
/// not.
///
/// ```
/// # use rune_kit_extended::model::base::Loadable;
/// # use rune_kit_extended::model::form::{RecordField, Version};
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::patterns::{
/// #     VersionComparison, VersionHistory, VersionHistoryEvent, VersionHistoryState,
/// # };
/// struct App {
///     versions: Loadable<Vec<Version>>,
///     history: VersionHistoryState,
/// }
/// # fn earlier() -> Vec<RecordField> { Vec::new() }
/// # fn present() -> Vec<RecordField> { Vec::new() }
/// let app = App {
///     versions: Loadable::Ready(vec![
///         Version::new("2", "Today, 09:14").author("Ada").present(),
///         Version::new("1", "Monday, 16:02").author("Ben").note("First draft"),
///     ]),
///     history: VersionHistoryState::new("history"),
/// };
/// let mut layer = Vec::new();
/// let element = VersionHistory::new(
///     |app: &App| &app.history,
///     |app: &mut App| &mut app.history,
///     |app: &App| &app.versions,
/// )
/// .on_event(|app, event, _| match event {
///     VersionHistoryEvent::Chosen { request, .. } => {
///         let compared = match VersionComparison::of_record(&earlier(), &present()) {
///             Ok(compared) => Loadable::Ready(compared),
///             Err(error) => Loadable::Failed(error.to_string()),
///         };
///         let _ = app.history.show(request, compared);
///     }
///     // Here the host keeps the present version and restores the chosen one.
///     VersionHistoryEvent::Restore(_) => {
///         let _ = app.history.restored();
///     }
///     _ => {}
/// })
/// .build(&app, &Kit::neutral(false), &mut layer);
/// ```
#[must_use = "build gives the element"]
pub struct VersionHistory<S> {
    link: Link<S>,
    stacked: bool,
    restorable: bool,
}

impl<S: 'static> VersionHistory<S> {
    /// A history of the host's versions, in its order, with the state that the host keeps.
    pub fn new(
        state: fn(&S) -> &VersionHistoryState,
        state_mut: fn(&mut S) -> &mut VersionHistoryState,
        versions: fn(&S) -> &Loadable<Vec<Version>>,
    ) -> VersionHistory<S> {
        VersionHistory {
            link: Link {
                state,
                state_mut,
                versions,
                emit: None,
            },
            stacked: false,
            restorable: true,
        }
    }

    /// Reports what the user did. Without it no version can be chosen.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, VersionHistoryEvent, &mut Tx) + 'static,
    ) -> VersionHistory<S> {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// The list above the comparison instead of beside it, for a narrow place.
    pub fn stacked(mut self, on: bool) -> VersionHistory<S> {
        self.stacked = on;
        self
    }

    /// Whether the user may restore versions; `true` by default. The host checks each
    /// [`VersionHistoryEvent::Restore`] itself, too.
    pub fn restorable(mut self, on: bool) -> VersionHistory<S> {
        self.restorable = on;
        self
    }

    /// The element, which takes the size its parent gives it. The question before restoring goes
    /// to `layer`.
    pub fn build(self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let state = (self.link.state)(s);
        let messages = kit.ext::<Messages>();
        let space = measures(kit).space;
        let versions = list::list(&self.link, s, kit, &messages);
        let there =
            matches!((self.link.versions)(s), Loadable::Ready(versions) if !versions.is_empty());
        let frame = if self.stacked { col() } else { row() };
        let frame = frame
            .key(state.key.clone())
            .role("group")
            .label(messages.history.clone())
            .grow(1.0)
            .min_w(0.0)
            .min_h(0.0)
            .self_stretch()
            .gap(space.group);
        if !there {
            // What stands in the place of the list has the whole width.
            return frame.child(versions);
        }
        let side = col().min_h(0.0).self_stretch().child(versions);
        let side = if self.stacked {
            side.h(LIST_HEIGHT)
        } else {
            side.w(LIST_WIDTH)
        };
        restore::ask(&self.link, s, kit, layer);
        let how = [self.restorable, self.stacked];
        let compared = compared::pane(&self.link, s, kit, &messages, how);
        frame.child(side).child(compared)
    }
}

/// The width of the list beside the comparison, and its height above it, in points.
const LIST_WIDTH: f32 = 240.0;
const LIST_HEIGHT: f32 = 180.0;

/// What the story shows: every version, and the comparison of a record or of a text. It is here
/// because `view.stories` may not use `model.form`.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_history(kit: &Kit, of_text: bool) -> El {
    use super::state::{VersionComparison, VersionLimits};
    use crate::model::form::RecordField;

    let versions = [
        Version::new("3", "Today, 09:14").author("Ada").present(),
        Version::new("2", "Monday, 16:02")
            .author("Ben")
            .note("Dates agreed with the supplier"),
        Version::new("1", "1 December, 11:30").author("Ada"),
    ];
    let chosen = Id::new("2");
    let messages = kit.ext::<Messages>();
    let compared = if of_text {
        let earlier = "# Delivery\n\nThe parts arrive on 12 May.\n\nAsk Ben for the papers.\n";
        let present = "# Delivery\n\nThe parts arrive on 19 May.\n\nThe papers are in the box.\n";
        VersionComparison::of_text(earlier, present, &VersionLimits::default())
    } else {
        let field = RecordField::new;
        VersionComparison::of_record(
            &[
                field("title", "Title", "Delivery"),
                field("date", "Date", "12 May"),
                field("room", "Room", "2.14"),
            ],
            &[
                field("title", "Title", "Delivery"),
                field("date", "Date", "19 May"),
                field("owner", "Owner", "Ada"),
            ],
        )
    };
    let mut state = VersionHistoryState::new("history");
    let request = state.choose(chosen.clone());
    if let Ok(compared) = compared {
        let _ = state.show(request, Loadable::Ready(compared));
    }
    let space = measures(kit).space;
    let room = crate::model::base::effort::Room::new();
    let rows = versions
        .iter()
        .map(|v| list::version_row(kit, &messages, &room, v, v.id == chosen));
    let list = col()
        .role("listbox")
        .label(messages.history_list.clone())
        .w(LIST_WIDTH)
        .children(rows);
    let compared = compared::still(&state, &versions[1], kit, &messages);
    row()
        .role("group")
        .label(messages.history.clone())
        .w(STORY_WIDTH)
        .gap(space.group)
        .child(list)
        .child(compared)
        .inert()
}

#[cfg(feature = "stories")]
const STORY_WIDTH: f32 = 880.0;
