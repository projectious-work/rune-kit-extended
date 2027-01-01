//! A way over a navigation mesh.

/// A point of a [`Route`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoutePoint {
    /// Where it is.
    pub at: [f32; 3],
    /// The number of the [`Link`](super::Link) that leads from here to the next point.
    pub link: Option<usize>,
}

/// A way as straight parts from corner to corner.
#[derive(Clone, Debug, PartialEq)]
pub struct Route {
    pub(super) points: Vec<RoutePoint>,
    /// How far each point is from the start.
    far: Vec<f32>,
    pub(super) complete: bool,
}

/// A place on a [`Route`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// Where it is. Between two corners it lies on a straight line, not on the ground.
    pub at: [f32; 3],
    /// Where the way goes from here, with the length 1; zeros at the end.
    pub direction: [f32; 3],
    /// The link on which it lies, if it lies on one.
    pub link: Option<usize>,
}

pub(super) fn minus(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(super) fn length([x, y, z]: [f32; 3]) -> f32 {
    (x * x + y * y + z * z).sqrt()
}

pub(super) fn between(a: [f32; 3], b: [f32; 3], part: f32) -> [f32; 3] {
    let [x, y, z] = minus(b, a);
    [a[0] + x * part, a[1] + y * part, a[2] + z * part]
}

impl Route {
    pub(super) fn new(points: Vec<RoutePoint>, complete: bool) -> Route {
        let mut so_far = 0.0;
        let mut last = None;
        let far = points.iter().map(|point| {
            so_far += last.map_or(0.0, |last| length(minus(point.at, last)));
            last = Some(point.at);
            so_far
        });
        let far = far.collect();
        Route {
            points,
            far,
            complete,
        }
    }

    /// The points in order, at least one.
    pub fn points(&self) -> &[RoutePoint] {
        &self.points
    }

    /// Whether it leads to the target, or only as close as possible.
    pub fn is_complete(&self) -> bool {
        self.complete
    }

    /// How long it is.
    pub fn length(&self) -> f32 {
        self.far.last().copied().unwrap_or(0.0)
    }

    /// The place at this distance from the start. Before the start it is the start, and behind the
    /// end the end.
    pub fn along(&self, distance: f32) -> Place {
        let distance = if distance.is_nan() { 0.0 } else { distance };
        let next = self.far.partition_point(|far| *far <= distance);
        let point = |at: usize| self.points.get(at).copied();
        let far = |at: usize| self.far.get(at).copied().unwrap_or(0.0);
        let (Some(from), Some(to)) = (point(next.saturating_sub(1)), point(next.max(1))) else {
            let last = self.points.last().map_or([0.0; 3], |last| last.at);
            return Place {
                at: last,
                direction: [0.0; 3],
                link: None,
            };
        };
        let start = far(next.saturating_sub(1));
        let long = far(next.max(1)) - start;
        let part = if long > 0.0 {
            ((distance - start) / long).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let way = minus(to.at, from.at);
        Place {
            at: between(from.at, to.at, part),
            direction: if long > 0.0 {
                way.map(|n| n / long)
            } else {
                [0.0; 3]
            },
            link: from.link,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nav027_a_walker_follows_by_distance() {
        let point = |x, z, link| RoutePoint {
            at: [x, 0.0, z],
            link,
        };
        let points = vec![
            point(0.0, 0.0, None),
            point(3.0, 0.0, Some(4)),
            point(3.0, 4.0, None),
        ];
        let route = Route::new(points, true);
        assert_eq!(route.length(), 7.0);
        let place = route.along(5.0);
        assert_eq!(
            (place.at, place.direction),
            ([3.0, 0.0, 2.0], [0.0, 0.0, 1.0])
        );
        assert_eq!(place.link, Some(4));
        assert_eq!(route.along(-1.0).at, [0.0; 3]);
        assert_eq!(route.along(f32::NAN).direction, [1.0, 0.0, 0.0]);
        let end = route.along(99.0);
        assert_eq!(
            (end.at, end.direction, end.link),
            ([3.0, 0.0, 4.0], [0.0; 3], None)
        );
        let alone = Route::new(vec![point(1.0, 1.0, None)], false);
        assert_eq!(alone.along(2.0).at, [1.0, 0.0, 1.0]);
    }
}
