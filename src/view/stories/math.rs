//! The stories of formulas (`math-typesetting@v1`).

use rune::El;
use rune_kit::Kit;

use super::{Story, page};
use crate::view::math::{story_formula, story_text};

fn formula(kit: &Kit) -> El {
    page(kit, story_formula(kit))
}

fn text(kit: &Kit) -> El {
    page(kit, story_text(kit))
}

const fn story(id: &'static str, component: &'static str, build: fn(&Kit) -> El) -> Story {
    Story {
        id,
        component,
        variant: "",
        states: &[],
        feature: "math",
        fixture: "fixed formulas",
        seed: 0,
        controls: &[],
        expected: &[],
        build,
    }
}

pub(super) fn stories() -> Vec<Story> {
    vec![
        Story {
            variant: "display",
            states: &["fraction", "root", "sum", "matrix"],
            expected: &[(
                "image",
                "x equals fraction minus b plus or minus square root of b squared minus 4 a c end root over 2 a end fraction",
            )],
            ..story("math.formula.display", "MathView", formula)
        },
        Story {
            variant: "text",
            expected: &[(
                "label",
                "For a is not equal to 0 the equation a x squared plus b x plus c equals 0 has two roots, x sub 1 and x sub 2. This one stays as it is written: $\\frac{1$.",
            )],
            states: &["on the baseline", "not readable"],
            ..story("math.line.text", "math_line", text)
        },
    ]
}
