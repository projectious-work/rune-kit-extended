//! The overview, shared zoom, notes and the index chart without a window (`range-overview@v1`,
//! `chart-notes@v1`). It also writes pictures to `target/gallery/chart-tools/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "charts-core")]

mod chart_support;

use chart_support::{App, DAY, Stage, T0, axis, days, id, series};
use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::chart::{AxisKind, ChartSpec, Live, Mark, Series, Trend};
use rune_kit_extended::model::plot::{Sample, Window};
use rune_kit_extended::rune::{Key, col, row};
use rune_kit_extended::view::charts::{
    ChartEvent, ChartGroup, ChartNote, ChartState, ChartView, IndexChart, IndexEvent, IndexState,
    NoteMode,
};

type Page = Stage<ChartState, ChartEvent>;

fn spec() -> ChartSpec {
    let wave = |i: u32| {
        let t = f64::from(i);
        Some((60.0 + 18.0 * (t / 17.0).sin() + 6.0 * (t / 2.3).sin()).round())
    };
    ChartSpec::new(
        "Requests per day",
        axis("Day", AxisKind::Time),
        axis("Thousand", AxisKind::Linear),
    )
    .series(series("requests", Mark::Line, days(200, wave)))
}

fn page(state: ChartState) -> Page {
    Stage::new(state, |s, kit| {
        ChartView::new(|s: &App<ChartState, ChartEvent>| &s.chart, |s| &mut s.chart)
            .notes(NoteMode::Edit)
            .on_event(|s, event, _| s.events.push(event))
            .build(s, kit)
    })
}

fn state() -> ChartState {
    ChartState::new("chart", spec()).unwrap()
}

fn with_overview() -> Page {
    let mut state = state();
    assert!(state.set_overview(true));
    page(state)
}

fn note(name: &str, day: f64, text: &str) -> ChartNote {
    ChartNote {
        id: id(name),
        series: id("requests"),
        x: T0 + day * DAY,
        text: text.into(),
    }
}

fn courses() -> ChartSpec {
    let course = |name: &str, base: f64, slope: f64| {
        let at = move |i: u32| {
            let t = f64::from(i);
            Some(base * (1.0 + slope * t / 100.0 + 0.04 * (t / 7.0 + base).sin()))
        };
        series(name, Mark::Line, days(120, at))
    };
    ChartSpec::new(
        "Growth since the start",
        axis("Day", AxisKind::Time),
        axis("Change", AxisKind::Linear),
    )
    .series(course("north", 40.0, 0.3))
    .series(course("south", 900.0, 0.1))
    .series(course("west", 7.0, -0.12))
}

fn index_page() -> Stage<IndexState, IndexEvent> {
    let state = IndexState::new("index", courses(), T0 + 30.0 * DAY, "Start").unwrap();
    Stage::new(state, |s, kit| {
        IndexChart::new(|s: &App<IndexState, IndexEvent>| &s.chart, |s| &mut s.chart)
            .on_event(|s, event, _| s.events.push(event))
            .build(s, kit)
    })
}

fn group() -> Stage<ChartGroup, (usize, ChartEvent)> {
    let one = |key: &str, title: &str, count: u32, height: f64| {
        let at = move |i: u32| Some((height * (1.5 + (f64::from(i) / 9.0).sin())).round());
        let spec = ChartSpec::new(title, axis("", AxisKind::Time), axis("", AxisKind::Linear))
            .series(series("a", Mark::Area, days(count, at)));
        ChartState::new(key, spec).unwrap()
    };
    let charts = vec![
        one("load", "Processor load", 90, 40.0),
        one("memory", "Memory", 60, 12.0),
    ];
    Stage::new(ChartGroup::new(charts).unwrap(), |s, kit| {
        let chart = |i: usize| {
            ChartGroup::view(
                |s: &App<ChartGroup, (usize, ChartEvent)>| &s.chart,
                |s| &mut s.chart,
                i,
            )
            .on_event(move |s, event, _| s.events.push((i, event)))
            .build(s, kit)
        };
        let half = |i| {
            let boxed = col().w_full().h_full().child(chart(i));
            row().w_full().grow(1.0).min_h(0.0).child(boxed)
        };
        col()
            .w_full()
            .h_full()
            .gap(16.0)
            .child(half(0))
            .child(half(1))
    })
}

#[test]
fn pictures() {
    let mut overview = with_overview();
    let part = Window::new(T0 + 60.0 * DAY, T0 + 110.0 * DAY).unwrap();
    assert!(overview.rt.state.chart.plot_mut().set_x_window(part));
    overview.save("chart-tools", "overview");

    let points = spec().all_series()[0].clone();
    let mean = Series::trend(id("mean"), "Mean of 7", &points, Trend::Average(7)).unwrap();
    let mut noted = ChartState::new("chart", spec().series(mean)).unwrap();
    noted
        .set_notes(vec![
            note(
                "a",
                26.0,
                "Campaign in the newsletter, sent to all customers.",
            ),
            note("b", 82.0, "Outage of the payment service for three hours."),
        ])
        .unwrap();
    let mut noted = page(noted);
    noted.save("chart-tools", "notes");
    noted.press_at("chart/surface", [0.6, 0.5]);
    noted.typed("n");
    noted.save("chart-tools", "notes-new");

    index_page().save("chart-tools", "index");
    let mut both = group();
    both.hover("load/surface", [0.4, 0.4]);
    both.save("chart-tools", "group");
}

fn x_window(state: &ChartState) -> (f64, f64) {
    let x = state.plot().viewport().x;
    ((x.start() - T0) / DAY, (x.end() - T0) / DAY)
}

/// The day at a share of the overview, which has room for a twentieth beside the data.
fn day_at(share: f64) -> f64 {
    199.0 * (1.1 * share - 0.05)
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1.5 && (a.1 - b.1).abs() < 1.5
}

#[test]
fn rng002_the_edges_of_the_window_are_dragged_and_reported_once() {
    let mut page = with_overview();
    page.drag("chart/overview", [0.0, 0.5], [0.25, 0.5]);
    assert!(
        near(x_window(page.chart()), (day_at(0.25), day_at(1.0))),
        "{:?}",
        x_window(page.chart())
    );
    let events = page.events();
    assert!(
        matches!(events[..], [ChartEvent::ViewportChanged(_)]),
        "{events:?}"
    );
    page.drag("chart/overview", [1.0, 0.5], [0.5, 0.5]);
    assert!(
        near(x_window(page.chart()), (day_at(0.25), day_at(0.5))),
        "{:?}",
        x_window(page.chart())
    );
    // Past the other edge the window stays as wide as the axis allows.
    page.drag("chart/overview", [0.25, 0.5], [0.9, 0.5]);
    let (start, end) = x_window(page.chart());
    assert!(
        start < end && (end - day_at(0.5)).abs() < 1.5,
        "{start} {end}"
    );
}

#[test]
fn rng003_the_window_moves_as_a_whole_and_stays_within_the_data() {
    let mut page = with_overview();
    page.drag("chart/overview", [0.0, 0.5], [0.8, 0.5]);
    page.events();
    page.drag("chart/overview", [0.9, 0.5], [0.5, 0.5]);
    let (start, end) = x_window(page.chart());
    assert!(
        near((start, end), (day_at(0.4), day_at(0.6))),
        "{start} {end}"
    );
    page.drag("chart/overview", [0.5, 0.5], [0.0, 0.5]);
    assert!(near(x_window(page.chart()), (day_at(0.0), day_at(0.2))));
    // A press beside the window brings it there.
    page.press_at("chart/overview", [0.7, 0.5]);
    assert!(near(x_window(page.chart()), (day_at(0.6), day_at(0.8))));
    assert_eq!(page.events().len(), 3);
}

#[test]
fn rng010_each_part_of_the_window_is_a_slider_with_keys() {
    let mut page = with_overview();
    assert_eq!(
        page.names("slider"),
        [
            "Shown range, moved as a whole",
            "Start of the shown range",
            "End of the shown range"
        ]
    );
    page.focus("chart/overview/start");
    page.press(Key::PageUp);
    page.press(Key::Right);
    let (start, end) = x_window(page.chart());
    assert!(
        (start - day_at(0.12)).abs() < 0.01 && (end - day_at(1.0)).abs() < 0.01,
        "{start} {end}"
    );
    assert_eq!(page.events().len(), 2);
    page.focus("chart/overview/window");
    page.press(Key::Home);
    assert!(near(x_window(page.chart()), (day_at(0.0), day_at(0.88))));
    page.focus("chart/overview/end");
    page.press(Key::Home);
    let (start, end) = x_window(page.chart());
    assert!(end > start);
}

#[test]
fn rng004_the_overview_follows_new_data_and_hidden_series() {
    let mut page = with_overview();
    let more = [Sample {
        x: T0 + 399.0 * DAY,
        y: Some(50.0),
    }];
    let chart = &mut page.rt.state.chart;
    chart.go_live(Live::new()).unwrap();
    chart.set_follow(false);
    chart.append(&id("requests"), &more).unwrap();
    page.settle();
    // The window covers half of the data now.
    assert!(
        near(x_window(page.chart()), (0.0, 199.0)),
        "{:?}",
        x_window(page.chart())
    );
    let whole = page.rect("chart/overview")[2];
    let window = page.rect("chart/overview/window")[2];
    assert!((window / whole - 0.5).abs() < 0.02, "{window} {whole}");
}

#[test]
fn rng001_a_chart_from_left_to_right_has_no_overview() {
    let bars = series("a", Mark::Bars, chart_support::points(&[1.0]));
    let spec = ChartSpec::new(
        "",
        axis("", chart_support::cat(&["a"])),
        axis("", AxisKind::Linear),
    );
    let mut state = ChartState::new("chart", spec.series(bars).horizontal()).unwrap();
    assert!(!state.set_overview(true) && !state.has_overview());
}

#[test]
fn rng020_charts_of_a_group_zoom_select_and_point_together() {
    let mut page = group();
    let all = page.chart().window();
    assert!(((all.end() - all.start()) / DAY - 1.1 * 89.0).abs() < 1e-6);
    assert_eq!(
        page.rect("load/surface/area")[0],
        page.rect("memory/surface/area")[0]
    );
    page.click("load/toolbar/zoom-in");
    let window = page.chart().window();
    let same = |g: &ChartGroup| {
        g.charts()
            .iter()
            .all(|c| c.plot().viewport().x == g.window())
    };
    assert!(same(page.chart()) && window != all);
    assert_eq!(page.events().len(), 1);
    page.focus("memory/plot");
    page.press(Key::PageDown);
    assert!(same(page.chart()) && page.chart().window() != window);
    page.click("memory/toolbar/all");
    // All data of both, not only those of the second.
    assert_eq!(page.chart().window(), all);
    page.focus("load/plot");
    page.press(Key::Home);
    page.rt.key(rune_kit_extended::rune::KeyEvent {
        key: Key::Right,
        mods: rune_kit_extended::rune::Mods {
            shift: true,
            ..Default::default()
        },
    });
    page.settle();
    let selected = page.chart().charts()[0].plot().selection();
    assert!(selected.is_some());
    assert_eq!(page.chart().charts()[1].plot().selection(), selected);
}

#[test]
fn rng021_only_charts_with_the_same_kind_of_axis_make_a_group() {
    let time = || ChartState::new("a", spec()).unwrap();
    let line = series("a", Mark::Line, chart_support::points(&[1.0, 2.0]));
    let linear = ChartSpec::new("", axis("", AxisKind::Linear), axis("", AxisKind::Linear));
    let linear = ChartState::new("b", linear.series(line)).unwrap();
    assert_eq!(
        ChartGroup::new(vec![]).unwrap_err(),
        ModelError::InvalidDomain
    );
    assert_eq!(
        ChartGroup::new(vec![time(), linear]).unwrap_err(),
        ModelError::InvalidDomain
    );
    let twice = ChartGroup::new(vec![time(), time()]).unwrap_err();
    assert_eq!(twice, ModelError::DuplicateId { id: id("a") });
}

#[test]
fn not010_a_note_is_written_on_the_current_value_by_keyboard() {
    let mut page = page(state());
    page.focus("chart/plot");
    page.press(Key::Home);
    page.typed("n");
    assert_eq!(page.names("text-input"), ["Note on Requests, 1 Mar 2026"]);
    page.typed("First day");
    page.press(Key::Enter);
    let events = page.events();
    let [ChartEvent::NoteAdded(added)] = &events[..] else {
        panic!("{events:?}");
    };
    assert_eq!(
        (&*added.text, added.x, added.id.as_str()),
        ("First day", T0, "note-1")
    );
    assert_eq!(page.chart().notes(), std::slice::from_ref(added));
    assert!(page.said().iter().any(|t| t == "Note 1 added"));
    // The keys belong to the plot again, and the value says its note.
    page.press(Key::Right);
    page.press(Key::Left);
    let said = page.said();
    assert_eq!(
        said.last().unwrap(),
        "Requests, 1 Mar 2026: 60. Note 1: First day"
    );
    assert!(
        page.texts("chart/tooltip")
            .contains(&"Note 1: First day".to_owned())
    );
}

/// Fifty more days after the 200 that the chart of `state` has at most.
fn later() -> Vec<Sample> {
    let day = |i: u32| T0 + f64::from(i) * DAY;
    let of = |i| Sample {
        x: day(i),
        y: Some(50.0),
    };
    (400..450).map(of).collect()
}

#[test]
fn not016_a_new_note_stays_on_its_value_when_data_come() {
    let mut page = page(state());
    page.focus("chart/plot");
    // The first key goes to the first value, whatever it is.
    page.press(Key::End);
    page.press(Key::End);
    page.press(Key::Left);
    page.typed("n");
    let named = page.names("text-input");
    let all = page.chart().spec().all_series()[0].samples.clone();
    let x = all[all.len() - 2].x;
    let half = Live::new().history(all.len());
    page.rt.state.chart.go_live(half).unwrap();
    let new = later();
    page.rt
        .state
        .chart
        .append(&id("requests"), &new[..20])
        .unwrap();
    page.settle();
    assert_eq!(page.names("text-input"), named);
    page.typed("Here");
    page.press(Key::Enter);
    assert_eq!(page.chart().notes()[0].x, x);
}

#[test]
fn not016_a_new_note_goes_with_its_value() {
    let mut page = page(state());
    page.focus("chart/plot");
    page.press(Key::Home);
    page.typed("n");
    assert_eq!(page.names("text-input").len(), 1);
    let spec = ChartSpec::new(
        "R",
        axis("Day", AxisKind::Time),
        axis("T", AxisKind::Linear),
    )
    .series(series("requests", Mark::Line, later()));
    page.rt.state.chart.set_spec(spec).unwrap();
    page.settle();
    assert!(page.names("text-input").is_empty());
    assert!(page.chart().notes().is_empty());
}

#[test]
fn not011_a_note_is_left_with_escape_and_deleted_with_its_button() {
    let mut state = state();
    state
        .set_notes(vec![note("a", 3.0, "One"), note("b", 5.0, "Two")])
        .unwrap();
    let mut page = page(state);
    page.click("chart/toolbar/note");
    page.typed("not kept");
    page.press(Key::Escape);
    assert!(page.names("text-input").is_empty() && page.events().is_empty());
    page.click("chart/notes/a/delete");
    assert_eq!(page.events(), [ChartEvent::NoteRemoved(id("a"))]);
    let left: Vec<_> = page.chart().notes().iter().map(|n| n.id.clone()).collect();
    assert_eq!(left, [id("b")]);
    // An empty text is no note.
    page.typed("n");
    page.press(Key::Enter);
    assert!(page.events().is_empty() && page.chart().notes().len() == 1);
}

#[test]
fn not013_stored_notes_have_limits() {
    let mut state = state();
    let long = "x".repeat(501);
    assert!(state.set_notes(vec![note("a", 1.0, &long)]).is_err());
    assert!(state.set_notes(vec![note("a", f64::NAN, "")]).is_err());
    let twice = vec![note("a", 1.0, ""), note("a", 2.0, "")];
    assert_eq!(
        state.set_notes(twice),
        Err(ModelError::DuplicateId { id: id("a") })
    );
    let many = (0..201).map(|i| note(&i.to_string(), 1.0, "")).collect();
    assert!(state.set_notes(many).is_err());
    assert!(state.notes().is_empty());
    // A note on nothing stands in the list only.
    state.set_notes(vec![note("a", 0.5, "Between")]).unwrap();
    let page = page(state);
    assert_eq!(page.of_role("list-item").len(), 1);
}

#[test]
fn not021_a_click_or_enter_makes_a_value_the_start_of_the_index_chart() {
    let mut page = index_page();
    let at = |p: &Stage<IndexState, IndexEvent>, series: usize, day: usize| {
        p.chart().chart().spec().all_series()[series].samples[day].y
    };
    assert_eq!(at(&page, 0, 30), Some(0.0));
    page.press_at("index/surface/area", [0.5, 0.5]);
    let events = page.events();
    let [IndexEvent::StartChanged(start)] = events[..] else {
        panic!("{events:?}");
    };
    assert_eq!(page.chart().start(), start);
    let day = ((start - T0) / DAY).round() as usize;
    assert!((59..=61).contains(&day), "{day}");
    for series in 0..3 {
        assert_eq!(at(&page, series, day), Some(0.0));
    }
    page.focus("index/plot");
    page.press(Key::End);
    page.press(Key::Enter);
    assert_eq!(at(&page, 0, 119), Some(0.0));
    let said = page.said();
    assert!(said.iter().any(|t| t.contains(" %")), "{said:?}");
}

fn growth(from: u32, count: u32) -> ChartSpec {
    let at = |i: u32| Sample {
        x: T0 + f64::from(i) * DAY,
        y: Some(100.0 + f64::from(i)),
    };
    ChartSpec::new(
        "G",
        axis("Day", AxisKind::Time),
        axis("C", AxisKind::Linear),
    )
    .series(series(
        "a",
        Mark::Line,
        (from..from + count).map(at).collect(),
    ))
}

#[test]
fn not024_an_index_chart_shows_new_data() {
    let shown = |state: &IndexState| {
        let x = state.chart().plot().viewport().x;
        [x.start(), x.end()].map(|x| ((x - T0) / DAY).round() as i32)
    };
    let mut state = IndexState::new("index", growth(0, 100), T0, "Start").unwrap();
    state.set_spec(growth(0, 200)).unwrap();
    assert_eq!(shown(&state), [-10, 209]);
    // The window of the user stays, also with another start, while it shows some of the data.
    let window = Window::new(T0 + 20.0 * DAY, T0 + 60.0 * DAY).unwrap();
    state.chart_mut().plot_mut().set_x_window(window);
    state.set_spec(growth(0, 150)).unwrap();
    assert_eq!(shown(&state), [20, 60]);
    state.set_start(T0 + 9.0 * DAY).unwrap();
    assert_eq!(shown(&state), [20, 60]);
    state.set_spec(growth(300, 50)).unwrap();
    // The mark at the start is shown with them.
    assert_eq!(shown(&state), [-8, 366]);
}

#[test]
fn not023_a_start_that_is_refused_is_said() {
    let values = [100.0, 90.0, 0.0, 50.0].map(Some);
    let spec = ChartSpec::new(
        "G",
        axis("Day", AxisKind::Time),
        axis("C", AxisKind::Linear),
    )
    .series(series("a", Mark::Line, days(4, |i| values[i as usize])));
    let state = IndexState::new("index", spec, T0, "Start").unwrap();
    let mut page = Stage::new(state, |s, kit| {
        IndexChart::new(|s: &App<IndexState, IndexEvent>| &s.chart, |s| &mut s.chart)
            .on_event(|s, event, _| s.events.push(event))
            .build(s, kit)
    });
    page.focus("index/plot");
    page.press(Key::Home);
    page.press(Key::Right);
    page.press(Key::Right);
    page.said();
    page.press(Key::Enter);
    assert_eq!(
        page.said(),
        ["This cannot be the start: a line is zero or negative there"]
    );
    assert!(page.events().is_empty());
    assert_eq!(page.chart().start(), T0);
}

/// A title wraps beside its buttons; where a word of it has no room there, it has a line of its own.
#[test]
fn a_title_without_room_stands_above_its_buttons() {
    let mut stage = page(state());
    let [_, title, _, high] = stage.rect("chart/title");
    let [_, bar, _, bar_high] = stage.rect("chart/toolbar");
    assert!(title < bar + bar_high && bar < title + high, "on one line");
    // Buttons as large as a finger needs, on a phone.
    stage.rt.state.touch = true;
    stage.resize((250, 420));
    for _ in 0..8 {
        stage.settle();
    }
    let [_, title, _, high] = stage.rect("chart/title");
    let [_, bar, ..] = stage.rect("chart/toolbar");
    assert!(title + high <= bar + 0.5, "{title} {high} {bar}");
}

/// A note goes on in the next line before it reaches the button that deletes it.
#[test]
fn a_long_note_wraps_beside_its_button() {
    let mut state = state();
    let words = "The newsletter went to all customers of the shop. ".repeat(4);
    state.set_notes(vec![note("a", 3.0, &words)]).unwrap();
    let mut stage = page(state);
    stage.resize((300, 420));
    for _ in 0..8 {
        stage.settle();
    }
    let [left, _, wide, high] = stage.rect("chart/notes/a/text");
    let [button, ..] = stage.rect("chart/notes/a/delete");
    assert!(
        left + wide <= button + 0.5 && high > 30.0,
        "{left} {wide} {button} {high}"
    );
}
