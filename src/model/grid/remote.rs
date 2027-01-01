//! `RemoteRows`: the loaded blocks of a remote table, as a [`RowSource`]
//! (`grid-data-providers`).
//!
//! The library carries out no request: [`RemoteRows::need`] names the blocks to fetch, and the host
//! hands each answer back to [`RemoteRows::answer`] or [`RemoteRows::fail`].

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;

use super::{CellChange, CellValue, ConditionGroup, FilterSpec, RowSource, SortSpec, ViewConfig};
use crate::model::base::{Applied, Id, ModelError, RequestId};

/// The most failed blocks that are remembered.
const MOST_FAILURES: usize = 16;
/// The most characters of a reason of the host that are kept.
const MOST_REASON: usize = 200;

/// The block sizes that [`RemoteLimits`] takes. Smaller blocks than a window shows would drop rows
/// in view to load others.
const BLOCK: RangeInclusive<usize> = 50..=500;
/// How many blocks can be kept; the fewest hold what the grid needs at once and the next block.
const BLOCKS: RangeInclusive<usize> = 6..=200;
const PENDING: RangeInclusive<usize> = 0..=1000;
const ROWS: RangeInclusive<usize> = 1..=1_000_000;

/// What the server behind a provider can do. What it cannot do, the grid does not offer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Capabilities {
    /// It sorts the rows.
    pub sort: bool,
    /// It applies filters.
    pub filter: bool,
    /// It searches.
    pub search: bool,
}

impl Capabilities {
    /// All of them.
    pub const ALL: Capabilities = Capabilities {
        sort: true,
        filter: true,
        search: true,
    };
}

/// How much a [`RemoteRows`] holds. A value outside its range becomes the nearest one inside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RemoteLimits {
    /// The rows of one block, 50 to 500.
    pub block: usize,
    /// The blocks that are kept besides those with unanswered edits, 6 to 200.
    pub blocks: usize,
    /// The rows with unanswered edits, at most 1,000.
    pub pending: usize,
    /// The most rows that are offered, at most 1,000,000, whatever total the server names.
    pub rows: usize,
}

impl Default for RemoteLimits {
    fn default() -> RemoteLimits {
        RemoteLimits {
            block: 100,
            blocks: 10,
            pending: 100,
            rows: 100_000,
        }
    }
}

impl RemoteLimits {
    fn bounded(self) -> RemoteLimits {
        let into = |v: usize, r: RangeInclusive<usize>| v.clamp(*r.start(), *r.end());
        RemoteLimits {
            block: into(self.block, BLOCK),
            blocks: into(self.blocks, BLOCKS),
            pending: into(self.pending, PENDING),
            rows: into(self.rows, ROWS),
        }
    }
}

/// What the server has to arrange the rows by.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Query {
    /// The sort order; later columns decide ties.
    pub sort: Vec<SortSpec>,
    /// The filters, which all have to pass.
    pub filters: Vec<FilterSpec>,
    /// Conditions joined by and and or, which have to hold besides the filters.
    pub condition: ConditionGroup,
    /// Text that a column has to contain; empty for none.
    pub search: String,
}

/// Rows for the host to fetch.
#[derive(Clone, Debug, PartialEq)]
pub struct BlockRequest {
    /// The identity to answer with.
    pub request_id: RequestId,
    /// The first row.
    pub first: usize,
    /// How many rows.
    pub count: usize,
    /// How the server has to arrange the table.
    pub query: Query,
}

/// What the host has to start and to stop.
#[derive(Clone, Debug, Default, PartialEq)]
#[must_use = "the host has to carry out the requests"]
pub struct RemoteRequests {
    /// Blocks to fetch.
    pub load: Vec<BlockRequest>,
    /// Requests whose answers are not needed any more.
    pub cancel: Vec<RequestId>,
}

/// One row of an answer.
#[derive(Clone, Debug, PartialEq)]
pub struct RemoteRow {
    /// Its identity, the same in every arrangement.
    pub id: Id,
    /// Its values, one for each column of the [`RemoteRows`], in that order.
    pub values: Vec<CellValue>,
}

/// The answer to a [`BlockRequest`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Block {
    /// The rows from the first that was asked for.
    pub rows: Vec<RemoteRow>,
    /// How many rows the table has, if the server knows.
    pub total: Option<usize>,
}

/// What became of an answer.
#[derive(Clone, Debug, PartialEq)]
#[must_use = "a stale answer changed nothing, and cancelled requests can be stopped"]
pub struct Answered {
    /// Whether the answer was used.
    pub applied: Applied,
    /// Requests for rows that the table turned out not to have.
    pub cancel: Vec<RequestId>,
}

/// Why a block was refused.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum BlockError {
    /// More rows than were asked for.
    #[error("the block has more rows than were asked for")]
    TooManyRows,
    /// Another number of rows than its total allows, or of values than there are columns.
    #[error("the block does not have the expected shape at row {row}")]
    Malformed {
        /// The first row of the block that is wrong or missing, from 0.
        row: usize,
    },
    /// An identity that is at another position too.
    #[error("the identity {id} occurs twice")]
    Duplicate {
        /// The repeated identity.
        id: Id,
    },
}

impl BlockError {
    /// The stable code of the error (`RKA-026`).
    pub fn code(&self) -> &'static str {
        match self {
            BlockError::TooManyRows => "limit_exceeded",
            BlockError::Malformed { .. } => "invalid_block",
            BlockError::Duplicate { .. } => "duplicate_id",
        }
    }
}

/// Why a block is not there.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FailureReason {
    /// The host could not get it; the text is for the user.
    Host(String),
    /// Its answer was refused.
    Refused(BlockError),
}

/// A block that could not be loaded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadFailure {
    /// The first row.
    pub first: usize,
    /// How many rows.
    pub count: usize,
    /// Why.
    pub reason: FailureReason,
}

/// The blocks of a remote table that are there, at most as many as [`RemoteLimits`] allows.
///
/// ```
/// use rune_kit_extended::model::base::Id;
/// use rune_kit_extended::model::grid::{
///     Block, Capabilities, CellValue, RemoteLimits, RemoteRow, RemoteRows, RowSource,
/// };
///
/// let mut rows = RemoteRows::new(vec![Id::new("city")], Capabilities::ALL, RemoteLimits::default());
/// let asked = rows.need(0, 20);
/// let row = RemoteRow { id: Id::new("7"), values: vec![CellValue::Text("Bonn".into())] };
/// let block = Block { rows: vec![row], total: Some(1) };
/// let answered = rows.answer(asked.load[0].request_id, block);
/// assert!(answered.is_ok());
/// assert_eq!(rows.len(), 1);
/// ```
#[derive(Debug)]
pub struct RemoteRows {
    columns: Vec<Id>,
    can: Capabilities,
    limits: RemoteLimits,
    query: Query,
    /// The loaded blocks by their number. A row that moved to another block leaves a gap.
    blocks: BTreeMap<usize, Vec<Option<RemoteRow>>>,
    /// The position of each loaded row.
    places: BTreeMap<Id, usize>,
    /// The blocks that are asked for, with their number of rows.
    open: BTreeMap<RequestId, (usize, usize)>,
    failed: BTreeMap<usize, FailureReason>,
    /// Blocks that lost a row to a newer block.
    displaced: BTreeSet<usize>,
    /// Rows with unanswered edits, and how many edits.
    held: BTreeMap<Id, usize>,
    total: Option<usize>,
    /// The end of the last row that was ever there; it places the end while the total is unknown.
    end: usize,
    /// The row that was read or needed last: what is in view.
    view: Cell<usize>,
    requests: u64,
    /// The row with an open editor in the grid.
    editing: RefCell<Option<Id>>,
    /// The identity of a row that is not there, so that `id` cannot fail.
    none: Id,
}

impl RemoteRows {
    /// An empty table with these columns.
    pub fn new(columns: Vec<Id>, can: Capabilities, limits: RemoteLimits) -> RemoteRows {
        RemoteRows {
            columns,
            can,
            limits: limits.bounded(),
            query: Query::default(),
            blocks: BTreeMap::new(),
            places: BTreeMap::new(),
            open: BTreeMap::new(),
            failed: BTreeMap::new(),
            displaced: BTreeSet::new(),
            held: BTreeMap::new(),
            total: None,
            end: 0,
            view: Cell::new(0),
            requests: 0,
            editing: RefCell::default(),
            none: Id::new(""),
        }
    }

    /// What the server can do.
    pub fn capabilities(&self) -> Capabilities {
        self.can
    }

    /// The limits in force.
    pub fn limits(&self) -> RemoteLimits {
        self.limits
    }

    /// The arrangement that the blocks are of.
    pub fn query(&self) -> &Query {
        &self.query
    }

    /// The number of rows as the server last named it, which may exceed the rows offered.
    pub fn total(&self) -> Option<usize> {
        self.total
    }

    /// How many rows are there.
    pub fn loaded_rows(&self) -> usize {
        self.places.len()
    }

    /// Takes over the sort, filters and search of an arrangement, as far as the server can do them.
    /// If that changes the query, everything loaded is dropped; gives the requests to stop.
    pub fn arrange(&mut self, config: &ViewConfig) -> Vec<RequestId> {
        let mut query = Query::default();
        if self.can.sort {
            query.sort.clone_from(&config.sort);
        }
        if self.can.filter {
            query.filters.clone_from(&config.filters);
            query.condition.clone_from(&config.condition);
        }
        if self.can.search {
            query.search.clone_from(&config.search);
        }
        if query == self.query {
            return Vec::new();
        }
        self.query = query;
        self.reset()
    }

    /// Drops everything loaded, because the data changed on the server; gives the requests to stop.
    /// Unanswered edits stay held.
    pub fn reset(&mut self) -> Vec<RequestId> {
        self.blocks.clear();
        self.places.clear();
        self.failed.clear();
        self.displaced.clear();
        self.total = None;
        self.end = 0;
        self.view.set(0);
        std::mem::take(&mut self.open).into_keys().collect()
    }

    /// The rows from `first` on are needed. Gives the requests for the blocks of them that are
    /// neither there nor on their way, and for the block after them.
    pub fn need(&mut self, first: usize, count: usize) -> RemoteRequests {
        let mut out = RemoteRequests::default();
        if count == 0 || first >= self.len() {
            return out;
        }
        self.view.set(first);
        let size = self.limits.block;
        let last = first.saturating_add(count).min(self.len()) - 1;
        // No need, however large, asks for more than is kept.
        let through = (last / size + 1).min(first / size + self.limits.blocks - 1);
        let wanted = first / size..=through;
        for number in wanted.clone() {
            if !self.complete(number) && !self.failed.contains_key(&number) {
                out.load.extend(self.ask(number));
            }
        }
        self.cancel_far(&wanted, &mut out);
        out
    }

    /// Asks again for the failed block that starts at or holds `first`, and for no other.
    pub fn retry(&mut self, first: usize) -> RemoteRequests {
        let number = first / self.limits.block;
        let mut out = RemoteRequests::default();
        if self.failed.remove(&number).is_some() {
            // The user asks, so a block that lost rows before may take rows of others again;
            // otherwise a block refused for that could never arrive.
            self.displaced.remove(&number);
            self.view.set(first);
            out.load.extend(self.ask(number));
            self.cancel_far(&(number..=number), &mut out);
        }
        out
    }

    /// Cancels requests above the limit of open ones, the farthest from the rows in view first,
    /// but none for a `wanted` block.
    fn cancel_far(&mut self, wanted: &RangeInclusive<usize>, out: &mut RemoteRequests) {
        let size = self.limits.block;
        while self.open.len() > self.limits.blocks {
            let spare = self.open.iter();
            let spare = spare.filter(|(_, (first, _))| !wanted.contains(&(first / size)));
            let far = spare.max_by_key(|(_, (first, _))| self.distance(first / size));
            let Some(id) = far.map(|(id, _)| *id) else {
                break;
            };
            self.open.remove(&id);
            out.cancel.push(id);
        }
    }

    /// Takes the answer to a request. A request that is not open any more gives `Stale`. A block
    /// that is refused counts as failed.
    pub fn answer(&mut self, request: RequestId, block: Block) -> Result<Answered, BlockError> {
        let Some((first, count)) = self.open.remove(&request) else {
            return Ok(Answered {
                applied: Applied::Stale,
                cancel: Vec::new(),
            });
        };
        let number = first / self.limits.block;
        if let Err(error) = self.check(number, first, count, &block) {
            self.note(number, FailureReason::Refused(error.clone()));
            return Err(error);
        }
        let length = block.rows.len();
        match block.total {
            Some(total) => self.total = Some(total),
            None if length < count => self.total = Some(first + length),
            // A table that goes on past the total is of unknown length again.
            None => self.total = self.total.filter(|total| *total >= first + length),
        }
        self.store(number, block.rows);
        let end = self.end.max(first + length);
        self.end = self.total.map_or(end, |total| end.min(total));
        let cancel = self.shrink();
        self.evict();
        Ok(Answered {
            applied: Applied::Accepted,
            cancel,
        })
    }

    /// The host could not get the block; `reason` is shown to the user.
    pub fn fail(&mut self, request: RequestId, reason: impl Into<String>) -> Applied {
        let Some((first, _)) = self.open.remove(&request) else {
            return Applied::Stale;
        };
        let reason = reason.into().chars().take(MOST_REASON).collect();
        self.note(first / self.limits.block, FailureReason::Host(reason));
        Applied::Accepted
    }

    /// The blocks that could not be loaded, those nearest to the rows in view first.
    pub fn failures(&self) -> Vec<LoadFailure> {
        let mut all: Vec<_> = self.failed.iter().collect();
        all.sort_by_key(|(number, _)| (self.distance(**number), **number));
        all.into_iter()
            .map(|(number, reason)| {
                let first = number * self.limits.block;
                LoadFailure {
                    first,
                    count: self.extent(*number),
                    reason: reason.clone(),
                }
            })
            .collect()
    }

    /// Holds the rows of an edit that the server has not answered, so that they are not dropped.
    /// With more rows than [`RemoteLimits::pending`] nothing is held.
    pub fn hold(&mut self, changes: &[CellChange]) -> Result<(), ModelError> {
        let rows: BTreeSet<&Id> = changes.iter().map(|c| &c.row).collect();
        let new = rows.iter().filter(|id| !self.held.contains_key(**id));
        if self.held.len() + new.count() > self.limits.pending {
            return Err(ModelError::LimitExceeded {
                limit: "pending_rows",
            });
        }
        for id in rows {
            *self.held.entry(id.clone()).or_default() += 1;
        }
        Ok(())
    }

    /// The server took the edit: writes it into the rows that are there and releases them. Open
    /// requests may bring the old values, so they are given up; gives them.
    pub fn accept(&mut self, changes: &[CellChange]) -> Vec<RequestId> {
        for change in changes {
            let column = self.columns.iter().position(|c| *c == change.column);
            let place = self.places.get(&change.row).copied();
            let size = self.limits.block;
            let row = place.and_then(|at| {
                let block = self.blocks.get_mut(&(at / size))?;
                block.get_mut(at % size)?.as_mut()
            });
            if let Some(value) = row.and_then(|row| row.values.get_mut(column?)) {
                *value = change.after.clone();
            }
        }
        self.release(changes);
        std::mem::take(&mut self.open).into_keys().collect()
    }

    /// The server refused the edit: releases its rows and changes no value.
    pub fn reject(&mut self, changes: &[CellChange]) {
        self.release(changes);
    }

    /// The rows with unanswered edits, for [`DataGrid::pending`](crate::view::grid::DataGrid).
    pub fn pending(&self) -> Vec<Id> {
        self.held.keys().cloned().collect()
    }

    fn release(&mut self, changes: &[CellChange]) {
        let rows: BTreeSet<&Id> = changes.iter().map(|c| &c.row).collect();
        for id in rows {
            if let Some(edits) = self.held.get_mut(id) {
                *edits -= 1;
                if *edits == 0 {
                    self.held.remove(id);
                }
            }
        }
        self.evict();
    }

    /// How many rows can be offered.
    fn bound(&self) -> usize {
        self.total.unwrap_or(usize::MAX).min(self.limits.rows)
    }

    /// How many rows a block has.
    fn extent(&self, number: usize) -> usize {
        let first = number.saturating_mul(self.limits.block);
        self.bound().saturating_sub(first).min(self.limits.block)
    }

    fn complete(&self, number: usize) -> bool {
        let extent = self.extent(number);
        extent == 0
            || self.blocks.get(&number).is_some_and(|rows| {
                rows.len() >= extent && rows.iter().take(extent).all(Option::is_some)
            })
    }

    /// A request for a block, unless one is open or the block is past the end.
    fn ask(&mut self, number: usize) -> Option<BlockRequest> {
        let first = number.saturating_mul(self.limits.block);
        let count = self.extent(number);
        if count == 0 || self.open.values().any(|(open, _)| *open == first) {
            return None;
        }
        self.requests += 1;
        let request_id = RequestId(self.requests);
        self.open.insert(request_id, (first, count));
        Some(BlockRequest {
            request_id,
            first,
            count,
            query: self.query.clone(),
        })
    }

    fn check(
        &self,
        number: usize,
        first: usize,
        count: usize,
        block: &Block,
    ) -> Result<(), BlockError> {
        let length = block.rows.len();
        if length > count {
            return Err(BlockError::TooManyRows);
        }
        if let Some(total) = block.total {
            let expected = total.saturating_sub(first).min(count);
            if length != expected {
                return Err(BlockError::Malformed {
                    row: length.min(expected),
                });
            }
        }
        let width = self.columns.len();
        if let Some(row) = block.rows.iter().position(|r| r.values.len() != width) {
            return Err(BlockError::Malformed { row });
        }
        let mut seen = BTreeSet::new();
        // A block that lost rows before and now takes others away would be asked for without end.
        let lost = self.displaced.contains(&number);
        for row in &block.rows {
            let elsewhere = self.places.get(&row.id);
            let elsewhere = elsewhere.is_some_and(|at| at / self.limits.block != number);
            if !seen.insert(&row.id) || (lost && elsewhere) {
                return Err(BlockError::Duplicate { id: row.id.clone() });
            }
        }
        Ok(())
    }

    /// Puts a checked block in its place. Blocks that hold one of its rows are out of date.
    fn store(&mut self, number: usize, rows: Vec<RemoteRow>) {
        let size = self.limits.block;
        self.drop_block(number);
        let mut outdated = BTreeSet::new();
        for (offset, row) in rows.iter().enumerate() {
            let at = number * size + offset;
            if let Some(old) = self.places.insert(row.id.clone(), at)
                && let Some(block) = self.blocks.get_mut(&(old / size))
                && let Some(slot) = block.get_mut(old % size)
            {
                *slot = None;
                outdated.insert(old / size);
            }
        }
        let held = self.held_blocks();
        for old in outdated {
            self.displaced.insert(old);
            if !held.contains(&old) {
                self.drop_block(old);
            }
        }
        self.failed.remove(&number);
        self.displaced.remove(&number);
        if !rows.is_empty() {
            self.blocks
                .insert(number, rows.into_iter().map(Some).collect());
        }
    }

    fn drop_block(&mut self, number: usize) {
        for row in self.blocks.remove(&number).into_iter().flatten().flatten() {
            // A row that moved has its new place already.
            let size = self.limits.block;
            if self
                .places
                .get(&row.id)
                .is_some_and(|at| at / size == number)
            {
                self.places.remove(&row.id);
            }
        }
    }

    /// Drops what lies past the end of the table; gives the requests for it.
    fn shrink(&mut self) -> Vec<RequestId> {
        let (bound, size) = (self.bound(), self.limits.block);
        let past: Vec<usize> = self.blocks.range(bound / size..).map(|(n, _)| *n).collect();
        for number in past {
            let keep = self.extent(number);
            if keep == 0 {
                self.drop_block(number);
            } else if let Some(rows) = self.blocks.get_mut(&number) {
                let cut = rows.split_off(keep.min(rows.len()));
                for row in cut.into_iter().flatten() {
                    self.places.remove(&row.id);
                }
            }
        }
        self.failed.retain(|number, _| *number * size < bound);
        let gone = self.open.iter().filter(|(_, (first, _))| *first >= bound);
        let gone: Vec<RequestId> = gone.map(|(id, _)| *id).collect();
        for id in &gone {
            self.open.remove(id);
        }
        gone
    }

    /// The blocks that stay: those with an unanswered edit or the open editor.
    fn held_blocks(&self) -> BTreeSet<usize> {
        let editing = self.editing.borrow();
        let rows = self.held.keys().chain(editing.as_ref());
        let places = rows.filter_map(|id| self.places.get(id));
        places.map(|at| at / self.limits.block).collect()
    }

    /// How far a block is from the rows in view.
    fn distance(&self, number: usize) -> usize {
        let size = self.limits.block;
        (number.saturating_mul(size) + size / 2).abs_diff(self.view.get())
    }

    /// Keeps the number of blocks within the limit; blocks with unanswered edits stay.
    fn evict(&mut self) {
        let held = self.held_blocks();
        let mut spare: Vec<usize> = self.blocks.keys().copied().collect();
        spare.retain(|number| !held.contains(number));
        spare.sort_by_key(|number| self.distance(*number));
        for number in spare.into_iter().skip(self.limits.blocks) {
            self.drop_block(number);
        }
    }

    fn note(&mut self, number: usize, reason: FailureReason) {
        self.failed.insert(number, reason);
        while self.failed.len() > MOST_FAILURES {
            let others = self.failed.keys().copied().filter(|n| *n != number);
            let Some(far) = others.max_by_key(|n| self.distance(*n)) else {
                break;
            };
            self.failed.remove(&far);
        }
    }

    fn row(&self, at: usize) -> Option<&RemoteRow> {
        let size = self.limits.block;
        self.blocks.get(&(at / size))?.get(at % size)?.as_ref()
    }
}

impl RowSource for RemoteRows {
    /// The total, at most [`RemoteLimits::rows`]. While it is unknown, one block follows the last
    /// row that was there.
    fn len(&self) -> usize {
        let open_end = || self.end.saturating_add(self.limits.block);
        self.total.unwrap_or_else(open_end).min(self.limits.rows)
    }

    fn id(&self, row: usize) -> &Id {
        self.row(row).map_or(&self.none, |row| &row.id)
    }

    fn value(&self, row: usize, column: &Id) -> CellValue {
        // The row of an open editor is drawn also while it is far away; it does not say what is in
        // view.
        let editing = self.editing.borrow();
        let edited = self
            .row(row)
            .is_some_and(|r| editing.as_ref() == Some(&r.id));
        if !edited {
            self.view.set(row);
        }
        let at = self.columns.iter().position(|c| c == column);
        let value = self.row(row).and_then(|row| row.values.get(at?));
        value.cloned().unwrap_or(CellValue::Missing)
    }

    fn is_loaded(&self, row: usize) -> bool {
        self.row(row).is_some()
    }

    fn loaded_positions(&self) -> Vec<usize> {
        let size = self.limits.block;
        let of = |(number, rows): (&usize, &Vec<Option<RemoteRow>>)| {
            let first = number * size;
            let there = rows.iter().enumerate().filter(|(_, row)| row.is_some());
            there.map(move |(at, _)| first + at).collect::<Vec<_>>()
        };
        self.blocks.iter().flat_map(of).collect()
    }

    fn keep(&self, row: Option<&Id>) {
        self.editing.replace(row.cloned());
    }

    fn is_failed(&self, row: usize) -> bool {
        !self.is_loaded(row) && self.failed.contains_key(&(row / self.limits.block))
    }
}

#[cfg(test)]
mod tests;
