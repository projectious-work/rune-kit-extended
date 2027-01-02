//! `token-contract-and-stories@v3`: the token groups, their contrast and the colors of series.

use rune_kit_extended::rune::Color;
use rune_kit_extended::rune_kit::{Kit, KitExt};
use rune_kit_extended::view::tokens::{
    ChartTokens, Design, DocumentTokens, GraphTokens, GridTokens, PatternTokens, PlanningTokens,
};

use crate::colors::{contrast, distance, near};

fn both() -> [Kit; 2] {
    [Kit::neutral(false), Kit::neutral(true)]
}

fn half(color: Color) -> Color {
    color.alpha(color.a * 0.5)
}

fn all_near(pairs: &[(Color, Color)]) {
    for (i, (found, expected)) in pairs.iter().enumerate() {
        assert!(
            near(*found, *expected),
            "field {i}: {found:?} is not {expected:?}"
        );
    }
}

/// `TCS-001`, `TCS-003`: `PatternTokens` has these fields, with these values.
#[test]
fn tcs001_pattern_tokens() {
    for kit in both() {
        let c = kit.c;
        let PatternTokens {
            section_label,
            step_done,
            step_current,
            step_upcoming,
            step_error,
            empty_icon,
            error_icon,
            label_width,
        } = PatternTokens::derive(&kit);
        all_near(&[
            (section_label, c.text_muted),
            (step_done, c.success.icon),
            (step_current, c.icon_accent),
            (step_upcoming, c.icon_muted),
            (step_error, c.danger.icon),
            (empty_icon, c.icon_muted),
            (error_icon, c.danger.icon),
        ]);
        assert_eq!(label_width, 160.0);
    }
}

/// `TCS-001`, `TCS-003`: `GridTokens`.
#[test]
fn tcs001_grid_tokens() {
    for kit in both() {
        let c = kit.c;
        let GridTokens {
            header_bg,
            header_text,
            line,
            stripe,
            row_hover,
            selection,
            focus,
            pending,
            error,
            pinned_edge,
            total_bg,
            total_text,
            row_height,
        } = GridTokens::derive(&kit);
        all_near(&[
            (header_bg, c.layer_01),
            (header_text, c.text_muted),
            (line, c.border_muted),
            (stripe, c.layer_01),
            (row_hover, c.hover),
            (selection, c.bg_accent.alpha(0.16)),
            (focus, c.border_focus),
            (pending, c.warning.icon),
            (error, c.danger.icon),
            (pinned_edge, c.icon_faint),
            (total_bg, c.layer_01),
            (total_text, c.text_base),
        ]);
        assert_eq!(row_height, Design::derive(&kit).size.row);
    }
}

/// `TCS-001`, `TCS-003`, `TCS-020`: `ChartTokens`.
#[test]
fn tcs001_chart_tokens() {
    for kit in both() {
        let c = kit.c;
        let ChartTokens {
            background,
            axis,
            grid_line,
            label,
            series,
            sequential_low,
            sequential_high,
            diverging_low,
            diverging_middle,
            diverging_high,
            gain,
            loss,
            missing,
            crosshair,
            selection,
            annotation,
            guide_width,
            axis_width,
            outline_width,
            line_width,
            strong_width,
            marker_size,
            area_share,
        } = ChartTokens::derive(&kit);
        all_near(&[
            (background, c.bg_base),
            (axis, c.text_muted),
            (grid_line, half(c.border_muted)),
            (label, c.text_muted),
            (series[0], c.text_accent),
            (sequential_low, c.layer_03),
            (sequential_high, c.bg_accent),
            (diverging_low, c.danger.icon),
            (diverging_middle, c.layer_03),
            (diverging_high, c.info.icon),
            (gain, c.success.icon),
            (loss, c.danger.icon),
            (missing, c.icon_faint),
            (crosshair, c.icon_muted),
            (selection, c.border_focus),
            (annotation, c.warning.icon),
        ]);
        let sizes = [
            guide_width,
            axis_width,
            outline_width,
            line_width,
            strong_width,
        ];
        assert_eq!(sizes, [1.0, 1.25, 1.5, 2.25, 3.0]);
        assert_eq!([marker_size, area_share], [7.0, 0.2]);
    }
}

/// `TCS-001`, `TCS-003`: `PlanningTokens`.
#[test]
fn tcs001_planning_tokens() {
    for kit in both() {
        let c = kit.c;
        let PlanningTokens {
            working,
            non_working,
            label,
            task,
            summary,
            milestone,
            baseline,
            open,
            dependency,
            today,
            conflict,
            preview,
            pending,
            bar_height,
        } = PlanningTokens::derive(&kit);
        all_near(&[
            (working, c.bg_base),
            (non_working, c.layer_01),
            (label, c.text_base),
            (task, c.bg_accent),
            (summary, c.icon_base),
            (milestone, c.warning.icon),
            (baseline, c.icon_faint),
            (open, c.bg_base),
            (dependency, c.icon_muted),
            (today, c.danger.icon),
            (conflict, c.danger.icon),
            (preview, c.border_focus),
            (pending, c.warning.icon),
        ]);
        assert_eq!(bar_height, 16.0);
    }
}

/// `TCS-001`, `TCS-003`: `DocumentTokens` and `GraphTokens`. Later contracts added the field `embed_height`.
#[test]
fn tcs001_document_and_graph_tokens() {
    for kit in both() {
        let c = kit.c;
        let d = DocumentTokens::derive(&kit);
        all_near(&[
            (d.outline_text, c.text_muted),
            (d.outline_current, c.text_base),
            (d.outline_marker, c.icon_accent),
            (d.search_match, c.warning.bg),
            (d.search_current, c.warning.icon),
            (d.embed_frame, c.border_base),
            (d.embed_error, c.danger.fg),
        ]);
        assert_eq!(d.content_width, 720.0);
        let GraphTokens {
            node_bg,
            node_border,
            node_text,
            edge,
            edge_label,
            group_bg,
            highlight,
            error,
            edge_width,
            edge_strong,
        } = GraphTokens::derive(&kit);
        all_near(&[
            (node_bg, c.layer_01),
            (node_border, c.icon_muted),
            (node_text, c.text_base),
            (edge, c.icon_muted),
            (edge_label, c.text_muted),
            (group_bg, c.layer_02),
            (highlight, c.border_focus),
            (error, c.danger.icon),
        ]);
        assert_eq!([edge_width, edge_strong], [1.25, 2.25]);
    }
}

/// `TCS-004`, `TCS-005`, J1.2, J1.3: a theme sets one field and derives the others.
#[test]
fn tcs004_a_kit_gives_the_group_that_it_carries() {
    let kit = Kit::neutral(false);
    let other = Color::srgb(0x12_34_56);
    let own = GridTokens {
        focus: other,
        ..GridTokens::derive(&kit)
    };
    let themed = kit.with_ext(own.clone());
    let found = themed.ext::<GridTokens>().into_owned();
    assert!(near(found.focus, other) && found == own);
    let back = GridTokens {
        focus: GridTokens::derive(&kit).focus,
        ..found
    };
    assert!(
        back == *kit.ext::<GridTokens>(),
        "every other field is the derived one"
    );
    assert!(
        *themed.ext::<GraphTokens>() == GraphTokens::derive(&kit),
        "other groups stay"
    );
}

/// `TCS-007`, J1.4: a changed color of the focus reaches exactly the four fields that derive from it.
#[test]
fn tcs007_fields_follow_the_kit() {
    let old = Kit::neutral(false);
    let mut kit = old.clone();
    let other = Color::srgb(0x12_34_56);
    kit.c.border_focus = other;
    let grid = kit.ext::<GridTokens>().into_owned();
    assert!(
        grid == GridTokens {
            focus: other,
            ..GridTokens::derive(&old)
        }
    );
    let chart = kit.ext::<ChartTokens>().into_owned();
    assert!(
        chart
            == ChartTokens {
                selection: other,
                ..ChartTokens::derive(&old)
            }
    );
    let plan = kit.ext::<PlanningTokens>().into_owned();
    assert!(
        plan == PlanningTokens {
            preview: other,
            ..PlanningTokens::derive(&old)
        }
    );
    let graph = kit.ext::<GraphTokens>().into_owned();
    assert!(
        graph
            == GraphTokens {
                highlight: other,
                ..GraphTokens::derive(&old)
            }
    );
    assert!(PatternTokens::derive(&kit) == PatternTokens::derive(&old));
    assert!(DocumentTokens::derive(&kit) == DocumentTokens::derive(&old));
}

/// `TCS-007`, `TCS-020`, J2.5: series follow the accent only, notes follow the warning.
#[test]
fn tcs007_series_follow_the_accent_only() {
    let old = Kit::neutral(false);
    let before = ChartTokens::derive(&old);
    let other = Color::srgb(0x12_34_56);
    let mut kit = old.clone();
    kit.c.warning.icon = other;
    assert!(
        ChartTokens::derive(&kit)
            == ChartTokens {
                annotation: other,
                ..before.clone()
            }
    );
    let mut kit = old;
    kit.c.text_accent = other;
    let mut series = before.series;
    series[0] = other;
    assert!(ChartTokens::derive(&kit) == ChartTokens { series, ..before });
}

/// Every color of the six groups of a `Kit` that misses the contrast of its role (`TCS-006`).
pub fn shortfalls(kit: &Kit) -> Vec<String> {
    let base = kit.c.bg_base;
    let (p, g, c) = (
        kit.ext::<PatternTokens>(),
        kit.ext::<GridTokens>(),
        kit.ext::<ChartTokens>(),
    );
    let (l, d, n) = (
        kit.ext::<PlanningTokens>(),
        kit.ext::<DocumentTokens>(),
        kit.ext::<GraphTokens>(),
    );
    let text = [
        (p.section_label, base),
        (g.header_text, g.header_bg),
        (g.total_text, g.total_bg),
        (c.label, base),
        (l.label, base),
        (d.outline_text, base),
        (d.outline_current, base),
        (d.embed_error, base),
        (n.node_text, n.node_bg),
        (n.edge_label, base),
    ];
    let mut marks = vec![
        p.step_done,
        p.step_current,
        p.step_upcoming,
        p.step_error,
        p.empty_icon,
        p.error_icon,
        g.focus,
        g.pending,
        g.error,
        g.pinned_edge,
        c.axis,
        c.sequential_high,
        c.diverging_low,
        c.diverging_high,
        c.gain,
        c.loss,
        c.missing,
        c.crosshair,
        c.selection,
        c.annotation,
        l.task,
        l.summary,
        l.milestone,
        l.baseline,
        l.dependency,
        l.today,
        l.conflict,
        l.preview,
        l.pending,
        d.outline_marker,
        d.search_current,
        n.node_border,
        n.edge,
        n.highlight,
        n.error,
    ];
    marks.extend(c.series);
    let grounds = [
        g.header_bg,
        g.stripe,
        g.row_hover,
        g.selection,
        g.total_bg,
        c.background,
        l.working,
        l.non_working,
        d.search_match,
        n.node_bg,
        n.group_bg,
    ];
    let mut out = Vec::new();
    let mut least = |what: &str, i: usize, found: f32, least: f32| {
        // The last digits of the calculation are free.
        if found < least - 0.005 {
            out.push(format!("{what} {i}: {found} is below {least}"));
        }
    };
    for (i, (color, ground)) in text.into_iter().enumerate() {
        least("text", i, contrast(color, ground, base), 4.5);
    }
    for (i, color) in marks.into_iter().enumerate() {
        least("mark", i, contrast(color, base, base), 3.0);
    }
    least("open", 0, contrast(l.open, l.task, base), 3.0);
    for (i, ground) in grounds.into_iter().enumerate() {
        least(
            "text on surface",
            i,
            contrast(kit.c.text_base, ground, base),
            4.5,
        );
    }
    out
}

/// `TCS-006`, J2.1: each color has the contrast of its role, in light and dark.
#[test]
fn tcs006_each_color_has_its_contrast() {
    for kit in both() {
        assert_eq!(shortfalls(&kit), Vec::<String>::new(), "dark {}", kit.dark);
    }
}

/// `TCS-020`, J2.3: the accent, then the four colors of the appearance.
#[test]
fn tcs020_the_series_of_both_appearances() {
    for (dark, colors) in [
        (false, [0x2f7fe3, 0xd25d35, 0x33a192, 0x6244ab, 0x970e62]),
        (true, [0x4392f7, 0xd67529, 0x18aea2, 0x894acf, 0xa65570]),
    ] {
        let kit = Kit::neutral(dark);
        let series = ChartTokens::derive(&kit).series;
        for (found, expected) in series.iter().zip(colors) {
            let expected = Color::srgb(expected);
            // The accent of the catalog is rounded to 8 bits for each channel.
            assert!(
                distance(*found, expected) < 0.5,
                "{found:?} is not {expected:?}"
            );
        }
    }
}

const PROTANOPIA: [[f32; 3]; 3] = [
    [0.152_286, 1.052_583, -0.204_868],
    [0.114_503, 0.786_281, 0.099_216],
    [-0.003_882, -0.048_116, 1.051_998],
];
const DEUTERANOPIA: [[f32; 3]; 3] = [
    [0.367_322, 0.860_646, -0.227_968],
    [0.280_085, 0.672_501, 0.047_413],
    [-0.011_820, 0.042_940, 0.968_881],
];

fn seen(color: Color, by: &[[f32; 3]; 3]) -> Color {
    let of = |m: &[f32; 3]| (m[0] * color.r + m[1] * color.g + m[2] * color.b).max(0.0);
    Color {
        r: of(&by[0]),
        g: of(&by[1]),
        b: of(&by[2]),
        a: color.a,
    }
}

/// `TCS-021`, `TCS-022`, J2.4: series can be told apart, also without red or green, and from the colors of states.
#[test]
fn tcs021_series_can_be_told_apart() {
    for kit in both() {
        let series = ChartTokens::derive(&kit).series;
        for (i, a) in series.iter().enumerate() {
            for b in &series[i + 1..] {
                assert!(distance(*a, *b) >= 15.0, "{}", distance(*a, *b));
                for by in [&PROTANOPIA, &DEUTERANOPIA] {
                    let found = distance(seen(*a, by), seen(*b, by));
                    assert!(found >= 9.0, "{found}, series {i}, dark {}", kit.dark);
                }
            }
        }
    }
}

/// `TCS-022`, J2.4: no series looks like a warning, a success or an error.
#[test]
fn tcs022_series_do_not_look_like_states() {
    for kit in both() {
        for (i, color) in ChartTokens::derive(&kit).series.iter().enumerate() {
            for state in [kit.c.warning.icon, kit.c.success.icon, kit.c.danger.icon] {
                let found = distance(*color, state);
                assert!(found >= 10.0, "series {i}: {found}, dark {}", kit.dark);
            }
        }
    }
}
