//! `plot-engine@v2`, J1.4 and J5: the labels, marks and colors of a drawn plot.

use std::ops::Range;
use std::sync::Arc;

use rune_kit_extended::model::chart::{AxisKind, Mark};
use rune_kit_extended::model::plot::{
    Along, Axis, Candle, DragMode, IntervalItem, Layer, PlotInput, PlotState, Sample, Span,
    Viewport,
};
use rune_kit_extended::rune::{Color, Cx, El, Env, Key, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::render::{LabelPlace, PlotSurface};
use rune_kit_extended::view::tokens::{ChartTokens, Design, PlanningTokens};

use crate::common::{
    DAY, Shot, Word, alike, area, at, bytes, close, contrast, gap, id, inside, label_texts, labels,
    open_chart, port, sales, series, win,
};
use crate::support::{press, rect, settle};

const SIZE: (f32, f32) = (640.0, 240.0);
/// 2026-01-01T00:00:00Z.
const Y2026: f64 = 20_454.0 * DAY;

struct Drawn {
    plot: PlotState,
    kit: Kit,
    place: LabelPlace,
    format: Option<fn(f64, f64, Axis) -> String>,
    inputs: Vec<PlotInput>,
}

fn view(s: &Drawn, _: &mut Cx<Drawn>) -> El {
    let mut surface = PlotSurface::new("p", "Plot", &s.plot)
        .labels(s.place)
        .on_input(|s: &mut Drawn, input, _| {
            s.inputs.push(input);
            let _ = s.plot.apply(input);
        });
    if let Some(format) = s.format {
        surface = surface.tick_format(format);
    }
    col().w_full().h_full().child(surface.build(&s.kit))
}

fn host(plot: PlotState, kit: Kit) -> Drawn {
    Drawn {
        plot,
        kit,
        place: LabelPlace::Beside,
        format: None,
        inputs: Vec::new(),
    }
}

fn open(state: Drawn, size: (f32, f32)) -> Runtime<Drawn> {
    let mut rt = Runtime::new(state, view, size, Env::new(false, 2.0));
    settle(&mut rt);
    rt
}

fn light() -> Kit {
    Kit::neutral(false)
}

fn show(x: Axis, y: Axis, view: Viewport) -> Runtime<Drawn> {
    open(host(PlotState::new(x, y, view), light()), SIZE)
}

fn times(from: f64, to: f64) -> Vec<String> {
    let rt = show(Axis::Time, Axis::Linear, port((from, to), (0.0, 8.0)));
    label_texts(&rt, "x")
}

fn space() -> rune_kit_extended::view::tokens::Space {
    light().ext::<Design>().spacing()
}

/// `PLE-006`, J1.4 and the quality of interaction: 60 days at 360 points have at least three labels, the
/// year in the first only.
#[test]
fn ple006_sixty_days_on_a_phone_have_three_labels() {
    let view = port((Y2026 + 2.0 * DAY, Y2026 + 62.0 * DAY), (0.0, 8.0));
    let rt = open(
        host(PlotState::new(Axis::Time, Axis::Linear, view), light()),
        (360.0, 240.0),
    );
    let found = label_texts(&rt, "x");
    assert!(found.len() >= 3, "{found:?}");
    assert!(found[0].ends_with(" 2026"), "{found:?}");
    assert!(found[1..].iter().all(|t| !t.contains("2026")), "{found:?}");
}

/// `PLE-007`, `time_labels.days`: the year at the first label and where it changes. 600 points hold 10
/// ticks; 28 and 31 days give a step of 7 days, counted from Thursday, 1 January 1970.
#[test]
fn ple007_labels_of_days_say_the_year_once() {
    let found = times(Y2026 + 40.0 * DAY, Y2026 + 68.0 * DAY);
    assert_eq!(found, ["12 Feb 2026", "19 Feb", "26 Feb", "5 Mar"]);
    let found = times(Y2026 + 353.0 * DAY, Y2026 + 384.0 * DAY);
    assert_eq!(found, ["24 Dec 2026", "31 Dec", "7 Jan 2027", "14 Jan"]);
}

/// `PLE-007`, `time_labels.months` and `years`.
#[test]
fn ple007_labels_of_months_and_years() {
    // 14 months / 10 = 42 days: every second month.
    let found = times(Y2026 + 14.0 * DAY, Y2026 + 438.0 * DAY);
    let wanted = ["Mar 2026", "May", "Jul", "Sep", "Nov", "Jan 2027", "Mar"];
    assert_eq!(found, wanted);
    // 2019-07-02 to 2031-07-02: every second year.
    let found = times(18_079.0 * DAY, 22_462.0 * DAY);
    assert_eq!(found, ["2020", "2022", "2024", "2026", "2028", "2030"]);
}

/// `PLE-007`, `time_labels.below_a_day` and `below_a_minute`.
#[test]
fn ple007_labels_of_hours_say_the_day_once() {
    // 2 March 2026 is day 60 of the year. 09:00 to 03:00 are 18 hours: every 2 hours.
    let day = Y2026 + 60.0 * DAY;
    let hour = DAY / 24.0;
    let found = times(day + 9.0 * hour, day + 27.0 * hour);
    let wanted = [
        "2 Mar 10:00",
        "12:00",
        "14:00",
        "16:00",
        "18:00",
        "20:00",
        "22:00",
        "3 Mar",
        "02:00",
    ];
    assert_eq!(found, wanted);
    // 13:05:12 to 13:05:58 are 46 seconds: every 5. The first label may say the day, the others not.
    let noon = day + 13.0 * hour + 5.0 * 60_000.0;
    let found = times(noon + 12_000.0, noon + 58_000.0);
    assert!(found.len() >= 3, "{found:?}");
    for text in &found[1..] {
        let seconds = text.strip_prefix("13:05:").expect(text);
        assert_eq!(seconds.parse::<u32>().unwrap() % 5, 0, "{found:?}");
    }
}

/// `PLE-007`, `time_labels.below_a_minute`: the day stands again where it differs from that of the label
/// before. The name of midnight, "2 Mar", is given for steps of a minute and more only.
#[test]
fn ple007_labels_of_seconds_say_a_new_day() {
    // 23:59:45 on 2 March to 00:00:31 on 3 March are 46 seconds: every 5.
    let midnight = Y2026 + 61.0 * DAY;
    let found = times(midnight - 15_000.0, midnight + 31_000.0);
    let new = found.iter().position(|t| !t.contains("23:59:"));
    let new = new.unwrap_or_else(|| panic!("labels of the new day: {found:?}"));
    assert!(found[new].starts_with("3 Mar 00:00:"), "{found:?}");
    assert!(found.len() > new + 1, "{found:?}");
    for text in &found[new + 1..] {
        assert!(text.starts_with("00:00:"), "{found:?}");
    }
}

/// `PLE-008`, J5.3: the decimals of the step, groups from four digits on, years on an x axis without them.
#[test]
fn ple008_labels_of_numbers() {
    // 240 points hold five ticks along y.
    let y = |from, to| {
        let rt = show(Axis::Linear, Axis::Linear, port((0.0, 1.0), (from, to)));
        label_texts(&rt, "y")
    };
    assert_eq!(y(-500.0, 4500.0), ["0", "1,000", "2,000", "3,000", "4,000"]);
    assert_eq!(y(0.1, 0.9), ["0.2", "0.4", "0.6", "0.8"]);
    assert_eq!(y(0.5, 2.5), ["0.5", "1.0", "1.5", "2.0", "2.5"]);
    assert_eq!(
        y(-50.0, 50.0),
        ["\u{2212}40", "\u{2212}20", "0", "20", "40"]
    );
    let x = |from, to| {
        let rt = show(Axis::Linear, Axis::Linear, port((from, to), (0.0, 1.0)));
        label_texts(&rt, "x")
    };
    let years = x(2015.0, 2035.0);
    assert!(years.contains(&"2020".to_owned()), "{years:?}");
    let large = x(5000.0, 45_000.0);
    assert!(large.contains(&"20,000".to_owned()), "{large:?}");
}

fn line(name: &str, samples: &[Sample]) -> Layer {
    Layer::line(id(name), Arc::from(samples)).unwrap()
}

/// Ten colors that no blend of two others comes near to where it is looked for.
fn loud() -> (ChartTokens, PlanningTokens, Kit) {
    let kit = light();
    let mut chart = kit.ext::<ChartTokens>().into_owned();
    chart.background = Color::srgb(0x00FF_FFFF);
    chart.grid_line = Color::srgb(0x00C0_F0C0);
    chart.axis = Color::srgb(0x0000_80FF);
    chart.series = [
        0x00D0_0000,
        0x0000_A000,
        0x0000_00C0,
        0x0080_8000,
        0x0080_0080,
    ]
    .map(Color::srgb);
    chart.gain = Color::srgb(0x0000_FF80);
    chart.loss = Color::srgb(0x00FF_4080);
    chart.crosshair = Color::srgb(0x0040_4040);
    chart.selection = Color::srgb(0x0000_C0C0);
    chart.annotation = Color::srgb(0x00FF_A000);
    chart.label = Color::srgb(0x0060_3010);
    let mut plan = kit.ext::<PlanningTokens>().into_owned();
    plan.task = Color::srgb(0x0070_50B0);
    plan.preview = Color::srgb(0x00F0_60F0);
    let kit = kit.with_ext(chart.clone()).with_ext(plan.clone());
    (chart, plan, kit)
}

/// The place in the window of values on two linear or time axes.
#[allow(clippy::cast_possible_truncation)]
fn place(rt: &Runtime<Drawn>, x: f64, y: f64) -> [f32; 2] {
    let (r, v) = (area(rt), rt.state.plot.viewport());
    let part = |w: rune_kit_extended::model::plot::Window, v: f64| {
        ((v - w.start()) / (w.end() - w.start())) as f32
    };
    [
        r[0] + part(v.x, x) * r[2],
        r[1] + (1.0 - part(v.y, y)) * r[3],
    ]
}

/// `PLE-040`, J5.1: series, the sixth in the color of the first, grid, axis, background and annotation.
#[test]
fn ple040_every_role_has_the_color_of_its_token() {
    let (chart, _, kit) = loud();
    let mut plot = PlotState::new(Axis::Linear, Axis::Linear, port((0.0, 10.0), (0.0, 10.0)));
    for n in 0..6_u8 {
        let y = f64::from(n) + 1.3;
        plot.add_layer(line(&n.to_string(), &[at(1.0, y), at(3.0, y)]))
            .unwrap();
    }
    plot.add_layer(Layer::reference(id("r"), Along::Y, 8.3, 8.3).unwrap())
        .unwrap();
    let mut rt = open(host(plot, kit), SIZE);
    let shot = Shot::of(&mut rt, SIZE);
    // A dash may be off at one place of a dashed or dotted line, so a stretch of it is looked at.
    let drawn = |x: f64, y: f64, color: Color| {
        let [x, y] = place(&rt, x, y);
        assert!(shot.near([x, y], 10.0, bytes(color)), "{color:?} at {y}");
    };
    for n in 0..6_u8 {
        let color = chart.series[usize::from(n) % 5];
        drawn(2.0, f64::from(n) + 1.3, color);
    }
    drawn(6.0, 8.3, chart.annotation);
    drawn(6.0, 2.0, chart.grid_line);
    drawn(0.0, 5.0, chart.axis);
    drawn(5.0, 0.0, chart.axis);
    let [x, y] = place(&rt, 6.3, 2.9);
    assert!(alike(shot.at(x, y), bytes(chart.background)));
    for label in labels(&rt, "x") {
        assert_eq!(bytes(label.color.unwrap()), bytes(chart.label));
    }
}

/// `PLE-040`: gain, loss, task, preview, hover, crosshair and selection.
#[test]
fn ple040_candles_plans_and_the_overlay_have_the_colors_of_their_tokens() {
    let (chart, plan, kit) = loud();
    let candle = |t_ms, open, close| Candle {
        t_ms,
        open,
        high: 9.0,
        low: 1.0,
        close,
    };
    let mut plot = PlotState::new(Axis::Linear, Axis::Linear, port((0.0, 40.0), (0.0, 10.0)));
    let candles = Arc::from([candle(10, 2.0, 8.0), candle(20, 8.0, 2.0)]);
    plot.add_layer(Layer::candles(id("k"), candles).unwrap())
        .unwrap();
    plot.add_layer(line("a", &[at(30.0, 5.0)])).unwrap();
    plot.set_selection(Some(win(34.0, 38.0)));
    let mut rt = open(host(plot, kit.clone()), SIZE);
    let [x, y] = place(&rt, 30.0, 5.0);
    let _ = rt.state.plot.apply(PlotInput::Hover {
        at: Some([x - area(&rt)[0], y - area(&rt)[1]]),
    });
    settle(&mut rt);
    let shot = Shot::of(&mut rt, SIZE);
    let drawn = |x: f64, y: f64, color: [u8; 3]| {
        let at = place(&rt, x, y);
        assert!(
            shot.near(at, 2.0, color),
            "{color:?} at {x}, {y}: {:?}",
            shot.at(at[0], at[1])
        );
    };
    drawn(10.0, 5.5, bytes(chart.gain));
    drawn(20.0, 5.5, bytes(chart.loss));
    drawn(30.0, 5.0, bytes(chart.selection));
    drawn(25.0, 5.0, bytes(chart.crosshair));
    // A fifth of the color over the background, between two grid lines.
    let over = |color: [u8; 3]| color.map(|c| 255 - (255 - c) / 5);
    drawn(36.5, 3.1, over(bytes(chart.selection)));

    let span = Span {
        start_ms: 0,
        end_ms: 86_400_000,
    };
    let item = IntervalItem {
        id: id("i"),
        row: 0,
        span,
    };
    let mut plot = PlotState::new(Axis::Time, Axis::Band, port((0.0, 4.0 * DAY), (0.0, 1.0)));
    plot.add_layer(Layer::intervals(id("rows"), Arc::from([item])).unwrap())
        .unwrap();
    let mut rt = open(host(plot, kit), SIZE);
    let r = area(&rt);
    let (day, middle) = (r[2] / 4.0, r[3] / 2.0);
    for input in [
        PlotInput::Press {
            at: [day / 2.0, middle],
        },
        PlotInput::Drag {
            at: [day * 2.5, middle],
        },
    ] {
        let _ = rt.state.plot.apply(input);
    }
    settle(&mut rt);
    let shot = Shot::of(&mut rt, SIZE);
    let found = shot.near([r[0] + day / 2.0, r[1] + middle], 4.0, bytes(plan.task));
    assert!(found, "the task stays where it was");
    let found = shot.near([r[0] + day * 2.5, r[1] + middle], 4.0, bytes(plan.preview));
    assert!(found, "the preview, two days later");
}

/// `PLE-041`, J5.2: no label lies on the plot area, and the room around it follows `label_room`.
#[test]
fn ple041_labels_stand_beside_the_plot() {
    let rt = show(
        Axis::Linear,
        Axis::Linear,
        port((0.0, 100.0), (0.0, 5000.0)),
    );
    let (plot, whole) = (area(&rt), rect(&rt, "p"));
    let (x, y) = (labels(&rt, "x"), labels(&rt, "y"));
    assert!(x.len() > 2 && y.len() > 2);
    for label in &x {
        assert!(label.rect[1] >= plot[1] + plot[3], "{label:?}");
        assert!(inside(label.rect, whole), "{label:?}");
    }
    for label in &y {
        assert!(label.rect[0] + label.rect[2] <= plot[0], "{label:?}");
        assert!(inside(label.rect, whole), "{label:?}");
    }
    let space = space();
    let most = |all: &[Word], n: usize| all.iter().map(|l| l.rect[n]).fold(0.0, f32::max);
    // The widest label and space.related, rounded up to a multiple of 8 points.
    let left = plot[0] - whole[0];
    close(f64::from(left % 8.0), 0.0, 0.01);
    let needs = most(&y, 2) + space.related;
    assert!(
        left >= needs - 0.1 && left < needs + 8.0,
        "{left} for {needs}"
    );
    let bottom = whole[1] + whole[3] - plot[1] - plot[3];
    close(
        f64::from(bottom),
        f64::from(space.related + most(&x, 3)),
        1.0,
    );
    let right = whole[0] + whole[2] - plot[0] - plot[2];
    close(f64::from(right), f64::from(space.group), 0.5);
    close(
        f64::from(plot[1] - whole[1]),
        f64::from(most(&y, 3) / 2.0),
        1.0,
    );
}

/// `PLE-041`: the host may put the labels inside the plot, which then fills the surface.
#[test]
fn ple041_labels_stand_inside_where_the_host_wants() {
    let view = port((0.0, 100.0), (0.0, 50.0));
    let mut state = host(PlotState::new(Axis::Linear, Axis::Linear, view), light());
    state.place = LabelPlace::Inside;
    let rt = open(state, SIZE);
    assert_eq!(area(&rt), rect(&rt, "p"));
    let all = labels(&rt, "x");
    assert!(!all.is_empty());
    assert!(all.iter().all(|l| inside(l.rect, area(&rt))));
}

/// `PLE-041`, J5.5: without room for 40 by 40 points the labels are left out; the left room is at most a third.
#[test]
fn ple041_a_small_surface_has_no_labels() {
    let view = port((0.0, 100.0), (0.0, 50.0));
    let plot = || host(PlotState::new(Axis::Linear, Axis::Linear, view), light());
    for size in [(50.0, 200.0), (300.0, 50.0), (1.0, 1.0)] {
        let rt = open(plot(), size);
        assert!(
            labels(&rt, "x").is_empty() && labels(&rt, "y").is_empty(),
            "{size:?}"
        );
    }
    let mut state = plot();
    state.format = Some(|_, _, _| "a label that is much too long for its room".to_owned());
    let rt = open(state, (300.0, 200.0));
    assert!(area(&rt)[0] - rect(&rt, "p")[0] <= 100.5);
}

/// `PLE-042`, J5.2: the places of an input count from the plot area.
#[test]
fn ple042_places_are_relative_to_the_plot_area() {
    let mut rt = show(
        Axis::Linear,
        Axis::Linear,
        port((0.0, 100.0), (0.0, 5000.0)),
    );
    let plot = area(&rt);
    let size = rt.state.inputs.iter().rev().find_map(|i| match i {
        PlotInput::Resize { width, height, .. } => Some((*width, *height)),
        _ => None,
    });
    let (width, height) = size.expect("a size");
    close(f64::from(width), f64::from(plot[2]), 0.1);
    close(f64::from(height), f64::from(plot[3]), 0.1);
    rt.pointer_move(plot[0] + 0.25, plot[1] + 20.0);
    rt.frame(0.0);
    rt.pointer_down(plot[0] + 0.25, plot[1] + 20.0);
    rt.pointer_up(plot[0] + 0.25, plot[1] + 20.0);
    settle(&mut rt);
    let press = rt.state.inputs.iter().find_map(|i| match i {
        PlotInput::Press { at } => Some(*at),
        _ => None,
    });
    let [x, y] = press.expect("a press");
    close(f64::from(x), 0.25, 0.05);
    close(f64::from(y), 20.0, 0.05);
}

/// `PLE-043`, J5.2: other numbers of the same length do not move the plot area.
#[test]
fn ple043_the_plot_area_keeps_its_size_while_numbers_keep_their_length() {
    let mut rt = show(
        Axis::Linear,
        Axis::Linear,
        port((0.0, 100.0), (110.0, 190.0)),
    );
    let before = area(&rt);
    for by in [20.0, 300.0, 700.0] {
        let view = port((20.0, 120.0), (110.0 + by, 190.0 + by));
        assert!(rt.state.plot.set_viewport(view));
        settle(&mut rt);
        assert_eq!(area(&rt), before);
    }
}

/// `PLE-044`, J5.1: an area has a fifth of the color of its series, and its line the full color above it.
#[test]
fn ple044_an_area_is_pale_below_its_line() {
    let (mut chart, _, kit) = loud();
    close(f64::from(chart.area_share), 0.2, 1e-6);
    let mut plot = PlotState::new(Axis::Linear, Axis::Linear, port((0.0, 10.0), (0.0, 10.0)));
    let samples = [at(0.0, 7.0), at(10.0, 7.0)];
    plot.add_layer(Layer::area(id("a"), Arc::from(samples), 0.0).unwrap())
        .unwrap();
    let mut rt = open(host(plot, kit), SIZE);
    for color in [chart.series[0], Color::srgb(0x0010_60A0)] {
        chart.series[0] = color;
        rt.state.kit = rt.state.kit.with_ext(chart.clone());
        settle(&mut rt);
        let shot = Shot::of(&mut rt, SIZE);
        let [x, y] = place(&rt, 5.3, 5.3);
        let pale = bytes(color).map(|c| 255 - (255 - c) / 5);
        assert!(
            alike(shot.at(x, y), pale),
            "{:?} is not {pale:?}",
            shot.at(x, y)
        );
        let on_line = place(&rt, 5.3, 7.0);
        assert!(shot.near(on_line, 0.5, bytes(color)));
    }
}

/// Whether the picture has the color of the axis here, outside the plot.
fn marked(shot: &Shot, at: [f32; 2], axis: Color) -> bool {
    shot.near(at, 0.75, bytes(axis))
}

/// `PLE-045`, `PLE-046`, J5.3: a category has its mark below its middle, no mark at its border, no grid line.
#[test]
fn ple045_a_band_axis_has_no_line_between_its_categories() {
    let (chart, _, kit) = loud();
    let plot = PlotState::new(Axis::Band, Axis::Linear, port((0.0, 4.0), (0.0, 10.0)));
    let mut rt = open(host(plot, kit), SIZE);
    let (shot, r) = (Shot::of(&mut rt, SIZE), area(&rt));
    let (half, below) = (r[2] / 8.0, r[1] + r[3] + 2.5);
    assert_eq!(labels(&rt, "x").len(), 4);
    for n in 0..4_u8 {
        let middle = r[0] + half * f32::from(2 * n + 1);
        assert!(marked(&shot, [middle, below], chart.axis), "category {n}");
        if n > 0 {
            let border = middle - half;
            assert!(!marked(&shot, [border, below], chart.axis), "border {n}");
        }
        // Between two grid lines of y, the whole category is the ground.
        let [_, y] = place(&rt, 0.0, 5.0);
        for step in -7..=7_i8 {
            let x = middle + f32::from(step) * half / 8.0;
            assert!(alike(shot.at(x, y), bytes(chart.background)), "{x}");
        }
    }
}

/// `PLE-045`: grid lines are quieter than axes and data, in light and dark.
#[test]
fn ple045_grid_lines_are_quieter_than_axes_and_data() {
    for dark in [false, true] {
        let kit = Kit::neutral(dark);
        let t = kit.ext::<ChartTokens>();
        let over = |c: Color| t.background.mix(c.alpha(1.0), c.a);
        let loud = |c: Color| contrast(over(c), t.background);
        let grid = loud(t.grid_line);
        assert!(grid < loud(t.axis), "dark {dark}");
        assert!(t.series.iter().all(|s| grid < loud(*s)), "dark {dark}");
    }
}

/// `PLE-046`, J5.3: a mark at each label, outside the plot; a tick without a label has none.
#[test]
fn ple046_every_label_has_a_mark_at_its_tick() {
    let (chart, _, kit) = loud();
    let view = port((-5.0, 105.0), (-5.0, 55.0));
    let mut state = host(PlotState::new(Axis::Linear, Axis::Linear, view), kit);
    state.format = Some(|value, _, _| {
        if (value - 20.0).abs() < 1.0 {
            String::new()
        } else {
            format!("{value:.0}")
        }
    });
    let mut rt = open(state, SIZE);
    let (shot, r) = (Shot::of(&mut rt, SIZE), area(&rt));
    let scene = rt.state.plot.scene();
    let mut empty = 0;
    for (place, value) in scene.x_ticks() {
        let has = (value - 20.0).abs() >= 1.0;
        empty += usize::from(!has);
        let at = [r[0] + place, r[1] + r[3] + 2.5];
        assert_eq!(marked(&shot, at, chart.axis), has, "x {value}");
    }
    for (place, value) in scene.y_ticks() {
        let has = (value - 20.0).abs() >= 1.0;
        empty += usize::from(!has);
        let at = [r[0] - 2.5, r[1] + place];
        assert_eq!(marked(&shot, at, chart.axis), has, "y {value}");
        // Never over the data: inside there is the grid line.
        let inner = [r[0] + 4.0, r[1] + place];
        assert!(!marked(&shot, inner, chart.axis), "y {value} inside");
    }
    assert_eq!(empty, 2);
}

/// `PLE-047`, J5.3: labels are centred at their ticks and both axes have the same distance to theirs.
#[test]
fn ple047_labels_are_centred_at_their_ticks() {
    let rt = show(
        Axis::Linear,
        Axis::Linear,
        port((-5.0, 105.0), (-500.0, 5500.0)),
    );
    let (r, scene) = (area(&rt), rt.state.plot.scene());
    let wanted = f64::from(space().related);
    let index = |l: &Word| -> usize { l.key.rsplit('-').next().unwrap().parse().unwrap() };
    for label in labels(&rt, "x") {
        let (place, _) = scene.x_ticks()[index(&label)];
        let middle = label.rect[0] + label.rect[2] / 2.0;
        close(f64::from(middle), f64::from(r[0] + place), 0.75);
        close(f64::from(label.rect[1] - r[1] - r[3]), wanted, 0.75);
    }
    for label in labels(&rt, "y") {
        let (place, _) = scene.y_ticks()[index(&label)];
        let middle = label.rect[1] + label.rect[3] / 2.0;
        close(f64::from(middle), f64::from(r[1] + place), 0.75);
        close(
            f64::from(r[0] - label.rect[0] - label.rect[2]),
            wanted,
            0.75,
        );
    }
}

/// `PLE-047`, J5.3: a label without room at the edge is missing, and the next one says the year.
#[test]
fn ple047_the_next_label_says_what_a_left_out_one_would() {
    // The first tick, 12 February, is the left edge of the plot. Half of "12 Feb 2026" is wider than the
    // room for one digit and space.control, by which a label may move.
    let found = times(Y2026 + 42.0 * DAY, Y2026 + 70.0 * DAY);
    assert_eq!(found[0], "19 Feb 2026", "{found:?}");
    assert_eq!(found[1], "26 Feb");
}

/// How much ink each column of pixels of the plot area has.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn ink(shot: &Shot, r: [f32; 4]) -> Vec<f32> {
    let pixels = |from: f32, length: f32| -> Range<usize> {
        (from * 2.0).round() as usize..((from + length) * 2.0).round() as usize
    };
    let dark = |x: usize, y: usize| f32::from(255 - shot.pixel(x, y)[1]) / 255.0;
    pixels(r[0], r[2])
        .map(|x| pixels(r[1], r[3]).map(|y| dark(x, y)).sum())
        .collect()
}

/// The middles of the dashes or dots, in points from the left edge of the plot: the centres of the runs of
/// columns with ink, without those cut by an edge.
#[allow(clippy::cast_precision_loss)]
fn dashes(ink: &[f32]) -> Vec<f64> {
    let most = ink.iter().copied().fold(0.0, f32::max);
    let (mut all, mut weight, mut sum, mut from) = (Vec::new(), 0.0_f64, 0.0_f64, 0);
    for (n, amount) in ink.iter().enumerate() {
        if *amount > most * 0.04 {
            if weight == 0.0 {
                from = n;
            }
            weight += f64::from(*amount);
            sum += f64::from(*amount) * (n as f64 + 0.5);
        } else if weight > 0.0 {
            if from > 0 {
                all.push(sum / weight / 2.0);
            }
            (weight, sum) = (0.0, 0.0);
        }
    }
    all
}

/// Draws the second or third series alone in black on white, and gives the x values of its dashes or dots.
fn pattern(samples: &[Sample], series: usize, x: (f64, f64)) -> Vec<f64> {
    let (mut chart, _, kit) = loud();
    let white = Color::WHITE;
    (chart.grid_line, chart.axis) = (white, white);
    chart.series = [white; 5];
    chart.series[series] = Color::BLACK;
    let mut plot = PlotState::new(Axis::Linear, Axis::Linear, port(x, (0.0, 10.0)));
    for n in 0..=series {
        let data = if n == series { samples } else { &[gap(0.0)] };
        plot.add_layer(line(&n.to_string(), data)).unwrap();
    }
    let mut state = host(plot, kit.with_ext(chart));
    state.place = LabelPlace::Inside;
    state.format = Some(|_, _, _| String::new());
    let mut rt = open(state, SIZE);
    let (shot, r) = (Shot::of(&mut rt, SIZE), area(&rt));
    let wide = (x.1 - x.0) / f64::from(r[2]);
    dashes(&ink(&shot, r))
        .iter()
        .map(|p| x.0 + p * wide)
        .collect()
}

/// `PLE-048`, J5.4 and the quality of engagement: while the plot moves by parts of a point, each dash and dot
/// stays within 0.3 points of its data, on a smooth line and on a dense one.
#[test]
fn ple048_dashes_and_dots_stay_at_their_data() {
    let smooth: Vec<_> = (0..=200_u16)
        .map(|n| at(f64::from(n) * 10.0 - 500.0, 5.0 + f64::from(n % 50) / 50.0))
        .collect();
    let dense: Vec<_> = (0..=4000_u16)
        .map(|n| at(f64::from(n) * 0.5 - 500.0, f64::from(2 + n % 2 * 6)))
        .collect();
    for samples in [&smooth, &dense] {
        for series in [1, 2] {
            // One unit is one point.
            let before = pattern(samples, series, (0.0, 640.0));
            assert!(before.len() > 20, "{} signs", before.len());
            for by in [0.3, 7.6] {
                let after = pattern(samples, series, (by, 640.0 + by));
                for x in before.iter().filter(|x| (30.0..610.0).contains(*x)) {
                    let nearest = after.iter().map(|a| (a - x).abs()).fold(f64::MAX, f64::min);
                    assert!(
                        nearest <= 0.3,
                        "series {series}, moved by {by}: {x} is {nearest} off"
                    );
                }
            }
        }
    }
}

/// `PLE-048`, `interfaces.pattern`: a level line has dashes about every 6.5 widths and dots every 3.
#[test]
fn ple048_dashes_and_dots_have_the_distances_of_pattern() {
    let level = [at(0.0, 5.0), at(640.0, 5.0)];
    // A whole number of periods lies between two anchors, at least 60 points apart, so a period differs by
    // at most half of itself in 60 points.
    for (series, period) in [(1, 6.5 * 2.25), (2, 3.0 * 2.25)] {
        let found = pattern(&level, series, (0.0, 640.0));
        let inner = &found[2..found.len() - 2];
        for pair in inner.windows(2) {
            let share = period * period / 2.0 / 60.0;
            close(pair[1] - pair[0], period, share + 0.3);
        }
    }
}

/// `PLE-049`: all labels of an axis have one size.
#[test]
fn ple049_all_labels_have_one_size() {
    let rt = show(
        Axis::Linear,
        Axis::Linear,
        port((0.0, 100.0), (0.0, 5000.0)),
    );
    let all: Vec<_> = labels(&rt, "x")
        .into_iter()
        .chain(labels(&rt, "y"))
        .collect();
    assert!(all.len() > 4);
    assert!(all.iter().all(|l| l.size == all[0].size && l.size > 0.0));
}

/// `PLE-049`: over lines the letters have an edge in the color of the ground, and no box stands behind them.
#[test]
fn ple049_letters_over_lines_have_an_edge() {
    let (chart, _, kit) = loud();
    // Two samples for each point, from the bottom to the top: the line covers the whole plot.
    let dense: Vec<_> = (0..=1280_u16)
        .map(|n| at(f64::from(n) / 2.0, f64::from(n % 2 * 10)))
        .collect();
    let mut plot = PlotState::new(Axis::Linear, Axis::Linear, port((0.0, 640.0), (0.0, 10.0)));
    plot.add_layer(line("a", &dense)).unwrap();
    let mut state = host(plot, kit);
    state.place = LabelPlace::Inside;
    let mut rt = open(state, SIZE);
    let (shot, r) = (Shot::of(&mut rt, SIZE), area(&rt));
    let (ground, drawn) = (bytes(chart.background), bytes(chart.series[0]));
    assert!(alike(
        shot.at(r[0] + r[2] * 0.513, r[1] + r[3] * 0.513),
        drawn
    ));
    let all: Vec<_> = labels(&rt, "y")
        .into_iter()
        .filter(|l| inside(l.rect, r))
        .collect();
    assert!(!all.is_empty(), "labels inside the plot");
    for label in all {
        let [x, y, width, height] = label.rect;
        let has = |color: [u8; 3]| {
            (0..1600_u16).any(|n| {
                let (across, down) = (f32::from(n % 80) / 80.0, f32::from(n / 80) / 20.0);
                alike(shot.at(x + width * across, y + height * down), color)
            })
        };
        assert!(has(ground), "no edge: {label:?}");
        assert!(has(drawn), "a box: {label:?}");
    }
}

/// `PLE-030`: with the pointer, a drag in the mode `Select` arrives as a selection of the plot.
#[test]
fn ple030_the_surface_passes_a_drag_on() {
    let mut rt = show(Axis::Linear, Axis::Linear, port((0.0, 100.0), (0.0, 50.0)));
    rt.state.plot.set_drag_mode(DragMode::Select);
    let r = area(&rt);
    let place = |part: f32| (r[0] + r[2] * part, r[1] + r[3] / 2.0);
    crate::common::drag(&mut rt, place(0.25), place(0.5));
    let found = rt.state.plot.selection().unwrap();
    close(found.start(), 25.0, 0.2);
    close(found.end(), 50.0, 0.2);
}

/// `PLE-031`, J4.1: Escape during a drag leaves the earlier selection, also when the pointer is let go later.
#[test]
fn ple031_escape_ends_a_drag() {
    let data = [at(0.0, 0.0), at(100.0, 10.0)];
    let spec = sales(AxisKind::Linear, AxisKind::Linear).series(series("a", Mark::Line, &data));
    let mut rt = open_chart(spec, (640.0, 400.0));
    rt.state.chart.plot_mut().set_drag_mode(DragMode::Select);
    settle(&mut rt);
    let r = area(&rt);
    let place = |part: f32| (r[0] + r[2] * part, r[1] + r[3] * 0.25);
    crate::common::drag(&mut rt, place(0.25), place(0.5));
    let before = rt.state.chart.plot().selection();
    assert!(before.is_some());
    let (from, to) = (place(0.6), place(0.9));
    rt.pointer_move(from.0, from.1);
    rt.pointer_down(from.0, from.1);
    settle(&mut rt);
    rt.pointer_move(to.0, to.1);
    settle(&mut rt);
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.chart.plot().selection(), before);
    rt.pointer_up(to.0, to.1);
    settle(&mut rt);
    assert_eq!(rt.state.chart.plot().selection(), before);
}
