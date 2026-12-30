//! What an element is drawn with: lines and areas, as with a ruler or by hand.

use super::element::{Course, Dashes, Element, Form};
use super::geometry::{closed, course};

/// Which color a stroke takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Paint {
    /// The ink of the element.
    Ink,
    /// The fill of the element.
    Fill,
}

/// One thing to draw. Places are in points from the left top corner of the element's box, before it
/// is turned.
#[derive(Clone, Debug, PartialEq)]
pub enum Stroke {
    /// A line through points.
    Line {
        /// Its points.
        points: Vec<[f32; 2]>,
        /// Its width in points.
        width: f32,
        /// Its dashes.
        dashes: Dashes,
        /// Its color.
        paint: Paint,
    },
    /// A filled area with this edge, which does not cross itself.
    Area {
        /// Its corners.
        points: Vec<[f32; 2]>,
        /// Its color.
        paint: Paint,
    },
}

/// The strokes of an element, the first one at the bottom. The same element gives the same strokes
/// each time. Texts, pictures and the names of frames are not among them.
pub fn strokes(element: &Element) -> Vec<Stroke> {
    // Still without a hand: straight lines, filled areas, no heads.
    let mut plain = element.clone();
    plain.angle = 0.0;
    let look = element.look;
    let [x, y, ..] = element.area;
    let edge = |points: Vec<[f32; 2]>| Stroke::Line {
        points,
        width: look.width,
        dashes: look.dashes,
        paint: Paint::Ink,
    };
    let own = |points: Vec<[f32; 2]>| -> Vec<[f32; 2]> {
        points.into_iter().map(|p| [p[0] - x, p[1] - y]).collect()
    };
    match &element.form {
        Form::Text(_) | Form::Image(_) | Form::Object(_) => Vec::new(),
        Form::Pen(line) => vec![edge(line.points.clone())],
        Form::Line(line) => {
            let way = course(&line.points, line.course);
            let mut out = Vec::new();
            if look.fill.is_some() && closed(&line.points) && line.course != Course::Elbow {
                out.push(Stroke::Area {
                    points: way.clone(),
                    paint: Paint::Fill,
                });
            }
            out.push(edge(way));
            out
        }
        form => {
            let (points, closed) = super::geometry::outline(&plain);
            let mut points = own(points);
            let mut out = Vec::new();
            if look.fill.is_some() && closed {
                out.push(Stroke::Area {
                    points: points.clone(),
                    paint: Paint::Fill,
                });
            }
            if closed {
                points.extend(points.first().copied());
            }
            out.push(edge(points));
            if let Form::Shape(shape) = form {
                let [.., w, h] = element.area;
                out.extend(shape.details([w, h]).into_iter().map(edge));
            }
            out
        }
    }
}
