//! The page `geometry` (`geometry-figures@v1`): figures with angles and measures, the axes of a
//! school book and diagrams of sets.

use rune::{El, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::graph::{DrawingState, DrawingView};

use super::super::patterns::words;
use super::super::{Gallery, export, space};
use super::figures;

/// Key, name and what the example shows, in the order of the page. `catalog.rs` names them by their
/// place.
#[rustfmt::skip] // One example to a line reads as the table it is.
const SAMPLES: [(&str, &str, &str); 11] = [
    ("triangle", "Triangle with its measures", "The angles and the lengths are computed from the three corners."),
    ("medians", "Medians of a triangle", "Equal strokes tell equal lengths. The lines to the middles cross in one point."),
    ("euclid", "Construction of Euclid", "Two circles through each other's centers give three equal sides."),
    ("unit-circle", "Sine and cosine", "One angle in the unit circle, with its sine and its cosine."),
    ("curves", "Axes of a school book", "The axes cross at zero. Curves end at the grid and have a gap at a pole."),
    ("vectors", "Sum of two vectors", "The second arrow begins where the first one ends."),
    ("animals", "Two sets", "What is in both sets stands where they cover each other."),
    ("ideas", "Three sets", "A text without room in its region stands beside the diagram."),
    ("skills", "Four sets", "Ellipses give a region to each of the fifteen combinations."),
    ("readers", "Areas in proportion", "Both circles and what they share are as large as their numbers."),
    ("result", "Emphasized regions", "What is in A and also in B or in C."),
];

const HEIGHT: f32 = 480.0;

/// The drawings of the page.
pub struct Geometry {
    drawings: Vec<DrawingState>,
}

impl Geometry {
    /// The page as it is first shown. `None` would be a mistake in this folder.
    pub fn new() -> Option<Geometry> {
        let drawings = vec![
            DrawingState::new("geometry-triangle", figures::triangle().ok()?),
            DrawingState::new("geometry-medians", figures::medians().ok()?),
            DrawingState::new("geometry-euclid", figures::euclid().ok()?),
            DrawingState::new("geometry-unit-circle", figures::unit_circle().ok()?),
            DrawingState::new("geometry-curves", figures::curves().ok()?),
            DrawingState::new("geometry-vectors", figures::vectors().ok()?),
            DrawingState::new("geometry-animals", figures::animals().ok()?),
            DrawingState::new("geometry-ideas", figures::ideas().ok()?),
            DrawingState::new("geometry-skills", figures::skills().ok()?),
            DrawingState::new("geometry-readers", figures::readers().ok()?),
            DrawingState::new("geometry-result", figures::result().ok()?),
        ];
        Some(Geometry { drawings })
    }
}

fn own(g: &Gallery) -> &Geometry {
    g.drawings
        .geometry
        .as_ref()
        .unwrap_or_else(|| unreachable!())
}

fn own_mut(g: &mut Gallery) -> &mut Geometry {
    g.drawings
        .geometry
        .as_mut()
        .unwrap_or_else(|| unreachable!())
}

/// The example at this place of [`SAMPLES`].
pub fn sample<const N: usize>(state: &Gallery, k: &Kit) -> El {
    if state.drawings.geometry.is_none() {
        return col();
    }
    let (id, name, lead) = SAMPLES[N];
    let view = DrawingView::new(
        name,
        |g| &own(g).drawings[N],
        |g| &mut own_mut(g).drawings[N],
    )
    .build(state, k);
    let view = export::on(state, k, id, |g| &own(g).drawings[N], view);
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(words(k, lead))
        .child(col().h(HEIGHT).self_stretch().child(view))
}
