//! The table in the place of the plot, of which only the rows in view are built (`CHT-013`,
//! `CHT-043`).

use rune::{El, GrowthSpec, ScrollSpec, col, row, text};
use rune_kit::Kit;

use super::link::Link;
use super::state::ChartState;
use crate::model::chart::ChartCell;
use crate::view::messages::Messages;
use crate::view::tokens::measures;

/// What a cell shows where the series has no sample.
const DASH: &str = "–";

fn cell(kit: &Kit, role: &'static str, name: String, shown: String, first: bool) -> El {
    let ink = if role == "columnheader" {
        kit.c.text_muted
    } else {
        kit.c.text_base
    };
    let content = text(shown)
        .font(kit.ty.small)
        .color(ink)
        .single_line()
        .a11y_hidden();
    let place = row()
        .flex_basis(0.0)
        .grow(1.0)
        .min_w(0.0)
        .px(measures(kit).space.related);
    let place = if first { place } else { place.justify_end() };
    place.role(role).label(name).child(content)
}

fn header(state: &ChartState, kit: &Kit) -> El {
    let layout = measures(kit);
    let messages = kit.ext::<Messages>();
    let spec = state.spec();
    let x = &spec.x().title;
    let x = if x.is_empty() { &messages.chart_x } else { x };
    let titles = state.table().columns().iter().filter_map(|id| {
        let series = spec.all_series().iter().find(|s| &s.id == id)?;
        Some(series.title.clone())
    });
    let cells = std::iter::once(x.clone())
        .chain(titles)
        .enumerate()
        .map(|(i, t)| cell(kit, "columnheader", t.clone(), t, i == 0));
    row()
        .key(format!("{}/table/header", state.key))
        .role("row")
        .w_full()
        .h(layout.size.row)
        .items_center()
        .border_sides([0.0, 0.0, layout.shape.line, 0.0], kit.c.border_muted)
        .children(cells.collect::<Vec<_>>())
}

fn line<S: 'static>(link: &Link<S>, state: &ChartState, kit: &Kit, at: usize) -> El {
    let messages = kit.ext::<Messages>();
    let table = state.table();
    let x = link.formats.x(state.spec(), table.x(at));
    let mut cells = vec![cell(kit, "cell", x.clone(), x, true)];
    for (column, series) in table.columns().iter().enumerate() {
        let (name, shown) = match table.cell(at, column) {
            ChartCell::Absent => (messages.chart_absent.clone(), DASH.to_string()),
            ChartCell::Missing => (
                messages.chart_missing.clone(),
                messages.chart_missing.clone(),
            ),
            ChartCell::Value(v) => {
                let value = link.formats.value(series, v);
                (value.clone(), value)
            }
        };
        cells.push(cell(kit, "cell", name, shown, false));
    }
    row()
        .key(format!("{}/table/row/{at}", state.key))
        .role("row")
        .w_full()
        .h(link.row)
        .items_center()
        .children(cells)
}

/// The table of the chart.
pub(super) fn table<S: 'static>(link: &Link<S>, state: &ChartState, kit: &Kit) -> El {
    let key = state.key.clone();
    let count = state.table().len();
    let get = link.get;
    let (of_rows, kit_of_rows) = (link.clone(), kit.clone());
    let keys = key.clone();
    let rows = col()
        .role("rowgroup")
        .w_full()
        .growth(GrowthSpec::default())
        .virtual_rows(
            count,
            link.row,
            move |_: &S, i| format!("{keys}/table/row/{i}").into(),
            move |s: &S, i| line(&of_rows, get(s), &kit_of_rows, i),
        );
    let body = col()
        .key(format!("{key}/table/rows"))
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(rows);
    col()
        .key(format!("{key}/table"))
        .role("table")
        .label(state.spec().title().to_string())
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .children([header(state, kit), body])
}
