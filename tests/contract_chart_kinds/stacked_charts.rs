//! `stacked-charts@v1` (`STK`).

use rune_kit_extended::model::chart::{AxisKind, AxisSpec, ChartCell, ChartSpec, Mark, Stacking};
use rune_kit_extended::model::plot::{PaintRole, PlotState, Primitive};
use rune_kit_extended::rune::Key;
use rune_kit_extended::view::charts::{ChartEvent, ChartState};
use rune_kit_extended::view::messages::Messages;

use crate::desk::{
    Desk, activated, all, bars, chart, chart_mut, code, described, drag, everything, filled_at,
    has_current, heard, hover, in_window, key, middle, named, near, no_text_on_text,
    nothing_leaves, numbered, pairs, plot, press_and_hear, reach, run, series, tooltip, x_at, y_at,
};
use crate::support::{click, press, settle};

/// Two categories: 10 + 30 = 40 and 20 + 5 = 25.
fn shops(stacking: Stacking) -> ChartSpec {
    named(&["Spring", "Summer"])
        .series(series("shop", Mark::Bars, all(&[10.0, 20.0])))
        .series(series("web", Mark::Bars, all(&[30.0, 5.0])))
        .stacked(stacking)
}

fn top(bar: [f32; 4]) -> f64 {
    f64::from(bar[1])
}

fn bottom(bar: [f32; 4]) -> f64 {
    f64::from(bar[1] + bar[3])
}

/// `STK-001`, J1: each bar begins where the one before it ends, and the sums are right to a pixel.
#[test]
fn stk001_bars_stand_on_the_bar_before_and_end_at_the_sum() {
    let rt = Desk::spec(shops(Stacking::Values)).open();
    let plot = plot(&rt);
    let drawn = bars(plot);
    assert_eq!(drawn.iter().map(Vec::len).collect::<Vec<_>>(), [2, 2]);
    // Shop ends at 10 and 20; web begins there and ends at 10 + 30 = 40 and 20 + 5 = 25.
    for (at, (shop, sum)) in [(10.0, 40.0), (20.0, 25.0)].into_iter().enumerate() {
        near(bottom(drawn[0][at]), y_at(plot, 0.0), 1.0);
        near(top(drawn[0][at]), y_at(plot, shop), 1.0);
        near(bottom(drawn[1][at]), y_at(plot, shop), 1.0);
        near(top(drawn[1][at]), y_at(plot, sum), 1.0);
    }
    let y = plot.viewport().y;
    assert!(
        y.start() <= 0.0 && y.end() >= 40.0,
        "the axis goes from {} to {}",
        y.start(),
        y.end()
    );
}

/// `STK-001`: areas stack likewise, in the order of the series.
#[test]
fn stk001_areas_stand_on_the_area_before() {
    let spec = numbered()
        .series(series("a", Mark::Area, all(&[1.0, 2.0, 3.0])))
        .series(series("b", Mark::Area, all(&[4.0, 4.0, 4.0])))
        .stacked(Stacking::Values);
    let rt = Desk::spec(spec).open();
    let plot = plot(&rt);
    let at_one = filled_at(plot, x_at(plot, 1.0));
    assert_eq!(at_one.len(), 2, "two areas at x = 1: {at_one:?}");
    // b from 2 to 2 + 4 = 6, a from 0 to 2.
    for (found, [high, low]) in at_one.iter().zip([[6.0, 2.0], [2.0, 0.0]]) {
        near(found[0], y_at(plot, high), 1.0);
        near(found[1], y_at(plot, low), 1.0);
    }
}

/// `STK-001`: areas stack apart from bars, so an area beside bars begins at zero.
#[test]
fn stk001_areas_do_not_stand_on_bars() {
    let spec = numbered()
        .series(series("bar", Mark::Bars, all(&[10.0, 10.0, 10.0])))
        .series(series("area", Mark::Area, all(&[5.0, 5.0, 5.0])))
        .stacked(Stacking::Values);
    let rt = Desk::spec(spec).open();
    let plot = plot(&rt);
    let area = filled_at(plot, x_at(plot, 1.0));
    near(area[0][0], y_at(plot, 5.0), 1.0);
    near(area[0][1], y_at(plot, 0.0), 1.0);
    near(top(bars(plot)[0][1]), y_at(plot, 10.0), 1.0);
}

/// `STK-002`: values below zero stack downward from zero, apart from the others.
#[test]
fn stk002_values_below_zero_stack_downward() {
    let spec = named(&["Only"])
        .series(series("gain", Mark::Bars, all(&[10.0])))
        .series(series("loss", Mark::Bars, all(&[-5.0])))
        .series(series("tax", Mark::Bars, all(&[-7.0])))
        .stacked(Stacking::Values);
    let rt = Desk::spec(spec).open();
    let plot = plot(&rt);
    let drawn = bars(plot);
    // gain 0 to 10; loss 0 to -5; tax -5 to -5 - 7 = -12.
    for (at, [high, low]) in [[10.0, 0.0], [0.0, -5.0], [-5.0, -12.0]]
        .into_iter()
        .enumerate()
    {
        near(top(drawn[at][0]), y_at(plot, high), 1.0);
        near(bottom(drawn[at][0]), y_at(plot, low), 1.0);
    }
    assert!(plot.viewport().y.start() <= -12.0);
}

/// `STK-002`: a missing value takes no room and is told as missing, never as zero.
#[test]
fn stk002_a_missing_value_takes_no_room_and_is_told() {
    let spec = named(&["Only"])
        .series(series("shop", Mark::Bars, all(&[10.0])))
        .series(series("gap", Mark::Bars, run(&[None])))
        .series(series("web", Mark::Bars, all(&[30.0])))
        .stacked(Stacking::Values);
    let mut rt = Desk::spec(spec).open();
    let drawn = bars(plot(&rt));
    assert_eq!(drawn.len(), 2, "only the two values have a bar");
    near(bottom(drawn[1][0]), top(drawn[0][0]), 1.0);
    assert!(matches!(
        chart(&rt.state).table().cell(0, 1),
        ChartCell::Missing
    ));
    reach(&mut rt, has_current);
    let said = tooltip(&rt);
    assert!(said.contains(&Messages::default().chart_missing), "{said}");
}

/// `STK-003`, J1: the others close the gap of a hidden series.
#[test]
fn stk003_the_stack_closes_when_a_series_is_hidden() {
    let mut rt = Desk::spec(shops(Stacking::Values)).open();
    click(&mut rt, "c/legend/shop");
    assert!(!chart(&rt.state).is_shown(&crate::desk::id("shop")));
    let plot = plot(&rt);
    let drawn = bars(plot);
    assert_eq!(drawn.len(), 1);
    near(bottom(drawn[0][0]), y_at(plot, 0.0), 1.0);
    near(top(drawn[0][0]), y_at(plot, 30.0), 1.0);
}

/// `STK-004`, J1: every stack with a sum above zero is as high as the axis of 100 percent, and a stack without a sum has nothing.
#[test]
fn stk004_shares_fill_the_axis() {
    let spec = named(&["A", "B", "None"])
        .series(series("shop", Mark::Bars, all(&[30.0, 10.0, 0.0])))
        .series(series("web", Mark::Bars, all(&[10.0, 30.0, 0.0])))
        .stacked(Stacking::Shares);
    let rt = Desk::spec(spec).open();
    let plot = plot(&rt);
    let drawn = bars(plot);
    let whole = f64::from(plot.scene().size().1);
    // 30 of 40 are 75 percent, 10 of 40 are 25 percent.
    for (at, share) in [0.75, 0.25].into_iter().enumerate() {
        let (low, high) = (drawn[0][at], drawn[1][at]);
        let stack = bottom(low) - top(high);
        assert!(
            stack >= whole * 0.9,
            "the stack is {stack} of {whole} points high"
        );
        near(top(high), top(drawn[1][0]), 1.0);
        near(bottom(low) - top(low), stack * share, 1.0);
        near(bottom(high), top(low), 1.0);
    }
    for series in &drawn {
        assert!(
            series.iter().skip(2).all(|bar| bar[3] <= 1.0),
            "a sum of zero has no bar: {series:?}"
        );
    }
}

/// `STK-004`: the tooltip says the value and its share, the table keeps the values.
#[test]
fn stk004_the_tooltip_has_value_and_share_and_the_table_the_values() {
    let spec = named(&["A"])
        .series(series("shop", Mark::Bars, all(&[30.0])))
        .series(series("web", Mark::Bars, all(&[10.0])))
        .stacked(Stacking::Shares);
    let mut rt = Desk::spec(spec).open();
    reach(&mut rt, has_current);
    let said = tooltip(&rt);
    for part in ["30", "75", "10", "25"] {
        assert!(said.contains(part), "{part} is not in {said}");
    }
    let table = chart(&rt.state).table();
    assert!(matches!(table.cell(0, 0), ChartCell::Value(v) if v == 30.0));
    assert!(matches!(table.cell(0, 1), ChartCell::Value(v) if v == 10.0));
}

/// `STK-005`: a logarithmic axis, areas at different places and shares of a negative value are refused.
#[test]
fn stk005_what_cannot_be_stacked_is_refused() {
    let log = || {
        ChartSpec::new(
            "Chart",
            AxisSpec::new("", AxisKind::Linear),
            AxisSpec::new("", AxisKind::Log),
        )
    };
    let with_log = log().series(series("a", Mark::Bars, all(&[1.0, 2.0])));
    assert_eq!(
        code(ChartState::new(
            "c",
            with_log.clone().stacked(Stacking::Values)
        )),
        "invalid_domain"
    );
    assert_eq!(code(ChartState::new("c", with_log)), "no error");
    let areas = |second: f64| {
        numbered()
            .series(series("a", Mark::Area, pairs(&[(0.0, 1.0), (1.0, 2.0)])))
            .series(series("b", Mark::Area, pairs(&[(0.0, 1.0), (second, 2.0)])))
            .stacked(Stacking::Values)
    };
    assert_eq!(code(ChartState::new("c", areas(1.5))), "invalid_domain");
    assert_eq!(code(ChartState::new("c", areas(1.0))), "no error");
    let shares = |value: f64| {
        let spec = named(&["A"]).series(series("a", Mark::Bars, all(&[value])));
        ChartState::new(
            "c",
            spec.series(series("b", Mark::Bars, all(&[5.0])))
                .stacked(Stacking::Shares),
        )
    };
    assert_eq!(code(shares(-0.1)), "invalid_domain");
    assert_eq!(code(shares(0.0)), "no error");
}

/// What makes the bar of a series look different from others apart from its color.
fn look(plot: &PlotState, bar: [f32; 4], series: usize) -> String {
    let inside = |[x, y]: [f32; 2]| {
        x >= bar[0] - 2.0
            && x <= bar[0] + bar[2] + 2.0
            && y >= bar[1] - 2.0
            && y <= bar[1] + bar[3] + 2.0
    };
    let mut found = String::new();
    for shape in plot.scene().primitives() {
        found += &match shape {
            Primitive::Marker { at, shape, .. } if inside(*at) => format!("sign {shape:?};"),
            Primitive::Rect {
                rect,
                role: PaintRole::Series(at),
            } if usize::from(*at) == series && inside(middle(*rect)) => "full;".into(),
            Primitive::Rect {
                rect,
                role: PaintRole::Area(at),
            } if usize::from(*at) == series && inside(middle(*rect)) => "pale;".into(),
            Primitive::Segment { from, to, .. } if inside(*from) && inside(*to) => "stripe;".into(),
            _ => String::new(),
        };
    }
    found
}

/// `STK-006`: neighbors are apart by a line in the color of the ground and differ by more than their color.
///
/// The contract wants the sign of the series in each part; `core-charts@v2` (`CHT-020`, later) wants bars without a mark and a fill of
/// their own. Either passes.
#[test]
fn stk006_neighbors_are_apart_and_differ_without_color() {
    let rt = Desk::spec(shops(Stacking::Values)).open();
    let plot = plot(&rt);
    let drawn = bars(plot);
    for (low, high) in drawn[0].iter().zip(&drawn[1]) {
        let edge = low[1];
        let gap = low[1] - (high[1] + high[3]);
        let ground = |shape: &Primitive| match shape {
            Primitive::Rect {
                rect,
                role: PaintRole::Background | PaintRole::Join,
            } => {
                rect[3] <= 4.0
                    && (rect[1] + rect[3] / 2.0 - edge).abs() <= 3.0
                    && rect[2] >= low[2] * 0.9
            }
            Primitive::Segment {
                from,
                to,
                role: PaintRole::Background | PaintRole::Join,
                ..
            } => {
                (from[1] - edge).abs() <= 3.0
                    && (to[1] - edge).abs() <= 3.0
                    && (from[0] - to[0]).abs() >= low[2] * 0.9
            }
            Primitive::Polyline {
                points,
                role: PaintRole::Background | PaintRole::Join,
                ..
            } => points.iter().filter(|p| (p[1] - edge).abs() <= 3.0).count() >= 2,
            _ => false,
        };
        assert!(
            gap >= 0.5 || plot.scene().primitives().iter().any(ground),
            "no line of the ground at {edge}"
        );
    }
    assert_ne!(
        look(plot, drawn[0][0], 0),
        look(plot, drawn[1][0], 1),
        "the parts differ by color only"
    );
}

const LONG: &str =
    "The team for everything that nobody else wanted to do in the whole of last year";

fn teams() -> ChartSpec {
    named(&[LONG, "Kiel", "Ulm"])
        .series(series("open", Mark::Bars, all(&[7.0, 4.0, 9.0])))
        .series(series("done", Mark::Bars, all(&[3.0, 8.0, 2.0])))
        .horizontal()
}

/// `STK-010`, J2: the categories run from top to bottom in the order of the host.
#[test]
fn stk010_categories_run_from_top_to_bottom() {
    let rt = Desk::spec(teams()).open();
    let mut drawn = bars(plot(&rt)).remove(0);
    drawn.sort_by(|a, b| a[1].total_cmp(&b[1]));
    let lengths: Vec<_> = drawn.iter().map(|bar| bar[2]).collect();
    assert_eq!(lengths.len(), 3);
    // 7, 4 and 9 from top to bottom: the lengths have the ratio of the values.
    near(f64::from(lengths[0] / lengths[1]), 7.0 / 4.0, 0.03);
    near(f64::from(lengths[2] / lengths[1]), 9.0 / 4.0, 0.03);
}

/// `STK-010`, J2: Up and Down go between categories, Left and Right between series.
#[test]
fn stk010_the_arrows_go_where_the_eye_goes() {
    let mut rt = Desk::spec(teams()).open();
    reach(&mut rt, has_current);
    assert_eq!(activated(&mut rt), ("open".to_owned(), 0));
    press(&mut rt, Key::Down);
    assert_eq!(activated(&mut rt), ("open".to_owned(), 1));
    press(&mut rt, Key::Right);
    assert_eq!(activated(&mut rt), ("done".to_owned(), 1));
    press(&mut rt, Key::Up);
    assert_eq!(activated(&mut rt), ("done".to_owned(), 0));
    press(&mut rt, Key::Left);
    assert_eq!(activated(&mut rt), ("open".to_owned(), 0));
}

/// `STK-011`: a horizontal chart has no zoom, pan and selection, by key, by button and by pointer.
#[test]
fn stk011_a_horizontal_chart_is_always_whole() {
    let mut rt = Desk::spec(teams()).open();
    for button in ["zoom-in", "zoom-out", "all", "select"] {
        assert!(
            rt.find(&format!("c/toolbar/{button}")).is_none(),
            "{button} has no use here"
        );
    }
    let before = plot(&rt).viewport();
    reach(&mut rt, has_current);
    for input in [key("+"), key("-"), Key::PageDown, Key::PageUp] {
        press(&mut rt, input);
    }
    crate::support::press_with(
        &mut rt,
        Key::Right,
        rune_kit_extended::rune::Mods {
            shift: true,
            ..Default::default()
        },
    );
    let (width, height) = plot(&rt).scene().size();
    let (from, to) = (
        in_window(&rt, [width * 0.6, height * 0.5]),
        in_window(&rt, [width * 0.2, height * 0.9]),
    );
    drag(&mut rt, from, to);
    rt.wheel(from.0, from.1, 120.0);
    settle(&mut rt);
    assert_eq!(format!("{:?}", plot(&rt).viewport()), format!("{before:?}"));
    assert!(plot(&rt).selection().is_none());
    let moved = |e: &ChartEvent| {
        matches!(
            e,
            ChartEvent::ViewportChanged(_) | ChartEvent::SelectionChanged(_)
        )
    };
    assert!(!rt.state.core.iter().any(|(_, e)| moved(e)));
}

/// `STK-012`: only categories with bars and points can run that way.
#[test]
fn stk012_horizontal_needs_categories_with_bars_or_points() {
    let of = |mark| {
        ChartState::new(
            "c",
            named(&["A", "B"])
                .series(series("a", mark, all(&[1.0, 2.0])))
                .horizontal(),
        )
    };
    assert_eq!(code(of(Mark::Bars)), "no error");
    assert_eq!(code(of(Mark::Points)), "no error");
    for mark in [Mark::Line, Mark::Area, Mark::Step] {
        assert_eq!(code(of(mark)), "invalid_domain", "{mark:?}");
    }
    let numbers = numbered()
        .series(series("a", Mark::Bars, all(&[1.0, 2.0])))
        .horizontal();
    assert_eq!(code(ChartState::new("c", numbers)), "invalid_domain");
}

/// `STK-013`, J2: a long name is shortened left of the plot; the tooltip and the table have all of it.
#[test]
fn stk013_a_long_name_is_shortened_and_kept_in_tooltip_and_table() {
    let mut rt = Desk::spec(teams()).open();
    let (left, _) = in_window(&rt, [0.0, 0.0]);
    let labels: Vec<_> = rt
        .elements()
        .into_iter()
        .filter(|e| e.text.as_deref().is_some_and(|t| t.starts_with("The team")))
        .collect();
    assert_eq!(labels.len(), 1, "one label for the long name");
    let label = &labels[0];
    assert!(
        label.rect[0] >= 0.0 && label.rect[0] + label.rect[2] <= left + 1.0,
        "{:?} is not left of {left}",
        label.rect
    );
    assert!(
        label.text_cut || label.text.as_deref().unwrap().ends_with('…'),
        "{:?} is not shortened",
        label.text
    );
    assert!(
        plot(&rt).scene().size().0 > 400.0,
        "the names leave the larger part of 800 points to the plot"
    );
    reach(&mut rt, has_current);
    assert!(tooltip(&rt).contains(LONG));
    press(&mut rt, key("t"));
    assert!(chart(&rt.state).shows_table());
    assert!(everything(&mut rt).contains(LONG));
}

/// `STK-020`: at 390 points nothing leaves the chart and no text covers another one, in light and dark.
#[test]
fn stk020_names_values_and_tools_have_room_on_a_phone() {
    for dark in [false, true] {
        for spec in [
            shops(Stacking::Shares),
            teams(),
            teams().stacked(Stacking::Values),
        ] {
            let mut desk = Desk::spec(spec).sized(390.0, 420.0).touched();
            desk.dark = dark;
            let rt = desk.open();
            nothing_leaves(&rt);
            no_text_on_text(&rt);
        }
    }
}

/// `STK-030`: any numbers are drawn or refused, in every form.
#[test]
fn stk030_odd_values_are_drawn_or_refused() {
    let odd = [
        vec![Some(f64::NAN), Some(1.0), None],
        vec![Some(f64::INFINITY), Some(-1.0), Some(0.0)],
        vec![Some(f64::MAX), Some(f64::MAX), Some(f64::MIN)],
        vec![Some(f64::MIN_POSITIVE), Some(-0.0), Some(5e-324)],
        vec![None, None, None],
        vec![],
    ];
    for values in &odd {
        for other in &odd {
            for stacking in [Stacking::None, Stacking::Values, Stacking::Shares] {
                for (mark, horizontal) in
                    [(Mark::Bars, false), (Mark::Bars, true), (Mark::Area, false)]
                {
                    let spec = named(&["A", "B", "C"])
                        .series(series("a", mark, run(values)))
                        .series(series("b", mark, run(other)));
                    let spec = spec.stacked(stacking);
                    let spec = if horizontal { spec.horizontal() } else { spec };
                    if let Ok(mut state) = ChartState::new("c", spec) {
                        let resize = rune_kit_extended::model::plot::PlotInput::Resize {
                            width: 200.0,
                            height: 100.0,
                            scale: 1.0,
                        };
                        state.plot_mut().apply(resize);
                        for shape in state.plot().scene().primitives() {
                            if let Primitive::Rect { rect, .. } = shape {
                                assert!(
                                    rect.iter().all(|v| v.is_finite()),
                                    "{values:?} {other:?} gives {rect:?}"
                                );
                            }
                        }
                        let _ = state.summary();
                    }
                }
            }
        }
    }
}

/// J1: a lead sees revenue by channel, hides a channel, sees the stack close, and changes to shares.
#[test]
fn stk_j1_revenue() {
    let mut rt = Desk::spec(shops(Stacking::Values)).open();
    let bar = middle(bars(plot(&rt))[1][0]);
    let over = in_window(&rt, bar);
    hover(&mut rt, over);
    // The value of web in spring, and the one of shop under it.
    let said = tooltip(&rt);
    assert!(said.contains("30") && said.contains("10"), "{said}");
    click(&mut rt, "c/legend/web");
    assert_eq!(bars(plot(&rt)).len(), 1);
    click(&mut rt, "c/legend/web");
    chart_mut(&mut rt.state)
        .set_spec(shops(Stacking::Shares))
        .unwrap();
    settle(&mut rt);
    let drawn = bars(plot(&rt));
    // Spring and summer end at one height, which is 100 percent.
    near(top(drawn[1][0]), top(drawn[1][1]), 1.0);
    assert_eq!(chart(&rt.state).spec().stacking(), Stacking::Shares);
}

/// J2: a person goes down the teams and hears each value.
#[test]
fn stk_j2_ranking() {
    let mut rt = Desk::spec(teams()).open();
    assert!(
        described(&mut rt, "Chart").contains("Open"),
        "the summary names the series"
    );
    reach(&mut rt, has_current);
    press(&mut rt, Key::End);
    heard(&mut rt);
    let first = press_and_hear(&mut rt, Key::Home);
    assert!(first.contains(LONG) && first.contains('7'), "{first}");
    let second = press_and_hear(&mut rt, Key::Down);
    assert!(second.contains("Kiel") && second.contains('4'), "{second}");
    let third = press_and_hear(&mut rt, Key::Down);
    assert!(third.contains("Ulm") && third.contains('9'), "{third}");
}
