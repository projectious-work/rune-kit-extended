//! `financial-charts@v1`: the panes, the readout, the input and the table (J1 to J4).

use rune_kit_extended::model::base::Loadable;
use rune_kit_extended::model::chart::{Average, FinancialSpec, Period};
use rune_kit_extended::model::export::SheetCell;
use rune_kit_extended::model::plot::{PaintRole, PlotState, Primitive, StrokePattern, Viewport};
use rune_kit_extended::model::time::Zone;
use rune_kit_extended::rune::a11y::Role;
use rune_kit_extended::rune::{Cx, El, Key, Mods, Runtime, ScrollSpec, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{FinancialChart, FinancialEvent, FinancialState};
use rune_kit_extended::view::messages::{Locale, Messages};
use rune_kit_extended::view::stories::stories;
use rune_kit_extended::view::tokens::ChartTokens;

use crate::common::{
    Host, PRIMARY, Shot, alike, all_texts, areas, bytes, close, counts, drag, fact, facts, fixed,
    holds, id, named, only, open_with, place_in, point_at, press_at, said, says, shown, shown_in,
    taken, there, translated, turn,
};
use crate::financial_charts::{average, period, prices, week};
use crate::support::{click, focused, press, rect, settle, tab_to, type_text};

type H = Host<FinancialState, FinancialEvent>;

const SIZE: (f32, f32) = (640.0, 480.0);

fn chart_of(s: &H) -> FinancialChart<H> {
    FinancialChart::new(|h: &H| &h.chart, |h: &mut H| &mut h.chart)
        .data(s.data.clone())
        .on_event(|h: &mut H, event, _| h.log.push(event))
}

fn page(s: &H, _: &mut Cx<H>) -> El {
    let chart = chart_of(s).build(s, &s.kit);
    col().w_full().h_full().child(chart)
}

fn plain() -> Kit {
    Kit::neutral(false).with_ext(Locale::default().group(None))
}

fn open_at(spec: FinancialSpec, size: (f32, f32)) -> Runtime<H> {
    let state = FinancialState::new("f", spec).unwrap();
    open_with(Host::with_kit(state, plain()), page, size)
}

fn open(spec: FinancialSpec) -> Runtime<H> {
    open_at(spec, SIZE)
}

/// Falling periods on following days: 20 + n / 10 high, the close 2 below the open.
fn falling(count: u16) -> Vec<Period> {
    let one = |n: u16| {
        let top = 20.0 + f64::from(n) / 10.0;
        let volume = Some(f64::from(n) + 1.0);
        period(i64::from(n), [top - 1.0, top, top - 4.0, top - 3.0], volume)
    };
    (0..count).map(one).collect()
}

fn shown_now(rt: &Runtime<H>) -> (usize, usize) {
    rt.state.chart.shown_periods().unwrap()
}

/// The middles of the filled bodies of the falling marks in the price pane, from left to right.
fn bodies(rt: &Runtime<H>) -> Vec<f64> {
    let parts = rt.state.chart.price_plot().scene().primitives().iter();
    let mut all: Vec<_> = parts
        .filter_map(|p| match p {
            Primitive::Rect {
                rect,
                role: PaintRole::Loss,
            } => Some(f64::from(rect[0] + rect[2] / 2.0)),
            _ => None,
        })
        .collect();
    all.sort_by(f64::total_cmp);
    all
}

/// The place of the upright line of the pointer in a pane.
fn crosshair(plot: &PlotState) -> Option<f64> {
    plot.overlay().iter().find_map(|p| match p {
        Primitive::Segment {
            from,
            to,
            role: PaintRole::Crosshair,
            ..
        } if (from[0] - to[0]).abs() < 0.01 => Some(f64::from(from[0])),
        _ => None,
    })
}

/// A window place in the price pane (0) or the volume pane (1), `part` of its width from the left.
fn in_pane(rt: &Runtime<H>, pane: usize, part: f32) -> (f32, f32) {
    let [x, y, width, height] = areas(rt)[pane];
    (x + width * part, y + height / 2.0)
}

/// `FIN-010`, J1.1: both panes show the same time and have the same left edge and width.
#[test]
fn fin010_the_panes_are_aligned() {
    let mut rt = open(prices(falling(30)));
    let same = |rt: &Runtime<H>| {
        let [price, volume] = areas(rt)[..] else {
            panic!("two panes");
        };
        assert!(
            volume[1] >= price[1] + price[3] - 0.5,
            "the volume stands below"
        );
        close(f64::from(price[0]), f64::from(volume[0]), 0.1);
        close(f64::from(price[2]), f64::from(volume[2]), 0.1);
        let chart = &rt.state.chart;
        assert_eq!(
            chart.price_plot().viewport().x,
            chart.volume_plot().viewport().x
        );
    };
    same(&rt);
    assert!(there(&rt, "f/price") && there(&rt, "f/volume"));
    assert!(rt.state.chart.show_periods(4, 11));
    settle(&mut rt);
    same(&rt);
    // Long labels of the price move both edges.
    let large = |day| period(day, [1e9, 1.2e9, 0.9e9, 1e9], Some(1.0));
    same(&open(prices((0..9).map(large).collect())));
}

/// `FIN-011`, J1.1: the weekend between day 4 and day 7 takes no room, and with `keep_gaps` its two days.
#[test]
fn fin011_the_weekend_takes_room_only_with_keep_gaps() {
    let days = [0, 1, 2, 3, 4, 7, 8];
    let all: Vec<_> = days
        .iter()
        .map(|d| period(*d, [12.0, 14.0, 8.0, 9.0], Some(1.0)))
        .collect();
    let steps = |spec| {
        let found = bodies(&open(spec));
        assert_eq!(found.len(), 7);
        found.windows(2).map(|p| p[1] - p[0]).collect::<Vec<_>>()
    };
    let even = steps(prices(all.clone()));
    for step in &even {
        close(*step, even[0], 0.1);
    }
    let gaps = steps(prices(all).keep_gaps());
    for (n, step) in gaps.iter().enumerate() {
        close(*step, gaps[0] * if n == 4 { 3.0 } else { 1.0 }, 0.1);
    }
}

fn y_of(view: Viewport) -> (f64, f64) {
    (view.y.start(), view.y.end())
}

/// `FIN-012`: 5 % of the range above and below the marks and averages in view; the volume from zero to 5 %
/// above its largest.
#[test]
fn fin012_the_axes_fit_what_is_in_view() {
    // An average of the two closes 100 and 10 is far above the marks of the days 1 to 6.
    let mut all = vec![period(0, [100.0, 104.0, 96.0, 100.0], Some(900.0))];
    all.extend((1..7).map(|d| period(d, [10.0, 14.0, 4.0, 10.0], Some(20.0))));
    let mut rt = open(prices(all).overlay(average("a", Average::Simple(2))));
    let prices = |rt: &Runtime<H>| y_of(rt.state.chart.price_plot().viewport());
    let check = |found: (f64, f64), low: f64, high: f64| {
        let room = (high - low) * 0.05;
        close(found.0, low - room, 1e-6);
        close(found.1, high + room, 1e-6);
    };
    check(prices(&rt), 4.0, 104.0);
    assert!(rt.state.chart.show_periods(1, 6));
    settle(&mut rt);
    // (100 + 10) / 2 = 55 on day 1.
    check(prices(&rt), 4.0, 55.0);
    assert!(rt.state.chart.set_shown(&id("a"), false));
    settle(&mut rt);
    check(prices(&rt), 4.0, 14.0);
    let volume = y_of(rt.state.chart.volume_plot().viewport());
    close(volume.0, 0.0, 1e-9);
    close(volume.1, 21.0, 1e-6);
}

/// `FIN-012`: a flat price has 1 % of its value free on each side, at least 0.5, also below the noise of an
/// average.
#[test]
fn fin012_a_flat_price_has_a_window_around_it() {
    for (price, room) in [
        (200.0, 2.0),
        (0.7, 0.5),
        (0.0, 0.5),
        (50.0, 0.5),
        (1e17, 1e15),
    ] {
        let flat = (0..8).map(|d| period(d, [price; 4], Some(0.0))).collect();
        let rt = open(prices(flat).overlay(average("a", Average::Simple(3))));
        let (low, high) = y_of(rt.state.chart.price_plot().viewport());
        close(low, price - room, room * 1e-3);
        close(high, price + room, room * 1e-3);
    }
}

/// `FIN-012`: values are reported as the host gave them.
#[test]
fn fin012_values_are_reported_unchanged() {
    let exact = 0.1 + 0.2;
    let mut rt = open(prices(vec![
        period(0, [exact, 1.5, 0.25, 0.75], Some(9_007_199_254_740_991.0)),
        period(1, [1.0, 1.5, 0.25, 0.75], Some(2.0)),
    ]));
    let (x, y) = in_pane(&rt, 0, 0.2);
    point_at(&mut rt, x, y);
    holds(
        &shown_in(&rt, "f/readout"),
        &[
            "0.30000000000000004",
            "1.5",
            "0.25",
            "0.75",
            "9007199254740991",
        ],
    );
}

/// `FIN-013`, `FIN-004`, `FIN-005`, J3.1: 5,000 periods are grouped from the first on, to slots of at least
/// 7 points; the highest and the lowest stay, and panning does not change the groups.
#[test]
fn fin013_many_periods_are_grouped() {
    let mut all = falling(5000);
    all[1234] = period(1234, [100.0, 900.0, 99.0, 100.0], Some(5.0));
    all[3210] = period(3210, [100.0, 101.0, -700.0, 100.0], Some(5.0));
    let mut rt = open(prices(all));
    let slot = |rt: &Runtime<H>| {
        let (first, last) = shown_now(rt);
        let count = f64::from(u32::try_from(last - first + 1).unwrap());
        let group = f64::from(u32::try_from(rt.state.chart.grouping()).unwrap());
        f64::from(areas(rt)[0][2]) / count * group
    };
    // A group is no larger than it has to be: the steps grow by about a fifth.
    assert!((7.0 - 1e-3..10.0).contains(&slot(&rt)), "{}", slot(&rt));
    let (low, high) = y_of(rt.state.chart.price_plot().viewport());
    close(low, -780.0, 1e-3);
    close(high, 980.0, 1e-3);
    assert!(rt.state.chart.show_periods(1000, 1999));
    settle(&mut rt);
    let group = rt.state.chart.grouping();
    assert!(group > 1 && slot(&rt) >= 7.0 - 1e-3);
    tab_to(&mut rt, "f/plot");
    let check = |rt: &mut Runtime<H>| {
        press(rt, Key::Right);
        let _ = taken(rt);
        press(rt, Key::Enter);
        let FinancialEvent::Activated { first, last } = only(rt) else {
            panic!("a mark");
        };
        assert_eq!((first % group, last), (0, first + group - 1));
        press(rt, Key::Escape);
    };
    check(&mut rt);
    for start in [1001, 1003, 1007] {
        assert!(rt.state.chart.show_periods(start, start + 999));
        settle(&mut rt);
        assert_eq!(rt.state.chart.grouping(), group);
        check(&mut rt);
    }
    assert!(rt.state.chart.show_periods(10, 29));
    settle(&mut rt);
    assert_eq!(rt.state.chart.grouping(), 1);
}

/// `FIN-014`, J1.1: a falling body is filled and a rising one hollow, and the legend says so.
#[test]
fn fin014_rising_and_falling_marks_differ_by_shape() {
    let all = vec![
        period(0, [10.0, 21.0, 9.0, 20.0], Some(1.0)),
        period(1, [20.0, 21.0, 9.0, 10.0], Some(1.0)),
    ];
    let mut rt = open(prices(all.clone()));
    let tokens = Kit::neutral(false).ext::<ChartTokens>().into_owned();
    let (gain, loss) = (bytes(tokens.gain), bytes(tokens.loss));
    let shot = Shot::of(&mut rt, SIZE);
    let area = areas(&rt)[0];
    let view = rt.state.chart.price_plot().viewport();
    let width = view.x.end() - view.x.start();
    // Beside the wick, inside the body, at a price away from the ticks.
    let beside = |n: f64| {
        let middle = view.x.start() + width * (n + 0.5) / 2.0;
        place_in(area, view, middle + width * 0.05, 14.3)
    };
    let (rising, falls) = (beside(0.0), beside(1.0));
    assert!(
        alike(shot.at(falls.0, falls.1), loss),
        "a falling body is filled"
    );
    assert!(
        !alike(shot.at(rising.0, rising.1), gain),
        "a rising body is hollow"
    );
    let edge = place_in(area, view, view.x.start() + width * 0.3, 20.0);
    assert!(shot.near([edge.0, edge.1], 3.0, gain), "its outline");

    let texts = Messages::default();
    says(&shown(&rt), &texts.financial_rising_candle);
    says(&shown(&rt), &texts.financial_falling_candle);
    let rt = open(prices(all).ohlc_bars());
    says(&shown(&rt), &texts.financial_rising_bar);
    says(&shown(&rt), &texts.financial_falling_bar);
}

/// `FIN-015`, J1.1: averages differ by their dashes.
#[test]
fn fin015_overlays_differ_by_dashes() {
    let spec = prices(falling(30))
        .overlay(average("a", Average::Simple(2)))
        .overlay(average("b", Average::Simple(5)))
        .overlay(average("c", Average::Exponential(5)));
    let rt = open(spec);
    let mut found: Vec<StrokePattern> = Vec::new();
    for part in rt.state.chart.price_plot().scene().primitives() {
        if let Primitive::Polyline {
            pattern,
            role: PaintRole::Series(_),
            ..
        } = part
            && !found.contains(pattern)
        {
            found.push(*pattern);
        }
    }
    assert_eq!(found.len(), 3);
    for key in ["a", "b", "c"] {
        assert!(there(&rt, &format!("f/legend/{key}")));
    }
}

/// `FIN-016`: a rising candle of almost no height is at least 3.5 points tall.
#[test]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn fin016_a_small_rising_candle_can_be_seen() {
    let mut rt = open(prices(vec![
        period(0, [50.0, 100.0, 0.0, 40.0], Some(1.0)),
        period(1, [53.0, 53.02, 52.99, 53.01], Some(1.0)),
    ]));
    let gain = bytes(Kit::neutral(false).ext::<ChartTokens>().gain);
    let shot = Shot::of(&mut rt, SIZE);
    let [x, y, width, height] = areas(&rt)[0];
    let column = ((x + width * 0.75) * 2.0) as usize;
    let columns = column - 8..column + 8;
    let rows = (y * 2.0) as usize..((y + height) * 2.0) as usize;
    let inked = |r: &usize| columns.clone().any(|c| alike(shot.pixel(c, *r), gain));
    let rows: Vec<_> = rows.filter(inked).collect();
    let tall = rows[rows.len() - 1] - rows[0] + 1;
    assert!(tall >= 6, "{tall} pixels are less than 3.5 points");
}

/// `FIN-020`, `FIN-002`, `FIN-040`, J1.2: one line through both panes and one readout with all values; only
/// the overlay step runs.
#[test]
fn fin020_one_line_and_one_readout_for_both_panes() {
    let spec = prices(week())
        .overlay(average("slow", Average::Simple(3)))
        .overlay(average("fast", Average::Simple(2)));
    let mut rt = open(spec);
    let texts = Messages::default();
    let (x, y) = in_pane(&rt, 1, 0.05);
    point_at(&mut rt, x, y);
    let stats = |rt: &Runtime<H>| {
        let chart = &rt.state.chart;
        [chart.price_plot().stats(), chart.volume_plot().stats()]
            .map(|s| (s.data, s.transform, s.scale, s.scene))
    };
    let before = stats(&rt);
    // The middle of the fourth of six slots, then of the second and the third.
    for pane in [1, 0] {
        let (x, y) = in_pane(&rt, pane, 3.5 / 6.0);
        point_at(&mut rt, x, y);
        let lines = [rt.state.chart.price_plot(), rt.state.chart.volume_plot()].map(crosshair);
        let [Some(price), Some(volume)] = lines else {
            panic!("a line in both panes: {lines:?}");
        };
        close(price, volume, 0.1);
        // The averages: (8 + 8 + 13) / 3 = 9.67 and (8 + 13) / 2 = 10.5.
        let words = shown_in(&rt, "f/readout");
        holds(
            &words,
            &["8", "14", "7.5", "13", "300", "SLOW", "9.6", "FAST", "10.5"],
        );
    }
    let (x, y) = in_pane(&rt, 0, 1.5 / 6.0);
    point_at(&mut rt, x, y);
    let words = shown_in(&rt, "f/readout");
    says(&words, &texts.financial_without_volume);
    let (x, _) = in_pane(&rt, 0, 2.5 / 6.0);
    point_at(&mut rt, x, y);
    let words = shown_in(&rt, "f/readout");
    for part in fixed(&texts.financial_without_volume) {
        assert!(!words.contains(&part), "the volume is zero: {words}");
    }
    assert_eq!(stats(&rt), before);
    assert!(taken(&mut rt).is_empty());
}

/// `FIN-002`, J1.1: a volume of zero and a missing one look different in the pane.
#[test]
fn fin002_the_pane_tells_a_missing_volume_from_zero() {
    let with = |volume| {
        let mut all = week();
        all[2].volume = volume;
        open(prices(all))
    };
    let (mut zero, mut none) = (with(Some(0.0)), with(None));
    let pane = areas(&zero)[1];
    let (found, _) = Shot::of(&mut zero, SIZE)
        .changed(&Shot::of(&mut none, SIZE))
        .expect("a difference");
    assert!(
        found[1] + found[3] > pane[1] && found[1] < pane[1] + pane[3] + 1.0,
        "{found:?} in {pane:?}"
    );
}

/// `FIN-021`, `FIN-023`, J2.1: dragging and zooming either pane move both, one event each, within the data.
#[test]
fn fin021_either_pane_moves_both() {
    for pane in [0, 1] {
        let mut rt = open(prices(falling(40)));
        let report = |rt: &mut Runtime<H>| {
            let (first, last) = shown_now(rt);
            assert_eq!(only(rt), FinancialEvent::ViewportChanged { first, last });
            let chart = &rt.state.chart;
            assert_eq!(
                chart.price_plot().viewport().x,
                chart.volume_plot().viewport().x
            );
            (first, last)
        };
        let middle = in_pane(&rt, pane, 0.5);
        press_at(&mut rt, middle.0, middle.1);
        let _ = taken(&mut rt);
        turn(&mut rt, middle, 100.0, Mods::default());
        let (first, last) = report(&mut rt);
        assert!(first > 0 && last < 39, "{first} to {last}");
        let to = in_pane(&rt, pane, 0.3);
        drag(&mut rt, middle, to);
        let (moved, _) = report(&mut rt);
        assert!(moved > first, "{moved} after {first}");
        // Far beyond the last period.
        for _ in 0..6 {
            let (from, to) = (in_pane(&rt, pane, 0.95), in_pane(&rt, pane, 0.05));
            drag(&mut rt, from, to);
        }
        let (start, end) = shown_now(&rt);
        assert_eq!(end, 39);
        assert!(end - start <= last - first + 1, "{start} to {end}");
    }
}

/// `FIN-022`, `FIN-023`, `FIN-031`, `keys`, J2.2: what each key does, and what is reported and announced.
#[test]
fn fin022_every_action_has_a_key() {
    let mut rt = open(prices(falling(40)));
    let event = |rt: &mut Runtime<H>| {
        let (first, last) = shown_now(rt);
        assert_eq!(only(rt), FinancialEvent::ViewportChanged { first, last });
        (first, last)
    };
    tab_to(&mut rt, "f/plot");
    let _ = said(&mut rt);
    press(&mut rt, Key::Right);
    // The first period: 19, 20, 16, 17 and the volume 1.
    holds(&said(&mut rt), &["19", "20", "16", "17", "1"]);
    press(&mut rt, Key::Right);
    holds(&said(&mut rt), &["19.1", "20.1", "16.1", "17.1", "2"]);
    holds(
        &shown_in(&rt, "f/readout"),
        &["19.1", "20.1", "16.1", "17.1"],
    );
    press(&mut rt, Key::Left);
    holds(&said(&mut rt), &["19", "20", "16", "17"]);
    press(&mut rt, Key::End);
    // Period 39: 23.9 high and the volume 40.
    holds(&said(&mut rt), &["23.9", "40"]);
    press(&mut rt, Key::Home);
    assert!(taken(&mut rt).is_empty());
    press(&mut rt, Key::Enter);
    assert_eq!(
        only(&mut rt),
        FinancialEvent::Activated { first: 0, last: 0 }
    );
    press(&mut rt, Key::Escape);
    assert!(taken(&mut rt).is_empty());
    assert!(!there(&rt, "f/readout") || !shown_in(&rt, "f/readout").contains("20"));

    type_text(&mut rt, "+");
    let (first, last) = event(&mut rt);
    assert!(
        first > 0 && last < 39,
        "about the middle: {first} to {last}"
    );
    press(&mut rt, Key::PageUp);
    let (start, end) = event(&mut rt);
    assert!(start < first && end < last, "{start} to {end}");
    press(&mut rt, Key::PageDown);
    let _ = event(&mut rt);
    type_text(&mut rt, "-");
    let _ = event(&mut rt);
    for _ in 0..12 {
        type_text(&mut rt, "+");
    }
    let _ = taken(&mut rt);
    let (first, last) = shown_now(&rt);
    assert_eq!(last - first + 1, 5, "at least 5 periods");
    type_text(&mut rt, "0");
    assert_eq!(event(&mut rt), (0, 39));
    type_text(&mut rt, "t");
    assert_eq!(only(&mut rt), FinancialEvent::TableToggled(true));
}

/// `FIN-023`: a step beyond the window moves it and reports that.
#[test]
fn fin023_a_step_beyond_the_window_moves_it() {
    let mut rt = open(prices(falling(40)));
    assert!(rt.state.chart.show_periods(10, 19));
    settle(&mut rt);
    tab_to(&mut rt, "f/plot");
    press(&mut rt, Key::Right);
    assert!(taken(&mut rt).is_empty());
    press(&mut rt, Key::Left);
    let (first, last) = shown_now(&rt);
    assert_eq!(
        only(&mut rt),
        FinancialEvent::ViewportChanged { first, last }
    );
    assert_eq!(first, 9);
}

/// `FIN-023`, `FIN-022`: the buttons and the legend entries, one event each, all tab stops of their own.
#[test]
fn fin023_each_button_reports_one_event() {
    let mut rt = open(prices(falling(40)).overlay(average("a", Average::Simple(3))));
    for key in ["zoom-in", "zoom-out", "zoom-in", "all"] {
        click(&mut rt, &format!("f/toolbar/{key}"));
        let (first, last) = shown_now(&rt);
        assert_eq!(
            only(&mut rt),
            FinancialEvent::ViewportChanged { first, last },
            "{key}"
        );
    }
    assert_eq!(shown_now(&rt), (0, 39));
    assert_eq!(fact(&rt, "f/legend/a").toggled, Some(true));
    click(&mut rt, "f/legend/a");
    let wanted = FinancialEvent::OverlayToggled {
        id: id("a"),
        shown: false,
    };
    assert_eq!(only(&mut rt), wanted);
    assert!(!rt.state.chart.is_shown(&id("a")));
    assert_eq!(fact(&rt, "f/legend/a").toggled, Some(false));
    let (x, y) = in_pane(&rt, 0, 0.5);
    point_at(&mut rt, x, y);
    assert!(
        !shown_in(&rt, "f/readout").contains("[A"),
        "only shown overlays"
    );
    click(&mut rt, "f/toolbar/table");
    assert_eq!(only(&mut rt), FinancialEvent::TableToggled(true));
    click(&mut rt, "f/toolbar/table");
    assert_eq!(only(&mut rt), FinancialEvent::TableToggled(false));
    let mut stops = 0;
    for _ in 0..12 {
        press(&mut rt, Key::Tab);
        stops += usize::from(["f/plot", "f/price", "f/volume"].contains(&focused(&rt).as_str()));
        if focused(&rt) == "f/plot" {
            break;
        }
    }
    assert_eq!(stops, 1, "the panes are one tab stop");
}

fn long_page(s: &H, _: &mut Cx<H>) -> El {
    let chart = chart_of(s).build(s, &s.kit);
    col()
        .w_full()
        .h_full()
        .key("page")
        .scroll(ScrollSpec::default())
        .child(col().w_full().h(400.0).child(chart))
        .child(col().w_full().h(2000.0))
}

/// `FIN-024`, J2.1: without focus the page scrolls; with a modifier key or the focus the chart zooms.
#[test]
fn fin024_the_wheel_zooms_only_a_chart_with_the_focus() {
    let start = || {
        let state = FinancialState::new("f", prices(falling(40))).unwrap();
        open_with(Host::new(state), long_page, SIZE)
    };
    let mut rt = start();
    let (place, top) = (in_pane(&rt, 0, 0.5), rect(&rt, "f/plot")[1]);
    let mut moved = false;
    for dy in [60.0, -60.0] {
        turn(&mut rt, place, dy, Mods::default());
        moved |= (rect(&rt, "f/plot")[1] - top).abs() > 1.0;
    }
    assert!(moved, "the page scrolls");
    assert!(taken(&mut rt).is_empty());
    assert_eq!(shown_now(&rt), (0, 39));
    let mut rt = start();
    turn(&mut rt, place, 100.0, PRIMARY);
    assert!(matches!(
        only(&mut rt),
        FinancialEvent::ViewportChanged { .. }
    ));
    let mut rt = start();
    press_at(&mut rt, place.0, place.1);
    let _ = taken(&mut rt);
    turn(&mut rt, place, 100.0, Mods::default());
    assert!(matches!(
        only(&mut rt),
        FinancialEvent::ViewportChanged { .. }
    ));
}

/// `FIN-030`, `FIN-002`, `FIN-006`, J4.1: role, name, and the facts as description.
#[test]
fn fin030_the_chart_is_named_and_summarized() {
    let rt = open(prices(week()).overlay(average("slow", Average::Simple(5))));
    let chart = named(&rt, "Share");
    assert!(
        !matches!(chart.role, Role::Unknown | Role::GenericContainer),
        "{chart:?}"
    );
    // 6 periods, 14 highest, 7 lowest, 11.5 last, 700 traded, one without, the average 10.3.
    holds(
        &chart.description,
        &["6", "14", "7", "11.5", "700", "1", "SLOW", "10.3"],
    );
}

/// `FIN-032`, `FIN-002`, J4.1: all periods with every value and the direction in words, in the place of the
/// panes.
#[test]
fn fin032_the_table_has_every_value_and_the_direction() {
    let mut rt = open(prices(week()).overlay(average("slow", Average::Simple(5))));
    click(&mut rt, "f/toolbar/table");
    assert!(there(&rt, "f/table") && !there(&rt, "f/price") && !there(&rt, "f/volume"));
    let words = shown_in(&rt, "f/table");
    holds(&words, &["13.5", "7.5", "300", "250", "10.3"]);
    let texts = Messages::default();
    for text in [
        &texts.financial_rising,
        &texts.financial_falling,
        &texts.financial_unchanged,
        &texts.financial_without_volume,
    ] {
        says(&words, text);
    }
    let all = facts(&rt);
    let heads = all.iter().filter(|f| f.role == Role::ColumnHeader);
    let heads: Vec<_> = heads.map(|f| f.name.clone()).collect();
    let heads = heads.join("|");
    for text in [
        &texts.financial_open,
        &texts.financial_high,
        &texts.financial_low,
        &texts.financial_close,
        &texts.financial_volume,
        &texts.financial_direction,
    ] {
        says(&heads, text);
    }
    holds(&heads, &["SLOW"]);
}

/// `FIN-032`, `keys.table`: of 5,000 rows only those near the visible part are built; the keys reach all.
#[test]
fn fin032_only_rows_near_the_visible_part_are_built() {
    let mut all = falling(5000);
    all[4999].volume = Some(777_777.0);
    let mut rt = open(prices(all));
    tab_to(&mut rt, "f/plot");
    type_text(&mut rt, "t");
    assert!(rt.elements().len() < 1500, "{}", rt.elements().len());
    let first = shown_in(&rt, "f/table");
    assert!(!first.contains("777777"));
    press(&mut rt, Key::End);
    holds(&shown_in(&rt, "f/table"), &["777777"]);
    press(&mut rt, Key::Home);
    assert_eq!(shown_in(&rt, "f/table"), first);
    type_text(&mut rt, "t");
    assert!(there(&rt, "f/plot") && there(&rt, "f/price"));
}

/// `CHT-008`, `FIN-032`: the sheet of a financial chart has the plain values also with German texts.
#[test]
fn cht008_the_sheet_of_prices_has_the_plain_values() {
    let one = period(
        0,
        [-1_234_567.5, 1_234_568.5, -1_234_569.5, 1.25],
        Some(7_654_321.5),
    );
    let state = FinancialState::new("f", prices(vec![one])).unwrap();
    let sheet = state.sheet(&Zone::utc(), &Messages::german());
    let words: Vec<String> = sheet.rows.iter().flatten().map(SheetCell::words).collect();
    for wanted in ["-1234567.5", "1234568.5", "-1234569.5", "1.25", "7654321.5"] {
        assert!(words.iter().any(|w| w == wanted), "{wanted} in {words:?}");
    }
}

/// `interfaces.marks.averages`: an average has the decimals of the closes, at least 2 and at most 8.
#[test]
fn fin020_averages_have_the_decimals_of_the_closes() {
    // (8 + 8 + 13) / 3 = 9.6666…; (1.125 + 1.25 + 1.5) / 3 = 1.291666…;
    // (0.1234567891 + 0.2 + 0.3) / 3 = 0.2078189297.
    for (closes, wanted, longer) in [
        ([8.0, 8.0, 13.0], "9.67", "9.667"),
        ([1.125, 1.25, 1.5], "1.292", "1.2917"),
        ([0.123_456_789_1, 0.2, 0.3], "0.20781893", "0.20781893"),
    ] {
        let days = (0..).zip(closes).map(|(n, c)| period(n, [c; 4], None));
        let spec = prices(days.collect()).overlay(average("slow", Average::Simple(3)));
        let mut rt = open(spec);
        let (x, y) = in_pane(&rt, 0, 2.5 / 3.0);
        point_at(&mut rt, x, y);
        let words = shown_in(&rt, "f/readout");
        counts(&words, &[wanted]);
        assert!(wanted == longer || !words.contains(longer), "{words}");
    }
}

fn formatted(s: &H, _: &mut Cx<H>) -> El {
    let chart = chart_of(s)
        .format_time(|t| format!("T{}T", t / 86_400_000))
        .format_price(|p| format!("P{p}P"))
        .format_volume(|v| format!("V{v}V"))
        .build(s, &s.kit);
    col().w_full().h_full().child(chart)
}

/// `FIN-033`, J4.1: the formats of the host in readout, summary and table.
#[test]
fn fin033_the_host_formats_times_prices_and_volumes() {
    let state = FinancialState::new("f", prices(week())).unwrap();
    let mut rt = open_with(Host::new(state), formatted, SIZE);
    let (x, y) = in_pane(&rt, 0, 0.05);
    point_at(&mut rt, x, y);
    holds(
        &shown_in(&rt, "f/readout"),
        &["T20458T", "P14P", "P9P", "P12P", "V100V"],
    );
    holds(&named(&rt, "Share").description, &["P14P", "P7P", "V700V"]);
    click(&mut rt, "f/toolbar/table");
    holds(&shown_in(&rt, "f/table"), &["T20465T", "P11.5P", "V250V"]);
}

/// `FIN-033`, J4.1: with German texts in the `Kit` no English text of the library is left.
#[test]
fn fin033_all_texts_come_from_the_kit() {
    let (english, german) = (Messages::default(), Messages::german());
    let kit = plain().with_ext(german.clone());
    let state = FinancialState::new("f", prices(week())).unwrap();
    let mut rt = open_with(Host::with_kit(state, kit), page, SIZE);
    let pairs = [
        (
            &english.financial_rising_candle,
            &german.financial_rising_candle,
        ),
        (
            &english.financial_falling_candle,
            &german.financial_falling_candle,
        ),
        (&english.financial_price, &german.financial_price),
        (&english.financial_open, &german.financial_open),
        (&english.financial_close, &german.financial_close),
        (&english.financial_summary, &german.financial_summary),
        (
            &english.financial_summary_volume,
            &german.financial_summary_volume,
        ),
        (
            &english.financial_summary_closes,
            &german.financial_summary_closes,
        ),
        (
            &english.financial_without_volume,
            &german.financial_without_volume,
        ),
        (&english.financial_direction, &german.financial_direction),
        (&english.chart_zoom_in, &german.chart_zoom_in),
        (&english.chart_table, &german.chart_table),
    ];
    let check = |rt: &mut Runtime<H>| {
        let all = all_texts(rt);
        translated(&all, &pairs);
        all
    };
    says(&check(&mut rt), &german.financial_rising_candle);
    tab_to(&mut rt, "f/plot");
    press(&mut rt, Key::Right);
    let _ = check(&mut rt);
    type_text(&mut rt, "t");
    says(&check(&mut rt), &german.financial_direction);
}

/// `FIN-025`: the window of the view keeps its periods when the host appends one.
#[test]
fn fin025_appended_periods_keep_the_view() {
    let mut rt = open(prices(falling(40)));
    assert!(rt.state.chart.show_periods(5, 14));
    settle(&mut rt);
    rt.state.chart.set_spec(prices(falling(41))).unwrap();
    settle(&mut rt);
    assert_eq!(shown_now(&rt), (5, 14));
    assert!(rt.state.chart.show_periods(31, 40));
    rt.state.chart.set_spec(prices(falling(42))).unwrap();
    settle(&mut rt);
    assert_eq!(shown_now(&rt), (32, 41));
}

/// `FIN-041`, J3.1: panning does not build the marks again.
#[test]
fn fin041_marks_are_built_only_when_they_change() {
    let mut rt = open(prices(falling(5000)).overlay(average("a", Average::Simple(9))));
    assert!(rt.state.chart.show_periods(1000, 1499));
    settle(&mut rt);
    let data = |rt: &Runtime<H>| {
        let chart = &rt.state.chart;
        (
            chart.price_plot().stats().data,
            chart.volume_plot().stats().data,
        )
    };
    let before = data(&rt);
    let parts = rt.state.chart.price_plot().scene().primitives().len();
    assert!(parts < 2000, "{parts} parts for what is in view");
    for start in [1100, 1300, 2000] {
        assert!(rt.state.chart.show_periods(start, start + 499));
        settle(&mut rt);
    }
    assert_eq!(data(&rt), before);
}

/// `FIN-040`: a step within the window runs the overlay step only.
#[test]
fn fin040_a_step_runs_the_overlay_step_only() {
    let mut rt = open(prices(falling(40)));
    tab_to(&mut rt, "f/plot");
    press(&mut rt, Key::Right);
    let stats = |rt: &Runtime<H>| {
        let s = rt.state.chart.price_plot().stats();
        (s.data, s.transform, s.scale, s.scene)
    };
    let before = stats(&rt);
    for _ in 0..5 {
        press(&mut rt, Key::Right);
    }
    assert_eq!(stats(&rt), before);
}

/// `small`: the parts go in their order, each below its size in height or width.
#[test]
fn fin010_a_small_chart_leaves_parts_out() {
    let texts = Messages::default();
    let parts = |size| {
        let rt = open_at(
            prices(week()).overlay(average("a", Average::Simple(2))),
            size,
        );
        let words = shown(&rt);
        [
            fixed(&texts.financial_volume)
                .iter()
                .all(|t| words.contains(t)),
            there(&rt, "f/legend/a"),
            there(&rt, "f/toolbar/table"),
            words.contains("[Share]"),
        ]
    };
    for (least, order) in [(240.0, 0), (200.0, 1), (160.0, 2), (120.0, 3)] {
        let mut wanted = [false; 4];
        wanted[order..].fill(true);
        assert_eq!(parts((600.0, least)), wanted, "600 by {least}");
        wanted[order] = false;
        assert_eq!(parts((600.0, least - 1.0)), wanted, "600 by {least} - 1");
        assert_eq!(parts((least - 1.0, 600.0)), wanted, "{least} - 1 by 600");
    }
}

/// `FIN-042`, J4.2: no data, no size and no key make the chart panic, in any state of the data.
#[test]
fn fin042_nothing_makes_the_view_panic() {
    let huge = f64::MAX;
    let sets = [
        vec![],
        vec![period(0, [0.0; 4], None)],
        vec![
            period(0, [-huge, huge, -huge, huge], Some(huge)),
            period(9, [0.0; 4], None),
        ],
    ];
    for periods in sets {
        for size in [(1.0, 1.0), (80.0, 50.0), SIZE] {
            let mut rt = open_at(prices(periods.clone()).keep_gaps(), size);
            press_at(&mut rt, size.0 / 2.0, size.1 / 2.0);
            for key in [Key::Right, Key::End, Key::PageUp, Key::Enter, Key::Escape] {
                press(&mut rt, key);
            }
            type_text(&mut rt, "+-0t");
            for data in [
                Loadable::Loading,
                Loadable::Empty,
                Loadable::Failed("no".to_owned()),
            ] {
                rt.state.data = data;
                settle(&mut rt);
            }
        }
    }
}

/// `stories.ids` (`RKA-064`): the contract freezes this identity.
#[test]
fn fin030_the_story_has_its_identity() {
    assert!(stories().iter().any(|s| s.id == "charts.financial.candles"));
}

/// `FIN-005`, J3.1: whatever part is in view, each mark begins at a multiple of the group from the first
/// period on.
#[test]
fn fin005_groups_count_from_the_first_period() {
    let mut rt = open(prices(falling(3000)));
    for start in [7, 500, 1234] {
        assert!(rt.state.chart.show_periods(start, start + 999));
        settle(&mut rt);
        let group = rt.state.chart.grouping();
        assert!(group > 1);
        let (x, y) = in_pane(&rt, 0, 0.5);
        press_at(&mut rt, x, y);
        let _ = taken(&mut rt);
        press(&mut rt, Key::Right);
        press(&mut rt, Key::Enter);
        let events = taken(&mut rt);
        let Some(FinancialEvent::Activated { first, last }) = events.last() else {
            panic!("a mark: {events:?}");
        };
        assert_eq!(
            (first % group, last - first + 1),
            (0, group),
            "from {start}"
        );
        press(&mut rt, Key::Escape);
    }
}

/// `FIN-031`, J2.2: what is announced is the readout: every value of the mark and of the shown overlays.
#[test]
fn fin031_the_readout_is_announced() {
    let mut rt = open(prices(week()).overlay(average("slow", Average::Simple(3))));
    tab_to(&mut rt, "f/plot");
    press(&mut rt, Key::End);
    let _ = said(&mut rt);
    press(&mut rt, Key::Left);
    // Day 4; the average of 8, 13 and 11 is 10.67.
    let words = said(&mut rt);
    holds(&words, &["13", "13.5", "7", "11", "50", "SLOW", "10.6"]);
    press(&mut rt, Key::Home);
    let _ = said(&mut rt);
    press(&mut rt, Key::Right);
    says(
        &said(&mut rt),
        &Messages::default().financial_without_volume,
    );
}
