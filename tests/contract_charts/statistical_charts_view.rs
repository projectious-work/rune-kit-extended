//! `statistical-charts@v2`: what the charts show, and how pointer, keyboard and screen reader use them (J1
//! to J4).

use rune_kit_extended::model::base::Loadable;
use rune_kit_extended::model::chart::{
    Binning, ColorScale, HeatAxis, HeatData, Heatmap, StatSpec, WaterfallKind,
};
use rune_kit_extended::model::export::SheetCell;
use rune_kit_extended::model::plot::{PaintRole, Primitive};
use rune_kit_extended::rune::a11y::Role;
use rune_kit_extended::rune::{Cx, El, Key, Mods, Pick, Runtime, ScrollSpec, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{
    StatItem, StatisticalChart, StatisticalEvent, StatisticalState,
};
use rune_kit_extended::view::messages::{Locale, Messages, MobileMessages};
use rune_kit_extended::view::stories::stories;
use rune_kit_extended::view::tokens::{ChartTokens, Design};

use crate::common::{
    Host, PRIMARY, Shot, alike, all_texts, area, bytes, close, drag, fact, facts, fixed, holds, id,
    labels, named, one_color, only, open_with, overlaps, place_in, point_at, press_at, said, says,
    shown, shown_in, taken, there, translated, turn, words,
};
use crate::statistical_charts::{cells, flow, group, histogram, names, pareto};
use crate::support::{click, press, rect, settle, tab_to, type_text};

type H = Host<StatisticalState, StatisticalEvent>;
type Page = fn(&H, &mut Cx<H>) -> El;

const SIZE: (f32, f32) = (640.0, 400.0);

fn chart_of(s: &H) -> StatisticalChart<H> {
    StatisticalChart::new(|h: &H| &h.chart, |h: &mut H| &mut h.chart)
        .data(s.data.clone())
        .on_event(|h: &mut H, event, _| h.log.push(event))
}

fn page(s: &H, _: &mut Cx<H>) -> El {
    col().w_full().h_full().child(chart_of(s).build(s, &s.kit))
}

fn plain() -> Kit {
    Kit::neutral(false).with_ext(Locale::default().group(None))
}

fn open_as(spec: StatSpec, kit: Kit, page: Page, size: (f32, f32)) -> Runtime<H> {
    let state = StatisticalState::new("s", spec).unwrap();
    open_with(Host::with_kit(state, kit), page, size)
}

fn open(spec: StatSpec) -> Runtime<H> {
    open_as(spec, plain(), page, SIZE)
}

/// A start of 100, changes of + 25, none and - 60, a subtotal of 65 and an end of 65.
fn steps() -> StatSpec {
    use WaterfallKind::{Change, End, Start, Subtotal};
    flow(&[
        ("Open", Start(100.0)),
        ("Gain", Change(Some(25.0))),
        ("Lost", Change(None)),
        ("Cost", Change(Some(-60.0))),
        ("Half", Subtotal),
        ("Close", End),
    ])
}

/// Two rows of three cells: 0, missing, 70 above 20, 36, 4.
fn heat() -> Heatmap {
    let all = [
        (0, 0, Some(0.0)),
        (1, 0, None),
        (2, 0, Some(70.0)),
        (0, 1, Some(20.0)),
        (1, 1, Some(36.0)),
        (2, 1, Some(4.0)),
    ];
    cells(
        names(&["Mon", "Tue", "Wed"]),
        names(&["North", "South"]),
        &all,
    )
}

fn map() -> StatSpec {
    StatSpec::heatmap("Chart", heat())
}

/// The middle of one of `count` equal columns of the plot, at a part of its height.
fn column(rt: &Runtime<H>, n: u8, count: u8, down: f32) -> (f32, f32) {
    let [x, y, width, height] = area(rt);
    let across = (f32::from(n) + 0.5) / f32::from(count);
    (x + width * across, y + height * down)
}

fn description(rt: &Runtime<H>) -> String {
    named(rt, "Chart").description
}

fn without_values(s: &H, _: &mut Cx<H>) -> El {
    let chart = chart_of(s).format_value(|_| "x".to_owned());
    col().w_full().h_full().child(chart.build(s, &s.kit))
}

/// Whether two charts differ in one of `count` columns when all their marks have one color and all their
/// numbers one text.
fn differ(one: StatSpec, other: StatSpec, n: u8, count: u8) -> bool {
    let mut one = open_as(one, one_color(), without_values, SIZE);
    let mut other = open_as(other, one_color(), without_values, SIZE);
    let [x, y, width, height] = area(&one);
    assert_eq!(area(&one), area(&other));
    let wide = width / f32::from(count);
    let place = [
        x + wide * f32::from(n) + 2.0,
        y + 2.0,
        wide - 4.0,
        height - 4.0,
    ];
    let (one, other) = (Shot::of(&mut one, SIZE), Shot::of(&mut other, SIZE));
    one.changed_in(&other, place).is_some()
}

/// `STA-011`, `STA-012`, `STA-003`, J1.1: the rule of the bins, the counts apart and bins of different width.
#[test]
fn sta011_the_summary_states_the_rule_of_the_bins() {
    let texts = Messages::default();
    let values = [
        Some(1.0),
        Some(2.5),
        Some(2.9),
        Some(3.0),
        None,
        Some(f64::NAN),
    ];
    let text = |binning| description(&open(histogram(&values, binning)));
    let width = text(Binning::Width {
        width: 2.0,
        origin: 1.0,
    });
    says(&width, &texts.stat_rule_width);
    says(&width, &texts.stat_missing);
    says(&width, &texts.stat_not_finite);
    says(&text(Binning::Count(3)), &texts.stat_rule_count);
    let uneven = text(Binning::Edges([0.0, 1.0, 5.0].into()));
    says(&uneven, &texts.stat_rule_edges);
    says(&uneven, &texts.stat_uneven);
    let even = text(Binning::Edges([0.0, 2.0, 4.0].into()));
    let part = &fixed(&texts.stat_uneven)[0];
    assert!(!even.contains(part), "{part} in {even}");
}

/// `STA-012`: the height of a bin is its count. Of the counts 1, 2 and 4 each is twice the one before.
#[test]
fn sta012_the_height_of_a_bin_is_its_count() {
    let values = [0.5, 1.5, 1.6, 2.1, 2.2, 2.3, 2.4].map(Some);
    let rt = open(histogram(
        &values,
        Binning::Edges([0.0, 1.0, 2.0, 3.0].into()),
    ));
    let heights: Vec<_> = bars(&rt).iter().map(|r| f64::from(r[3])).collect();
    assert_eq!(heights.len(), 3, "{heights:?}");
    close(heights[1] / heights[0], 2.0, 0.05);
    close(heights[2] / heights[0], 4.0, 0.1);
}

/// The filled bars in the plot from left to right, without the parts that stand on each other.
fn bars(rt: &Runtime<H>) -> Vec<[f32; 4]> {
    let parts = rt.state.chart.plot().scene().primitives().iter();
    let mut all: Vec<_> = parts
        .filter_map(|p| match p {
            Primitive::Rect { rect, role }
                if !matches!(
                    role,
                    PaintRole::Background | PaintRole::Grid | PaintRole::Axis
                ) =>
            {
                Some(*rect)
            }
            _ => None,
        })
        .collect();
    all.sort_by(|a, b| a[0].total_cmp(&b[0]).then(b[3].total_cmp(&a[3])));
    all.dedup_by(|a, b| a[0] + a[2] <= b[0] + b[2] + 0.5);
    all
}

/// `STA-021`, `STA-022`, J1.2: outliers are marks; the summary names the method; a group without values is
/// shown and said to have none.
#[test]
fn sta022_groups_without_values_are_shown() {
    let values: Vec<_> = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 30.0]
        .map(Some)
        .to_vec();
    let base = [
        group("a", &values),
        group("b", &[]),
        group("c", &values[..9]),
    ];
    let mut rt = open(StatSpec::box_plot("Chart", base.to_vec()));
    let texts = Messages::default();
    let about = description(&rt);
    says(&about, &texts.stat_box_summary);
    holds(&about, &["A", "B", "C", "5.5", "30"]);
    says(&about, &texts.stat_box_empty);
    let names: Vec<_> = labels(&rt, "x").into_iter().map(|w| w.text).collect();
    assert_eq!(names, ["A", "B", "C"]);
    let marks = rt.state.chart.plot().scene().primitives().iter();
    let marks = marks.filter(|p| matches!(p, Primitive::Marker { .. }));
    assert_eq!(marks.count(), 1, "one outlier");
    assert_eq!(rt.state.chart.items(), 3);
    tab_to(&mut rt, "s/plot");
    press(&mut rt, Key::Home);
    let _ = said(&mut rt);
    press(&mut rt, Key::Right);
    holds(&said(&mut rt), &["B"]);
    assert_eq!(rt.state.chart.current(), Some(StatItem::Group(id("b"))));
}

/// `STA-031`, J2.1: with one color for all, a missing cell still differs from one of zero.
#[test]
fn sta031_a_missing_cell_differs_by_shape() {
    let with = |value| {
        let all = [(0, 0, Some(0.0)), (1, 0, value), (2, 0, Some(70.0))];
        let map = cells(names(&["a", "b", "c"]), names(&["r"]), &all);
        StatSpec::heatmap("Chart", map)
    };
    assert!(differ(with(Some(0.0)), with(None), 1, 3));
    assert!(!differ(with(Some(0.0)), with(Some(0.0)), 1, 3));
}

/// `STA-032`, J2.1: a legend with the ends of the scale; about 20 the values 0 to 70 reach 50 to both sides.
#[test]
fn sta032_the_legend_shows_the_ends_of_the_scale() {
    let rt = open(map());
    holds(&shown_in(&rt, "s/legend"), &["0", "70"]);
    let mut map = heat();
    map.scale = ColorScale::Diverging { middle: 60.0 };
    let rt = open(StatSpec::heatmap("Chart", map));
    // 0 is 60 below the middle, so the other end is 120.
    holds(&shown_in(&rt, "s/legend"), &["0", "60", "120"]);
    let texts = Messages::default();
    says(&description(&rt), &texts.stat_heat_diverging);
    says(
        &description(&open(self::map())),
        &texts.stat_heat_sequential,
    );
}

fn luminance(pixel: [u8; 3]) -> f64 {
    let part = |v: u8| {
        let v = f64::from(v) / 255.0;
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * part(pixel[0]) + 0.7152 * part(pixel[1]) + 0.0722 * part(pixel[2])
}

fn ratio(one: [u8; 3], other: [u8; 3]) -> f64 {
    let (a, b) = (luminance(one) + 0.05, luminance(other) + 0.05);
    a.max(b) / a.min(b)
}

/// `STA-033`: the color of text has at least 6:1 on every cell, in a light and a dark theme and on both
/// scales. Where the text has less than 9:1 on a card it is two thirds of that, at least 4.5:1.
#[test]
fn sta033_values_can_be_read_on_every_color() {
    let steps: Vec<_> = (0..9_usize)
        .map(|n| (n, 0, Some(f64::from(u32::try_from(n).unwrap()))))
        .collect();
    let columns = || names(&["a", "b", "c", "d", "e", "f", "g", "h", "i"]);
    for dark in [false, true] {
        for scale in [
            ColorScale::Sequential,
            ColorScale::Diverging { middle: 4.0 },
        ] {
            let mut map = cells(columns(), names(&["r"]), &steps);
            map.scale = scale;
            let kit = Kit::neutral(dark);
            let text = bytes(kit.c.text_base);
            let card = bytes(kit.ext::<ChartTokens>().background);
            let on_card = ratio(text, card);
            let least = if on_card < 9.0 {
                (on_card * 2.0 / 3.0).max(4.5)
            } else {
                6.0
            };
            let spec = StatSpec::heatmap("Chart", map);
            let mut rt = open_as(spec, kit, page, SIZE);
            let shot = Shot::of(&mut rt, SIZE);
            for n in 0..9 {
                let (x, y) = column(&rt, n, 9, 0.2);
                let ground = shot.at(x, y);
                assert!(
                    ratio(text, ground) >= least - 0.1,
                    "{dark} {scale:?} {n}: {ground:?}"
                );
                // The ink of the value is this color, straight on the color of the cell.
                let middle = column(&rt, n, 9, 0.5);
                assert!(
                    shot.near([middle.0, middle.1], 8.0, text),
                    "{dark} {scale:?} {n}"
                );
                let beside = shot.at(x - 12.0, middle.1);
                assert!(alike(beside, ground), "no box: {beside:?} on {ground:?}");
            }
        }
    }
}

fn eights(s: &H, _: &mut Cx<H>) -> El {
    let chart = chart_of(s).format_value(|_| "888888".to_owned());
    col().w_full().h_full().child(chart.build(s, &s.kit))
}

fn nulls(s: &H, _: &mut Cx<H>) -> El {
    let chart = chart_of(s).format_value(|_| "888880".to_owned());
    col().w_full().h_full().child(chart.build(s, &s.kit))
}

/// Where a value stands in each of `count` columns: what differs between two texts of one width.
fn values(spec: &StatSpec, count: u8, size: (f32, f32)) -> (Runtime<H>, Vec<[f32; 4]>) {
    let mut one = open_as(spec.clone(), plain(), eights, size);
    let mut other = open_as(spec.clone(), plain(), nulls, size);
    let [x, y, width, height] = area(&one);
    let (first, second) = (Shot::of(&mut one, size), Shot::of(&mut other, size));
    let wide = width / f32::from(count);
    let places = (0..count).filter_map(|n| {
        let place = [x + wide * f32::from(n), y, wide, height];
        first.changed_in(&second, place).map(|(rect, _)| rect)
    });
    let places = places.collect();
    (one, places)
}

/// `STA-033`: the values stand in all cells or in none, and always in the readout.
#[test]
fn sta033_values_stand_in_all_cells_or_none() {
    let all: Vec<_> = (0..12).map(|n| (n, 0, Some(5.0))).collect();
    let columns = names(&["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"]);
    let spec = StatSpec::heatmap("Chart", cells(columns, names(&["r"]), &all));
    for (width, wanted) in [(1000.0, 12), (250.0, 0)] {
        let (mut rt, found) = values(&spec, 12, (width, 300.0));
        assert_eq!(found.len(), wanted, "at a width of {width}");
        let (x, y) = column(&rt, 3, 12, 0.5);
        point_at(&mut rt, x, y);
        holds(&shown_in(&rt, "s/tooltip"), &["888888"]);
    }
}

/// `STA-034`: the first category row is the top one, the first binned row the lowest.
#[test]
fn sta034_rows_begin_at_the_top_or_at_the_bottom() {
    let mut rt = open(map());
    let (x, y) = column(&rt, 2, 3, 0.25);
    press_at(&mut rt, x, y);
    let wanted = StatItem::Cell { column: 2, row: 0 };
    assert_eq!(only(&mut rt), StatisticalEvent::Activated(wanted));
    let map = Heatmap {
        columns: HeatAxis::Edges([0.0, 1.0, 2.0].into()),
        rows: HeatAxis::Edges([0.0, 1.0, 2.0].into()),
        data: HeatData::Points([Some((0.5, 0.5))].into()),
        scale: ColorScale::Sequential,
    };
    let mut rt = open(StatSpec::heatmap("Chart", map));
    let (x, y) = column(&rt, 0, 2, 0.75);
    press_at(&mut rt, x, y);
    let wanted = StatItem::Cell { column: 0, row: 0 };
    assert_eq!(only(&mut rt), StatisticalEvent::Activated(wanted));
}

/// `STA-042`, J3.1: with one color for all, a rise, a fall and a total still differ; the legend says how.
#[test]
fn sta042_rises_falls_and_totals_differ_by_shape() {
    use WaterfallKind::{Change, End, Start};
    let rise = flow(&[("a", Start(10.0)), ("b", Change(Some(5.0)))]);
    let fall = flow(&[("a", Start(15.0)), ("b", Change(Some(-5.0)))]);
    assert!(differ(rise, fall, 1, 2), "a rise and a fall from 10 to 15");
    let fall = flow(&[("a", Start(15.0)), ("b", Change(Some(-15.0)))]);
    let total = flow(&[("a", Start(15.0)), ("b", End)]);
    assert!(differ(fall, total, 1, 2), "a fall and a total from 0 to 15");
    let rise = flow(&[("a", Start(0.0)), ("b", Change(Some(15.0)))]);
    let total = flow(&[("a", Start(15.0)), ("b", End)]);
    assert!(differ(rise, total, 1, 2), "a rise and a total from 0 to 15");
    let texts = Messages::default();
    let rt = open(steps());
    let legend = shown_in(&rt, "s/legend");
    for text in [
        &texts.stat_legend_rise,
        &texts.stat_legend_fall,
        &texts.stat_legend_total,
    ] {
        says(&legend, text);
    }
}

/// `STA-041`, `STA-040`, J3.1: a missing change is a gap, and the summary counts it and names the totals.
#[test]
fn sta041_a_missing_change_is_a_gap() {
    let rt = open(steps());
    let [x, _, width, _] = area(&rt);
    let middle = width * 2.5 / 6.0;
    let over = |r: &&[f32; 4]| r[0] <= middle && middle <= r[0] + r[2] && r[3] > 2.0;
    assert_eq!(bars(&rt).iter().filter(over).count(), 0, "from {x}");
    let about = description(&rt);
    says(&about, &Messages::default().stat_flow_gaps);
    holds(&about, &["100", "65", "25", "60", "1"]);
}

/// `STA-050`, `STA-051`, J3.2: the bars in their order with shares to 100 %, in readout and summary.
#[test]
fn sta050_the_view_shows_the_sorted_bars() {
    let spec = pareto(&[
        ("Few", Some(20.0)),
        ("None", None),
        ("Many", Some(50.0)),
        ("Some", Some(30.0)),
    ]);
    let mut rt = open(spec);
    let names: Vec<_> = labels(&rt, "x").into_iter().map(|w| w.text).collect();
    assert_eq!(names, ["Many", "Some", "Few", "None"]);
    tab_to(&mut rt, "s/plot");
    for (name, value, share, item) in [("Many", "50", "50", 2), ("Some", "30", "80", 3)] {
        let _ = said(&mut rt);
        press(&mut rt, Key::Right);
        holds(&said(&mut rt), &[name, value, share]);
        assert_eq!(rt.state.chart.current(), Some(StatItem::Category(item)));
    }
    press(&mut rt, Key::Right);
    holds(&shown_in(&rt, "s/tooltip"), &["Few", "20", "100"]);
    says(&description(&rt), &Messages::default().stat_pareto_left);
}

/// `STA-060`, J4.1: the readout at the pointer, which takes no input, and the click on an item.
#[test]
fn sta060_the_readout_shows_the_item_at_the_pointer() {
    let mut rt = open(steps());
    assert!(!there(&rt, "s/tooltip"));
    let (x, y) = column(&rt, 1, 6, 0.15);
    point_at(&mut rt, x, y);
    holds(&shown_in(&rt, "s/tooltip"), &["Gain", "25", "125"]);
    assert!(taken(&mut rt).is_empty());
    let tip = rect(&rt, "s/tooltip");
    let at = (tip[0] + tip[2] / 2.0, tip[1] + tip[3] / 2.0);
    for (x, y) in [at, (tip[0] + 2.0, at.1)] {
        let found = rt.element_at_with(x, y, Pick::new().interactive(true));
        let top = found.as_ref().and_then(|e| e.key.as_deref()).unwrap_or("");
        assert!(!top.starts_with("s/tooltip"), "{top}");
    }
    let (x, y) = column(&rt, 0, 6, 0.5);
    press_at(&mut rt, x, y);
    assert_eq!(
        only(&mut rt),
        StatisticalEvent::Activated(StatItem::Step(0))
    );
}

/// `STA-061`, `STA-062`, `STA-071`, `keys`, J4.1: what each key does, with what it reports and announces.
#[test]
fn sta061_every_action_has_a_key() {
    let mut rt = open(steps());
    let x = |rt: &Runtime<H>| rt.state.chart.plot().viewport().x;
    let all = x(&rt);
    tab_to(&mut rt, "s/plot");
    let _ = said(&mut rt);
    for (name, value) in [
        ("Open", "100"),
        ("Gain", "25"),
        ("Lost", ""),
        ("Cost", "60"),
    ] {
        press(&mut rt, Key::Right);
        holds(&said(&mut rt), &[name, value]);
    }
    press(&mut rt, Key::Left);
    says(&said(&mut rt), &Messages::default().stat_no_value);
    press(&mut rt, Key::End);
    holds(&said(&mut rt), &["Close", "65"]);
    press(&mut rt, Key::Home);
    assert_eq!(rt.state.chart.current(), Some(StatItem::Step(0)));
    assert!(taken(&mut rt).is_empty());
    press(&mut rt, Key::Enter);
    assert_eq!(
        only(&mut rt),
        StatisticalEvent::Activated(StatItem::Step(0))
    );
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.chart.current(), None);
    assert!(taken(&mut rt).is_empty());
    let moved = |rt: &mut Runtime<H>| {
        let now = rt.state.chart.plot().viewport().x;
        assert_eq!(only(rt), StatisticalEvent::ViewportChanged(now));
        now
    };
    type_text(&mut rt, "+");
    let near = moved(&mut rt);
    assert!(near.start() > all.start() && near.end() < all.end());
    press(&mut rt, Key::PageUp);
    let early = moved(&mut rt);
    assert!(early.start() < near.start() && early.start() >= all.start() - 1e-9);
    press(&mut rt, Key::PageDown);
    assert!(moved(&mut rt).start() > early.start());
    type_text(&mut rt, "0");
    assert_eq!(moved(&mut rt), all);
    type_text(&mut rt, "+");
    let near = moved(&mut rt);
    type_text(&mut rt, "-");
    let wide = moved(&mut rt);
    assert!(wide.end() - wide.start() > near.end() - near.start());
    type_text(&mut rt, "t");
    assert_eq!(only(&mut rt), StatisticalEvent::TableToggled(true));
    type_text(&mut rt, "t");
    assert_eq!(only(&mut rt), StatisticalEvent::TableToggled(false));
}

/// `STA-061`, `keys.arrows`: in a heatmap Left and Right go by column, Up and Down by row.
#[test]
fn sta061_arrows_go_through_the_cells() {
    let mut rt = open(map());
    tab_to(&mut rt, "s/plot");
    press(&mut rt, Key::Home);
    let at = |rt: &Runtime<H>| match rt.state.chart.current() {
        Some(StatItem::Cell { column, row }) => (column, row),
        other => panic!("{other:?}"),
    };
    assert_eq!(at(&rt), (0, 0));
    let _ = said(&mut rt);
    press(&mut rt, Key::Right);
    assert_eq!(at(&rt), (1, 0));
    let words = said(&mut rt);
    holds(&words, &["Tue", "North"]);
    says(&words, &Messages::default().stat_no_value);
    press(&mut rt, Key::Down);
    assert_eq!(at(&rt), (1, 1));
    holds(&said(&mut rt), &["Tue", "South", "36"]);
    press(&mut rt, Key::Up);
    press(&mut rt, Key::Left);
    assert_eq!(at(&rt), (0, 0));
    press(&mut rt, Key::End);
    assert_eq!(at(&rt), (2, 1));
}

/// `STA-062`: a step that moves the range reports it.
#[test]
fn sta062_a_step_beyond_the_range_moves_it() {
    let mut rt = open(steps());
    tab_to(&mut rt, "s/plot");
    press(&mut rt, Key::Home);
    type_text(&mut rt, "++");
    let _ = taken(&mut rt);
    let before = rt.state.chart.plot().viewport().x;
    press(&mut rt, Key::End);
    let now = rt.state.chart.plot().viewport().x;
    assert_ne!(now, before);
    assert_eq!(only(&mut rt), StatisticalEvent::ViewportChanged(now));
}

/// `STA-063`, `STA-062`: the drag and the buttons change the range along x only, within the data.
#[test]
fn sta063_the_range_changes_along_x_within_the_data() {
    let mut rt = open(steps());
    let all = rt.state.chart.plot().viewport();
    click(&mut rt, "s/toolbar/zoom-in");
    let near = rt.state.chart.plot().viewport();
    assert_eq!(only(&mut rt), StatisticalEvent::ViewportChanged(near.x));
    assert_eq!(near.y, all.y);
    let (from, to) = (column(&rt, 5, 6, 0.5), column(&rt, 0, 6, 0.3));
    drag(&mut rt, from, to);
    let moved = rt.state.chart.plot().viewport();
    let events = taken(&mut rt);
    assert_eq!(events, [StatisticalEvent::ViewportChanged(moved.x)]);
    assert!(moved.x.start() > near.x.start() && moved.y == all.y);
    for _ in 0..4 {
        let (from, to) = (column(&rt, 5, 6, 0.5), column(&rt, 0, 6, 0.3));
        drag(&mut rt, from, to);
    }
    let end = rt.state.chart.plot().viewport();
    close(end.x.end(), all.x.end(), 1e-6);
    close(
        end.x.end() - end.x.start(),
        near.x.end() - near.x.start(),
        1e-6,
    );
    let _ = taken(&mut rt);
    click(&mut rt, "s/toolbar/all");
    assert_eq!(only(&mut rt), StatisticalEvent::ViewportChanged(all.x));
    assert!(!rt.state.chart.show_all(), "nothing to change");
}

fn long_page(s: &H, _: &mut Cx<H>) -> El {
    let chart = chart_of(s).build(s, &s.kit);
    col()
        .w_full()
        .h_full()
        .key("page")
        .scroll(ScrollSpec::default())
        .child(col().w_full().h(300.0).child(chart))
        .child(col().w_full().h(2000.0))
}

/// `STA-064`: without focus the page scrolls; with a modifier key or the focus the chart zooms.
#[test]
fn sta064_the_wheel_zooms_only_a_chart_with_the_focus() {
    let start = || open_as(steps(), plain(), long_page, SIZE);
    let mut rt = start();
    let (place, top) = (column(&rt, 1, 6, 0.9), rect(&rt, "s/plot")[1]);
    let all = rt.state.chart.plot().viewport();
    let mut moved = false;
    for dy in [60.0, -60.0] {
        turn(&mut rt, place, dy, Mods::default());
        moved |= (rect(&rt, "s/plot")[1] - top).abs() > 1.0;
    }
    assert!(moved, "the page scrolls");
    assert!(taken(&mut rt).is_empty());
    assert_eq!(rt.state.chart.plot().viewport(), all);
    let mut rt = start();
    turn(&mut rt, place, 100.0, PRIMARY);
    assert!(matches!(
        only(&mut rt),
        StatisticalEvent::ViewportChanged(_)
    ));
    assert_eq!(rt.state.chart.plot().viewport().y, all.y);
    let mut rt = start();
    press_at(&mut rt, place.0, place.1);
    let _ = taken(&mut rt);
    turn(&mut rt, place, 100.0, Mods::default());
    assert!(matches!(
        only(&mut rt),
        StatisticalEvent::ViewportChanged(_)
    ));
}

/// `STA-065`: the chosen item differs by shape, and its name and the summary say it.
#[test]
fn sta065_the_chosen_item_is_marked() {
    let texts = Messages::default();
    let mut rt = open_as(steps(), one_color(), page, SIZE);
    let before = Shot::of(&mut rt, SIZE);
    let about = description(&rt);
    for part in fixed(&texts.stat_chosen_summary) {
        assert!(!about.contains(&part), "nothing is chosen: {about}");
    }
    rt.state.chart.set_chosen(Some(StatItem::Step(3)));
    settle(&mut rt);
    assert_eq!(rt.state.chart.chosen(), Some(&StatItem::Step(3)));
    assert!(
        before.changed(&Shot::of(&mut rt, SIZE)).is_some(),
        "a mark of its own shape"
    );
    says(&description(&rt), &texts.stat_chosen_summary);
    holds(&description(&rt), &["Cost"]);
    tab_to(&mut rt, "s/plot");
    press(&mut rt, Key::End);
    let _ = said(&mut rt);
    for _ in 0..2 {
        press(&mut rt, Key::Left);
    }
    let words = said(&mut rt);
    holds(&words, &["Cost"]);
    says(&words, &texts.stat_chosen);
    rt.state.chart.set_chosen(None);
    settle(&mut rt);
    assert_eq!(description(&rt), about);
}

/// `STA-066`, J3.3: all bars have a value or none has; the value of a Pareto bar stands in it or above it and
/// not on the line.
#[test]
fn sta066_values_stand_on_all_bars_or_on_none() {
    let all = [80.0, 60.0, 50.0, 40.0, 30.0, 20.0, 9.0, 1.0];
    let titles = ["a", "b", "c", "d", "e", "f", "g", "h"];
    let items: Vec<_> = titles.iter().zip(all).map(|(t, v)| (*t, Some(v))).collect();
    let spec = pareto(&items);
    let mut seen = Vec::new();
    for width in [900.0, 700.0, 560.0, 480.0, 400.0, 320.0, 240.0] {
        let (rt, found) = values(&spec, 8, (width, 400.0));
        assert!(
            [0, 8].contains(&found.len()),
            "{} of 8 at {width}",
            found.len()
        );
        seen.push(found.len());
        if found.is_empty() {
            continue;
        }
        let [left, top, ..] = area(&rt);
        for (value, bar) in found.iter().zip(bars(&rt)) {
            let (upper, lower) = (bar[1] + top, bar[1] + bar[3] + top);
            let inside = value[1] >= upper - 1.0 && value[1] + value[3] <= lower + 1.0;
            let above = value[1] + value[3] <= upper + 1.0;
            assert!(inside || above, "{value:?} at the bar {bar:?}");
        }
        for part in rt.state.chart.plot().scene().primitives() {
            let Primitive::Polyline { points, .. } = part else {
                continue;
            };
            for pair in points.windows(2) {
                for n in 0..=40_u8 {
                    let share = f32::from(n) / 40.0;
                    let x = left + pair[0][0] + (pair[1][0] - pair[0][0]) * share;
                    let y = top + pair[0][1] + (pair[1][1] - pair[0][1]) * share;
                    let dot = [x - 0.5, y - 0.5, 1.0, 1.0];
                    assert!(
                        !found.iter().any(|v| overlaps(*v, dot)),
                        "the line at {x}, {y}"
                    );
                }
            }
        }
    }
    assert_eq!((seen[0], seen[6]), (8, 0), "{seen:?}");
}

/// `STA-066`: the same for the bars of a waterfall.
#[test]
fn sta066_the_steps_of_a_waterfall_have_all_values_or_none() {
    use WaterfallKind::{Change, End, Start};
    let spec = flow(&[
        ("a", Start(100.0)),
        ("b", Change(Some(-1.0))),
        ("c", Change(Some(30.0))),
        ("d", Change(Some(-90.0))),
        ("e", End),
    ]);
    for (width, wanted) in [(800.0, 5), (160.0, 0)] {
        let (_, found) = values(&spec, 5, (width, 400.0));
        assert_eq!(found.len(), wanted, "at {width}");
    }
}

/// `STA-068`: 5 % of the width are free beside the bins; the cells of a heatmap reach every edge.
#[test]
fn sta068_bins_have_room_and_cells_fill_the_plot() {
    let rt = open(histogram(&[0.0, 4.0, 10.0].map(Some), Binning::Count(5)));
    let found = bars(&rt);
    let (plot, last) = (area(&rt), found[found.len() - 1]);
    // 5 % of the bins or of the plot on each side: 1 / 22 or 1 / 20 of the plot.
    let left = f64::from(found[0][0] / plot[2]);
    let right = f64::from(1.0 - (last[0] + last[2]) / plot[2]);
    assert!((0.043..0.053).contains(&left), "{left}");
    assert!((0.043..0.053).contains(&right), "{right}");

    let all = [
        (0, 0, Some(9.0)),
        (1, 0, Some(9.0)),
        (0, 1, Some(9.0)),
        (1, 1, Some(9.0)),
    ];
    let map = cells(names(&["a", "b"]), names(&["c", "d"]), &all);
    let mut rt = open(StatSpec::heatmap("Chart", map));
    let ground = bytes(rt.state.kit.ext::<ChartTokens>().background);
    let (shot, [x, y, width, height]) = (Shot::of(&mut rt, SIZE), area(&rt));
    for (x, y) in [
        (x + 2.5, y + 2.5),
        (x + width - 3.0, y + 2.5),
        (x + 2.5, y + height - 3.0),
        (x + width - 3.0, y + height - 3.0),
    ] {
        assert!(!alike(shot.at(x, y), ground), "the cell reaches {x}, {y}");
    }
}

/// `STA-067`: digits, axis titles, left edge and the line of title and tools as in the other charts.
#[test]
fn sta067_titles_tools_and_numbers_are_as_in_other_charts() {
    use WaterfallKind::{Change, Start};
    let exact = 0.1 + 0.2;
    let spec = flow(&[
        ("a", Start(9_007_199_254_740_991.0)),
        ("b", Change(Some(exact))),
    ])
    .x_title("Step")
    .y_title("Euro");
    let mut rt = open(spec.clone());
    click(&mut rt, "s/toolbar/table");
    holds(
        &shown_in(&rt, "s/table"),
        &["9007199254740991", "0.30000000000000004"],
    );
    let rt = open(spec.clone());
    let word = |rt: &Runtime<H>, text: &str| {
        let all = words(rt).into_iter().find(|w| w.text == text);
        all.unwrap_or_else(|| panic!("{text} is not shown")).rect
    };
    let (title, x, y, plot) = (
        word(&rt, "Chart"),
        word(&rt, "Step"),
        word(&rt, "Euro"),
        area(&rt),
    );
    close(f64::from(title[0]), f64::from(y[0]), 1.0);
    assert!(y[1] + y[3] <= plot[1] + 1.0);
    close(
        f64::from(x[0] + x[2] / 2.0),
        f64::from(plot[0] + plot[2] / 2.0),
        2.0,
    );
    let under = labels(&rt, "x")
        .iter()
        .map(|w| w.rect[1] + w.rect[3])
        .fold(0.0, f32::max);
    let control = Kit::neutral(false).ext::<Design>().spacing().control;
    close(f64::from(x[1] - under), f64::from(control), 1.5);

    let phone = plain().with_touch_controls(true);
    let mut rt = open_as(spec, phone, page, (360.0, 400.0));
    let (title, more) = (word(&rt, "Chart"), rect(&rt, "s/toolbar/more"));
    let table = rect(&rt, "s/toolbar/table");
    assert!(more[1] < title[1] + title[3] && title[1] < more[1] + more[3]);
    assert!(table[1] < title[1] + title[3] && title[1] < table[1] + table[3]);
    assert!(!there(&rt, "s/toolbar/zoom-in"));
    assert_eq!(
        fact(&rt, "s/toolbar/more").name,
        MobileMessages::default().more
    );
    click(&mut rt, "s/toolbar/more");
    assert!(rect(&rt, "s/toolbar/zoom-in")[1] >= more[1] + more[3] - 1.0);
}

/// `STA-070`, J1.1: role, name, and facts as description; of many groups it names at most 12.
#[test]
fn sta070_the_chart_is_named_and_summarized() {
    let rt = open(steps());
    let chart = named(&rt, "Chart");
    assert!(
        !matches!(chart.role, Role::Unknown | Role::GenericContainer),
        "{chart:?}"
    );
    let groups = (0..20)
        .map(|n| group(&format!("g{n}x"), &[Some(1.0)]))
        .collect();
    let about = description(&open(StatSpec::box_plot("Chart", groups)));
    let named = (0..20)
        .filter(|n| about.contains(&format!("G{n}X")))
        .count();
    assert!((1..=12).contains(&named), "{named} in {about}");
}

/// `STA-072`, J4.1: the table of all items takes the place of the plot, with the values that are missing.
#[test]
fn sta072_the_table_takes_the_place_of_the_plot() {
    for (spec, wanted) in [
        (
            steps(),
            vec!["Open", "100", "Gain", "25", "125", "Lost", "Close", "65"],
        ),
        (map(), vec!["Mon", "North", "70", "South", "36"]),
        (
            histogram(
                &[1.0, 2.0, 7.5].map(Some),
                Binning::Edges([1.0, 4.0, 8.0].into()),
            ),
            vec!["1", "4", "8", "2"],
        ),
    ] {
        let mut rt = open(spec);
        click(&mut rt, "s/toolbar/table");
        assert_eq!(only(&mut rt), StatisticalEvent::TableToggled(true));
        assert!(there(&rt, "s/table") && !there(&rt, "s/surface"));
        holds(&shown_in(&rt, "s/table"), &wanted);
        let heads = facts(&rt)
            .into_iter()
            .filter(|f| f.role == Role::ColumnHeader);
        assert!(heads.count() >= 2);
    }
}

/// `STA-072`, `keys.table`: of 1,000 rows only those near the visible part are built; the keys reach all.
#[test]
fn sta072_only_rows_near_the_visible_part_are_built() {
    let items: Vec<_> = (0..1000_u32)
        .map(|n| (format!("item {n}"), Some(f64::from(2000 - n))))
        .collect();
    let items: Vec<_> = items.iter().map(|(t, v)| (t.as_str(), *v)).collect();
    let mut rt = open(pareto(&items));
    tab_to(&mut rt, "s/plot");
    type_text(&mut rt, "t");
    assert!(rt.elements().len() < 1200, "{}", rt.elements().len());
    let first = shown_in(&rt, "s/table");
    assert!(first.contains("item 0") && !first.contains("item 999"));
    press(&mut rt, Key::End);
    holds(&shown_in(&rt, "s/table"), &["item 999"]);
    press(&mut rt, Key::Home);
    assert_eq!(shown_in(&rt, "s/table"), first);
}

/// `STA-073`: German texts leave no English one, and the host formats values.
#[test]
fn sta073_texts_and_formats_come_from_the_host() {
    let (english, german) = (Messages::default(), Messages::german());
    let pairs = [
        (&english.stat_legend_rise, &german.stat_legend_rise),
        (&english.stat_legend_fall, &german.stat_legend_fall),
        (&english.stat_legend_total, &german.stat_legend_total),
        (&english.stat_flow_summary, &german.stat_flow_summary),
        (&english.stat_flow_gaps, &german.stat_flow_gaps),
        (&english.stat_flow_subtotal, &german.stat_flow_subtotal),
        (&english.stat_subtotal, &german.stat_subtotal),
        (&english.stat_change, &german.stat_change),
        (&english.stat_total_after, &german.stat_total_after),
        (&english.stat_no_value, &german.stat_no_value),
        (&english.stat_heat_summary, &german.stat_heat_summary),
        (&english.stat_heat_sequential, &german.stat_heat_sequential),
        (
            &english.stat_histogram_summary,
            &german.stat_histogram_summary,
        ),
        (&english.stat_rule_count, &german.stat_rule_count),
        (&english.stat_largest_bin, &german.stat_largest_bin),
        (&english.chart_zoom_in, &german.chart_zoom_in),
        (&english.chart_table, &german.chart_table),
    ];
    let bins = histogram(&[Some(1.0), None, Some(9.0)], Binning::Count(3));
    for spec in [steps(), map(), bins] {
        let mut rt = open_as(spec, plain().with_ext(german.clone()), page, SIZE);
        translated(&all_texts(&mut rt), &pairs);
        tab_to(&mut rt, "s/plot");
        for _ in 0..3 {
            press(&mut rt, Key::Right);
            translated(&all_texts(&mut rt), &pairs);
        }
        type_text(&mut rt, "t");
        translated(&all_texts(&mut rt), &pairs);
    }
    let mut rt = open_as(steps(), plain(), eights, SIZE);
    holds(&description(&rt), &["888888"]);
    click(&mut rt, "s/toolbar/table");
    holds(&shown_in(&rt, "s/table"), &["888888"]);
}

/// `STA-080`: moving, zooming and the table do not build the data again. That the statistics are not computed
/// again cannot be seen in full: one place shows only that no new figures were made.
#[test]
fn sta080_statistics_are_computed_for_new_data_only() {
    let mut rt = open(steps());
    let figures = std::ptr::from_ref(rt.state.chart.figures());
    let data = rt.state.chart.plot().stats().data;
    let (x, y) = column(&rt, 1, 6, 0.9);
    point_at(&mut rt, x, y);
    tab_to(&mut rt, "s/plot");
    press(&mut rt, Key::Right);
    type_text(&mut rt, "+0tt");
    assert!(std::ptr::eq(figures, rt.state.chart.figures()));
    assert_eq!(rt.state.chart.plot().stats().data, data);
}

/// `CHT-008`, `STA-067`: the sheet of a waterfall has the plain values also with German texts.
#[test]
fn cht008_the_sheet_of_steps_has_the_plain_values() {
    use WaterfallKind::{Change, Start};
    let spec = flow(&[("a", Start(1_234_567.5)), ("b", Change(Some(-2_345_678.5)))]);
    let state = StatisticalState::new("s", spec).unwrap();
    let sheet = state.sheet(&Messages::german());
    let words: Vec<String> = sheet.rows.iter().flatten().map(SheetCell::words).collect();
    for wanted in ["1234567.5", "-2345678.5"] {
        assert!(words.iter().any(|w| w == wanted), "{wanted} in {words:?}");
    }
}

/// `PLE-048`, `interfaces.stroke.outline`, `STA-021`: a whisker is 1.5 points wide.
#[test]
fn ple048_a_whisker_has_the_width_of_an_outline() {
    // Of 0, 4, 4, 6, 8, 8, 14 the box is 4 to 8 and the upper whisker 8 to 14.
    let values = [0.0, 4.0, 4.0, 6.0, 8.0, 8.0, 14.0].map(Some);
    let spec = StatSpec::box_plot("Chart", vec![group("a", &values)]);
    let mut rt = open_as(spec, one_color(), without_values, SIZE);
    let (place, view) = (area(&rt), rt.state.chart.plot().viewport());
    let shot = Shot::of(&mut rt, SIZE);
    let middle = place[0] + place[2] / 2.0;
    let mut widths: Vec<f32> = (0..7_u8)
        .map(|n| {
            let at = 9.5 + f64::from(n) / 2.0;
            let (_, y) = place_in(place, view, view.x.start(), at);
            // 20 points around the middle. What differs from the ground, as parts of the strongest pixel.
            let ground = shot.at(middle - 10.0, y)[1];
            let ink: Vec<f32> = (0..40_u8)
                .map(|n| shot.at(middle - 10.0 + f32::from(n) / 2.0 + 0.1, y)[1])
                .map(|pixel| f32::from(pixel.abs_diff(ground)))
                .collect();
            let most = ink.iter().copied().fold(1.0, f32::max);
            ink.iter().sum::<f32>() / most / 2.0
        })
        .collect();
    // A grid line may cross one of the seven places.
    widths.sort_by(f32::total_cmp);
    close(f64::from(widths[3]), 1.5, 0.15);
}

/// `STA-081`, J4.2: no data, no size and no key make a chart panic.
#[test]
fn sta081_nothing_makes_a_chart_panic() {
    use WaterfallKind::{Change, Start};
    let huge = f64::MAX / 4.0;
    let specs = [
        histogram(&[], Binning::Count(5)),
        histogram(&[Some(-huge), Some(huge)], Binning::Count(7)),
        histogram(
            &[None, Some(f64::NAN)],
            Binning::Width {
                width: 1.0,
                origin: 0.0,
            },
        ),
        StatSpec::box_plot("Chart", vec![]),
        StatSpec::box_plot("Chart", vec![group("a", &[Some(-huge), Some(huge)])]),
        StatSpec::heatmap("Chart", cells(names(&[]), names(&[]), &[])),
        StatSpec::heatmap(
            "Chart",
            cells(names(&["a"]), names(&["b"]), &[(0, 0, Some(huge))]),
        ),
        flow(&[]),
        flow(&[("a", Start(-huge)), ("b", Change(Some(huge)))]),
        pareto(&[]),
        pareto(&[("a", Some(0.0)), ("b", None)]),
    ];
    for spec in specs {
        let Ok(state) = StatisticalState::new("s", spec) else {
            continue;
        };
        let mut rt = open_with(Host::with_kit(state, plain()), page, (300.0, 200.0));
        press_at(&mut rt, 150.0, 100.0);
        for key in [
            Key::Right,
            Key::Down,
            Key::End,
            Key::PageUp,
            Key::Enter,
            Key::Escape,
        ] {
            press(&mut rt, key);
        }
        type_text(&mut rt, "+-0t");
        rt.state.chart.set_chosen(Some(StatItem::Bin(99)));
        for data in [
            Loadable::Loading,
            Loadable::Empty,
            Loadable::Failed("no".to_owned()),
        ] {
            rt.state.data = data;
            settle(&mut rt);
        }
        assert!(!shown(&rt).is_empty());
    }
    let _ = open_as(steps(), plain(), page, (1.0, 1.0));
}

/// `stories.ids` (`RKA-064`): the contract freezes this identity.
#[test]
fn sta070_the_story_has_its_identity() {
    assert!(
        stories()
            .iter()
            .any(|s| s.id == "charts.statistical.waterfall")
    );
}

/// `STA-071`, J4.1: the item is announced for every kind: a bin, a group, a cell and a category.
#[test]
fn sta071_the_current_item_is_announced() {
    let bins = histogram(
        &[1.0, 2.0, 7.5].map(Some),
        Binning::Edges([1.0, 4.0, 8.0].into()),
    );
    let boxes = vec![group("a", &[1.0, 2.0, 3.0, 4.0, 5.0].map(Some))];
    for (spec, wanted) in [
        (bins, vec!["1", "4", "2"]),
        (StatSpec::box_plot("Chart", boxes), vec!["A", "3", "2", "4"]),
        (map(), vec!["Mon", "North", "0"]),
        (pareto(&[("Few", Some(5.0))]), vec!["Few", "5", "100"]),
    ] {
        let mut rt = open(spec);
        tab_to(&mut rt, "s/plot");
        let _ = said(&mut rt);
        press(&mut rt, Key::Home);
        holds(&said(&mut rt), &wanted);
    }
}
