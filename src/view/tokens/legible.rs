//! Texts on drawings: readable without a box of their own.
//!
//! On a known color a text takes the ink that reads best there. Over lines and other things it gets
//! an edge of the color of the ground around its letters, as on maps.

use rune::{Color, El, el, row, text};
use rune_kit::Kit;

#[cfg(feature = "charts-statistical")]
use super::chart::ChartTokens;
use super::design::{blend, contrast};
use crate::model::base::effort::Room;

/// A text of somebody that is copied whole, also where it would be too much work and is drawn shorter.
#[allow(dead_code, reason = "not every feature shows texts of others")]
pub(in crate::view) fn whole_copy(words: String, room: &Room) -> El {
    let shown = room.text(words.clone());
    let shown = (shown != words).then_some(shown);
    shortened(words, shown)
}

/// The same where it is known what is drawn in place of `words`, if they are not drawn themselves.
#[allow(dead_code, reason = "not every feature shows texts of others")]
pub(in crate::view) fn shortened(words: String, shown: Option<String>) -> El {
    let Some(shown) = shown else {
        return text(words);
    };
    let all = 0..words.len();
    text(words).replace_range(all, shown.clone()).label(shown)
}

/// The least contrast of a text (WCAG 2.2, 1.4.3).
const READABLE: f32 = 4.5;

/// How far the edge around the letters reaches, in points.
const EDGE: f32 = 1.5;

/// The ink for a text on `ground`, which itself lies on the ground of the page: a text color of the
/// Kit where it is readable, else black or white, one of which always is.
#[allow(dead_code, reason = "not every feature writes on colors")]
pub(in crate::view) fn ink_on(kit: &Kit, ground: Color) -> Color {
    let c = &kit.c;
    let ground = blend(ground, blend(c.bg_base, c.white));
    let best = |inks: [Color; 2]| {
        let [a, b] = inks;
        if contrast(a, ground) >= contrast(b, ground) {
            a
        } else {
            b
        }
    };
    let own = best([c.text_base, c.bg_base]);
    if contrast(own, ground) >= READABLE {
        own
    } else {
        best([c.white, c.black])
    }
}

/// The least contrast of the numbers in the cells of a heatmap. More than for other texts: on a
/// color of middle brightness black and white both reach 4.5 and both are tiring to read.
#[cfg(feature = "charts-statistical")]
const ON_CELLS: f32 = 6.0;

/// How much less contrast than the card a cell may have at least: with text that is readable on
/// it, and in a theme whose text is hardly readable on the card.
#[cfg(feature = "charts-statistical")]
const APART: [f32; 2] = [1.5, 1.2];

/// How far the beginning of a scale, or its middle if it has two sides, goes toward the ground.
#[cfg(feature = "charts-statistical")]
const NEAR: f32 = 0.6;

/// The nearest color that a screen shows.
#[cfg(feature = "charts-statistical")]
fn within(color: Color) -> Color {
    let [r, g, b] = [color.r, color.g, color.b].map(|c| c.clamp(0.0, 1.0));
    Color { r, g, b, ..color }
}

/// The same scales of colors, lighter or in a dark appearance deeper, so that the color of text is
/// easily read on all of them and all numbers have one ink.
#[cfg(feature = "charts-statistical")]
pub(in crate::view) fn under_words(kit: &Kit, tokens: &ChartTokens) -> ChartTokens {
    let c = &kit.c;
    let card = blend(c.bg_base, c.white);
    let dark = c.text_base.luminance() < card.luminance();
    let away = if dark { 1.0 } else { 0.0 };
    // Where text is not much stronger than that on the card itself, the cells still need room to
    // differ from the card.
    let most = contrast(c.text_base, card);
    let least = ON_CELLS.min((most / APART[0]).max(READABLE.min(most / APART[1])));
    // Only the lightness changes: mixed with white, red and blue would both turn to gray.
    let fit = |color: Color| {
        let [light, a, b, _] = blend(color, card).to_oklab();
        (0..=40u8)
            .map(|step| light + (away - light) * f32::from(step) / 40.0)
            .map(|light| within(Color::from_oklab([light, a, b, 1.0])))
            .find(|&lit| contrast(c.text_base, lit) >= least)
            .unwrap_or(card)
    };
    // Where a scale begins, it is nearer to the ground, so that its far ends stand out from there.
    let near = |color: Color| fit(blend(color, card).mix(card, NEAR));
    ChartTokens {
        sequential_low: near(tokens.sequential_low),
        sequential_high: fit(tokens.sequential_high),
        diverging_low: fit(tokens.diverging_low),
        diverging_middle: near(tokens.diverging_middle),
        diverging_high: fit(tokens.diverging_high),
        ..tokens.clone()
    }
}

/// A text in `ink` whose letters have an edge of the color `ground`. `write` gives the same text in
/// the color it is asked for; only the last one counts for the size.
#[allow(dead_code, reason = "not every feature writes over lines")]
pub(in crate::view) fn edged(ink: Color, ground: Color, write: impl Fn(Color) -> El) -> El {
    let words = write(ink);
    around(words, ground, write)
}

/// The same with a key for the text itself, so that it can be found.
#[allow(dead_code, reason = "not every feature has such labels")]
pub(in crate::view) fn edged_as(
    key: String,
    ink: Color,
    ground: Color,
    write: impl Fn(Color) -> El,
) -> El {
    let words = write(ink).key(key);
    around(words, ground, write)
}

fn around(words: El, ground: Color, write: impl Fn(Color) -> El) -> El {
    let slant = EDGE * std::f32::consts::FRAC_1_SQRT_2;
    let places = [
        [EDGE, 0.0],
        [-EDGE, 0.0],
        [0.0, EDGE],
        [0.0, -EDGE],
        [slant, slant],
        [-slant, slant],
        [slant, -slant],
        [-slant, -slant],
    ];
    let edge = places.map(|[x, y]| {
        let copy = el().absolute(x, y).w_full().h_full();
        copy.a11y_hidden().child(write(ground))
    });
    row().min_w(0.0).children(edge.to_vec()).child(words)
}

/// What is wrong with the colors below the numbers of a heatmap in this `Kit`; each theme asks.
#[cfg(all(test, feature = "charts-statistical"))]
pub(in crate::view) fn cells_hard_to_read(kit: &Kit) -> Vec<String> {
    let own = kit.ext::<ChartTokens>();
    let t = under_words(kit, &own);
    let card = blend(kit.c.bg_base, kit.c.white);
    let least = ON_CELLS.min((contrast(kit.c.text_base, card) / APART[0]).max(READABLE));
    // A theme of one color has no two for the sides; there the numbers have their signs.
    let [low, high] = [own.diverging_low, own.diverging_high].map(|c| c.to_oklab());
    let angle = (low[1] * high[1] + low[2] * high[2])
        / (low[1].hypot(low[2]) * high[1].hypot(high[2])).max(0.001);
    let sides = [
        (t.sequential_low, t.sequential_high),
        (t.diverging_low, t.diverging_middle),
        (t.diverging_middle, t.diverging_high),
        (t.diverging_low, t.diverging_high),
    ];
    let of = if angle < 0.9 && low[1].hypot(low[2]) > 0.05 {
        4
    } else {
        3
    };
    let mut wrong = Vec::new();
    for (side, (from, to)) in sides.into_iter().take(of).enumerate() {
        let (a, b) = (from.to_oklab(), to.to_oklab());
        let far = (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt();
        let read = (0..=10_u8)
            .map(|step| from.mix(to, f32::from(step) / 10.0))
            .map(|cell| contrast(kit.c.text_base, cell))
            .fold(f32::INFINITY, f32::min);
        if read < least - 0.01 || far < 0.06 {
            wrong.push(format!("{side}: {read:.2} of {least:.2}, {far:.3} apart"));
        }
    }
    wrong
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ple049_a_text_is_readable_on_every_color() {
        for kit in [Kit::neutral(false), Kit::neutral(true)] {
            let steps = [0.0_f32, 0.05, 0.15, 0.2, 0.3, 0.5, 0.8, 1.0];
            for r in steps {
                for g in steps {
                    for b in steps {
                        for a in [0.3, 1.0] {
                            let ground = Color { r, g, b, a };
                            let below = blend(ground, blend(kit.c.bg_base, kit.c.white));
                            let ink = ink_on(&kit, ground);
                            assert!(contrast(ink, below) >= 4.5, "{ground:?}");
                        }
                    }
                }
            }
        }
    }

    #[cfg(feature = "charts-statistical")]
    #[test]
    fn sta033_the_ink_of_text_is_easily_read_on_every_cell() {
        for kit in [Kit::neutral(false), Kit::neutral(true)] {
            assert_eq!(cells_hard_to_read(&kit), Vec::<String>::new());
        }
    }
}
