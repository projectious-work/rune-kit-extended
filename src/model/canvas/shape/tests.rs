//! Tests of the shapes: they hold for each of them in several boxes.
#![allow(clippy::unwrap_used)]

use std::collections::HashSet;

use super::*;
use crate::model::base::Id;
use crate::model::canvas::{Element, Form, Words, around, bounds, hit, inside};

const SIZES: [[f32; 2]; 4] = [[160.0, 100.0], [100.0, 160.0], [400.0, 40.0], [30.0, 300.0]];

fn each(mut check: impl FnMut(Outline, [f32; 2])) {
    for kind in Outline::ALL {
        for size in SIZES.into_iter().chain([kind.usual_size()]) {
            check(*kind, size);
        }
    }
}

#[test]
fn cnv280_there_is_every_shape_of_a_flow_chart_and_each_has_its_own_name() {
    assert!(Outline::ALL.len() >= 40);
    let names: HashSet<_> = Outline::ALL.iter().map(|o| o.name()).collect();
    assert_eq!(names.len(), Outline::ALL.len());
    for kind in Outline::ALL {
        assert_eq!(Outline::named(kind.name()), Some(*kind));
    }
    assert_eq!(Outline::named("nothing"), None);
}

#[test]
fn cnv281_a_shape_fills_its_box() {
    each(|kind, size| {
        let (mut points, _) = kind.edge(size);
        if !kind.is_closed() {
            // An open one leaves the rest of its box to its text.
            let [x, y, w, h] = kind.room(size);
            points.extend([[x, y], [x + w, y + h]]);
        }
        let [x, y, w, h] = around(&points);
        let off = [x, y, w - size[0], h - size[1]];
        let most = size[0].max(size[1]) * 0.005;
        assert!(
            off.iter().all(|v| v.abs() <= most),
            "{kind:?} {size:?}: {off:?}"
        );
    });
}

#[test]
fn cnv281_a_closed_edge_goes_with_the_clock_and_does_not_cross_itself() {
    let side = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| {
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    };
    each(|kind, size| {
        let (p, closed) = kind.edge(size);
        if !closed {
            return;
        }
        let n = p.len();
        let next = |i: usize| p[(i + 1) % n];
        let area: f32 = (0..n)
            .map(|i| p[i][0] * next(i)[1] - next(i)[0] * p[i][1])
            .sum();
        assert!(area > 0.0, "{kind:?} {size:?}");
        for i in 0..n {
            for j in i + 2..n {
                if (j + 1) % n == i {
                    continue;
                }
                let (a, b, c, d) = (p[i], next(i), p[j], next(j));
                let crosses =
                    side(a, b, c) * side(a, b, d) < -1e-3 && side(c, d, a) * side(c, d, b) < -1e-3;
                assert!(!crosses, "{kind:?} {size:?}: {a:?} {b:?} and {c:?} {d:?}");
            }
        }
    });
}

#[test]
fn cnv282_a_label_and_the_inner_lines_stay_inside() {
    each(|kind, size| {
        let (edge, closed) = kind.edge(size);
        let [x, y, w, h] = kind.room(size);
        assert!(w > 0.0 && h > 0.0, "{kind:?} {size:?}");
        if closed {
            // A little within, as an edge is neither inside nor outside.
            let (dx, dy) = (w * 0.02 + 0.01, h * 0.02 + 0.01);
            let xs = [x + dx, x + w / 2.0, x + w - dx];
            let ys = [y + dy, y + h / 2.0, y + h - dy];
            for at in xs.iter().flat_map(|x| ys.iter().map(|y| [*x, *y])) {
                assert!(inside(at, &edge), "{kind:?} {size:?}: {at:?}");
            }
        }
        for [x, y] in kind.details(size).into_iter().flatten() {
            assert!((-0.01..=size[0] + 0.01).contains(&x), "{kind:?}");
            assert!((-0.01..=size[1] + 0.01).contains(&y), "{kind:?}");
        }
    });
}

#[test]
fn cnv283_a_box_without_size_gives_finite_numbers() {
    for kind in Outline::ALL {
        for size in [[0.0, 0.0], [100.0, 0.0], [0.0, 100.0]] {
            let (edge, _) = kind.edge(size);
            assert!(!edge.is_empty());
            let details = kind.details(size).into_iter().flatten();
            assert!(
                edge.into_iter()
                    .chain(details)
                    .flatten()
                    .all(f32::is_finite)
            );
            assert!(kind.room(size).iter().all(|v| v.is_finite() && *v >= 0.0));
        }
    }
}

#[test]
fn cnv284_an_open_shape_is_chosen_with_its_whole_box() {
    let form = Form::Shape(Outline::BraceLeft);
    let mut brace = Element::new(Id::new("b"), form, [10.0, 10.0, 160.0, 120.0]);
    assert_eq!(bounds(&brace), [10.0, 10.0, 160.0, 120.0]);
    assert!(!hit(&brace, [120.0, 70.0], 2.0), "nothing is there yet");
    assert!(hit(&brace, [10.0, 70.0], 2.0), "its tip");
    brace.label = Some(Words::new("Three weeks"));
    assert!(hit(&brace, [120.0, 70.0], 2.0), "its text");
}
