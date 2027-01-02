//! `HierarchyState`: what the host keeps of a treemap or sunburst, and what each action does to
//! it.

use std::f64::consts::TAU;
use std::rc::Rc;

use super::geometry::{Piece, of_sector, of_tile, under};
use crate::model::base::Id;
use crate::model::chart::{Amount, Hierarchy, Part, sunburst, treemap};
use crate::view::patterns::columns::Widths;

/// The rings of a sunburst at most.
const RINGS: usize = 4;
/// The share of the radius that the hole in the middle of a sunburst takes.
const HOLE: f32 = 0.3;

/// The picture of a hierarchy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum HierarchyKind {
    /// Rectangles within rectangles.
    #[default]
    Treemap,
    /// Rings around the focus.
    Sunburst,
}

/// What the user did with a treemap or sunburst. The focus, the picture and the table are in the
/// [`HierarchyState`] already when they are reported.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum HierarchyEvent {
    /// The chart shows the parts of this group now, or all data.
    FocusChanged(Option<Id>),
    /// The other picture took the place of this one.
    KindChanged(HierarchyKind),
    /// The user chose an item.
    Activated(Id),
    /// The table took the place of the picture, or gave it back.
    TableToggled(bool),
}

/// The counts of the values below the focus that a picture does not show as they are.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Counts {
    pub(super) missing: usize,
    pub(super) negative: usize,
    pub(super) not_finite: usize,
    pub(super) zero: usize,
    pub(super) differs: usize,
}

fn counts(data: &Hierarchy, rows: &[usize]) -> Counts {
    let mut counts = Counts::default();
    for &at in rows {
        let node = &data.nodes()[at];
        let leaf = node.children.is_empty();
        match node.amount() {
            Amount::Missing if leaf => counts.missing += 1,
            Amount::Value(0.0) if leaf => counts.zero += 1,
            Amount::Negative(_) => counts.negative += 1,
            Amount::NotFinite => counts.not_finite += 1,
            _ => {}
        }
        if node.difference.is_some() {
            counts.differs += 1;
        }
    }
    counts
}

/// What of the design layer a layout needs: the smallest side of a part and the height of the
/// band with a group's name.
pub(super) type Sizes = [f32; 2];

/// The state of one treemap or sunburst. The host keeps it and passes it to [`HierarchyChart`].
///
/// [`HierarchyChart`]: super::HierarchyChart
#[derive(Clone, Debug)]
pub struct HierarchyState {
    pub(super) key: String,
    pub(in crate::view::charts) title: String,
    data: Hierarchy,
    focus: Option<usize>,
    kind: HierarchyKind,
    table_shown: bool,
    /// How wide the columns of the table are.
    pub(super) widths: Widths,
    /// The current part among the parts of the focus.
    pub(super) current: Option<usize>,
    pub(super) pointer: Option<[f32; 2]>,
    /// The piece that a press began on.
    pub(super) pressed: Option<Part>,
    pub(super) path_expanded: bool,
    /// The size of the chart and of the box of its plot, as last laid out.
    pub(super) size: [f32; 2],
    /// Whether the tools that have no room beside the title are shown.
    pub(super) tools: bool,
    pub(super) plot_box: [f32; 2],
    /// The size of the drawing.
    pub(super) area: [f32; 2],
    sizes: Sizes,
    pieces: Rc<[Piece]>,
    /// The pieces that are parts of the focus, in their order.
    tops: Vec<usize>,
    /// The parts of the focus with their sizes, largest first.
    pub(super) parts: Rc<[(Part, f64)]>,
    /// The levels of groups below the focus that have a size.
    depth: usize,
    /// The items below the focus, for the table.
    pub(super) rows: Rc<[usize]>,
    pub(super) counts: Counts,
}

impl HierarchyState {
    /// The state of a chart under the element key `key`, titled `title`, which shows all data
    /// as a treemap.
    pub fn new(
        key: impl Into<String>,
        title: impl Into<String>,
        data: Hierarchy,
    ) -> HierarchyState {
        let mut state = HierarchyState {
            key: key.into(),
            title: title.into(),
            data,
            focus: None,
            kind: HierarchyKind::default(),
            table_shown: false,
            widths: Widths::default(),
            current: None,
            pointer: None,
            pressed: None,
            path_expanded: false,
            size: [0.0, 0.0],
            tools: false,
            plot_box: [0.0, 0.0],
            area: [0.0, 0.0],
            sizes: [0.0, 0.0],
            pieces: Rc::from([]),
            tops: Vec::new(),
            rows: Rc::from([]),
            parts: Rc::from([]),
            depth: 0,
            counts: Counts::default(),
        };
        state.refocused();
        state
    }

    /// The data.
    pub fn data(&self) -> &Hierarchy {
        &self.data
    }

    /// Replaces the data. The focus stays where the new data have its identity.
    pub fn set_data(&mut self, data: Hierarchy) {
        let id = self.focus_id();
        self.data = data;
        self.focus = id.and_then(|id| self.data.find(&id));
        self.refocused();
    }

    /// The group whose parts are shown; `None` for all data.
    pub fn focus_id(&self) -> Option<Id> {
        let node = self.focus.and_then(|at| self.data.nodes().get(at))?;
        Some(node.item.id.clone())
    }

    /// Shows the parts of the item with this identity, or all data. Whether the data have it.
    pub fn set_focus(&mut self, id: Option<&Id>) -> bool {
        let at = id.and_then(|id| self.data.find(id));
        if at.is_none() && id.is_some() {
            return false;
        }
        self.focus = at;
        self.refocused();
        true
    }

    pub(super) fn focus(&self) -> Option<usize> {
        self.focus
    }

    /// The picture that is shown.
    pub fn kind(&self) -> HierarchyKind {
        self.kind
    }

    /// Shows a treemap or a sunburst of the same focus.
    pub fn set_kind(&mut self, kind: HierarchyKind) {
        self.kind = kind;
        self.current = None;
        self.pointer = None;
        self.lay_out();
    }

    /// Whether the table takes the place of the picture.
    pub fn shows_table(&self) -> bool {
        self.table_shown
    }

    /// Shows the table or the picture.
    pub fn set_table(&mut self, on: bool) {
        self.table_shown = on;
        self.pointer = None;
    }

    /// The current item, if the current part is one.
    pub fn current(&self) -> Option<Id> {
        match self.current_piece()?.part {
            Part::Node(at) | Part::Rest(at) => Some(self.data.nodes()[at].item.id.clone()),
            Part::Other { .. } => None,
        }
    }

    fn refocused(&mut self) {
        self.current = None;
        self.pointer = None;
        self.pressed = None;
        self.rows = self.data.below(self.focus).into();
        self.counts = counts(&self.data, &self.rows);
        self.parts = self.data.parts(self.focus).into();
        let top = self.focus.map_or(0, |at| self.data.nodes()[at].depth + 1);
        let sized = self.rows.iter().map(|&at| &self.data.nodes()[at]);
        let sized = sized.filter(|n| n.total > 0.0);
        self.depth = sized.map(|n| n.depth + 1 - top).max().unwrap_or(0);
        self.lay_out();
    }

    pub(super) fn resize(&mut self, area: [f32; 2], sizes: Sizes) {
        if area == self.area && sizes == self.sizes {
            return;
        }
        self.area = area;
        self.sizes = sizes;
        self.lay_out();
    }

    /// The center of a sunburst, its hole and the width of a ring.
    pub(super) fn rings(&self) -> ([f32; 2], f32, f32, usize) {
        let [width, height] = self.area;
        let radius = width.min(height) / 2.0;
        let rings = self.depth.clamp(1, RINGS);
        let hole = radius * HOLE;
        (
            [width / 2.0, height / 2.0],
            hole,
            (radius - hole) / rings as f32,
            rings,
        )
    }

    /// Computes the places, when data, focus or size change (`HRC-055`).
    fn lay_out(&mut self) {
        let [width, height] = self.area;
        let [least, band] = self.sizes;
        let pieces: Vec<Piece> = if width <= 0.0 || height <= 0.0 {
            Vec::new()
        } else if self.kind == HierarchyKind::Treemap {
            let size = [f64::from(width), f64::from(height)];
            let tiles = treemap(
                &self.data,
                self.focus,
                size,
                f64::from(least),
                f64::from(band),
            );
            tiles.iter().map(of_tile).collect()
        } else {
            let (center, hole, ring, rings) = self.rings();
            let radii: Vec<f64> = (0..rings)
                .map(|i| f64::from(hole + (i as f32 + 0.5) * ring))
                .collect();
            // No part takes more than half a turn for the smallest one.
            let least = f64::from(least).min(TAU * radii[0] / 2.0);
            sunburst(&self.data, self.focus, &radii, least)
                .iter()
                .map(|s| of_sector(s, center, hole, ring))
                .collect()
        };
        self.tops = (0..pieces.len())
            .filter(|&i| pieces[i].level == 0)
            .collect();
        self.pieces = pieces.into();
        self.current = self.current.filter(|&c| c < self.tops.len());
    }

    pub(super) fn pieces(&self) -> &[Piece] {
        &self.pieces
    }

    /// The number of parts of the focus.
    pub(super) fn count(&self) -> usize {
        self.tops.len()
    }

    pub(super) fn top(&self, at: usize) -> Option<&Piece> {
        self.tops.get(at).and_then(|&i| self.pieces.get(i))
    }

    pub(super) fn current_piece(&self) -> Option<&Piece> {
        self.current.and_then(|at| self.top(at))
    }

    pub(super) fn piece_under(&self, at: [f32; 2]) -> Option<&Piece> {
        under(&self.pieces, at).map(|i| &self.pieces[i])
    }

    /// Whether a place is in the hole of a sunburst, which leads back.
    pub(super) fn in_hole(&self, at: [f32; 2]) -> bool {
        if self.kind != HierarchyKind::Sunburst {
            return false;
        }
        let (center, hole, ..) = self.rings();
        (at[0] - center[0]).hypot(at[1] - center[1]) < hole
    }

    /// Moves the current part: `by` steps, or to the first or last one. Whether there is one.
    pub(super) fn step(&mut self, by: isize) -> bool {
        let Some(last) = self.tops.len().checked_sub(1) else {
            return false;
        };
        self.pointer = None;
        self.current = Some(match self.current {
            Some(at) => at.saturating_add_signed(by).min(last),
            None if by == isize::MIN => 0,
            None if by == isize::MAX => last,
            None => 0,
        });
        true
    }

    /// Makes the focus the parent of the focus and the part that the user came from current.
    /// Whether there was a focus.
    pub(super) fn up(&mut self) -> bool {
        let Some(from) = self.focus else {
            return false;
        };
        self.focus = self.data.nodes()[from].parent;
        self.refocused();
        self.current =
            (0..self.count()).find(|&at| self.top(at).is_some_and(|p| p.part == Part::Node(from)));
        true
    }

    /// Makes `at` the focus.
    pub(super) fn drill(&mut self, at: usize) {
        self.focus = Some(at);
        self.refocused();
    }
}
