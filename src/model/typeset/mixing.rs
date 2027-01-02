//! How a colour looks that mixes with what lies below it.

use rune_kit_extended_tex::drawing::Mixing;

type Color = [f32; 3];

/// How light a colour looks, from 0 to 1.
pub(super) fn light([r, g, b]: [f32; 3]) -> f32 {
    0.3 * r + 0.59 * g + 0.11 * b
}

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
