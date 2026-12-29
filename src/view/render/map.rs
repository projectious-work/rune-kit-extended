//! What maps need of Rune's drawing and input interfaces (`maps`): regions that are cut into
//! triangles once and then moved and scaled, and the input of the element that holds them.

use std::hash::Hash;
use std::rc::Rc;

use rune::{Area, Color, El, FillRule, Path, Shape, Tx, canvas, memo};

use super::input::{Fingers, wire_moved};
use crate::model::plot::PlotInput;

/// Regions ready to be filled, by their position. Clones share them.
#[derive(Clone, Debug)]
pub(crate) struct MapAreas(Rc<[Option<Area>]>);

impl MapAreas {
    /// The areas inside an odd number of the rings of each region.
    pub(crate) fn of<'a>(regions: impl Iterator<Item = Option<&'a [Vec<[f32; 2]>]>>) -> MapAreas {
        let area = |rings: &[Vec<[f32; 2]>]| {
            let path = rings.iter().fold(Path::new(), |p, r| p.polygon(r.clone()));
            Area::new(&path, FillRule::EvenOdd)
        };
        MapAreas(regions.map(|rings| rings.map(area)).collect())
    }
}

/// One thing to draw, in points of the view.
pub(crate) enum MapMark {
    /// The region at this position.
    Region(usize, Color),
    /// A polygon without holes.
    Fill(Vec<[f32; 2]>, Color),
    /// A line through points, of a width.
    Line(Vec<[f32; 2]>, f32, Color),
    /// A circle: its middle, its radius and its color.
    Circle([f32; 2], f32, Color),
}

fn shape(areas: &MapAreas, [scale, x, y]: [f32; 3], marks: Vec<MapMark>) -> Shape {
    let drawn = Shape::with_capacity(marks.len());
    marks.into_iter().fold(drawn, |shape, mark| match mark {
        MapMark::Region(at, color) => match areas.0.get(at) {
            Some(Some(area)) => {
                shape.fill_area(&area.transformed([scale, 0.0, 0.0, scale, x, y]), color)
            }
            _ => shape,
        },
        MapMark::Fill(points, color) => shape.fill(points, color),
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
    areas: &MapAreas,
    place: [f32; 3],
    marks: impl FnOnce() -> Vec<MapMark>,
) -> El {
    memo(key.clone(), version, move || {
        canvas(shape(areas, place, marks()))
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
    handler: impl Fn(&mut S, PlotInput, &mut Tx) + 'static,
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
