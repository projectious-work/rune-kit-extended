//! Texts on drawings: readable without a box of their own.
//!
//! On a known color a text takes the ink that reads best there. Over lines and other things it gets
//! an edge of the color of the ground around its letters, as on maps.

use rune::{Color, El, el, row};
use rune_kit::Kit;

use super::design::{blend, contrast};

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
}
