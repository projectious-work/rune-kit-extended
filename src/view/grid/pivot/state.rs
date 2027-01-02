//! [`PivotState`]: the layout, the computed pivot, what is folded, the cursor and the shown part.

use std::collections::BTreeSet;

use super::widths::OwnWidths;
use crate::model::base::{self, Id, ModelError, Person, Presence};
use crate::model::grid::{
    CellValue, ColumnSpec, GroupPath, Measure, Pivot, PivotAxis, PivotLayout, PivotLimits,
    PivotPlace, RowSource,
};
use crate::view::patterns::people::with_presence;

/// A value, header or total of a pivot: its members on rows and on columns, the outermost first,
/// and its measure.
#[derive(Clone, Debug, PartialEq)]
pub struct PivotTarget {
    /// The members of the rows; empty for the grand total or for a column header.
    pub rows: Vec<(Id, CellValue)>,
    /// The members of the columns; empty for the grand total or for a row header.
    pub columns: Vec<(Id, CellValue)>,
    /// The measure, by its position in the layout; none for a header.
    pub measure: Option<usize>,
}

/// What the user did with a pivot; each completed action is one event.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum PivotEvent {
    /// Fields, measures, orders or filters were changed.
    LayoutChanged(PivotLayout),
    /// A member was folded or opened; all folded members of both axes.
    FoldChanged {
        /// The folded members of the rows.
        rows: Vec<GroupPath>,
        /// The folded members of the columns.
        columns: Vec<GroupPath>,
    },
    /// The lists of fields were folded away, or shown again.
    FieldsShown(bool),
    /// The cursor moved to this value or header.
    CursorChanged(PivotTarget),
    /// The user asked for the rows behind a value or total.
    Drill {
        /// What was asked about.
        target: PivotTarget,
        /// The identities of those rows, in the order of the source.
        rows: Vec<Id>,
    },
}

/// What the pointer carries: a field or a measure.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Held {
    Field(Id),
    Measure(Measure),
}

/// Where the carried field would go.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Aim {
    /// The part of the lists below the pointer.
    pub(super) by: String,
    pub(super) to: PivotPlace,
    /// Before this entry; at the end of the list where there is none.
    pub(super) gap: Option<usize>,
}

/// Where the cursor is. Lines and columns count the shown ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Spot {
    /// A value: the line and the column of values.
    Value { line: usize, column: usize },
    /// The header of a line.
    Row { line: usize },
    /// A header of the columns: the level of the field and the line of the column axis.
    Column { level: usize, line: usize },
}

/// The shown lines of one axis, with what finds the span of a header without a search.
#[derive(Clone, Debug, Default)]
pub(super) struct Lines {
    /// The nodes in the order of the lines.
    pub(super) nodes: Vec<usize>,
    /// For each node its line, where it is shown.
    line_of: Vec<Option<usize>>,
    /// For each line, the line after the last of its members.
    ends: Vec<usize>,
}

impl Lines {
    fn new(pivot: &Pivot, axis: PivotAxis, folded: &BTreeSet<GroupPath>) -> Lines {
        let nodes = pivot.lines(axis, folded);
        let size = nodes.iter().max().map_or(0, |max| max + 1);
        let mut line_of = vec![None; size];
        for (line, &node) in nodes.iter().enumerate() {
            line_of[node] = Some(line);
        }
        let depth = |line: usize| pivot.node(axis, nodes[line]).map_or(0, |n| n.depth);
        let mut ends = vec![nodes.len(); nodes.len()];
        let mut open: Vec<usize> = Vec::new();
        for line in 0..nodes.len() {
            // The grand total is part of nothing and ends every member.
            while let Some(&last) = open.last() {
                if depth(line) != 0 && depth(line) > depth(last) {
                    break;
                }
                ends[last] = line;
                open.pop();
            }
            open.push(line);
        }
        Lines {
            nodes,
            line_of,
            ends,
        }
    }

    /// The first line and the line after the last of the header at `level` that holds `line`: the
    /// member of that level with its members. `None` for a line above that level.
    pub(super) fn span(
        &self,
        pivot: &Pivot,
        axis: PivotAxis,
        level: usize,
        line: usize,
    ) -> Option<(usize, usize)> {
        let mut node = *self.nodes.get(line)?;
        loop {
            let found = pivot.node(axis, node)?;
            if found.depth == level + 1 {
                let start = *self.line_of.get(node)?.as_ref()?;
                return Some((start, self.ends[start]));
            }
            if found.depth <= level {
                return None;
            }
            node = found.parent?;
        }
    }
}

/// The state of a [`super::PivotView`] and its [`super::PivotFields`]. The host keeps it, gives it
/// a layout and tells it when the rows changed.
#[derive(Clone, Debug)]
pub struct PivotState {
    pub(super) key: String,
    columns: Vec<ColumnSpec>,
    layout: PivotLayout,
    limits: PivotLimits,
    pivot: Pivot,
    /// The pivot of the present layout could not be computed.
    failure: Option<ModelError>,
    /// Why the last change of the field list was refused.
    pub(super) refused: Option<ModelError>,
    /// Whether the lists of fields are folded away.
    fields_folded: bool,
    /// The key of the button whose menu is open.
    pub(super) menu: Option<String>,
    pub(super) held: Option<Held>,
    pub(super) aim: Option<Aim>,
    folded_rows: BTreeSet<GroupPath>,
    folded_columns: BTreeSet<GroupPath>,
    pub(super) rows: Lines,
    pub(super) across: Lines,
    /// The widths that the user gave to columns.
    pub(super) own: OwnWidths,
    pub(super) cursor: Spot,
    pub(super) offset: [f32; 2],
    pub(super) viewport: [f32; 2],
    /// The others who change the same layout.
    presence: Presence,
}

/// The part of a spot at a measure, because its column may stand on an axis too.
const VALUES: &str = "values";

with_presence!(PivotState);

impl PivotState {
    /// The state of a pivot with the element key `key` over these columns, with an empty layout.
    pub fn new(key: impl Into<String>, columns: Vec<ColumnSpec>) -> PivotState {
        PivotState {
            key: key.into(),
            columns,
            layout: PivotLayout::default(),
            limits: PivotLimits::default(),
            pivot: Pivot::default(),
            failure: None,
            refused: None,
            fields_folded: false,
            menu: None,
            held: None,
            aim: None,
            folded_rows: BTreeSet::new(),
            folded_columns: BTreeSet::new(),
            rows: Lines::default(),
            across: Lines::default(),
            own: OwnWidths::default(),
            cursor: Spot::Value { line: 0, column: 0 },
            offset: [0.0; 2],
            viewport: [0.0; 2],
            presence: Presence::default(),
        }
    }

    /// Other bounds than [`PivotLimits::default`].
    #[must_use]
    pub fn limits(mut self, limits: PivotLimits) -> PivotState {
        self.limits = limits;
        self
    }

    /// Where the user is, for the others: the field that they carry or whose menu is open. A measure
    /// has the part `values`, because its column may be a field of an axis too.
    pub fn spot(&self) -> Option<base::Spot> {
        let field = |id: &Id| base::Spot::at(id.clone()).writing(true);
        let value = |of: &Measure| field(&of.column).in_part(Id::new(VALUES));
        match &self.held {
            Some(Held::Field(id)) => return Some(field(id)),
            Some(Held::Measure(measure)) => return Some(value(measure)),
            None => {}
        }
        // `<key>/fields/field/<column>/more`, or `<key>/fields/value/<number>/more`.
        let (line, _) = self.menu.as_ref()?.rsplit_once('/')?;
        let (kind, part) = line.rsplit_once('/')?;
        if kind.ends_with("/value") {
            return self
                .layout
                .measures
                .get(part.parse::<usize>().ok()?)
                .map(value);
        }
        let column = self.columns.iter().find(|c| c.id.key_part() == part)?;
        Some(field(&column.id))
    }

    /// The others at a field, or at the measures of a column.
    pub(super) fn others_at<'a>(
        &'a self,
        column: &'a Id,
        measure: bool,
    ) -> impl Iterator<Item = (&'a Person, &'a base::Spot)> {
        let all = self.presence.at(column);
        all.filter(move |(_, spot)| {
            let part = spot.part.as_ref().map(Id::as_str);
            (part == Some(VALUES)) == measure
        })
    }

    /// Computes the pivot of this layout. On an error nothing changes.
    pub fn set_layout(
        &mut self,
        layout: PivotLayout,
        source: &impl RowSource,
    ) -> Result<(), ModelError> {
        let pivot = self.compute(&layout, source)?;
        self.adopt(layout, pivot);
        Ok(())
    }

    /// The pivot of a layout, without a change of the state.
    pub(super) fn compute(
        &self,
        layout: &PivotLayout,
        source: &impl RowSource,
    ) -> Result<Pivot, ModelError> {
        Pivot::new(source, &self.columns, layout, self.limits)
    }

    pub(super) fn adopt(&mut self, layout: PivotLayout, pivot: Pivot) {
        if self.layout.measures != layout.measures {
            self.drop_value_widths();
        }
        self.layout = layout;
        self.take(pivot);
    }

    /// Computes the pivot again after the rows changed. On an error the view shows that the pivot
    /// could not be made.
    pub fn refresh(&mut self, source: &impl RowSource) -> Result<(), ModelError> {
        match Pivot::new(source, &self.columns, &self.layout, self.limits) {
            Ok(pivot) => {
                self.take(pivot);
                Ok(())
            }
            Err(error) => {
                self.take(Pivot::default());
                self.failure = Some(error.clone());
                Err(error)
            }
        }
    }

    fn take(&mut self, pivot: Pivot) {
        self.pivot = pivot;
        self.failure = None;
        self.refused = None;
        self.arrange();
    }

    /// Lays out the lines of both axes and keeps the cursor inside them.
    fn arrange(&mut self) {
        self.rows = Lines::new(&self.pivot, PivotAxis::Rows, &self.folded_rows);
        self.across = Lines::new(&self.pivot, PivotAxis::Columns, &self.folded_columns);
        self.cursor = self.within(self.cursor);
        self.place_widths();
    }

    /// The nearest place that there is to `spot`.
    pub(super) fn within(&self, spot: Spot) -> Spot {
        let last = |count: usize| count.saturating_sub(1);
        let (lines, columns) = (last(self.rows.nodes.len()), last(self.value_columns()));
        match spot {
            Spot::Value { line, column } => Spot::Value {
                line: line.min(lines),
                column: column.min(columns),
            },
            Spot::Row { line } => Spot::Row {
                line: line.min(lines),
            },
            Spot::Column { level, line } => {
                let line = line.min(last(self.across.nodes.len()));
                if self.header(level, line).is_some() {
                    Spot::Column { level, line }
                } else {
                    Spot::Value {
                        line: 0,
                        column: line * self.pivot.measures(),
                    }
                }
            }
        }
    }

    /// The span of the column header at `level` over this line.
    pub(super) fn header(&self, level: usize, line: usize) -> Option<(usize, usize)> {
        // The grand total has its header in the first line of headers.
        if self.across.nodes.get(line) == Some(&0) {
            return (level == 0).then_some((line, line + 1));
        }
        self.across
            .span(&self.pivot, PivotAxis::Columns, level, line)
    }

    /// How many columns of values are shown.
    pub(super) fn value_columns(&self) -> usize {
        self.across.nodes.len() * self.pivot.measures()
    }

    /// The nodes and the measure of a column of values.
    pub(super) fn column_at(&self, column: usize) -> Option<(usize, usize)> {
        let measures = self.pivot.measures();
        let node = *self.across.nodes.get(column.checked_div(measures)?)?;
        Some((node, column % measures))
    }

    /// The layout in use.
    pub fn layout(&self) -> &PivotLayout {
        &self.layout
    }

    /// The columns of the host.
    pub fn columns(&self) -> &[ColumnSpec] {
        &self.columns
    }

    /// The computed pivot.
    pub fn pivot(&self) -> &Pivot {
        &self.pivot
    }

    /// Why there is no pivot, after [`PivotState::refresh`] failed.
    pub fn error(&self) -> Option<&ModelError> {
        self.failure.as_ref()
    }

    /// Whether the lists of fields are shown, or folded away
    /// ([`PivotFields::foldable`](super::PivotFields::foldable)).
    pub fn fields_shown(&self) -> bool {
        !self.fields_folded
    }

    /// Shows the lists of fields, or folds them away.
    pub fn show_fields(&mut self, shown: bool) {
        self.fields_folded = !shown;
        self.menu = None;
    }

    /// The folded members of the rows and of the columns.
    pub fn folded(&self) -> (Vec<GroupPath>, Vec<GroupPath>) {
        let all = |set: &BTreeSet<GroupPath>| set.iter().cloned().collect();
        (all(&self.folded_rows), all(&self.folded_columns))
    }

    /// Folds these members and no others.
    pub fn set_folded(
        &mut self,
        rows: impl IntoIterator<Item = GroupPath>,
        columns: impl IntoIterator<Item = GroupPath>,
    ) {
        self.folded_rows = rows.into_iter().collect();
        self.folded_columns = columns.into_iter().collect();
        self.arrange();
    }

    /// The value or header that the cursor is on.
    pub fn cursor(&self) -> Option<PivotTarget> {
        (!self.rows.nodes.is_empty()).then(|| self.target(self.cursor))
    }

    pub(super) fn target(&self, spot: Spot) -> PivotTarget {
        let rows = |line: usize| {
            let node = self.rows.nodes.get(line);
            node.map_or_else(Vec::new, |&n| self.pivot.path(PivotAxis::Rows, n))
        };
        let columns = |node: usize| self.pivot.path(PivotAxis::Columns, node);
        match spot {
            Spot::Value { line, column } => {
                let at = self.column_at(column);
                PivotTarget {
                    rows: rows(line),
                    columns: at.map_or_else(Vec::new, |(node, _)| columns(node)),
                    measure: at.map(|(_, measure)| measure),
                }
            }
            Spot::Row { line } => PivotTarget {
                rows: rows(line),
                columns: Vec::new(),
                measure: None,
            },
            Spot::Column { level, line } => {
                let node = self.header_node(level, line);
                PivotTarget {
                    rows: Vec::new(),
                    columns: columns(node),
                    measure: None,
                }
            }
        }
    }

    /// The node of the column header at `level` over this line; the root where there is none.
    pub(super) fn header_node(&self, level: usize, line: usize) -> usize {
        let start = self.header(level, line).map(|(start, _)| start);
        start.map_or(0, |start| self.across.nodes[start])
    }

    /// The node of a row or column header.
    pub(super) fn member(&self, spot: Spot) -> Option<(PivotAxis, usize)> {
        match spot {
            Spot::Value { .. } => None,
            Spot::Row { line } => Some((PivotAxis::Rows, *self.rows.nodes.get(line)?)),
            Spot::Column { level, line } => {
                Some((PivotAxis::Columns, self.header_node(level, line)))
            }
        }
    }

    /// Whether the member has members, so that it can be folded, and whether it is folded.
    pub(super) fn folding(&self, axis: PivotAxis, node: usize) -> Option<bool> {
        let found = self.pivot.node(axis, node)?;
        if node == 0 || found.children.is_empty() {
            return None;
        }
        let set = match axis {
            PivotAxis::Rows => &self.folded_rows,
            PivotAxis::Columns => &self.folded_columns,
        };
        Some(set.contains(&GroupPath::new(self.pivot.path(axis, node))))
    }

    /// Folds or opens a member; whether that changed anything.
    pub(super) fn fold(&mut self, axis: PivotAxis, node: usize, shut: bool) -> bool {
        if self.folding(axis, node).is_none_or(|is| is == shut) {
            return false;
        }
        let path = GroupPath::new(self.pivot.path(axis, node));
        let set = match axis {
            PivotAxis::Rows => &mut self.folded_rows,
            PivotAxis::Columns => &mut self.folded_columns,
        };
        if shut {
            set.insert(path);
        } else {
            set.remove(&path);
        }
        // The cursor stays on the member that was folded or opened.
        let cursor = self.cursor;
        let held = match cursor {
            Spot::Value { line, .. } | Spot::Row { line } => self.rows.nodes.get(line),
            Spot::Column { line, .. } => self.across.nodes.get(line),
        };
        let held = held.copied();
        self.arrange();
        let now = |lines: &Lines, old: usize| {
            held.and_then(|n| lines.line_of.get(n).copied().flatten())
                .or_else(|| lines.line_of.get(node).copied().flatten())
                .unwrap_or(old)
        };
        let moved = match cursor {
            Spot::Value { line, column } if axis == PivotAxis::Rows => Spot::Value {
                line: now(&self.rows, line),
                column,
            },
            Spot::Row { line } if axis == PivotAxis::Rows => Spot::Row {
                line: now(&self.rows, line),
            },
            Spot::Column { level, line } if axis == PivotAxis::Columns => Spot::Column {
                level,
                line: now(&self.across, line),
            },
            other => other,
        };
        self.cursor = self.within(moved);
        true
    }
}
