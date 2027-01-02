//! The table in the place of the plot, of which only the rows in view are built (`CHT-013`,
//! `CHT-043`).

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, GrowthSpec, ScrollSpec, col, row, text};
use rune_kit::Kit;

use super::link::Link;
use super::state::ChartState;
use crate::model::base::effort::{self, RowTexts};
use crate::model::chart::ChartCell;
use crate::view::messages::{ChartMessages, Messages};
use crate::view::tokens::{caption, measures};

/// What a cell shows where the series has no sample.
const DASH: &str = "–";

fn cell(kit: &Kit, role: &'static str, name: String, shown: String, first: bool) -> El {
    let ink = if role == "columnheader" {
        kit.c.text_muted
    } else {
        kit.c.text_base
    };
    let content = text(shown)
        .readable(kit)
        .font(caption(kit))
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

/// The row of column headers.
pub(in crate::view) fn header_row(kit: &Kit, key: &str, titles: Vec<String>) -> El {
    let layout = measures(kit);
    let cells = titles.into_iter().enumerate().map(|(i, t)| {
        let shown = effort::name(&t).into_owned();
        cell(kit, "columnheader", t, shown, i == 0)
    });
    row()
        .key(format!("{key}/table/header"))
        .role("row")
        .w_full()
        .h(layout.size.row)
        .items_center()
        .border_sides([0.0, 0.0, layout.shape.line, 0.0], kit.c.border_muted)
        .children(cells.collect::<Vec<_>>())
}

/// A row of values, each with its name for assistive technology and what it shows.
pub(in crate::view) fn data_row(
    kit: &Kit,
    key: &str,
    at: usize,
    height: f32,
    values: Vec<(String, String)>,
) -> El {
    let mut texts = RowTexts::new();
    let cells = values.into_iter().enumerate().map(|(i, (name, shown))| {
        // The name for assistive technology stays whole.
        let shown = texts.next(&shown).into_owned();
        cell(kit, "cell", name, shown, i == 0)
    });
    row()
        .key(format!("{key}/table/row/{at}"))
        .role("row")
        .w_full()
        .h(height)
        .items_center()
        .children(cells.collect::<Vec<_>>())
}

/// The table: the headers above `count` rows, of which only those in view are built.
pub(in crate::view) fn frame<S: 'static>(
    key: &str,
    label: String,
    header: El,
    count: usize,
    height: f32,
    line: impl Fn(&S, usize) -> El + 'static,
) -> El {
    let keys = key.to_string();
    let rows = col()
        .role("rowgroup")
        .w_full()
        .growth(GrowthSpec::default())
        .virtual_rows(
            count,
            height,
            move |_: &S, i| format!("{keys}/table/row/{i}").into(),
            line,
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
        .label(label)
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .children([header, body])
}

fn header(state: &ChartState, kit: &Kit) -> El {
    let messages = kit.ext::<Messages>();
    let spec = state.spec();
    let x = &spec.x().title;
    let x = if x.is_empty() { &messages.chart_x } else { x };
    let titles = state.table().columns().iter().filter_map(|id| {
        let series = spec.all_series().iter().find(|s| &s.id == id)?;
        Some(series.title.clone())
    });
    let titles = std::iter::once(x.clone()).chain(titles).collect();
    header_row(kit, &state.key, titles)
}

fn line<S: 'static>(link: &Link<S>, state: &ChartState, kit: &Kit, at: usize) -> El {
    let messages = kit.ext::<Messages>();
    let more = kit.ext::<ChartMessages>();
    let table = state.table();
    let x = link.formats.x(state.spec(), table.x(at));
    let mut cells = vec![(x.clone(), x)];
    for (column, series) in table.columns().iter().enumerate() {
        cells.push(match table.cell(at, column) {
            ChartCell::Absent => (messages.chart_absent.clone(), DASH.to_string()),
            ChartCell::Missing => (
                messages.chart_missing.clone(),
                messages.chart_missing.clone(),
            ),
            ChartCell::Value(_) => {
                let all = state.spec().all_series();
                let number = all.iter().position(|s| &s.id == series);
                let at = number.zip(table.index(at, column));
                let value = at.map_or_else(String::new, |(n, i)| {
                    let words = (&*messages, &*more);
                    link.formats
                        .full(words, state.spec(), state.places(), [n, i])
                });
                (value.clone(), value)
            }
        });
    }
    data_row(kit, &state.key, at, link.row, cells)
}

/// The table of the chart.
pub(super) fn table<S: 'static>(link: &Link<S>, state: &ChartState, kit: &Kit) -> El {
    let get = Rc::clone(&link.get);
    let (of_rows, kit_of_rows) = (link.clone(), kit.clone());
    frame(
        &state.key,
        state.spec().title().to_string(),
        header(state, kit),
        state.table().len(),
        link.row,
        move |s: &S, i| line(&of_rows, get(s), &kit_of_rows, i),
    )
}
