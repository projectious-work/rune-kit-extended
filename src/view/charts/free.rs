//! Places for labels that cover no data.

use crate::model::plot::{PaintRole, Primitive};

/// A rectangle `[left, top, width, height]`.
pub(super) type Rect = [f32; 4];

fn meet(a: Rect, b: Rect) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

/// Whether the line from `a` to `b` runs through `rect`.
fn crosses(a: [f32; 2], b: [f32; 2], rect: Rect) -> bool {
    // The part of the line inside the rectangle, as shares of its length.
    let (mut from, mut to) = (0.0_f32, 1.0_f32);
    for side in 0..2 {
        let (low, high) = (rect[side], rect[side] + rect[side + 2]);
        let along = b[side] - a[side];
        if along.abs() < f32::EPSILON {
            if a[side] < low || a[side] > high {
                return false;
            }
            continue;
        }
        let (one, other) = ((low - a[side]) / along, (high - a[side]) / along);
        from = from.max(one.min(other));
        to = to.min(one.max(other));
    }
    from <= to
}

/// Whether what `primitive` draws of the data lies under `rect`. The soft fillings of areas count
/// as ground: a label on them hides no value.
fn covers(primitive: &Primitive, rect: Rect) -> bool {
    let data = |role: PaintRole| {
        matches!(
            role,
            PaintRole::Series(_) | PaintRole::Gain | PaintRole::Loss | PaintRole::Whisker
        )
    };
    match primitive {
        Primitive::Rect { rect: own, role } => data(*role) && meet(*own, rect),
        Primitive::Polyline { points, role, .. } => {
            data(*role) && points.windows(2).any(|p| crosses(p[0], p[1], rect))
        }
        Primitive::Segment { from, to, role, .. } => data(*role) && crosses(*from, *to, rect),
        Primitive::Marker { at, size, role, .. } => {
            let own = [at[0] - size / 2.0, at[1] - size / 2.0, *size, *size];
            data(*role) && meet(own, rect)
        }
        Primitive::Area { .. } | Primitive::Ribbon { .. } => false,
    }
}

/// The first of `places` where a label of `size` covers neither data nor one of `taken`.
pub(super) fn free(
    places: impl IntoIterator<Item = [f32; 2]>,
    size: [f32; 2],
    drawn: &[Primitive],
    taken: &[Rect],
) -> Option<Rect> {
    let rects = places.into_iter().map(|[x, y]| [x, y, size[0], size[1]]);
    rects.into_iter().find(|&rect| {
        !taken.iter().any(|&t| meet(t, rect)) && !drawn.iter().any(|p| covers(p, rect))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::plot::StrokePattern;

    #[test]
    fn a_line_crosses_a_box_that_holds_none_of_its_corners() {
        let rect = [10.0, 10.0, 20.0, 5.0];
        assert!(crosses([0.0, 0.0], [40.0, 25.0], rect));
        assert!(crosses([20.0, 0.0], [20.0, 30.0], rect));
        assert!(!crosses([0.0, 0.0], [40.0, 2.0], rect));
        assert!(!crosses([5.0, 0.0], [5.0, 30.0], rect));
    }

    #[test]
    fn a_label_goes_to_the_first_place_without_data_or_labels() {
        let bar = Primitive::Rect {
            rect: [0.0, 0.0, 30.0, 100.0],
            role: PaintRole::Series(0),
        };
        let line = Primitive::Polyline {
            points: vec![[0.0, 95.0], [100.0, 95.0]],
            width: 2.0,
            pattern: StrokePattern::Solid,
            role: PaintRole::Series(1),
        };
        let ground = Primitive::Rect {
            rect: [0.0, 0.0, 100.0, 100.0],
            role: PaintRole::Background,
        };
        let drawn = [ground, bar, line];
        let places = [[10.0, 10.0], [40.0, 90.0], [40.0, 10.0], [70.0, 10.0]];
        let at = |taken: &[Rect]| free(places, [20.0, 10.0], &drawn, taken);
        assert_eq!(at(&[]), Some([40.0, 10.0, 20.0, 10.0]));
        let taken = [[35.0, 5.0, 10.0, 10.0]];
        assert_eq!(at(&taken), Some([70.0, 10.0, 20.0, 10.0]));
        let all = [[0.0, 0.0, 100.0, 100.0]];
        assert_eq!(at(&all), None);
    }
}
