//! The table in the place of the plot, of which only the rows in view are built (`CHT-013`,
//! `CHT-043`).

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, GrowthSpec, Key, ScrollSpec, Tx, col, row, text};
use rune_kit::Kit;

use super::link::Link;
use super::state::ChartState;
use crate::model::base::effort::{self, RowTexts};
use crate::model::chart::ChartCell;
use crate::view::messages::{ChartMessages, Messages};
use crate::view::patterns::columns::{COLUMN, Edge, Widths};
use crate::view::render::measure;
use crate::view::tokens::{caption, measures};

/// What a cell shows where the series has no sample.
const DASH: &str = "–";

/// The most width that a column takes by itself. A longer text must not push the others out of sight.
const WIDEST: f32 = 220.0;
/// How many of the first rows say how wide the columns have to be at least, and how many of the
/// others, because numbers may grow.
const MEASURED: [usize; 2] = [20, 10];

/// What a cell says and what it shows.
pub(in crate::view) type Said = (String, String);

/// The table in the place of a plot: the titles above the rows, of which only those in view are built.
/// The user changes the widths of its columns (`table-columns`).
pub(in crate::view) struct Sheet<'t, S, T, C> {
    /// The key of the chart.
    pub(in crate::view) key: &'t str,
    pub(in crate::view) label: String,
    pub(in crate::view) titles: Vec<String>,
    pub(in crate::view) count: usize,
    /// The height of a row.
    pub(in crate::view) row: f32,
    pub(in crate::view) get: Rc<dyn Fn(&S) -> &T>,
    pub(in crate::view) get_mut: Rc<dyn Fn(&mut S) -> &mut T>,
    pub(in crate::view) widths: fn(&T) -> &Widths,
    pub(in crate::view) widths_mut: fn(&mut T) -> &mut Widths,
    /// The cells of a row. A row that is no longer there has none.
    pub(in crate::view) cells: C,
}

impl<S: 'static, T: 'static, C: Fn(&T, usize) -> Vec<Said> + 'static> Sheet<'_, S, T, C> {
    /// The element. It scrolls sideways where the columns have no room.
    pub(in crate::view) fn build(self, state: &T, kit: &Kit) -> El {
        let layout = measures(kit);
        let least: Rc<[f32]> = self.least(state, kit).into();
        let widths = (self.widths)(state);
        let kept = widths.kept(least.len());
        let wide = kept.unwrap_or(&least).iter().sum::<f32>();
        let header = row()
            .key(format!("{}/table/header", self.key))
            .role("row")
            .w_full()
            .h(layout.size.row)
            .items_center()
            .border_sides([0.0, 0.0, layout.shape.line, 0.0], kit.c.border_muted)
            .children((0..least.len()).map(|at| self.head(widths, at, &least, kit)));
        let (rows, keys) = (self.key.to_owned(), self.key.to_owned());
        let (height, of) = (self.row, kit.clone());
        let (get, widths, cells) = (self.get, self.widths, self.cells);
        let line = move |s: &S, at: usize| {
            let state = get(s);
            let kept = widths(state).kept(least.len());
            let mut texts = RowTexts::new();
            let values = cells(state, at).into_iter().enumerate();
            let values = values.map(|(i, (name, shown))| {
                // The name for assistive technology stays whole.
                let short = texts.next(&shown).into_owned();
                let place = cell(&of, "cell", name, (short, shown), i == 0);
                placed(place, kept, &least, i)
            });
            row()
                .key(format!("{keys}/table/row/{at}"))
                .role("row")
                .w_full()
                .h(height)
                .items_center()
                .children(values.collect::<Vec<_>>())
        };
        let lines = col()
            .role("rowgroup")
            .w_full()
            .growth(GrowthSpec::default())
            .virtual_rows(
                self.count,
                height,
                move |_: &S, i| format!("{rows}/table/row/{i}").into(),
                line,
            );
        let body = col()
            .key(format!("{}/table/rows", self.key))
            .grow(1.0)
            .min_h(0.0)
            .self_stretch()
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .scroll_edge_fade(layout.space.section)
            .child(lines);
        let table = col()
            .key(format!("{}/table", self.key))
            .role("table")
            .label(self.label)
            .grow(1.0)
            .self_stretch()
            .min_h(0.0)
            .min_w(wide)
            .children([header, body]);
        row()
            .key(format!("{}/table/across", self.key))
            .grow(1.0)
            .self_stretch()
            .min_w(0.0)
            .min_h(0.0)
            .scroll_x()
            .scroll_edge_fade(layout.space.section)
            .child(table)
    }

    /// The title of a column with the edge that changes its width.
    fn head(&self, widths: &Widths, at: usize, least: &Rc<[f32]>, kit: &Kit) -> El {
        let title = &self.titles[at];
        let short = effort::name(title).into_owned();
        let edge = Edge {
            key: format!("{}/table/edge/{at}", self.key),
            label: &short,
            width: widths.now(at, least[at]),
            range: COLUMN,
            ink: kit.c.border_muted,
        };
        let (get_mut, widths_mut) = (Rc::clone(&self.get_mut), self.widths_mut);
        let (lays, count, of_all) = (Rc::clone(&get_mut), least.len(), Rc::clone(least));
        let edge = edge.build(kit, move |s: &mut S, what, _| {
            widths_mut(get_mut(s)).change(at, what, &of_all);
        });
        let whole = title.clone();
        let place = cell(kit, "columnheader", whole.clone(), (short, whole), at == 0)
            .key(format!("{}/table/column/{at}", self.key))
            .h_full()
            .items_center()
            .child(edge)
            .on_layout_tx(move |s: &mut S, [_, _, width, _], tx| {
                // The edge tells the width, which changes with the room of the table.
                if !widths_mut(lays(s)).lay(at, count, width) {
                    tx.live_only();
                }
            });
        placed(place, widths.kept(least.len()), least, at)
    }

    /// The width that each column needs for its title and its first values.
    fn least(&self, state: &T, kit: &Kit) -> Vec<f32> {
        let mut out: Vec<f32> = self
            .titles
            .iter()
            .map(|title| measure(kit, &effort::name(title)).0)
            .collect();
        for at in measured(self.count) {
            let mut texts = RowTexts::new();
            for (most, (_, shown)) in out.iter_mut().zip((self.cells)(state, at)) {
                // What is longer gets no more room anyway, and measuring it takes time.
                if *most < WIDEST {
                    *most = most.max(measure(kit, &texts.next(&shown)).0);
                }
            }
        }
        let around = 2.0 * measures(kit).space.related;
        out.iter()
            .map(|w| (w.ceil().min(WIDEST) + around).max(COLUMN[0]))
            .collect()
    }
}

/// The rows that are measured: the first, and some up to the last.
fn measured(count: usize) -> impl Iterator<Item = usize> {
    let [first, more] = MEASURED;
    let rest = count.saturating_sub(first);
    let some = rest.min(more);
    let others = (1..=some).map(move |at| first + rest * at / some - 1);
    (0..count.min(first)).chain(others)
}

/// The keys that scroll the table of the chart `key`.
pub(in crate::view) fn scroll_table(key: &str, row: f32, pressed: &Key, tx: &mut Tx) -> bool {
    let rows = format!("{key}/table/rows");
    let across = || format!("{key}/table/across");
    let row = f64::from(row);
    match pressed {
        Key::Up => tx.scroll_by_f64(rows, None, Some(-row)),
        Key::Down => tx.scroll_by_f64(rows, None, Some(row)),
        Key::Left => tx.scroll_by_f64(across(), Some(-2.0 * row), None),
        Key::Right => tx.scroll_by_f64(across(), Some(2.0 * row), None),
        Key::PageUp => tx.scroll_page(rows, -1),
        Key::PageDown => tx.scroll_page(rows, 1),
        Key::Home => tx.scroll_to(rows, 0.0, 0.0),
        Key::End => tx.scroll_to(rows, 0.0, f32::MAX),
        _ => return false,
    }
    true
}

/// A cell with the width of its column: the one that it keeps, or a share of the room.
fn placed(cell: El, kept: Option<&[f32]>, least: &[f32], at: usize) -> El {
    match kept.and_then(|kept| kept.get(at)) {
        Some(&width) => cell.w(width).min_w(width).max_w(width),
        None => cell
            .flex_basis(0.0)
            .grow(1.0)
            .min_w(least.get(at).copied().unwrap_or(0.0)),
    }
}

/// A cell that shows the beginning of its text where the column is narrow, and then all of it as a hint.
fn cell(
    kit: &Kit,
    role: &'static str,
    name: String,
    (shown, whole): (String, String),
    first: bool,
) -> El {
    let ink = if role == "columnheader" {
        kit.c.text_muted
    } else {
        kit.c.text_base
    };
    let content = text(shown)
        .readable(kit)
        .font(caption(kit))
        .color(ink)
        .truncate()
        .min_w(0.0)
        .shrink()
        .help_when_truncated(effort::name(&whole))
        .a11y_hidden();
    let place = row().px(measures(kit).space.related);
    let place = if first { place } else { place.justify_end() };
    place.role(role).label(name).child(content)
}

fn titles(state: &ChartState, kit: &Kit) -> Vec<String> {
    let messages = kit.ext::<Messages>();
    let spec = state.spec();
    let x = &spec.x().title;
    let x = if x.is_empty() { &messages.chart_x } else { x };
    let titles = state.table().columns().iter().filter_map(|id| {
        let series = spec.all_series().iter().find(|s| &s.id == id)?;
        Some(series.title.clone())
    });
    std::iter::once(x.clone()).chain(titles).collect()
}

fn cells<S>(link: &Link<S>, state: &ChartState, kit: &Kit, at: usize) -> Vec<Said> {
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
    cells
}

/// The table of the chart.
pub(super) fn table<S: 'static>(link: &Link<S>, state: &ChartState, kit: &Kit) -> El {
    let (of_rows, kit_of_rows) = (link.clone(), kit.clone());
    Sheet {
        key: &state.key,
        label: state.spec().title().to_string(),
        titles: titles(state, kit),
        count: state.table().len(),
        row: link.row,
        get: Rc::clone(&link.get),
        get_mut: Rc::clone(&link.get_mut),
        widths: |state| &state.widths,
        widths_mut: |state| &mut state.widths,
        cells: move |state: &ChartState, at| cells(&of_rows, state, &kit_of_rows, at),
    }
    .build(state, kit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tcw003_the_last_row_is_measured_too() {
        let rows = |count| measured(count).collect::<Vec<_>>();
        assert_eq!(rows(3), [0, 1, 2]);
        assert_eq!(rows(22)[18..], [18, 19, 20, 21]);
        let many = rows(1_000);
        assert_eq!((many.len(), many[19], many[29]), (30, 19, 999));
        assert!(many.is_sorted_by(|a, b| a < b));
    }
}
