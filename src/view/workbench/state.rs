//! `DashboardState`: the layout of a dashboard and the drag that is under way.

use super::layout::DashboardLayout;
use crate::model::base::{Id, ModelError};

/// The state of a [`Dashboard`](super::Dashboard), which the host stores.
#[derive(Clone, Debug)]
pub struct DashboardState {
    pub(super) key: String,
    panels: Vec<Id>,
    layout: DashboardLayout,
    /// What a drag of a divider shows before it ends.
    pub(super) preview: Option<DashboardLayout>,
    /// Whether the pointer is over the dashboard.
    pub(super) over: bool,
}

impl DashboardState {
    /// The dashboard with the element key `key`, which has the panels `panels` and starts with
    /// `layout`. A layout that does not fit them is refused (see [`DashboardLayout::check`]).
    pub fn new(
        key: impl Into<String>,
        panels: impl IntoIterator<Item = Id>,
        layout: DashboardLayout,
    ) -> Result<DashboardState, ModelError> {
        let panels: Vec<Id> = panels.into_iter().collect();
        layout.check(&panels)?;
        Ok(DashboardState {
            key: key.into(),
            panels,
            layout,
            preview: None,
            over: false,
        })
    }

    /// The layout, which the host can keep.
    pub fn layout(&self) -> &DashboardLayout {
        &self.layout
    }

    /// Applies a kept layout. On an error nothing changes. This reports no event.
    pub fn set_layout(&mut self, layout: DashboardLayout) -> Result<(), ModelError> {
        layout.check(&self.panels)?;
        self.layout = layout;
        self.preview = None;
        Ok(())
    }

    /// The panels that are not shown: those the user closed, in that order, then those that the
    /// layout does not name.
    pub fn closed(&self) -> Vec<&Id> {
        let shown = self.layout.panels();
        let mut out: Vec<&Id> = self.layout.closed.iter().map(|c| &c.id).collect();
        for id in &self.panels {
            if !shown.contains(&id) && !out.contains(&id) {
                out.push(id);
            }
        }
        out
    }

    /// The layout to draw.
    pub(super) fn drawn(&self) -> &DashboardLayout {
        self.preview.as_ref().unwrap_or(&self.layout)
    }

    /// Takes `next` as the layout; the new layout if it differs.
    pub(super) fn commit(&mut self, next: DashboardLayout) -> Option<DashboardLayout> {
        self.preview = None;
        if next == self.layout {
            return None;
        }
        self.layout = next;
        Some(self.layout.clone())
    }
}
