//! What a data grid remembers, and the steps that change it. Nothing here draws.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::rc::Rc;

use rune::{TextEdit, Tx};
use rune_kit::{SortDir, TableState};

use super::link::Editors;
use crate::model::base::{Applied, Id, ModelError, RequestId};
use crate::model::grid::{
    COLUMN_WIDTHS, Capabilities, CellChange, CellValue, ColumnSpec, ColumnView, Delimiter, Facet,
    GroupPath, PlanRow, ReadLimits, RowPlan, RowSource, SortSpec, ViewConfig, WriteOptions, copy,
    facets, given, paste, plan, shown, table,
};

/// A completed action of the user.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum DataGridEvent {
    /// The user arranged the table in another way; the state shows it already.
    ConfigChanged(ViewConfig),
    /// These rows are selected now.
    SelectionChanged(Vec<Id>),
    /// The user proposes these changes, all from one edit or one paste.
    Edited(Vec<CellChange>),
    /// These rows of a provider are needed and not there. The host answers with
    /// [`DataGridState::answer`].
    RowsNeeded {
        /// The identity of the request.
        request_id: RequestId,
        /// The first row.
        first: usize,
        /// How many rows.
        count: usize,
    },
    /// The rows of this request are no longer needed.
    Cancelled {
        /// The identity of the request.
        request_id: RequestId,
    },
    /// The user wants the shown rows as a file with this text.
    Export {
        /// The delimited text.
        text: String,
    },
    /// The user folded or opened a group; these are folded now. The state shows it already.
    CollapsedChanged(Vec<GroupPath>),
    /// The user wants the latest edit taken back. The host proposes it to itself, such as from an
    /// [`EditHistory`](crate::model::grid::EditHistory).
    Undo,
    /// The user wants the latest undone edit again.
    Redo,
}

/// Why the grid shows a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Notice {
    Misfit,
    Invalid,
    Limit,
}

/// Rows that the host was asked for.
struct Request {
    id: RequestId,
    rows: Range<usize>,
}

/// How many rows on each side of a missing row are asked for with it: more than a window shows.
const AROUND: usize = 100;

/// One line that the table shows.
pub(super) struct Line {
    /// Its position in the plan.
    at: usize,
    /// How many groups it is inside.
    pub(super) depth: u32,
    /// Whether a group is open; `None` for a row of data.
    pub(super) open: Option<bool>,
    key: String,
}

/// The open editor.
pub(super) struct Editing {
    pub(super) row: Id,
    pub(super) column: Id,
    pub(super) text: TextEdit,
    pub(super) invalid: bool,
    /// The value that the editor was opened on, which a proposal carries as `before`, and its
    /// text, which tells an entry that the user did not change. The rows may change under an
    /// open editor, so neither can be read from them later.
    opened: CellValue,
    offered: String,
}

/// The state of a [`DataGrid`](super::DataGrid). The host calls [`DataGridState::refresh`] after it
/// changed the data.
pub struct DataGridState {
    pub(super) key: String,
    columns: Vec<ColumnSpec>,
    /// Where each column of the host is in `columns`.
    at: BTreeMap<Id, usize>,
    config: ViewConfig,
    /// The columns as shown, made when the arrangement changes and not while drawing.
    arranged: Vec<ColumnView>,
    /// The values to filter a column by, read from the rows once after they were planned.
    facets: RefCell<BTreeMap<Id, Rc<[Facet]>>>,
    plan: RowPlan,
    /// The lines of the plan that are not folded away, and where the line of a row is.
    lines: Vec<Line>,
    places: BTreeMap<Id, usize>,
    /// The rows of a provider that are there, by position, which is their line. A provider has no
    /// `lines`: there is one for each row, and most rows are not there.
    there: BTreeMap<usize, Id>,
    /// The folded groups.
    folded: BTreeSet<GroupPath>,
    /// The number in the key of each group of the plan, so that a group keeps its key.
    numbers: BTreeMap<GroupPath, u64>,
    groups_made: u64,
    /// How often a row disappeared while it was selected. The number is part of the row's key, so
    /// that a row that comes back is not selected: Rune's table cannot forget a single row.
    left: BTreeMap<Id, usize>,
    /// The selection that the host knows: the one reported last, or left by the last refresh.
    reported: BTreeSet<Id>,
    error: Option<ModelError>,
    pub(super) table: TableState,
    pub(super) column: Option<Id>,
    /// The column of the latest press on a cell, until the table has selected its row.
    pub(super) pressed: Option<Id>,
    /// Where the grid starts and how wide it is, and where its rows start, as last laid out. The
    /// difference of the two starts is how far the table is scrolled sideways: Rune does not say.
    pub(super) frame: [f32; 2],
    pub(super) rows_at: f32,
    /// Whether the grid was narrow when it was last laid out (`narrow-layouts`).
    pub(super) narrow: bool,
    /// Whether the choices of the order stand above the cards.
    pub(super) sorting: bool,
    pub(super) editing: Option<Editing>,
    pub(super) notice: Option<Notice>,
    /// The text of the search field.
    pub(super) search: TextEdit,
    /// Whether a provider filters, sorts and groups the rows.
    pub(super) provided: bool,
    /// What the arrangement may hold: everything, unless a provider can do less.
    pub(super) can: Capabilities,
    open: Option<Request>,
    requests: u64,
    /// Changes when rows that are still missing have to be asked for again.
    pub(super) round: u64,
}

impl DataGridState {
    /// The state of a grid with the element key `key` and these columns. It is empty until
    /// [`DataGridState::refresh`].
    pub fn new(key: impl Into<String>, columns: Vec<ColumnSpec>) -> DataGridState {
        let key = key.into();
        let at = columns.iter().enumerate();
        let at = at.map(|(at, c)| (c.id.clone(), at)).collect();
        let config = ViewConfig::default();
        let arranged = arrange(&columns, &config);
        DataGridState {
            table: TableState::new().key(key.clone()).multi_select(true),
            key,
            columns,
            at,
            config,
            arranged,
            facets: RefCell::default(),
            plan: RowPlan::default(),
            lines: Vec::new(),
            places: BTreeMap::new(),
            there: BTreeMap::new(),
            folded: BTreeSet::new(),
            numbers: BTreeMap::new(),
            groups_made: 0,
            left: BTreeMap::new(),
            reported: BTreeSet::new(),
            error: None,
            column: None,
            pressed: None,
            frame: [0.0; 2],
            rows_at: 0.0,
            narrow: false,
            sorting: false,
            editing: None,
            notice: None,
            search: TextEdit::new(""),
            provided: false,
            can: Capabilities::ALL,
            open: None,
            requests: 0,
            round: 0,
        }
    }

    /// The rows come from a provider, already in the arrangement that the last `ConfigChanged` named.
    /// The grid shows them in their order and asks for those that are missing.
    #[must_use]
    pub fn provided(mut self) -> DataGridState {
        self.provided = true;
        self
    }

    /// Like [`DataGridState::provided`], for a provider that can do only this; what it cannot do
    /// is not offered and not part of an arrangement.
    #[must_use]
    pub fn provided_with(mut self, can: Capabilities) -> DataGridState {
        self.can = can;
        self.provided()
    }

    /// Takes over rows of a provider that keeps its own requests, such as
    /// [`RemoteRows`](crate::model::grid::RemoteRows), after an answer, a failure or a new query:
    /// gives up the grid's request, so that rows still missing are asked for again, and plans.
    pub fn reload(&mut self, source: &impl RowSource) -> Result<(), ModelError> {
        self.open = None;
        self.round += 1;
        self.refresh(source)
    }

    /// Whether the host may use this answer. After `Accepted` it stores the rows and calls
    /// [`DataGridState::refresh`]; a `Stale` answer it throws away.
    pub fn answer(&mut self, request: RequestId) -> Applied {
        if self.open.as_ref().is_none_or(|open| open.id != request) {
            return Applied::Stale;
        }
        self.open = None;
        self.round += 1;
        Applied::Accepted
    }

    /// Asks for the missing rows around this one, unless they are on their way. Gives the events.
    pub(super) fn need(&mut self, source: &impl RowSource, row: usize) -> Vec<DataGridEvent> {
        let on_its_way = self
            .open
            .as_ref()
            .is_some_and(|open| open.rows.contains(&row));
        if on_its_way || row >= source.len() || source.is_loaded(row) {
            return Vec::new();
        }
        let missing = |row: &usize| !source.is_loaded(*row);
        let first = (row.saturating_sub(AROUND)..row)
            .find(missing)
            .unwrap_or(row);
        let end = source.len().min(row + AROUND);
        let last = (row..end).rev().find(missing).unwrap_or(row);
        let mut events = self.cancel();
        self.requests += 1;
        let request_id = RequestId(self.requests);
        let count = last + 1 - first;
        self.open = Some(Request {
            id: request_id,
            rows: first..last + 1,
        });
        events.push(DataGridEvent::RowsNeeded {
            request_id,
            first,
            count,
        });
        events
    }

    /// Gives up the open request.
    pub(super) fn cancel(&mut self) -> Vec<DataGridEvent> {
        let open = self.open.take();
        open.map(|open| DataGridEvent::Cancelled {
            request_id: open.id,
        })
        .into_iter()
        .collect()
    }

    /// Plans the rows again, after the data changed. The selection keeps the rows that still exist.
    /// An error stays visible until the next call that succeeds.
    pub fn refresh(&mut self, source: &impl RowSource) -> Result<(), ModelError> {
        self.facets.borrow_mut().clear();
        let planned = if self.provided {
            given(source, &self.columns, &self.config)
        } else {
            plan(source, &self.columns, &self.config)
        };
        match planned {
            Ok(plan) if self.provided => {
                self.take_given(plan, source);
                Ok(())
            }
            Ok(plan) => {
                self.take(plan, source);
                Ok(())
            }
            Err(error) => {
                self.error = Some(error.clone());
                Err(error)
            }
        }
    }

    /// The key of the line of a row. Groups have another prefix, so that no identity can collide.
    fn row_key(&self, id: &Id) -> String {
        format!("r/{}/{id}", self.left.get(id).copied().unwrap_or(0))
    }

    /// The row of a key, if the key is still valid.
    fn row_of(&self, key: &str) -> Option<Id> {
        let (_, id) = key.strip_prefix("r/")?.split_once('/')?;
        let id = Id::new(id);
        (self.row_key(&id) == key).then_some(id)
    }

    /// Tells the source which row has an open editor.
    pub(super) fn keep_row(&self, source: &impl RowSource) {
        source.keep(self.editing.as_ref().map(|e| &e.row));
    }

    /// Takes the plan of a provider; reads the rows that are there and no other. A row that is not
    /// there may still exist, so the selection stays.
    fn take_given(&mut self, plan: RowPlan, source: &impl RowSource) {
        self.error = None;
        self.plan = plan;
        self.places.clear();
        self.there.clear();
        for row in source.loaded_positions() {
            let id = source.id(row).clone();
            self.places.insert(id.clone(), row);
            self.there.insert(row, id);
        }
        let open = self.editing.as_ref();
        if open.is_some_and(|e| !self.places.contains_key(&e.row)) {
            self.editing = None;
        }
        self.keep_row(source);
        self.reported = self.selection().into_iter().collect();
    }

    fn take(&mut self, plan: RowPlan, source: &impl RowSource) {
        self.error = None;
        let existing: BTreeSet<&Id> = (0..source.len()).map(|row| source.id(row)).collect();
        let known = self.selection().into_iter().chain(self.cursor_row());
        let gone: BTreeSet<Id> = known.filter(|id| !existing.contains(id)).collect();
        if self.cursor_row().is_some_and(|id| gone.contains(&id)) {
            self.table.clear_cursor();
            self.table.clear_anchor();
        }
        if self
            .editing
            .as_ref()
            .is_some_and(|e| !existing.contains(&e.row))
        {
            self.editing = None;
        }
        for id in gone {
            *self.left.entry(id).or_default() += 1;
        }
        self.plan = plan;
        self.lay_out(source);
        self.keep_row(source);
        self.reported = self.selection().into_iter().collect();
    }

    /// Finds the lines that are shown and gives each its key.
    fn lay_out(&mut self, source: &impl RowSource) {
        let paths = GroupPath::of(&self.plan);
        let mut numbers = BTreeMap::new();
        let mut groups = paths.iter();
        // The key and depth of the content of each group line, by its position in the plan.
        let mut headers = BTreeMap::new();
        for (at, row) in self.plan.rows.iter().enumerate() {
            // Data rows take no path.
            if let PlanRow::Group { depth, .. } = row
                && let Some(path) = groups.next()
            {
                let number = self.numbers.get(path).copied().unwrap_or_else(|| {
                    self.groups_made += 1;
                    self.groups_made
                });
                numbers.insert(path.clone(), number);
                let open = !self.folded.contains(path);
                headers.insert(at, (number, *depth, open));
            }
        }
        self.numbers = numbers;
        self.places.clear();
        self.lines = Vec::with_capacity(self.plan.rows.len());
        let mut inside = 0;
        for at in shown(&self.plan, &self.folded) {
            let line = match &self.plan.rows[at] {
                PlanRow::Data { row } => {
                    let id = source.id(*row);
                    self.places.insert(id.clone(), self.lines.len());
                    let key = self.row_key(id);
                    Line {
                        at,
                        depth: inside,
                        open: None,
                        key,
                    }
                }
                PlanRow::Group { .. } => {
                    let (number, depth, open) = headers[&at];
                    let depth = u32::try_from(depth).unwrap_or(u32::MAX);
                    inside = depth.saturating_add(1);
                    Line {
                        at,
                        depth,
                        open: Some(open),
                        key: format!("g/{number}"),
                    }
                }
            };
            self.lines.push(line);
        }
    }

    /// The groups that are folded, in order.
    pub fn collapsed(&self) -> Vec<GroupPath> {
        self.folded.iter().cloned().collect()
    }

    /// Folds these groups and opens all others; [`DataGridState::refresh`] applies it. A path whose
    /// group is not there now is kept for when it comes.
    pub fn set_collapsed(&mut self, groups: impl IntoIterator<Item = GroupPath>) {
        self.folded = groups.into_iter().collect();
    }

    /// Folds or opens the group of the line with this key. Whether that changed anything.
    pub(super) fn fold(&mut self, source: &impl RowSource, key: &str, open: bool) -> bool {
        let Some(at) = self.lines.iter().find(|l| l.key == key).map(|l| l.at) else {
            return false;
        };
        let path = self.numbers.iter().find(|(_, n)| format!("g/{n}") == key);
        let Some(path) = path.map(|(path, _)| path.clone()) else {
            return false;
        };
        let changed = if open {
            self.folded.remove(&path)
        } else {
            self.folded.insert(path)
        };
        if !changed || !matches!(self.plan.rows.get(at), Some(PlanRow::Group { .. })) {
            return false;
        }
        self.lay_out(source);
        // Nothing may act on a row that is folded away.
        let hidden = |id: &Id| !self.places.contains_key(id);
        if self.cursor_row().is_some_and(|id| hidden(&id)) {
            self.table.clear_cursor();
            self.table.clear_anchor();
        }
        if self.editing.as_ref().is_some_and(|e| hidden(&e.row)) {
            self.editing = None;
        }
        self.keep_row(source);
        true
    }

    /// Whether the line with this key is a group, and then whether it is open.
    pub(super) fn group_open(&self, key: &str) -> Option<bool> {
        self.lines
            .iter()
            .find(|l| l.key == key)
            .and_then(|l| l.open)
    }

    /// Whether the table has groups.
    pub(super) fn grouped(&self) -> bool {
        !self.numbers.is_empty()
    }

    /// How many lines the table shows.
    pub(super) fn line_count(&self) -> usize {
        if self.provided {
            self.plan.count
        } else {
            self.lines.len()
        }
    }

    /// The shown line at this position.
    pub(super) fn line(&self, line: usize) -> Option<&Line> {
        self.lines.get(line)
    }

    /// What the plan has at the shown line.
    pub(super) fn planned(&self, line: usize) -> Option<Cow<'_, PlanRow>> {
        if self.provided {
            let row = Cow::Owned(PlanRow::Data { row: line });
            return (line < self.plan.count).then_some(row);
        }
        let line = self.lines.get(line)?;
        self.plan.rows.get(line.at).map(Cow::Borrowed)
    }

    /// How the table is arranged.
    pub fn config(&self) -> &ViewConfig {
        &self.config
    }

    /// Arranges the table; [`DataGridState::refresh`] applies it to the rows. With an unknown column
    /// nothing changes. A width outside [`COLUMN_WIDTHS`] becomes the nearest one inside, because an
    /// arrangement from a file must not hide a column or push the others out of reach.
    pub fn set_config(&mut self, mut config: ViewConfig) -> Result<(), ModelError> {
        config.check()?;
        let known = |id: &Id| self.columns.iter().any(|c| c.id == *id);
        if let Some(id) = config.named().find(|id| !known(id)) {
            return Err(ModelError::UnknownId { id: id.clone() });
        }
        let mut seen = BTreeSet::new();
        if let Some(view) = config.columns.iter().find(|c| !seen.insert(&c.id)) {
            return Err(ModelError::DuplicateId {
                id: view.id.clone(),
            });
        }
        // The plan refuses a column that is grouped twice, so it must not get into the state.
        let mut grouped = BTreeSet::new();
        if let Some(id) = config.group.iter().find(|id| !grouped.insert(*id)) {
            return Err(ModelError::DuplicateId { id: id.clone() });
        }
        if !self.can.sort {
            config.sort.clear();
        }
        if !self.can.filter {
            config.filters.clear();
        }
        if !self.can.search {
            config.search.clear();
        }
        // Text that the user is typing keeps its caret.
        if self.search.text != config.search {
            self.search = TextEdit::new(config.search.clone());
        }
        for view in &mut config.columns {
            view.width = view
                .width
                .clamp(*COLUMN_WIDTHS.start(), *COLUMN_WIDTHS.end());
        }
        self.config = config;
        self.arranged = arrange(&self.columns, &self.config);
        self.facets.borrow_mut().clear();
        self.sync_table();
        Ok(())
    }

    /// Hands the arrangement to Rune's table, which draws it.
    fn sync_table(&mut self) {
        match self.config.sort.first() {
            Some(sort) => {
                let direction = if sort.descending {
                    SortDir::Descending
                } else {
                    SortDir::Ascending
                };
                self.table.set_sort(sort.column.as_str(), direction);
            }
            None => self.table.clear_sort(),
        }
        let views = self.views();
        self.table
            .set_column_order(views.iter().map(|v| v.id.as_str().to_owned()));
        for view in &views {
            self.table.set_column_width(view.id.as_str(), view.width);
            self.table
                .set_column_hidden(view.id.as_str(), !view.visible);
        }
    }

    /// Every column in the order that is shown: frozen ones first, unlisted ones last.
    pub fn views(&self) -> Vec<ColumnView> {
        self.arranged.clone()
    }

    /// [`Self::views`] without a copy.
    pub(super) fn arrangement(&self) -> &[ColumnView] {
        &self.arranged
    }

    /// The column of the host with this identity.
    pub(super) fn column_spec(&self, id: &Id) -> Option<&ColumnSpec> {
        self.columns.get(*self.at.get(id)?)
    }

    /// The first values of a column with their counts, at most `most`. The rows are read once
    /// after each [`Self::refresh`].
    pub(super) fn values_of(
        &self,
        source: &impl RowSource,
        column: &Id,
        most: usize,
    ) -> Option<Rc<[Facet]>> {
        if let Some(known) = self.facets.borrow().get(column) {
            return Some(Rc::clone(known));
        }
        let all = facets(source, &self.columns, &self.config, column).ok()?;
        let first: Rc<[Facet]> = all.into_iter().take(most).collect();
        let mut known = self.facets.borrow_mut();
        known.insert(column.clone(), Rc::clone(&first));
        Some(first)
    }

    /// The columns of the host.
    pub fn columns(&self) -> &[ColumnSpec] {
        &self.columns
    }

    /// The planned rows.
    pub fn plan(&self) -> &RowPlan {
        &self.plan
    }

    /// Why there are no rows, if the last refresh failed.
    pub fn error(&self) -> Option<&ModelError> {
        self.error.as_ref()
    }

    /// The identities of the selected rows in the order they are shown; rows that a filter hides or
    /// that are folded away come last.
    pub fn selection(&self) -> Vec<Id> {
        self.in_order(self.table.selected())
    }

    /// Selects this row alone and puts the cursor on it; reports nothing, since the host did it.
    /// A row that is not shown, such as an unknown, filtered or folded one, changes nothing.
    /// Returns whether the row is selected now.
    pub fn select_row(&mut self, row: &Id) -> bool {
        if !self.places.contains_key(row) {
            return false;
        }
        self.table.select(self.row_key(row));
        self.reported = self.selection().into_iter().collect();
        true
    }

    /// Empties the selection and keeps the cursor; reports nothing, since the host did it.
    pub fn clear_selection(&mut self) {
        self.table.clear_selection();
        self.reported.clear();
    }

    /// Whether this selection is news to the host, which then knows it.
    pub(super) fn note_selection(&mut self, selection: &[Id]) -> bool {
        let now: BTreeSet<Id> = selection.iter().cloned().collect();
        let news = now != self.reported;
        self.reported = now;
        news
    }

    /// Every row of the current lines, as [`Self::selection`] gives them.
    pub(super) fn all_rows(&self) -> Vec<Id> {
        if self.provided {
            return self.there.values().cloned().collect();
        }
        self.in_order(self.lines.iter().map(|line| line.key.as_str()))
    }

    fn in_order<'k>(&self, keys: impl Iterator<Item = &'k str>) -> Vec<Id> {
        let mut all: Vec<Id> = keys.filter_map(|key| self.row_of(key)).collect();
        // The table keeps them in no order.
        let place = |id: &Id| self.places.get(id).copied().unwrap_or(usize::MAX);
        all.sort_unstable_by(|a, b| place(a).cmp(&place(b)).then_with(|| a.cmp(b)));
        all
    }

    /// Selects the line of the cursor alone; `false` without a cursor.
    pub(super) fn select_cursor(&mut self) -> bool {
        let Some(line) = self.table.cursor().map(str::to_owned) else {
            return false;
        };
        self.table.select(line);
        true
    }

    /// Reduces the selection to the line of the cursor, and empties it when it is that already
    /// or that line is not shown; `false` when there is nothing to reduce.
    pub(super) fn collapse_selection(&mut self) -> bool {
        let shown = self.table.cursor().is_some_and(|key| self.has_line(key));
        if shown {
            return match self.table.selected_len() {
                0 => false,
                1 => {
                    self.table.clear_selection();
                    true
                }
                _ => self.select_cursor(),
            };
        }
        let any = self.table.cursor().is_some() || self.table.selected_len() > 0;
        self.table.reset_selection();
        any
    }

    /// Whether a shown line has this key.
    fn has_line(&self, key: &str) -> bool {
        if !self.provided {
            return self.lines.iter().any(|line| line.key == key);
        }
        let missing = key.strip_prefix("u/").and_then(|n| n.parse::<usize>().ok());
        missing.is_some_and(|n| n < self.plan.count && !self.there.contains_key(&n))
            || self
                .row_of(key)
                .is_some_and(|id| self.places.contains_key(&id))
    }

    /// The row and column of the cursor.
    pub fn cursor(&self) -> Option<(Id, Id)> {
        Some((self.cursor_row()?, self.column.clone()?))
    }

    fn cursor_row(&self) -> Option<Id> {
        self.row_of(self.table.cursor()?)
    }

    pub(super) fn line_key(&self, line: usize) -> Cow<'_, str> {
        if self.provided {
            return match self.there.get(&line) {
                Some(id) => Cow::Owned(self.row_key(id)),
                None if line < self.plan.count => Cow::Owned(format!("u/{line}")),
                None => Cow::Borrowed(""),
            };
        }
        Cow::Borrowed(self.lines.get(line).map_or("", |l| l.key.as_str()))
    }

    /// The visible columns in order.
    fn visible(&self) -> Vec<ColumnSpec> {
        let views = self.arranged.iter().filter(|v| v.visible);
        views
            .filter_map(|v| self.column_spec(&v.id).cloned())
            .collect()
    }

    /// Whether the row is one of a provider that is not there.
    pub(super) fn is_missing(&self, source: &impl RowSource, row: usize) -> bool {
        self.provided && !source.is_loaded(row)
    }

    /// The shown rows and columns as delimited text with a row of titles, without the groups. Rows of
    /// a provider that are not there are left out.
    pub fn export(
        &self,
        source: &impl RowSource,
        delimiter: Delimiter,
        options: WriteOptions,
    ) -> String {
        let listed = self.plan.rows.iter().filter_map(|row| match row {
            PlanRow::Data { row } => Some(*row),
            PlanRow::Group { .. } => None,
        });
        let rows = listed.chain(self.there.keys().copied());
        // After a failed refresh the plan is of other data, and the grid shows none of it.
        let rows = rows.filter(|row| self.error.is_none() && *row < source.len());
        let rows: Vec<usize> = rows.filter(|row| !self.is_missing(source, *row)).collect();
        let columns = self.visible();
        table(
            source,
            &rows,
            &columns.iter().collect::<Vec<_>>(),
            delimiter,
            options,
        )
    }

    /// Moves the cursor to the first or last line and selects it.
    pub(super) fn edge_row(&mut self, last: bool, tx: &mut Tx) -> bool {
        let Some(count) = self.line_count().checked_sub(1) else {
            return false;
        };
        let line = self.line_key(if last { count } else { 0 }).into_owned();
        self.table.reveal(line, tx);
        true
    }

    /// Moves the cursor to the first or last column.
    pub(super) fn edge_column(&mut self, last: bool) {
        let columns = self.visible();
        let column = if last {
            columns.last()
        } else {
            columns.first()
        };
        self.column = column.map(|c| c.id.clone());
    }

    /// Moves the cursor by columns; to the first column when it is in none.
    pub(super) fn step_column(&mut self, forward: bool) {
        let columns = self.visible();
        let at = columns
            .iter()
            .position(|c| Some(&c.id) == self.column.as_ref());
        let next = match (at, forward) {
            (None, _) => 0,
            (Some(i), true) => (i + 1).min(columns.len().saturating_sub(1)),
            (Some(i), false) => i.saturating_sub(1),
        };
        self.column = columns.get(next).map(|c| c.id.clone());
    }

    /// Scrolls sideways as far as it takes to show the whole column of the cursor beside the
    /// frozen ones, which are always in view.
    pub(super) fn reveal_column(&self, tx: &mut Tx) {
        let width = self.frame[1];
        let (mut at, mut frozen) = (0.0_f32, 0.0_f32);
        for view in self.arranged.iter().filter(|v| v.visible) {
            if Some(&view.id) == self.column.as_ref() {
                if !view.frozen && width > 0.0 {
                    let now = (self.frame[0] - self.rows_at).max(0.0);
                    // A column wider than the room shows its start.
                    let most = (at - frozen).max(0.0);
                    let least = (at + view.width - width).min(most).max(0.0);
                    // Asked for even without a change, so that a scroll under way stops here.
                    tx.scroll_to_x(format!("{}/viewport", self.key), now.clamp(least, most));
                }
                return;
            }
            at += view.width;
            if view.frozen {
                frozen += view.width;
            }
        }
    }

    /// Sorts by one column.
    pub(super) fn sort_by(&mut self, column: &str, direction: SortDir) {
        let descending = direction == SortDir::Descending;
        self.config.sort = vec![SortSpec {
            column: Id::new(column),
            descending,
        }];
    }

    pub(super) fn reorder(&mut self) {
        let order = self.table.column_order().to_vec();
        let mut views = self.views();
        let place = |v: &ColumnView| order.iter().position(|id| id == v.id.as_str());
        views.sort_by_key(|v| (!v.frozen, place(v).unwrap_or(usize::MAX)));
        self.config.columns = views;
        self.arranged = arrange(&self.columns, &self.config);
        self.sync_table();
    }

    pub(super) fn resize(&mut self, widths: &[(&str, f32)]) {
        let mut views = self.views();
        for view in &mut views {
            let new = widths.iter().find(|(id, _)| *id == view.id.as_str());
            view.width = new.map_or(view.width, |(_, w)| *w);
        }
        self.config.columns = views;
        self.arranged = arrange(&self.columns, &self.config);
    }

    /// Gives a column the width that the host gave it. Whether that changed the arrangement.
    pub(super) fn fit(&mut self, column: &Id) -> bool {
        let Some(width) = self
            .columns
            .iter()
            .find(|c| c.id == *column)
            .map(|c| c.width)
        else {
            return false;
        };
        let changed = self
            .views()
            .iter()
            .any(|v| v.id == *column && v.width.to_bits() != width.to_bits());
        if changed {
            self.resize(&[(column.as_str(), width)]);
        }
        self.table.set_column_width(column.as_str(), width);
        changed
    }

    /// Opens the editor in the cell of the cursor, if its column can be edited: it has an editor, or
    /// is one of `own`, the columns with an editor of the host.
    pub(super) fn open_editor(&mut self, source: &impl RowSource, own: &Editors) -> bool {
        let Some((row, column)) = self.cursor() else {
            return false;
        };
        let editable = self
            .columns
            .iter()
            .any(|c| c.id == column && (c.editor.is_some() || own.contains_key(&c.id)));
        let at = self.source_row(&row).filter(|at| *at < source.len());
        let Some(at) = at.filter(|_| editable) else {
            return false;
        };
        let opened = source.value(at, &column);
        let text = opened.to_string();
        let mut edit = TextEdit::new(text.clone());
        edit.set_selection(0, text.len());
        self.notice = None;
        self.editing = Some(Editing {
            row,
            column,
            text: edit,
            invalid: false,
            opened,
            offered: text,
        });
        self.keep_row(source);
        true
    }

    /// Puts the cursor and the selection back on the cell of the open editor; `false` without
    /// one.
    pub(super) fn back_to_editor(&mut self) -> bool {
        let Some(editing) = &self.editing else {
            return false;
        };
        let line = self.row_key(&editing.row);
        self.column = Some(editing.column.clone());
        self.table.select(line);
        true
    }

    /// The position in the source of a planned row.
    fn source_row(&self, id: &Id) -> Option<usize> {
        match *self.planned(*self.places.get(id)?)? {
            PlanRow::Data { row } => Some(row),
            PlanRow::Group { .. } => None,
        }
    }

    /// Closes the editor and gives its change; keeps it open with an error when the text is no value.
    /// An unchanged value gives no change.
    pub(super) fn commit(&mut self, source: &impl RowSource) -> Option<CellChange> {
        let editing = self.editing.as_ref()?;
        // What was not touched is no edit, also where the text reads as another value, as an
        // empty text does, or where the host has another value by now.
        let row = self.source_row(&editing.row);
        if editing.text.text == editing.offered {
            self.editing = None;
            return None;
        }
        let spec = self.columns.iter().find(|c| c.id == editing.column);
        let after = spec
            .and_then(|c| c.editor)
            .and_then(|e| e.read(&editing.text.text));
        let row = row.filter(|row| *row < source.len());
        let (Some(after), Some(_)) = (after, row) else {
            // A row that is no longer shown has no editor either.
            let open = row.is_some();
            self.editing = self.editing.take().filter(|_| open);
            if let Some(editing) = &mut self.editing {
                editing.invalid = true;
            }
            return None;
        };
        self.change(after)
    }

    /// Closes the editor and gives the change to this value of the host's editor.
    pub(super) fn settle(
        &mut self,
        source: &impl RowSource,
        value: Option<CellValue>,
    ) -> Option<CellChange> {
        let row = self.editing.as_ref().and_then(|e| self.source_row(&e.row));
        let row = row.filter(|row| *row < source.len());
        let (Some(after), Some(_)) = (value, row) else {
            self.editing = None;
            return None;
        };
        self.change(after)
    }

    fn change(&mut self, after: CellValue) -> Option<CellChange> {
        let editing = self.editing.take()?;
        let before = editing.opened;
        (before != after).then_some(CellChange {
            row: editing.row,
            column: editing.column,
            before,
            after,
        })
    }

    /// The selected rows, or the row of the cursor, as tab-separated text.
    pub(super) fn copied(&self, source: &impl RowSource, options: WriteOptions) -> Option<String> {
        let mut lines: Vec<usize> = self
            .selection()
            .iter()
            .filter_map(|id| self.places.get(id).copied())
            .collect();
        lines.sort_unstable();
        let rows: Vec<usize> = lines
            .iter()
            .filter_map(|line| match self.planned(*line).as_deref() {
                Some(PlanRow::Data { row }) => Some(*row),
                _ => None,
            })
            .filter(|row| *row < source.len())
            .collect();
        let columns = self.visible();
        let columns: Vec<&Id> = columns.iter().map(|c| &c.id).collect();
        (!rows.is_empty()).then(|| copy(source, &rows, &columns, options))
    }

    /// The changes of a paste at the cursor; none, and a notice, when it does not fit.
    pub(super) fn pasted(
        &mut self,
        source: &impl RowSource,
        text: &str,
        limits: ReadLimits,
    ) -> Vec<CellChange> {
        self.notice = None;
        let Some((row, column)) = self.cursor() else {
            return Vec::new();
        };
        let from = self.places.get(&row).copied().unwrap_or(usize::MAX);
        let count = self.line_count();
        let rows: Vec<usize> = (from.min(count)..count)
            .filter_map(|line| match self.planned(line).as_deref() {
                Some(PlanRow::Data { row }) => Some(*row),
                _ => None,
            })
            // The grid cannot propose changes of rows that it does not know.
            .take_while(|row| *row < source.len() && !self.is_missing(source, *row))
            .collect();
        let columns = self.visible();
        let columns: Vec<&ColumnSpec> = columns.iter().skip_while(|c| c.id != column).collect();
        paste(source, &rows, &columns, text, limits).unwrap_or_else(|error| {
            self.notice = Some(match error {
                ModelError::LimitExceeded { .. } => Notice::Limit,
                ModelError::InvalidNumber { .. } => Notice::Invalid,
                _ => Notice::Misfit,
            });
            Vec::new()
        })
    }
}

/// Every column in the order that is shown.
fn arrange(columns: &[ColumnSpec], config: &ViewConfig) -> Vec<ColumnView> {
    #[cfg(test)]
    ARRANGED.with(|count| count.set(count.get() + 1));
    let listed: BTreeSet<&Id> = config.columns.iter().map(|v| &v.id).collect();
    let missing = columns.iter().filter(|c| !listed.contains(&c.id));
    let missing = missing.map(|c| ColumnView {
        id: c.id.clone(),
        visible: true,
        width: c.width,
        frozen: false,
    });
    let mut all: Vec<ColumnView> = config.columns.iter().cloned().chain(missing).collect();
    all.sort_by_key(|v| !v.frozen);
    all
}

#[cfg(test)]
thread_local! {
    /// How often the columns were arranged, for the test of the work per frame.
    pub(super) static ARRANGED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
