//! `DockingState`: the arrangement of a docking area and what is under way in it.

use super::layout::{DockingLayout, GroupId, PanelGroup};
use super::moves::PanelTarget;
use crate::model::base::{Id, ModelError};

/// The state of a [`Docking`](super::Docking), which the host stores.
#[derive(Clone, Debug)]
pub struct DockingState {
    pub(super) key: String,
    panels: Vec<Id>,
    layout: DockingLayout,
    /// What a drag shows before it ends.
    pub(super) preview: Option<DockingLayout>,
    /// The group that fills the area. It is no part of the layout.
    maximized: Option<GroupId>,
    /// The group whose menu is open.
    pub(super) menu: Option<GroupId>,
    /// Where a dragged tab would go in the tabs of a group.
    pub(super) gap: Option<(GroupId, usize)>,
    /// Whether the pointer is over the area.
    pub(super) over: bool,
    /// The size of the area when it was last drawn, in points.
    pub(super) area: Option<[f32; 2]>,
    /// The panel that shows where all of them share one row of tabs.
    pub(super) single: Option<Id>,
}

impl DockingState {
    /// The area with the element key `key`, which has the panels `panels` and starts with
    /// `layout`. A layout that does not fit them is refused (see [`DockingLayout::check`]).
    pub fn new(
        key: impl Into<String>,
        panels: impl IntoIterator<Item = Id>,
        layout: DockingLayout,
    ) -> Result<DockingState, ModelError> {
        let panels: Vec<Id> = panels.into_iter().collect();
        layout.check(&panels)?;
        Ok(DockingState {
            key: key.into(),
            panels,
            layout,
            preview: None,
            maximized: None,
            menu: None,
            gap: None,
            over: false,
            area: None,
            single: None,
        })
    }

    /// The arrangement, which the host can keep.
    pub fn layout(&self) -> &DockingLayout {
        &self.layout
    }

    /// Applies a kept arrangement. On an error nothing changes. This reports no event, so a host
    /// with windows of its own opens and closes them itself afterwards.
    pub fn set_layout(&mut self, layout: DockingLayout) -> Result<(), ModelError> {
        layout.check(&self.panels)?;
        self.take(layout);
        Ok(())
    }

    /// The group that fills the area, if one does.
    pub fn maximized(&self) -> Option<GroupId> {
        self.maximized
    }

    /// Lets a docked or floating group fill the area, or with `None` shows all again. This reports no event.
    pub fn maximize(&mut self, group: Option<GroupId>) -> Result<(), ModelError> {
        if let Some(id) = group.filter(|id| !self.is_inside(*id)) {
            return Err(unknown(id));
        }
        self.maximized = group;
        Ok(())
    }

    /// Moves an open panel, or opens a closed one there. This reports no event.
    pub fn move_panel(&mut self, panel: &Id, target: PanelTarget) -> Result<(), ModelError> {
        if !self.panels.contains(panel) {
            return Err(ModelError::UnknownId { id: panel.clone() });
        }
        match target {
            PanelTarget::Tab(id, _) if self.layout.find(id).is_none() => return Err(unknown(id)),
            PanelTarget::Beside(id, _) if !self.layout.is_docked(id) => return Err(unknown(id)),
            _ => {}
        }
        let mut next = self.layout.clone();
        next.restore(panel);
        next.shift(panel, target);
        next.check(&self.panels)?;
        self.take(next);
        Ok(())
    }

    /// Brings a panel to the front, for example when the application found something in it. A closed
    /// panel opens again. This reports no event.
    pub fn show(&mut self, panel: &Id) -> Result<(), ModelError> {
        if !self.panels.contains(panel) {
            return Err(ModelError::UnknownId { id: panel.clone() });
        }
        let mut next = self.layout.clone();
        next.restore(panel);
        next.activate(panel);
        let group = next.group_of(panel).map(|group| group.id);
        if self.maximized.is_some() && self.maximized != group {
            self.maximized = None;
        }
        self.single = Some(panel.clone());
        self.take(next);
        Ok(())
    }

    /// Docks the group of a window that the user closed along the right edge. This reports no
    /// event, because the host knows that the window is gone. Call it when the window closes: the
    /// number of a group that is gone may later stand for another one.
    pub fn window_closed(&mut self, group: GroupId) {
        if self.layout.windows.iter().any(|g| g.id == group) {
            let mut next = self.layout.clone();
            next.dock_group(group, crate::view::workbench::layout::PanelSide::Right);
            self.take(next);
        }
    }

    /// The panels that are not open: those that the user closed, in that order, then those that
    /// the layout does not name.
    pub fn closed(&self) -> Vec<&Id> {
        let mut out: Vec<&Id> = self.layout.closed.iter().map(|c| &c.id).collect();
        for id in &self.panels {
            if self.layout.group_of(id).is_none() && !out.contains(&id) {
                out.push(id);
            }
        }
        out
    }

    /// The layout to draw.
    pub(super) fn drawn(&self) -> &DockingLayout {
        self.preview.as_ref().unwrap_or(&self.layout)
    }

    /// Takes `next` as the layout. Whether it differs.
    pub(super) fn commit(&mut self, next: DockingLayout) -> bool {
        self.preview = None;
        let differs = next != self.layout;
        if differs {
            self.take(next);
        }
        differs
    }

    fn take(&mut self, layout: DockingLayout) {
        self.layout = layout;
        self.preview = None;
        self.gap = None;
        self.maximized = self.maximized.filter(|id| self.is_inside(*id));
        self.menu = self.menu.filter(|id| self.layout.find(*id).is_some());
    }

    /// Whether the group stands in the area, not in a window of its own.
    pub(super) fn is_inside(&self, id: GroupId) -> bool {
        self.inside().any(|group| group.id == id)
    }

    /// The groups in the area: the docked ones, then the floating ones.
    pub(super) fn inside(&self) -> impl Iterator<Item = &PanelGroup> {
        let layout = self.drawn();
        let floating = layout.floating.iter().map(|f| &f.group);
        layout.docked().into_iter().chain(floating)
    }
}

/// The error for a group that is not there.
fn unknown(group: GroupId) -> ModelError {
    let id = Id::new(group.0.to_string());
    ModelError::UnknownId { id }
}
