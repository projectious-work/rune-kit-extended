//! `core-charts@v2`: what a chart shows, and how pointer, keyboard and screen reader use it (J1 to J6).

use rune_kit_extended::model::base::Loadable;
use rune_kit_extended::model::chart::{AxisKind, ChartSpec, Mark, Reference};
use rune_kit_extended::model::export::SheetCell;
use rune_kit_extended::model::plot::{Along, PlotInput, Sample};
use rune_kit_extended::model::time::Zone;
use rune_kit_extended::rune::a11y::Role;
use rune_kit_extended::rune::{Cx, El, Env, Key, Mods, Runtime, ScrollSpec, col, text};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{ChartEvent, ChartState, Sparkline, SparklineData};
use rune_kit_extended::view::messages::{ChartMessages, Locale, Messages, MobileMessages};
use rune_kit_extended::view::stories::stories;
use rune_kit_extended::view::tokens::{ChartTokens, Design};

use crate::common::{
    ChartHost, DAY, Host, Shot, Word, alike, all_texts, area, at, bytes, chart_of, close, contrast,
    drag, fact, facts, fixed, gap, holds, id, inside, labels, named, only, open_chart, open_kit,
    open_with, overlaps, place_in, point_at, press_at, said, sales, series, shown, shown_in, taken,
    there, translated, turn, win, words,
};
use crate::support::{click, focused, press, press_with, rect, settle, tab_to, type_text};

const SIZE: (f32, f32) = (640.0, 400.0);
/// 2026-05-05T00:00:00Z.
const MAY: f64 = 20_578.0 * DAY;
const SHIFT: Mods = Mods {
    shift: true,
    cmd: false,
    alt: false,
    ctrl: false,
    logo: false,
};

fn plain() -> Kit {
    Kit::neutral(false).with_ext(Locale::default().group(None))
}

fn messages() -> Messages {
    Messages::default()
}

fn linear() -> ChartSpec {
    sales(AxisKind::Linear, AxisKind::Linear)
}

/// Two lines; the first misses its value at 2.
fn two_lines() -> ChartSpec {
    let a = [
        at(1.0, 11.0),
        gap(2.0),
        at(3.0, 33.0),
        at(4.0, 44.0),
        at(5.0, 15.0),
    ];
    let b = [at(1.0, 21.0), at(3.0, 23.0), at(5.0, 25.0)];
    linear()
        .series(series("a", Mark::Line, &a))
        .series(series("b", Mark::Line, &b))
}

fn mark(name: &str, along: Along, from: f64, to: f64) -> Reference {
    let mut mark = Reference::new(id("r"), name, along, from);
    mark.to = to;
    mark
}

fn spot(rt: &Runtime<ChartHost>, x: f64, y: f64) -> (f32, f32) {
    place_in(area(rt), rt.state.chart.plot().viewport(), x, y)
}

fn word(rt: &Runtime<ChartHost>, text: &str) -> Option<Word> {
    words(rt).into_iter().find(|w| w.text == text)
}

/// `CHT-008`: numbers with all digits that identify them, and the milliseconds of a time.
#[test]
fn cht008_texts_have_the_digits_that_identify_a_value() {
    let data = [
        at(MAY + 123.0, 9_007_199_254_740_991.0),
        at(MAY + DAY, 0.1 + 0.2),
        at(MAY + 2.0 * DAY, 0.000_001_5),
    ];
    let spec = sales(AxisKind::Time, AxisKind::Linear).series(series("a", Mark::Line, &data));
    let mut rt = open_kit(spec, plain(), SIZE);
    rt.state.chart.set_table(true);
    settle(&mut rt);
    let all = shown(&rt);
    holds(
        &all,
        &[
            "9007199254740991",
            "0.30000000000000004",
            "0.0000015",
            "123",
        ],
    );
}

/// `CHT-008`: the separators of the `Kit`; 1,234,567.5 in German.
#[test]
fn cht008_shown_numbers_have_the_separators_of_the_kit() {
    let data = [at(1.0, 1_234_567.5), at(2.0, 2_000_000.0)];
    let spec = linear().series(series("a", Mark::Line, &data));
    let kit = Kit::neutral(false).with_ext(Locale::german());
    let mut rt = open_kit(spec, kit, SIZE);
    let (x, y) = spot(&rt, 1.0, 1_234_567.5);
    point_at(&mut rt, x + 1.0, y);
    holds(&shown_in(&rt, "c/tooltip"), &["1.234.567,5"]);
}

/// `CHT-008`, `PLE-008`: sheets have the plain values also with German texts: no groups, a point, a hyphen,
/// and an exponent only below 10^-6 or above 2^53.
#[test]
fn cht008_sheets_have_the_plain_values() {
    let within = [
        1_234_567.5,
        -1_234_567.5,
        0.000_001,
        9_007_199_254_740_992.0,
    ];
    let beyond = [0.000_000_15, 1.5e300];
    let data: Vec<_> = (0_u8..)
        .zip(within.iter().chain(&beyond))
        .map(|(n, y)| at(f64::from(n), *y))
        .collect();
    let chart = ChartState::new("c", linear().series(series("a", Mark::Line, &data))).unwrap();
    let sheet = chart.sheet(&Zone::utc(), &Messages::german());
    let words: Vec<String> = sheet.rows.iter().flatten().map(SheetCell::words).collect();
    for wanted in ["1234567.5", "-1234567.5", "0.000001", "9007199254740992"] {
        assert!(words.iter().any(|w| w == wanted), "{wanted} in {words:?}");
    }
    // With an exponent or without, the text stands for the value that the host gave.
    for value in beyond {
        let found = words.iter().any(|w| w.parse::<f64>() == Ok(value));
        assert!(found, "{value} in {words:?}");
    }
}

/// `CHT-013`, `CHT-043`, `CHT-031`, J4.1: of 100,000 rows only those near the visible part are built, and
/// End and Home go to the last and the first.
#[test]
fn cht013_the_table_builds_only_the_rows_near_the_visible_part() {
    let data: Vec<Sample> = (0..100_000_u32)
        .map(|n| at(f64::from(n), f64::from(n % 7)))
        .collect();
    let spec = linear().series(series("a", Mark::Line, &data));
    let mut rt = open_kit(spec, plain(), SIZE);
    tab_to(&mut rt, "c/plot");
    type_text(&mut rt, "t");
    assert!(there(&rt, "c/table"));
    assert!(rt.elements().len() < 1500, "{}", rt.elements().len());
    let first = shown_in(&rt, "c/table");
    assert!(!first.contains("[99999]"), "{first}");
    press(&mut rt, Key::End);
    holds(&shown_in(&rt, "c/table"), &["[99999]"]);
    assert!(rt.elements().len() < 1500, "{}", rt.elements().len());
    press(&mut rt, Key::Home);
    assert_eq!(shown_in(&rt, "c/table"), first);
    type_text(&mut rt, "t");
    assert!(there(&rt, "c/plot") && !there(&rt, "c/table"));
}

/// The pieces of one color in the middle of the sign of a legend entry, in pixels.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn pieces(rt: &mut Runtime<ChartHost>, series: &str, color: [u8; 3]) -> Vec<usize> {
    let entry = rect(rt, &format!("c/legend/{series}"));
    let name = series.to_uppercase();
    let title = words(rt)
        .into_iter()
        .find(|w| w.text == name && inside(w.rect, entry));
    let end = title.expect("the title in the legend").rect[0];
    let shot = Shot::of(rt, SIZE);
    let rows = (entry[1] * 2.0) as usize..((entry[1] + entry[3]) * 2.0) as usize;
    let columns = (entry[0] * 2.0) as usize..(end * 2.0) as usize;
    let of_row = |row: usize| {
        let mut runs = Vec::new();
        let mut run = 0;
        for column in columns.clone() {
            if alike(shot.pixel(column, row), color) {
                run += 1;
            } else if run > 0 {
                runs.push(run);
                run = 0;
            }
        }
        if run > 0 {
            runs.push(run);
        }
        runs
    };
    rows.map(of_row)
        .max_by_key(|runs| runs.iter().sum::<usize>())
        .unwrap_or_default()
}

/// `CHT-020`, J1.1: the legend shows the dashes, the mark and the color of its series.
#[test]
fn cht020_the_legend_shows_the_look_of_the_series() {
    let data = [at(0.0, 1.0), at(1.0, 2.0)];
    let spec = linear()
        .series(series("a", Mark::Line, &data))
        .series(series("b", Mark::Line, &data))
        .series(series("c", Mark::Line, &data))
        .series(series("d", Mark::Points, &data));
    let mut rt = open_chart(spec, SIZE);
    let colors = Kit::neutral(false).ext::<ChartTokens>().series.map(bytes);
    let solid = pieces(&mut rt, "a", colors[0]);
    let dashed = pieces(&mut rt, "b", colors[1]);
    let dotted = pieces(&mut rt, "c", colors[2]);
    let point = pieces(&mut rt, "d", colors[3]);
    assert_eq!(solid.len(), 1, "{solid:?}");
    assert!(
        dashed.len() >= 2 && dotted.len() >= 2,
        "{dashed:?} {dotted:?}"
    );
    assert!(
        dashed.iter().max() > dotted.iter().max(),
        "{dashed:?} {dotted:?}"
    );
    assert!(!point.is_empty() && point != solid, "{point:?}");
}

/// `CHT-020`, `bar_looks`: the first series is full, the second pale with an outline, the third has stripes.
#[test]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn cht020_bars_differ_by_their_fill() {
    let one = AxisKind::Categories(vec!["Red".to_owned()].into());
    let mut spec = sales(one, AxisKind::Linear);
    for name in ["a", "b", "c", "d"] {
        spec = spec.series(series(name, Mark::Bars, &[at(0.0, 10.0)]));
    }
    let mut rt = open_chart(spec, SIZE);
    let tokens = Kit::neutral(false).ext::<ChartTokens>().into_owned();
    let shot = Shot::of(&mut rt, SIZE);
    // Each of the four bars is 0.2 of the category wide, from 0.1 on.
    let bar = |n: u8, part: f64| spot(&rt, 0.1 + 0.2 * (f64::from(n) + part), 3.3);
    let ground = {
        let (x, y) = bar(0, -0.25);
        shot.at(x, y)
    };
    let row = |n: u8| -> Vec<[u8; 3]> {
        let ((from, y), (to, _)) = (bar(n, 0.1), bar(n, 0.9));
        let columns = (from * 2.0) as usize..(to * 2.0) as usize;
        columns.map(|c| shot.pixel(c, (y * 2.0) as usize)).collect()
    };
    let full = |n: usize| bytes(tokens.series[n]);
    let pale = |n: usize| -> [u8; 3] {
        let mix = |at: usize| {
            let (a, b) = (f32::from(full(n)[at]), f32::from(ground[at]));
            (b + (a - b) * tokens.area_share).round() as u8
        };
        [mix(0), mix(1), mix(2)]
    };
    let share = |row: &[[u8; 3]], color: [u8; 3]| {
        let hits = row.iter().filter(|p| alike(**p, color)).count();
        f64::from(u32::try_from(hits).unwrap()) / f64::from(u32::try_from(row.len()).unwrap())
    };
    assert!(share(&row(0), full(0)) > 0.95);
    assert!(share(&row(1), pale(1)) > 0.95, "{:?} {:?}", row(1), pale(1));
    let edge = bar(1, 0.0);
    assert!(shot.near([edge.0, edge.1], 2.0, full(1)), "an outline");
    // Stripes 6 points apart: along a level line 6 to 8.5 points, by how steep they are.
    let third = row(2);
    assert!(share(&third, pale(2)) > 0.4, "{third:?}");
    let begins = third
        .windows(2)
        .filter(|p| alike(p[0], pale(2)) && !alike(p[1], pale(2)));
    let count = f64::from(u32::try_from(begins.count()).unwrap());
    let width = f64::from(u32::try_from(third.len()).unwrap()) / 2.0;
    assert!(
        count >= width / 8.5 - 2.0 && count <= width / 6.0 + 2.0,
        "{count} stripes in {width}"
    );
    assert!(share(&row(3), full(3)) > 0.95, "the looks start again");
}

/// Where the label of a reference mark stands: what differs from the picture with an empty label.
fn label_of(
    base: &dyn Fn() -> ChartSpec,
    along: Along,
    from: f64,
    to: f64,
) -> (Runtime<ChartHost>, Option<[f32; 4]>) {
    let mut bare = open_chart(base().reference(mark("", along, from, to)), SIZE);
    let mut rt = open_chart(base().reference(mark("Target", along, from, to)), SIZE);
    let found = Shot::of(&mut bare, SIZE).changed(&Shot::of(&mut rt, SIZE));
    if let Some((_, share)) = found {
        assert!(share < 0.7, "letters without a box: {share}");
    }
    (rt, found.map(|(rect, _)| rect))
}

/// Checks that no line between two of these samples goes through the rectangle.
#[track_caller]
fn clear_of_line(rt: &Runtime<ChartHost>, label: [f32; 4], data: &[Sample]) {
    for pair in data.windows(2) {
        let ends = [pair[0], pair[1]].map(|s| spot(rt, s.x, s.y.unwrap()));
        for n in 0..=50_u8 {
            let part = f32::from(n) / 50.0;
            let x = ends[0].0 + (ends[1].0 - ends[0].0) * part;
            let y = ends[0].1 + (ends[1].1 - ends[0].1) * part;
            assert!(
                !overlaps(label, [x - 0.5, y - 0.5, 1.0, 1.0]),
                "{label:?} at {x}, {y}"
            );
        }
    }
}

/// `CHT-021`, `reference_label.places`, J1.1: above the line, inside the band, right of an upright line.
#[test]
fn cht021_the_label_stands_beside_its_mark() {
    let data = [at(0.0, 0.0), at(10.0, 1.0)];
    let base = || linear().series(series("a", Mark::Line, &data));
    let (rt, label) = label_of(&base, Along::Y, 6.0, 6.0);
    let (label, line) = (label.expect("a label"), spot(&rt, 10.0, 6.0));
    assert!(
        label[1] + label[3] <= line.1 + 1.0 && label[1] > line.1 - 30.0,
        "{label:?}"
    );
    // The first place is at the right end of the mark.
    let plot = area(&rt);
    assert!(
        label[0] + label[2] > plot[0] + plot[2] - 30.0,
        "{label:?} in {plot:?}"
    );

    let (rt, label) = label_of(&base, Along::Y, 4.0, 9.0);
    let (label, top, low) = (label.unwrap(), spot(&rt, 0.0, 9.0).1, spot(&rt, 0.0, 4.0).1);
    assert!(
        label[1] >= top - 1.0 && label[1] + label[3] <= low + 1.0,
        "{label:?}"
    );
    assert!(label[1] < top + 30.0, "{label:?} at the top, {top}");

    let (rt, label) = label_of(&base, Along::X, 3.0, 3.0);
    let (label, left) = (label.unwrap(), spot(&rt, 3.0, 0.0).0);
    assert!(
        label[0] >= left - 1.0 && label[0] < left + 30.0,
        "{label:?} at {left}"
    );
}

/// `CHT-021`, the quality of correctness: a label covers no line, bar or point, and is left out before it
/// would. The summary names the mark all the same.
#[test]
fn cht021_a_label_covers_no_data() {
    // The line fills the right end of the mark, above it and below it.
    let data: Vec<Sample> = (0..=60_u8)
        .map(|n| {
            let side = if n % 2 == 0 { 3.0 } else { 7.0 };
            let y = if n < 30 { 0.0 } else { side };
            at(f64::from(n), y)
        })
        .collect();
    let base = || linear().series(series("a", Mark::Line, &data));
    let (rt, label) = label_of(&base, Along::Y, 5.0, 5.0);
    clear_of_line(&rt, label.expect("there is room at the left"), &data);

    let points = || linear().series(series("a", Mark::Points, &data));
    let (rt, label) = label_of(&points, Along::Y, 7.0, 7.0);
    let label = label.expect("there is room at the left");
    for sample in &data {
        let (x, y) = spot(&rt, sample.x, sample.y.unwrap());
        assert!(!overlaps(label, [x - 3.0, y - 3.0, 6.0, 6.0]), "{label:?}");
    }

    // A line that goes up and down every 3 points leaves no place.
    let full: Vec<Sample> = (0..=200_u8)
        .map(|n| at(f64::from(n), f64::from(n % 2) * 10.0))
        .collect();
    let base = || linear().series(series("a", Mark::Line, &full));
    let (rt, label) = label_of(&base, Along::Y, 5.0, 5.0);
    assert_eq!(label, None);
    holds(&named(&rt, "Sales").description, &["Target", "5"]);
}

/// `CHT-021`, `reference_label.summary`: lines and ranges stand in the summary with their values.
#[test]
fn cht021_the_summary_names_the_marks() {
    let spec = linear()
        .series(series("a", Mark::Line, &[at(0.0, 0.0), at(10.0, 1.0)]))
        .reference(mark("Target", Along::Y, 6.25, 6.25));
    let rt = open_chart(spec.clone(), SIZE);
    let texts = ChartMessages::default();
    let wanted = texts.reference.replace("{label}", "Target");
    let wanted = wanted.replace("{value}", "6.25");
    holds(&named(&rt, "Sales").description, &[&wanted]);
    let mut range = mark("Goal", Along::Y, 2.5, 3.5);
    range.id = id("range");
    let rt = open_chart(spec.reference(range), SIZE);
    let wanted = texts.reference_range.replace("{label}", "Goal");
    let wanted = wanted.replace("{from}", "2.5").replace("{to}", "3.5");
    holds(&named(&rt, "Sales").description, &[&wanted, "Target"]);
}

fn with_line_below(s: &ChartHost, _: &mut Cx<ChartHost>) -> El {
    let chart = chart_of(s).build(s, &s.kit);
    col()
        .w_full()
        .h_full()
        .child(col().w_full().key("box").child(chart))
        .child(text("after").key("after"))
}

/// `CHT-022`, J5.2: loading, empty and failed stand in the place of the chart, which keeps its size.
#[test]
fn cht022_states_take_the_place_of_the_chart() {
    let host = Host::new(ChartState::new("c", two_lines()).unwrap());
    let mut rt = open_with(host, with_line_below, SIZE);
    let (size, after) = (rect(&rt, "box"), rect(&rt, "after"));
    let texts = messages();
    let states = [
        (Loadable::Loading, texts.loading.clone()),
        (Loadable::Empty, texts.empty.clone()),
        (
            Loadable::Failed("No line to the host".to_owned()),
            texts.failed.clone(),
        ),
    ];
    for (state, wanted) in states {
        rt.state.data = state;
        settle(&mut rt);
        assert!(!there(&rt, "c/plot"), "no plot while: {wanted}");
        let all = facts(&rt);
        let found = |text: &str| {
            let known =
                |f: &crate::common::Fact| f.name.contains(text) || f.description.contains(text);
            shown(&rt).contains(text) || all.iter().any(known)
        };
        assert!(
            fixed(&wanted).iter().all(|part| found(part)),
            "{wanted} in {} {all:#?}",
            shown(&rt)
        );
        assert_eq!((rect(&rt, "box"), rect(&rt, "after")), (size, after));
    }
    rt.state.data = Loadable::Ready(());
    settle(&mut rt);
    assert!(there(&rt, "c/plot"));
}

/// `CHT-023`, `axis_titles`, J1.5: y level above its axis, x centred under the plot, both near their labels.
#[test]
fn cht023_the_titles_stand_at_the_axes() {
    let rt = open_chart(two_lines(), SIZE);
    let (plot, x, y) = (
        area(&rt),
        word(&rt, "Day").unwrap(),
        word(&rt, "Euro").unwrap(),
    );
    assert!(
        y.rect[1] + y.rect[3] <= plot[1] + 1.0,
        "{y:?} above {plot:?}"
    );
    assert!(y.rect[2] > y.rect[3], "level: {y:?}");
    close(f64::from(y.rect[0]), 0.0, 16.0);
    let middle = |r: [f32; 4]| f64::from(r[0] + r[2] / 2.0);
    close(middle(x.rect), middle(plot), 2.0);
    let low = |w: &Word| w.rect[1] + w.rect[3];
    let under = labels(&rt, "x").iter().map(low).fold(0.0, f32::max);
    let gap = x.rect[1] - under;
    let control = Kit::neutral(false).ext::<Design>().spacing().control;
    close(f64::from(gap), f64::from(control), 1.5);
    let to_axis = labels(&rt, "x")[0].rect[1] - (plot[1] + plot[3]);
    assert!(
        gap < to_axis,
        "{gap} to the labels, {to_axis} from them to the axis"
    );
    let title = word(&rt, "Sales").unwrap();
    assert!(title.rect[1] + title.rect[3] <= y.rect[1] + 1.0);
}

fn without_title(s: &ChartHost, _: &mut Cx<ChartHost>) -> El {
    let chart = chart_of(s).title(false).legend(false).toolbar(false);
    let chart = chart.tooltip(false).build(s, &s.kit);
    col().w_full().h_full().child(chart)
}

/// `CHT-023`, `chart.defaults`: the host turns the title, the legend, the toolbar and the tooltip off; one
/// series has no legend.
#[test]
fn cht023_the_host_turns_parts_off() {
    let host = Host::new(ChartState::new("c", two_lines()).unwrap());
    let mut rt = open_with(host, without_title, SIZE);
    assert!(word(&rt, "Sales").is_none());
    assert!(!there(&rt, "c/legend/a") && !there(&rt, "c/toolbar/table"));
    let (x, y) = spot(&rt, 3.0, 33.0);
    point_at(&mut rt, x, y);
    assert!(!there(&rt, "c/tooltip"));
    assert_eq!(named(&rt, "Sales").name, "Sales");
    let one = linear().series(series("a", Mark::Line, &[at(0.0, 1.0)]));
    let rt = open_chart(one, SIZE);
    assert!(!there(&rt, "c/legend/a") && there(&rt, "c/toolbar/table"));
}

/// `CHT-024`, `small`, J5.2: the parts go in their order, each below its size in height or width.
#[test]
fn cht024_a_small_chart_leaves_parts_out() {
    let parts = |size: (f32, f32)| {
        let rt = open_chart(two_lines(), size);
        let toolbar = there(&rt, "c/toolbar/table");
        [
            word(&rt, "Day").is_some() && word(&rt, "Euro").is_some(),
            there(&rt, "c/legend/a"),
            toolbar,
            word(&rt, "Sales").is_some(),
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
    let rt = open_chart(two_lines(), (100.0, 80.0));
    assert_eq!(parts((100.0, 80.0)), [false; 4]);
    let plot = area(&rt);
    assert!(plot[2] >= 40.0 && plot[3] >= 40.0, "{plot:?}");
}

fn phone() -> Kit {
    plain().with_touch_controls(true)
}

/// `CHT-025`, `toolbar.kept`, the quality of interaction, J1.4: one line at 360 points, the others behind a
/// button, all targets of 44 points.
#[test]
fn cht025_title_and_tools_share_one_line_on_a_phone() {
    let mut rt = open_kit(two_lines(), phone(), (360.0, 400.0));
    let hidden = ["zoom-in", "zoom-out", "all", "select"].map(|k| format!("c/toolbar/{k}"));
    let title = word(&rt, "Sales").unwrap().rect;
    let (table, more) = (rect(&rt, "c/toolbar/table"), rect(&rt, "c/toolbar/more"));
    let top = title[1].min(table[1]).min(more[1]);
    let low = [title, table, more]
        .iter()
        .map(|r| r[1] + r[3])
        .fold(0.0, f32::max);
    assert!(low - top <= 50.0, "{title:?} {table:?} {more:?}");
    let level = |r: [f32; 4]| r[1] < title[1] + title[3] && title[1] < r[1] + r[3];
    assert!(level(table) && level(more));
    assert!(hidden.iter().all(|key| !there(&rt, key)));
    assert_eq!(
        fact(&rt, "c/toolbar/more").name,
        MobileMessages::default().more
    );
    let open = |rt: &Runtime<ChartHost>| {
        let tree = rt.accessibility_tree();
        let node = tree.nodes.iter().map(|(_, n)| n);
        let mut node = node.filter(|n| n.author_id() == Some("c/toolbar/more"));
        let node = node.next().unwrap();
        node.is_expanded().or(node
            .toggled()
            .map(|t| t == rune_kit_extended::rune::a11y::Toggled::True))
    };
    assert_eq!(open(&rt), Some(false));
    let plot = area(&rt);
    click(&mut rt, "c/toolbar/more");
    assert_eq!(open(&rt), Some(true));
    for key in &hidden {
        let found = rect(&rt, key);
        assert!(
            found[1] >= low - 1.0 && found[1] < area(&rt)[1],
            "{key} below: {found:?}"
        );
    }
    for info in rt.elements() {
        let key = info.key.clone().unwrap_or_default();
        let known = ["zoom-in", "zoom-out", "all", "select", "table", "more"];
        let button = known.iter().any(|k| key == format!("c/toolbar/{k}"));
        if button || key == "c/legend/a" || key == "c/legend/b" {
            let [_, _, width, height] = info.target;
            assert!(
                width >= 43.9 && height >= 43.9,
                "{key}: {width} by {height}"
            );
        }
    }
    click(&mut rt, "c/toolbar/more");
    assert!(hidden.iter().all(|key| !there(&rt, key)));
    assert_eq!(area(&rt), plot);
}

/// `CHT-025`: with room all tools stand in the line of the title; a title that is too long wraps.
#[test]
fn cht025_a_long_title_wraps() {
    let rt = open_chart(two_lines(), SIZE);
    let title = word(&rt, "Sales").unwrap().rect;
    for key in ["zoom-in", "zoom-out", "all", "select", "table"] {
        let found = rect(&rt, &format!("c/toolbar/{key}"));
        assert!(
            found[1] < title[1] + title[3] && title[1] < found[1] + found[3],
            "{key}"
        );
    }
    assert!(!there(&rt, "c/toolbar/more"));
    let long =
        "Sales of all departments in all countries of the northern half of the world since 1998";
    let axes = two_lines();
    let mut spec = ChartSpec::new(long, axes.x().clone(), axes.y().clone());
    for one in axes.all_series() {
        spec = spec.series(one.clone());
    }
    let rt = open_kit(spec, phone(), (360.0, 400.0));
    let found = word(&rt, long).expect("the whole title").rect;
    assert!(found[3] > 1.8 * title[3], "{found:?} has two lines or more");
    assert!(inside(found, [0.0, 0.0, 360.0, 400.0]));
    assert!(!overlaps(found, rect(&rt, "c/toolbar/table")));
}

/// The largest share of a row of the title in the legend that is not ground.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn struck(rt: &mut Runtime<ChartHost>, name: &str) -> bool {
    let [x, y, width, height] = word(rt, name).unwrap().rect;
    let shot = Shot::of(rt, SIZE);
    let ground = shot.at(x - 1.0, y);
    let columns = (x * 2.0) as usize + 2..((x + width) * 2.0) as usize - 2;
    let rows = ((y + height * 0.25) * 2.0) as usize..((y + height * 0.8) * 2.0) as usize;
    let crossed = |row: usize| columns.clone().all(|c| !alike(shot.pixel(c, row), ground));
    let mut rows = rows;
    rows.any(crossed)
}

/// `CHT-026`, `CHT-042`, J1.4: an entry has no ground; that of a hidden series is paler and struck through.
#[test]
fn cht026_the_entry_of_a_hidden_series_is_pale_and_struck_through() {
    let base = linear()
        .series(series("north", Mark::Line, &[at(0.0, 1.0), at(1.0, 2.0)]))
        .series(series("south", Mark::Line, &[at(0.0, 2.0), at(1.0, 1.0)]));
    let mut rt = open_chart(base, SIZE);
    let ground = Shot::of(&mut rt, SIZE).at(1.0, 1.0);
    let entry = rect(&rt, "c/legend/north");
    let shot = Shot::of(&mut rt, SIZE);
    for (x, y) in [
        (entry[0] + 1.5, entry[1] + 1.5),
        (entry[0] + entry[2] - 1.5, entry[1] + entry[3] - 1.5),
    ] {
        assert!(alike(shot.at(x, y), ground), "a ground of its own");
    }
    assert!(!struck(&mut rt, "NORTH"));
    let seen = |rt: &Runtime<ChartHost>| {
        let all = rt.elements();
        let found = all.into_iter().find(|e| e.text.as_deref() == Some("NORTH"));
        let found = found.unwrap();
        let back = Kit::neutral(false).ext::<ChartTokens>().background;
        let ink = found.text_color.unwrap();
        (contrast(ink, back), found.opacity)
    };
    let before = seen(&rt);
    click(&mut rt, "c/legend/north");
    rt.pointer_move(1.0, 399.0);
    settle(&mut rt);
    let after = seen(&rt);
    assert!(
        after.0 < before.0 || after.1 < before.1,
        "{after:?} paler than {before:?}"
    );
    assert!(struck(&mut rt, "NORTH") && !struck(&mut rt, "SOUTH"));
    assert_eq!(fact(&rt, "c/legend/north").toggled, Some(false));
    assert_eq!(fact(&rt, "c/legend/south").toggled, Some(true));
}

/// `CHT-028`, J1.5: the first ink of title, legend and y title begins at one left edge.
#[test]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn cht028_title_legend_and_y_title_begin_at_one_edge() {
    let mut rt = open_chart(two_lines(), SIZE);
    let shot = Shot::of(&mut rt, SIZE);
    let ground = shot.at(1.0, 1.0);
    let first = |[_, y, _, height]: [f32; 4]| -> f64 {
        let rows = (y * 2.0) as usize..((y + height) * 2.0) as usize;
        let inked = |c: &usize| rows.clone().any(|r| !alike(shot.pixel(*c, r), ground));
        let column = (0..shot.width).find(inked).unwrap();
        f64::from(u32::try_from(column).unwrap()) / 2.0
    };
    let title = first(word(&rt, "Sales").unwrap().rect);
    let axis = first(word(&rt, "Euro").unwrap().rect);
    let legend = first(rect(&rt, "c/legend/a"));
    // A letter begins up to 2 points beside its edge.
    close(axis, title, 2.0);
    close(legend, title, 2.0);
}

/// `legend.gap`: `space.group` between two entries.
#[test]
fn cht026_entries_have_room_between_them() {
    let rt = open_chart(two_lines(), SIZE);
    let (a, b) = (rect(&rt, "c/legend/a"), rect(&rt, "c/legend/b"));
    let group = Kit::neutral(false).ext::<Design>().spacing().group;
    close(f64::from(b[0] - a[0] - a[2]), f64::from(group), 1.0);
}

/// `CHT-030`, `CHT-007`, J1.2: the tooltip names x and every series with its value, or says it is missing.
#[test]
fn cht030_the_tooltip_shows_the_values_at_the_pointer() {
    let mut rt = open_kit(two_lines(), plain(), SIZE);
    assert!(!there(&rt, "c/tooltip"));
    let (x, y) = spot(&rt, 3.0, 30.0);
    point_at(&mut rt, x + 1.0, y);
    holds(&shown_in(&rt, "c/tooltip"), &["3", "A", "33", "B", "23"]);
    let (x, _) = spot(&rt, 2.0, 30.0);
    point_at(&mut rt, x + 1.0, y);
    let words = shown_in(&rt, "c/tooltip");
    holds(&words, &["2", "A", &messages().chart_missing]);
    assert!(taken(&mut rt).is_empty());
    // The pointer leaves the plot.
    point_at(&mut rt, 1.0, 1.0);
    assert!(!there(&rt, "c/tooltip"));
}

/// `CHT-030`, J3.1: on an axis of categories it names the category.
#[test]
fn cht030_the_tooltip_names_the_category() {
    let kinds = ["Red", "Blue", "Green"].map(str::to_owned).to_vec();
    let data = [at(0.0, 2.0), at(1.0, 4.0), at(2.0, 3.0)];
    let spec = sales(AxisKind::Categories(kinds.into()), AxisKind::Linear)
        .series(series("a", Mark::Bars, &data))
        .series(series("b", Mark::Bars, &data));
    let mut rt = open_chart(spec, SIZE);
    let (x, y) = spot(&rt, 1.4, 3.5);
    point_at(&mut rt, x, y);
    holds(&shown_in(&rt, "c/tooltip"), &["Blue", "A", "B", "4"]);
}

/// `CHT-030`, J1.2: near every edge the tooltip stays inside, and a press on it goes to the plot.
#[test]
fn cht030_the_tooltip_stays_inside_and_takes_no_input() {
    let mut rt = open_chart(two_lines(), SIZE);
    let whole = [0.0, 0.0, SIZE.0, SIZE.1];
    let [left, top, width, height] = area(&rt);
    let (right, low) = (left + width - 2.0, top + height - 2.0);
    for (x, y) in [
        (left + 2.0, top + 2.0),
        (right, top + 2.0),
        (left + 2.0, low),
        (right, low),
    ] {
        point_at(&mut rt, x, y);
        if there(&rt, "c/tooltip") {
            assert!(inside(rect(&rt, "c/tooltip"), whole), "at {x}, {y}");
        }
    }
    let (x, y) = spot(&rt, 3.0, 30.0);
    point_at(&mut rt, x, y);
    let tip = rect(&rt, "c/tooltip");
    let at = (tip[0] + tip[2] / 2.0, tip[1] + tip[3] / 2.0);
    rt.pointer_down(at.0, at.1);
    rt.pointer_move(at.0 + 40.0, at.1);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(at.0 + 40.0, at.1);
    settle(&mut rt);
    assert!(matches!(only(&mut rt), ChartEvent::ViewportChanged(_)));
}

/// `CHT-031`, `CHT-041`, J2.1: each present item is announced with series, x value and value.
#[test]
fn cht031_arrows_go_from_item_to_item() {
    let mut rt = open_kit(two_lines(), plain(), SIZE);
    tab_to(&mut rt, "c/plot");
    for (x, value) in [("1", "11"), ("3", "33"), ("4", "44")] {
        let _ = said(&mut rt);
        press(&mut rt, Key::Right);
        holds(&said(&mut rt), &["A", x, value]);
        holds(&shown_in(&rt, "c/tooltip"), &[x, value]);
    }
    let _ = said(&mut rt);
    press(&mut rt, Key::Left);
    holds(&said(&mut rt), &["A", "3", "33"]);
    press(&mut rt, Key::Down);
    holds(&said(&mut rt), &["B", "3", "23"]);
    press(&mut rt, Key::End);
    holds(&said(&mut rt), &["B", "5", "25"]);
    press(&mut rt, Key::Home);
    holds(&said(&mut rt), &["B", "1", "21"]);
    press(&mut rt, Key::Up);
    holds(&said(&mut rt), &["A", "1", "11"]);
    assert!(
        taken(&mut rt).is_empty(),
        "moving the current item reports nothing"
    );
}

/// `CHT-032`, `CHT-033`, `keys`, J2.2: each key does what the contract says, with one event.
#[test]
fn cht032_every_action_has_a_key() {
    let mut rt = open_chart(two_lines(), SIZE);
    let all = rt.state.chart.plot().viewport();
    let x = |rt: &Runtime<ChartHost>| rt.state.chart.plot().viewport().x;
    let changed = |rt: &mut Runtime<ChartHost>| match only(rt) {
        ChartEvent::ViewportChanged(view) => assert_eq!(view, rt.state.chart.plot().viewport()),
        other => panic!("{other:?}"),
    };
    tab_to(&mut rt, "c/plot");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Right);
    assert!(taken(&mut rt).is_empty());
    // About the current item at 3: its share of the window stays.
    type_text(&mut rt, "+");
    changed(&mut rt);
    let (wide, near) = (all.x, x(&rt));
    assert!(near.end() - near.start() < wide.end() - wide.start());
    let share =
        |w: rune_kit_extended::model::plot::Window| (3.0 - w.start()) / (w.end() - w.start());
    close(share(near), share(wide), 1e-6);
    type_text(&mut rt, "-");
    changed(&mut rt);
    close(x(&rt).start(), wide.start(), 1e-6);
    type_text(&mut rt, "+");
    changed(&mut rt);
    let near = x(&rt);
    press(&mut rt, Key::PageDown);
    changed(&mut rt);
    close(x(&rt).start(), near.end(), 1e-6);
    press(&mut rt, Key::PageUp);
    changed(&mut rt);
    close(x(&rt).start(), near.start(), 1e-6);
    type_text(&mut rt, "0");
    changed(&mut rt);
    assert_eq!(rt.state.chart.plot().viewport(), all);
    press(&mut rt, Key::Enter);
    let wanted = ChartEvent::Activated {
        series: id("a"),
        index: 2,
        sample: at(3.0, 33.0),
    };
    assert_eq!(only(&mut rt), wanted);
    press_with(&mut rt, Key::Right, SHIFT);
    let range = Some(win(3.0, 4.0));
    assert_eq!(only(&mut rt), ChartEvent::SelectionChanged(range));
    assert_eq!(rt.state.chart.plot().selection(), range);
    press(&mut rt, Key::Escape);
    assert_eq!(only(&mut rt), ChartEvent::SelectionChanged(None));
    assert!(rt.state.chart.plot().current().is_some());
    press(&mut rt, Key::Escape);
    assert!(taken(&mut rt).is_empty());
    assert!(rt.state.chart.plot().current().is_none());
    type_text(&mut rt, "t");
    assert_eq!(only(&mut rt), ChartEvent::TableToggled(true));
    assert!(rt.state.chart.shows_table());
}

/// `CHT-033`: a step that moves the window reports it, and one that extends the selection too reports both.
#[test]
fn cht033_steps_that_move_the_window_report_it() {
    let mut rt = open_chart(two_lines(), SIZE);
    tab_to(&mut rt, "c/plot");
    assert!(rt.state.chart.plot_mut().set_x_window(win(0.5, 3.5)));
    settle(&mut rt);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Right);
    assert!(taken(&mut rt).is_empty());
    press(&mut rt, Key::Right);
    let view = rt.state.chart.plot().viewport();
    assert_eq!(only(&mut rt), ChartEvent::ViewportChanged(view));
    press_with(&mut rt, Key::Right, SHIFT);
    let view = rt.state.chart.plot().viewport();
    let wanted = [
        ChartEvent::ViewportChanged(view),
        ChartEvent::SelectionChanged(Some(win(4.0, 5.0))),
    ];
    assert_eq!(taken(&mut rt), wanted);
}

/// `CHT-031`: the plot is one tab stop, and each button of the toolbar and the legend is one of its own.
#[test]
fn cht031_buttons_are_tab_stops_of_their_own() {
    let mut rt = open_chart(two_lines(), SIZE);
    let mut seen = Vec::new();
    for _ in 0..20 {
        press(&mut rt, Key::Tab);
        let now = focused(&rt);
        if seen.contains(&now) {
            break;
        }
        seen.push(now);
    }
    let mut stops: Vec<_> = seen.iter().filter(|k| k.starts_with("c/")).collect();
    stops.sort();
    let wanted = [
        "c/legend/a",
        "c/legend/b",
        "c/plot",
        "c/toolbar/all",
        "c/toolbar/select",
        "c/toolbar/table",
        "c/toolbar/zoom-in",
        "c/toolbar/zoom-out",
    ];
    assert_eq!(stops, wanted);
}

/// `CHT-032`, `CHT-033`, `CHT-006`, J3.2: the buttons of toolbar and legend, one event each.
#[test]
fn cht033_each_button_reports_one_event() {
    let mut rt = open_chart(two_lines(), SIZE);
    let all = rt.state.chart.plot().viewport();
    click(&mut rt, "c/toolbar/zoom-in");
    let view = rt.state.chart.plot().viewport();
    assert_eq!(only(&mut rt), ChartEvent::ViewportChanged(view));
    // By the factor 2 about the middle.
    let width = all.x.end() - all.x.start();
    close(view.x.start(), all.x.start() + width / 4.0, 1e-6);
    close(view.x.end(), all.x.end() - width / 4.0, 1e-6);
    click(&mut rt, "c/toolbar/zoom-out");
    let view = rt.state.chart.plot().viewport();
    assert_eq!(only(&mut rt), ChartEvent::ViewportChanged(view));
    close(view.x.start(), all.x.start(), 1e-6);
    click(&mut rt, "c/toolbar/zoom-in");
    let _ = only(&mut rt);
    click(&mut rt, "c/toolbar/all");
    assert_eq!(only(&mut rt), ChartEvent::ViewportChanged(all));

    click(&mut rt, "c/legend/b");
    let wanted = ChartEvent::SeriesToggled {
        series: id("b"),
        shown: false,
    };
    assert_eq!(only(&mut rt), wanted);
    assert_eq!(rt.state.chart.plot().viewport(), all);
    click(&mut rt, "c/legend/a");
    assert!(taken(&mut rt).is_empty(), "the last series stays");
    assert!(rt.state.chart.is_shown(&id("a")));
    tab_to(&mut rt, "c/legend/b");
    press(&mut rt, Key::Enter);
    assert!(matches!(
        only(&mut rt),
        ChartEvent::SeriesToggled { shown: true, .. }
    ));
    click(&mut rt, "c/toolbar/table");
    assert_eq!(only(&mut rt), ChartEvent::TableToggled(true));
    click(&mut rt, "c/toolbar/table");
    assert_eq!(only(&mut rt), ChartEvent::TableToggled(false));
}

/// `CHT-033`: dragging pans; with "Select range" it selects. Each reports one event when it ends.
#[test]
fn cht033_a_drag_pans_or_selects() {
    let mut rt = open_chart(two_lines(), SIZE);
    let all = rt.state.chart.plot().viewport();
    let (from, to) = (spot(&rt, 3.0, 20.0), spot(&rt, 2.0, 20.0));
    drag(&mut rt, from, to);
    let view = rt.state.chart.plot().viewport();
    assert_eq!(only(&mut rt), ChartEvent::ViewportChanged(view));
    close(view.x.start(), all.x.start() + 1.0, 0.02);
    click(&mut rt, "c/toolbar/select");
    assert_eq!(fact(&rt, "c/toolbar/select").toggled, Some(true));
    let _ = taken(&mut rt);
    let (from, to) = (spot(&rt, 2.0, 20.0), spot(&rt, 4.0, 20.0));
    drag(&mut rt, from, to);
    let ChartEvent::SelectionChanged(Some(range)) = only(&mut rt) else {
        panic!("a selection");
    };
    close(range.start(), 2.0, 0.02);
    close(range.end(), 4.0, 0.02);
    assert_eq!(rt.state.chart.plot().viewport(), view);
}

fn long_page(s: &ChartHost, _: &mut Cx<ChartHost>) -> El {
    let chart = chart_of(s).build(s, &s.kit);
    col()
        .w_full()
        .h_full()
        .key("page")
        .scroll(ScrollSpec::default())
        .child(col().w_full().h(300.0).child(chart))
        .child(col().w_full().h(2000.0))
}

/// `CHT-034`, J1.3: without focus the wheel scrolls the page; with focus or a modifier key it zooms.
#[test]
fn cht034_the_wheel_zooms_only_a_chart_with_the_focus() {
    let open = || {
        let host = Host::new(ChartState::new("c", two_lines()).unwrap());
        open_with(host, long_page, SIZE)
    };
    let mut rt = open();
    let all = rt.state.chart.plot().viewport();
    let scrolled = |rt: &Runtime<ChartHost>| {
        rt.scroll_offset_f64("page")
            .map(|at| at.1.abs())
            .unwrap_or(0.0)
    };
    let place = spot(&rt, 3.0, 20.0);
    for dy in [60.0, -60.0] {
        let before = scrolled(&rt);
        turn(&mut rt, place, dy, Mods::default());
        if before == 0.0 && scrolled(&rt) == 0.0 {
            continue;
        }
        assert!((scrolled(&rt) - before).abs() > 1.0);
    }
    assert!(taken(&mut rt).is_empty());
    assert_eq!(rt.state.chart.plot().viewport(), all);

    let mut rt = open();
    press_at(&mut rt, place.0, place.1);
    let _ = taken(&mut rt);
    turn(&mut rt, place, 100.0, Mods::default());
    let view = rt.state.chart.plot().viewport();
    assert_eq!(only(&mut rt), ChartEvent::ViewportChanged(view));
    assert_ne!(view, all);
    close(scrolled(&rt), 0.0, 0.01);

    let mut rt = open();
    turn(&mut rt, place, 100.0, crate::common::PRIMARY);
    assert!(matches!(only(&mut rt), ChartEvent::ViewportChanged(_)));
    close(scrolled(&rt), 0.0, 0.01);
}

/// `CHT-034`: one of the two directions above moves the page, which starts at its top.
#[test]
fn cht034_the_page_around_a_chart_scrolls() {
    let host = Host::new(ChartState::new("c", two_lines()).unwrap());
    let mut rt = open_with(host, long_page, SIZE);
    let (place, before) = (spot(&rt, 3.0, 20.0), rect(&rt, "c/plot")[1]);
    let mut moved = false;
    for dy in [60.0, -60.0] {
        turn(&mut rt, place, dy, Mods::default());
        moved |= (rect(&rt, "c/plot")[1] - before).abs() > 1.0;
    }
    assert!(moved, "the wheel over the chart moves the page");
}

/// `CHT-040`, `CHT-010`, `CHT-042`, J2.3: role, name, the summary as description, and the toggle buttons.
#[test]
fn cht040_the_chart_is_named_and_summarized() {
    let mut rt = open_kit(two_lines(), plain(), SIZE);
    let chart = named(&rt, "Sales");
    assert!(
        !matches!(chart.role, Role::Unknown | Role::GenericContainer),
        "{chart:?}"
    );
    // Series A: 4 present, 1 missing, 11 to 44, last 15. Series B: 3 present, 21 to 25.
    holds(
        &chart.description,
        &["A", "11", "44", "15", "B", "21", "25"],
    );
    for key in ["a", "b"] {
        let entry = fact(&rt, &format!("c/legend/{key}"));
        assert_eq!(
            (entry.role, entry.toggled),
            (Role::Button, Some(true)),
            "{entry:?}"
        );
        holds(&entry.name, &[&key.to_uppercase()]);
    }
    assert_eq!(fact(&rt, "c/toolbar/table").toggled, Some(false));
    click(&mut rt, "c/toolbar/zoom-in");
    assert_eq!(named(&rt, "Sales").description, chart.description);
}

/// `CHT-043`, `CHT-012`, J4.3: the table with its column headers takes the place of the plot.
#[test]
fn cht043_the_table_takes_the_place_of_the_plot() {
    let mut rt = open_kit(two_lines(), plain(), SIZE);
    click(&mut rt, "c/toolbar/table");
    assert!(there(&rt, "c/table") && !there(&rt, "c/plot"));
    let all = facts(&rt);
    let of = |role: Role| -> Vec<_> { all.iter().filter(|f| f.role == role).collect() };
    assert!(
        !of(Role::Table).is_empty() || !of(Role::Grid).is_empty(),
        "{all:#?}"
    );
    let heads: Vec<_> = of(Role::ColumnHeader)
        .iter()
        .map(|f| f.name.clone())
        .collect();
    assert_eq!(heads.len(), 3, "{heads:?}");
    holds(&heads.join("|"), &["Day", "A", "B"]);
    let texts = messages();
    assert_ne!(texts.chart_missing, texts.chart_absent);
    // At 2 series A misses its value and B has no sample; at 4 B has none.
    let words = shown_in(&rt, "c/table");
    holds(&words, &["33", "23", "44"]);
    assert_eq!(
        words.matches(&format!("[{}]", texts.chart_missing)).count(),
        1,
        "{words}"
    );
    if !texts.chart_absent.is_empty() {
        assert_eq!(
            words.matches(&format!("[{}]", texts.chart_absent)).count(),
            2,
            "{words}"
        );
    }
}

fn formatted(s: &ChartHost, _: &mut Cx<ChartHost>) -> El {
    let chart = chart_of(s)
        .format_x(|x| format!("X{x}X"))
        .format_value(|series, value| format!("{series}~{value}~"))
        .build(s, &s.kit);
    col().w_full().h_full().child(chart)
}

/// `CHT-044`, J5.3: the formats of the host in tooltip, announcement, summary and table.
#[test]
fn cht044_the_host_formats_values() {
    let host = Host::new(ChartState::new("c", two_lines()).unwrap());
    let mut rt = open_with(host, formatted, SIZE);
    tab_to(&mut rt, "c/plot");
    let _ = said(&mut rt);
    press(&mut rt, Key::Right);
    holds(&said(&mut rt), &["X1X", "a~11~"]);
    holds(&shown_in(&rt, "c/tooltip"), &["X1X", "a~11~"]);
    holds(&named(&rt, "Sales").description, &["a~11~", "b~25~"]);
    type_text(&mut rt, "t");
    holds(&shown_in(&rt, "c/table"), &["X3X", "a~33~", "b~23~"]);
}

/// `CHT-044`, J5.3: with other texts in the `Kit` no text of the library is English.
#[test]
fn cht044_all_texts_come_from_the_kit() {
    let (english, german) = (messages(), Messages::german());
    let kit = Kit::neutral(false)
        .with_ext(german.clone())
        .with_ext(ChartMessages::german())
        .with_ext(MobileMessages::german())
        .with_ext(Locale::german());
    let data = [at(MAY, 1.0), gap(MAY + DAY), at(MAY + 2.0 * DAY, 3.0)];
    let spec = sales(AxisKind::Time, AxisKind::Linear)
        .series(series("a", Mark::Line, &data))
        .series(series("b", Mark::Line, &data[..1]))
        .reference(mark("Ziel", Along::Y, 2.0, 2.0));
    let mut rt = open_kit(spec, kit, SIZE);
    let pairs = [
        (&english.chart_zoom_in, &german.chart_zoom_in),
        (&english.chart_zoom_out, &german.chart_zoom_out),
        (&english.chart_show_all, &german.chart_show_all),
        (&english.chart_select, &german.chart_select),
        (&english.chart_table, &german.chart_table),
        (&english.chart_missing, &german.chart_missing),
        (&english.chart_toolbar, &german.chart_toolbar),
        (&english.chart_legend, &german.chart_legend),
        (&english.chart_facts, &german.chart_facts),
        (&english.chart_range, &german.chart_range),
    ];
    let check = |rt: &mut Runtime<ChartHost>| {
        let all = all_texts(rt);
        assert!(!all.contains("May"), "{all}");
        translated(&all, &pairs);
        all
    };
    let all = check(&mut rt);
    for wanted in [
        &german.chart_zoom_in,
        &german.chart_show_all,
        &german.chart_table,
    ] {
        holds(&all, &[wanted]);
    }
    tab_to(&mut rt, "c/plot");
    press(&mut rt, Key::Right);
    let _ = check(&mut rt);
    let (x, y) = spot(&rt, MAY + DAY, 2.5);
    point_at(&mut rt, x, y);
    holds(&check(&mut rt), &[&german.chart_missing]);
    type_text(&mut rt, "t");
    let _ = check(&mut rt);
}

/// `CHT-060`: a chart of 100,000 samples repeats only the overlay step while the pointer moves over it.
#[test]
fn cht060_the_view_repeats_the_overlay_only() {
    let data: Vec<Sample> = (0..100_000_u32)
        .map(|n| at(f64::from(n), f64::from(n % 97)))
        .collect();
    let mut rt = open_chart(linear().series(series("a", Mark::Line, &data)), SIZE);
    let [left, top, width, height] = area(&rt);
    point_at(&mut rt, left + 10.0, top + height / 2.0);
    let before = rt.state.chart.plot().stats();
    for n in 2..8_u8 {
        point_at(
            &mut rt,
            left + width * f32::from(n) / 10.0,
            top + height / 2.0,
        );
    }
    let after = rt.state.chart.plot().stats();
    assert!(after.overlay > before.overlay);
    assert_eq!(
        (after.data, after.transform, after.scale, after.scene),
        (before.data, before.transform, before.scale, before.scene)
    );
}

/// `CHT-061`: no data, a tiny window and every key leave the chart working.
#[test]
fn cht061_nothing_makes_the_view_panic() {
    let samples = [at(-f64::MAX, f64::MIN), at(f64::MAX, f64::MAX)];
    for data in [&[][..], &[gap(1.0)], &samples] {
        for size in [(1.0, 1.0), (60.0, 30.0), (400.0, 300.0)] {
            let spec = linear().series(series("a", Mark::Line, data));
            let mut rt = open_chart(spec, size);
            let _ = rt
                .state
                .chart
                .plot_mut()
                .step(rune_kit_extended::model::plot::Step::Next);
            press_at(&mut rt, size.0 / 2.0, size.1 / 2.0);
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
            let _ = rt.state.chart.plot_mut().apply(PlotInput::Cancel);
            rt.state.chart.reset_viewport();
            settle(&mut rt);
        }
    }
}

struct Sparks {
    data: SparklineData,
    mark: Mark,
    last: bool,
}

fn spark(s: &Sparks, _: &mut Cx<Sparks>) -> El {
    let line = Sparkline::new("Trend", s.data.clone())
        .mark(s.mark)
        .mark_last(s.last);
    col()
        .w_full()
        .h_full()
        .child(line.build(&Kit::neutral(false)))
}

const SMALL: (f32, f32) = (120.0, 40.0);

fn sparks(data: &[Sample], mark: Mark, last: bool) -> Runtime<Sparks> {
    let data = SparklineData::new(data);
    let mut rt = Runtime::new(
        Sparks { data, mark, last },
        spark,
        SMALL,
        Env::new(false, 2.0),
    );
    settle(&mut rt);
    rt
}

/// For every column of pixels, whether something is drawn there.
fn drawn(rt: &mut Runtime<Sparks>, ground: [u8; 3]) -> Vec<bool> {
    let shot = Shot::of(rt, SMALL);
    let inked = |c| (0..shot.height).any(|r| !alike(shot.pixel(c, r), ground));
    (0..shot.width).map(inked).collect()
}

/// `CHT-050`, `sparkline.size`, J6.1: a line over the whole width with a gap, and a mark at the last value.
#[test]
fn cht050_a_sparkline_has_gaps_and_marks_its_last_value() {
    let ground = Shot::of(&mut sparks(&[], Mark::Line, false), SMALL).at(60.0, 20.0);
    let data = [
        at(0.0, 1.0),
        at(1.0, 5.0),
        gap(2.0),
        at(3.0, 2.0),
        at(4.0, 4.0),
    ];
    for mark in [Mark::Line, Mark::Area] {
        let all = drawn(&mut sparks(&data, mark, false), ground);
        // 240 pixels: the parts go from 0 to a quarter and from three quarters to the end.
        assert!(all[2..56].iter().all(|on| *on), "{mark:?} {all:?}");
        assert!(all[184..238].iter().all(|on| *on), "{mark:?} {all:?}");
        assert!(all[70..170].iter().all(|on| !*on), "{mark:?} {all:?}");
    }
    let without = Shot::of(&mut sparks(&data, Mark::Line, false), SMALL);
    let with = Shot::of(&mut sparks(&data, Mark::Line, true), SMALL);
    let (place, _) = without.changed(&with).expect("a mark at the last value");
    assert!(place[0] > 100.0 && place[2] < 20.0, "{place:?}");
}

/// `CHT-050`, `sparkline.size`: the values fill the height, with the width of a line kept free.
#[test]
#[allow(clippy::cast_precision_loss)]
fn cht050_a_sparkline_fills_its_parent() {
    let mut rt = sparks(&[at(0.0, 0.0), at(1.0, 1.0)], Mark::Line, false);
    let ground = Shot::of(&mut sparks(&[], Mark::Line, false), SMALL).at(60.0, 20.0);
    let shot = Shot::of(&mut rt, SMALL);
    let inked = |r: &usize| (0..shot.width).any(|c| !alike(shot.pixel(c, *r), ground));
    let rows: Vec<_> = (0..shot.height).filter(inked).collect();
    let (first, last) = (rows[0] as f64 / 2.0, rows[rows.len() - 1] as f64 / 2.0);
    close(first, 0.0, 5.0);
    close(last, 40.0, 5.0);
}

/// `CHT-050`, J6.1: bars stand apart, one for each present value.
#[test]
fn cht050_a_sparkline_of_bars() {
    let ground = Shot::of(&mut sparks(&[], Mark::Bars, false), SMALL).at(60.0, 20.0);
    let data = [
        at(0.0, 3.0),
        at(1.0, 5.0),
        gap(2.0),
        at(3.0, 2.0),
        at(4.0, 4.0),
    ];
    let all = drawn(&mut sparks(&data, Mark::Bars, false), ground);
    let begins = all.windows(2).filter(|p| !p[0] && p[1]).count() + usize::from(all[0]);
    assert_eq!(begins, 4, "{all:?}");
}

/// `CHT-051`, J6.1: an image with the name of the host and its summary.
#[test]
fn cht051_a_sparkline_is_an_image() {
    let rt = sparks(
        &[at(0.0, 13.0), at(1.0, 57.0), at(2.0, 29.0)],
        Mark::Line,
        true,
    );
    let image = named(&rt, "Trend");
    assert_eq!(image.role, Role::Image);
    holds(&image.description, &["13", "57", "29"]);
    let words: Vec<_> = words(&rt).into_iter().map(|w| w.text).collect();
    assert!(words.is_empty(), "no labels: {words:?}");
}

/// `CHT-050`, `CHT-061`, `sparkline.invalid`, J6.1: bad and no samples draw nothing and do not panic.
#[test]
fn cht061_an_invalid_sparkline_is_an_empty_image() {
    let back = [at(1.0, 1.0), at(0.0, 2.0)];
    let infinite = [at(0.0, f64::INFINITY), at(1.0, 2.0)];
    for data in [&[][..], &back, &infinite, &[gap(0.0)]] {
        for mark in [Mark::Line, Mark::Area, Mark::Bars] {
            let mut rt = sparks(data, mark, true);
            let shot = Shot::of(&mut rt, SMALL);
            let ground = shot.at(1.0, 1.0);
            assert!(drawn(&mut rt, ground).iter().all(|on| !on), "{data:?}");
            let all = facts(&rt);
            assert!(
                all.iter()
                    .any(|f| f.role == Role::Image && f.name == "Trend")
            );
        }
    }
}

/// `stories.ids` (`RKA-064`): the contract freezes these identities.
#[test]
fn cht040_the_stories_have_their_identities() {
    let all: Vec<_> = stories().into_iter().map(|s| s.id).collect();
    for wanted in ["charts.chart.line", "charts.sparkline.line"] {
        assert!(all.contains(&wanted), "{wanted} in {all:?}");
    }
}

/// `CHT-041`, J2.1: the announcement has the series, x and value; the missing value at 2 cannot be current.
#[test]
fn cht041_the_current_item_is_announced() {
    let mut rt = open_kit(two_lines(), plain(), SIZE);
    tab_to(&mut rt, "c/plot");
    press(&mut rt, Key::Home);
    let _ = said(&mut rt);
    press(&mut rt, Key::Right);
    let index = rt.state.chart.plot().current().unwrap().index;
    assert_eq!(index, 2, "the sample after the missing one");
    let words = said(&mut rt);
    holds(&words, &["A", "3", "33"]);
    for part in fixed(&messages().chart_missing) {
        assert!(!words.contains(&part), "{words}");
    }
}

/// `CHT-042`, J2.3: a legend entry is a toggle button that the keyboard switches, with the state of its series.
#[test]
fn cht042_a_legend_entry_is_a_toggle_button() {
    let mut rt = open_chart(two_lines(), SIZE);
    tab_to(&mut rt, "c/legend/a");
    for shown in [false, true] {
        type_text(&mut rt, " ");
        assert_eq!(rt.state.chart.is_shown(&id("a")), shown);
        let entry = fact(&rt, "c/legend/a");
        assert_eq!((entry.role, entry.toggled), (Role::Button, Some(shown)));
    }
}

/// `CHT-030`, `CHT-034`, `CHT-006`, `CHT-021`, J1 at a stretch: read, zoom after a click, hide a series.
#[test]
fn cht030_journey_one_reads_a_chart_by_pointer() {
    let line = [at(0.0, 2.0), at(5.0, 7.0), at(10.0, 4.0)];
    let area_data = [at(0.0, 1.0), gap(5.0), at(10.0, 3.0)];
    let mut band = mark("Band", Along::X, 7.0, 8.0);
    band.id = id("band");
    let spec = linear()
        .series(series("line", Mark::Line, &line))
        .series(series("area", Mark::Area, &area_data))
        .series(series("dots", Mark::Points, &line))
        .reference(mark("Target", Along::Y, 6.0, 6.0))
        .reference(band);
    let mut rt = open_kit(spec, plain(), SIZE);
    for key in ["line", "area", "dots"] {
        assert!(there(&rt, &format!("c/legend/{key}")));
    }
    holds(
        &named(&rt, "Sales").description,
        &["Target", "6", "Band", "7", "8"],
    );
    let before = rt.state.chart.plot().viewport();
    let scene = rt.state.chart.plot().stats().scene;
    let place = spot(&rt, 5.0, 5.0);
    point_at(&mut rt, place.0 + 1.0, place.1);
    let words = shown_in(&rt, "c/tooltip");
    holds(
        &words,
        &["5", "LINE", "7", "AREA", &messages().chart_missing, "DOTS"],
    );
    assert_eq!(rt.state.chart.plot().stats().scene, scene);
    turn(&mut rt, place, 100.0, Mods::default());
    assert!(taken(&mut rt).is_empty());
    assert_eq!(rt.state.chart.plot().viewport(), before);
    press_at(&mut rt, place.0, place.1);
    let _ = taken(&mut rt);
    turn(&mut rt, place, 100.0, Mods::default());
    let near = rt.state.chart.plot().viewport();
    assert_eq!(only(&mut rt), ChartEvent::ViewportChanged(near));
    // By the factor 2^(100 / 100).
    let ratio = (before.x.end() - before.x.start()) / (near.x.end() - near.x.start());
    close(ratio, 2.0, 1e-6);
    click(&mut rt, "c/legend/area");
    assert!(matches!(
        only(&mut rt),
        ChartEvent::SeriesToggled { shown: false, .. }
    ));
    assert_eq!(rt.state.chart.plot().viewport(), near);
    point_at(&mut rt, place.0 + 1.0, place.1);
    assert!(!shown_in(&rt, "c/tooltip").contains("AREA"));
}

/// `CHT-005`, `CHT-022`, `CHT-006`, J5 at a stretch: new data after a zoom, an invalid description, a state.
#[test]
fn cht005_journey_five_replaces_the_data() {
    let mut rt = open_chart(two_lines(), SIZE);
    click(&mut rt, "c/toolbar/zoom-in");
    click(&mut rt, "c/legend/b");
    tab_to(&mut rt, "c/plot");
    press(&mut rt, Key::Right);
    let view = rt.state.chart.plot().viewport();
    let current = rt.state.chart.plot().current().unwrap().index;
    let longer = [
        at(1.0, 12.0),
        at(2.0, 22.0),
        at(3.0, 31.0),
        at(4.0, 45.0),
        at(9.0, 90.0),
    ];
    let spec = linear()
        .series(series("a", Mark::Line, &longer))
        .series(series("b", Mark::Line, &longer));
    rt.state.chart.set_spec(spec).unwrap();
    settle(&mut rt);
    assert_eq!(rt.state.chart.plot().viewport(), view);
    assert_eq!(rt.state.chart.plot().current().unwrap().index, current);
    assert_eq!(fact(&rt, "c/legend/b").toggled, Some(false));
    let wrong = linear().series(series("a", Mark::Line, &[at(f64::NAN, 1.0)]));
    assert!(rt.state.chart.set_spec(wrong).is_err());
    assert_eq!(rt.state.chart.plot().viewport(), view);
    rt.state.data = Loadable::Loading;
    settle(&mut rt);
    assert!(!there(&rt, "c/plot"));
    rt.state.data = Loadable::Ready(());
    settle(&mut rt);
    assert_eq!(rt.state.chart.plot().viewport(), view);
}
