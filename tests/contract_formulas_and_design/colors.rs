//! Measures of colors that several contracts of this package share.

use rune_kit_extended::rune::Color;

/// The part of linear light as its encoded value in sRGB.
fn encoded(v: f32) -> f32 {
    if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

fn linear(v: f32) -> f32 {
    if v <= 0.040_45 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

/// A translucent color over a full one, blended in encoded sRGB.
pub fn over(top: Color, bottom: Color) -> Color {
    let blend = |t: f32, b: f32| linear(encoded(t) * top.a + encoded(b) * (1.0 - top.a));
    Color {
        r: blend(top.r, bottom.r),
        g: blend(top.g, bottom.g),
        b: blend(top.b, bottom.b),
        a: 1.0,
    }
}

/// The relative luminance of WCAG 2.2. The colors of Rune are linear already.
pub fn luminance(c: Color) -> f32 {
    0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b
}

/// The contrast of two full colors.
pub fn ratio(a: Color, b: Color) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The contrast of a color on a ground, which stands on `base`.
pub fn contrast(color: Color, ground: Color, base: Color) -> f32 {
    let ground = over(ground, base);
    ratio(over(color, ground), ground)
}

/// Whether two colors are the same, but for the last digits of the calculation.
pub fn near(a: Color, b: Color) -> bool {
    let all = [(a.r, b.r), (a.g, b.g), (a.b, b.b), (a.a, b.a)];
    all.iter().all(|(x, y)| (x - y).abs() < 0.000_5)
}

/// 100 times the distance of two colors in `OKLab`.
pub fn distance(a: Color, b: Color) -> f32 {
    let (a, b) = (a.to_oklab(), b.to_oklab());
    let sum: f32 = (0..3).map(|i| (a[i] - b[i]).powi(2)).sum();
    100.0 * sum.sqrt()
}
