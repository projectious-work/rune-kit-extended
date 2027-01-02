//! The page `delivery`: burn-down, burn-up, cumulative flow, cycle time and throughput of a made-up
//! team (`delivery-charts@v1`). The records are computed here and the same on every run. The user can
//! change them in a table beside each chart (`edit-beside@v1`); charts of the same records share them.

use rune::{El, Tx, col};
use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::chart::{
    Audit, ChartSpec, Delivery, DeliveryRange, Grain, Measure, PERCENTILES, WorkItem,
};
use rune_kit_extended::model::grid::{CellValue, Editor, EntryTable};
use rune_kit_extended::model::time::{Date, WorkCalendar};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{
    ChartState, ChartView, FlowChart, FlowEvent, FlowState, burn_down_spec, burn_up_spec,
    cycle_time_spec, delivery_notes, throughput_spec,
};
use rune_kit_extended::view::grid::{EntryEditor, EntryState};
use rune_kit_extended::view::messages::Messages;

use super::patterns::{note, words};
use super::values::{self, Row, cell, column, different, refused, rows};
use super::{Gallery, export, layout, space};

const HEIGHT: f32 = 380.0;

/// The charts of the page.
pub struct DeliveryCharts {
    /// Burn-down, burn-up, cycle time and throughput. On the heap one by one, as all that is large for the
    /// stack of a debug build.
    lines: Box<[ChartState; 4]>,
    flow: FlowState,
    /// The table beside each chart, in the order of the page: burn-down, burn-up, cycle time,
    /// throughput and flow. Those of the same records hold the same rows.
    values: Vec<EntryState>,
    /// What the records of the sprint left out, and why.
    audit: Audit,
    said: String,
}

/// A day of 2026, counted from Monday, 5 January.
fn day(n: i64) -> Option<Date> {
    Date::from_day_number(Date::new(2026, 1, 5)?.day_number() + n)
}

/// A part of 1 that looks random and is the same on every run.
fn part(i: u32, factor: f64) -> i64 {
    ((f64::from(i + 1) * factor).fract() * 100.0) as i64
}

/// A sprint of two weeks, the last of the quarter's ten: work is added, one item is removed, one
/// was opened again and the days of one record contradict each other.
fn sprint_work() -> Option<Vec<WorkItem>> {
    // Day 56 is the Monday on which the sprint starts.
    let at = |n: i64| day(56 + n);
    let item = |i: u32, created: i64| Some(WorkItem::new(Id::new(format!("S-{i}")), at(created)?));
    let mut items = Vec::new();
    for i in 0..18_u32 {
        let start = i64::from(i / 2);
        let mut work = item(i, -3)?;
        if i < 15 {
            work = work.started(at(start)?);
        }
        if i < 12 {
            work = work.finished(at(start + 1 + part(i, 0.618_034) % 4)?);
        }
        items.push(work);
    }
    items.push(item(18, 3)?.started(at(4)?).finished(at(8)?));
    items.push(item(19, 7)?);
    items.push(item(20, 7)?.reopened().started(at(7)?));
    items.push(item(21, -3)?.removed(at(4)?));
    items.push(item(22, 3)?.finished(at(1)?));
    Some(items)
}

/// Ten weeks of work. Nothing was finished in the sixth week.
fn quarter_work() -> Option<Vec<WorkItem>> {
    let mut items = Vec::new();
    for i in 0..110_u32 {
        let created = i64::from(i) * 3 / 5;
        let id = Id::new(format!("W-{i}"));
        let mut work = WorkItem::new(id, day(created)?);
        let start = created + 1 + part(i, 0.754_878) % 6;
        if start <= 67 {
            work = work.started(day(start)?);
            let mut done = start + 1 + part(i, 0.569_84).pow(2) / 600;
            if (35..42).contains(&done) {
                done += 7;
            }
            if done <= 67 {
                work = work.finished(day(done)?);
            }
        }
        items.push(work);
    }
    Some(items)
}

/// The days that the charts of these records show.
fn range([from, to, as_of]: [i64; 3]) -> Option<DeliveryRange> {
    Some(DeliveryRange {
        from: day(from)?,
        to: day(to)?,
        as_of: day(as_of)?,
    })
}

const SPRINT: [i64; 3] = [56, 67, 65];
const QUARTER: [i64; 3] = [0, 67, 67];

fn table(key: &str, items: &[WorkItem]) -> Result<EntryState, ModelError> {
    let date = |id, title| column(id, title, 104.0, Editor::Date);
    let columns = vec![
        column("item", "Item", 70.0, Editor::Text),
        date("created", "Created"),
        date("started", "Started"),
        date("finished", "Finished"),
        date("removed", "Removed"),
        column("reopened", "Opened again", 120.0, Editor::Boolean),
    ];
    let rows = items.iter().map(|item| {
        vec![
            CellValue::Text(item.id.as_str().into()),
            CellValue::Date(item.created),
            cell(item.started, CellValue::Date),
            cell(item.finished, CellValue::Date),
            cell(item.removed, CellValue::Date),
            cell(item.reopened.then_some(true), CellValue::Boolean),
        ]
    });
    values::table(key, columns, rows.collect())
}

fn item(row: Row) -> Result<WorkItem, String> {
    let name = row.needs(row.text(0), "The item")?;
    let created = row.needs(row.date(1), "The day on which it was created")?;
    let mut work = WorkItem::new(Id::new(name), created);
    work.started = row.date(2);
    work.finished = row.date(3);
    work.removed = row.date(4);
    work.reopened = row.is_true(5);
    Ok(work)
}

/// The work of a table. A record whose days contradict each other is left out and named below the
/// burn-down (`DLV-044`).
fn delivery(values: &EntryTable, days: [i64; 3]) -> Result<Delivery, String> {
    different(rows(values))?;
    let items: Vec<WorkItem> = rows(values).map(item).collect::<Result<_, _>>()?;
    let range = range(days).ok_or_else(String::new)?;
    Delivery::new(&items, range, Measure::Items).map_err(|e| refused(&e))
}

fn burn_specs(sprint: &Delivery) -> [ChartSpec; 2] {
    let words = Messages::default();
    let burn = sprint.burn(&WorkCalendar::default());
    [
        burn_down_spec("Sprint burn-down", &burn, Measure::Items, &words),
        burn_up_spec("Sprint burn-up", &burn, Measure::Items, &words),
    ]
}

fn quarter_specs(quarter: &Delivery) -> Result<[ChartSpec; 2], ModelError> {
    let words = Messages::default();
    let times = quarter.cycle_times(&PERCENTILES.map(f64::from))?;
    let weeks = quarter.throughput(Grain::Week);
    Ok([
        cycle_time_spec("Cycle time", &times, &words),
        throughput_spec("Finished per week", &weeks, Measure::Items, &words),
    ])
}

impl DeliveryCharts {
    /// The charts as the page first shows them. Their data are fixed; an error would be one of
    /// this file, which the tests of the page would show.
    pub fn new() -> Option<DeliveryCharts> {
        let (sprint, quarter) = (sprint_work()?, quarter_work()?);
        let mut values = Vec::with_capacity(5);
        for (key, work) in [
            ("delivery-burn-down-values", &sprint),
            ("delivery-burn-up-values", &sprint),
            ("delivery-cycle-values", &quarter),
            ("delivery-throughput-values", &quarter),
            ("delivery-flow-values", &quarter),
        ] {
            values.push(table(key, work).ok()?);
        }
        let sprint = delivery(values[0].table(), SPRINT).ok()?;
        let quarter = delivery(values[2].table(), QUARTER).ok()?;
        let [down, up] = burn_specs(&sprint);
        let [cycle, weeks] = quarter_specs(&quarter).ok()?;
        let mut lines = Vec::with_capacity(4);
        for (key, spec) in [
            ("delivery-burn-down", down),
            ("delivery-burn-up", up),
            ("delivery-cycle", cycle),
            ("delivery-throughput", weeks),
        ] {
            lines.push(ChartState::new(key, spec).ok()?);
        }
        Some(DeliveryCharts {
            lines: lines.try_into().ok()?,
            flow: FlowState::new("delivery-flow", quarter.flow()).ok()?,
            values,
            audit: sprint.audit().clone(),
            said: "Choose a day with Enter; T shows the table.".into(),
        })
    }

    /// Draws all charts of the records that the user changed in the table at `at`, and shows the same
    /// rows and steps in the tables of the others.
    fn draw(&mut self, at: usize) {
        let same = if at < 2 { 0..2 } else { 2..5 };
        let table = self.values[at].table().clone();
        let mistake = if at < 2 {
            self.draw_sprint(&table)
        } else {
            self.draw_quarter(&table)
        };
        for other in same {
            if other != at {
                self.values[other].change(|own| own.clone_from(&table));
            }
            self.values[other].set_mistake(mistake.clone());
        }
    }

    fn draw_sprint(&mut self, table: &EntryTable) -> Option<String> {
        let sprint = match delivery(table, SPRINT) {
            Ok(sprint) => sprint,
            Err(mistake) => return Some(mistake),
        };
        let [down, up] = burn_specs(&sprint);
        let [chart, second, ..] = &mut *self.lines;
        let mistake = values::draw(chart, Ok(down)).or(values::draw(second, Ok(up)));
        if mistake.is_none() {
            self.audit = sprint.audit().clone();
        }
        mistake
    }

    fn draw_quarter(&mut self, table: &EntryTable) -> Option<String> {
        let quarter = delivery(table, QUARTER);
        let specs = quarter.and_then(|quarter| {
            let specs = quarter_specs(&quarter).map_err(|e| refused(&e))?;
            let flow = self.flow.set_days(quarter.flow());
            flow.map_err(|e| refused(&e)).map(|()| specs)
        });
        let [cycle, weeks] = match specs {
            Ok(specs) => specs,
            Err(mistake) => return Some(mistake),
        };
        let [.., first, second] = &mut *self.lines;
        values::draw(first, Ok(cycle)).or(values::draw(second, Ok(weeks)))
    }
}

/// The state of the page. The page asks only while the charts are there.
fn own(g: &Gallery) -> &DeliveryCharts {
    g.delivery.as_ref().unwrap_or_else(|| unreachable!())
}

fn own_mut(g: &mut Gallery) -> &mut DeliveryCharts {
    g.delivery.as_mut().unwrap_or_else(|| unreachable!())
}

fn get<const N: usize>(g: &Gallery) -> &ChartState {
    &own(g).lines[N]
}

fn get_mut<const N: usize>(g: &mut Gallery) -> &mut ChartState {
    &mut own_mut(g).lines[N]
}

fn boxed(chart: El) -> El {
    col().h(HEIGHT).self_stretch().child(chart)
}

/// The table beside the chart at `N`.
fn editor<const N: usize>() -> EntryEditor<Gallery> {
    EntryEditor::new(
        "Work items",
        |g: &Gallery| &own(g).values[N],
        |g: &mut Gallery| &mut own_mut(g).values[N],
        |g: &mut Gallery, _| own_mut(g).draw(N),
    )
}

/// Hands a paste of the window to the table that has the focus.
pub fn paste(g: &mut Gallery, text: &str, tx: &mut Tx) {
    if g.delivery.is_some() {
        let _ = editor::<0>().take_paste(g, text, tx)
            || editor::<1>().take_paste(g, text, tx)
            || editor::<2>().take_paste(g, text, tx)
            || editor::<3>().take_paste(g, text, tx)
            || editor::<4>().take_paste(g, text, tx);
    }
}

/// The chart at `N`: burn-down, burn-up, cycle time or throughput.
fn chart<const N: usize>(state: &Gallery, k: &Kit) -> El {
    let chart = ChartView::new(get::<N>, get_mut::<N>).build(state, k);
    let key = format!("delivery/{N}");
    boxed(export::on(state, k, &key, get::<N>, chart))
}

/// The same with its table.
pub fn with_values<const N: usize>(state: &Gallery, k: &Kit) -> El {
    if state.delivery.is_none() {
        return col();
    }
    layout::with_values(k, chart::<N>(state, k), editor::<N>().build(state, k))
}

/// The burn-down with its table and what its records left out.
pub fn burn_down(state: &Gallery, k: &Kit) -> El {
    let Some(charts) = &state.delivery else {
        return col();
    };
    let chart = col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(chart::<0>(state, k))
        .child(delivery_notes("delivery/notes", &charts.audit, k));
    layout::with_values(k, chart, editor::<0>().build(state, k))
}

fn flow_reported(s: &mut Gallery, event: FlowEvent, _: &mut Tx) {
    own_mut(s).said = match event {
        FlowEvent::Activated(day) => format!("Chosen day: {day}"),
        FlowEvent::TableToggled(true) => "Table shown".into(),
        FlowEvent::TableToggled(false) => "Chart shown".into(),
        // Also what a later version adds.
        _ => return,
    };
}

/// The cumulative flow.
pub fn flow(state: &Gallery, k: &Kit) -> El {
    let Some(charts) = &state.delivery else {
        return col();
    };
    let flow = FlowChart::new(|g| &own(g).flow, |g| &mut own_mut(g).flow)
        .on_event(flow_reported)
        .build(state, k);
    let flow = export::on(state, k, "delivery/flow", |g| &own(g).flow, flow);
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(words(
            k,
            "Ten weeks: work that waits, is in progress and is done.",
        ))
        .child(layout::with_values(
            k,
            boxed(flow),
            editor::<4>().build(state, k),
        ))
        .child(note(k, "delivery/said", &charts.said))
}
