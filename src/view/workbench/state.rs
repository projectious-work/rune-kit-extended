//! `DashboardState`: the layout of a dashboard and the drag that is under way.

use std::collections::BTreeSet;

use super::layout::DashboardLayout;
use crate::model::base::{Id, ModelError, Presence};
use crate::view::patterns::people::with_presence;

/// The state of a [`Dashboard`](super::Dashboard), which the host stores.
#[derive(Clone, Debug)]
pub struct DashboardState {
    pub(super) key: String,
    panels: Vec<Id>,
    layout: DashboardLayout,
    /// What a drag of a divider shows before it ends.
    pub(super) preview: Option<DashboardLayout>,
    /// The shown panel that fills the dashboard. It is no part of the layout.
    maximized: Option<Id>,
    /// Whether the pointer is over the dashboard.
    pub(super) over: bool,
    /// Whether the dashboard was narrow when it was last laid out, and the panels that are folded
    /// then (`narrow-layouts`). Neither is a part of the layout.
    pub(super) narrow: bool,
    pub(super) folded: BTreeSet<Id>,
    presence: Presence,
}

with_presence!(DashboardState);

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
            maximized: None,
            over: false,
            narrow: false,
            folded: BTreeSet::new(),
            presence: Presence::default(),
        })
    }

    /// The layout, which the host can keep.
    pub fn layout(&self) -> &DashboardLayout {
        &self.layout
    }

    /// The panel that fills the dashboard, if one does.
    pub fn maximized(&self) -> Option<&Id> {
        self.maximized.as_ref()
    }

    /// Lets a shown panel fill the dashboard, or with `None` shows all panels again. The layout
    /// stays as it is. A panel that is not shown is refused. This reports no event.
    pub fn maximize(&mut self, panel: Option<Id>) -> Result<(), ModelError> {
        if let Some(id) = panel.as_ref().filter(|id| !self.shows(id)) {
            return Err(ModelError::UnknownId { id: id.clone() });
        }
        self.maximized = panel;
        Ok(())
    }

    fn shows(&self, panel: &Id) -> bool {
        self.layout.panels().contains(&panel)
    }

    /// Whether a control to maximize does something: one panel alone fills the dashboard anyway.
    pub(super) fn can_maximize(&self) -> bool {
        self.maximized.is_some() || self.layout.panels().len() > 1
    }

    /// Takes over a layout; a maximized panel that it does not show gives the dashboard back.
    fn take(&mut self, layout: DashboardLayout) {
        self.layout = layout;
        if self.maximized.as_ref().is_some_and(|id| !self.shows(id)) {
            self.maximized = None;
        }
    }

    /// Applies a kept layout. On an error nothing changes. This reports no event. A maximized panel
    /// stays maximized if the layout shows it.
    pub fn set_layout(&mut self, layout: DashboardLayout) -> Result<(), ModelError> {
        layout.check(&self.panels)?;
        self.take(layout);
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
        self.take(next);
        Some(self.layout.clone())
    }
}
