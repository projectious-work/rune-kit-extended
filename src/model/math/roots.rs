//! Roots over something tall. RaTeX has signs of a root up to three times the size of the letters
//! and draws the largest one over whatever is taller, so that its foot ends too high. Here such a
//! root gets a stem that is as long as it has to be.

use ratex_layout::LayoutBox;
use ratex_layout::layout_box::{BoxContent, VBoxChildKind};
use ratex_types::{Color, DisplayItem};

use super::MathStep;

/// The height of the largest sign, in the size of the letters.
const LARGEST: f64 = 3.0;

/// The outline of the sign from its foot upwards: how far from the left, and how far above the
/// foot. The stem goes up to the line over the root.
const FOOT: [[f64; 2]; 6] = [
    [0.74, 0.0],
    [0.695, 0.0],
    [0.285, 1.15],
    [0.195, 0.98],
    [0.17, 1.005],
    [0.33, 1.33],
];
/// Where the inner edge of the stem begins.
const INNER: [f64; 2] = [0.70, 0.2];
/// How thick the line over the root is. The sign carries it from the stem to the root.
const LINE: f64 = 0.04;

fn children(tree: &mut LayoutBox) -> Vec<&mut LayoutBox> {
    match &mut tree.content {
        BoxContent::HBox(boxes) => boxes.iter_mut().collect(),
        BoxContent::VBox(boxes) => (boxes.iter_mut())
            .filter_map(|child| match &mut child.kind {
                VBoxChildKind::Box(body) => Some(&mut **body),
                VBoxChildKind::Kern(_) => None,
            })
            .collect(),
        BoxContent::Fraction { numer, denom, .. } => vec![numer, denom],
        BoxContent::SupSub { base, sup, sub, .. } | BoxContent::OpLimits { base, sup, sub, .. } => {
            let scripts = [sup, sub].into_iter().flatten();
            [base]
                .into_iter()
                .chain(scripts)
                .map(|b| &mut **b)
                .collect()
        }
        BoxContent::Radical { body, index, .. } => {
            let parts = [body].into_iter().chain(index);
            parts.map(|b| &mut **b).collect()
        }
        BoxContent::Accent { base, accent, .. } => vec![base, accent],
        BoxContent::LeftRight { left, right, inner } => vec![left, right, inner],
        BoxContent::Array { cells, .. } => cells.iter_mut().flatten().collect(),
        BoxContent::Framed { body, .. }
        | BoxContent::RaiseBox { body, .. }
        | BoxContent::Scaled { body, .. }
        | BoxContent::Angl { body, .. }
        | BoxContent::Overline { body, .. }
        | BoxContent::Underline { body, .. } => vec![body],
        _ => Vec::new(),
    }
}

/// Writes the height of each tall root into its color, the only thing of it that comes out of the
/// layout unchanged. [`tall`] reads it again.
pub(super) fn mark_tall(tree: &mut LayoutBox) {
    let mut open = vec![tree];
    while let Some(part) = open.pop() {
        if let BoxContent::Radical { inner_height, .. } = part.content
            && inner_height > LARGEST
        {
            part.color.a = 1.0 + inner_height as f32;
        }
        open.extend(children(part));
    }
}

/// The height that a color holds, if it is that of a tall root, and the color itself.
fn height(color: Color) -> Option<(f32, Color)> {
    let own = Color { a: 1.0, ..color };
    (color.a > 1.0).then_some((color.a - 1.0, own))
}

/// The sign of a tall root as an outline, with its color.
pub(super) fn tall(item: &DisplayItem, top: f64) -> Option<(Vec<MathStep>, Color)> {
    let DisplayItem::GlyphPath {
        x, scale, color, ..
    } = item
    else {
        return None;
    };
    let (height, color) = height(*color)?;
    let (left, foot) = (*x, top + f64::from(height) * scale);
    let at = |[right, up]: [f64; 2]| [(left + right * scale) as f32, (foot - up * scale) as f32];
    let under = (top + LINE * scale) as f32;
    let mut steps = vec![
        MathStep::Move([(left + scale) as f32, top as f32]),
        MathStep::Line([(left + scale) as f32, under]),
        MathStep::Line([at(FOOT[0])[0], under]),
    ];
    steps.extend(FOOT.map(|p| MathStep::Line(at(p))));
    steps.push(MathStep::Line(at(INNER)));
    steps.push(MathStep::Line([at(INNER)[0], top as f32]));
    steps.push(MathStep::Close);
    Some((steps, color))
}

/// The color of the line over a tall root.
pub(super) fn plain(color: Color) -> Color {
    height(color).map_or(color, |(_, own)| own)
}
