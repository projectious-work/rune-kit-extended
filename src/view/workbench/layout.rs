//! `DashboardLayout`: where the panels are, as a value of its own.
//!
//! It does not use Rune's `DockLayout` as its form, so that a kept layout does not depend on a Rune
//! revision. For drawing and moving it becomes one, and Rune's operations do the work.

use std::collections::BTreeSet;

use rune_kit::{DockAxis, DockDropTarget, DockEdge, DockLayout, DockNode};

use crate::model::base::{Id, ModelError};

/// The version of [`DashboardLayout`] that this release writes.
pub const SCHEMA_VERSION: u32 = 1;

/// The most panels that a layout holds.
pub const MAX_PANELS: usize = 64;

/// How a split divides its space.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelAxis {
    /// Side by side.
    Horizontal,
    /// One above the other.
    Vertical,
}

/// A side of a panel or of the dashboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelSide {
    /// Left.
    Left,
    /// Right.
    Right,
    /// Top.
    Top,
    /// Bottom.
    Bottom,
}

/// A part of the dashboard: one panel, or two parts.
#[derive(Clone, Debug, PartialEq)]
pub enum DashboardNode {
    /// A panel.
    Panel(Id),
    /// Two parts, of which the first gets `ratio` of the space.
    Split {
        /// How the space is divided.
        axis: PanelAxis,
        /// The share of the first part, between 0 and 1.
        ratio: f32,
        /// The left or upper part.
        first: Box<DashboardNode>,
        /// The right or lower part.
        second: Box<DashboardNode>,
    },
}

/// A panel that the user closed, and where it was.
#[derive(Clone, Debug, PartialEq)]
pub struct ClosedPanel {
    /// The panel.
    pub id: Id,
    /// The panel it sat beside, if there was one.
    pub beside: Option<Id>,
    /// On which side of that panel it sat.
    pub side: PanelSide,
    /// Its share of the space that the two had.
    pub share: f32,
}

/// Where the panels of a dashboard are. A plain value that the host can keep and apply again.
#[derive(Clone, Debug, PartialEq)]
pub struct DashboardLayout {
    /// The version of this layout of fields.
    pub schema_version: u32,
    /// The shown panels; `None` when every panel is closed.
    pub root: Option<DashboardNode>,
    /// The closed panels, in the order they were closed.
    pub closed: Vec<ClosedPanel>,
}

impl Default for DashboardLayout {
    fn default() -> DashboardLayout {
        DashboardLayout::of(None)
    }
}

impl From<PanelAxis> for DockAxis {
    fn from(axis: PanelAxis) -> DockAxis {
        match axis {
            PanelAxis::Horizontal => DockAxis::Horizontal,
            PanelAxis::Vertical => DockAxis::Vertical,
        }
    }
}

impl From<DockAxis> for PanelAxis {
    fn from(axis: DockAxis) -> PanelAxis {
        match axis {
            DockAxis::Horizontal => PanelAxis::Horizontal,
            DockAxis::Vertical => PanelAxis::Vertical,
        }
    }
}

impl PanelSide {
    pub(super) fn edge(self) -> DockEdge {
        match self {
            PanelSide::Left => DockEdge::Left,
            PanelSide::Right => DockEdge::Right,
            PanelSide::Top => DockEdge::Top,
            PanelSide::Bottom => DockEdge::Bottom,
        }
    }
}

/// Parts of equal size along `axis`.
fn line(axis: PanelAxis, mut parts: Vec<DashboardNode>) -> Option<DashboardNode> {
    let mut joined = parts.pop()?;
    let mut count = 1.0;
    while let Some(part) = parts.pop() {
        count += 1.0;
        joined = DashboardNode::Split {
            axis,
            ratio: 1.0 / count,
            first: Box::new(part),
            second: Box::new(joined),
        };
    }
    Some(joined)
}

fn panels_of(ids: impl IntoIterator<Item = Id>) -> Vec<DashboardNode> {
    ids.into_iter().map(DashboardNode::Panel).collect()
}

impl DashboardNode {
    fn to_dock(&self) -> DockNode<Id> {
        match self {
            DashboardNode::Panel(id) => DockNode::Leaf(id.clone()),
            DashboardNode::Split {
                axis,
                ratio,
                first,
                second,
            } => DockNode::Split {
                axis: (*axis).into(),
                ratio: *ratio,
                first: Box::new(first.to_dock()),
                second: Box::new(second.to_dock()),
            },
        }
    }

    fn from_dock(node: &DockNode<Id>) -> DashboardNode {
        match node {
            DockNode::Leaf(id) => DashboardNode::Panel(id.clone()),
            DockNode::Split {
                axis,
                ratio,
                first,
                second,
            } => DashboardNode::Split {
                axis: (*axis).into(),
                ratio: *ratio,
                first: Box::new(DashboardNode::from_dock(first)),
                second: Box::new(DashboardNode::from_dock(second)),
            },
        }
    }

    /// The panel at the near or far end of this part.
    fn end(&self, far: bool) -> &Id {
        match self {
            DashboardNode::Panel(id) => id,
            DashboardNode::Split { first, second, .. } => if far { second } else { first }.end(far),
        }
    }

    /// The place of panel `id`, told by what it shares its split with.
    fn place_of(&self, id: &Id) -> Option<ClosedPanel> {
        let DashboardNode::Split {
            axis,
            ratio,
            first,
            second,
        } = self
        else {
            return None;
        };
        let is = |node: &DashboardNode| matches!(node, DashboardNode::Panel(p) if p == id);
        let (before, after) = match axis {
            PanelAxis::Horizontal => (PanelSide::Left, PanelSide::Right),
            PanelAxis::Vertical => (PanelSide::Top, PanelSide::Bottom),
        };
        let closed = |beside: &Id, side, share| ClosedPanel {
            id: id.clone(),
            beside: Some(beside.clone()),
            side,
            share,
        };
        if is(first) {
            Some(closed(second.end(false), before, *ratio))
        } else if is(second) {
            Some(closed(first.end(true), after, 1.0 - ratio))
        } else {
            first.place_of(id).or_else(|| second.place_of(id))
        }
    }
}

/// The nearest panel on `side` of the panel at `from`, among rectangles of a unit square.
fn neighbor(rects: &[(&Id, [f32; 4])], from: [f32; 4], side: PanelSide) -> Option<Id> {
    const NEAR: f32 = 1e-4;
    let [x, y, w, h] = from;
    let found = rects.iter().filter_map(|(id, [ox, oy, ow, oh])| {
        let across = (x + w).min(ox + ow) - x.max(*ox);
        let along = (y + h).min(oy + oh) - y.max(*oy);
        let (gap, shared) = match side {
            PanelSide::Left => (x - (ox + ow), along),
            PanelSide::Right => (ox - (x + w), along),
            PanelSide::Top => (y - (oy + oh), across),
            PanelSide::Bottom => (oy - (y + h), across),
        };
        (gap > -NEAR && shared > NEAR).then_some((gap, shared, *id))
    });
    found
        .min_by(|a, b| a.0.total_cmp(&b.0).then(b.1.total_cmp(&a.1)))
        .map(|(_, _, id)| id.clone())
}

impl DashboardLayout {
    fn of(root: Option<DashboardNode>) -> DashboardLayout {
        DashboardLayout {
            schema_version: SCHEMA_VERSION,
            root,
            closed: Vec::new(),
        }
    }

    /// Panels side by side, all of the same width.
    pub fn columns(ids: impl IntoIterator<Item = Id>) -> DashboardLayout {
        DashboardLayout::of(line(PanelAxis::Horizontal, panels_of(ids)))
    }

    /// Panels one above the other, all of the same height.
    pub fn rows(ids: impl IntoIterator<Item = Id>) -> DashboardLayout {
        DashboardLayout::of(line(PanelAxis::Vertical, panels_of(ids)))
    }

    /// Rows of at most `columns` panels each.
    pub fn grid(ids: impl IntoIterator<Item = Id>, columns: usize) -> DashboardLayout {
        let all = panels_of(ids);
        let rows = all.chunks(columns.max(1));
        let rows = rows.filter_map(|row| line(PanelAxis::Horizontal, row.to_vec()));
        DashboardLayout::of(line(PanelAxis::Vertical, rows.collect()))
    }

    /// One large panel on the left and the others one above the other on the right.
    pub fn main_and_side(main: Id, side: impl IntoIterator<Item = Id>) -> DashboardLayout {
        let main = DashboardNode::Panel(main);
        DashboardLayout::of(Some(match line(PanelAxis::Vertical, panels_of(side)) {
            Some(side) => DashboardNode::Split {
                axis: PanelAxis::Horizontal,
                ratio: 2.0 / 3.0,
                first: Box::new(main),
                second: Box::new(side),
            },
            None => main,
        }))
    }

    /// The shown panels, from the upper left.
    pub fn panels(&self) -> Vec<&Id> {
        let mut out = Vec::new();
        let mut open: Vec<&DashboardNode> = self.root.iter().collect();
        while let Some(node) = open.pop() {
            match node {
                DashboardNode::Panel(id) => out.push(id),
                DashboardNode::Split { first, second, .. } => open.extend([&**second, &**first]),
            }
        }
        out
    }

    /// Whether this layout can be used with the panels `known`: the version is the one of this
    /// release, every named panel is known and shown or closed once, and every share is between 0
    /// and 1.
    pub fn check(&self, known: &[Id]) -> Result<(), ModelError> {
        if self.schema_version != SCHEMA_VERSION {
            let version = self.schema_version;
            return Err(ModelError::UnsupportedVersion { version });
        }
        let mut seen = BTreeSet::new();
        let mut name = |id: &Id| {
            if !known.contains(id) {
                Err(ModelError::UnknownId { id: id.clone() })
            } else if !seen.insert(id.clone()) {
                Err(ModelError::DuplicateId { id: id.clone() })
            } else if seen.len() > MAX_PANELS {
                let limit = "dashboard_panels";
                Err(ModelError::LimitExceeded { limit })
            } else {
                Ok(())
            }
        };
        let share = |n: f32| (n > 0.0 && n < 1.0).then_some(());
        // A stack, so that a deep tree of a damaged file cannot exhaust the call stack.
        let mut open: Vec<&DashboardNode> = self.root.iter().collect();
        while let Some(node) = open.pop() {
            match node {
                DashboardNode::Panel(id) => name(id)?,
                DashboardNode::Split {
                    ratio,
                    first,
                    second,
                    ..
                } => {
                    share(*ratio).ok_or(ModelError::InvalidDomain)?;
                    if open.len() > MAX_PANELS {
                        let limit = "dashboard_panels";
                        return Err(ModelError::LimitExceeded { limit });
                    }
                    open.extend([&**second, &**first]);
                }
            }
        }
        for closed in &self.closed {
            name(&closed.id)?;
            share(closed.share).ok_or(ModelError::InvalidDomain)?;
            if let Some(beside) = closed.beside.as_ref().filter(|b| !known.contains(b)) {
                return Err(ModelError::UnknownId { id: beside.clone() });
            }
        }
        Ok(())
    }

    pub(super) fn dock(&self) -> DockLayout<Id> {
        DockLayout::from_root(self.root.as_ref().map(DashboardNode::to_dock))
    }

    fn keep(&mut self, dock: &DockLayout<Id>) {
        self.root = dock.root().map(DashboardNode::from_dock);
    }

    /// Changes the shown panels with Rune's operations on its own form.
    pub(super) fn edit(&mut self, step: impl FnOnce(&mut DockLayout<Id>)) {
        let mut dock = self.dock();
        step(&mut dock);
        self.keep(&dock);
    }

    /// Takes a shown panel off the dashboard and remembers where it was.
    pub(super) fn close(&mut self, id: &Id) {
        if !self.panels().contains(&id) {
            return;
        }
        let place = self.root.as_ref().and_then(|root| root.place_of(id));
        self.closed.retain(|c| c.id != *id);
        self.closed.push(place.unwrap_or(ClosedPanel {
            id: id.clone(),
            beside: None,
            side: PanelSide::Right,
            share: 0.5,
        }));
        self.edit(|dock| {
            dock.remove(id);
        });
    }

    /// Shows a panel that is not shown, where it was if its neighbor still is there.
    pub(super) fn restore(&mut self, id: &Id) {
        if self.panels().contains(&id) {
            return;
        }
        let place = self.closed.iter().position(|c| c.id == *id);
        let place = place.map(|at| self.closed.remove(at));
        self.edit(|dock| {
            let beside = place.as_ref().and_then(|p| Some((p.beside.as_ref()?, p)));
            match beside.filter(|(b, _)| dock.contains(b)) {
                Some((beside, p)) => {
                    dock.dock_at_leaf(id.clone(), beside, p.side.edge(), p.share);
                }
                None => {
                    dock.dock_at_root(id.clone(), DockEdge::Right, 0.5);
                }
            }
        });
    }

    /// Moves a panel towards `side`: it changes places with the neighbor there, or with `split`
    /// takes a part of it. Without a neighbor it goes to that edge of the dashboard.
    pub(super) fn step(&mut self, id: &Id, side: PanelSide, split: bool) {
        let dock = self.dock();
        let rects = dock.leaf_rects([0.0, 0.0, 1.0, 1.0]);
        let Some(&(_, from)) = rects.iter().find(|(p, _)| *p == id) else {
            return;
        };
        let other = neighbor(&rects, from, side);
        let spans = match side {
            PanelSide::Left | PanelSide::Right => from[3] > 0.999,
            PanelSide::Top | PanelSide::Bottom => from[2] > 0.999,
        };
        self.edit(|dock| match other {
            Some(other) if split => {
                dock.dock_at_leaf(id.clone(), &other, side.edge(), 0.5);
            }
            Some(other) => {
                dock.swap(id, &other);
            }
            // A panel that fills that edge is there already; docking it again would only resize.
            None if !spans => {
                dock.dock_at_root(id.clone(), side.edge(), 0.5);
            }
            None => {}
        });
    }

    /// Applies a drop of panel `id`.
    pub(super) fn drop_panel(&mut self, id: &Id, target: &DockDropTarget<Id>) {
        self.edit(|dock| {
            dock.apply_drop(id.clone(), target, 0.5);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(names: &[&str]) -> Vec<Id> {
        names.iter().map(|n| Id::new(*n)).collect()
    }

    fn shown(layout: &DashboardLayout) -> String {
        let all: Vec<&str> = layout.panels().into_iter().map(Id::as_str).collect();
        all.join(" ")
    }

    #[test]
    fn dsh001_recipes_place_the_panels_in_order() {
        let all = ids(&["a", "b", "c"]);
        assert_eq!(shown(&DashboardLayout::columns(all.clone())), "a b c");
        assert_eq!(shown(&DashboardLayout::rows(all.clone())), "a b c");
        assert_eq!(shown(&DashboardLayout::grid(all.clone(), 2)), "a b c");
        assert_eq!(shown(&DashboardLayout::grid(all.clone(), 0)), "a b c");
        let side = DashboardLayout::main_and_side(Id::new("a"), ids(&["b", "c"]));
        assert_eq!(shown(&side), "a b c");
        assert_eq!(DashboardLayout::columns([]).root, None);
        let rects = DashboardLayout::columns(all).dock();
        let rects = rects.leaf_rects([0.0, 0.0, 300.0, 1.0]);
        assert!(rects.iter().all(|(_, r)| (r[2] - 100.0).abs() < 0.01));
    }

    #[test]
    fn dsh002_a_layout_that_does_not_fit_is_refused() {
        let known = ids(&["a", "b"]);
        let good = DashboardLayout::columns(known.clone());
        assert_eq!(good.check(&known), Ok(()));
        let code = |l: DashboardLayout| l.check(&known).map_err(|e| e.code());
        let mut old = good.clone();
        old.schema_version = 99;
        // The version is checked before anything else.
        old.root = Some(DashboardNode::Panel(Id::new("zz")));
        assert_eq!(code(old), Err("unsupported_version"));
        let unknown = DashboardLayout::columns(ids(&["a", "zz"]));
        assert_eq!(code(unknown), Err("unknown_id"));
        let twice = DashboardLayout::columns(ids(&["a", "a"]));
        assert_eq!(code(twice), Err("duplicate_id"));
        let mut both = good.clone();
        both.closed.push(ClosedPanel {
            id: Id::new("a"),
            beside: None,
            side: PanelSide::Left,
            share: 0.5,
        });
        assert_eq!(code(both), Err("duplicate_id"));
        for bad in [0.0, 1.0, f32::NAN] {
            let mut layout = good.clone();
            if let Some(DashboardNode::Split { ratio, .. }) = &mut layout.root {
                *ratio = bad;
            }
            assert_eq!(code(layout), Err("invalid_domain"), "{bad}");
        }
        let many: Vec<Id> = (0..=MAX_PANELS).map(|n| Id::new(n.to_string())).collect();
        let layout = DashboardLayout::grid(many.clone(), 8);
        assert_eq!(
            layout.check(&many).map_err(|e| e.code()),
            Err("limit_exceeded")
        );
    }

    #[test]
    fn dsh003_a_closed_panel_returns_to_its_place() {
        let start = DashboardLayout::main_and_side(Id::new("a"), ids(&["b", "c"]));
        for id in ["a", "b", "c"] {
            let id = Id::new(id);
            let mut layout = start.clone();
            layout.close(&id);
            assert!(!layout.panels().contains(&&id));
            layout.restore(&id);
            assert_eq!(layout.panels(), start.panels(), "{id}");
            assert!(layout.closed.is_empty());
        }
        let mut layout = start.clone();
        layout.close(&Id::new("b"));
        layout.close(&Id::new("c"));
        layout.restore(&Id::new("b"));
        // The neighbor of `b` is gone, so it goes to the right.
        assert_eq!(shown(&layout), "a b");
        layout.close(&Id::new("a"));
        layout.close(&Id::new("b"));
        assert_eq!(layout.root, None);
        layout.restore(&Id::new("c"));
        assert_eq!(shown(&layout), "c");
    }

    #[test]
    fn dsh010_steps_swap_split_and_dock_at_the_edge() {
        let (a, b) = (Id::new("a"), Id::new("b"));
        let start = DashboardLayout::columns(ids(&["a", "b"]));
        let moved = |id: &Id, side, split| {
            let mut layout = start.clone();
            layout.step(id, side, split);
            layout
        };
        assert_eq!(shown(&moved(&a, PanelSide::Right, false)), "b a");
        assert_eq!(shown(&moved(&b, PanelSide::Left, false)), "b a");
        // Already at that edge and over its whole length: nothing moves.
        assert_eq!(moved(&a, PanelSide::Left, false), start);
        let below = moved(&a, PanelSide::Bottom, false);
        assert_eq!(below, DashboardLayout::rows(ids(&["b", "a"])));
        assert_eq!(shown(&moved(&a, PanelSide::Right, true)), "b a");
        let mut three = DashboardLayout::grid(ids(&["a", "b", "c"]), 2);
        three.step(&Id::new("c"), PanelSide::Top, false);
        assert_eq!(shown(&three), "c b a");
    }
}
