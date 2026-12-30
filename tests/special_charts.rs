//! The special charts (`gauge-charts@v1`, `distribution-charts@v1`, `scientific-charts@v1`,
//! `polar-charts@v1`, `range-charts@v1`, `xy-charts@v1` and `tally-and-lens@v1`) without a window. It also writes
//! pictures to `target/gallery/special-charts/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "charts-special")]

use std::path::Path;

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::chart::{
    AxisKind, BoxGroup, Detail, Distribution, Dumbbell, Dumbbells, EventRow, Events, Field, Flow,
    Formula, Funnel, Gauge, Goal, Goals, Hexbin, Horizon, Marimekko, Pie, PieRest, PieSlice, Polar,
    PolarMark, PolarSeries, Radar, RadarAxis, Record, Records, Shade, Smith, SmithPoint,
    SmithSeries, SpecialData, SpecialSeries, SpecialSpec, Stage, Tally, TallyGroup, Ternary,
    TernaryPoint, Variable, Xy, XyAxis, XyMark, XySeries,
};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, WheelEvent, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{SpecialChart, SpecialEvent, SpecialItem, SpecialState};

#[path = "../examples/gallery/special/data.rs"]
mod data;

struct App {
    chart: SpecialState,
    events: Vec<SpecialEvent>,
    dark: bool,
    touch: bool,
    size: [f32; 2],
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark).with_touch_controls(app.touch);
    let chart = SpecialChart::new(|a: &App| &a.chart, |a: &mut App| &mut a.chart)
        .on_event(|a: &mut App, event, _| a.events.push(event))
        .build(app, &kit);
    let [wide, high] = app.size;
    let page = col()
        .key("page")
        .w_full()
        .h_full()
        .fill(kit.c.bg_base)
        .padding(8.0);
    page.child(col().size(wide - 16.0, high - 16.0).child(chart))
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
}

fn run(chart: SpecialState, size: [f32; 2], dark: bool) -> Runtime<App> {
    let app = App {
        chart,
        events: Vec::new(),
        dark,
        touch: false,
        size,
    };
    let mut rt = Runtime::new(app, view, (size[0], size[1]), Env::new(false, 1.0));
    // The sizes of the chart are known after a layout and a second build.
    settle(&mut rt);
    settle(&mut rt);
    rt
}

fn picture(rt: &mut Runtime<App>, size: (u32, u32)) -> Vec<u8> {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let atlas = &rt.text.atlas;
    let scene = Scene::new(&rt.instances, atlas, &rt.images, size, rt.clear_color())
        .srgb_blend(true)
        .fade_stops(rt.fade_stops())
        .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size.0, size.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    pixels
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(folder: &Path, name: &str, size: (u32, u32), pixels: &[u8]) {
    std::fs::create_dir_all(folder).unwrap();
    let png = rune_kit_extended::rune::image::encode_png_rgba8(size.0, size.1, pixels);
    std::fs::write(folder.join(name), png.unwrap()).unwrap();
}

/// All samples: the name, the data and the picture of them.
fn samples() -> Vec<(&'static str, SpecialSpec, usize)> {
    let spec = Result::<SpecialSpec, ModelError>::unwrap;
    vec![
        ("gauge", spec(data::gauge()), 0),
        ("bullet", spec(data::goals()), 0),
        ("funnel", spec(data::funnel()), 0),
        ("radar", spec(data::radar()), 0),
        ("violin", spec(data::cycle_times()), 0),
        ("ridge", spec(data::cycle_times()), 1),
        ("swarm", spec(data::cycle_times()), 2),
        ("marimekko", spec(data::sales()), 0),
        ("horizon", spec(data::temperatures()), 0),
        ("matrix", spec(data::trials(false)), 0),
        ("parallel", spec(data::trials(true)), 1),
        ("contour", spec(data::plate()), 0),
        ("spectrogram", spec(data::sound()), 1),
        ("hexbin", spec(data::pairs()), 0),
        ("wind", spec(data::wind()), 0),
        ("antenna", spec(data::antennas()), 0),
        ("ternary", spec(data::soils()), 0),
        ("smith", spec(data::matching()), 0),
        ("requests", spec(data::requests()), 0),
        ("reading", spec(data::reading(2)), 0),
        ("events", spec(data::stops()), 0),
        ("waves", spec(data::waves()), 0),
        (
            "plotted",
            spec(data::plotted(Formula::new("1/x").unwrap())),
            0,
        ),
        ("spring", spec(data::spring()), 0),
        ("courses", spec(data::courses()), 0),
        ("filter", spec(data::filter()), 0),
        ("sent", spec(data::sent()), 0),
        ("push", spec(data::push()), 0),
        ("arrows", spec(data::current()), 0),
        ("streams", spec(data::current()), 1),
        ("tally", spec(data::canteen()), 0),
        ("detail", spec(data::motor()), 0),
        ("lap", spec(data::lap()), 0),
    ]
}

/// Pictures of all kinds: plain, with the readout of an item and, where it is narrow, the table.
fn pictures(look: &str, size: (u32, u32), dark: bool) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/special-charts");
    for (name, spec, shape) in samples() {
        let mut state = SpecialState::new("chart", spec);
        state.set_shape(shape);
        let mut rt = run(state, [size.0 as f32, size.1 as f32], dark);
        let shot = |rt: &mut Runtime<App>, what: &str| {
            let pixels = picture(rt, size);
            save(&folder, &format!("{name}-{look}{what}.png"), size, &pixels);
        };
        shot(&mut rt, "");
        click(&mut rt, "chart/plot");
        press(&mut rt, Key::Escape);
        for _ in 0..3 {
            press(&mut rt, Key::Down);
        }
        shot(&mut rt, "-item");
        if look == "narrow" {
            press(&mut rt, letter("t"));
            shot(&mut rt, "-table");
        }
    }
}

#[test]
fn pictures_in_light() {
    pictures("light", (720, 440), false);
}

#[test]
fn pictures_in_dark() {
    pictures("dark", (720, 440), true);
}

#[test]
fn pictures_at_the_width_of_a_phone() {
    pictures("narrow", (360, 440), false);
}

fn press(rt: &mut Runtime<App>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(rt);
}

fn letter(c: &str) -> Key {
    Key::Text(c.into())
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn tree(rt: &mut Runtime<App>) -> String {
    rt.accessibility_json().to_string()
}

const WIDE: [f32; 2] = [720.0, 440.0];

/// A chart whose plot has the focus and no current item.
fn focused(spec: SpecialSpec, shape: usize) -> Runtime<App> {
    let mut state = SpecialState::new("chart", spec);
    assert!(state.set_shape(shape) || shape == 0);
    let mut rt = run(state, WIDE, false);
    click(&mut rt, "chart/plot");
    press(&mut rt, Key::Escape);
    rt.state.events.clear();
    rt
}

fn value(series: &str, at: usize) -> Option<SpecialItem> {
    let series = Id::new(series);
    Some(SpecialItem::Value { series, at })
}

fn entry(id: &str) -> Option<SpecialItem> {
    Some(SpecialItem::Entry(Id::new(id)))
}

/// Reads the samples whose place leaves `part` of 3 by keyboard and as a table.
fn read(part: usize) {
    let first_and_header = [
        ("gauge", "Reached", ""),
        ("bullet", "107.2 %", "Of the target"),
        ("funnel", "100 %", "Of the one before"),
        ("radar", "8 points", "Axis"),
        ("violin", "Median", "Bandwidth"),
        ("marimekko", "51.9 %", "Of the column"),
        ("horizon", "Mill 1", "Place"),
        ("matrix", "m/min", "Roughness"),
        ("contour", "°C", "Column"),
        ("hexbin", "Points: 1", "Points"),
        ("wind", "310 h", "Angle"),
        ("ternary", "Valley 1", "Clay"),
        ("tally", "Very good", "Of all"),
        ("lap", "km/h", "Speed"),
        ("smith", "GHz", "Standing wave ratio"),
    ];
    for (name, spec, shape) in samples().into_iter().skip(part).step_by(3) {
        let mut rt = focused(spec, shape);
        assert_eq!(rt.state.chart.current(), None, "{name}");
        press(&mut rt, Key::Down);
        let first = rt.state.chart.current();
        assert!(first.is_some(), "{name}");
        press(&mut rt, Key::End);
        for key in [Key::Left, Key::Up, Key::Down, Key::Right, Key::Home] {
            press(&mut rt, key);
        }
        assert_eq!(rt.state.chart.current(), first, "{name}");
        press(&mut rt, Key::Enter);
        let chosen = first.map(SpecialEvent::Activated);
        assert_eq!(rt.state.events.pop(), chosen, "{name}");
        let read = tree(&mut rt);
        // An item out of view moves the plane.
        rt.state.events.retain(|e| *e != SpecialEvent::ViewChanged);
        press(&mut rt, letter("t"));
        assert_eq!(
            rt.state.events,
            [SpecialEvent::TableToggled(true)],
            "{name}"
        );
        assert!(rt.state.chart.shows_table());
        let mut table = tree(&mut rt);
        assert!(table.contains("column-header"), "{name}: {table}");
        for key in [Key::Down, Key::PageDown, Key::End, Key::Right, Key::Home] {
            press(&mut rt, key);
        }
        table += &tree(&mut rt);
        if let Some((_, said, header)) = first_and_header.iter().find(|f| f.0 == name)
            && !header.is_empty()
        {
            assert!(
                read.contains(said) || table.contains(said),
                "{name}: {said}: {read}"
            );
            assert!(table.contains(header), "{name}: {header}: {table}");
        }
    }
}

#[test]
fn every_kind_is_read_by_keyboard_and_as_a_table() {
    read(0);
}

#[test]
fn every_second_kind_is_read_by_keyboard_and_as_a_table() {
    read(1);
}

#[test]
fn every_third_kind_is_read_by_keyboard_and_as_a_table() {
    read(2);
}

#[test]
fn another_picture_of_the_same_data_is_one_key_away() {
    let mut rt = focused(data::cycle_times().unwrap(), 0);
    press(&mut rt, letter("v"));
    press(&mut rt, letter("v"));
    press(&mut rt, letter("v"));
    let shapes = [1, 2, 0].map(SpecialEvent::ShapeChanged);
    assert_eq!(rt.state.events, shapes);
    rt.state.events.clear();
    click(&mut rt, "chart/shape/2");
    assert_eq!(rt.state.events, [SpecialEvent::ShapeChanged(2)]);
    assert_eq!(rt.state.chart.shape(), 2);
    // A chart with one picture leaves the key to what is around it.
    let mut rt = focused(data::gauge().unwrap(), 0);
    press(&mut rt, letter("v"));
    assert!(rt.state.events.is_empty());
    assert!(!rt.state.chart.set_shape(1));
}

#[test]
fn a_hidden_series_is_skipped_and_comes_back() {
    let mut rt = focused(data::radar().unwrap(), 0);
    let b = Id::new("b");
    click(&mut rt, "chart/legend/1");
    let id = b.clone();
    assert_eq!(
        rt.state.events,
        [SpecialEvent::SeriesToggled { id, shown: false }]
    );
    assert!(!rt.state.chart.is_shown(&b));
    click(&mut rt, "chart/plot");
    press(&mut rt, Key::Escape);
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Down);
    assert_eq!(rt.state.chart.current(), value("c", 0));
    // Around the middle there is no end.
    press(&mut rt, Key::Left);
    assert_eq!(rt.state.chart.current(), value("c", 5));
    // The place without a value is read as such, not skipped.
    for _ in 0..3 {
        press(&mut rt, Key::Left);
    }
    assert_eq!(rt.state.chart.current(), value("c", 2));
    assert!(tree(&mut rt).contains("no value"));
    assert!(rt.state.chart.set_shown(&b, true));
    assert!(rt.state.chart.is_shown(&b));
    assert!(!rt.state.chart.set_shown(&Id::new("gone"), false));
}

fn at(rt: &mut Runtime<App>, share: [f32; 2]) -> [f32; 2] {
    let ([x, y, wide, high], _) = rt.presented("chart/surface").unwrap();
    [x + wide * share[0], y + high * share[1]]
}

#[test]
fn a_press_keeps_the_readout_and_chooses_the_item() {
    let mut rt = focused(data::funnel().unwrap(), 0);
    let [x, y] = at(&mut rt, [0.5, 0.3]);
    rt.pointer_move(x, y);
    settle(&mut rt);
    assert!(tree(&mut rt).contains("63.3 %"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(&mut rt);
    assert_eq!(rt.state.chart.current(), entry("product"));
    let chosen = entry("product").map(SpecialEvent::Activated);
    assert_eq!(rt.state.events.pop(), chosen);
    // A press that ends elsewhere chooses nothing.
    let to = at(&mut rt, [0.5, 0.9]);
    rt.pointer_down(x, y);
    rt.pointer_move(to[0], to[1]);
    rt.pointer_up(to[0], to[1]);
    settle(&mut rt);
    assert!(rt.state.events.is_empty(), "{:?}", rt.state.events);
}

#[test]
fn a_range_is_drawn_along_an_axis_and_taken_away_by_a_press() {
    let mut rt = focused(data::trials(true).unwrap(), 1);
    // The second of four axes.
    let [x, _] = at(&mut rt, [0.352, 0.0]);
    let [_, top] = at(&mut rt, [0.0, 0.35]);
    let [_, low] = at(&mut rt, [0.0, 0.6]);
    rt.pointer_move(x, top);
    rt.pointer_down(x, top);
    rt.pointer_move(x, low - 20.0);
    rt.pointer_move(x, low);
    settle(&mut rt);
    let held = rt.state.chart.ranges()[1];
    assert!(rt.state.events.is_empty());
    rt.pointer_up(x, low);
    settle(&mut rt);
    let [from, to] = rt.state.chart.ranges()[1].unwrap();
    assert_eq!(held, Some([from, to]));
    assert!(from > 288.0 && to < 417.0 && from < to, "{from} {to}");
    assert_eq!(rt.state.events, [SpecialEvent::RangesChanged]);
    assert!(tree(&mut rt).contains("of 150 records are inside the ranges."));
    rt.state.events.clear();
    rt.pointer_down(x, top);
    rt.pointer_up(x, top);
    settle(&mut rt);
    assert_eq!(rt.state.chart.ranges(), [None; 4]);
    assert_eq!(rt.state.events, [SpecialEvent::RangesChanged]);
}

#[test]
fn a_range_is_set_by_keyboard() {
    let mut rt = focused(data::trials(true).unwrap(), 1);
    press(&mut rt, Key::Home);
    assert_eq!(rt.state.chart.current(), entry("t0"));
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Left);
    press(&mut rt, letter("["));
    let first = rt.state.chart.ranges()[1].unwrap();
    press(&mut rt, Key::Down);
    press(&mut rt, letter("]"));
    let second = rt.state.chart.ranges()[1].unwrap();
    assert_ne!(first, second);
    assert!(second[0] <= second[1]);
    assert_eq!(
        rt.state.events,
        [SpecialEvent::RangesChanged, SpecialEvent::RangesChanged]
    );
    press(&mut rt, Key::Backspace);
    assert_eq!(rt.state.chart.ranges(), [None; 4]);
    assert!(rt.state.chart.set_range(0, Some([80.0, 120.0])));
    assert!(!rt.state.chart.set_range(0, Some([120.0, 80.0])));
    assert!(!rt.state.chart.set_range(9, None));
    settle(&mut rt);
    click(&mut rt, "chart/clear");
    assert_eq!(rt.state.chart.ranges(), [None; 4]);
}

#[test]
fn new_data_keep_what_the_user_chose() {
    let mut rt = focused(data::radar().unwrap(), 0);
    let chart = &mut rt.state.chart;
    assert!(chart.set_shown(&Id::new("a"), false));
    settle(&mut rt);
    press(&mut rt, Key::Home);
    assert_eq!(rt.state.chart.current(), value("b", 0));
    let axes = ["x", "y", "z"].map(RadarAxis::new).to_vec();
    let series = ["b", "a"].map(|id| SpecialSeries::new(id, id, vec![Some(1.0); 3]));
    let radar = Radar::new(axes, series.to_vec()).unwrap();
    rt.state.chart.set_spec(SpecialSpec::new("New", radar));
    settle(&mut rt);
    assert_eq!(rt.state.chart.current(), value("b", 0));
    assert!(!rt.state.chart.is_shown(&Id::new("a")));
    rt.state.chart.set_spec(data::gauge().unwrap());
    settle(&mut rt);
    assert_eq!(rt.state.chart.current(), None);
}

/// The same for ranges, events, curves and vectors.
fn odd_curves(rows: &[Vec<Option<f64>>]) -> Vec<SpecialSpec> {
    let mut out = Vec::new();
    let mut add =
        |data: SpecialData| out.push(SpecialSpec::new("Odd", data).axes("X", "Y").unit("u"));
    for row in rows {
        let v = |i: usize| row.get(i).copied().flatten();
        let number = |i| v(i).unwrap_or(f64::NAN);
        let ends = |i: usize| Dumbbell::new(i.to_string(), "D", v(i), v(3));
        let names = || ["", "\u{202e}"].map(String::from);
        if let Ok(ranges) = Dumbbells::new((0..row.len()).map(ends).collect(), names()) {
            add(ranges.clone().axis(false).into());
            add(ranges.scale(0.0, 3.0).unwrap().into());
        }
        let at: Vec<f64> = (0..row.len()).map(number).collect();
        for kind in [AxisKind::Linear, AxisKind::Time] {
            if let Ok(events) = Events::new(vec![EventRow::new("e", "", at.clone())], kind) {
                add(events.into());
            }
        }
        for mark in [
            XyMark::Points,
            XyMark::Line,
            XyMark::Both,
            XyMark::Steps,
            XyMark::Stems,
        ] {
            let points: Vec<_> = (0..row.len()).map(|i| (number(i), v(3))).collect();
            let series = XySeries::new("s", "S", points).mark(mark);
            let series = vec![series, XySeries::cumulative("c", "C", row)];
            let Ok(xy) = Xy::new(series) else { continue };
            let log = XyAxis::default().log();
            if let Ok(both) = xy.clone().axes(log, log) {
                add(both.into());
            }
            if let Ok(equal) = xy.clone().equal() {
                add(equal.into());
            }
            add(xy.through_zero().into());
        }
        if row.len() == 4 {
            let vector = |i: usize| Some([number(i), number(3 - i)]);
            let ends = vec![0.0, 1.0];
            if let Ok(flow) = Flow::new(ends.clone(), ends, (0..4).map(vector).collect()) {
                add(flow.into());
            }
        }
    }
    for wild in [
        "1/x",
        "0/0",
        "x^x^x",
        "sin(1/x)",
        "tan(x)",
        "1e308 x",
        "floor(x)/x",
        "ln(x)",
    ] {
        let series = XySeries::formula("w", Formula::new(wild).unwrap());
        add(Xy::new(vec![series]).unwrap().into());
    }
    let nowhere = XySeries::course("n", "N", [0.0, 1.0], |_| [f64::NAN; 2]);
    add(Xy::new(vec![nowhere]).unwrap().into());
    out
}

/// The same for rings of counted things, colors along lines and parts shown larger.
fn odd_rings_and_parts(rows: &[Vec<Option<f64>>]) -> Vec<SpecialSpec> {
    let mut out = Vec::new();
    for counts in [
        vec![],
        vec![0, 0],
        vec![1],
        vec![0, 1, 0],
        vec![u32::MAX; 3],
        vec![1; 100],
        vec![0; 100],
        vec![9_999, 1, 1, 1, 1, 1, 1],
    ] {
        let titles = ["", "\u{202e}\n", "Short", &"long ".repeat(100)].map(String::from);
        let group = |(i, count): (usize, &u32)| {
            TallyGroup::new(i.to_string(), titles[i % 4].clone(), *count)
        };
        let made = Tally::new(counts.iter().enumerate().map(group).collect()).unwrap();
        out.push(SpecialSpec::new("Odd", made.of("x".repeat(500))));
    }
    for row in rows {
        for mark in [XyMark::Points, XyMark::Both, XyMark::Steps, XyMark::Stems] {
            let points: Vec<_> = (0_u8..).zip(row).map(|(i, v)| (f64::from(i), *v)).collect();
            for shade in [Shade::height(), Shade::values("", "", row.clone())] {
                let series = XySeries::new("s", "S", points.clone()).mark(mark);
                let Ok(made) = Xy::new(vec![series.shaded(shade)]) else {
                    continue;
                };
                let detail = Detail::new([0.0, 1e-9], [-1e300, 5.0]).unwrap();
                let spec = SpecialSpec::new("Odd", made);
                out.push(spec.detail(detail.title("y".repeat(500))).unwrap());
            }
        }
    }
    for wild in ["1/x", "0/0", "sin(1/x)", "1e308 x"] {
        let series = XySeries::formula("w", Formula::new(wild).unwrap());
        let shade = Shade::rule("Wild", "", |[x, y]| y / x);
        out.push(SpecialSpec::new(
            "Odd",
            Xy::new(vec![series.shaded(shade)]).unwrap(),
        ));
    }
    out
}

/// Data at the edge of what the kinds take: without values, with values that are no numbers, huge,
/// tiny and all the same.
fn odd() -> Vec<SpecialSpec> {
    let mut out = Vec::new();
    let mut add =
        |data: SpecialData| out.push(SpecialSpec::new("Odd", data).axes("X", "Y").unit("u"));
    let rows = [
        vec![],
        vec![None; 4],
        vec![Some(f64::NAN), Some(f64::INFINITY), None, Some(1.0)],
        vec![Some(1e300), Some(-1e300), Some(0.0), Some(5.0)],
        vec![Some(1e-300), Some(2e-300), Some(0.0), Some(0.0)],
        vec![Some(7.0); 4],
        vec![Some(-3.0), Some(-1.0), Some(-2.0), Some(-9.0)],
    ];
    for row in rows.clone() {
        let series = || vec![SpecialSeries::new("s", "\u{202e}\n", row.clone())];
        let v = |i: usize| row.get(i).copied().flatten();
        let goal = |i| Goal::new(format!("{i}"), "Goal", v(i), [0.0, 10.0]).target(3.0);
        add(Gauge::new(goal(0)).unwrap().into());
        add(Goals::new((0..row.len()).map(goal).collect())
            .unwrap()
            .into());
        let stage = |i: usize| Stage::new(i.to_string(), "x".repeat(500), v(i));
        add(Funnel::new((0..row.len()).map(stage).collect())
            .unwrap()
            .into());
        let axes = ["a", "b", "c", "d"].map(RadarAxis::new).to_vec();
        add(Radar::new(axes, series()).unwrap().into());
        let group = BoxGroup::new(Id::new("g"), "G", row.clone());
        add(Distribution::new(vec![group]).unwrap().into());
        let columns = ["a", "b", "c", "d"].map(String::from).to_vec();
        add(Marimekko::new(columns, series()).unwrap().into());
        let x = vec![0.0, 1.0, 2.0, 3.0];
        let horizon = Horizon::new(x, AxisKind::Linear, series()).unwrap();
        add(horizon.bands(4).unwrap().into());
        let slices =
            || (0..row.len()).map(|i| PieSlice::new(i.to_string(), "x".repeat(300)).pulled());
        // Values whose sum is no number are refused.
        if let Ok(pie) = Pie::new(slices().collect(), row.clone()) {
            add(pie.clone().into());
            for shown in [PieRest::Pie, PieRest::Bar] {
                if let Ok(pie) = pie.clone().rest(1, shown) {
                    add(pie.into());
                }
            }
            let rings = ["a", "b"].map(|id| SpecialSeries::new(id, "", row.clone()));
            add(Pie::rings(slices().collect(), rings.to_vec())
                .unwrap()
                .into());
        }
        let variables = ["a", "b"].map(Variable::new).to_vec();
        let record = |i: usize| Record::new(i.to_string(), "", vec![v(i), v(3)]);
        let records = (0..row.len()).map(record).collect();
        add(Records::new(variables, Vec::new(), records).unwrap().into());
        if row.len() == 4 {
            let field = Field::new(vec![0.0, 1.0], vec![0.0, 1.0], row.clone());
            add(field.unwrap().into());
        }
        let pair = |i: usize| [v(i).unwrap_or(f64::NAN), v(3).unwrap_or(0.0)];
        let pairs: Vec<[f64; 2]> = (0..row.len()).map(pair).collect();
        add(Hexbin::new(&pairs, 4).unwrap().into());
        for mark in [PolarMark::Line, PolarMark::Points, PolarMark::Sectors] {
            let points = (0..row.len()).map(|i| (1e6 * i as f64, v(i)));
            let series = PolarSeries::new("p", "P", mark, points.collect());
            add(Polar::new(vec![series]).unwrap().into());
        }
        let number = |i| v(i).unwrap_or(f64::NAN);
        let point = |i: usize| TernaryPoint::new(i.to_string(), "", [number(i), 1.0, number(0)]);
        let parts = ["a", "b", "c"].map(String::from);
        let points = (0..row.len()).map(point).collect();
        add(Ternary::new(parts, Vec::new(), points).unwrap().into());
        let point = |i: usize| SmithPoint::new(None, number(i), number(3));
        let series = SmithSeries::new("s", "S", (0..row.len()).map(point).collect());
        add(Smith::new(50.0, vec![series]).unwrap().into());
    }
    out.extend(odd_curves(&rows));
    out.extend(odd_rings_and_parts(&rows));
    out
}

#[test]
fn odd_data_in_any_size_are_drawn_and_read_without_a_panic() {
    for (i, spec) in odd().into_iter().enumerate() {
        let sizes = [[720.0, 440.0], [150.0, 130.0], [18.0, 17.0]];
        let state = SpecialState::new("chart", spec);
        let mut rt = run(state, sizes[i % 3], false);
        for shape in 0..3 {
            if !rt.state.chart.set_shape(shape) {
                continue;
            }
            click(&mut rt, "chart/plot");
            for key in [
                Key::Escape,
                Key::Right,
                Key::Down,
                Key::End,
                Key::Up,
                Key::Enter,
            ] {
                rt.key(KeyEvent {
                    key,
                    mods: Mods::default(),
                });
            }
            settle(&mut rt);
            // Every figure that is painted has a finite place.
            assert!(
                rt.instances
                    .iter()
                    .all(|i| i.rect.iter().all(|v| v.is_finite()))
            );
        }
        press(&mut rt, letter("t"));
    }
}

/// The controls that are smaller than a finger needs.
fn small(rt: &Runtime<App>) -> Vec<String> {
    let all = rt.elements();
    let list = ["button", "combobox", "radio", "tab", "option"];
    // The signs of Rune at the ends of a choice that scrolls; a finger moves the choice itself.
    let sign = |key: &str| key.starts_with("overflow-");
    let controls: Vec<_> = all
        .iter()
        .filter(|e| list.contains(&e.role) && !e.key.as_deref().is_some_and(sign))
        .collect();
    assert!(!controls.is_empty());
    let small = controls
        .iter()
        .filter(|e| e.rect[2] < 44.0 || e.rect[3] < 44.0);
    small.map(|e| format!("{:?} {:?}", e.key, e.rect)).collect()
}

#[test]
fn every_control_is_large_enough_for_a_finger() {
    for (name, spec, shape) in samples() {
        let mut state = SpecialState::new("chart", spec);
        state.set_shape(shape);
        let mut rt = run(state, [360.0, 440.0], false);
        rt.state.touch = true;
        settle(&mut rt);
        assert_eq!(small(&rt), Vec::<String>::new(), "{name}");
        save_shot(&mut rt, &format!("{name}-touch.png"), (360, 440));
        assert!(
            rt.presented("chart/plot")
                .is_some_and(|(r, _)| r[3] > 100.0),
            "{name}"
        );
    }
}

fn save_shot(rt: &mut Runtime<App>, name: &str, size: (u32, u32)) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/special-charts");
    let pixels = picture(rt, size);
    save(&folder, name, size, &pixels);
}

#[test]
fn a_range_follows_its_variable_into_new_data() {
    let records = |titles: [&str; 3]| {
        let record = |i: u32| {
            let value = Some(f64::from(i));
            Record::new(i.to_string(), format!("Part {i}"), vec![value; 3])
        };
        let variables = titles.map(Variable::new).to_vec();
        let records = Records::new(variables, Vec::new(), (0..9).map(record).collect());
        SpecialSpec::new("Trials", records.unwrap())
    };
    let mut state = SpecialState::new("chart", records(["Speed", "Force", "Wear"]));
    assert!(state.set_range(0, Some([2.0, 4.0])));
    state.set_spec(records(["Price", "Speed", "Wear"]));
    assert_eq!(state.ranges(), [None, Some([2.0, 4.0]), None]);
    state.set_spec(records(["Price", "Weight", "Wear"]));
    assert_eq!(state.ranges(), [None; 3]);
}

/// How many pixels are not of the most frequent color, which is the ground.
fn drawn(spec: SpecialSpec, shape: usize) -> usize {
    let mut state = SpecialState::new("chart", spec);
    state.set_shape(shape);
    let mut rt = run(state, [360.0, 440.0], false);
    let pixels = picture(&mut rt, (360, 440));
    let ground = pixels[..4].to_vec();
    let colored = |p: &&[u8]| {
        let [r, g, b] = [p[0], p[1], p[2]].map(i32::from);
        p[..] != ground[..] && (r - g).abs().max((g - b).abs()) > 60
    };
    pixels.chunks(4).filter(colored).count()
}

#[test]
fn a_value_between_two_gaps_is_drawn() {
    let polar = |value| {
        let points = vec![(0.0, None), (90.0, value), (180.0, None)];
        let line = PolarSeries::new("a", "A", PolarMark::Line, points);
        SpecialSpec::new(
            "P",
            Polar::new(vec![line]).unwrap().scale(0.0, 2.0).unwrap(),
        )
    };
    assert!(drawn(polar(Some(1.0)), 0) > drawn(polar(None), 0));
    let horizon = |value| {
        let row = SpecialSeries::new("a", "A", vec![None, value, None]);
        let x = vec![0.0, 1.0, 2.0];
        SpecialSpec::new("H", Horizon::new(x, AxisKind::Linear, vec![row]).unwrap())
    };
    assert!(drawn(horizon(Some(1.0)), 0) > drawn(horizon(None), 0));
    let records = |value| {
        let variables = ["A", "B", "C"].map(|t| Variable::new(t).scale(0.0, 2.0));
        let record = Record::new("r", "R", vec![None, value, None]);
        let records = Records::new(variables.to_vec(), Vec::new(), vec![record]);
        SpecialSpec::new("R", records.unwrap())
    };
    assert!(drawn(records(Some(1.0)), 1) > drawn(records(None), 1));
}

#[cfg(feature = "export")]
#[test]
fn a_sheet_has_the_rows_of_the_table_as_values() {
    use rune_kit_extended::model::export::{Delimiter, SheetCell, WriteOptions};
    use rune_kit_extended::model::time::Zone;
    use rune_kit_extended::view::messages::SpecialMessages;

    let texts = SpecialMessages::default();
    let sheet = |state: &SpecialState| state.sheet(&Zone::utc(), &texts);
    for (name, spec, _) in samples() {
        let made = sheet(&SpecialState::new("chart", spec));
        assert!(!made.rows.is_empty(), "{name}");
        let numbers = |c: &SheetCell| matches!(c, SheetCell::Float(_) | SheetCell::Integer(_));
        // Of events there is only their time.
        let times = name == "events";
        assert!(times || made.rows.iter().flatten().any(numbers), "{name}");
        for row in &made.rows {
            assert_eq!(row.len(), made.columns.len(), "{name}");
        }
    }
    let stages = vec![
        Stage::new("a", "Visits", 200.0),
        Stage::new("b", "=Carts", 50.0),
        Stage::new("c", "Orders", None),
        Stage::new("d", "Paid", f64::NAN),
    ];
    let spec = SpecialSpec::new("Shop", Funnel::new(stages).unwrap()).unit("k");
    let made = sheet(&SpecialState::new("chart", spec));
    let csv = made.text(Delimiter::Csv, WriteOptions::default());
    let lines: Vec<&str> = csv.lines().collect();
    assert!(lines[0].contains("Value, k"), "{csv}");
    assert_eq!(lines[1], "Visits,200,1,");
    assert_eq!(lines[2], "'=Carts,50,0.25,0.25");
    assert_eq!(lines[3], "Orders,,,");
    assert!(lines[4].starts_with("Paid,not finite"), "{csv}");
    let row = Dumbbell::new("a", "", Some(1.0), Some(2.0));
    let nameless = Dumbbells::new(vec![row], [String::new(), String::new()]).unwrap();
    let spec = SpecialSpec::new("Range", nameless).unit("ms");
    let made = sheet(&SpecialState::new("chart", spec));
    let titles: Vec<&str> = made.columns.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(titles[1..3], ["Value 1, ms", "Value 2, ms"]);
    // A series that the user hides is not in the sheet.
    let mut radar = SpecialState::new("chart", data::radar().unwrap());
    let all = sheet(&radar).rows.len();
    let SpecialData::Radar(of) = radar.spec().data() else {
        panic!()
    };
    let id = of.series()[0].id.clone();
    assert!(radar.set_shown(&id, false));
    assert!(sheet(&radar).rows.len() < all);
}

/// The part of the plane that is shown.
fn zoomed(rt: &Runtime<App>) -> [[f64; 2]; 2] {
    rt.state.chart.view().unwrap()
}

#[test]
fn a_plane_zooms_by_keys_and_buttons_and_shows_all_again() {
    let mut rt = focused(data::waves().unwrap(), 0);
    assert_eq!(rt.state.chart.view(), None);
    press(&mut rt, letter("+"));
    let [x, y] = zoomed(&rt);
    assert!((x[1] - x[0] - 14.0 / 1.5).abs() < 1e-9 && (x[0] + x[1]).abs() < 1e-9);
    assert!((y[1] - y[0] - 2.8 / 1.5).abs() < 1e-9);
    assert_eq!(rt.state.events, [SpecialEvent::ViewChanged]);
    press(&mut rt, letter("-"));
    press(&mut rt, letter("0"));
    assert_eq!(rt.state.chart.view(), None);
    // What does not zoom has no such keys.
    let mut rt = focused(data::requests().unwrap(), 0);
    press(&mut rt, letter("+"));
    assert!(rt.state.events.is_empty() && !rt.state.chart.set_view(Some([[0.0, 1.0]; 2])));
}

#[test]
fn the_wheel_zooms_around_the_pointer() {
    let mut rt = focused(data::waves().unwrap(), 0);
    let [x, y] = at(&mut rt, [0.75, 0.4]);
    rt.pointer_move(x, y);
    settle(&mut rt);
    let place = |rt: &Runtime<App>| {
        let [from, to] = rt.state.chart.view().map_or([-7.0, 7.0], |v| v[0]);
        from + (to - from) * 0.75
    };
    let before = place(&rt);
    rt.wheel_event(WheelEvent::new(0.0, -120.0).at(x, y));
    settle(&mut rt);
    let view = zoomed(&rt)[0];
    assert!(view[1] - view[0] != 14.0, "{view:?}");
    // The plot is a little narrower than its surface.
    assert!((place(&rt) - before).abs() < 0.6, "{before} {view:?}");
}

#[test]
fn a_drag_moves_the_plane_and_reports_it_once() {
    let mut rt = focused(data::waves().unwrap(), 0);
    let [x, y] = at(&mut rt, [0.5, 0.5]);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    for by in [10.0, 50.0, 100.0] {
        rt.pointer_move(x + by, y);
        settle(&mut rt);
    }
    assert!(rt.state.events.is_empty());
    rt.pointer_up(x + 100.0, y);
    settle(&mut rt);
    let view = zoomed(&rt)[0];
    assert!(
        view[0] < -7.0 && (view[1] - view[0] - 14.0).abs() < 1e-9,
        "{view:?}"
    );
    assert_eq!(rt.state.events, [SpecialEvent::ViewChanged]);
    // The wheel during a drag zooms, and the drag goes on from there.
    rt.pointer_down(x, y);
    rt.pointer_move(x + 20.0, y);
    rt.wheel_event(WheelEvent::new(0.0, 100.0).at(x + 20.0, y));
    settle(&mut rt);
    let wide = |rt: &Runtime<App>| zoomed(rt)[0][1] - zoomed(rt)[0][0];
    let held = wide(&rt);
    assert!((held - 14.0).abs() > 1.0, "{held}");
    rt.pointer_move(x + 40.0, y);
    settle(&mut rt);
    assert!((wide(&rt) - held).abs() < 1e-6);
    rt.pointer_up(x + 40.0, y);
    settle(&mut rt);
    let view = zoomed(&rt)[0];
    // Escape during a drag takes it back.
    rt.pointer_down(x, y);
    rt.pointer_move(x - 80.0, y);
    settle(&mut rt);
    press(&mut rt, Key::Escape);
    assert_eq!(zoomed(&rt)[0], view);
    rt.pointer_up(x - 80.0, y);
}

#[test]
fn a_view_is_set_by_the_host_and_stays_with_data_of_the_same_size() {
    let mut chart = SpecialState::new("chart", data::waves().unwrap());
    let part = [[0.0, 1.0], [0.0, 0.5]];
    assert!(chart.set_view(Some(part)));
    chart.set_spec(data::waves().unwrap());
    assert_eq!(chart.view(), Some(part));
    chart.set_spec(data::spring().unwrap());
    assert_eq!(chart.view(), None);
    for bad in [[1.0, 1.0], [2.0, 1.0], [f64::NAN, 1.0]] {
        assert!(!chart.set_view(Some([bad, [0.0, 1.0]])));
    }
    let mut chart = SpecialState::new("chart", data::filter().unwrap());
    assert!(!chart.set_view(Some([[-1.0, 10.0], [0.1, 1.0]])));
}

#[test]
fn the_pointer_reads_a_function_where_it_is() {
    let mut rt = focused(data::waves().unwrap(), 0);
    let [x, y] = at(&mut rt, [0.75, 0.2]);
    rt.pointer_move(x, y);
    settle(&mut rt);
    let read = tree(&mut rt);
    assert!(
        read.contains("sin x / x") && read.contains("cos x"),
        "{read}"
    );
}

/// Rests the pointer at a place of the drawing.
fn hover(rt: &mut Runtime<App>, share: [f32; 2]) -> [f32; 2] {
    let place = at(rt, share);
    rt.pointer_move(place[0], place[1]);
    settle(rt);
    place
}

#[test]
fn tal_the_magnifier_is_a_key_and_a_button_and_shows_what_is_at_the_pointer() {
    let mut rt = focused(data::spring().unwrap(), 0);
    let plain = picture(&mut rt, (720, 440));
    press(&mut rt, letter("l"));
    assert!(rt.state.chart.magnifies());
    assert_eq!(rt.state.events, [SpecialEvent::MagnifierToggled(true)]);
    hover(&mut rt, [0.4, 0.58]);
    let larger = picture(&mut rt, (720, 440));
    assert_ne!(plain, larger);
    save_shot(&mut rt, "magnifier.png", (720, 440));
    // It goes with a drag, and the plane stays.
    let [from, to] = [at(&mut rt, [0.4, 0.5]), at(&mut rt, [0.6, 0.4])];
    rt.pointer_down(from[0], from[1]);
    rt.pointer_move(to[0], to[1]);
    settle(&mut rt);
    rt.pointer_up(to[0], to[1]);
    settle(&mut rt);
    assert_eq!(rt.state.chart.view(), None);
    click(&mut rt, "chart/toolbar/magnifier");
    assert!(!rt.state.chart.magnifies());
    // The table has nothing to magnify, and a chart without a plane has no magnifier.
    let mut rt = focused(data::canteen().unwrap(), 0);
    press(&mut rt, letter("l"));
    assert!(rt.state.events.is_empty());
    assert!(!rt.state.chart.set_magnifier(true));
}

#[test]
fn tal_the_magnifier_follows_the_keyboard_and_a_finger() {
    let mut rt = focused(data::motor().unwrap(), 0);
    press(&mut rt, letter("l"));
    for _ in 0..4 {
        press(&mut rt, Key::Right);
    }
    save_shot(&mut rt, "magnifier-keys.png", (720, 440));
    let size = [360.0, 440.0];
    let mut state = SpecialState::new("chart", data::lap().unwrap());
    assert!(state.set_magnifier(true));
    let mut rt = run(state, size, true);
    rt.state.touch = true;
    settle(&mut rt);
    hover(&mut rt, [0.22, 0.4]);
    save_shot(&mut rt, "magnifier-touch.png", (360, 440));
}

#[test]
fn tal_a_part_shown_larger_is_read_there_too_and_stays_while_the_plane_moves() {
    let mut rt = focused(data::motor().unwrap(), 0);
    // The curve goes through one ampere at the middle of the right picture.
    let [x, y] = at(&mut rt, [0.8, 0.5]);
    rt.pointer_move(x, y);
    settle(&mut rt);
    let read = tree(&mut rt);
    let said = read.split("Milliseconds: ").nth(1).unwrap();
    let digits: String = said.chars().take_while(|c| c.is_ascii_digit()).collect();
    let time: u32 = digits.parse().unwrap();
    assert!((1..14).contains(&time), "{time}");
    // The wheel and a drag there move nothing.
    rt.wheel_event(WheelEvent::new(0.0, -50.0).at(x, y));
    rt.pointer_down(x, y);
    rt.pointer_move(x - 60.0, y);
    rt.pointer_up(x - 60.0, y);
    settle(&mut rt);
    assert_eq!(rt.state.chart.view(), None);
    // Where the plane moves away from the part, the larger picture stays.
    assert!(rt.state.chart.set_view(Some([[100.0, 150.0], [5.0, 9.0]])));
    settle(&mut rt);
    save_shot(&mut rt, "detail-away.png", (720, 440));
    assert!(rt.state.chart.spec().detail_shown().is_some());
}

#[test]
fn tal_a_value_as_color_stands_in_the_readout_the_table_and_the_file() {
    let mut rt = focused(data::lap().unwrap(), 0);
    press(&mut rt, Key::Right);
    let read = tree(&mut rt);
    assert!(read.contains("Speed: 81 km/h"), "{read}");
    // The ends of the scale stand in the legend.
    assert!(read.contains("209 km/h"), "{read}");
}
