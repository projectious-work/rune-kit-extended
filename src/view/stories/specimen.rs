//! One specimen for each token group: every field with its name and its value.

use crate::view::tokens::Readable;
use rune::{Color, El, col, el, row, text};
use rune_kit::Kit;

use super::Story;
use crate::view::tokens::{caption, measures};

/// The longest bar of a size, in points.
const LONGEST: f32 = 200.0;
/// The side of a swatch, in points.
const SWATCH: f32 = 20.0;

/// The value of a field as the specimen shows it.
enum Value {
    Color(Color),
    #[cfg(any(feature = "charts-core", feature = "planning"))]
    Colors(Vec<Color>),
    Size(f32),
}

fn swatch(kit: &Kit, key: String, color: Color) -> El {
    el().key(key)
        .size(SWATCH, SWATCH)
        .fill(color)
        .border(measures(kit).shape.line, kit.c.border_base)
}

fn line(kit: &Kit, story: &str, field: &str, value: Value) -> El {
    let key = format!("{story}/{field}");
    let name = text(field)
        .readable(kit)
        .font(caption(kit))
        .color(kit.c.text_base)
        .single_line()
        .w(130.0);
    let line = row()
        .key(key.clone())
        .gap(measures(kit).space.related)
        .items_center()
        .child(name);
    match value {
        Value::Color(c) => line.child(swatch(kit, format!("{key}/swatch"), c)),
        #[cfg(any(feature = "charts-core", feature = "planning"))]
        Value::Colors(all) => all.into_iter().enumerate().fold(line, |line, (i, c)| {
            line.child(swatch(kit, format!("{key}/swatch-{i}"), c))
        }),
        Value::Size(size) => line.child(
            el().key(format!("{key}/bar"))
                .size(size.clamp(0.0, LONGEST), 4.0)
                .fill(kit.c.icon_base),
        ),
    }
}

fn specimen(kit: &Kit, story: &str, name: &str, fields: Vec<(&str, Value)>) -> El {
    let rows = fields
        .into_iter()
        .map(|(field, value)| line(kit, story, field, value));
    col()
        .key(story.to_owned())
        .role("group")
        .label(name.to_owned())
        .padding(measures(kit).space.page)
        .gap(measures(kit).space.related)
        .fill(kit.c.bg_base)
        .children(rows)
}

/// The specimens of the token groups that are compiled.
pub(super) fn stories() -> Vec<Story> {
    vec![
        #[cfg(feature = "patterns")]
        Story {
            id: "tokens.patterns.default",
            component: "PatternTokens",
            variant: "default",
            states: &["neutral"],
            feature: "patterns",
            fixture: "the fields of the group",
            seed: 0,
            controls: &[],
            expected: &[("group", "PatternTokens")],
            build: patterns,
        },
        #[cfg(feature = "data-grid")]
        Story {
            id: "tokens.grid.default",
            component: "GridTokens",
            variant: "default",
            states: &["neutral"],
            feature: "data-grid",
            fixture: "the fields of the group",
            seed: 0,
            controls: &[],
            expected: &[("group", "GridTokens")],
            build: grid,
        },
        #[cfg(any(feature = "charts-core", feature = "planning"))]
        Story {
            id: "tokens.chart.default",
            component: "ChartTokens",
            variant: "default",
            states: &["neutral"],
            feature: if cfg!(feature = "charts-core") {
                "charts-core"
            } else {
                "planning"
            },
            fixture: "the fields of the group",
            seed: 0,
            controls: &[],
            expected: &[("group", "ChartTokens")],
            build: chart,
        },
        #[cfg(any(feature = "charts-core", feature = "planning"))]
        Story {
            id: "tokens.planning.default",
            component: "PlanningTokens",
            variant: "default",
            states: &["neutral"],
            feature: if cfg!(feature = "planning") {
                "planning"
            } else {
                "charts-core"
            },
            fixture: "the fields of the group",
            seed: 0,
            controls: &[],
            expected: &[("group", "PlanningTokens")],
            build: planning,
        },
        #[cfg(feature = "document-view")]
        Story {
            id: "tokens.document.default",
            component: "DocumentTokens",
            variant: "default",
            states: &["neutral"],
            feature: "document-view",
            fixture: "the fields of the group",
            seed: 0,
            controls: &[],
            expected: &[("group", "DocumentTokens")],
            build: document,
        },
        #[cfg(feature = "diagrams")]
        Story {
            id: "tokens.graph.default",
            component: "GraphTokens",
            variant: "default",
            states: &["neutral"],
            feature: "diagrams",
            fixture: "the fields of the group",
            seed: 0,
            controls: &[],
            expected: &[("group", "GraphTokens")],
            build: graph,
        },
    ]
}

#[cfg(feature = "patterns")]
fn patterns(kit: &Kit) -> El {
    let t = kit.ext::<crate::view::tokens::PatternTokens>();
    specimen(
        kit,
        "tokens.patterns.default",
        "PatternTokens",
        vec![
            ("section_label", Value::Color(t.section_label)),
            ("step_done", Value::Color(t.step_done)),
            ("step_current", Value::Color(t.step_current)),
            ("step_upcoming", Value::Color(t.step_upcoming)),
            ("step_error", Value::Color(t.step_error)),
            ("empty_icon", Value::Color(t.empty_icon)),
            ("error_icon", Value::Color(t.error_icon)),
            ("label_width", Value::Size(t.label_width)),
        ],
    )
}

#[cfg(feature = "data-grid")]
fn grid(kit: &Kit) -> El {
    let t = kit.ext::<crate::view::tokens::GridTokens>();
    specimen(
        kit,
        "tokens.grid.default",
        "GridTokens",
        vec![
            ("header_bg", Value::Color(t.header_bg)),
            ("header_text", Value::Color(t.header_text)),
            ("line", Value::Color(t.line)),
            ("stripe", Value::Color(t.stripe)),
            ("row_hover", Value::Color(t.row_hover)),
            ("selection", Value::Color(t.selection)),
            ("focus", Value::Color(t.focus)),
            ("pending", Value::Color(t.pending)),
            ("error", Value::Color(t.error)),
            ("pinned_edge", Value::Color(t.pinned_edge)),
            ("total_bg", Value::Color(t.total_bg)),
            ("total_text", Value::Color(t.total_text)),
            ("row_height", Value::Size(t.row_height)),
        ],
    )
}

#[cfg(any(feature = "charts-core", feature = "planning"))]
fn chart(kit: &Kit) -> El {
    let t = kit.ext::<crate::view::tokens::ChartTokens>();
    specimen(
        kit,
        "tokens.chart.default",
        "ChartTokens",
        vec![
            ("background", Value::Color(t.background)),
            ("axis", Value::Color(t.axis)),
            ("grid_line", Value::Color(t.grid_line)),
            ("label", Value::Color(t.label)),
            ("series", Value::Colors(t.series.to_vec())),
            ("sequential_low", Value::Color(t.sequential_low)),
            ("sequential_high", Value::Color(t.sequential_high)),
            ("diverging_low", Value::Color(t.diverging_low)),
            ("diverging_middle", Value::Color(t.diverging_middle)),
            ("diverging_high", Value::Color(t.diverging_high)),
            ("gain", Value::Color(t.gain)),
            ("loss", Value::Color(t.loss)),
            ("missing", Value::Color(t.missing)),
            ("crosshair", Value::Color(t.crosshair)),
            ("selection", Value::Color(t.selection)),
            ("annotation", Value::Color(t.annotation)),
            ("guide_width", Value::Size(t.guide_width)),
            ("axis_width", Value::Size(t.axis_width)),
            ("outline_width", Value::Size(t.outline_width)),
            ("line_width", Value::Size(t.line_width)),
            ("strong_width", Value::Size(t.strong_width)),
            ("marker_size", Value::Size(t.marker_size)),
            ("area_share", Value::Size(t.area_share)),
        ],
    )
}

#[cfg(any(feature = "charts-core", feature = "planning"))]
fn planning(kit: &Kit) -> El {
    let t = kit.ext::<crate::view::tokens::PlanningTokens>();
    specimen(
        kit,
        "tokens.planning.default",
        "PlanningTokens",
        vec![
            ("working", Value::Color(t.working)),
            ("non_working", Value::Color(t.non_working)),
            ("label", Value::Color(t.label)),
            ("task", Value::Color(t.task)),
            ("summary", Value::Color(t.summary)),
            ("milestone", Value::Color(t.milestone)),
            ("baseline", Value::Color(t.baseline)),
            ("open", Value::Color(t.open)),
            ("dependency", Value::Color(t.dependency)),
            ("today", Value::Color(t.today)),
            ("conflict", Value::Color(t.conflict)),
            ("preview", Value::Color(t.preview)),
            ("pending", Value::Color(t.pending)),
            ("bar_height", Value::Size(t.bar_height)),
        ],
    )
}

#[cfg(feature = "document-view")]
fn document(kit: &Kit) -> El {
    let t = kit.ext::<crate::view::tokens::DocumentTokens>();
    specimen(
        kit,
        "tokens.document.default",
        "DocumentTokens",
        vec![
            ("outline_text", Value::Color(t.outline_text)),
            ("outline_current", Value::Color(t.outline_current)),
            ("outline_marker", Value::Color(t.outline_marker)),
            ("search_match", Value::Color(t.search_match)),
            ("search_current", Value::Color(t.search_current)),
            ("embed_frame", Value::Color(t.embed_frame)),
            ("embed_error", Value::Color(t.embed_error)),
            ("content_width", Value::Size(t.content_width)),
        ],
    )
}

#[cfg(feature = "diagrams")]
fn graph(kit: &Kit) -> El {
    let t = kit.ext::<crate::view::tokens::GraphTokens>();
    specimen(
        kit,
        "tokens.graph.default",
        "GraphTokens",
        vec![
            ("node_bg", Value::Color(t.node_bg)),
            ("node_border", Value::Color(t.node_border)),
            ("node_text", Value::Color(t.node_text)),
            ("edge", Value::Color(t.edge)),
            ("edge_label", Value::Color(t.edge_label)),
            ("group_bg", Value::Color(t.group_bg)),
            ("highlight", Value::Color(t.highlight)),
            ("error", Value::Color(t.error)),
            ("edge_width", Value::Size(t.edge_width)),
            ("edge_strong", Value::Size(t.edge_strong)),
        ],
    )
}
