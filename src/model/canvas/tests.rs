//! Tests of the drawing and its geometry. Those of the other files stand beside them.
#![allow(clippy::unwrap_used)]

use std::f32::consts::PI;

use super::*;
use crate::model::base::{Id, ModelError};

fn shape(id: &str, form: Form, area: [f32; 4]) -> Element {
    Element::new(Id::new(id), form, area)
}

fn three() -> Canvas {
    let mut canvas = Canvas::new();
    for (at, id) in ["a", "b", "c"].into_iter().enumerate() {
        let x = at as f32 * 100.0;
        let area = [x, 0.0, 50.0, 50.0];
        canvas.add(shape(id, Form::Rectangle, area)).unwrap();
    }
    canvas
}

fn order(canvas: &Canvas) -> String {
    canvas.elements().map(|e| e.id.as_str()).collect()
}

#[test]
fn elements_change_their_order_and_keep_that_among_each_other() {
    let ids = [Id::new("a"), Id::new("b")];
    for (to, wanted) in [
        (Order::Front, "cab"),
        (Order::Forward, "cab"),
        (Order::Back, "abc"),
        (Order::Backward, "abc"),
    ] {
        let mut canvas = three();
        canvas.reorder(&ids, to);
        assert_eq!(order(&canvas), wanted, "{to:?}");
    }
    let mut canvas = three();
    canvas.reorder(&[Id::new("c")], Order::Backward);
    assert_eq!(order(&canvas), "acb");
}

#[test]
fn what_is_not_finite_or_known_is_refused() {
    let mut canvas = three();
    let twice = shape("a", Form::Ellipse, [0.0; 4]);
    assert!(matches!(
        canvas.add(twice),
        Err(ModelError::DuplicateId { .. })
    ));
    let nowhere = shape("d", Form::Ellipse, [f32::NAN, 0.0, 1.0, 1.0]);
    assert!(matches!(
        canvas.add(nowhere),
        Err(ModelError::NonFinite { .. })
    ));
    let no_line = shape("d", Form::Line(Connector::default()), [0.0; 4]);
    assert_eq!(canvas.add(no_line), Err(ModelError::InvalidDomain));
    let two = ["d", "a"].map(|id| shape(id, Form::Ellipse, [0.0; 4]));
    assert!(canvas.add_all(two).is_err());
    assert_eq!(canvas, three(), "none of them was added");
}

#[test]
fn an_arrow_lets_go_of_what_is_removed() {
    let mut canvas = three();
    let mut arrow = Element::line(
        Id::new("arrow"),
        &[[50.0, 25.0], [100.0, 25.0]],
        [Head::None, Head::Arrow],
    );
    if let Form::Line(line) = &mut arrow.form {
        line.ends = ["a", "b"].map(|id| {
            Some(Attachment {
                to: Id::new(id),
                at: [0.5, 0.5],
                gap: 4.0,
            })
        });
    }
    canvas.add(arrow).unwrap();
    canvas.remove(&[Id::new("b")]);
    let arrow = canvas.get(&Id::new("arrow")).unwrap();
    let Form::Line(line) = &arrow.form else {
        panic!("a line stays a line");
    };
    assert!(line.ends[0].is_some() && line.ends[1].is_none());
    assert_eq!(arrow.points(), [[50.0, 25.0], [100.0, 25.0]]);
}

#[test]
fn an_empty_shape_is_hit_on_its_edge_and_a_filled_one_everywhere() {
    let mut element = shape("a", Form::Ellipse, [0.0, 0.0, 100.0, 60.0]);
    assert!(hit(&element, [0.0, 30.0], 2.0));
    assert!(!hit(&element, [50.0, 30.0], 2.0));
    assert!(!hit(&element, [2.0, 2.0], 2.0), "outside of the ellipse");
    element.look.fill = Some(CanvasColor::Named(Hue::Blue));
    assert!(hit(&element, [50.0, 30.0], 2.0));
}

#[test]
fn a_turned_element_is_hit_where_it_shows() {
    let mut element = shape("a", Form::Rectangle, [0.0, 0.0, 100.0, 20.0]);
    element.angle = PI / 2.0;
    assert!(hit(&element, [40.0, -40.0], 1.0), "its left side");
    assert!(!hit(&element, [0.0, 10.0], 1.0));
    let wanted = [40.0, -40.0, 20.0, 100.0];
    for (is, wanted) in bounds(&element).into_iter().zip(wanted) {
        assert!((is - wanted).abs() < 0.01);
    }
}

#[test]
fn a_line_scales_with_its_box() {
    let line = Element::line(Id::new("l"), &[[10.0, 10.0], [30.0, 20.0]], [Head::None; 2]);
    let wide = fitted(&line, [0.0, 0.0, 40.0, 10.0]);
    assert_eq!(wide.points(), [[0.0, 0.0], [40.0, 10.0]]);
    let level = Element::line(Id::new("l"), &[[0.0, 5.0], [30.0, 5.0]], [Head::None; 2]);
    let longer = fitted(&level, [0.0, 5.0, 60.0, 0.0]);
    assert_eq!(longer.points(), [[0.0, 5.0], [60.0, 5.0]]);
}

#[test]
fn cnv004_a_drawing_has_limits_and_a_refused_change_leaves_it_as_it_was() {
    let mut canvas = Canvas::new();
    let boxed = |id: String| Element::new(Id::new(id), Form::Rectangle, [0.0, 0.0, 10.0, 10.0]);
    canvas
        .add_all((0..20_000).map(|i| boxed(format!("{i}"))))
        .unwrap();
    let before = canvas.clone();
    assert!(canvas.add(boxed("more".into())).is_err());
    let long = Words::new("a".repeat(20_001));
    let points = vec![[0.0, 0.0]; 10_001];
    let mut far = boxed("0".into());
    far.area[0] = 1_000_001.0;
    let forms = [
        Element::new(Id::new("0"), Form::Text(long), [0.0; 4]),
        Element::line(Id::new("0"), &points, Default::default()),
        far,
    ];
    for element in forms {
        assert!(canvas.replace(element).is_err());
    }
    let image = |bytes: usize| CanvasImage {
        mime: "image/png".into(),
        bytes: vec![0; bytes].into(),
    };
    assert!(canvas.add_image(Id::new("big"), image(64_000_001)).is_err());
    assert_eq!(canvas, before);
}

#[test]
fn cnv005_of_several_elements_all_or_none_are_added() {
    let mut canvas = Canvas::new();
    let good = Element::new(Id::new("good"), Form::Ellipse, [0.0, 0.0, 10.0, 10.0]);
    let bad = Element::new(Id::new("bad"), Form::Ellipse, [f32::NAN, 0.0, 10.0, 10.0]);
    assert!(canvas.add_all([good, bad]).is_err());
    assert!(canvas.is_empty());
}
