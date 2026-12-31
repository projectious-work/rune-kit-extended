//! The way from a handler to the state and the host.

use std::rc::Rc;

use rune::{El, LiveRegion, TouchPhase, Tx, el};
use rune_kit::DockPath;

use super::layout::{DockingLayout, GroupId};
use super::state::DockingState;
use crate::model::base::Id;

/// What a [`Docking`](super::Docking) reports.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum DockingEvent {
    /// The user moved, resized, showed, closed or restored a panel; this is the layout now.
    LayoutChanged(DockingLayout),
    /// The group now belongs into a window of its own. The host opens it and draws it with
    /// [`Docking::build_window`](super::Docking::build_window).
    WindowOpened(GroupId),
    /// The group left its window or is empty. The host closes that window.
    WindowClosed(GroupId),
    /// The user let this group fill the area, or with `None` showed all again. The layout did not
    /// change by that.
    MaximizedChanged(Option<GroupId>),
}

type Emit<S> = Rc<dyn Fn(&mut S, DockingEvent, &mut Tx)>;

/// What a dragged tab carries. It names its area, so that another one ignores it.
pub(super) struct TabDrag {
    pub(super) area: String,
    pub(super) panel: Id,
    /// The docked group that has only this panel. Dropping it on itself changes nothing.
    pub(super) alone: Option<u32>,
}

pub(super) struct Link<S> {
    pub(super) get: Rc<dyn Fn(&S) -> &DockingState>,
    pub(super) get_mut: Rc<dyn Fn(&mut S) -> &mut DockingState>,
    pub(super) emit: Option<Emit<S>>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            get: Rc::clone(&self.get),
            get_mut: Rc::clone(&self.get_mut),
            emit: self.emit.clone(),
        }
    }
}

impl<S: 'static> Link<S> {
    fn send(&self, s: &mut S, event: DockingEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    /// Takes a completed change and reports it, and every window that came or went by it.
    pub(super) fn commit(&self, s: &mut S, next: DockingLayout, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let filled = state.maximized();
        let before = windows(state.layout());
        if !state.commit(next) {
            return;
        }
        let (layout, now) = (state.layout().clone(), state.maximized());
        let after = windows(&layout);
        self.send(s, DockingEvent::LayoutChanged(layout), tx);
        for id in before.iter().filter(|id| !after.contains(id)) {
            self.send(s, DockingEvent::WindowClosed(*id), tx);
        }
        for id in after.iter().filter(|id| !before.contains(id)) {
            self.send(s, DockingEvent::WindowOpened(*id), tx);
        }
        if filled != now {
            self.send(s, DockingEvent::MaximizedChanged(now), tx);
        }
    }

    /// One completed change of the layout.
    pub(super) fn change(&self, s: &mut S, tx: &mut Tx, step: impl FnOnce(&mut DockingLayout)) {
        let mut next = (self.get)(s).drawn().clone();
        step(&mut next);
        self.commit(s, next, tx);
    }

    /// Shows a change that is not complete yet.
    pub(super) fn preview(&self, s: &mut S, step: impl FnOnce(&mut DockingLayout)) {
        let state = (self.get_mut)(s);
        let mut next = state.layout().clone();
        step(&mut next);
        state.preview = Some(next);
    }

    /// Lets a group fill the area, or shows all again.
    pub(super) fn maximize(&self, s: &mut S, group: Option<GroupId>, said: &str, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if state.maximized() == group || state.maximize(group).is_err() {
            return;
        }
        tx.announce(said.to_owned(), LiveRegion::Polite);
        self.send(s, DockingEvent::MaximizedChanged(group), tx);
    }

    // As in the dashboard, `Dock` does not say when a drag of a divider ends: the pointer's
    // change is only shown until `release` takes it.

    /// A divider moved.
    pub(super) fn resize(&self, s: &mut S, path: &DockPath, ratio: f32, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let mut next = state.drawn().clone();
        next.resize(path, ratio);
        if state.over && !tx.by_keys() {
            state.preview = Some(next);
        } else {
            self.commit(s, next, tx);
        }
    }

    /// Nothing holds the pointer: the preview, if any, is what the user chose.
    pub(super) fn release(&self, s: &mut S, tx: &mut Tx) {
        if let Some(next) = (self.get_mut)(s).preview.take() {
            self.commit(s, next, tx);
        } else {
            tx.live_only();
        }
    }

    pub(super) fn hover(&self, s: &mut S, inside: bool, tx: &mut Tx) {
        (self.get_mut)(s).over = inside;
        if inside {
            tx.live_only();
        } else {
            self.release(s, tx);
        }
    }

    pub(super) fn touch(&self, s: &mut S, phase: TouchPhase, tx: &mut Tx) {
        match phase {
            TouchPhase::Started => {
                self.release(s, tx);
                (self.get_mut)(s).over = true;
            }
            TouchPhase::Ended | TouchPhase::Cancelled => self.hover(s, false, tx),
            TouchPhase::Moved => tx.live_only(),
        }
    }

    /// Lies over the docked groups while a drag of a divider is shown. Rune tells an element that
    /// appears under a held pointer about it only when the pointer is let go.
    pub(super) fn end_of_drag(&self, key: &str) -> El {
        let link = self.clone();
        el().key(format!("{key}/release"))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .a11y_hidden()
            .on_hover_change(move |s: &mut S, inside, tx| {
                if inside {
                    link.release(s, tx);
                } else {
                    tx.live_only();
                }
            })
    }
}

fn windows(layout: &DockingLayout) -> Vec<GroupId> {
    layout.windows.iter().map(|group| group.id).collect()
}
