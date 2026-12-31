//! The page `delivery`: burn-down, burn-up, cumulative flow, cycle time and throughput of a made-up
//! team (`delivery-charts@v1`). The records are computed here and the same on every run.

use rune::{El, col};
use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::chart::{
    Audit, Delivery, DeliveryRange, Grain, Measure, PERCENTILES, WorkItem,
};
use rune_kit_extended::model::time::{Date, WorkCalendar};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{
    ChartState, ChartView, FlowChart, FlowEvent, FlowState, burn_down_spec, burn_up_spec,
    cycle_time_spec, delivery_notes, throughput_spec,
};
use rune_kit_extended::view::messages::Messages;

use super::patterns::{note, words};
use super::{Gallery, export, space};

const HEIGHT: f32 = 380.0;

/// The charts of the page.
pub struct DeliveryCharts {
    /// Burn-down, burn-up, cycle time and throughput.
    lines: [ChartState; 4],
    flow: FlowState,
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
fn sprint() -> Option<Delivery> {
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
    let range = DeliveryRange {
        from: at(0)?,
        to: at(11)?,
        as_of: at(9)?,
    };
    Delivery::new(&items, range, Measure::Items).ok()
}

/// Ten weeks of work. Nothing was finished in the sixth week.
fn quarter() -> Option<Delivery> {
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
    let range = DeliveryRange {
        from: day(0)?,
        to: day(67)?,
        as_of: day(67)?,
    };
    Delivery::new(&items, range, Measure::Items).ok()
}

impl DeliveryCharts {
    /// The charts as the page first shows them. Their data are fixed; an error would be one of
    /// this file, which the tests of the page would show.
    pub fn new() -> Option<DeliveryCharts> {
        let (sprint, quarter) = (sprint()?, quarter()?);
        DeliveryCharts::of(&sprint, &quarter).ok()
    }

    fn of(sprint: &Delivery, quarter: &Delivery) -> Result<DeliveryCharts, ModelError> {
        let words = Messages::default();
        let burn = sprint.burn(&WorkCalendar::default());
        let times = quarter.cycle_times(&PERCENTILES.map(f64::from))?;
        let weeks = quarter.throughput(Grain::Week);
        let items = Measure::Items;
        let lines = [
            ChartState::new(
                "delivery-burn-down",
                burn_down_spec("Sprint burn-down", &burn, items, &words),
            )?,
            ChartState::new(
                "delivery-burn-up",
                burn_up_spec("Sprint burn-up", &burn, items, &words),
            )?,
            ChartState::new(
                "delivery-cycle",
                cycle_time_spec("Cycle time", &times, &words),
            )?,
            ChartState::new(
                "delivery-throughput",
                throughput_spec("Finished per week", &weeks, items, &words),
            )?,
        ];
        Ok(DeliveryCharts {
            lines,
            flow: FlowState::new("delivery-flow", quarter.flow())?,
            audit: sprint.audit().clone(),
            said: "Choose a day with Enter; T shows the table.".into(),
        })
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

/// The chart at `N`: burn-down, burn-up, cycle time or throughput.
pub fn chart<const N: usize>(state: &Gallery, k: &Kit) -> El {
    if state.delivery.is_none() {
        return col();
    }
    let chart = ChartView::new(get::<N>, get_mut::<N>).build(state, k);
    let key = format!("delivery/{N}");
    boxed(export::on(state, k, &key, get::<N>, chart))
}

/// The burn-down with what its records left out.
pub fn burn_down(state: &Gallery, k: &Kit) -> El {
    let Some(charts) = &state.delivery else {
        return col();
    };
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(chart::<0>(state, k))
        .child(delivery_notes("delivery/notes", &charts.audit, k))
}

fn flow_reported(s: &mut Gallery, event: FlowEvent, _: &mut rune::Tx) {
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
        .child(boxed(flow))
        .child(note(k, "delivery/said", &charts.said))
}
