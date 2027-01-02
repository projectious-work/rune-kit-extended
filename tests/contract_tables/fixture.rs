//! What the tests of the tables share: rows of a host, a window with a grid and its controls, and
//! what a user reads in it. It names no key that the contracts do not name.
#![allow(dead_code)]

use std::cell::Cell;

use rune_kit_extended::model::base::{Id, Loadable, ModelError, RequestId};
use rune_kit_extended::model::chart::ChartSpec;
use rune_kit_extended::model::export::{Delimiter, WriteOptions};
use rune_kit_extended::model::grid::{
    Aggregate, BlockRequest, BulkPlan, CellChange, CellValue, ColumnSpec, Decimal, Editor, Filter,
    FilterSpec, LoadFailure, RowSource, SortSpec, ViewConfig, ViewList,
};
use rune_kit_extended::model::time::Date;
use rune_kit_extended::rune::clipboard::{self, MemoryClipboard};
use rune_kit_extended::rune::{
    Cx, El, ElementInfo, Env, Key, KeyEvent, Mods, PhysicalInput, Runtime, col, el,
};
use rune_kit_extended::rune_kit::{self, Kit};
use rune_kit_extended::view::grid::{
    BulkAction, BulkBar, ColumnManager, DataGrid, DataGridEvent, DataGridState, FilterBar,
    FilterBuilder, LoadFailures, SavedViewEvent, SavedViews,
};
use rune_kit_extended::view::messages::{GridTexts, Messages};

use crate::picture::Picture;
use crate::support::{node, nodes, settle};

pub fn id(text: &str) -> Id {
    Id::new(text)
}

pub fn ids(all: &[&str]) -> Vec<Id> {
    all.iter().map(|one| id(one)).collect()
}

pub fn text(value: &str) -> CellValue {
    CellValue::Text(value.to_owned())
}

pub fn int(value: i64) -> CellValue {
    CellValue::Integer(value)
}

pub fn dec(value: &str) -> CellValue {
    CellValue::Decimal(Decimal::parse(value).unwrap())
}

pub fn day(value: &str) -> CellValue {
    CellValue::Date(Date::parse(value).unwrap())
}

pub fn filter(column: &str, filter: Filter) -> FilterSpec {
    FilterSpec {
        column: id(column),
        filter,
    }
}

pub fn sort(column: &str, descending: bool) -> SortSpec {
    SortSpec {
        column: id(column),
        descending,
    }
}

pub fn column(name: &str, title: &str, width: f32, editor: Option<Editor>) -> ColumnSpec {
    let mut column = ColumnSpec::new(id(name), title, width);
    column.editor = editor;
    column
}

/// Rows in the memory of the host.
#[derive(Clone, Default)]
pub struct Rows {
    pub columns: Vec<Id>,
    pub all: Vec<(Id, Vec<CellValue>)>,
    /// The row above a row, by position; shorter than `all` where no row is above another.
    pub above: Vec<Option<Id>>,
}

impl Rows {
    pub fn new(columns: &[&str], all: Vec<(&str, Vec<CellValue>)>) -> Self {
        Self {
            columns: ids(columns),
            all: all
                .into_iter()
                .map(|(row, cells)| (id(row), cells))
                .collect(),
            above: Vec::new(),
        }
    }

    pub fn at(&self, row: &str, column: &str) -> CellValue {
        let place = self.all.iter().position(|(one, _)| one.as_str() == row);
        self.value(place.unwrap(), &id(column))
    }

    pub fn apply(&mut self, changes: &[CellChange]) {
        for change in changes {
            let row = self.all.iter_mut().find(|(one, _)| *one == change.row);
            let at = self.columns.iter().position(|one| *one == change.column);
            row.unwrap().1[at.unwrap()] = change.after.clone();
        }
    }
}

impl RowSource for Rows {
    fn len(&self) -> usize {
        self.all.len()
    }
    fn id(&self, row: usize) -> &Id {
        &self.all[row].0
    }
    fn value(&self, row: usize, column: &Id) -> CellValue {
        READS.set(READS.get() + 1);
        let at = self.columns.iter().position(|one| one == column);
        at.map_or(CellValue::Missing, |at| self.all[row].1[at].clone())
    }
    fn parent(&self, row: usize) -> Option<&Id> {
        self.above.get(row).and_then(Option::as_ref)
    }
}

/// Six orders of three cities. Amounts: 10.00, 4.60, none, 5.00, 20.00 and 7.50; together 47.10.
pub fn orders() -> Rows {
    Rows::new(
        &["city", "note", "amount", "count"],
        vec![
            ("a", vec![text("Bonn"), text("draft"), dec("10.00"), int(3)]),
            ("b", vec![text("Aachen"), text("sent"), dec("4.60"), int(1)]),
            (
                "c",
                vec![text("Bonn"), text("paid"), CellValue::Missing, int(2)],
            ),
            (
                "d",
                vec![text("Berlin"), text("draft"), dec("5.00"), int(5)],
            ),
            (
                "e",
                vec![text("Aachen"), text("paid"), dec("20.00"), int(4)],
            ),
            ("f", vec![text("Berlin"), text("sent"), dec("7.50"), int(6)]),
        ],
    )
}

/// The columns of `orders`; only *amount* has an aggregate, its sum.
pub fn order_columns() -> Vec<ColumnSpec> {
    let mut amount = column("amount", "Amount", 120.0, Some(Editor::Decimal));
    amount.aggregate = Some(Aggregate::Sum);
    vec![
        column("city", "City", 140.0, Some(Editor::Text)),
        column("note", "Note", 120.0, Some(Editor::Text)),
        amount,
        column("count", "Count", 100.0, Some(Editor::Integer)),
    ]
}

type Setup<R> = fn(DataGrid<App<R>, R>, &App<R>) -> DataGrid<App<R>, R>;

/// What the window shows beside the grid.
#[derive(Clone, Copy, Default)]
pub struct Parts {
    pub bar: bool,
    pub columns: bool,
    pub builder: bool,
    pub views: bool,
    pub bulk: bool,
}

pub struct App<R: 'static> {
    pub grid: DataGridState,
    pub rows: R,
    pub events: Vec<DataGridEvent>,
    pub parts: Parts,
    /// Width and height that the grid gets.
    pub size: (f32, f32),
    pub touch: bool,
    pub dark: bool,
    pub german: bool,
    pub setup: Setup<R>,
    pub pending: Vec<Id>,
    pub data: Loadable<()>,
    pub views: ViewList,
    pub view_events: Vec<SavedViewEvent>,
    pub plan: fn(&R, &Id, &[Id]) -> BulkPlan,
    pub confirmed: Vec<BulkPlan>,
    /// Whether *Set to zero* is an action that does harm.
    pub harm: bool,
    pub failures: Vec<LoadFailure>,
    pub retried: Vec<usize>,
    pub charts: Vec<ChartSpec>,
    /// What the host wants to do with an event, such as storing an edit.
    pub react: fn(&mut App<R>, &DataGridEvent),
    /// Whether the root hands a paste of the window to the grid.
    pub root_paste: bool,
    pub taken: Vec<bool>,
    /// The open requests of remote rows, and those that were cancelled.
    pub asked: Vec<BlockRequest>,
    pub cancelled: Vec<RequestId>,
}

fn no_plan<R>(_: &R, action: &Id, rows: &[Id]) -> BulkPlan {
    BulkPlan::new(action.clone(), rows.to_vec())
}

impl<R: RowSource + 'static> App<R> {
    pub fn new(mut grid: DataGridState, rows: R) -> Self {
        grid.refresh(&rows).unwrap();
        Self {
            grid,
            rows,
            events: Vec::new(),
            parts: Parts::default(),
            size: (700.0, 400.0),
            touch: false,
            dark: false,
            german: false,
            setup: |grid, _| grid,
            pending: Vec::new(),
            data: Loadable::Ready(()),
            views: ViewList::new(Vec::new()).unwrap(),
            view_events: Vec::new(),
            plan: no_plan,
            confirmed: Vec::new(),
            harm: false,
            failures: Vec::new(),
            retried: Vec::new(),
            charts: Vec::new(),
            react: |_, _| {},
            root_paste: false,
            taken: Vec::new(),
            asked: Vec::new(),
            cancelled: Vec::new(),
        }
    }

    /// The events since the last call.
    pub fn take(&mut self) -> Vec<DataGridEvent> {
        std::mem::take(&mut self.events)
    }

    pub fn refresh(&mut self) {
        self.grid.refresh(&self.rows).unwrap();
    }

    fn hear(&mut self, event: DataGridEvent) {
        (self.react)(self, &event);
        self.events.push(event);
    }
}

pub fn kit_of<R>(s: &App<R>) -> Kit {
    let kit = Kit::neutral(s.dark).with_touch_controls(s.touch);
    if s.german {
        rune_kit_extended::view::messages::german(kit)
    } else {
        kit
    }
}

fn the_grid<R: RowSource + 'static>(s: &App<R>) -> DataGrid<App<R>, R> {
    let grid = DataGrid::new(
        "Orders",
        |s: &App<R>| &s.grid,
        |s: &mut App<R>| &mut s.grid,
        |s: &App<R>| &s.rows,
    )
    .pending(s.pending.iter().cloned())
    .data(s.data.clone())
    .on_event(|s: &mut App<R>, event, _| s.hear(event));
    (s.setup)(grid, s)
}

/// The controls that the test asked for.
fn controls<R: RowSource + 'static>(s: &App<R>, kit: &Kit, layer: &mut Vec<El>) -> Vec<El> {
    let mut out = Vec::new();
    if s.parts.bar {
        let bar = FilterBar::new(
            |s: &App<R>| &s.grid,
            |s: &mut App<R>| &mut s.grid,
            |s: &App<R>| &s.rows,
        );
        let bar = bar
            .values_of(ids(&["city"]))
            .export(Delimiter::Csv)
            .on_event(|s: &mut App<R>, event, _| s.hear(event));
        out.push(bar.build(s, kit));
    }
    if s.parts.columns {
        let panel = ColumnManager::new(
            |s: &App<R>| &s.grid,
            |s: &mut App<R>| &mut s.grid,
            |s: &App<R>| &s.rows,
        );
        out.push(
            panel
                .on_event(|s: &mut App<R>, event, _| s.hear(event))
                .build(s, kit),
        );
    }
    if s.parts.builder {
        let builder = FilterBuilder::new(
            |s: &App<R>| &s.grid,
            |s: &mut App<R>| &mut s.grid,
            |s: &App<R>| &s.rows,
        );
        let builder = builder.on_event(|s: &mut App<R>, event, _| s.hear(event));
        out.push(builder.build(s, kit, layer));
    }
    if s.parts.views {
        let views = SavedViews::new(
            |s: &App<R>| &s.grid,
            |s: &mut App<R>| &mut s.grid,
            |s: &App<R>| &s.rows,
            |s: &App<R>| &s.views,
        );
        let views = views
            .on_event(|s: &mut App<R>, event, _| s.hear(event))
            .on_view(|s: &mut App<R>, event, _| s.view_events.push(event));
        out.push(views.build(s, kit));
    }
    if s.parts.bulk {
        let bar = BulkBar::new(
            |s: &App<R>| &s.grid,
            |s: &mut App<R>| &mut s.grid,
            |s: &App<R>| &s.rows,
            |s: &App<R>, action, rows| (s.plan)(&s.rows, action, rows),
            |s: &mut App<R>, plan, _| s.confirmed.push(plan),
        );
        let zero = BulkAction::new("zero", "Set to zero");
        let bar = bar
            .actions([
                if s.harm { zero.danger() } else { zero },
                BulkAction::new("delete", "Delete").danger(),
            ])
            .on_event(|s: &mut App<R>, event, _| s.hear(event));
        out.push(bar.build(s, kit));
    }
    if let Some(list) = LoadFailures::new("grid", s.failures.clone())
        .on_retry(|s: &mut App<R>, first, _| s.retried.push(first))
        .build(kit)
    {
        out.push(list);
    }
    out
}

pub fn view<R: RowSource + 'static>(s: &App<R>, _: &mut Cx<App<R>>) -> El {
    let kit = kit_of(s);
    let mut layer = Vec::new();
    let above = controls(s, &kit, &mut layer);
    let grid = el()
        .w(s.size.0)
        .h(s.size.1)
        .child(the_grid(s).build(s, &kit));
    let base = col()
        .w_full()
        .h_full()
        .children(above.into_iter().map(|one| el().w(s.size.0).child(one)))
        .child(grid);
    let root = rune_kit::root(base, layer);
    if !s.root_paste {
        return root;
    }
    root.on_paste(|s: &mut App<R>, text, tx| {
        let taken = the_grid(s).take_paste(s, text, tx);
        s.taken.push(taken);
    })
}

pub struct Window<R: 'static> {
    pub rt: Runtime<App<R>>,
    pub clipboard: MemoryClipboard,
}

pub const WINDOW: (f32, f32) = (1200.0, 1600.0);

/// Opens a window with this application.
pub fn open<R: RowSource + 'static>(app: App<R>) -> Window<R> {
    open_in(app, WINDOW)
}

/// Opens a window of this size, such as one of a phone.
pub fn open_in<R: RowSource + 'static>(app: App<R>, room: (f32, f32)) -> Window<R> {
    let mut rt = Runtime::new(app, view::<R>, room, Env::new(false, 1.0));
    let clipboard = clipboard::memory();
    rt.use_clipboard(&clipboard);
    settle(&mut rt);
    Window { rt, clipboard }
}

/// A window with `orders` whose host stores each edit.
pub fn open_orders() -> Window<Rows> {
    open(App::new(
        DataGridState::new("grid", order_columns()),
        orders(),
    ))
}

/// A host that stores the edits it hears of.
pub fn store(app: &mut App<Rows>, event: &DataGridEvent) {
    if let DataGridEvent::Edited(changes) = event {
        app.rows.apply(changes);
        app.refresh();
    }
}

pub fn middle([left, top, width, height]: [f32; 4]) -> (f32, f32) {
    (left + width / 2.0, top + height / 2.0)
}

/// Whether `said` is `template` with something for each of its `{places}`.
pub fn says(template: &str, said: &str) -> bool {
    let mut rest = said;
    let mut parts = template.split('{');
    let first = parts.next().unwrap_or("");
    let Some(after) = rest.strip_prefix(first) else {
        return false;
    };
    rest = after;
    let mut open = false;
    for part in parts {
        let fixed = part.split_once('}').map_or(part, |(_, fixed)| fixed);
        open = fixed.is_empty();
        let Some(at) = rest.find(fixed) else {
            return false;
        };
        rest = &rest[at + fixed.len()..];
    }
    open || rest.is_empty()
}

impl<R: RowSource + 'static> Window<R> {
    pub fn settle(&mut self) {
        settle(&mut self.rt);
    }

    pub fn app(&mut self) -> &mut App<R> {
        &mut self.rt.state
    }

    /// Changes the application as its host would and draws it again.
    pub fn host(&mut self, change: impl FnOnce(&mut App<R>)) {
        change(&mut self.rt.state);
        self.settle();
    }

    pub fn events(&mut self) -> Vec<DataGridEvent> {
        self.rt.state.take()
    }

    pub fn elements(&self) -> Vec<ElementInfo> {
        let all = self.rt.elements();
        all.into_iter().filter(|one| !one.exiting).collect()
    }

    /// The element of a data row; its key is `r/<n>/<row id>`.
    pub fn row(&self, row: &str) -> Option<ElementInfo> {
        let all = self.elements();
        all.into_iter()
            .find(|one| row_id(one).as_deref() == Some(row))
    }

    /// The identities of the built rows, from top to bottom.
    pub fn shown(&self) -> Vec<String> {
        let mut all: Vec<_> = self
            .elements()
            .iter()
            .filter_map(|one| Some((one.rect[1], row_id(one)?)))
            .collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut all: Vec<_> = all.into_iter().map(|(_, row)| row).collect();
        all.dedup();
        all
    }

    /// The head of the column with this title.
    pub fn head(&self, title: &str) -> ElementInfo {
        self.find_head(title)
            .unwrap_or_else(|| panic!("no column {title}"))
    }

    pub fn has_head(&self, title: &str) -> bool {
        self.find_head(title).is_some()
    }

    fn find_head(&self, title: &str) -> Option<ElementInfo> {
        let all = self.elements();
        all.into_iter().find(|one| {
            one.role == "columnheader"
                && (one
                    .accessible_name
                    .as_deref()
                    .is_some_and(|name| name.starts_with(title))
                    || self.words_in(one.rect).starts_with(title))
        })
    }

    /// The middle of the cell where a row and a column meet.
    pub fn place(&self, row: &str, title: &str) -> (f32, f32) {
        let line = self.row(row).unwrap_or_else(|| panic!("no row {row}"));
        (middle(self.head(title).rect).0, middle(line.rect).1)
    }

    /// The cell itself.
    pub fn cell(&self, row: &str, title: &str) -> ElementInfo {
        let (x, y) = self.place(row, title);
        let all = self.elements();
        let found = all.into_iter().find(|one| {
            let [left, top, width, height] = one.rect;
            one.role == "gridcell"
                && (left..left + width).contains(&x)
                && (top..top + height).contains(&y)
        });
        found.unwrap_or_else(|| panic!("no cell {row} {title}"))
    }

    /// Everything that is written inside this rectangle, from left to right.
    pub fn words_in(&self, [left, top, width, height]: [f32; 4]) -> String {
        let mut all: Vec<_> = self
            .elements()
            .into_iter()
            .filter(|one| one.opacity > 0.0)
            .filter_map(|one| Some((one.rect, one.text?)))
            .filter(|(rect, _)| {
                let (x, y) = middle(*rect);
                (left..=left + width).contains(&x) && (top..=top + height).contains(&y)
            })
            .collect();
        all.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
        let all: Vec<_> = all.into_iter().map(|(_, text)| text).collect();
        all.join(" ").trim().to_owned()
    }

    pub fn written(&self, row: &str, title: &str) -> String {
        self.words_in(self.cell(row, title).rect)
    }

    pub fn press_at(&mut self, (x, y): (f32, f32)) {
        self.rt.pointer_move(x, y);
        self.rt.pointer_down(x, y);
        self.rt.pointer_up(x, y);
        self.settle();
    }

    pub fn press_twice_at(&mut self, (x, y): (f32, f32)) {
        self.rt.pointer_move(x, y);
        for _ in 0..2 {
            self.rt.pointer_down(x, y);
            self.rt.pointer_up(x, y);
            self.rt.frame(1.0 / 60.0);
        }
        self.settle();
    }

    pub fn press_cell(&mut self, row: &str, title: &str) {
        let at = self.place(row, title);
        self.press_at(at);
    }

    pub fn edit_cell(&mut self, row: &str, title: &str) {
        let at = self.place(row, title);
        self.press_twice_at(at);
    }

    /// Holds these keys while something else happens.
    pub fn holding(&mut self, mods: Mods, act: impl FnOnce(&mut Self)) {
        self.rt.physical_input(PhysicalInput::Modifiers(mods));
        act(self);
        self.rt
            .physical_input(PhysicalInput::Modifiers(Mods::default()));
    }

    /// Pulls from one place to another in ten steps and holds there; `let_go` ends it.
    pub fn pull(&mut self, from: (f32, f32), to: (f32, f32)) {
        self.rt.pointer_move(from.0, from.1);
        self.rt.pointer_down(from.0, from.1);
        self.rt.frame(1.0 / 60.0);
        for step in 1..=10_u8 {
            let part = f32::from(step) / 10.0;
            let x = from.0 + (to.0 - from.0) * part;
            let y = from.1 + (to.1 - from.1) * part;
            self.rt.pointer_move(x, y);
            self.rt.frame(1.0 / 60.0);
        }
    }

    pub fn drag(&mut self, from: (f32, f32), to: (f32, f32)) {
        self.pull(from, to);
        self.rt.pointer_up(to.0, to.1);
        self.settle();
    }

    pub fn space(&mut self) {
        self.key(Key::Text(" ".to_owned()));
    }

    pub fn key(&mut self, key: Key) {
        self.key_with(key, Mods::default());
    }

    pub fn key_with(&mut self, key: Key, mods: Mods) {
        self.rt.key(KeyEvent { key, mods });
        self.settle();
    }

    pub fn command(&mut self, letter: char) {
        self.key_with(Key::Command(letter), Mods::CMD);
    }

    /// Puts a text on the clipboard and presses the keys that paste it.
    pub fn paste(&mut self, words: &str) {
        self.clipboard.set_text(words);
        self.command('v');
    }

    /// What the window paints now.
    pub fn picture(&mut self) -> Picture {
        self.settle();
        Picture::of(&mut self.rt, WINDOW)
    }

    /// Where the text of a cell begins and ends, as the distance from both sides of its cell.
    pub fn room(&mut self, row: &str, title: &str) -> (f32, f32) {
        let [left, top, width, height] = self.cell(row, title).rect;
        // The lines at the sides of the cell are no text.
        let inner = [left + 2.0, top + 3.0, width - 4.0, height - 6.0];
        let (from, to) = self.picture().ink(inner).expect("something is written");
        (from - left, left + width - to)
    }

    /// The rectangle of the grid.
    pub fn area(&self) -> [f32; 4] {
        crate::support::rect(&self.rt, "grid")
    }

    /// Scrolls the grid by these points to the right and down.
    pub fn scroll(&mut self, right: f32, down: f32) {
        let (x, y) = middle(self.area());
        self.rt.pointer_move(x, y);
        self.rt.wheel_xy(x, y, -right, -down);
        self.settle();
    }

    pub fn write(&mut self, words: &str) {
        crate::support::type_text(&mut self.rt, words);
    }

    /// Marks what stands in an open editor and writes something else.
    pub fn replace(&mut self, words: &str) {
        self.command('a');
        self.write(words);
    }

    /// The element whose key contains `part` and whose name is made from `template`.
    pub fn control(&self, part: &str, template: &str) -> Option<ElementInfo> {
        self.elements().into_iter().find(|one| {
            let key = one.key.as_deref().unwrap_or("");
            (key.contains(part) || one.path.contains(part))
                && one
                    .accessible_name
                    .as_deref()
                    .is_some_and(|name| says(template, name))
                && matches!(
                    one.role,
                    "button" | "checkbox" | "switch" | "combobox" | "menuitem"
                )
        })
    }

    pub fn press_control(&mut self, part: &str, template: &str) {
        let found = self.control(part, template);
        let found = found.unwrap_or_else(|| panic!("nothing in {part} says {template}"));
        self.press_at(middle(found.visible));
    }

    pub fn click(&mut self, key: &str) {
        crate::support::click(&mut self.rt, key);
    }

    pub fn is_there(&self, key: &str) -> bool {
        self.rt.find(key).is_some()
    }

    /// Whether any text or name in the window is made from this template.
    pub fn tells(&mut self, template: &str) -> bool {
        let read = self.elements().into_iter().any(|one| {
            one.text.as_deref().is_some_and(|text| says(template, text))
                || one
                    .label
                    .as_deref()
                    .is_some_and(|text| says(template, text))
        });
        read || nodes(&mut self.rt).iter().any(|one| {
            one["name"]
                .as_str()
                .is_some_and(|name| says(template, name))
        })
    }

    /// The first text or name in the window that contains what this template says.
    pub fn told(&mut self, template: &str) -> Option<String> {
        let template = format!("{{before}}{template}{{after}}");
        let names: Vec<_> = nodes(&mut self.rt)
            .iter()
            .filter_map(|one| one["name"].as_str().map(str::to_owned))
            .collect();
        let all = self.elements().into_iter();
        let all = all.flat_map(|one| [one.text, one.label]).flatten();
        all.chain(names).find(|said| says(&template, said))
    }

    /// The element with this key.
    pub fn with_key(&self, key: &str) -> Option<ElementInfo> {
        let all = self.elements();
        all.into_iter().find(|one| one.key.as_deref() == Some(key))
    }

    /// Goes to the element with this key with Tab and presses Enter.
    pub fn key_on(&mut self, key: &str) {
        let found = self.with_key(key).unwrap_or_else(|| panic!("no {key}"));
        self.reach(&found);
        self.key(Key::Enter);
    }

    /// The path of the element that has the focus.
    pub fn focus(&self) -> String {
        self.focus_path().unwrap_or_default()
    }

    /// Arranges the grid as its host would.
    pub fn arrange(&mut self, config: ViewConfig) {
        self.host(|app| {
            app.grid.set_config(config).unwrap();
            app.refresh();
        });
    }

    /// Whether a text of the window contains these words.
    pub fn reads(&self, words: &str) -> bool {
        self.elements()
            .iter()
            .any(|one| one.text.as_deref().is_some_and(|text| text.contains(words)))
    }

    pub fn kit(&self) -> Kit {
        kit_of(&self.rt.state)
    }

    pub fn messages(&self) -> Messages {
        self.kit().ext::<Messages>().into_owned()
    }

    pub fn texts(&self) -> GridTexts {
        self.kit().ext::<GridTexts>().into_owned()
    }

    /// Goes with Tab to this element.
    pub fn reach(&mut self, to: &ElementInfo) {
        let mut seen = Vec::new();
        for _ in 0..150 {
            if self.focus_path().as_deref() == Some(to.path.as_str()) {
                return;
            }
            self.key(Key::Tab);
            seen.push(self.focus_path());
        }
        panic!("Tab does not reach {}, only {seen:?}", to.path);
    }

    fn focus_path(&self) -> Option<String> {
        let found = self.elements().into_iter().find(|one| one.focused);
        found.map(|one| one.path)
    }

    /// Goes to a control with Tab and presses it with a key.
    pub fn key_control(&mut self, part: &str, template: &str) {
        let found = self.control(part, template);
        let found = found.unwrap_or_else(|| panic!("nothing in {part} says {template}"));
        self.reach(&found);
        let key = if matches!(found.role, "checkbox" | "switch") {
            Key::Text(" ".to_owned())
        } else {
            Key::Enter
        };
        self.key(key);
    }

    /// The control of the column manager for this column that says `template`.
    pub fn manager(&self, column: &str, title: &str, template: &str) -> Option<ElementInfo> {
        self.elements().into_iter().find(|one| {
            one.path.contains("grid/columns")
                && one.accessible_name.as_deref().is_some_and(|name| {
                    says(template, name)
                        && (name.contains(title) || one.path.contains(&format!("/{column}/")))
                })
                && matches!(
                    one.role,
                    "button" | "checkbox" | "switch" | "combobox" | "menuitem"
                )
        })
    }

    /// The button in the column manager that sorts this column, whatever its present state.
    pub fn sorter(&self, column: &str) -> ElementInfo {
        let words = self.messages();
        let part = format!("grid/columns/column/{column}/");
        let all = [
            &words.grid_sort,
            &words.grid_sort_none,
            &words.grid_sort_ascending,
            &words.grid_sort_descending,
        ];
        let found = all.iter().find_map(|one| self.control(&part, one));
        found.unwrap_or_else(|| panic!("nothing sorts {column}"))
    }

    /// The edge at the end of the title of a column.
    pub fn edge(&self, title: &str) -> ElementInfo {
        let [left, top, width, height] = self.head(title).rect;
        let end = left + width;
        let all = self.elements();
        let found = all.into_iter().find(|one| {
            let (x, y) = middle(one.rect);
            one.role == "separator"
                && (x - end).abs() <= 12.0
                && (top - 2.0..=top + height + 2.0).contains(&y)
        });
        found.unwrap_or_else(|| panic!("no edge at {title}"))
    }

    /// The line of a group: it can be folded, and its title stands in it.
    pub fn group(&self, title: &str) -> ElementInfo {
        let all = self.elements();
        let found = all.into_iter().find(|one| {
            one.expanded.is_some()
                && row_id(one).is_none()
                && (one
                    .accessible_name
                    .as_deref()
                    .is_some_and(|name| name.contains(title))
                    || self.words_in(one.rect).contains(title))
        });
        found.unwrap_or_else(|| panic!("no group {title}"))
    }

    /// The sign that opens and closes what stands in this rectangle.
    pub fn chevron_in(&self, [left, top, width, height]: [f32; 4]) -> ElementInfo {
        let all = self.elements();
        let found = all.into_iter().find(|one| {
            let (x, y) = middle(one.rect);
            one.key
                .as_deref()
                .is_some_and(|key| key.contains("chevron"))
                && (left..=left + width).contains(&x)
                && (top..=top + height).contains(&y)
        });
        found.expect("a sign that opens")
    }

    /// The nodes of the accessibility tree that have this role.
    pub fn nodes_of(&mut self, role: &str) -> Vec<serde_json::Value> {
        let all = nodes(&mut self.rt);
        all.into_iter().filter(|one| one["role"] == role).collect()
    }

    pub fn grid_node(&mut self) -> serde_json::Value {
        node(&mut self.rt, "grid", "Orders")
    }

    pub fn cursor(&self) -> Option<(String, String)> {
        let (row, column) = self.rt.state.grid.cursor()?;
        Some((row.as_str().to_owned(), column.as_str().to_owned()))
    }

    pub fn selection(&self) -> Vec<String> {
        let mut all: Vec<_> = self
            .rt
            .state
            .grid
            .selection()
            .iter()
            .map(|one| one.as_str().to_owned())
            .collect();
        all.sort();
        all
    }

    /// The open text field, if one has the focus.
    pub fn editor(&self) -> Option<ElementInfo> {
        self.elements()
            .into_iter()
            .find(|one| one.focused && one.caret.is_some())
    }

    /// The text on the clipboard.
    pub fn copied(&self) -> String {
        self.clipboard
            .text()
            .map_or_else(String::new, |text| text.to_string())
    }
}

/// The identity in the key of a data row, `r/<n>/<row id>`.
pub fn row_id(one: &ElementInfo) -> Option<String> {
    let rest = one.key.as_deref()?.strip_prefix("r/")?;
    let (_, row) = rest.split_once('/')?;
    (!row.contains('/')).then(|| row.replace("%2F", "/").replace("%25", "%"))
}

/// The changes of all `Edited` among these events.
pub fn edits(events: &[DataGridEvent]) -> Vec<Vec<CellChange>> {
    let all = events.iter().filter_map(|one| match one {
        DataGridEvent::Edited(changes) => Some(changes.clone()),
        _ => None,
    });
    all.collect()
}

/// The selections that were reported, each in the order of the identities.
pub fn chosen(events: &[DataGridEvent]) -> Vec<Vec<String>> {
    let all = events.iter().filter_map(|one| match one {
        DataGridEvent::SelectionChanged(rows) => {
            let mut rows: Vec<_> = rows.iter().map(|one| one.as_str().to_owned()).collect();
            rows.sort();
            Some(rows)
        }
        _ => None,
    });
    all.collect()
}

/// How often the arrangement was reported.
pub fn arranged(events: &[DataGridEvent]) -> usize {
    let all = events.iter();
    all.filter(|one| matches!(one, DataGridEvent::ConfigChanged(_)))
        .count()
}

pub fn change(row: &str, column: &str, before: CellValue, after: CellValue) -> CellChange {
    CellChange {
        row: id(row),
        column: id(column),
        before,
        after,
    }
}

/// The stable code of an error.
pub fn code<T: std::fmt::Debug>(result: Result<T, ModelError>) -> &'static str {
    result.unwrap_err().code()
}

/// The name of the limit that was exceeded.
pub fn limit<T: std::fmt::Debug>(result: Result<T, ModelError>) -> &'static str {
    match result.unwrap_err() {
        ModelError::LimitExceeded { limit } => limit,
        other => panic!("{other:?}"),
    }
}

/// Whether a node of the accessibility tree has this state, such as `checked` or `selected`.
pub fn has_state(node: &serde_json::Value, state: &str) -> bool {
    let all = node["states"].as_array();
    all.is_some_and(|all| all.iter().any(|one| one == state))
}

/// What a box or a switch of the accessibility tree says: `checked`, `unchecked` or `mixed`.
pub fn ticked(node: &serde_json::Value) -> Option<&'static str> {
    let all = ["checked", "unchecked", "mixed"];
    all.into_iter().find(|one| has_state(node, one))
}

thread_local! {
    static READS: Cell<usize> = const { Cell::new(0) };
}

/// How many values of `Rows` this test has read since the last call.
pub fn reads() -> usize {
    READS.take()
}

pub const PLAIN: WriteOptions = WriteOptions {
    neutralize_formulas: false,
};
