//! `DockingLayout`: which panels share their tabs, and where each group of tabs is.

use std::collections::BTreeSet;

use crate::model::base::{Id, ModelError};
use crate::view::workbench::layout::{PanelAxis, PanelSide};

/// The version of [`DockingLayout`] that this release writes.
pub const DOCKING_VERSION: u32 = 1;

/// The most panels that a layout holds, open and closed together.
pub const MAX_DOCKED: usize = 64;

/// The name of the limit in [`ModelError::LimitExceeded`].
const LIMIT: &str = "docking_panels";

/// The identity of a group of tabs, unique in its layout. It stays the same while the group moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GroupId(pub u32);

/// Panels that share one place, of which one shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PanelGroup {
    /// The identity of the group.
    pub id: GroupId,
    /// The panels in the order of their tabs; never empty in a valid layout.
    pub panels: Vec<Id>,
    /// The panel that shows.
    pub active: Id,
}

/// A part of the area: one group of tabs, or two parts.
#[derive(Clone, Debug, PartialEq)]
pub enum DockingNode {
    /// A group of tabs.
    Group(PanelGroup),
    /// Two parts, of which the first gets `ratio` of the space.
    Split {
        /// How the space is divided.
        axis: PanelAxis,
        /// The share of the first part, between 0 and 1.
        ratio: f32,
        /// The left or upper part.
        first: Box<DockingNode>,
        /// The right or lower part.
        second: Box<DockingNode>,
    },
}

/// Where a floating group stands, in points from the upper left corner of the area.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloatPlace {
    /// The distance from the left edge.
    pub x: f32,
    /// The distance from the upper edge.
    pub y: f32,
    /// The width.
    pub width: f32,
    /// The height.
    pub height: f32,
}

/// A group that floats over the others.
#[derive(Clone, Debug, PartialEq)]
pub struct FloatingGroup {
    /// The group.
    pub group: PanelGroup,
    /// Where it stands. A place outside the area is drawn at its edge.
    pub place: FloatPlace,
}

/// How a closed panel stood to the panel beside it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ClosedPlace {
    /// In the same tabs, after it.
    Tab,
    /// On this side of its group, with this share of the space that the two had.
    Beside(PanelSide, f32),
}

/// A panel that the user closed, and where it was.
#[derive(Clone, Debug, PartialEq)]
pub struct ClosedTab {
    /// The panel.
    pub id: Id,
    /// The panel it stood with or beside, if there was one.
    pub beside: Option<Id>,
    /// How it stood to that panel.
    pub place: ClosedPlace,
}

/// The arrangement of a docking area. A plain value that the host can keep and apply again.
#[derive(Clone, Debug, PartialEq)]
pub struct DockingLayout {
    /// The version of this layout of fields.
    pub schema_version: u32,
    /// The docked groups; `None` when there is none.
    pub root: Option<DockingNode>,
    /// The floating groups, from the back to the front.
    pub floating: Vec<FloatingGroup>,
    /// The groups that stand in a window of their own.
    pub windows: Vec<PanelGroup>,
    /// The closed panels, in the order they were closed.
    pub closed: Vec<ClosedTab>,
}

impl PanelGroup {
    /// A group whose first panel shows.
    pub fn new(id: u32, first: Id, others: impl IntoIterator<Item = Id>) -> PanelGroup {
        PanelGroup {
            id: GroupId(id),
            active: first.clone(),
            panels: std::iter::once(first).chain(others).collect(),
        }
    }
}

impl DockingNode {
    fn line(axis: PanelAxis, parts: impl IntoIterator<Item = DockingNode>) -> Option<DockingNode> {
        let mut parts: Vec<DockingNode> = parts.into_iter().collect();
        let mut joined = parts.pop()?;
        let mut count = 1.0;
        while let Some(part) = parts.pop() {
            count += 1.0;
            joined = DockingNode::split(axis, 1.0 / count, part, joined);
        }
        Some(joined)
    }

    /// Two parts, of which the first gets `ratio` of the space.
    pub fn split(
        axis: PanelAxis,
        ratio: f32,
        first: DockingNode,
        second: DockingNode,
    ) -> DockingNode {
        DockingNode::Split {
            axis,
            ratio,
            first: Box::new(first),
            second: Box::new(second),
        }
    }

    /// Parts side by side, all of the same width; `None` without parts.
    pub fn columns(parts: impl IntoIterator<Item = DockingNode>) -> Option<DockingNode> {
        DockingNode::line(PanelAxis::Horizontal, parts)
    }

    /// Parts one above the other, all of the same height; `None` without parts.
    pub fn rows(parts: impl IntoIterator<Item = DockingNode>) -> Option<DockingNode> {
        DockingNode::line(PanelAxis::Vertical, parts)
    }
}

impl From<PanelGroup> for DockingNode {
    fn from(group: PanelGroup) -> DockingNode {
        DockingNode::Group(group)
    }
}

impl DockingLayout {
    /// A layout with these docked groups and nothing else.
    pub fn new(root: Option<DockingNode>) -> DockingLayout {
        DockingLayout {
            schema_version: DOCKING_VERSION,
            root,
            floating: Vec::new(),
            windows: Vec::new(),
            closed: Vec::new(),
        }
    }

    /// The docked groups, from the upper left.
    pub fn docked(&self) -> Vec<&PanelGroup> {
        let mut out = Vec::new();
        let mut open: Vec<&DockingNode> = self.root.iter().collect();
        while let Some(node) = open.pop() {
            match node {
                DockingNode::Group(group) => out.push(group),
                DockingNode::Split { first, second, .. } => open.extend([&**second, &**first]),
            }
        }
        out
    }

    /// Every group: the docked ones, the floating ones and those in windows.
    pub fn groups(&self) -> Vec<&PanelGroup> {
        let mut out = self.docked();
        out.extend(self.floating.iter().map(|f| &f.group));
        out.extend(&self.windows);
        out
    }

    /// The group that holds the panel.
    pub fn group_of(&self, panel: &Id) -> Option<&PanelGroup> {
        let mut all = self.groups().into_iter();
        all.find(|group| group.panels.contains(panel))
    }

    /// Whether this layout can be used with the panels `known`: the version is the one of this
    /// release, every named panel is known and open or closed once, the identities of the groups
    /// differ, each group shows one of its panels, and every share and place is a usable number.
    pub fn check(&self, known: &[Id]) -> Result<(), ModelError> {
        if self.schema_version != DOCKING_VERSION {
            let version = self.schema_version;
            return Err(ModelError::UnsupportedVersion { version });
        }
        let mut names = Names::new(known);
        // A stack, so that a deep tree of a damaged file cannot exhaust the call stack.
        let mut open: Vec<&DockingNode> = self.root.iter().collect();
        while let Some(node) = open.pop() {
            match node {
                DockingNode::Group(group) => names.group(group)?,
                DockingNode::Split {
                    ratio,
                    first,
                    second,
                    ..
                } => {
                    share(*ratio)?;
                    if open.len() > MAX_DOCKED {
                        return Err(ModelError::LimitExceeded { limit: LIMIT });
                    }
                    open.extend([&**second, &**first]);
                }
            }
        }
        for floating in &self.floating {
            names.group(&floating.group)?;
            floating.place.check()?;
        }
        for group in &self.windows {
            names.group(group)?;
        }
        for closed in &self.closed {
            names.panel(&closed.id)?;
            if let ClosedPlace::Beside(_, n) = closed.place {
                share(n)?;
            }
            if let Some(beside) = closed.beside.as_ref().filter(|b| !known.contains(b)) {
                return Err(ModelError::UnknownId { id: beside.clone() });
            }
        }
        Ok(())
    }
}

fn share(n: f32) -> Result<(), ModelError> {
    if n > 0.0 && n < 1.0 {
        Ok(())
    } else {
        Err(ModelError::InvalidDomain)
    }
}

impl FloatPlace {
    fn check(&self) -> Result<(), ModelError> {
        let fields = [self.x, self.y, self.width, self.height];
        if let Some(index) = fields.iter().position(|n| !n.is_finite()) {
            return Err(ModelError::NonFinite { index });
        }
        if self.width > 0.0 && self.height > 0.0 {
            Ok(())
        } else {
            Err(ModelError::InvalidDomain)
        }
    }
}

/// The panels and groups that a check has met.
struct Names<'a> {
    known: &'a [Id],
    panels: BTreeSet<&'a Id>,
    groups: BTreeSet<GroupId>,
}

impl<'a> Names<'a> {
    fn new(known: &'a [Id]) -> Names<'a> {
        Names {
            known,
            panels: BTreeSet::new(),
            groups: BTreeSet::new(),
        }
    }

    fn panel(&mut self, id: &'a Id) -> Result<(), ModelError> {
        if !self.known.contains(id) {
            Err(ModelError::UnknownId { id: id.clone() })
        } else if !self.panels.insert(id) {
            Err(ModelError::DuplicateId { id: id.clone() })
        } else if self.panels.len() > MAX_DOCKED {
            Err(ModelError::LimitExceeded { limit: LIMIT })
        } else {
            Ok(())
        }
    }

    fn group(&mut self, group: &'a PanelGroup) -> Result<(), ModelError> {
        if !self.groups.insert(group.id) {
            let id = Id::new(group.id.0.to_string());
            return Err(ModelError::DuplicateId { id });
        }
        for panel in &group.panels {
            self.panel(panel)?;
        }
        if group.panels.contains(&group.active) {
            Ok(())
        } else {
            let id = group.active.clone();
            Err(ModelError::UnknownId { id })
        }
    }
}
