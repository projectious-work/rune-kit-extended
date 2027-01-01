//! The page `workbench` (`linked-workbench@v1`): a grid of made-up customers with a chart and a note
//! that follow the selected one.
//!
//! The gallery is also the server: it can hold its answers back, and the user delivers or fails
//! them in any order. No clock and no network take part.

use rune::{El, ScrollSpec, Tx, col, row, text};
use rune_kit_extended::model::base::{Applied, Id, LinkContext, Loadable, ModelError, RequestId};
use rune_kit_extended::model::chart::{AxisKind, AxisSpec, ChartSpec, Mark, Reference, Series};
use rune_kit_extended::model::grid::{
    Aggregate, Blocked, CellChange, CellValue, ColumnSpec, Direction, EditHistory, Editor, PlanRow,
    RowSource,
};
use rune_kit_extended::model::plot::{Along, Sample};
use rune_kit_extended::rune_kit::{Button, Checkbox, ControlSize, Kit};
use rune_kit_extended::view::charts::{ChartState, ChartView};
use rune_kit_extended::view::document::{DocumentLimits, DocumentState, DocumentView};
use rune_kit_extended::view::grid::{
    ColumnManager, DataGrid, DataGridEvent, DataGridState, FilterBar,
};
use rune_kit_extended::view::patterns::StatePanel;
use rune_kit_extended::view::workbench::{
    Dashboard, DashboardLayout, DashboardNode, DashboardState, PanelAxis,
};

use super::{Gallery, export, layout, phone, space};

/// How many customers the grid holds.
const RECORDS: u64 = 200;
/// The most requests that the page holds back.
const HELD: usize = 12;
/// Below this width of the window, the tools take the place of the grid instead of standing
/// beside it.
const NARROW: f32 = 1000.0;
/// The width of the tools of the grid.
const TOOLS: f32 = 250.0;
/// The height of the list of held requests; it stays, so that the panels do not jump.
const QUEUE: f32 = 56.0;
const COLUMNS: [&str; 6] = ["number", "name", "city", "status", "orders", "target"];
const PANELS: [(&str, &str); 3] = [
    ("records", "Records"),
    ("history", "Order history"),
    ("note", "Note"),
];
const FIRST: [&str; 20] = [
    "Alder", "Birch", "Cedar", "Dune", "Elm", "Fjord", "Grove", "Harbor", "Iris", "Juniper",
    "Kestrel", "Linden", "Meadow", "Nimbus", "Orchard", "Pine", "Quartz", "River", "Summit",
    "Thistle",
];
const SECOND: [&str; 10] = [
    "Foods",
    "Logistics",
    "Optics",
    "Tools",
    "Textiles",
    "Labs",
    "Media",
    "Energy",
    "Press",
    "Works",
];
const CITIES: [&str; 6] = ["Aachen", "Berlin", "Bonn", "Hamburg", "Köln", "Ulm"];
const STATES: [&str; 3] = ["Active", "New", "Paused"];
/// The months before the current one, which is December.
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// A number that looks random and is the same on every platform.
fn mixed(n: u64) -> u64 {
    n.wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 24
}

fn pick<'a>(list: &[&'a str], n: u64) -> &'a str {
    list[usize::try_from(n).unwrap_or(0) % list.len()]
}

/// The rows of the host. The grid never changes them.
pub struct Records(Vec<(Id, [CellValue; 6])>);

impl Records {
    fn new() -> Records {
        let words = |word: &str| CellValue::Text(word.into());
        let number = |n: u64| CellValue::Integer(i64::try_from(n).unwrap_or(0));
        let row = |i: u64| {
            let id = format!("C-{:03}", i + 1);
            // Every pair of words occurs once, so names are unique.
            let at = usize::try_from(i).unwrap_or(0);
            let name = format!("{} {}", FIRST[at % 20], SECOND[(at / 20) % 10]);
            let cells = [
                words(&id),
                words(&name),
                words(pick(&CITIES, mixed(i) / 3)),
                words(pick(&STATES, mixed(i) / 17)),
                number(20 + mixed(i) % 100),
                number(60 + (mixed(i) / 7) % 8 * 10),
            ];
            (Id::new(id), cells)
        };
        Records((0..RECORDS).map(row).collect())
    }

    /// The value of a record, by its identity.
    pub fn get(&self, record: &Id, column: &str) -> CellValue {
        let at = COLUMNS.iter().position(|c| *c == column);
        let row = self.0.iter().find(|(id, _)| id == record);
        match (row, at) {
            (Some((_, cells)), Some(at)) => cells[at].clone(),
            _ => CellValue::Missing,
        }
    }

    fn apply(&mut self, change: &CellChange) {
        let at = COLUMNS.iter().position(|c| *c == change.column.as_str());
        let row = self.0.iter_mut().find(|(id, _)| *id == change.row);
        if let (Some(at), Some((_, cells))) = (at, row) {
            cells[at] = change.after.clone();
        }
    }
}

impl RowSource for Records {
    fn len(&self) -> usize {
        self.0.len()
    }

    fn id(&self, row: usize) -> &Id {
        &self.0[row].0
    }

    fn value(&self, row: usize, column: &Id) -> CellValue {
        let at = COLUMNS.iter().position(|c| *c == column.as_str());
        at.map_or(CellValue::Missing, |at| self.0[row].1[at].clone())
    }
}

/// The part of a record that a request asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    /// The orders of the months before this one.
    History,
    /// The Markdown note.
    Note,
}

impl Part {
    fn words(self) -> &'static str {
        match self {
            Part::History => "history",
            Part::Note => "note",
        }
    }
}

/// One part of the linked record: what it waits for and what it shows (`RKA-021`).
pub struct Slot<T> {
    open: Option<RequestId>,
    data: Loadable<T>,
}

impl<T> Default for Slot<T> {
    fn default() -> Slot<T> {
        Slot {
            open: None,
            data: Loadable::Empty,
        }
    }
}

impl<T> Slot<T> {
    /// Waits for the answer to `request`. What was there before is gone, so that it cannot appear
    /// under the name of another record.
    pub fn ask(&mut self, request: RequestId) {
        self.open = Some(request);
        self.data = Loadable::Loading;
    }

    /// Takes the answer if it is the one that is waited for; `data` is not called otherwise.
    pub fn answer(
        &mut self,
        request: RequestId,
        data: impl FnOnce() -> Result<T, String>,
    ) -> Applied {
        if self.open != Some(request) {
            return Applied::Stale;
        }
        self.open = None;
        self.data = match data() {
            Ok(data) => Loadable::Ready(data),
            Err(reason) => Loadable::Failed(reason),
        };
        Applied::Accepted
    }

    /// Waits for nothing and shows nothing.
    pub fn clear(&mut self) {
        *self = Slot::default();
    }

    /// The request that is waited for.
    pub fn open(&self) -> Option<RequestId> {
        self.open
    }

    /// What the part has.
    pub fn data(&self) -> &Loadable<T> {
        &self.data
    }
}

/// A request that the host has not answered yet.
struct Request {
    id: RequestId,
    part: Part,
    record: Id,
}

/// The orders of the eleven months before December.
fn history_of(record: &Id) -> Vec<u64> {
    let seed = record
        .as_str()
        .bytes()
        .fold(0, |n, b| n * 31 + u64::from(b));
    (0..11)
        .map(|month| 30 + mixed(seed * 13 + month) % 90)
        .collect()
}

/// The note of a record. It names the record by its number, which no edit changes.
fn note_of(record: &Id) -> String {
    let seed = record
        .as_str()
        .bytes()
        .fold(0, |n, b| n * 31 + u64::from(b));
    let person = pick(
        &["Ada Park", "Ben Ortiz", "Chi Nwosu", "Dana Roth"],
        mixed(seed) / 5,
    );
    let topic = pick(
        &[
            "delivery times",
            "the price list",
            "a second address",
            "returns",
        ],
        mixed(seed) / 11,
    );
    format!(
        "## Note on {record}\n\nContact: **{person}**.\n\n- Asked about {topic}.\n\
         - Wants a call before the next order.\n\n> Made-up text for this example.\n"
    )
}

fn note_document(record: &Id) -> Result<DocumentState, String> {
    // A key for each record, so that a note starts at its top.
    let mut document = DocumentState::new(format!("workbench-note-{record}"));
    let limits = DocumentLimits::default();
    let set = document.set_source(note_of(record), &limits);
    set.map(|()| document).map_err(|error| error.to_string())
}

fn chart_spec(name: &str, history: &[u64], orders: &CellValue, target: &CellValue) -> ChartSpec {
    let value = |cell: &CellValue| match cell {
        CellValue::Integer(n) => Some(*n as f64),
        _ => None,
    };
    let samples: Vec<Sample> = (0..)
        .zip(
            history
                .iter()
                .map(|&n| Some(n as f64))
                .chain([value(orders)]),
        )
        .map(|(month, y)| Sample {
            x: f64::from(month),
            y,
        })
        .collect();
    let months: Vec<String> = MONTHS.map(String::from).into();
    let spec = ChartSpec::new(
        format!("Orders per month of {name}"),
        AxisSpec::new("Month of 2026", AxisKind::Categories(months.into())),
        AxisSpec::new("Orders", AxisKind::Linear),
    )
    .series(Series::new(
        Id::new("orders"),
        "Orders",
        Mark::Bars,
        samples,
    ));
    match value(target) {
        Some(at) => spec.reference(Reference {
            id: Id::new("target"),
            label: "Target".into(),
            along: Along::Y,
            from: at,
            to: at,
        }),
        None => spec,
    }
}

fn refused<T>() -> Result<T, String> {
    Err("The server did not answer".to_owned())
}

/// What the chart was drawn from: name, history, orders and target.
type Drawn = (String, Vec<u64>, CellValue, CellValue);

/// The state of the page.
pub struct Workbench {
    records: Records,
    grid: DataGridState,
    edits: EditHistory,
    /// Holds the one record that chart and note follow.
    link: LinkContext,
    history: Slot<Vec<u64>>,
    note: Slot<DocumentState>,
    chart: ChartState,
    /// The data of the chart, because a `ChartSpec` cannot be compared.
    drawn: Option<Drawn>,
    board: DashboardState,
    holding: bool,
    held: Vec<Request>,
    requests: u64,
    /// Whether the value lists and the column manager are shown.
    tools: bool,
    said: String,
}

fn columns() -> Vec<ColumnSpec> {
    let column = |at: usize, title: &str, width: f32, editor, aggregate| ColumnSpec {
        id: Id::new(COLUMNS[at]),
        title: title.into(),
        width,
        editor,
        aggregate,
    };
    let (words, number) = (Some(Editor::Text), Some(Editor::Integer));
    vec![
        column(0, "Number", 80.0, None, None),
        column(1, "Name", 136.0, words, None),
        column(2, "City", 92.0, words, None),
        column(3, "Status", 76.0, words, None),
        column(4, "Orders", 76.0, number, Some(Aggregate::Sum)),
        column(5, "Target", 76.0, number, None),
    ]
}

/// The grid above, the chart and the note side by side below.
fn layout() -> DashboardLayout {
    let panel = |at: usize| Box::new(DashboardNode::Panel(Id::new(PANELS[at].0)));
    let mut layout = DashboardLayout::columns([]);
    layout.root = Some(DashboardNode::Split {
        axis: PanelAxis::Vertical,
        ratio: 0.55,
        first: panel(0),
        second: Box::new(DashboardNode::Split {
            axis: PanelAxis::Horizontal,
            ratio: 0.58,
            first: panel(1),
            second: panel(2),
        }),
    });
    layout
}

impl Workbench {
    /// The page as it starts. Its data are fixed; an error would be one of this file, which the
    /// tests of the page would show.
    pub fn new() -> Option<Workbench> {
        let panels = PANELS.map(|(id, _)| Id::new(id));
        let records = Records::new();
        let mut grid = DataGridState::new("workbench-grid", columns());
        grid.refresh(&records).ok()?;
        // Never shown: a chart state needs data, and the panel shows it only with a history.
        let blank = chart_spec("", &[0; 11], &CellValue::Integer(0), &CellValue::Missing);
        Some(Workbench {
            records,
            grid,
            edits: EditHistory::default(),
            link: LinkContext::default(),
            history: Slot::default(),
            note: Slot::default(),
            chart: ChartState::new("workbench-chart", blank).ok()?,
            drawn: None,
            board: DashboardState::new("workbench-board", panels, layout()).ok()?,
            holding: false,
            held: Vec::new(),
            requests: 0,
            tools: false,
            said: "Select a record to see its history and note".into(),
        })
    }

    /// The record that chart and note follow.
    pub fn linked(&self) -> Option<&Id> {
        self.link.selection().first()
    }

    /// The chart of the history; it shows the linked record's only while the history is there.
    #[allow(dead_code)] // Used by the tests.
    pub fn chart(&self) -> &ChartState {
        &self.chart
    }

    /// Takes over what the grid says is selected: the row of the cursor, or else the first one.
    fn follow(&mut self, rows: &[Id]) {
        let cursor = self.grid.cursor().map(|(row, _)| row);
        let record = cursor.filter(|row| rows.contains(row));
        let record = record.or_else(|| rows.first().cloned());
        // The same record again changes nothing and asks for nothing.
        if self.link.select(Id::new("grid"), record).is_none() {
            return;
        }
        if self.linked().is_some() {
            self.ask(Part::History);
            self.ask(Part::Note);
        } else {
            self.history.clear();
            self.note.clear();
        }
    }

    /// Asks for a part of the linked record.
    fn ask(&mut self, part: Part) {
        let Some(record) = self.linked().cloned() else {
            return;
        };
        self.requests += 1;
        let id = RequestId(self.requests);
        match part {
            Part::History => self.history.ask(id),
            Part::Note => self.note.ask(id),
        }
        self.held.push(Request { id, part, record });
        if self.holding {
            self.trim();
        } else {
            self.answer(id, false);
        }
    }

    /// Drops the oldest requests that nothing waits for, above the most that are held.
    fn trim(&mut self) {
        while self.held.len() > HELD {
            let open = [self.history.open(), self.note.open()];
            let Some(at) = self.held.iter().position(|r| !open.contains(&Some(r.id))) else {
                return;
            };
            self.held.remove(at);
        }
    }

    /// The server's answer to a held request, which may come long after the question.
    fn answer(&mut self, id: RequestId, fail: bool) {
        let Some(at) = self.held.iter().position(|r| r.id == id) else {
            return;
        };
        let Request { part, record, .. } = self.held.remove(at);
        let applied = match part {
            Part::History => self.history.answer(id, || {
                if fail {
                    refused()
                } else {
                    Ok(history_of(&record))
                }
            }),
            Part::Note => self.note.answer(id, || {
                if fail {
                    refused()
                } else {
                    note_document(&record)
                }
            }),
        };
        let part_words = part.words();
        self.said = match applied {
            Applied::Stale => format!(
                "Thrown away: {part_words} of {record}, request {} is outdated",
                id.0
            ),
            Applied::Accepted if fail => format!("Failed: {part_words} of {record}"),
            Applied::Accepted => format!("Arrived: {part_words} of {record}"),
        };
        if part == Part::History && applied == Applied::Accepted {
            self.draw_chart();
        }
    }

    /// A command of the gallery's palette.
    pub fn command(&mut self, id: &str) {
        match id {
            "hold" => self.toggle_holding(),
            "tools" => self.tools = !self.tools,
            _ => {}
        }
    }

    fn toggle_holding(&mut self) {
        self.holding = !self.holding;
        if !self.holding {
            let waiting: Vec<RequestId> = self.held.iter().map(|r| r.id).collect();
            waiting.into_iter().for_each(|id| self.answer(id, false));
        }
    }

    fn name(&self, record: &Id) -> String {
        self.records.get(record, "name").to_string()
    }

    /// Draws the history that is there with the values that the record has now.
    fn draw_chart(&mut self) {
        let (Some(record), Loadable::Ready(history)) = (self.linked(), self.history.data()) else {
            return;
        };
        let from = (
            self.name(record),
            history.clone(),
            self.records.get(record, "orders"),
            self.records.get(record, "target"),
        );
        // The same data again would take the user's zoom away.
        if self.drawn.as_ref() == Some(&from) {
            return;
        }
        let spec = chart_spec(&from.0, &from.1, &from.2, &from.3);
        // The data are made here and fit; a refused chart would keep the one before.
        if self.chart.set_spec(spec).is_ok() {
            self.chart.plot_mut().set_selection(None);
            self.chart.reset_viewport();
            self.drawn = Some(from);
        }
    }

    fn accept(&mut self, changes: &[CellChange]) -> Result<(), ModelError> {
        changes.iter().for_each(|change| self.records.apply(change));
        self.grid.refresh(&self.records)?;
        self.draw_chart();
        Ok(())
    }

    fn grid_event(&mut self, event: &DataGridEvent) {
        match event {
            DataGridEvent::SelectionChanged(rows) => self.follow(rows),
            DataGridEvent::Edited(changes) => {
                // An error stays in the grid, which shows it.
                let _ = self.accept(changes);
                self.edits.accepted(changes.clone());
                self.said = format!("Saved, cells changed: {}", changes.len());
            }
            DataGridEvent::Undo => self.step(Direction::Undo),
            DataGridEvent::Redo => self.step(Direction::Redo),
            DataGridEvent::ConfigChanged(_) => {
                self.said = format!("Records shown: {}", self.grid.plan().count);
            }
            // The exports, folds and requests of a provider, and what a later version adds.
            _ => {}
        }
    }

    fn step(&mut self, direction: Direction) {
        let proposal = match direction {
            Direction::Undo => self.edits.undo(&self.records),
            Direction::Redo => self.edits.redo(&self.records),
        };
        self.said = match proposal {
            Ok(proposal) => {
                if self.edits.accept(&proposal) == Applied::Accepted {
                    let _ = self.accept(&proposal.changes);
                }
                format!("Changed back, cells: {}", proposal.changes.len())
            }
            Err(Blocked::Empty) => "No edit left in this direction".into(),
            Err(Blocked::Changed(_)) => "Not possible, the cells changed since".into(),
        };
    }

    /// Whether a filter or the search hides the record.
    fn hidden(&self, record: &Id) -> bool {
        !self
            .grid
            .plan()
            .rows
            .iter()
            .any(|row| matches!(row, PlanRow::Data { row } if self.records.id(*row) == record))
    }
}

// The page is only built while the state is there.
fn page_of(g: &Gallery) -> &Workbench {
    g.workbench.as_ref().unwrap_or_else(|| unreachable!())
}

fn page_mut(g: &mut Gallery) -> &mut Workbench {
    g.workbench.as_mut().unwrap_or_else(|| unreachable!())
}

fn grid(g: &Gallery) -> &DataGridState {
    &page_of(g).grid
}

fn grid_mut(g: &mut Gallery) -> &mut DataGridState {
    &mut page_mut(g).grid
}

/// The grid of the page, which the page draws and the root pastes into.
fn customers() -> DataGrid<Gallery, Records> {
    DataGrid::new("Customers", grid, grid_mut, records)
        .on_event(|g: &mut Gallery, event, _| page_mut(g).grid_event(&event))
}

/// Hands a paste of the window to the grid of the page.
pub fn paste(state: &mut Gallery, text: &str, tx: &mut Tx) {
    if state.workbench.is_some() {
        customers().take_paste(state, text, tx);
    }
}

fn records(g: &Gallery) -> &Records {
    &page_of(g).records
}

fn chart(g: &Gallery) -> &ChartState {
    &page_of(g).chart
}

fn chart_mut(g: &mut Gallery) -> &mut ChartState {
    &mut page_mut(g).chart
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

/// Moves the focus where the next answer is given, because the pressed button is gone.
fn focus_queue(g: &mut Gallery, tx: &mut Tx) {
    let next = page_of(g).held.last();
    let key = next.map_or_else(
        || "workbench/hold".to_owned(),
        |r| format!("workbench/deliver/{}", r.id.0),
    );
    tx.focus_when_shown(key, tx.by_keys());
}

/// A held request with its two buttons.
fn held(k: &Kit, page: &Workbench, request: &Request) -> El {
    let id = request.id;
    let open = [page.history.open(), page.note.open()].contains(&Some(id));
    let outdated = if open { "" } else { " (outdated)" };
    let part = request.part.words();
    let line = format!("{}: {part} {}{outdated}", id.0, request.record);
    let button = |label: &str, fail: bool| {
        let key = label.to_lowercase();
        Button::new(label)
            .control_size(ControlSize::Small)
            .press_on_return(true)
            .on_press(move |g: &mut Gallery, tx: &mut Tx| {
                page_mut(g).answer(id, fail);
                focus_queue(g, tx);
            })
            .build(k)
            .key(format!("workbench/{key}/{}", id.0))
            .label(format!("{label} request {}", id.0))
    };
    row()
        .key(format!("workbench/card/{}", id.0))
        .gap(space::of(k).related)
        .items_center()
        .children([
            words(k, format!("workbench/held/{}", id.0), line),
            button("Deliver", false),
            button("Fail", true),
        ])
}

fn controls(k: &Kit, page: &Workbench) -> El {
    let switches = [
        Checkbox::new(page.holding)
            .label("Hold answers back")
            .on_toggle(|g: &mut Gallery| page_mut(g).toggle_holding())
            .build(k)
            .key("workbench/hold"),
        Checkbox::new(page.tools)
            .label("Filters and columns")
            .on_toggle(|g: &mut Gallery| page_mut(g).tools = !page_of(g).tools)
            .build(k)
            .key("workbench/tools"),
        layout::status(k, "workbench/said", &page.said),
    ];
    let mut all = col()
        .w_full()
        .gap(space::of(k).related)
        .child(layout::controls(k, switches));
    if page.holding {
        // The newest first, so that it is in view.
        let cards: Vec<El> = page.held.iter().rev().map(|r| held(k, page, r)).collect();
        let queue = if cards.is_empty() {
            row().key("workbench/held/empty").child(words(
                k,
                "workbench/held/none",
                "No request is held",
            ))
        } else {
            row()
                .key("workbench/held/cards")
                .flex_wrap()
                .gap(space::of(k).group)
                .children(cards)
        };
        all = all.child(
            col()
                .key("workbench/queue")
                .role("group")
                .label("Held requests")
                .h(QUEUE)
                .self_stretch()
                .justify_center()
                .scroll(ScrollSpec::default())
                .child(queue),
        );
    }
    all
}

/// The filter bar, with the list of the values of the status where there is room.
fn filters(state: &Gallery, k: &Kit, lists: bool) -> El {
    let bar = FilterBar::new(grid, grid_mut, records)
        .on_event(|g: &mut Gallery, event, _| page_mut(g).grid_event(&event));
    let columns = lists.then(|| Id::new("status"));
    bar.values_of(columns).build(state, k)
}

fn column_manager(state: &Gallery, k: &Kit) -> El {
    ColumnManager::new(grid, grid_mut, records)
        .on_event(|g: &mut Gallery, event, _| page_mut(g).grid_event(&event))
        .build(state, k)
}

fn records_panel(state: &Gallery, k: &Kit, tools: bool, wide: bool) -> El {
    let side = || {
        col()
            .key("workbench/side")
            .min_h(0.0)
            .padding(space::of(k).panel)
            .gap(space::of(k).group)
            .scroll(ScrollSpec::default())
    };
    // In a narrow window there is no room for both.
    if tools && !wide {
        let both = [filters(state, k, true), column_manager(state, k)];
        return side().w_full().h_full().children(both);
    }
    let table = customers().cards(phone::compact(k).on).build(state, k);
    let main = col()
        .grow(1.0)
        .min_w(0.0)
        .shrink()
        .min_h(0.0)
        .self_stretch()
        .gap(space::of(k).related)
        .child(
            col()
                .px(space::of(k).control)
                .child(filters(state, k, tools)),
        )
        .child(table);
    let all = row()
        .w_full()
        .h_full()
        .items_stretch()
        .gap(space::of(k).related)
        .child(main);
    if tools {
        all.child(side().w(TOOLS).child(column_manager(state, k)))
    } else {
        all
    }
}

/// The name of the record that a panel is about and whether the grid still shows it, with the
/// retry of a failed part. The retry stands here, so that no low panel can cut it off.
fn caption(k: &Kit, page: &Workbench, record: &Id, part: Part) -> El {
    let hidden = if page.hidden(record) {
        " · hidden by the filter, still selected"
    } else {
        ""
    };
    let line = format!("{} · {record}{hidden}", page.name(record));
    let line = words(k, format!("workbench/{}/of", part.words()), line)
        .color(k.c.text_base)
        .grow(1.0)
        .min_w(0.0);
    let failed = match part {
        Part::History => matches!(page.history.data(), Loadable::Failed(_)),
        Part::Note => matches!(page.note.data(), Loadable::Failed(_)),
    };
    let retry = failed.then(|| {
        Button::new("Retry")
            .control_size(ControlSize::Small)
            .press_on_return(true)
            .on_press(move |g: &mut Gallery, tx: &mut Tx| {
                page_mut(g).ask(part);
                // The button is gone now.
                tx.focus("workbench-grid", tx.by_keys());
            })
            .build(k)
            .key(format!("workbench/{}/retry", part.words()))
            .label(format!("Retry the {}", part.words()))
    });
    row()
        .key(format!("workbench/{}/caption", part.words()))
        .px(space::of(k).related)
        .gap(space::of(k).related)
        .items_center()
        .child(line)
        .children(retry)
}

/// The preset of a failed part.
fn failed(k: &Kit, part: Part, reason: &str) -> El {
    StatePanel::failed(format!("workbench/{}/failed", part.words()))
        .detail(reason)
        .build(k)
}

fn loading(k: &Kit, part: Part, record: &Id) -> El {
    StatePanel::loading(format!("workbench/{}/loading", part.words()))
        .detail(format!("Waiting for the {} of {record}", part.words()))
        .build(k)
}

/// A panel about the linked record; `body` gives what stands below its name.
fn linked_panel(k: &Kit, page: &Workbench, part: Part, body: impl FnOnce(&Id) -> El) -> El {
    let Some(record) = page.linked() else {
        return StatePanel::empty(format!("workbench/{}/empty", part.words()))
            .title("No record selected")
            .build(k)
            .w_full()
            .h_full();
    };
    let body = body(record);
    col()
        .w_full()
        .h_full()
        .gap(space::of(k).related)
        .child(caption(k, page, record, part))
        .child(col().grow(1.0).min_h(0.0).self_stretch().child(body))
}

/// A preset that scrolls when its panel is too low for it.
fn scrolled(key: &str, preset: El) -> El {
    col()
        .key(key.to_owned())
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .scroll(ScrollSpec::default())
        .child(preset)
}

fn history_panel(state: &Gallery, k: &Kit) -> El {
    let page = page_of(state);
    linked_panel(k, page, Part::History, |record| match page.history.data() {
        Loadable::Ready(_) => {
            let view = ChartView::new(chart, chart_mut).title(false);
            export::on(state, k, "workbench-chart", chart, view.build(state, k))
        }
        Loadable::Failed(reason) => {
            scrolled("workbench/history/state", failed(k, Part::History, reason))
        }
        Loadable::Loading | Loadable::Empty => {
            scrolled("workbench/history/state", loading(k, Part::History, record))
        }
    })
}

fn note_panel(state: &Gallery, k: &Kit) -> El {
    let page = page_of(state);
    linked_panel(k, page, Part::Note, |record| match page.note.data() {
        Loadable::Ready(note) => DocumentView::<Gallery>::new().build(note, k),
        Loadable::Failed(reason) => scrolled("workbench/note/state", failed(k, Part::Note, reason)),
        Loadable::Loading | Loadable::Empty => {
            scrolled("workbench/note/state", loading(k, Part::Note, record))
        }
    })
}

/// The page `workbench`; `width` is that of the window.
pub fn page(state: &Gallery, k: &Kit, width: f32) -> El {
    let Some(page) = &state.workbench else {
        return StatePanel::failed("workbench/broken").build(k);
    };
    let (tools, wide) = (page.tools, width >= NARROW);
    let mut board = Dashboard::new(
        "Linked workbench",
        |g: &Gallery| &page_of(g).board,
        |g: &mut Gallery| &mut page_mut(g).board,
        |panel: &Id, k: &Kit| match panel.as_str() {
            "records" => records_panel(state, k, tools, wide),
            "history" => history_panel(state, k),
            _ => note_panel(state, k),
        },
    );
    for (id, title) in PANELS {
        board = board.title(Id::new(id), title);
    }
    board = board.stacked(space::PANEL);
    col()
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .gap(space::of(k).group)
        .child(controls(k, page))
        .child(board.build(state, k))
}
