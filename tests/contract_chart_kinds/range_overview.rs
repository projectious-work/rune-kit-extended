//! `range-overview@v1` (`RNG`).

use rune_kit_extended::model::chart::{ChartSpec, Live, Mark};
use rune_kit_extended::model::plot::{PaintRole, Primitive, Sample, Window};
use rune_kit_extended::rune::{Key, Runtime};
use rune_kit_extended::view::charts::{ChartEvent, ChartGroup, ChartState};
use rune_kit_extended::view::messages::ChartMessages;

use crate::desk::{
    Desk, Shown, all, apart, chart, chart_mut, click_at, code, colorful, drag, group, group_mut,
    hover, id, let_go, named, near, numbered, pixels, plot_origin, pull, series, small, x_at,
};
use crate::support::{click, node, press, settle};

/// 101 values from x = 0 to x = 100.
fn long() -> ChartSpec {
    let values: Vec<_> = (0_u8..=100).map(|x| f64::from(x % 10) + 5.0).collect();
    numbered().series(series("visits", Mark::Line, all(&values)))
}

/// What the strip shows along x, and where it stands in the window.
struct Strip {
    left: f64,
    right: f64,
    from: f64,
    to: f64,
    y: f32,
}

impl Strip {
    /// The place of a value of x in the strip.
    fn at(&self, x: f64) -> (f32, f32) {
        let part = (x - self.from) / (self.to - self.from);
        (small(self.left + part * (self.right - self.left)), self.y)
    }

    fn per_point(&self) -> f64 {
        (self.to - self.from) / (self.right - self.left)
    }
}

/// The place of the slider with this name.
fn slider(rt: &Runtime<Desk>, name: &str) -> [f32; 4] {
    let all = rt.elements();
    let found = all
        .iter()
        .find(|e| e.role == "slider" && e.accessible_name.as_deref() == Some(name));
    found
        .unwrap_or_else(|| panic!("no slider is named {name}"))
        .rect
}

/// The strip is as wide as the plot, so the plot that shows everything gives its scale.
fn strip(rt: &Runtime<Desk>) -> Strip {
    let plot = chart(&rt.state).plot();
    let (left, _) = plot_origin(rt, "c", plot);
    let all = plot.viewport().x;
    let rect = slider(rt, &ChartMessages::default().overview_window);
    let at = |x: f64| f64::from(left) + x_at(plot, x);
    Strip {
        left: at(all.start()),
        right: at(all.end()),
        from: all.start(),
        to: all.end(),
        y: rect[1] + rect[3] / 2.0,
    }
}

/// A chart with an overview that shows a part of its data.
fn part(from: f64, to: f64) -> (Runtime<Desk>, Strip) {
    let mut rt = Desk::spec(long()).open();
    assert!(chart_mut(&mut rt.state).set_overview(true));
    settle(&mut rt);
    let strip = strip(&rt);
    chart_mut(&mut rt.state)
        .plot_mut()
        .set_x_window(Window::new(from, to).unwrap());
    settle(&mut rt);
    rt.state.core.clear();
    (rt, strip)
}

fn seen(rt: &Runtime<Desk>) -> (f64, f64) {
    let x = chart(&rt.state).plot().viewport().x;
    (x.start(), x.end())
}

fn is(found: (f64, f64), wanted: (f64, f64), by: f64) {
    let close = (found.0 - wanted.0).abs() <= by && (found.1 - wanted.1).abs() <= by;
    assert!(close, "{found:?} is not within {by} of {wanted:?}");
}

/// `RNG-001`: the strip shows all data and is as wide as the plot; a horizontal chart has none.
#[test]
fn rng001_the_strip_is_as_wide_as_the_plot() {
    let (rt, strip) = part(40.0, 60.0);
    assert!(chart(&rt.state).has_overview());
    // The window of 20 units lies over the values 40 to 60 of the strip, not of the chart.
    let window = slider(&rt, &ChartMessages::default().overview_window);
    near(
        f64::from(window[0] + window[2] / 2.0),
        f64::from(strip.at(50.0).0),
        6.0,
    );
    let plot = chart(&rt.state).plot();
    let (left, top) = plot_origin(&rt, "c", plot);
    assert!(
        window[1] >= top + plot.scene().size().1 - 1.0 || window[1] + window[3] <= top + 1.0,
        "the strip covers the plot"
    );
    assert!(strip.left >= f64::from(left) - 1.0);

    let flat = named(&["A", "B"])
        .series(series("a", Mark::Bars, all(&[1.0, 2.0])))
        .horizontal();
    let mut state = ChartState::new("c", flat).unwrap();
    assert!(!state.set_overview(true) && !state.has_overview());
    let mut state = ChartState::new("c", long()).unwrap();
    assert!(!state.has_overview());
    assert!(state.set_overview(true));
    state.set_overview(false);
    assert!(!state.has_overview());
}

fn viewports(rt: &Runtime<Desk>) -> usize {
    rt.state
        .core
        .iter()
        .filter(|(_, e)| matches!(e, ChartEvent::ViewportChanged(_)))
        .count()
}

/// `RNG-002`: a drag of an edge moves it at once, the other stays, and the host gets one event at the end.
#[test]
fn rng002_an_edge_is_dragged() {
    let (mut rt, strip) = part(40.0, 60.0);
    pull(&mut rt, strip.at(40.0), strip.at(20.0));
    is(seen(&rt), (20.0, 60.0), 2.0);
    near(seen(&rt).1, 60.0, 1e-6);
    assert!(
        rt.state.core.is_empty(),
        "nothing is reported while the edge is held: {:?}",
        rt.state.core
    );
    let_go(&mut rt, strip.at(20.0));
    assert_eq!((rt.state.core.len(), viewports(&rt)), (1, 1));
    let start = seen(&rt).0;
    drag(&mut rt, strip.at(60.0), strip.at(85.0));
    is(seen(&rt), (20.0, 85.0), 2.0);
    near(seen(&rt).0, start, 1e-6);
    assert_eq!((rt.state.core.len(), viewports(&rt)), (2, 2));
}

/// `RNG-003`, J1: the middle moves the whole window, a press beside brings it there, and it stays within the data.
#[test]
fn rng003_the_window_is_moved() {
    let (mut rt, strip) = part(40.0, 60.0);
    drag(&mut rt, strip.at(50.0), strip.at(70.0));
    is(seen(&rt), (60.0, 80.0), 2.0);
    near(seen(&rt).1 - seen(&rt).0, 20.0, 1e-6);
    click_at(&mut rt, strip.at(25.0));
    is(seen(&rt), (15.0, 35.0), 2.0);
    near(seen(&rt).1 - seen(&rt).0, 20.0, 1e-6);
    // Beyond the ends: the window keeps its width and ends with the data.
    drag(&mut rt, strip.at(25.0), (1.0, strip.y));
    let (start, end) = seen(&rt);
    assert!(
        start >= strip.from - 1e-6 && start < strip.from + 1.0,
        "{start}"
    );
    near(end - start, 20.0, 1e-6);
    drag(
        &mut rt,
        strip.at(f64::midpoint(start, end)),
        (799.0, strip.y),
    );
    let (start, end) = seen(&rt);
    assert!(end <= strip.to + 1e-6 && end > strip.to - 1.0, "{end}");
    near(end - start, 20.0, 1e-6);
}

/// The colorful pixels of the strip.
fn strip_colors(rt: &mut Runtime<Desk>, strip: &Strip) -> Vec<[u8; 4]> {
    let rect = slider(rt, &ChartMessages::default().overview_window);
    let drawn = pixels(rt);
    let (top, bottom) = (rect[1] + 2.0, rect[1] + rect[3] - 2.0);
    let rows = (0_u8..)
        .map(|r| top + f32::from(r))
        .take_while(|y| *y < bottom);
    let places =
        rows.flat_map(|y| (0_u16..700).map(move |x| (small(strip.left) + f32::from(x), y)));
    places
        .filter(|(x, _)| f64::from(*x) < strip.right)
        .map(|at| drawn.at(at))
        .collect()
}

/// `RNG-004`: the strip follows new data and hidden series.
#[test]
fn rng004_the_strip_follows_data_and_hidden_series() {
    let (mut rt, strip) = part(40.0, 60.0);
    let before = strip_colors(&mut rt, &strip);
    chart_mut(&mut rt.state).set_shown(&id("visits"), false);
    settle(&mut rt);
    let hidden = strip_colors(&mut rt, &strip);
    let changed = before
        .iter()
        .zip(&hidden)
        .filter(|(a, b)| apart(**a, **b) > 20)
        .count();
    assert!(
        changed > 50,
        "the strip still shows the hidden series, {changed} pixels changed"
    );

    let mut state = ChartState::new("c", long()).unwrap();
    state.go_live(Live::new()).unwrap();
    assert!(state.set_overview(true));
    state.set_follow(false);
    let mut rt = Desk::new(Shown::Core(Box::new(state))).open();
    let more: Vec<_> = (101_u16..=200)
        .map(|x| Sample {
            x: f64::from(x),
            y: Some(8.0),
        })
        .collect();
    chart_mut(&mut rt.state)
        .append(&id("visits"), &more)
        .unwrap();
    settle(&mut rt);
    chart_mut(&mut rt.state)
        .plot_mut()
        .set_x_window(Window::new(0.0, 100.0).unwrap());
    settle(&mut rt);
    let window = slider(&rt, &ChartMessages::default().overview_window);
    let (left, _) = plot_origin(&rt, "c", chart(&rt.state).plot());
    let width = chart(&rt.state).plot().scene().size().0;
    // 100 of 200 units are half of the strip.
    near(
        f64::from((window[0] + window[2] / 2.0 - left) / width),
        0.25,
        0.06,
    );
}

/// `RNG-005`: what is outside the window is paler than what is inside.
#[test]
fn rng005_the_outside_is_paler() {
    let spec = numbered().series(series("visits", Mark::Area, all(&[10.0; 101])));
    for dark in [false, true] {
        let mut desk = Desk::spec(spec.clone());
        desk.dark = dark;
        let mut rt = desk.open();
        chart_mut(&mut rt.state).set_overview(true);
        settle(&mut rt);
        let strip = strip(&rt);
        chart_mut(&mut rt.state)
            .plot_mut()
            .set_x_window(Window::new(40.0, 60.0).unwrap());
        settle(&mut rt);
        let drawn = pixels(&mut rt);
        let [inside, left, right] =
            [50.0, 20.0, 80.0].map(|x| colorful(drawn.most_colorful(strip.at(x), 9)));
        assert!(
            left < inside && right < inside,
            "inside {inside}, outside {left} and {right}, dark: {dark}"
        );
    }
}

fn value_of(rt: &mut Runtime<Desk>, name: &str) -> String {
    let found = node(rt, "slider", name);
    crate::desk::strings(&found)
}

fn focus(rt: &mut Runtime<Desk>, name: &str) {
    for _ in 0..30 {
        press(rt, Key::Tab);
        if rt
            .elements()
            .iter()
            .any(|e| e.focused && e.role == "slider" && e.accessible_name.as_deref() == Some(name))
        {
            return;
        }
    }
    panic!("Tab does not reach the slider {name}");
}

/// `RNG-010`, J3: edges and window are sliders with a name and a value, moved by all keys.
#[test]
fn rng010_edges_and_window_are_sliders() {
    let messages = ChartMessages::default();
    let (mut rt, strip) = part(40.0, 60.0);
    assert!(value_of(&mut rt, &messages.overview_start).contains("40"));
    assert!(value_of(&mut rt, &messages.overview_end).contains("60"));
    let window = value_of(&mut rt, &messages.overview_window);
    assert!(window.contains("40") && window.contains("60"), "{window}");

    focus(&mut rt, &messages.overview_start);
    let mut moved = |key: Key| {
        let before = seen(&rt);
        press(&mut rt, key);
        let after = seen(&rt);
        (after.0 - before.0, after.1 - before.1)
    };
    let (small_step, other) = moved(Key::Left);
    assert!(small_step < 0.0 && other == 0.0);
    near(moved(Key::Right).0, -small_step, 1e-6);
    let (page, other) = moved(Key::PageUp);
    assert!(
        page.abs() > small_step.abs() * 1.5 && other == 0.0,
        "{page} and {small_step}"
    );
    near(moved(Key::PageDown).0, -page, 1e-6);
    press(&mut rt, Key::Home);
    near(seen(&rt).0, strip.from, 1.0);
    near(seen(&rt).1, 60.0, 1e-6);

    focus(&mut rt, &messages.overview_end);
    let start = seen(&rt).0;
    press(&mut rt, Key::Left);
    assert!(seen(&rt).1 < 60.0);
    press(&mut rt, Key::End);
    near(seen(&rt).1, strip.to, 1.0);
    near(seen(&rt).0, start, 1e-6);
}

/// `RNG-010`: the window itself moves by keyboard and keeps its width.
#[test]
fn rng010_the_window_moves_by_keyboard() {
    let (mut rt, strip) = part(40.0, 60.0);
    focus(&mut rt, &ChartMessages::default().overview_window);
    let mut last = seen(&rt).0;
    for (key, forward) in [
        (Key::Right, true),
        (Key::Left, false),
        (Key::PageUp, true),
        (Key::PageDown, false),
        (Key::End, true),
        (Key::Home, false),
    ] {
        press(&mut rt, key.clone());
        let (start, end) = seen(&rt);
        near(end - start, 20.0, 1e-6);
        // Whether Page Up goes on or back is left open, as the contract names no direction for it.
        let known = !matches!(key, Key::PageUp | Key::PageDown);
        assert!(
            start != last && (!known || (start > last) == forward),
            "{key:?}: {last} to {start}"
        );
        if key == Key::End {
            near(end, strip.to, 1.0);
        }
        last = start;
    }
    near(last, strip.from, 1.0);
}

/// `RNG-011`: an edge is taken up to 22 points from it, but not further away.
#[test]
fn rng011_an_edge_is_taken_from_near() {
    for (beside, takes) in [(20.0, true), (28.0, false)] {
        let (mut rt, strip) = part(40.0, 60.0);
        let (x, y) = strip.at(60.0);
        drag(&mut rt, (x + beside, y), (x + beside + 60.0, y));
        let (start, _) = seen(&rt);
        assert_eq!(
            (start - 40.0).abs() < 1e-6,
            takes,
            "a press {beside} points beside the right edge"
        );
        let (mut rt, strip) = part(40.0, 60.0);
        let (x, y) = strip.at(40.0);
        drag(&mut rt, (x - beside, y), (x - beside - 60.0, y));
        let (_, end) = seen(&rt);
        assert_eq!(
            (end - 60.0).abs() < 1e-6,
            takes,
            "a press {beside} points beside the left edge"
        );
    }
}

/// `RNG-011`: in a narrow window the outer quarters take the edges and the middle the window.
#[test]
fn rng011_a_narrow_window_has_quarters() {
    // A window of about 32 points: its quarters are 8 points wide.
    let (rt, strip) = part(40.0, 60.0);
    drop(rt);
    let wide = 32.0 * strip.per_point();
    let (from, to) = (50.0 - wide / 2.0, 50.0 + wide / 2.0);
    for (share, left_moves, right_moves) in
        [(0.12, true, false), (0.5, true, true), (0.88, false, true)]
    {
        let (mut rt, strip) = part(from, to);
        let at = strip.at(from + share * wide);
        let by = if share < 0.5 { -80.0 } else { 80.0 };
        drag(&mut rt, at, (at.0 + by, at.1));
        let (start, end) = seen(&rt);
        assert_eq!(
            ((start - from).abs() > 1.0, (end - to).abs() > 1.0),
            (left_moves, right_moves),
            "a press at {share} of the window"
        );
    }
}

// --- Groups ---

fn load(key: &str, height: f64) -> ChartState {
    let values: Vec<_> = (0_u8..=100)
        .map(|x| height * (1.0 + f64::from(x % 7)))
        .collect();
    ChartState::new(
        key,
        ChartSpec::series(numbered(), series("load", Mark::Line, all(&values))),
    )
    .unwrap()
}

fn two() -> Runtime<Desk> {
    let charts = ChartGroup::new(vec![load("cpu", 1.0), load("memory", 123_456.0)]).unwrap();
    Desk::new(Shown::Group(Box::new(charts)))
        .sized(800.0, 700.0)
        .open()
}

fn windows(rt: &Runtime<Desk>) -> Vec<(f64, f64)> {
    let all = group(&rt.state);
    let of = |x: Window| (x.start(), x.end());
    let mut windows: Vec<_> = all
        .charts()
        .iter()
        .map(|c| of(c.plot().viewport().x))
        .collect();
    windows.push(of(all.window()));
    windows
}

fn all_alike(rt: &Runtime<Desk>) -> (f64, f64) {
    let all = windows(rt);
    assert!(
        all.iter()
            .all(|w| (w.0 - all[0].0).abs() < 1e-6 && (w.1 - all[0].1).abs() < 1e-6),
        "{all:?}"
    );
    all[0]
}

/// `RNG-020`, J2: zoom, pan, selection and reset in one chart happen in all.
#[test]
fn rng020_charts_of_a_group_go_together() {
    let mut rt = two();
    let whole = all_alike(&rt);
    click(&mut rt, "cpu/toolbar/zoom-in");
    let near_by = all_alike(&rt);
    assert!(near_by.1 - near_by.0 < (whole.1 - whole.0) * 0.95);

    let plot = group(&rt.state).charts()[1].plot();
    let (left, top) = plot_origin(&rt, "memory", plot);
    let (width, height) = plot.scene().size();
    let at = |part: f32| (left + width * part, top + height / 2.0);
    drag(&mut rt, at(0.6), at(0.4));
    let panned = all_alike(&rt);
    assert!(panned.0 > near_by.0 && (panned.1 - panned.0 - near_by.1 + near_by.0).abs() < 1e-6);

    click(&mut rt, "memory/toolbar/all");
    is(all_alike(&rt), whole, 1e-6);

    click(&mut rt, "cpu/toolbar/select");
    let plot = group(&rt.state).charts()[0].plot();
    let (left, top) = plot_origin(&rt, "cpu", plot);
    let (from, to) = (
        left + small(x_at(plot, 20.0)),
        left + small(x_at(plot, 40.0)),
    );
    drag(&mut rt, (from, top + 60.0), (to, top + 60.0));
    let chosen: Vec<_> = group(&rt.state)
        .charts()
        .iter()
        .map(|c| c.plot().selection().expect("a selection in each chart"))
        .collect();
    assert!(
        (chosen[0].start() - chosen[1].start()).abs() < 1e-6
            && (chosen[0].end() - chosen[1].end()).abs() < 1e-6
    );
    near(chosen[0].start(), 20.0, 1.0);
    near(chosen[0].end(), 40.0, 1.0);
}

/// `RNG-020`: a line in each chart shows where the pointer is in one of them.
#[test]
fn rng020_a_line_in_each_shows_the_pointer() {
    let mut rt = two();
    let plot = group(&rt.state).charts()[0].plot();
    let (left, top) = plot_origin(&rt, "cpu", plot);
    let x = small(x_at(plot, 30.0));
    hover(&mut rt, (left + x, top + 80.0));
    for chart in group(&rt.state).charts() {
        let wanted = small(x_at(chart.plot(), 30.0));
        let upright = |shape: &Primitive| match shape {
            Primitive::Segment { from, to, .. } => {
                (from[0] - to[0]).abs() < 0.1 && (from[0] - wanted).abs() < 4.0
            }
            Primitive::Polyline { points, .. } => {
                points.iter().all(|p| (p[0] - wanted).abs() < 4.0)
            }
            Primitive::Rect {
                rect,
                role: PaintRole::Crosshair,
            } => (rect[0] - wanted).abs() < 4.0 && rect[2] < 4.0,
            _ => false,
        };
        assert!(
            chart.plot().overlay().iter().any(upright),
            "no line at 30: {:?}",
            chart.plot().overlay()
        );
    }
}

/// `RNG-021`: groups that cannot go together are refused.
#[test]
fn rng021_other_groups_are_refused() {
    let words = || {
        ChartState::new(
            "words",
            named(&["A", "B"]).series(series("a", Mark::Line, all(&[1.0, 2.0]))),
        )
        .unwrap()
    };
    let flat = || {
        ChartState::new(
            "flat",
            named(&["A", "B"])
                .series(series("a", Mark::Bars, all(&[1.0, 2.0])))
                .horizontal(),
        )
        .unwrap()
    };
    assert_eq!(code(ChartGroup::new(vec![])), "invalid_domain");
    assert_eq!(
        code(ChartGroup::new(vec![load("a", 1.0), words()])),
        "invalid_domain"
    );
    assert_eq!(
        code(ChartGroup::new(vec![words(), flat()])),
        "invalid_domain"
    );
    assert_eq!(code(ChartGroup::new(vec![flat()])), "invalid_domain");
    assert_eq!(
        code(ChartGroup::new(vec![load("a", 1.0), load("a", 2.0)])),
        "duplicate_id"
    );
    let good = ChartGroup::new(vec![load("a", 1.0), load("b", 2.0)]).unwrap();
    assert_eq!((good.len(), good.is_empty()), (2, false));
}

/// `RNG-022`: plots below one another begin and end at the same place, with narrow and wide labels.
#[test]
fn rng022_plots_of_a_group_are_aligned() {
    let rt = two();
    let edges: Vec<_> = group(&rt.state)
        .charts()
        .iter()
        .zip(["cpu", "memory"])
        .map(|(chart, key)| {
            let left = f64::from(plot_origin(&rt, key, chart.plot()).0);
            (
                left + x_at(chart.plot(), 0.0),
                left + x_at(chart.plot(), 100.0),
            )
        })
        .collect();
    near(edges[0].0, edges[1].0, 0.6);
    near(edges[0].1, edges[1].1, 0.6);
}

/// `RNG-023`: each chart reports its own events, and the host reads and sets the common window.
#[test]
fn rng023_the_host_has_the_common_window() {
    let mut rt = two();
    click(&mut rt, "memory/toolbar/table");
    assert!(
        matches!(
            rt.state.core.as_slice(),
            [(1, ChartEvent::TableToggled(true))]
        ),
        "{:?}",
        rt.state.core
    );
    rt.state.core.clear();
    click(&mut rt, "cpu/toolbar/zoom-in");
    assert!(
        rt.state.core.iter().all(|(at, _)| *at == 0) && viewports(&rt) == 1,
        "{:?}",
        rt.state.core
    );

    let whole = {
        group_mut(&mut rt.state).show_all();
        all_alike(&rt)
    };
    assert!(group_mut(&mut rt.state).set_window(Window::new(10.0, 30.0).unwrap()));
    settle(&mut rt);
    is(all_alike(&rt), (10.0, 30.0), 1e-6);
    group_mut(&mut rt.state).show_all();
    settle(&mut rt);
    is(all_alike(&rt), whole, 1e-6);
    assert_eq!(
        group_mut(&mut rt.state)
            .chart_mut(1)
            .unwrap()
            .spec()
            .title(),
        "Chart"
    );
    assert!(group_mut(&mut rt.state).chart_mut(2).is_none());
}

/// J1: an analyst drags the window to last summer and makes it narrower.
#[test]
fn rng_j1_two_years() {
    let (mut rt, strip) = part(60.0, 100.0);
    drag(&mut rt, strip.at(80.0), strip.at(40.0));
    is(seen(&rt), (20.0, 60.0), 2.0);
    drag(&mut rt, strip.at(60.0), strip.at(45.0));
    is(seen(&rt), (20.0, 45.0), 2.5);
    assert_eq!(viewports(&rt), 2);
}

/// J3: a person reaches the left edge with Tab and widens the range with the arrow keys.
#[test]
fn rng_j3_keyboard() {
    let (mut rt, _) = part(40.0, 60.0);
    focus(&mut rt, &ChartMessages::default().overview_start);
    for _ in 0..3 {
        press(&mut rt, Key::Left);
    }
    let (start, end) = seen(&rt);
    assert!(start < 40.0 && (end - 60.0).abs() < 1e-6);
    assert!(viewports(&rt) >= 1, "the host hears of the new range");
}
