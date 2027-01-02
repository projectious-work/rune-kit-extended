//! Finds places of a plane of numbers in the window, without knowing how the chart arranges itself.
//!
//! Two charts that differ in one point only show where this point is drawn. Two such points give the
//! scale, and both pictures together give the ground without any data.

use rune_kit_extended::model::chart::{SpecialData, Xy, XyAxis, XyMark, XySeries};
use rune_kit_extended::rune::Runtime;

use crate::desk::{Desk, Pixels, apart, pixels, small};

pub type Point = (f64, f64);

pub struct Plane {
    /// The pictures of the first and of the second point alone.
    pictures: [Pixels; 2],
    /// Where both points are in the plane and in the window.
    points: [Point; 2],
    places: [Point; 2],
    height: f32,
}

/// The middle of what differs between the halves of two pictures: left and right, if `left`.
fn middle_of_change(
    a: &Pixels,
    b: &Pixels,
    size: (f32, f32),
    keep: impl Fn(f32, f32) -> bool,
) -> Point {
    let (mut low, mut high) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
    let end = |size: f32| {
        (0_u16..)
            .take_while(move |at| f32::from(*at) < size)
            .map(f32::from)
    };
    for y in end(size.1) {
        for x in end(size.0).filter(|x| keep(*x, y)) {
            if apart(a.at((x, y)), b.at((x, y))) > 30 {
                low = (low.0.min(x), low.1.min(y));
                high = (high.0.max(x), high.1.max(y));
            }
        }
    }
    assert!(low.0 <= high.0, "both pictures are alike");
    (
        f64::from(low.0 + high.0 + 1.0) / 2.0,
        f64::from(low.1 + high.1 + 1.0) / 2.0,
    )
}

impl Plane {
    /// `open` gives the chart with only this point in it. The first point is at the lower left of the
    /// second; both are far apart and not in the same half of the picture.
    pub fn of(points: [Point; 2], open: impl Fn(Point) -> Desk) -> Plane {
        let mut charts = points.map(|p| open(p).open());
        let size = charts[0].state.size;
        let [first, second] = &mut charts;
        let pictures = [pixels(first), pixels(second)];
        // What differs is the first point at the lower left and the second at the upper right.
        let all = middle_of_change(&pictures[0], &pictures[1], size, |_, _| true);
        let split = (small(all.0), small(all.1));
        let lower = middle_of_change(&pictures[0], &pictures[1], size, |x, y| {
            x < split.0 && y > split.1
        });
        let upper = middle_of_change(&pictures[0], &pictures[1], size, |x, y| {
            x > split.0 && y < split.1
        });
        Plane {
            pictures,
            points,
            places: [lower, upper],
            height: size.1,
        }
    }

    /// The place in the window of a place in the plane.
    pub fn at(&self, x: f64, y: f64) -> (f32, f32) {
        let on = |value: f64, from: f64, to: f64, start: f64, end: f64| {
            start + (value - from) / (to - from) * (end - start)
        };
        let ([a, b], [p, q]) = (self.points, self.places);
        (
            small(on(x, a.0, b.0, p.0, q.0)),
            small(on(y, a.1, b.1, p.1, q.1)),
        )
    }

    /// Whether the picture has something at this place that the chart without data does not have.
    pub fn ink(&self, drawn: &Pixels, x: f64, y: f64, around: i8) -> bool {
        self.inked(drawn, self.at(x, y), around) > 0
    }

    pub fn inked(&self, drawn: &Pixels, at: (f32, f32), around: i8) -> usize {
        let middle = small(f64::midpoint(self.places[0].0, self.places[1].0));
        let places = (-around..=around).flat_map(|dx| {
            (-around..=around).map(move |dy| (at.0 + f32::from(dx), at.1 + f32::from(dy)))
        });
        let inside = places.filter(|p| p.0 >= 0.0 && p.1 >= 0.0 && p.1 < self.height);
        // At the left the ground is that of the picture with the point at the right.
        let ground = |p: (f32, f32)| {
            if p.0 < middle {
                self.pictures[1].at(p)
            } else {
                self.pictures[0].at(p)
            }
        };
        inside
            .filter(|p| apart(drawn.at(*p), ground(*p)) > 30)
            .count()
    }
}

/// The plane of a chart of numbers with fixed ends, whose series have these titles.
pub fn plane_of(titles: &[&str], x: [f64; 2], y: [f64; 2], size: (f32, f32)) -> Plane {
    let inner = |[from, to]: [f64; 2], part: f64| from + (to - from) * part;
    let points = [
        (inner(x, 0.2), inner(y, 0.2)),
        (inner(x, 0.8), inner(y, 0.8)),
    ];
    Plane::of(points, |(px, py)| {
        let one = |title: &&str| {
            XySeries::new(title.to_lowercase(), *title, vec![(px, Some(py))]).mark(XyMark::Points)
        };
        fixed_ends(titles.iter().map(one).collect(), x, y, size)
    })
}

/// A chart of numbers with these ends.
pub fn fixed_ends(series: Vec<XySeries>, x: [f64; 2], y: [f64; 2], size: (f32, f32)) -> Desk {
    let axis = |[from, to]: [f64; 2]| XyAxis::default().ends(from, to);
    let data = Xy::new(series).unwrap().axes(axis(x), axis(y)).unwrap();
    Desk::data(data).sized(size.0, size.1)
}

/// The numbers in a text, whatever sign of minus they have.
pub fn numbers(text: &str) -> Vec<f64> {
    let plain = text.replace('\u{2212}', "-");
    let parts = plain.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'));
    parts
        .filter_map(|part| part.trim_end_matches('.').parse().ok())
        .collect()
}

/// The part of the plane that the chart shows, as left, right, bottom and top. Without an own view
/// that is the part with all data.
pub fn view(rt: &Runtime<Desk>) -> [f64; 4] {
    let state = crate::desk::special(&rt.state);
    let [[left, right], [bottom, top]] = match (state.view(), state.spec().data()) {
        (Some(view), _) => view,
        (None, SpecialData::Xy(data)) => data.home(),
        _ => panic!("the chart has no plane"),
    };
    [left, right, bottom, top]
}
