//! The pages of the components that exist: the data grid and the document viewer.

use std::collections::BTreeSet;

use rune::{El, col, row};
use rune_kit_extended::model::base::{Applied, Id};
use rune_kit_extended::model::embed::EmbedLimits;
use rune_kit_extended::model::export::Delimiter;
use rune_kit_extended::model::grid::{
    Aggregate, Blocked, CellChange, CellValue, ColumnSpec, Decimal, Direction, EditHistory, Editor,
    RowSource, ViewConfig,
};
use rune_kit_extended::model::time::Date;
use rune_kit_extended::rune_kit::{Button, Checkbox, Kit};
use rune_kit_extended::view::document::{
    DocumentEvent, DocumentOutline, DocumentSearch, DocumentState, DocumentView,
};
use rune_kit_extended::view::embed::{embed_kinds, embed_views};
use rune_kit_extended::view::grid::{
    ColumnManager, DataGrid, DataGridEvent, DataGridState, FilterBar,
};

use super::Gallery;
use super::references::{MARKDOWN, rules};
use super::remote::Remote;
use super::written::{self, COLUMN_ROWS, Written};
use super::{layout, phone, space};

/// How many orders the grid holds.
const ORDERS: u64 = 10_000;
const CITIES: [&str; 6] = ["Aachen", "Berlin", "Bonn", "Hamburg", "Köln", "Ulm"];
const CUSTOMERS: [&str; 5] = ["Müller GmbH", "Acme", "Nordwind", "Schmidt & Co", "Orion"];
const COLUMNS: [&str; 7] = [
    "order", "customer", "city", "date", "pieces", "amount", "paid",
];

/// A document that shows what the viewer does.
const DOCUMENT: &str = include_str!("assets/document.md");

/// The rows of the host. The grid never changes them.
pub struct Orders(Vec<(Id, [CellValue; 7])>);

impl Orders {
    /// This many made-up orders; the same on every platform.
    pub(super) fn with(count: u64) -> Orders {
        let pick = |list: &[&str], n: u64| {
            let at = usize::try_from(n).unwrap_or(0) % list.len();
            CellValue::Text(list[at].into())
        };
        let row = |i: u64| {
            // Mixes the number, so that neighbours differ and every platform gets the same rows.
            let mixed = i.wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 24;
            let day = Date::new(
                2026,
                i8::try_from(mixed % 12).unwrap_or(0) + 1,
                i8::try_from(mixed % 28).unwrap_or(0) + 1,
            );
            let cents = i128::from(mixed % 1_000_000);
            let cells = [
                CellValue::Text(format!("A-{:05}", i + 1)),
                pick(&CUSTOMERS, mixed / 7),
                pick(&CITIES, mixed / 11),
                day.map_or(CellValue::Missing, CellValue::Date),
                CellValue::Integer(i64::try_from(mixed % 90).unwrap_or(0) + 1),
                Decimal::new(cents, 2).map_or(CellValue::Missing, CellValue::Decimal),
                if mixed.is_multiple_of(13) {
                    CellValue::Missing
                } else {
                    CellValue::Boolean(mixed.is_multiple_of(3))
                },
            ];
            (Id::new(format!("{i}")), cells)
        };
        Orders((0..count).map(row).collect())
    }

    pub(super) fn apply(&mut self, change: &CellChange) {
        let at = COLUMNS.iter().position(|c| *c == change.column.as_str());
        let row = self.0.iter_mut().find(|(id, _)| *id == change.row);
        if let (Some(at), Some((_, cells))) = (at, row) {
            cells[at] = change.after.clone();
        }
    }
}

impl RowSource for Orders {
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

/// The columns of the orders.
pub(super) fn columns() -> Vec<ColumnSpec> {
    let column = |at: usize, title: &str, width: f32, editor: Editor, aggregate| ColumnSpec {
        id: Id::new(COLUMNS[at]),
        title: title.into(),
        width,
        editor: (at > 0).then_some(editor),
        aggregate,
    };
    vec![
        column(0, "Order", 85.0, Editor::Text, None),
        column(1, "Customer", 130.0, Editor::Text, None),
        column(2, "City", 95.0, Editor::Text, None),
        column(3, "Date", 100.0, Editor::Date, None),
        column(4, "Pieces", 70.0, Editor::Integer, Some(Aggregate::Sum)),
        column(5, "Amount", 95.0, Editor::Decimal, Some(Aggregate::Sum)),
        column(6, "Paid", 60.0, Editor::Boolean, None),
    ]
}

/// The state of both pages.
pub struct Parts {
    orders: Orders,
    grid: DataGridState,
    history: EditHistory,
    accepts: bool,
    said: String,
    document: DocumentState,
    /// The text of the document.
    markdown: Written<()>,
    linked: String,
    remote: Remote,
}

impl Parts {
    pub fn new() -> Parts {
        let orders = Orders::with(ORDERS);
        let mut grid = DataGridState::new("orders", columns());
        // An error stays in the state, which shows it.
        let _ = grid.refresh(&orders);
        let mut document = DocumentState::new("document");
        document.set_kinds(embed_kinds(EmbedLimits::default()));
        document.set_references(Some(rules(false, false, false)));
        let mut markdown = Written::new(&MARKDOWN, DOCUMENT).with_help();
        written::show(&mut markdown.draft, &mut document);
        Parts {
            orders,
            grid,
            history: EditHistory::default(),
            accepts: true,
            said: "Nothing happened yet".into(),
            document,
            markdown,
            linked: "No link followed yet".into(),
            remote: Remote::new(),
        }
    }

    pub(super) fn remote(&self) -> &Remote {
        &self.remote
    }

    pub(super) fn remote_mut(&mut self) -> &mut Remote {
        &mut self.remote
    }

    /// Decides about a proposal and says what happened.
    fn grid_event(&mut self, event: &DataGridEvent) {
        self.said = match event {
            DataGridEvent::Edited(changes) if self.accepts => {
                changes.iter().for_each(|change| self.orders.apply(change));
                let _ = self.grid.refresh(&self.orders);
                self.history.accepted(changes.clone());
                format!("Accepted, cells changed: {}", changes.len())
            }
            DataGridEvent::Edited(changes) => {
                format!("Rejected, cells kept: {}", changes.len())
            }
            DataGridEvent::SelectionChanged(rows) => format!("Selected rows: {}", rows.len()),
            DataGridEvent::ConfigChanged(_) => {
                format!("Orders shown: {}", self.grid.plan().count)
            }
            DataGridEvent::Export { text } => format!("Exported lines: {}", text.lines().count()),
            DataGridEvent::CollapsedChanged(folded) => format!("Folded groups: {}", folded.len()),
            DataGridEvent::Undo => self.step(Direction::Undo),
            DataGridEvent::Redo => self.step(Direction::Redo),
            // Also what a later version adds.
            _ => return,
        };
    }

    /// Takes an edit back or makes it again, and says what happened.
    fn step(&mut self, direction: Direction) -> String {
        if !self.accepts {
            return "Rejected, cells kept".into();
        }
        let (proposal, done) = match direction {
            Direction::Undo => (self.history.undo(&self.orders), "Undone"),
            Direction::Redo => (self.history.redo(&self.orders), "Redone"),
        };
        match proposal {
            Ok(proposal) => {
                if self.history.accept(&proposal) == Applied::Accepted {
                    let changes = &proposal.changes;
                    changes.iter().for_each(|change| self.orders.apply(change));
                    let _ = self.grid.refresh(&self.orders);
                }
                format!("{done}, cells changed: {}", proposal.changes.len())
            }
            Err(Blocked::Empty) => "No edit left in this direction".into(),
            Err(Blocked::Changed(cells)) => {
                format!("Not possible, cells changed since: {}", cells.len())
            }
        }
    }
}

fn grid(s: &Gallery) -> &DataGridState {
    &s.parts.grid
}

fn grid_mut(s: &mut Gallery) -> &mut DataGridState {
    &mut s.parts.grid
}

fn orders(s: &Gallery) -> &Orders {
    &s.parts.orders
}

fn orders_reported(s: &mut Gallery, event: DataGridEvent, _: &mut rune::Tx) {
    s.parts.grid_event(&event);
}

/// The grid of the page `data-grid`, which the page draws and the root pastes into.
fn orders_table() -> DataGrid<Gallery, Orders> {
    DataGrid::new("Orders", grid, grid_mut, orders).on_event(orders_reported)
}

/// The orders as cards.
pub(super) fn cards(state: &Gallery, k: &Kit) -> El {
    orders_table().cards(true).build(state, k)
}

/// Hands a paste of the window to the grid of the page.
pub fn paste(state: &mut Gallery, text: &str, tx: &mut rune::Tx) {
    orders_table().take_paste(state, text, tx);
}

/// The filters and the columns beside a grid.
pub(super) fn side(k: &Kit, [filters, columns]: [El; 2]) -> El {
    let blocks = [
        layout::block(k, "Filters", filters),
        layout::block(k, "Columns", columns),
    ];
    layout::side(k, "grid-side", blocks)
}

/// The page `data-grid`.
pub fn grid_page(state: &Gallery, k: &Kit) -> El {
    let report = orders_reported;
    let grouped = !state.parts.grid.config().group.is_empty();
    let controls = [
        Checkbox::new(state.parts.accepts)
            .label("Host accepts changes")
            .on_toggle(|s: &mut Gallery| s.parts.accepts = !s.parts.accepts)
            .build(k)
            .key("orders/accepts"),
        Button::new(if grouped {
            "Remove groups"
        } else {
            "Group by city"
        })
        .press_on_return(true)
        .on_press(move |s: &mut Gallery| {
            let group = if grouped {
                Vec::new()
            } else {
                vec![Id::new("city")]
            };
            let config = ViewConfig {
                group,
                ..s.parts.grid.config().clone()
            };
            let parts = &mut *s.parts;
            if parts.grid.set_config(config).is_ok() {
                let _ = parts.grid.refresh(&parts.orders);
            }
        })
        .build(k)
        .key("orders/group"),
    ];
    let said = layout::status(k, "orders/said", &state.parts.said);
    let filters = FilterBar::new(grid, grid_mut, orders)
        .values_of([Id::new("city")])
        .export(Delimiter::Csv)
        .on_event(report)
        .build(state, k);
    let columns = ColumnManager::new(grid, grid_mut, orders)
        .on_event(report)
        .build(state, k);
    let pending: BTreeSet<Id> = [Id::new("2")].into();
    let table = orders_table().pending(pending);
    layout::told(
        k,
        Some(layout::controls(k, controls)),
        said,
        layout::card(k, table.cards(phone::compact(k).on).build(state, k)),
        Some(side(k, [filters, columns])),
    )
}

fn document_mut(s: &mut Gallery) -> &mut DocumentState {
    &mut s.parts.document
}

/// The page `documents`.
pub fn document_page(state: &Gallery, k: &Kit) -> El {
    let document = &state.parts.document;
    let blocks = embed_views(|s: &Gallery| &s.parts.document, document_mut);
    let view = DocumentView::new()
        .blocks(blocks)
        .on_event(|s: &mut Gallery, event, _| {
            let DocumentEvent::Link(target) = event else {
                return;
            };
            s.parts.linked = format!("The application was asked to open: {target:?}");
        });
    let outline = DocumentOutline::new(document_mut).build(document, k);
    let main = col()
        .grow(1.0)
        .min_w(0.0)
        .shrink()
        .min_h(0.0)
        .self_stretch()
        .gap(space::of(k).related)
        .child(DocumentSearch::new(document_mut).build_in(
            document,
            k,
            &mut state.layers.borrow_mut(),
        ));
    let linked = layout::status(k, "document/linked", &state.parts.linked);
    let view = view.build(document, k);
    let text = written::editor(
        state,
        k,
        ("document/source", COLUMN_ROWS),
        &state.parts.markdown,
        |g| Some(&mut g.parts.markdown),
        |g| {
            let parts: &mut Parts = &mut g.parts;
            written::show(&mut parts.markdown.draft, &mut parts.document);
        },
    );
    if phone::compact(k).on {
        // The document has no room beside its contents, nor below more lines than needed.
        let main = main.child(view).child(linked);
        let side = col().gap(space::of(k).section).child(outline).child(text);
        return layout::beside(k, "Contents and text", main, Some(side));
    }
    let main = main.child(linked).child(layout::card(k, view));
    row()
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .gap(space::of(k).section)
        .items_stretch()
        .children([
            main,
            written::column(
                k,
                "document/side",
                [layout::block(k, "Contents", outline), text],
            ),
        ])
}
