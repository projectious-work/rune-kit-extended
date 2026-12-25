//! The fixed pivot of the story `grid.pivot.default`.

use rune::El;
use rune_kit::Kit;

use super::{PivotState, PivotView};
use crate::model::base::Id;
use crate::model::grid::{
    CellValue, ColumnSpec, Measure, PivotAggregate, PivotField, PivotLayout, RowSource,
};

struct Rows(Vec<(Id, [&'static str; 2], i64, i64)>);

impl RowSource for Rows {
    fn len(&self) -> usize {
        self.0.len()
    }
    fn id(&self, row: usize) -> &Id {
        &self.0[row].0
    }
    fn value(&self, row: usize, column: &Id) -> CellValue {
        let (_, places, year, amount) = &self.0[row];
        match column.as_str() {
            "region" => CellValue::Text(places[0].into()),
            "city" => CellValue::Text(places[1].into()),
            "year" => CellValue::Integer(*year),
            _ => CellValue::Integer(*amount),
        }
    }
}

struct Page {
    rows: Rows,
    pivot: PivotState,
}

/// A pivot of regions and cities by year, without input.
pub(in crate::view) fn story(kit: &Kit) -> El {
    let rows = [
        (["North", "Bonn"], 2025, 120),
        (["North", "Kiel"], 2026, 80),
        (["South", "Ulm"], 2025, 200),
    ];
    let rows = rows.iter().enumerate();
    let rows = Rows(
        rows.map(|(at, &(places, year, amount))| (Id::new(at.to_string()), places, year, amount))
            .collect(),
    );
    let columns = [
        ("region", "Region"),
        ("city", "City"),
        ("year", "Year"),
        ("amount", "Amount"),
    ];
    let columns = columns.map(|(id, title)| ColumnSpec {
        id: Id::new(id),
        title: title.into(),
        width: 0.0,
        editor: None,
        aggregate: None,
    });
    let layout = PivotLayout {
        rows: vec![PivotField::new("region"), PivotField::new("city")],
        columns: vec![PivotField::new("year")],
        measures: vec![Measure {
            column: Id::new("amount"),
            aggregate: PivotAggregate::Sum,
        }],
        ..PivotLayout::default()
    };
    let mut pivot = PivotState::new("story-pivot", columns.to_vec());
    // The rows and the layout are fixed and valid; a failure shows as an empty pivot.
    let _ = pivot.set_layout(layout, &rows);
    let page = Page { rows, pivot };
    let view = PivotView::new(
        "Pivot",
        |p: &Page| &p.pivot,
        |p: &mut Page| &mut p.pivot,
        |p: &Page| &p.rows,
    );
    let size = crate::view::tokens::measures(kit).size;
    rune::col()
        .w(size.reading)
        .h(size.row * 10.0)
        .child(view.inert().build(&page, kit))
}
