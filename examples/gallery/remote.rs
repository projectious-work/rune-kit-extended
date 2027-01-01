//! The page `data-grid-remote` (`grid-data-providers@v1`): 100,000 made-up orders that the
//! grid reads in blocks and sends changed cells back for.
//!
//! The gallery is also the server: it sorts, filters and stores what is changed, and it can hold its
//! answers back, so that the user delivers or fails them in any order. No clock and no network take part.

use std::collections::BTreeSet;

use rune::{El, ScrollSpec, Tx, col, row, text};
use rune_kit_extended::model::base::{Applied, Id, RequestId};
use rune_kit_extended::model::grid::{
    Block, BlockRequest, Blocked, Capabilities, CellChange, CellValue, ColumnSpec, Direction,
    EditHistory, Filter, FilterSpec, PlanRow, Query, RemoteLimits, RemoteRequests, RemoteRow,
    RemoteRows, RowSource, ViewConfig, plan,
};
use rune_kit_extended::rune_kit::{Button, Checkbox, ControlSize, Kit};
use rune_kit_extended::view::grid::{
    ColumnManager, DataGrid, DataGridEvent, DataGridState, FilterBar, LoadFailures,
};

use super::parts::{Orders, columns};
use super::patterns::button as tool;
use super::{Gallery, layout, phone, space};

/// How many orders the made-up server has.
const ORDERS: u64 = 100_000;
/// The most requests that the page holds back.
const HELD: usize = 12;
/// The height of the list of held requests; it stays, so that the grid does not jump.
const QUEUE: f32 = 56.0;

/// The made-up server: its orders, and their order for the query it served last.
struct Server {
    orders: Orders,
    query: Option<Query>,
    shown: Vec<usize>,
}

impl Server {
    fn new() -> Server {
        Server {
            orders: Orders::with(ORDERS),
            query: None,
            shown: Vec::new(),
        }
    }

    fn answer(&mut self, request: &BlockRequest, columns: &[ColumnSpec]) -> Block {
        if self.query.as_ref() != Some(&request.query) {
            let config = ViewConfig {
                sort: request.query.sort.clone(),
                filters: request.query.filters.clone(),
                condition: request.query.condition.clone(),
                search: request.query.search.clone(),
                ..ViewConfig::default()
            };
            // The columns are those of the grid, so the plan cannot fail.
            let planned = plan(&self.orders, columns, &config).unwrap_or_default();
            let rows = planned.rows.into_iter().filter_map(|row| match row {
                PlanRow::Data { row } => Some(row),
                PlanRow::Group { .. } => None,
            });
            self.shown = rows.collect();
            self.query = Some(request.query.clone());
        }
        let rows = self.shown.iter().skip(request.first).take(request.count);
        let rows = rows.map(|&at| RemoteRow {
            id: self.orders.id(at).clone(),
            values: columns
                .iter()
                .map(|c| self.orders.value(at, &c.id))
                .collect(),
        });
        Block {
            rows: rows.collect(),
            total: Some(self.shown.len()),
        }
    }
}

/// The state of the remote rows.
pub struct Remote {
    rows: RemoteRows,
    grid: DataGridState,
    /// Made when the first answer is needed, so that the gallery starts without it.
    server: Option<Server>,
    holding: bool,
    /// The requests that the server has not answered, the oldest first.
    held: Vec<BlockRequest>,
    /// The changes that the server has not answered, the oldest first.
    edits: Vec<Vec<CellChange>>,
    /// What the server took, for undo.
    history: EditHistory,
    /// Those of them that the grid's rows still wait for.
    open: BTreeSet<RequestId>,
    said: String,
}

impl Remote {
    pub fn new() -> Remote {
        let columns: Vec<ColumnSpec> = columns()
            .into_iter()
            .map(|c| ColumnSpec {
                aggregate: None,
                ..c
            })
            .collect();
        let ids = columns.iter().map(|c| c.id.clone()).collect();
        let rows = RemoteRows::new(ids, Capabilities::ALL, RemoteLimits::default());
        let mut grid = DataGridState::new("remote", columns).provided_with(rows.capabilities());
        // An error stays in the state, which shows it.
        let _ = grid.refresh(&rows);
        Remote {
            rows,
            grid,
            server: None,
            holding: false,
            held: Vec::new(),
            edits: Vec::new(),
            history: EditHistory::default(),
            open: BTreeSet::new(),
            said: "Rows are read as they come into view. Type into a cell to change it.".into(),
        }
    }

    fn reload(&mut self) {
        let _ = self.grid.reload(&self.rows);
    }

    fn cancelled(&mut self, ids: &[RequestId]) {
        for id in ids {
            self.open.remove(id);
        }
    }

    /// Sends the requests to the server, which answers at once unless it holds its answers.
    fn carry_out(&mut self, asked: RemoteRequests) {
        self.cancelled(&asked.cancel);
        let new: Vec<RequestId> = asked.load.iter().map(|r| r.request_id).collect();
        self.open.extend(&new);
        self.held.extend(asked.load);
        if !self.holding {
            new.iter().for_each(|id| self.serve(*id, false));
            if !new.is_empty() {
                self.reload();
            }
        }
        // Outdated requests are only kept to show what becomes of their answers.
        while self.held.len() > HELD {
            let outdated = |r: &BlockRequest| !self.open.contains(&r.request_id);
            let Some(at) = self.held.iter().position(outdated) else {
                return;
            };
            self.held.remove(at);
        }
    }

    /// The server's answer to a held request, which may come long after the question.
    fn serve(&mut self, id: RequestId, fail: bool) {
        let Some(at) = self.held.iter().position(|r| r.request_id == id) else {
            return;
        };
        let request = self.held.remove(at);
        self.open.remove(&id);
        let which = words_of(&request);
        let applied = if fail {
            Ok(self.rows.fail(id, "The server did not answer"))
        } else {
            let server = self.server.get_or_insert_with(Server::new);
            let block = server.answer(&request, self.grid.columns());
            self.rows.answer(id, block).map(|answered| {
                self.cancelled(&answered.cancel);
                answered.applied
            })
        };
        self.said = match applied {
            Ok(Applied::Stale) => format!("Thrown away: {which}, request {} is outdated", id.0),
            Ok(Applied::Accepted) if fail => format!("Failed: {which}"),
            Ok(Applied::Accepted) => format!("Arrived: {which}"),
            Err(error) => format!("Refused: {which}: {error}"),
        };
    }

    fn deliver(&mut self, id: Option<RequestId>, fail: bool) {
        if let Some(id) = id {
            self.serve(id, fail);
            self.reload();
        }
    }

    fn toggle_holding(&mut self) {
        self.holding = !self.holding;
        if !self.holding {
            let waiting: Vec<RequestId> = self.held.iter().map(|r| r.request_id).collect();
            waiting.into_iter().for_each(|id| self.serve(id, false));
            while !self.edits.is_empty() {
                self.decide(true);
            }
            self.reload();
        }
    }

    /// Sends a change to the server. Until it answers, the grid keeps the old values and marks the
    /// rows.
    fn edited(&mut self, changes: Vec<CellChange>) {
        if self.rows.hold(&changes).is_err() {
            self.said = "Too many changes wait for the server".into();
            return;
        }
        self.edits.push(changes);
        if self.holding {
            self.said = "Sent, the server has not answered yet".into();
        } else {
            self.decide(true);
        }
    }

    /// Stores what the server took and shows it. Requests on their way may bring the old values, so
    /// the grid asks for those rows again.
    fn store(&mut self, changes: &[CellChange]) {
        let server = self.server.get_or_insert_with(Server::new);
        changes.iter().for_each(|c| server.orders.apply(c));
        let cancelled = self.rows.accept(changes);
        self.cancelled(&cancelled);
        self.reload();
    }

    /// The server's answer to the oldest change.
    fn decide(&mut self, take: bool) {
        if self.edits.is_empty() {
            return;
        }
        let changes = self.edits.remove(0);
        let count = changes.len();
        if take {
            self.store(&changes);
            self.history.accepted(changes);
            self.said = format!("The server stored it, cells changed: {count}");
        } else {
            self.rows.reject(&changes);
            self.reload();
            self.said = format!("The server refused it, cells kept: {count}");
        }
    }

    /// Takes a change back or makes it again.
    fn step(&mut self, direction: Direction) {
        let orders = &self.server.get_or_insert_with(Server::new).orders;
        let (proposal, done) = match direction {
            Direction::Undo => (self.history.undo(orders), "Undone"),
            Direction::Redo => (self.history.redo(orders), "Redone"),
        };
        self.said = match proposal {
            Ok(proposal) => {
                if self.history.accept(&proposal) == Applied::Accepted {
                    self.store(&proposal.changes);
                }
                format!("{done}, cells changed: {}", proposal.changes.len())
            }
            Err(Blocked::Empty) => "No change left in this direction".into(),
            Err(Blocked::Changed(cells)) => {
                format!("Not possible, cells changed since: {}", cells.len())
            }
        };
    }

    /// Whether the server may hold other orders than at the start.
    fn touched(&self) -> bool {
        self.history.undo_len() + self.history.redo_len() + self.edits.len() > 0
    }

    /// Brings back the orders of the start.
    fn reset(&mut self) {
        while !self.edits.is_empty() {
            self.decide(false);
        }
        self.history.clear();
        self.server = None;
        let cancelled = self.rows.reset();
        self.cancelled(&cancelled);
        self.reload();
        self.said = "The orders are as at the start".into();
    }

    /// Takes over a new arrangement; a new query drops what is loaded.
    fn arranged(&mut self, config: &ViewConfig) {
        let cancelled = self.rows.arrange(config);
        self.cancelled(&cancelled);
        self.reload();
    }

    fn toggle_paid(&mut self) {
        let mut config = self.grid.config().clone();
        let paid = Id::new("paid");
        if only_paid(&config) {
            config.filters.retain(|f| f.column != paid);
        } else {
            config.filters.push(FilterSpec {
                column: paid,
                filter: Filter::Is(vec![CellValue::Boolean(true)]),
            });
        }
        if self.grid.set_config(config.clone()).is_ok() {
            self.arranged(&config);
        }
    }

    fn event(&mut self, event: DataGridEvent) {
        match event {
            DataGridEvent::RowsNeeded { first, count, .. } => {
                let asked = self.rows.need(first, count);
                self.carry_out(asked);
            }
            DataGridEvent::ConfigChanged(config) => self.arranged(&config),
            DataGridEvent::SelectionChanged(rows) => {
                self.said = format!("Selected rows: {}", rows.len());
            }
            DataGridEvent::Edited(changes) => self.edited(changes),
            DataGridEvent::Undo => self.step(Direction::Undo),
            DataGridEvent::Redo => self.step(Direction::Redo),
            _ => {}
        }
    }
}

fn only_paid(config: &ViewConfig) -> bool {
    config.filters.iter().any(|f| f.column.as_str() == "paid")
}

fn words_of(request: &BlockRequest) -> String {
    let last = request.first + request.count;
    format!("rows {} to {last}", request.first + 1)
}

fn page_of(g: &Gallery) -> &Remote {
    g.parts.remote()
}

fn page_mut(g: &mut Gallery) -> &mut Remote {
    g.parts.remote_mut()
}

fn grid(g: &Gallery) -> &DataGridState {
    &page_of(g).grid
}

fn grid_mut(g: &mut Gallery) -> &mut DataGridState {
    &mut page_mut(g).grid
}

fn rows(g: &Gallery) -> &RemoteRows {
    &page_of(g).rows
}

fn words(k: &Kit, key: impl Into<String>, line: impl Into<String>) -> El {
    text(line.into())
        .key(key.into())
        .font(k.ty.small)
        .color(k.c.text_muted)
        .single_line()
        .selectable(true)
        .selection_color(k.selection())
}

/// The buttons that play the server, and the requests that wait for it.
fn queue(k: &Kit, page: &Remote) -> El {
    let button = |label: &str, key: &str, id: Option<RequestId>, fail: bool| {
        let button = Button::new(label)
            .control_size(ControlSize::Small)
            .press_on_return(true);
        let button = match id {
            Some(_) => {
                button.on_press(move |g: &mut Gallery, _: &mut Tx| page_mut(g).deliver(id, fail))
            }
            None => button.disabled(true),
        };
        button.build(k).key(format!("remote/{key}"))
    };
    let oldest = page.held.first().map(|r| r.request_id);
    let newest = page.held.last().map(|r| r.request_id);
    let waited = page.held.iter().map(|r| r.request_id);
    let failing = waited.filter(|id| page.open.contains(id)).min();
    let answer = |label: &str, key: &str, take: bool| {
        Button::new(label)
            .control_size(ControlSize::Small)
            .press_on_return(true)
            .on_press(move |g: &mut Gallery, _: &mut Tx| page_mut(g).decide(take))
            .build(k)
            .key(format!("remote/{key}"))
    };
    let answers = [
        answer("Store the change", "store", true),
        answer("Refuse the change", "refuse", false),
    ];
    let buttons = row()
        .flex_wrap()
        .gap(space::of(k).related)
        .items_center()
        .children([
            button("Deliver oldest", "oldest", oldest, false),
            button("Deliver newest", "newest", newest, false),
            button("Fail one", "fail", failing, true),
        ])
        .children(answers.into_iter().filter(|_| !page.edits.is_empty()));
    let cards: Vec<El> = page
        .held
        .iter()
        .map(|r| {
            let outdated = if page.open.contains(&r.request_id) {
                ""
            } else {
                " (outdated)"
            };
            let id = r.request_id.0;
            let line = format!("{id}: {}{outdated}", words_of(r));
            words(k, format!("remote/held/{id}"), line)
        })
        .collect();
    let list = if cards.is_empty() {
        row()
            .key("remote/held/empty")
            .child(words(k, "remote/held/none", "No request is open"))
    } else {
        row()
            .key("remote/held/cards")
            .flex_wrap()
            .gap(space::of(k).group)
            .children(cards)
    };
    col().gap(space::of(k).related).children([
        buttons,
        col()
            .key("remote/queue")
            .role("group")
            .label("Open requests")
            .h(QUEUE)
            .self_stretch()
            .justify_center()
            .scroll(ScrollSpec::default())
            .child(list),
    ])
}

fn reported(g: &mut Gallery, event: DataGridEvent, _: &mut Tx) {
    page_mut(g).event(event);
}

/// The grid, which the page draws and the root pastes into.
fn table() -> DataGrid<Gallery, RemoteRows> {
    DataGrid::new("Remote orders", grid, grid_mut, rows).on_event(reported)
}

/// Hands a paste of the window to the grid of the page.
pub fn paste(state: &mut Gallery, text: &str, tx: &mut Tx) {
    table().take_paste(state, text, tx);
}

/// The page `data-grid-remote`.
pub fn page(state: &Gallery, k: &Kit) -> El {
    let page = page_of(state);
    let mut controls = vec![
        Checkbox::new(page.holding)
            .label("Hold answers back")
            .on_toggle(|g: &mut Gallery| page_mut(g).toggle_holding())
            .build(k)
            .key("remote/hold"),
        Checkbox::new(only_paid(page.grid.config()))
            .label("Only paid")
            .on_toggle(|g: &mut Gallery| page_mut(g).toggle_paid())
            .build(k)
            .key("remote/paid"),
    ];
    if page.history.undo_len() > 0 {
        controls.push(tool(k, "remote/undo", "Undo last change", |g| {
            page_mut(g).step(Direction::Undo);
        }));
    }
    if page.touched() {
        controls.push(tool(k, "remote/reset", "Reset", |g| {
            page_mut(g).reset();
        }));
    }
    let said = layout::status(k, "remote/said", &page.said);
    let report = reported;
    let table = table()
        .cards(phone::compact(k).on)
        .pending(page.rows.pending())
        .build(state, k);
    let failures = LoadFailures::new("remote", page.rows.failures())
        .on_retry(|g: &mut Gallery, first, _| {
            let page = page_mut(g);
            let asked = page.rows.retry(first);
            page.carry_out(asked);
            page.reload();
        })
        .build(k);
    let filters = FilterBar::new(grid, grid_mut, rows)
        .on_event(report)
        .build(state, k);
    let manager = ColumnManager::new(grid, grid_mut, rows)
        .on_event(report)
        .build(state, k);
    let main = col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .child(layout::card(k, table))
        .children(failures);
    // The words stand in the line of the choices, not below the requests that wait.
    let (beside, below) = if phone::compact(k).on {
        (None, Some(said))
    } else {
        (Some(said), None)
    };
    let controls = col()
        .w_full()
        .gap(space::of(k).group)
        .child(layout::controls(k, controls).children(beside))
        .children(page.holding.then(|| queue(k, page)));
    let side = super::parts::side(k, [filters, manager]);
    layout::work(k, Some(controls), main, Some(side)).children(below)
}
