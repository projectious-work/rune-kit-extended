//! How a colour looks that mixes with what lies below it. The colours below are known, so that the
//! area is cut where they change and each part gets the colour that comes out.

use rune_kit_extended_tex::drawing::{Mixing, Transform, transformed};

use super::cut::Region;
use super::mask::light;
use super::outline::{area, covered};
use super::sheet::Mark;

/// The most things below that an area is compared with.
const MOST_BELOW: usize = 600;

type Color = [f32; 3];

/// The colour of `above` on `below`, as the PDF reference calculates it.
pub(super) fn mix(mixing: Mixing, below: Color, above: Color) -> Color {
    let multiply = |b: f32, s: f32| b * s;
    let screen = |b: f32, s: f32| b + s - b * s;
    let hard = |b: f32, s: f32| {
        if s <= 0.5 {
            multiply(b, 2.0 * s)
        } else {
            screen(b, 2.0 * s - 1.0)
        }
    };
    let each = |f: &dyn Fn(f32, f32) -> f32| [0, 1, 2].map(|i| f(below[i], above[i]));
    match mixing {
        Mixing::Normal => above,
        Mixing::Multiply => each(&multiply),
        Mixing::Screen => each(&screen),
        Mixing::Overlay => each(&|b, s| hard(s, b)),
        Mixing::Darken => each(&f32::min),
        Mixing::Lighten => each(&f32::max),
        Mixing::ColorDodge => each(&|b, s| {
            if b <= 0.0 {
                0.0
            } else if s >= 1.0 {
                1.0
            } else {
                (b / (1.0 - s)).min(1.0)
            }
        }),
        Mixing::ColorBurn => each(&|b, s| {
            if b >= 1.0 {
                1.0
            } else if s <= 0.0 {
                0.0
            } else {
                1.0 - ((1.0 - b) / s).min(1.0)
            }
        }),
        Mixing::HardLight => each(&hard),
        Mixing::SoftLight => each(&|b, s| {
            if s <= 0.5 {
                b - (1.0 - 2.0 * s) * b * (1.0 - b)
            } else {
                let d = if b <= 0.25 {
                    ((16.0 * b - 12.0) * b + 4.0) * b
                } else {
                    b.sqrt()
                };
                b + (2.0 * s - 1.0) * (d - b)
            }
        }),
        Mixing::Difference => each(&|b, s| (b - s).abs()),
        Mixing::Exclusion => each(&|b, s| b + s - 2.0 * b * s),
        Mixing::Hue => with_light(with_span(above, span(below)), light(below)),
        Mixing::Saturation => with_light(with_span(below, span(above)), light(below)),
        Mixing::Color => with_light(above, light(below)),
        Mixing::Luminosity => with_light(below, light(above)),
    }
}

fn ends(c: Color) -> [f32; 2] {
    [
        c.iter().copied().fold(1.0, f32::min),
        c.iter().copied().fold(0.0, f32::max),
    ]
}

/// How far the strongest and the weakest part are from each other.
fn span(c: Color) -> f32 {
    let [low, high] = ends(c);
    high - low
}

fn with_span(c: Color, span: f32) -> Color {
    let [low, high] = ends(c);
    if high - low <= 0.0 {
        return [0.0; 3];
    }
    c.map(|n| (n - low) / (high - low) * span)
}

fn with_light(c: Color, wanted: f32) -> Color {
    let by = wanted - light(c);
    let c = c.map(|n| n + by);
    let low = c.iter().copied().fold(f32::MAX, f32::min);
    let high = c.iter().copied().fold(f32::MIN, f32::max);
    let l = light(c);
    c.map(|n| {
        let n = if low < 0.0 {
            l + (n - l) * l / (l - low).max(1e-6)
        } else {
            n
        };
        if high > 1.0 {
            l + (n - l) * (1.0 - l) / (high - l).max(1e-6)
        } else {
            n
        }
    })
}

/// The area of a mark and its colour on white.
fn below(mark: &Mark) -> Option<(Region, Color)> {
    let on_white = |[r, g, b, a]: [f32; 4]| [r, g, b].map(|n| 1.0 - a + a * n);
    Some(match mark {
        Mark::Letter {
            outline,
            shape: [a, b, c, d],
            at: [x, y],
            color,
            ..
        } => {
            let path = transformed(outline, &Transform([*a, *b, *c, *d, *x, *y]));
            (area(&path, &Transform::SAME, false), on_white(*color))
        }
        Mark::Area {
            path,
            even_odd,
            color,
        } => (area(path, &Transform::SAME, *even_odd), on_white(*color)),
        Mark::Blend {
            path,
            even_odd,
            stops,
            ..
        } => {
            let middle = stops.get(stops.len() / 2)?;
            (area(path, &Transform::SAME, *even_odd), on_white(middle.1))
        }
        Mark::Line { path, pen, color } => {
            let mut pen = pen.clone();
            pen.width = pen.width.max(0.2);
            (covered(path, &pen), on_white(*color))
        }
        Mark::Picture { .. } => return None,
    })
}

/// The parts of an area with the colours that `color` gets there, on white paper with these marks.
pub(super) fn mixed(
    region: &Region,
    color: Color,
    mixing: Mixing,
    marks: &[Mark],
) -> Vec<(Region, Color)> {
    let mut out = Vec::new();
    let mut rest = region.clone();
    for mark in marks.iter().rev().take(MOST_BELOW) {
        let Some([l, t, r, b]) = rest.bounds() else {
            return out;
        };
        let Some((own, under)) = below(mark) else {
            continue;
        };
        let is_near = own
            .bounds()
            .is_some_and(|o| o[0] < r && l < o[2] && o[1] < b && t < o[3]);
        if !is_near {
            continue;
        }
        let part = rest.within(&own);
        if part.parts.is_empty() {
            continue;
        }
        let Some(left) = rest.without(&own) else {
            break;
        };
        out.push((part, mix(mixing, under, color)));
        rest = left;
    }
    if !rest.parts.is_empty() {
        out.push((rest, mix(mixing, [1.0; 3], color)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{Mixing, mix};

    #[test]
    fn colors_mix_as_in_pdf() {
        let (cyan, yellow) = ([0.0, 1.0, 1.0], [1.0, 1.0, 0.0]);
        assert_eq!(mix(Mixing::Multiply, cyan, yellow), [0.0, 1.0, 0.0]);
        assert_eq!(mix(Mixing::Screen, cyan, yellow), [1.0; 3]);
        assert_eq!(mix(Mixing::Difference, cyan, yellow), [1.0, 0.0, 1.0]);
        let gray = mix(Mixing::Color, [1.0, 0.0, 0.0], [0.5; 3]);
        assert!(gray.iter().all(|n| (n - 0.3).abs() < 1e-5));
        for mixing in [Mixing::Hue, Mixing::Saturation, Mixing::Luminosity] {
            let c = mix(mixing, [0.9, 0.2, 0.1], [0.1, 0.9, 0.9]);
            assert!(c.iter().all(|n| (-1e-5..=1.00001).contains(n)), "{c:?}");
        }
    }
}
