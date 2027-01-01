//! Values of charts and places of maps that the user moves (`value-dragging@v1`), without a window:
//! with the mouse, a finger and the keyboard, for a host that takes them and for one that refuses.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "charts-special", feature = "maps"))]

#[path = "support/window.rs"]
mod window;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::chart::{
    AxisKind, AxisSpec, ChartSpec, Dumbbell, Dumbbells, Goal, Goals, Mark, Series, SpecialSpec, Xy,
    XyAxis, XySeries,
};
use rune_kit_extended::model::map::{MapExtent, MapPlace, MapShapes, MapSpec};
use rune_kit_extended::model::plot::{Sample, Window};
use rune_kit_extended::rune::{
    Cursor, Cx, El, Env, Key, Mods, Runtime, ScrollSpec, TouchPhase, col, el,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{
    ChartState, ChartView, MovedPart, SpecialChart, SpecialItem, SpecialMove, SpecialState,
    ValueMove,
};
use rune_kit_extended::view::map::{MapEvent, MapState, MapView, PlaceMove};
use window::{focused, nodes, press, press_with, rect, settle, tab_to};

const SIZE: (f32, f32) = (700.0, 500.0);

/// What the page shows.
#[allow(clippy::large_enum_variant, reason = "one of them at a time")]
enum Shown {
    Chart(ChartState),
    Special(SpecialState),
    Map(MapState),
}

#[derive(Debug, PartialEq)]
enum Moved {
    Value(ValueMove),
    Special(SpecialMove),
    Place(PlaceMove),
}

struct App {
    shown: Shown,
    /// Whether the host asks for moves, and whether it takes them into its data.
    asks: bool,
    takes: bool,
    moves: Vec<Moved>,
    /// How often the map told of another selection.
    selected: usize,
}

fn chart(app: &App) -> &ChartState {
    let Shown::Chart(chart) = &app.shown else {
        panic!("no chart")
    };
    chart
}

fn chart_mut(app: &mut App) -> &mut ChartState {
    let Shown::Chart(chart) = &mut app.shown else {
        panic!("no chart")
    };
    chart
}

fn special(app: &App) -> &SpecialState {
    let Shown::Special(chart) = &app.shown else {
        panic!("no special chart")
    };
    chart
}

fn special_mut(app: &mut App) -> &mut SpecialState {
    let Shown::Special(chart) = &mut app.shown else {
        panic!("no special chart")
    };
    chart
}

fn map(app: &App) -> &MapState {
    let Shown::Map(map) = &app.shown else {
        panic!("no map")
    };
    map
}

fn map_mut(app: &mut App) -> &mut MapState {
    let Shown::Map(map) = &mut app.shown else {
        panic!("no map")
    };
    map
}

/// A page that scrolls.
fn view(app: &App, cx: &mut Cx<App>) -> El {
    let kit = Kit::neutral(false).with_touch_controls(cx.touch_controls());
    let drawn = match &app.shown {
        Shown::Chart(_) => {
            let mut view = ChartView::new(chart, chart_mut);
            if app.asks {
                view = view.on_move(|a: &mut App, moved, _| {
                    if a.takes {
                        let values = chart(a).spec().all_series()[0].samples.iter();
                        let mut values: Vec<_> = values.map(|s| s.y.unwrap()).collect();
                        values[moved.index] = moved.to.y.unwrap();
                        chart_mut(a).set_spec(bars(&values)).unwrap();
                    }
                    a.moves.push(Moved::Value(moved));
                });
            }
            view.build(app, &kit)
        }
        Shown::Special(_) => {
            let mut view = SpecialChart::new(special, special_mut);
            if app.asks {
                view = view.on_move(|a: &mut App, moved, _| a.moves.push(Moved::Special(moved)));
            }
            view.build(app, &kit)
        }
        Shown::Map(_) => {
            let mut view = MapView::new(map, map_mut).on_event(|a: &mut App, event, _| {
                a.selected += usize::from(matches!(event, MapEvent::Selected(_)));
            });
            if app.asks {
                view = view.on_move(|a: &mut App, moved, _| {
                    if a.takes {
                        map_mut(a).set_spec(places(moved.to)).unwrap();
                    }
                    a.moves.push(Moved::Place(moved));
                });
            }
            view.build(app, &kit)
        }
    };
    col()
        .key("page")
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .child(col().size(660.0, 420.0).child(drawn))
        .child(el().h(900.0))
}

fn run(shown: Shown, asks: bool, takes: bool) -> Runtime<App> {
    let app = App {
        shown,
        asks,
        takes,
        moves: Vec::new(),
        selected: 0,
    };
    let mut rt = Runtime::new(app, view, SIZE, Env::new(false, 1.0));
    settle(&mut rt);
    settle(&mut rt);
    rt
}

fn bars(values: &[f64]) -> ChartSpec {
    let names: Vec<String> = (1..=values.len()).map(|n| format!("Q{n}")).collect();
    let samples = (0_u8..).zip(values).map(|(x, &y)| Sample {
        x: f64::from(x),
        y: Some(y),
    });
    ChartSpec::new(
        "Sales",
        AxisSpec::new("Quarter", AxisKind::Categories(names.into())),
        AxisSpec::new("Euros", AxisKind::Linear),
    )
    .series(Series::new(
        Id::new("sales"),
        "Sales",
        Mark::Bars,
        samples.collect::<Vec<_>>(),
    ))
}

fn sales(asks: bool, takes: bool) -> Runtime<App> {
    let chart = ChartState::new("chart", bars(&[420.0, 310.0, 280.0])).unwrap();
    run(Shown::Chart(chart), asks, takes)
}

fn places(at: [f64; 2]) -> MapSpec {
    let places = vec![MapPlace::new("lyon", "Lyon", at).value(3.0)];
    MapSpec::new("Warehouses", MapShapes::world())
        .extent(MapExtent::EUROPE)
        .places("Pallets", places)
}

/// The first place of the view at which a mouse would take a value.
fn taken(rt: &mut Runtime<App>, key: &str) -> Option<[f32; 2]> {
    let [left, top, width, height] = rect(rt, key);
    let count = |length: f32| {
        (1_u8..)
            .map(|i| f32::from(i) * 7.0)
            .take_while(move |at| *at < length)
    };
    for x in count(width) {
        for y in count(height) {
            rt.pointer_move(left + x, top + y);
            rt.frame(1.0 / 60.0);
            if rt.cursor() == Cursor::Grab {
                return Some([left + x, top + y]);
            }
        }
    }
    None
}

fn hold(rt: &mut Runtime<App>, [x, y]: [f32; 2], by: [f32; 2]) {
    rt.pointer_down(x, y);
    for part in [0.4, 1.0] {
        rt.pointer_move(x + by[0] * part, y + by[1] * part);
        settle(rt);
    }
}

fn drag(rt: &mut Runtime<App>, at: [f32; 2], by: [f32; 2]) {
    hold(rt, at, by);
    rt.pointer_up(at[0] + by[0], at[1] + by[1]);
    settle(rt);
}

fn said(rt: &mut Runtime<App>, words: &str) -> bool {
    let all = nodes(rt);
    let mut texts = all
        .iter()
        .flat_map(|n| [n["name"].as_str(), n["description"].as_str()]);
    texts.any(|text| text.is_some_and(|t| t.contains(words)))
}

const HINT: &str = "press Alt with an arrow key";

fn alt(shift: bool) -> Mods {
    Mods {
        alt: true,
        shift,
        ..Mods::NONE
    }
}

fn first(rt: &Runtime<App>) -> f64 {
    chart(&rt.state).spec().all_series()[0].samples[0]
        .y
        .unwrap()
}

#[test]
fn drv001_no_value_moves_until_the_host_asks() {
    let mut rt = sales(false, true);
    assert_eq!(taken(&mut rt, "chart/plot"), None);
    assert!(!said(&mut rt, HINT));
    tab_to(&mut rt, "chart/plot");
    press(&mut rt, Key::Right);
    press_with(&mut rt, Key::Up, alt(false));
    assert_eq!(first(&rt), 420.0);

    // Alt changes nothing about the other keys of a special chart.
    let goal = Goal::new("output", "Output", Some(60.0), [0.0, 100.0]);
    let spec = SpecialSpec::new("Goals", Goals::new(vec![goal]).unwrap());
    let state = SpecialState::new("special", spec);
    let mut rt = run(Shown::Special(state), false, false);
    tab_to(&mut rt, "special/plot");
    press_with(&mut rt, Key::Text("t".into()), alt(false));
    assert!(special(&rt.state).shows_table());
}

#[test]
fn drv002_drv003_drv006_drv007_a_drag_is_one_move_that_the_host_takes() {
    let mut rt = sales(true, true);
    assert!(said(&mut rt, HINT));
    let at = taken(&mut rt, "chart/plot").unwrap();
    hold(&mut rt, at, [0.0, 60.0]);
    assert_eq!(rt.cursor(), Cursor::Grabbing);
    assert_eq!(rt.state.moves, [], "nothing is told on the way");
    let shown = first(&rt);
    assert!(
        shown < 400.0,
        "the chart shows the value on its way: {shown}"
    );
    rt.pointer_up(at[0], at[1] + 60.0);
    settle(&mut rt);
    let [Moved::Value(moved)] = &rt.state.moves[..] else {
        panic!("{:?}", rt.state.moves)
    };
    assert_eq!((moved.series.as_str(), moved.index), ("sales", 0));
    assert_eq!(moved.from.y, Some(420.0));
    assert_eq!(moved.to.y, Some(shown));
    assert_eq!(first(&rt), shown, "the host took it");
    assert_eq!(focused(&rt), "chart/plot");
}

#[test]
fn drv006_a_value_beyond_the_axis_is_still_said() {
    let mut rt = sales(true, false);
    let at = taken(&mut rt, "chart/plot").unwrap();
    hold(&mut rt, at, [0.0, -60.0]);
    let shown = first(&rt);
    assert!(shown > 450.0, "{shown}");
    assert!(said(&mut rt, &format!("Sales: {shown}")));
}

#[test]
fn drv003_drv004_a_refused_or_broken_drag_leaves_the_data() {
    let mut rt = sales(true, false);
    let at = taken(&mut rt, "chart/plot").unwrap();
    drag(&mut rt, at, [0.0, 60.0]);
    assert_eq!(rt.state.moves.len(), 1);
    assert_eq!(first(&rt), 420.0, "refused");

    hold(&mut rt, at, [0.0, 60.0]);
    press(&mut rt, Key::Escape);
    assert_eq!(first(&rt), 420.0, "broken off");
    rt.pointer_up(at[0], at[1] + 60.0);
    settle(&mut rt);
    drag(&mut rt, at, [0.0, 0.0]);
    assert_eq!(rt.state.moves.len(), 1);

    // No handle is left where the value is out of view.
    let part = Window::new(1.55, 2.5).unwrap();
    chart_mut(&mut rt.state).plot_mut().set_x_window(part);
    settle(&mut rt);
    assert!(rt.find("chart/grip").is_none());
}

#[test]
fn drv005_new_data_end_a_drag() {
    let mut rt = sales(true, true);
    let at = taken(&mut rt, "chart/plot").unwrap();
    hold(&mut rt, at, [0.0, 60.0]);
    chart_mut(&mut rt.state)
        .set_spec(bars(&[100.0, 200.0]))
        .unwrap();
    settle(&mut rt);
    rt.pointer_up(at[0], at[1] + 60.0);
    settle(&mut rt);
    assert_eq!(rt.state.moves, []);
    assert_eq!(first(&rt), 100.0);
}

#[test]
fn drv012_the_keys_move_the_current_value() {
    let mut rt = sales(true, true);
    tab_to(&mut rt, "chart/plot");
    press(&mut rt, Key::Right);
    for (key, up) in [
        (Key::Up, true),
        (Key::Down, false),
        (Key::Right, true),
        (Key::Left, false),
    ] {
        let before = first(&rt);
        press_with(&mut rt, key, alt(false));
        assert_eq!(first(&rt) > before, up);
        assert_ne!(first(&rt), before);
    }
    assert_eq!(rt.state.moves.len(), 4);
}

fn touch(rt: &mut Runtime<App>, from: [f32; 2], by: [f32; 2]) {
    let mut send = |phase, part: f32, time| {
        rt.touch(
            1,
            phase,
            from[0] + by[0] * part,
            from[1] + by[1] * part,
            time,
        );
        rt.frame(1.0 / 60.0);
    };
    send(TouchPhase::Started, 0.0, 0.0);
    if by == [0.0, 0.0] {
        // A tap is short, or it is a finger that rests.
        send(TouchPhase::Ended, 1.0, 0.08);
        return settle(rt);
    }
    for step in 1..=10_u8 {
        let part = f32::from(step) / 10.0;
        send(TouchPhase::Moved, part, 0.02 * f64::from(step));
    }
    send(TouchPhase::Moved, 1.0, 0.6);
    send(TouchPhase::Ended, 1.0, 0.8);
    settle(rt);
}

fn page_top(rt: &Runtime<App>) -> f32 {
    rect(rt, "chart/plot")[1]
}

#[test]
fn drv030_drv031_a_finger_scrolls_the_page_unless_it_pulls_the_handle() {
    let mut rt = sales(true, true);
    rt.set_touch_controls(true);
    settle(&mut rt);
    settle(&mut rt);
    let at = taken(&mut rt, "chart/plot").unwrap();
    let at = [at[0], at[1] + 4.0];
    let top = page_top(&rt);
    touch(&mut rt, at, [0.0, -60.0]);
    assert!(page_top(&rt) < top, "the page scrolls");
    assert_eq!(rt.state.moves, []);
    let at = [at[0], at[1] + page_top(&rt) - top];
    let top = page_top(&rt);

    touch(&mut rt, at, [0.0, 0.0]);
    let [x, y, width, height] = rect(&rt, "chart/grip");
    assert!(width >= 44.0 && height >= 44.0);
    let middle = [x + width / 2.0, y + height / 2.0];
    touch(&mut rt, middle, [0.0, 50.0]);
    assert_eq!(page_top(&rt), top, "the page stays");
    assert_eq!(rt.state.moves.len(), 1);
    assert!(first(&rt) < 420.0);

    // The handle is over its bar; a tap on it still chooses there.
    let [x, y, width, height] = rect(&rt, "chart/grip");
    touch(&mut rt, [x + width / 2.0, y + height / 2.0], [0.0, 0.0]);
    assert!(rt.find("chart/grip").is_some());
    assert_eq!(rt.state.moves.len(), 1);
}

fn two(spec: SpecialSpec) -> Runtime<App> {
    run(
        Shown::Special(SpecialState::new("special", spec)),
        true,
        false,
    )
}

fn special_moves(rt: &Runtime<App>) -> Vec<(SpecialItem, MovedPart, f64, f64)> {
    let moves = rt.state.moves.iter().map(|moved| match moved {
        Moved::Special(m) => (m.item.clone(), m.part, m.from, m.to),
        other => panic!("{other:?}"),
    });
    moves.collect()
}

#[test]
fn drv040_drv043_both_values_of_an_item_move_within_their_scale() {
    let goal = Goal::new("output", "Output", Some(60.0), [0.0, 100.0]).target(80.0);
    let mut rt = two(SpecialSpec::new("Goals", Goals::new(vec![goal]).unwrap()));
    assert!(said(&mut rt, "second value"));
    tab_to(&mut rt, "special/plot");
    press(&mut rt, Key::Right);
    press_with(&mut rt, Key::Right, alt(false));
    press_with(&mut rt, Key::Left, alt(true));
    let moves = special_moves(&rt);
    assert_eq!(moves.len(), 2, "{moves:?}");
    assert_eq!(moves[0].0, SpecialItem::Entry(Id::new("output")));
    assert_eq!((moves[0].1, moves[0].2), (MovedPart::Value, 60.0));
    assert!(moves[0].3 > 60.0);
    assert_eq!((moves[1].1, moves[1].2), (MovedPart::Target, 80.0));
    assert!(moves[1].3 < 80.0);

    let at = taken(&mut rt, "special/plot").unwrap();
    drag(&mut rt, at, [900.0, 0.0]);
    let moves = special_moves(&rt);
    assert_eq!(moves.last().unwrap().3, 100.0, "the end of the scale");

    let row = Dumbbell::new("north", "North", Some(20.0), Some(40.0));
    let both = Dumbbells::new(vec![row], ["Before".into(), "After".into()]).unwrap();
    let mut rt = two(SpecialSpec::new("Hours", both));
    let at = taken(&mut rt, "special/plot").unwrap();
    drag(&mut rt, at, [30.0, 0.0]);
    let moves = special_moves(&rt);
    assert_eq!((moves[0].1, moves[0].2), (MovedPart::From, 20.0));
}

#[test]
fn drv042_drv044_points_move_and_functions_stay() {
    let points = XySeries::new(
        "points",
        "Points",
        vec![(1.0, Some(20.0)), (3.0, Some(50.0))],
    );
    let law = XySeries::function("law", "Law", |x| x);
    let set = Xy::new(vec![points.clone()]).unwrap();
    let set = set.axes(XyAxis::default(), XyAxis::default().ends(0.0, 60.0));
    let mut rt = two(SpecialSpec::new("Law", set.unwrap()));
    let at = taken(&mut rt, "special/plot").unwrap();
    drag(&mut rt, at, [0.0, -900.0]);
    assert_eq!(special_moves(&rt)[0].3, 60.0, "the end that the host set");
    let mut rt = two(SpecialSpec::new("Law", Xy::new(vec![points]).unwrap()));
    let at = taken(&mut rt, "special/plot").unwrap();
    drag(&mut rt, at, [40.0, -30.0]);
    let moves = special_moves(&rt);
    let SpecialItem::Value { series, at } = &moves[0].0 else {
        panic!("{moves:?}")
    };
    assert_eq!((series.as_str(), *at), ("points", 0));
    assert!(moves[0].3 > 20.0);
    let mut rt = two(SpecialSpec::new("Law", Xy::new(vec![law]).unwrap()));
    assert_eq!(taken(&mut rt, "special/plot"), None);
    assert!(!said(&mut rt, HINT));
}

#[test]
fn drv050_drv052_a_place_moves_both_ways() {
    let state = MapState::new("map", places([4.84, 45.76])).unwrap();
    let mut rt = run(Shown::Map(state), true, true);
    assert!(said(&mut rt, HINT));
    let at = taken(&mut rt, "map/plot").unwrap();
    hold(&mut rt, at, [30.0, -20.0]);
    assert_eq!(
        rt.state.selected, 1,
        "the place is selected, as after a click"
    );
    assert!(said(&mut rt, "north"), "the box says where it is");
    rt.pointer_up(at[0] + 30.0, at[1] - 20.0);
    settle(&mut rt);
    let [Moved::Place(moved)] = &rt.state.moves[..] else {
        panic!("{:?}", rt.state.moves)
    };
    assert_eq!((moved.place.as_str(), moved.from), ("lyon", [4.84, 45.76]));
    assert!(moved.to[0] > 4.84 && moved.to[1] > 45.76, "{moved:?}");
    let before = moved.to;
    press_with(&mut rt, Key::Left, alt(false));
    let Some(Moved::Place(next)) = rt.state.moves.get(1) else {
        panic!("{:?}", rt.state.moves)
    };
    assert_eq!(next.from, before, "the host took the first move");
    assert!(
        next.to[0] < before[0] && next.to[1] == before[1],
        "{next:?}"
    );
}
