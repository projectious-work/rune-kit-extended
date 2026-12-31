//! The page `pivot` (`pivot-tables@v3`): made-up orders, totalled by the fields that the user puts
//! on rows and columns, beside the lists of those fields.

use rune::{El, Tx, col};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::grid::{CellValue, Measure, PivotAggregate, PivotField, PivotLayout};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::grid::{PivotEvent, PivotFields, PivotState, PivotView};

use super::parts::{Orders, columns};
use super::{Gallery, layout, phone};

/// How many orders the pivot totals.
const ORDERS: u64 = 5_000;
/// The width of the field lists.
const FIELDS: f32 = 300.0;

/// The state of the page.
pub struct Totals {
    orders: Orders,
    pivot: PivotState,
    said: String,
}

impl Totals {
    /// The orders by city and customer, paid and unpaid. `None` would be a mistake in this file.
    pub fn new() -> Option<Totals> {
        let measure = |column: &str, aggregate| Measure {
            column: Id::new(column),
            aggregate,
        };
        let layout = PivotLayout {
            rows: vec![PivotField::new("city"), PivotField::new("customer")],
            columns: vec![PivotField::new("paid")],
            measures: vec![
                measure("amount", PivotAggregate::Sum),
                measure("pieces", PivotAggregate::Sum),
            ],
            ..PivotLayout::default()
        };
        let orders = Orders::with(ORDERS);
        let mut pivot = PivotState::new("pivot", columns());
        pivot.set_layout(layout, &orders).ok()?;
        Some(Totals {
            orders,
            pivot,
            said: "Drag a field to another list, or use its menu.".into(),
        })
    }

    fn event(&mut self, event: &PivotEvent) {
        self.said = match event {
            PivotEvent::LayoutChanged(layout) => format!(
                "Fields on rows: {}, on columns: {}, values: {}",
                layout.rows.len(),
                layout.columns.len(),
                layout.measures.len()
            ),
            PivotEvent::FoldChanged { rows, columns } => {
                format!("Folded members: {}", rows.len() + columns.len())
            }
            PivotEvent::Drill { target, rows } => {
                let members = target.rows.iter().chain(&target.columns);
                let names: Vec<String> = members.map(|(_, value)| name(value)).collect();
                let of = if names.is_empty() {
                    "the total".into()
                } else {
                    names.join(", ")
                };
                format!("Orders behind {of}: {}", rows.len())
            }
            PivotEvent::FieldsShown(true) => "The fields are shown.".into(),
            PivotEvent::FieldsShown(false) => "The fields are folded away.".into(),
            // The cursor, and what a later version adds.
            _ => return,
        };
    }
}

/// A member in the words of the page.
fn name(value: &CellValue) -> String {
    match value {
        CellValue::Text(text) => text.clone(),
        CellValue::Boolean(true) => "paid".into(),
        CellValue::Boolean(false) => "not paid".into(),
        CellValue::Missing => "unknown".into(),
        other => format!("{other:?}"),
    }
}

/// The state of the page. The page asks only while the pivot is there.
fn own(g: &Gallery) -> &Totals {
    g.totals.as_ref().unwrap_or_else(|| unreachable!())
}

fn own_mut(g: &mut Gallery) -> &mut Totals {
    g.totals.as_mut().unwrap_or_else(|| unreachable!())
}

fn reported(g: &mut Gallery, event: PivotEvent, _: &mut Tx) {
    own_mut(g).event(&event);
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> El {
    let Some(totals) = &state.totals else {
        return col();
    };
    let table = PivotView::new(
        "Orders",
        |g| &own(g).pivot,
        |g| &mut own_mut(g).pivot,
        |g| &own(g).orders,
    )
    .on_event(reported)
    .shared_rows(true)
    .build(state, k);
    // On a phone the page shows either the table or the lists.
    let folds = !phone::compact(k).on;
    let fields = PivotFields::new(
        |g| &own(g).pivot,
        |g| &mut own_mut(g).pivot,
        |g| &own(g).orders,
    )
    .on_event(reported)
    .foldable(folds)
    .build(state, k);
    let said = layout::status(k, "pivot/said", &totals.said);
    let side = if folds && !totals.pivot.fields_shown() {
        col().key("pivot/side").child(fields)
    } else {
        layout::side(k, "pivot/side", [fields]).w(FIELDS)
    };
    layout::told(k, None, said, layout::card(k, table), Some(side))
}
