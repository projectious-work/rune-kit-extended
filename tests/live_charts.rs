//! Live charts (`live-charts@v1`) without a window: journeys J1 to J5. It also writes pictures to
//! `target/gallery/live-charts/`. That the library reads no clock and starts no thread (`LIV-008`) is
//! the check `no-ambient-access` of `cargo xtask`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "charts-core")]

use std::path::Path;

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::chart::{
    Appended, AxisKind, AxisSpec, ChartCell, ChartSpec, Live, Mark, Series,
};
use rune_kit_extended::model::plot::{Sample, Viewport, Window};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col, el, text};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{ChartEvent, ChartState, ChartView};
use rune_kit_extended::view::messages::{Messages, german};

const SIZE: (u32, u32) = (800, 600);

struct App {
    chart: ChartState,
    events: Vec<ChartEvent>,
    dark: bool,
    german: bool,
}

/// The chart between other elements of a page.
fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut kit = Kit::neutral(app.dark);
    if app.german {
        kit = german(kit);
    }
    let chart = ChartView::new(|a: &App| &a.chart, |a: &mut App| &mut a.chart)
        .on_event(|a: &mut App, event, _| a.events.push(event))
        // Values as an application writes them: by default they are exact (`RKA-033`).
        .format_value(|_, v| format!("{v:.1}"));
    col()
        .w_full()
        .h_full()
        .fill(kit.c.bg_base)
        .child(text("Above").color(kit.c.text_base))
        .child(col().size(760.0, 460.0).child(chart.build(app, &kit)))
        .child(el().h(40.0))
}

fn id(text: &str) -> Id {
    Id::new(text)
}

fn sample(x: usize, y: f64) -> Sample {
    Sample {
        x: x as f64,
        y: Some(y),
    }
}

/// A wave between 40 and 60 at `from..to`.
fn wave(from: usize, to: usize) -> Vec<Sample> {
    (from..to)
        .map(|i| sample(i, 50.0 + 10.0 * (i as f64 / 9.0).sin()))
        .collect()
}

fn spec(series: &[(&str, Mark, Vec<Sample>)]) -> ChartSpec {
    let axis = |title: &str| AxisSpec::new(title, AxisKind::Linear);
    series.iter().fold(
        ChartSpec::new("Load", axis("Second"), axis("Percent")),
        |spec, (name, mark, samples)| {
            spec.series(Series::new(id(name), *name, *mark, samples.clone()))
        },
    )
}

fn live(series: &[(&str, Mark, Vec<Sample>)], settings: Live) -> ChartState {
    let mut state = ChartState::new("chart", spec(series)).unwrap();
    state.go_live(settings).unwrap();
    state
}

fn one(samples: Vec<Sample>, settings: Live) -> ChartState {
    live(&[("a", Mark::Line, samples)], settings)
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..8 {
        rt.frame(1.0 / 60.0);
    }
}

fn run(chart: ChartState) -> Runtime<App> {
    let app = App {
        chart,
        events: Vec::new(),
        dark: false,
        german: false,
    };
    let size = (SIZE.0 as f32, SIZE.1 as f32);
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    rt.set_srgb_blend(true);
    rune_kit_extended::rune::render::cpu_boot::attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    settle(&mut rt);
    rt
}

fn append(rt: &mut Runtime<App>, series: &str, samples: &[Sample]) -> Appended {
    let done = rt.state.chart.append(&id(series), samples).unwrap();
    settle(rt);
    done
}

fn press(rt: &mut Runtime<App>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(rt);
}

fn typed(rt: &mut Runtime<App>, text: &str) {
    press(rt, Key::Text(text.into()));
}

fn focus_plot(rt: &mut Runtime<App>) {
    for _ in 0..20 {
        press(rt, Key::Tab);
        let found = rt
            .elements()
            .iter()
            .any(|e| e.focused && e.key.as_deref() == Some("chart/plot"));
        if found {
            return;
        }
    }
    panic!("the plot takes no focus");
}

fn events(rt: &mut Runtime<App>) -> Vec<ChartEvent> {
    std::mem::take(&mut rt.state.events)
}

fn said(rt: &mut Runtime<App>) -> Vec<String> {
    rt.take_announcements()
        .into_iter()
        .map(|(t, _)| t)
        .collect()
}

fn view_of(state: &ChartState) -> Viewport {
    state.plot().viewport()
}

fn window(start: f64, end: f64) -> Window {
    Window::new(start, end).unwrap()
}

fn follow_text(rt: &Runtime<App>) -> String {
    let shown = rt
        .elements()
        .into_iter()
        .filter(|e| e.path.contains("chart%2Ftoolbar%2Ffollow"));
    shown
        .filter_map(|e| {
            let details = rt.element_details(&e.path)?;
            details.displayed_text().map(str::to_owned)
        })
        .collect()
}

/// Zooms into an old part, as a user does, and returns the viewport then.
fn zoom_old(rt: &mut Runtime<App>) -> Viewport {
    rt.click("chart/toolbar/zoom-in");
    settle(rt);
    rt.click("chart/toolbar/zoom-in");
    settle(rt);
    let width = view_of(&rt.state.chart).x.end() - view_of(&rt.state.chart).x.start();
    let view = Viewport {
        x: window(10.0, 10.0 + width),
        y: view_of(&rt.state.chart).y,
    };
    assert!(rt.state.chart.plot_mut().set_viewport(view));
    settle(rt);
    view
}

// --- J1: follow data as it arrives ---

#[test]
fn liv010_an_empty_live_chart_takes_batches_and_ends_where_they_end() {
    let mut rt = run(one(Vec::new(), Live::new()));
    said(&mut rt);
    for batch in 0..10 {
        append(&mut rt, "a", &wave(batch * 50, batch * 50 + 50));
        assert_eq!(view_of(&rt.state.chart).x.end(), (batch * 50 + 49) as f64);
        assert_eq!(view_of(&rt.state.chart).x.start(), 0.0);
    }
    assert!(rt.state.chart.follows());
    assert_eq!(follow_text(&rt), "Follow");
    // `LIV-050`: no sample is announced.
    assert!(said(&mut rt).is_empty());
    assert!(events(&mut rt).is_empty());
}

#[test]
fn liv010_a_span_slides_with_the_end() {
    let mut rt = run(one(wave(0, 10), Live::new().span(100.0)));
    assert_eq!(view_of(&rt.state.chart).x, window(-91.0, 9.0));
    append(&mut rt, "a", &wave(10, 400));
    assert_eq!(view_of(&rt.state.chart).x, window(299.0, 399.0));
}

#[test]
fn liv021_the_y_window_stays_until_the_values_leave_it() {
    let mut rt = run(one(wave(0, 100), Live::new().span(100.0)));
    let held = view_of(&rt.state.chart).y;
    for batch in 1..30 {
        append(&mut rt, "a", &wave(90 + batch * 10, 100 + batch * 10));
        assert_eq!(view_of(&rt.state.chart).y, held, "batch {batch}");
    }
    append(&mut rt, "a", &[sample(390, 90.0)]);
    let wider = view_of(&rt.state.chart).y;
    assert!(wider.end() > 90.0 && wider.start() < 60.0);
    // A little less than what made it move leaves it.
    append(&mut rt, "a", &[sample(391, 85.0)]);
    assert_eq!(view_of(&rt.state.chart).y, wider);
    // Once the far values have left, far less than half is used, and it narrows.
    append(&mut rt, "a", &wave(392, 600));
    assert!(view_of(&rt.state.chart).y.end() < 70.0);
}

#[test]
fn liv006_the_work_of_a_batch_does_not_grow_with_the_series() {
    let mut rt = run(one(Vec::new(), Live::new().span(500.0)));
    let mut works = Vec::new();
    for batch in 0..1_000 {
        let before = rt.state.chart.live_work();
        let scenes = rt.state.chart.plot().stats().scene;
        let samples = wave(batch * 100, batch * 100 + 100);
        rt.state.chart.append(&id("a"), &samples).unwrap();
        works.push(rt.state.chart.live_work() - before);
        // `LIV-001`: one pass, however many samples.
        assert_eq!(rt.state.chart.plot().stats().scene, scenes + 1);
    }
    assert_eq!(rt.state.chart.spec().all_series()[0].samples.len(), 100_000);
    // Samples of the batch, the block they go into, and one look at each block and at the edges
    // of the window.
    let most = works.iter().max().unwrap();
    assert!(*most < 2_500, "most work of a batch: {most}");
    let summary = &rt.state.chart.summary().series[0];
    assert_eq!(summary.count, 100_000);
    assert_eq!(summary.last.unwrap().x, 99_999.0);
    settle(&mut rt);
    assert_eq!(view_of(&rt.state.chart).x, window(99_499.0, 99_999.0));
}

#[test]
fn liv006_appending_copies_no_series() {
    let mut state = one(wave(0, 10_000), Live::new());
    // With the table read and the plot drawing them, all who share the samples let go.
    assert_eq!(state.table().len(), 10_000);
    let mut kept = 0;
    for i in 0..20 {
        let before = state.spec().all_series()[0].samples.as_ptr();
        state
            .append(&id("a"), &wave(10_000 + i, 10_001 + i))
            .unwrap();
        kept += usize::from(state.spec().all_series()[0].samples.as_ptr() == before);
    }
    assert!(kept >= 18, "the buffer stayed for {kept} of 20 calls");
}

// --- J2: keep a view while data arrive ---

#[test]
fn liv053_every_text_of_a_live_chart_comes_from_the_messages() {
    let mut rt = run(one(wave(0, 200), Live::new()));
    rt.state.german = true;
    settle(&mut rt);
    let own = german(Kit::neutral(false)).ext::<Messages>().into_owned();
    let english = Messages::default();
    said(&mut rt);
    assert_eq!(follow_text(&rt), own.live_follow);
    zoom_old(&mut rt);
    assert_eq!(follow_text(&rt), own.live_paused);
    assert_eq!(said(&mut rt), std::slice::from_ref(&own.live_paused_said));
    append(&mut rt, "a", &wave(200, 210));
    assert_eq!(
        follow_text(&rt),
        own.live_paused_new.replace("{count}", "10")
    );
    rt.click("chart/toolbar/follow");
    settle(&mut rt);
    assert_eq!(
        said(&mut rt),
        std::slice::from_ref(&own.live_following_said)
    );
    for (own, english) in [
        (own.live_follow, english.live_follow),
        (own.live_paused, english.live_paused),
        (own.live_paused_new, english.live_paused_new),
        (own.live_paused_said, english.live_paused_said),
        (own.live_following_said, english.live_following_said),
    ] {
        assert_ne!(own, english);
    }
}

/// `LIV-022`.
#[test]
fn liv011_a_zoomed_view_stays_exactly_and_says_what_is_new() {
    let mut rt = run(one(wave(0, 200), Live::new()));
    said(&mut rt);
    let view = zoom_old(&mut rt);
    assert!(!rt.state.chart.follows());
    assert_eq!(said(&mut rt), ["Paused"]);
    assert_eq!(follow_text(&rt), "Paused");
    for batch in 0..20 {
        append(&mut rt, "a", &wave(200 + batch * 10, 210 + batch * 10));
        append(&mut rt, "a", &[sample(1_000 + batch, 500.0)]);
    }
    assert_eq!(view_of(&rt.state.chart), view);
    assert_eq!(rt.state.chart.unseen(), 220);
    assert_eq!(follow_text(&rt), "Paused, 220 new");
    assert!(said(&mut rt).is_empty());
    // A replacement is not new.
    append(&mut rt, "a", &[sample(5, 1.0)]);
    assert_eq!(rt.state.chart.unseen(), 220);
}

#[test]
fn liv013_the_key_and_the_toggle_go_back_to_the_end_with_the_width_of_the_zoom() {
    let mut rt = run(one(wave(0, 200), Live::new()));
    let view = zoom_old(&mut rt);
    let width = view.x.end() - view.x.start();
    append(&mut rt, "a", &wave(200, 300));
    events(&mut rt);
    said(&mut rt);
    focus_plot(&mut rt);
    typed(&mut rt, "f");
    assert!(rt.state.chart.follows());
    assert_eq!(events(&mut rt), [ChartEvent::FollowChanged(true)]);
    assert_eq!(said(&mut rt), ["Following the latest data"]);
    assert_eq!(view_of(&rt.state.chart).x, window(299.0 - width, 299.0));
    append(&mut rt, "a", &wave(300, 310));
    assert_eq!(view_of(&rt.state.chart).x, window(309.0 - width, 309.0));
    rt.click("chart/toolbar/follow");
    settle(&mut rt);
    assert_eq!(events(&mut rt), [ChartEvent::FollowChanged(false)]);
    let paused = view_of(&rt.state.chart);
    append(&mut rt, "a", &wave(310, 320));
    assert_eq!(view_of(&rt.state.chart), paused);
    assert_eq!(follow_text(&rt), "Paused, 10 new");
}

#[test]
fn liv010_a_pause_alone_does_not_fix_the_width() {
    let mut rt = run(one(wave(0, 100), Live::new()));
    rt.state.chart.set_follow(false);
    append(&mut rt, "a", &wave(100, 300));
    rt.state.chart.set_follow(true);
    append(&mut rt, "a", &wave(300, 400));
    assert_eq!(view_of(&rt.state.chart).x, window(0.0, 399.0));
}

#[test]
fn liv012_keys_that_leave_the_window_pause_and_show_all_follows() {
    let mut rt = run(one(wave(0, 500), Live::new().span(100.0)));
    focus_plot(&mut rt);
    press(&mut rt, Key::Right);
    assert!(rt.state.chart.follows(), "a step within the window");
    press(&mut rt, Key::Home);
    assert!(!rt.state.chart.follows());
    typed(&mut rt, "0");
    assert!(rt.state.chart.follows());
    append(&mut rt, "a", &wave(500, 600));
    assert_eq!(view_of(&rt.state.chart).x, window(0.0, 599.0));
}

#[test]
fn liv016_a_paused_view_that_the_history_passes_moves_with_the_data() {
    let mut rt = run(one(wave(0, 200), Live::new().history(300)));
    let view = zoom_old(&mut rt);
    for batch in 0..20 {
        append(&mut rt, "a", &wave(200 + batch * 100, 300 + batch * 100));
    }
    let samples = &rt.state.chart.spec().all_series()[0].samples;
    assert_eq!((samples.len(), samples[0].x), (300, 1_900.0));
    let moved = view_of(&rt.state.chart);
    let width = view.x.end() - view.x.start();
    assert_eq!(moved.x, window(1_900.0, 1_900.0 + width));
    assert!(!rt.state.chart.follows());
    let summary = &rt.state.chart.summary().series[0];
    assert_eq!((summary.count, summary.first.unwrap().x), (300, 1_900.0));
    assert_eq!(rt.state.chart.table().len(), 300);
    // A late sample older than all that are kept is dropped at once.
    let done = append(&mut rt, "a", &[sample(3, 1.0)]);
    assert_eq!((done.added, done.dropped), (1, 1));
}

#[test]
fn liv016_a_view_that_began_before_the_data_stays_while_it_holds_some() {
    let mut rt = run(one(wave(0, 20), Live::new().history(50).span(100.0)));
    rt.state.chart.set_follow(false);
    let paused = view_of(&rt.state.chart);
    assert_eq!(paused.x, window(-81.0, 19.0));
    append(&mut rt, "a", &wave(20, 60));
    assert_eq!(view_of(&rt.state.chart), paused);
    // The history has dropped everything that it showed.
    append(&mut rt, "a", &wave(60, 80));
    assert_eq!(view_of(&rt.state.chart).x, window(30.0, 79.0));
    assert!(!rt.state.chart.follows());
}

#[test]
fn liv017_panning_back_to_the_end_follows_again() {
    let mut rt = run(one(wave(0, 500), Live::new().span(100.0)));
    focus_plot(&mut rt);
    press(&mut rt, Key::PageUp);
    press(&mut rt, Key::PageUp);
    assert!(!rt.state.chart.follows());
    append(&mut rt, "a", &wave(500, 520));
    events(&mut rt);
    said(&mut rt);
    press(&mut rt, Key::PageDown);
    assert!(!rt.state.chart.follows(), "not at the end yet");
    for _ in 0..3 {
        press(&mut rt, Key::PageDown);
    }
    assert!(rt.state.chart.follows());
    assert_eq!(view_of(&rt.state.chart).x, window(419.0, 519.0));
    assert_eq!(said(&mut rt), ["Following the latest data"]);
    let changed = events(&mut rt);
    assert!(
        changed
            .iter()
            .all(|e| matches!(e, ChartEvent::ViewportChanged(_)))
    );
    assert_eq!(follow_text(&rt), "Follow");
    append(&mut rt, "a", &wave(520, 530));
    assert_eq!(view_of(&rt.state.chart).x.end(), 529.0);
}

#[test]
fn liv017_a_change_that_holds_the_end_ends_a_pause_by_the_toggle() {
    let mut rt = run(one(wave(0, 500), Live::new().span(100.0)));
    rt.click("chart/toolbar/follow");
    settle(&mut rt);
    assert!(!rt.state.chart.follows());
    rt.click("chart/toolbar/zoom-out");
    settle(&mut rt);
    assert!(rt.state.chart.follows());
    assert_eq!(view_of(&rt.state.chart).x, window(299.0, 499.0));
}

// --- Becoming live by appending, and "Show all" with all data in view ---

#[test]
fn liv010_a_first_append_keeps_a_chosen_viewport_and_starts_paused() {
    let chart = ChartState::new("chart", spec(&[("a", Mark::Line, wave(0, 200))])).unwrap();
    let mut rt = run(chart);
    let view = zoom_old(&mut rt);
    append(&mut rt, "a", &wave(200, 210));
    assert!(rt.state.chart.is_live() && !rt.state.chart.follows());
    assert_eq!(view_of(&rt.state.chart), view);
    assert_eq!(rt.state.chart.unseen(), 10);
    assert_eq!(follow_text(&rt), "Paused, 10 new");
    // Following again keeps the width that the user chose.
    rt.click("chart/toolbar/follow");
    settle(&mut rt);
    let x = view_of(&rt.state.chart).x;
    assert_eq!(x.end(), 209.0);
    assert!((x.end() - x.start() - (view.x.end() - view.x.start())).abs() < 1e-6);
}

#[test]
fn liv010_a_first_append_to_an_untouched_chart_follows() {
    let chart = ChartState::new("chart", spec(&[("a", Mark::Line, wave(0, 200))])).unwrap();
    let mut rt = run(chart);
    append(&mut rt, "a", &wave(200, 210));
    assert!(rt.state.chart.follows());
    assert_eq!(view_of(&rt.state.chart).x, window(0.0, 209.0));
}

#[test]
fn liv014_show_all_ends_a_pause_with_all_data_in_view_and_says_so() {
    let mut rt = run(one(wave(0, 200), Live::new()));
    rt.click("chart/toolbar/follow");
    settle(&mut rt);
    events(&mut rt);
    said(&mut rt);
    rt.click("chart/toolbar/all");
    settle(&mut rt);
    assert!(rt.state.chart.follows());
    assert_eq!(events(&mut rt), [ChartEvent::FollowChanged(true)]);
    assert_eq!(said(&mut rt).len(), 1);
}

#[test]
fn liv030_a_shorter_history_keeps_the_current_item_on_its_sample() {
    let mut rt = run(one(wave(0, 50), Live::new()));
    focus_plot(&mut rt);
    for _ in 0..40 {
        press(&mut rt, Key::Right);
    }
    let activated = |rt: &mut Runtime<App>| {
        events(rt);
        press(rt, Key::Enter);
        match events(rt).pop() {
            Some(ChartEvent::Activated { sample, .. }) => Some(sample.x),
            _ => None,
        }
    };
    let before = activated(&mut rt);
    assert!(before.is_some());
    rt.state.chart.go_live(Live::new().history(30)).unwrap();
    settle(&mut rt);
    assert_eq!(activated(&mut rt), before);
    rt.state.chart.go_live(Live::new().history(5)).unwrap();
    settle(&mut rt);
    assert_eq!(activated(&mut rt), None, "its sample was dropped");
}

// --- J3: read one value while data arrive ---

#[test]
fn liv030_the_current_item_stays_on_its_sample() {
    let mut rt = run(one(wave(0, 50), Live::new().history(60)));
    focus_plot(&mut rt);
    press(&mut rt, Key::Right);
    for _ in 0..19 {
        press(&mut rt, Key::Right);
    }
    events(&mut rt);
    let activated = |rt: &mut Runtime<App>| {
        press(rt, Key::Enter);
        match events(rt).pop() {
            Some(ChartEvent::Activated { sample, .. }) => Some(sample.x),
            _ => None,
        }
    };
    assert_eq!(activated(&mut rt), Some(19.0));
    // New ones at the end, a late one before it and a drop at the front.
    append(&mut rt, "a", &wave(50, 65));
    append(
        &mut rt,
        "a",
        &[Sample {
            x: 6.5,
            y: Some(1.0),
        }],
    );
    assert_eq!(activated(&mut rt), Some(19.0));
    append(&mut rt, "a", &wave(65, 100));
    assert_eq!(activated(&mut rt), None, "its sample was dropped");
}

#[test]
fn liv031_a_readout_stays_on_its_sample_until_the_pointer_moves() {
    let mut rt = run(one(wave(0, 101), Live::new().span(100.0)));
    let tooltip = |rt: &Runtime<App>| -> Vec<String> {
        rt.elements()
            .into_iter()
            .filter(|e| e.path.contains("chart%2Ftooltip/"))
            .filter_map(|e| {
                let details = rt.element_details(&e.path)?;
                details.displayed_text().map(str::to_owned)
            })
            .collect()
    };
    let [left, top, width, height] = rt.presented("chart/surface/area").unwrap().0;
    rt.pointer_move(left + width * 0.75, top + height / 2.0);
    settle(&mut rt);
    let before = tooltip(&rt);
    assert_eq!(before.first().map(String::as_str), Some("75"));
    append(&mut rt, "a", &wave(101, 111));
    assert_eq!(tooltip(&rt), before);
    // It closes once its sample has left the window.
    append(&mut rt, "a", &wave(111, 300));
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
    assert!(tooltip(&rt).is_empty(), "{:?}", tooltip(&rt));
    rt.pointer_move(left + width * 0.5, top + height / 2.0);
    settle(&mut rt);
    assert_eq!(tooltip(&rt).first().map(String::as_str), Some("249"));
}

#[test]
fn liv051_the_description_waits_for_an_action() {
    let mut rt = run(one(wave(0, 10), Live::new()));
    let described = |rt: &Runtime<App>| {
        let tree = rt.accessibility_json().to_string();
        let found = tree.find("10 values").is_some();
        (found, tree.find("30 values").is_some())
    };
    assert_eq!(described(&rt), (true, false));
    append(&mut rt, "a", &wave(10, 30));
    assert_eq!(described(&rt), (true, false));
    rt.click("chart/toolbar/follow");
    settle(&mut rt);
    assert_eq!(described(&rt), (false, true));
}

// --- J4: the host corrects ---

#[test]
fn liv002_known_x_replaces_older_x_is_inserted_and_gaps_stay() {
    let mut state = one(wave(0, 5), Live::new());
    let gap = Sample { x: 7.0, y: None };
    let late = Sample {
        x: 1.5,
        y: Some(2.0),
    };
    let done = state
        .append(&id("a"), &[sample(2, 1.0), gap, late, sample(9, 3.0)])
        .unwrap();
    assert_eq!((done.added, done.replaced, done.dropped), (3, 1, 0));
    let samples = &state.spec().all_series()[0].samples;
    let xs: Vec<f64> = samples.iter().map(|s| s.x).collect();
    assert_eq!(xs, [0.0, 1.0, 1.5, 2.0, 3.0, 4.0, 7.0, 9.0]);
    assert_eq!(samples[3].y, Some(1.0));
    let summary = &state.summary().series[0];
    assert_eq!((summary.count, summary.missing), (7, 1));
    assert_eq!(summary.smallest.unwrap().x, 2.0);
}

#[test]
fn liv003_a_bad_call_changes_nothing() {
    let mut state = one(wave(0, 5), Live::new());
    let view = view_of(&state);
    let nan = Sample {
        x: 7.0,
        y: Some(f64::NAN),
    };
    let good = [sample(5, 1.0)];
    let bad = [sample(6, 1.0), nan];
    let batch: [(Id, &[Sample]); 2] = [(id("a"), &good), (id("a"), &bad)];
    assert_eq!(
        state.append_batch(&batch),
        Err(ModelError::NonFinite { index: 1 })
    );
    let infinite = Sample {
        x: f64::INFINITY,
        y: None,
    };
    assert!(state.append(&id("a"), &[infinite]).is_err());
    assert_eq!(
        state.append(&id("b"), &good),
        Err(ModelError::UnknownId { id: id("b") })
    );
    assert_eq!(state.spec().all_series()[0].samples.len(), 5);
    assert_eq!(view_of(&state), view);
}

#[test]
fn liv005_categories_and_unordered_points_do_not_become_live() {
    let names = AxisKind::Categories(vec!["x".to_string()].into());
    let categories = ChartSpec::new(
        "c",
        AxisSpec::new("", names),
        AxisSpec::new("", AxisKind::Linear),
    );
    let mut state = ChartState::new("chart", categories).unwrap();
    assert_eq!(state.go_live(Live::new()), Err(ModelError::InvalidDomain));
    let unordered = spec(&[("p", Mark::Points, vec![sample(2, 1.0), sample(1, 1.0)])]);
    let mut state = ChartState::new("chart", unordered).unwrap();
    assert_eq!(
        state.append(&id("p"), &[sample(3, 1.0)]),
        Err(ModelError::OutOfOrder { index: 1 })
    );
    assert!(!state.is_live());
    assert!(state.go_live(Live::new().history(0)).is_err());
    assert!(state.go_live(Live::new().span(-1.0)).is_err());
}

#[test]
fn liv007_several_series_of_different_lengths_share_the_table() {
    let mut state = live(
        &[
            ("a", Mark::Line, wave(0, 4)),
            ("b", Mark::Step, Vec::new()),
            ("c", Mark::Bars, vec![sample(0, 5.0)]),
        ],
        Live::new().history(5),
    );
    assert_eq!(state.table().len(), 4);
    let (a, b, c) = (wave(4, 6), [sample(2, 7.0)], [sample(9, 1.0)]);
    let batch: [(Id, &[Sample]); 3] = [(id("a"), &a), (id("b"), &b), (id("c"), &c)];
    state.append_batch(&batch).unwrap();
    // `a` keeps 1 to 5, `b` has 2, `c` 0 and 9.
    let table = state.table();
    let xs: Vec<f64> = (0..table.len()).map(|row| table.x(row)).collect();
    assert_eq!(xs, [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 9.0]);
    assert_eq!(table.cell(0, 0), ChartCell::Absent);
    assert_eq!(table.cell(2, 1), ChartCell::Value(7.0));
    assert_eq!(table.cell(6, 2), ChartCell::Value(1.0));
    // A row whose samples are all gone goes.
    state.set_follow(false);
    state.append(&id("a"), &wave(6, 8)).unwrap();
    state.append(&id("b"), &wave(8, 9)).unwrap();
    // The most of one series, however many calls it took.
    assert_eq!(state.unseen(), 2);
    state.append(&id("c"), &wave(10, 20)).unwrap();
    assert_eq!(state.table().x(0), 2.0);
    assert!(state.set_shown(&id("b"), false));
    state.append(&id("b"), &[sample(30, 1.0)]).unwrap();
    assert_eq!(state.table().columns(), [id("a"), id("c")]);
    assert!(state.set_shown(&id("b"), true));
    assert_eq!(state.values_at(30.0)[1].sample, Some(sample(30, 1.0)));
}

#[test]
fn liv002_set_spec_keeps_a_chart_live() {
    let mut state = one(wave(0, 50), Live::new().span(10.0));
    state
        .set_spec(spec(&[("a", Mark::Line, wave(0, 80))]))
        .unwrap();
    assert!(state.is_live() && state.follows());
    state.append(&id("a"), &wave(80, 90)).unwrap();
    assert_eq!(view_of(&state).x, window(79.0, 89.0));
}

// --- Pictures ---

fn picture(rt: &mut Runtime<App>) -> Vec<u8> {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        SIZE,
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (SIZE.0 * SIZE.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, SIZE.0, SIZE.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    pixels
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(rt: &mut Runtime<App>, name: &str) {
    for (dark, look) in [(false, "light"), (true, "dark")] {
        rt.state.dark = dark;
        settle(rt);
        for _ in 0..40 {
            rt.frame(1.0 / 60.0);
        }
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/live-charts");
        std::fs::create_dir_all(&folder).unwrap();
        let pixels = picture(rt);
        let png =
            rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, &pixels).unwrap();
        std::fs::write(folder.join(format!("{name}-{look}.png")), png).unwrap();
    }
    rt.state.dark = false;
    settle(rt);
}

#[test]
fn pictures_of_following_and_paused() {
    let step: Vec<Sample> = (0..30)
        .map(|i| sample(i * 4, 30.0 + (i % 5) as f64))
        .collect();
    let mut rt = run(live(
        &[
            ("load", Mark::Area, wave(0, 120)),
            ("limit", Mark::Step, step),
        ],
        Live::new().history(400),
    ));
    append(&mut rt, "load", &wave(120, 200));
    save(&mut rt, "following");
    zoom_old(&mut rt);
    append(&mut rt, "load", &wave(200, 212));
    focus_plot(&mut rt);
    press(&mut rt, Key::Right);
    save(&mut rt, "paused");
}

// --- J5: prices arrive ---

#[cfg(feature = "charts-financial")]
mod prices {
    use rune_kit_extended::model::base::{Id, ModelError};
    use rune_kit_extended::model::chart::{Appended, Average, FinancialSpec, Overlay, Period};
    use rune_kit_extended::model::plot::Candle;
    use rune_kit_extended::rune::{Cx, El, Env, Runtime, col};
    use rune_kit_extended::rune_kit::Kit;
    use rune_kit_extended::view::charts::{FinancialChart, FinancialEvent, FinancialState};

    struct App {
        chart: FinancialState,
        events: Vec<FinancialEvent>,
    }

    fn view(app: &App, _: &mut Cx<App>) -> El {
        let chart = FinancialChart::new(|a: &App| &a.chart, |a: &mut App| &mut a.chart)
            .on_event(|a: &mut App, event, _| a.events.push(event));
        col()
            .size(760.0, 520.0)
            .child(chart.build(app, &Kit::neutral(false)))
    }

    fn period(i: i64, close: f64) -> Period {
        let candle = Candle {
            t_ms: i * 86_400_000,
            open: close - 1.0,
            high: close + 2.0,
            low: close - 3.0,
            close,
        };
        Period {
            candle,
            volume: Some(100.0),
        }
    }

    fn periods(from: i64, to: i64) -> Vec<Period> {
        (from..to)
            .map(|i| period(i, 100.0 + (i % 7) as f64))
            .collect()
    }

    fn state(count: i64) -> FinancialState {
        let spec = FinancialSpec::new("Price", periods(0, count)).overlay(Overlay::new(
            Id::new("sma"),
            "Average of 3",
            Average::Simple(3),
        ));
        FinancialState::new("chart", spec).unwrap()
    }

    fn settle(rt: &mut Runtime<App>) {
        rt.invalidate();
        for _ in 0..8 {
            rt.frame(1.0 / 60.0);
        }
    }

    fn run(chart: FinancialState) -> Runtime<App> {
        let app = App {
            chart,
            events: Vec::new(),
        };
        let mut rt = Runtime::new(app, view, (800.0, 600.0), Env::new(false, 1.0));
        rune_kit_extended::rune::render::cpu_boot::attach_text(&mut rt.text.atlas);
        settle(&mut rt);
        settle(&mut rt);
        rt
    }

    fn times(state: &FinancialState) -> (i64, i64) {
        let (first, last) = state.shown_periods().unwrap();
        let at = |i: usize| state.spec().periods()[i].candle.t_ms / 86_400_000;
        (at(first), at(last))
    }

    #[test]
    fn liv040_the_last_period_is_updated_and_the_window_follows() {
        let mut state = state(100);
        state.set_history(Some(100)).unwrap();
        assert!(state.show_periods(80, 99));
        let done = state.update(&[period(99, 200.0)]).unwrap();
        assert_eq!(
            done,
            Appended {
                added: 0,
                replaced: 1,
                dropped: 0
            }
        );
        assert_eq!(state.summary().last.unwrap().close, 200.0);
        assert_eq!(times(&state), (80, 99));
        let done = state.update(&periods(100, 105)).unwrap();
        assert_eq!((done.added, done.dropped), (5, 5));
        assert!(state.follows());
        assert_eq!(times(&state), (85, 104));
        assert_eq!(state.summary().periods, 100);
    }

    #[test]
    fn liv044_averages_and_summary_are_those_of_the_periods_held() {
        let mut live = state(100);
        live.set_history(Some(50)).unwrap();
        live.update(&periods(100, 120)).unwrap();
        let held = live.spec().clone();
        assert_eq!(held.periods().len(), 50);
        let fresh = FinancialState::new("chart", held).unwrap();
        assert_eq!(live.summary(), fresh.summary());
        // The first average needs three periods, and none of those that were dropped counts.
        assert_eq!(live.spec().averages()[0][..2], [None, None]);
    }

    #[test]
    fn liv044_the_grouping_is_that_of_the_periods_held() {
        let mut live = state(2_000);
        live.set_history(Some(3_000)).unwrap();
        let mut live = run(live);
        live.state.chart.update(&periods(2_000, 5_003)).unwrap();
        live.state.chart.show_all();
        settle(&mut live);
        let held = live.state.chart.spec().clone();
        assert_eq!(held.periods().len(), 3_000);
        let fresh = run(FinancialState::new("chart", held).unwrap());
        let (live, fresh) = (&live.state.chart, &fresh.state.chart);
        assert!(live.grouping() > 1);
        assert_eq!(live.grouping(), fresh.grouping());
        // The same marks: the candles and volumes of both are the same.
        for (live, fresh) in [
            (live.price_plot(), fresh.price_plot()),
            (live.volume_plot(), fresh.volume_plot()),
        ] {
            // Only how often each was drawn differs.
            let text = |plot| {
                format!("{plot:?}")
                    .split("stats:")
                    .next()
                    .unwrap()
                    .to_owned()
            };
            assert_eq!(text(live), text(fresh));
        }
    }

    #[test]
    fn liv041_elsewhere_the_window_keeps_its_periods_and_counts_the_new() {
        let mut state = state(100);
        state.set_history(Some(100)).unwrap();
        assert!(state.show_periods(20, 39));
        assert!(!state.follows());
        state.update(&periods(100, 110)).unwrap();
        assert_eq!(times(&state), (20, 39));
        assert_eq!(state.unseen(), 70);
        // The history has dropped what was in view; the window stays within the data.
        state.update(&periods(110, 150)).unwrap();
        assert_eq!(times(&state).0, 50);
        state.set_follow(true);
        assert_eq!(times(&state), (130, 149));
        assert_eq!(state.unseen(), 0);
    }

    #[test]
    fn liv042_the_toggle_pauses_at_the_end_and_the_key_follows() {
        let mut rt = run(state(100));
        rt.state.chart.set_history(None).unwrap();
        assert!(rt.state.chart.show_periods(80, 99));
        settle(&mut rt);
        rt.click("chart/toolbar/follow");
        settle(&mut rt);
        assert_eq!(rt.state.events, [FinancialEvent::FollowChanged(false)]);
        assert_eq!(rt.take_announcements().len(), 1);
        rt.state.chart.update(&periods(100, 103)).unwrap();
        settle(&mut rt);
        assert_eq!(times(&rt.state.chart), (80, 99));
        assert_eq!(rt.state.chart.unseen(), 3);
        assert!(rt.take_announcements().is_empty());
        rt.click("chart/toolbar/follow");
        settle(&mut rt);
        assert!(rt.state.chart.follows());
        assert_eq!(times(&rt.state.chart), (83, 102));
    }

    #[test]
    fn liv014_show_all_ends_a_pause_of_the_toggle_with_all_periods_in_view() {
        let mut rt = run(state(20));
        rt.state.chart.set_history(None).unwrap();
        settle(&mut rt);
        rt.click("chart/toolbar/follow");
        settle(&mut rt);
        assert!(!rt.state.chart.follows());
        rt.state.events.clear();
        rt.take_announcements();
        rt.click("chart/toolbar/all");
        settle(&mut rt);
        assert!(rt.state.chart.follows());
        assert_eq!(rt.state.events, [FinancialEvent::FollowChanged(true)]);
        assert_eq!(rt.take_announcements().len(), 1);
    }

    #[test]
    fn liv040_late_periods_are_inserted_and_bad_ones_refused() {
        let mut state = state(5);
        let done = state.update(&[period(-1, 90.0)]).unwrap();
        assert_eq!(done.added, 1);
        assert_eq!(state.spec().periods()[0].candle.close, 90.0);
        let mut bad = period(9, 100.0);
        bad.candle.high = 0.0;
        assert_eq!(
            state.update(&[period(8, 1.0), bad]),
            Err(ModelError::InvalidCandle { index: 1 })
        );
        assert_eq!(state.spec().periods().len(), 6);
        assert_eq!(state.set_history(Some(0)), Err(ModelError::InvalidDomain));
    }

    #[test]
    fn liv040_an_empty_chart_takes_its_first_periods() {
        let spec = FinancialSpec::new("Price", Vec::<Period>::new());
        let mut state = FinancialState::new("chart", spec).unwrap();
        state.update(&periods(0, 30)).unwrap();
        assert_eq!(times(&state), (0, 29));
        assert!(state.follows());
    }
}
