//! What maps need of Rune's drawing and input interfaces (`maps`): regions that are cut into
//! triangles once and then moved and scaled, and the input of the element that holds them.

use std::hash::Hash;
use std::rc::Rc;

use rune::{Area, Color, El, FillRule, Path, Shape, Tx, canvas, memo};

use super::input::{Fingers, wire_moved};
use crate::model::plot::PlotInput;

/// A region ready to be filled, in units of the map. Clones share it.
#[derive(Clone, Debug)]
pub(crate) struct MapArea(Area);

impl MapArea {
    /// What is inside an odd number of these rings.
    pub(crate) fn of(rings: Vec<Vec<[f32; 2]>>) -> MapArea {
        let path = rings.into_iter().fold(Path::new(), Path::polygon);
        MapArea(Area::new(&path, FillRule::EvenOdd))
    }
}

/// One thing to draw, in points of the view but for regions.
pub(crate) enum MapMark {
    /// A region, moved and scaled from the map to the view.
    Region(MapArea, Color),
    /// A rectangle: left, top, width and height.
    Box([f32; 4], Color),
    /// A polygon with hard edges, for a part of an area whose other parts lie against it.
    Side([[f32; 2]; 4], Color),
    /// A line through points, of a width.
    Line(Vec<[f32; 2]>, f32, Color),
    /// A circle: its middle, its radius and its color.
    Circle([f32; 2], f32, Color),
}

fn shape([scale, x, y]: [f32; 3], marks: Vec<MapMark>) -> Shape {
    let drawn = Shape::with_capacity(marks.len());
    marks.into_iter().fold(drawn, |shape, mark| match mark {
        MapMark::Region(MapArea(area), color) => {
            shape.fill_area(&area.transformed([scale, 0.0, 0.0, scale, x, y]), color)
        }
        MapMark::Box(at, color) => shape.rect(at, color),
        MapMark::Side(corners, color) => shape.fill_crisp(corners, color),
        MapMark::Line(points, width, color) => shape.stroke(points, width, color),
        MapMark::Circle([x, y], r, color) => {
            shape.rounded_rect([x - r, y - r, 2.0 * r, 2.0 * r], r, color)
        }
    })
}

/// The drawing of what `marks` gives, over the whole of its parent, made again only when `version`
/// differs. `place` says how units of the map become points: scale, x and y.
pub(crate) fn map_drawing(
    key: String,
    version: impl Hash,
    place: [f32; 3],
    marks: impl FnOnce() -> Vec<MapMark>,
) -> El {
    memo(key.clone(), version, move || {
        canvas(shape(place, marks()))
            .key(key)
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .a11y_hidden()
    })
}

/// Makes `element` pass its size, pointer, drags and wheel to `handler`, and the way of two fingers to
/// `moved`. The wheel scrolls the page unless the focus is inside the element `within` or a modifier key
/// is held. With `page`, one finger that starts up or down scrolls the page too.
pub(crate) fn map_input<S: 'static>(
    element: El,
    within: String,
    page: bool,
    handler: impl Fn(&mut S, PlotInput, bool, &mut Tx) + 'static,
    moved: impl Fn(&mut S, [f32; 2], &mut Tx) + 'static,
) -> El {
    let fingers = Fingers {
        zoom: true,
        both_ways: true,
        hold: true,
        page,
    };
    // The wheel zooms a map, so the way of two fingers is no wheel to it.
    let moved = move |s: &mut S, _, by, tx: &mut Tx| moved(s, by, tx);
    wire_moved(element, Rc::new(handler), moved, Some(within), fingers)
}
