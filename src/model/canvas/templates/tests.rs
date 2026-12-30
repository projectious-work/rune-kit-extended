//! Tests of the templates.
#![allow(clippy::unwrap_used)]

use super::*;
use crate::model::base::Id;
use crate::model::canvas::{Element, Form, outline};

fn each(mut check: impl FnMut(Template, &Canvas)) {
    for template in Template::ALL {
        check(
            template,
            &template.canvas(&TemplateWords::default()).unwrap(),
        );
    }
}

#[test]
fn cnv285_every_template_stands_in_one_frame_from_the_origin() {
    each(|template, canvas| {
        let mut elements = canvas.elements();
        let frame = elements.next().unwrap();
        assert!(matches!(frame.form, Form::Frame(_)), "{template:?}");
        let [x, y, w, h] = frame.area;
        assert_eq!([x, y], [0.0, 0.0]);
        assert!(elements.len() >= 1, "{template:?}");
        for element in elements {
            assert_eq!(element.frame.as_ref(), Some(&frame.id), "{template:?}");
            let [ex, ey, ew, eh] = element.area;
            assert!(ex >= x + 20.0 && ey >= y + 20.0, "{template:?} {element:?}");
            assert!(
                ex + ew <= w - 20.0 && ey + eh <= h - 20.0,
                "{template:?} {element:?}"
            );
        }
    });
}

#[test]
fn cnv286_the_lines_of_a_template_hold_on_to_what_they_join() {
    let mut lines = 0;
    each(|template, canvas| {
        for element in canvas.elements() {
            let Form::Line(line) = &element.form else {
                continue;
            };
            // The boat is drawn with lines that join nothing.
            if template == Template::Sailboat {
                continue;
            }
            lines += 1;
            let points = element.points();
            let ends = [points[0], points[points.len() - 1]];
            for (end, at) in line.ends.iter().zip(ends) {
                let to = canvas.get(&end.as_ref().unwrap().to).unwrap();
                let (edge, _) = outline(to);
                let near = |a: [f32; 2], b: [f32; 2]| {
                    let long = (b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2);
                    let t = (at[0] - a[0]) * (b[0] - a[0]) + (at[1] - a[1]) * (b[1] - a[1]);
                    let t = (t / long).clamp(0.0, 1.0);
                    let on = [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])];
                    (at[0] - on[0]).hypot(at[1] - on[1])
                };
                let far = (0..edge.len())
                    .map(|i| near(edge[i], edge[(i + 1) % edge.len()]))
                    .fold(f32::MAX, f32::min);
                assert!(far < 12.0, "{template:?}: {far} from {:?}", to.id);
            }
        }
    });
    assert!(lines >= 12);
}

#[test]
fn cnv287_a_template_takes_the_words_of_the_host() {
    let mut words = TemplateWords::default();
    words.swot[2] = "Schwächen".into();
    let canvas = Template::Swot.canvas(&words).unwrap();
    let has = |text: &str| {
        let mut all = canvas.elements().filter_map(Element::words);
        all.any(|words| words.text == text)
    };
    assert!(has("Schwächen") && !has("Weaknesses"));
    assert!(TemplateWords::default().all().iter().all(|w| !w.is_empty()));
}

#[test]
fn cnv287_words_beyond_the_limit_are_refused() {
    let mut words = TemplateWords::default();
    words.swot[1] = "a".repeat(20_001);
    assert!(Template::Swot.canvas(&words).is_err());
    let known = Template::Flowchart.canvas(&words).unwrap();
    assert!(known.get(&Id::new("frame")).is_some());
}
