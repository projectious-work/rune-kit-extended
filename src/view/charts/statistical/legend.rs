//! The legend: what the shapes mean, and the color scale of a heatmap with its ends
//! (`STA-032`, `STA-042`).

use crate::view::tokens::Readable;
use rune::{El, el, row, text};
use rune_kit::Kit;

use super::draw::{color, gap_sign, outline, segment};
use super::state::StatisticalState;
use super::text::Words;
use crate::model::chart::{ColorScale, Figures, Reading, StatData};
use crate::model::plot::{MarkerShape, PaintRole, Primitive};
use crate::view::charts::parts::stripes;
use crate::view::messages::fill;
use crate::view::render::swatch;
use crate::view::tokens::{ChartTokens, caption, measures, under_words};

/// The width and height of a sign.
const SIGN: [f32; 2] = [16.0, 12.0];
/// The number of colors by which the legend shows a scale.
const RAMP: usize = 9;

fn label(kit: &Kit, words: String) -> El {
    text(words)
        .readable(kit)
        .font(caption(kit))
        .color(kit.c.text_muted)
        .single_line()
}

fn entry(kit: &Kit, sign: &[Primitive], words: &str) -> El {
    row()
        .items_center()
        .gap(measures(kit).space.control)
        .child(swatch(kit, SIGN, sign))
        .child(label(kit, words.to_string()))
}

fn whole() -> [f32; 4] {
    [0.0, 0.0, SIGN[0], SIGN[1]]
}

fn line(role: PaintRole, width: f32) -> Primitive {
    segment([0.0, SIGN[1] / 2.0], [SIGN[0], SIGN[1] / 2.0], width, role)
}

fn square(role: PaintRole) -> Primitive {
    Primitive::Rect {
        rect: whole(),
        role,
    }
}

fn ramp(kit: &Kit, words: &Words<'_>, state: &StatisticalState) -> Option<El> {
    let (Figures::Heatmap(h), StatData::Heatmap(map)) = (state.figures(), state.spec().data())
    else {
        return None;
    };
    let (low, high) = h.ends(map.scale)?;
    let tokens = under_words(kit, &kit.ext::<ChartTokens>());
    let diverging = map.scale != ColorScale::Sequential;
    let steps = (0..RAMP).map(|i| {
        let share = i as f64 / (RAMP - 1) as f64;
        el().w(SIGN[0])
            .h(SIGN[1])
            .fill(color(&tokens, diverging, share))
    });
    let colors = row().children(steps.collect::<Vec<_>>());
    let mut ramp = row()
        .key(format!("{}/legend/scale", state.key))
        .items_center()
        .gap(measures(kit).space.control)
        .child(label(kit, words.value(low)))
        .child(colors)
        .child(label(kit, words.value(high)));
    if let ColorScale::Diverging { middle } = map.scale {
        let value = words.value(middle);
        let middle = fill(&words.messages.stat_legend_middle, &[("value", &value)]);
        ramp = ramp.child(label(kit, middle));
    }
    Some(ramp)
}

/// The signs of values that are not there, where a chart has such.
fn gaps(kit: &Kit, words: &Words<'_>, state: &StatisticalState) -> Vec<El> {
    let (missing, not_finite) = match state.figures() {
        Figures::Heatmap(h) => (h.missing, h.not_finite),
        Figures::Waterfall(w) => (w.missing, w.not_finite),
        Figures::Pareto(p) => {
            let of = |why| p.left_out.iter().filter(|l| l.1 == why).count();
            (of(Reading::Missing), of(Reading::NotFinite))
        }
        _ => (0, 0),
    };
    let m = words.messages;
    [
        (missing, Reading::Missing, &m.stat_legend_missing),
        (not_finite, Reading::NotFinite, &m.stat_legend_not_finite),
    ]
    .into_iter()
    .filter(|(count, ..)| *count > 0)
    .map(|(_, reading, words)| entry(kit, &gap_sign(whole(), reading), words))
    .collect()
}

/// The entries of the kind of chart.
fn shapes(kit: &Kit, words: &Words<'_>, state: &StatisticalState) -> Vec<El> {
    let m = words.messages;
    let ring = |size, role| Primitive::Marker {
        at: [SIGN[0] / 2.0, SIGN[1] / 2.0],
        size,
        shape: MarkerShape::Circle,
        role,
    };
    match state.figures() {
        Figures::Histogram(_) | Figures::Heatmap(_) => Vec::new(),
        Figures::Boxes(_) => {
            let middle = SIGN[0] / 2.0;
            let whisker = [
                segment([middle, 0.0], [middle, SIGN[1]], 1.5, PaintRole::Series(0)),
                segment([4.0, 1.0], [12.0, 1.0], 1.5, PaintRole::Series(0)),
            ];
            let outlier = [
                ring(9.0, PaintRole::Series(0)),
                ring(5.0, PaintRole::Background),
            ];
            vec![
                entry(
                    kit,
                    &outline(whole(), 1.5, PaintRole::Series(0)),
                    &m.stat_legend_box,
                ),
                entry(
                    kit,
                    &[line(PaintRole::Series(0), 3.0)],
                    &m.stat_legend_median,
                ),
                entry(kit, &whisker, &m.stat_legend_whisker),
                entry(kit, &outlier, &m.stat_legend_outlier),
            ]
        }
        Figures::Waterfall(_) => {
            let mut fall = stripes(whole(), PaintRole::Loss);
            fall.extend(outline(whole(), 1.5, PaintRole::Loss));
            vec![
                entry(
                    kit,
                    &outline(whole(), 2.0, PaintRole::Gain),
                    &m.stat_legend_rise,
                ),
                entry(kit, &fall, &m.stat_legend_fall),
                entry(kit, &[square(PaintRole::Series(0))], &m.stat_legend_total),
            ]
        }
        Figures::Pareto(_) => {
            let diamond = Primitive::Marker {
                at: [SIGN[0] / 2.0, SIGN[1] / 2.0],
                size: 7.0,
                shape: MarkerShape::Diamond,
                role: PaintRole::Series(1),
            };
            vec![
                entry(kit, &[square(PaintRole::Series(0))], &m.stat_legend_bar),
                entry(
                    kit,
                    &[line(PaintRole::Series(1), 2.0), diamond],
                    &m.stat_legend_line,
                ),
            ]
        }
    }
}

/// The legend; `None` for a chart that needs none.
pub(super) fn legend(state: &StatisticalState, kit: &Kit, words: &Words<'_>) -> Option<El> {
    let mut entries = shapes(kit, words, state);
    entries.extend(ramp(kit, words, state));
    entries.extend(gaps(kit, words, state));
    if entries.is_empty() {
        return None;
    }
    let legend = row()
        .key(format!("{}/legend", state.key))
        .role("group")
        .label(words.messages.stat_legend.clone())
        .flex_wrap()
        .gap(measures(kit).space.group)
        .children(entries);
    Some(legend)
}
