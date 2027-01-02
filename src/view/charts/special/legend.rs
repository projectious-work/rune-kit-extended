//! The legend: what the signs mean, which series are drawn, and the ends of a scale of colors.

use crate::view::tokens::Readable;
use rune::{Color, El, Tx, el, row, text};
use rune_kit::Kit;

use super::input::Link;
use super::kind::{Entry, Sign, looks};
use super::sheet::{Inks, Paint};
use super::state::SpecialState;
use crate::model::base::effort;
use crate::model::plot::{MarkerShape, StrokePattern};
use crate::view::charts::parts::entry as toggle;
use crate::view::charts::texts::Texts;
use crate::view::messages::{Messages, SpecialMessages};
use crate::view::render::{Figure, figures};
use crate::view::tokens::{ChartTokens, caption, measures};

/// The width and height of a sign.
const SIGN: [f32; 2] = [18.0, 12.0];
/// The number of colors by which the legend shows a scale.
const RAMP: usize = 9;

fn drawing(sign: Sign, shown: bool, inks: &Inks, kit: &Kit) -> Vec<Figure> {
    let [wide, high] = SIGN;
    let middle = [wide / 2.0, high / 2.0];
    let strong = kit.ext::<ChartTokens>().line_width;
    let ink = |paint| inks.color(if shown { paint } else { Paint::Axis });
    let marker = |n: usize| Figure::Sign(middle, high * 0.6, looks(n).1, ink(Paint::Series(n)));
    match sign {
        Sign::Line(n) => {
            let line = vec![[0.0, middle[1]], [wide, middle[1]]];
            vec![
                Figure::Line(line, strong, looks(n).0, ink(Paint::Series(n))),
                marker(n),
            ]
        }
        Sign::Course(n) => {
            let line = vec![[0.0, middle[1]], [wide, middle[1]]];
            vec![Figure::Line(
                line,
                strong,
                looks(n).0,
                ink(Paint::Series(n)),
            )]
        }
        Sign::Marker(n) => vec![marker(n)],
        Sign::Area(paint) => {
            let area = [middle[0] - high / 2.0, 0.0, high, high];
            let mut out = vec![Figure::Rect(area, ink(paint))];
            if let Paint::Soft(n) | Paint::Half(n) = paint {
                let edge = [area[0], 0.0, strong, high];
                out.push(Figure::Rect(edge, ink(Paint::Series(n))));
            }
            out
        }
        Sign::Tick => {
            let line = vec![[middle[0], 0.0], [middle[0], high]];
            vec![Figure::Line(
                line,
                strong,
                StrokePattern::Solid,
                ink(Paint::Text),
            )]
        }
        Sign::Heat => {
            let part = |i: u8| {
                let from = wide * f32::from(i) / 3.0;
                let line = vec![[from, middle[1]], [from + wide / 3.0, middle[1]]];
                let color = ink(Paint::Heat(f32::from(i) / 2.0));
                Figure::Line(line, strong, StrokePattern::Solid, color)
            };
            (0..3).map(part).collect()
        }
        Sign::Ring => vec![
            Figure::Sign(
                middle,
                high * 0.8,
                MarkerShape::Circle,
                ink(Paint::Series(0)),
            ),
            Figure::Sign(middle, high * 0.5, MarkerShape::Circle, ink(Paint::Ground)),
        ],
    }
}

fn label(kit: &Kit, words: &str) -> El {
    text(effort::name(words).into_owned())
        .readable(kit)
        .font(caption(kit))
        .color(kit.c.text_muted)
        .single_line()
}

/// A scale of colors between the words of its ends.
fn ramp(key: &str, [low, high]: [String; 2], colors: Vec<Color>, kit: &Kit) -> El {
    let steps = colors
        .into_iter()
        .map(|color| el().grow(1.0).min_w(0.0).h(SIGN[1]).fill(color));
    row()
        .key(format!("{key}/legend/scale"))
        .max_w_full()
        .items_center()
        .gap(measures(kit).space.control)
        .child(label(kit, &low))
        // On a phone the colors get narrower, so that the words of both ends are whole.
        .child(
            row()
                .w(SIGN[0] * RAMP as f32)
                .shrink()
                .min_w(0.0)
                .children(steps.collect::<Vec<_>>()),
        )
        .child(label(kit, &high))
}

/// The legend; `None` for a chart that needs none.
pub(super) fn legend<S: 'static>(
    link: &Link<S>,
    state: &SpecialState,
    kit: &Kit,
    live: bool,
) -> Option<El> {
    let texts = Texts::<SpecialMessages>::of(kit);
    let look = state.look(&texts);
    let entries = state.kind().legend(&look);
    let ends = state.kind().ramp(&look.words);
    // One series has the name of the chart already.
    let one = entries.len() == 1 && entries[0].series.is_some();
    let entries = if one { Vec::new() } else { entries };
    if entries.is_empty() && ends.is_none() {
        return None;
    }
    let inks = Inks::of(kit);
    let space = measures(kit).space;
    let entry = |(i, entry): (usize, Entry)| {
        let shown = entry.series.as_ref().is_none_or(|(at, _)| look.shows(*at));
        let key = format!("{}/legend/{i}", state.key);
        let sign = el().size(SIGN[0], SIGN[1]).shrink().child(figures(
            format!("{key}/sign"),
            drawing(entry.sign, shown, &inks, kit),
        ));
        let Some((_, id)) = entry.series else {
            return row()
                .key(key)
                .items_center()
                .gap(space.control)
                .child(sign)
                .child(label(kit, &entry.words));
        };
        let link = link.clone();
        let press = move |s: &mut S, tx: &mut Tx| {
            link.toggle_series(s, &id, tx);
        };
        toggle(kit, key, sign, &entry.words, [shown, live], press)
    };
    let color = |i: usize| {
        let share = i as f32 / (RAMP - 1) as f32;
        inks.color(state.kind().ramp_paint(share, &look))
    };
    let shown: Vec<El> = entries.into_iter().enumerate().map(entry).collect();
    let legend = row()
        .key(format!("{}/legend", state.key))
        .role("group")
        .label(kit.ext::<Messages>().chart_legend.clone())
        .flex_wrap()
        .items_center()
        .gap(space.group)
        .children(shown)
        .children(ends.map(|ends| ramp(&state.key, ends, (0..RAMP).map(color).collect(), kit)));
    Some(legend)
}
