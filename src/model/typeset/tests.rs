//! Tests of the preparation of pages.

use std::sync::Arc;

use rune_kit_extended_tex::drawing::{
    Clip, Drawing, Face, Glyph, Item, Page, Paint, Path, Pen, Segment, Shading, Shape, Transform,
};

use super::{Mark, Sheet};

fn rect(l: f64, t: f64, r: f64, b: f64) -> Path {
    vec![
        Segment::Move([l, t]),
        Segment::Line([r, t]),
        Segment::Line([r, b]),
        Segment::Line([l, b]),
        Segment::Close,
    ]
}

fn item(shape: Shape) -> Item {
    Item {
        shape,
        paint: Paint::Color([0.0; 3]),
        alpha: 1.0,
        clip: None,
    }
}

fn sheet(items: Vec<Item>, clips: Vec<Clip>) -> Sheet {
    let glyph = |text: &str| Glyph {
        outline: rect(0.0, 0.0, 0.5, 0.7),
        text: text.to_owned(),
        width: 0.5,
    };
    let drawing = Drawing {
        pages: vec![Page {
            width: 100.0,
            height: 100.0,
            items,
            clips,
            links: Vec::new(),
        }],
        fonts: vec![Face {
            name: "test".to_owned(),
            glyphs: [(65, glyph("A")), (66, glyph("B"))].into(),
        }],
        ..Drawing::default()
    };
    Sheet::all(&drawing).remove(0)
}

fn letter(code: u8, x: f64, y: f64) -> Item {
    item(Shape::Letter {
        font: 0,
        code,
        at: Transform([10.0, 0.0, 0.0, -10.0, x, y]),
    })
}

#[test]
fn letters_become_lines_of_text() {
    let items = vec![
        letter(65, 10.0, 20.0),
        letter(66, 15.0, 20.0),
        letter(65, 23.0, 20.0),
        letter(66, 10.0, 32.0),
    ];
    let sheet = sheet(items, Vec::new());
    assert_eq!(sheet.text(), "AB A\nB");
    let [l, t, r, b] = sheet.lines()[0].area;
    assert!((l - 10.0).abs() < 1e-9 && (r - 28.0).abs() < 1e-9);
    assert!(t < 14.0 && b > 20.0);
}

#[test]
fn what_lies_outside_is_cut() {
    let clip = |l, r| Clip {
        path: rect(l, 0.0, r, 100.0),
        even_odd: false,
        within: None,
    };
    let fill = |l: f64, r: f64, clip| Item {
        clip: Some(clip),
        ..item(Shape::Fill {
            path: rect(l, 10.0, r, 20.0),
            even_odd: false,
        })
    };
    let items = vec![fill(0.0, 50.0, 0), fill(10.0, 20.0, 0), fill(60.0, 70.0, 0)];
    let sheet = sheet(items, vec![clip(10.0, 30.0)]);
    let reach = |mark: &Mark| match mark {
        Mark::Area { path, .. } => path.iter().fold([f64::MAX, f64::MIN], |[l, r], s| match s {
            Segment::Move(p) | Segment::Line(p) => [l.min(p[0]), r.max(p[0])],
            _ => [l, r],
        }),
        other => panic!("{other:?}"),
    };
    let found: Vec<[f64; 2]> = sheet.marks.iter().map(reach).collect();
    assert_eq!(found, [[10.0, 30.0], [10.0, 20.0]]);
}

#[test]
fn cut_lines_become_areas() {
    let stroke = Item {
        clip: Some(0),
        ..item(Shape::Stroke {
            path: vec![Segment::Move([0.0, 50.0]), Segment::Line([100.0, 50.0])],
            pen: Pen {
                width: 4.0,
                cap: 0,
                join: 0,
                miter: 10.0,
                dashes: vec![10.0, 10.0],
                offset: 0.0,
            },
        })
    };
    let clip = Clip {
        path: rect(5.0, 0.0, 65.0, 100.0),
        even_odd: false,
        within: None,
    };
    let sheet = sheet(vec![stroke], vec![clip]);
    let [Mark::Area { path, .. }] = &*sheet.marks else {
        panic!("{:?}", sheet.marks);
    };
    let begins: Vec<f64> = path
        .iter()
        .filter_map(|s| match s {
            Segment::Move(p) => Some(p[0]),
            _ => None,
        })
        .collect();
    assert_eq!(begins, [5.0, 20.0, 40.0, 60.0]);
}

#[test]
fn colors_go_over_into_each_other() {
    let shading = |circles| Item {
        paint: Paint::Shading(Arc::new(Shading {
            from: [0.0, 0.0],
            to: [10.0, 0.0],
            circles,
            stops: vec![(0.0, [1.0, 0.0, 0.0]), (1.0, [0.0, 0.0, 1.0])],
            extend: [false, true],
            at: Transform([1.0, 0.0, 1.0, 1.0, 20.0, 20.0]),
        })),
        ..item(Shape::Fill {
            path: rect(0.0, 0.0, 100.0, 100.0),
            even_odd: false,
        })
    };
    let straight = sheet(vec![shading(None)], Vec::new());
    let [
        Mark::Blend {
            from, to, stops, ..
        },
    ] = &*straight.marks
    else {
        panic!("{:?}", straight.marks);
    };
    // Lines of one colour run along (1, 1) here, so the colours change across that.
    assert!((to[0] - from[0] - 5.0).abs() < 1e-9 && (to[1] - from[1] + 5.0).abs() < 1e-9);
    assert_eq!(stops[0].1, [1.0, 0.0, 0.0, 1.0]);
    let round = sheet(vec![shading(Some([0.0, 20.0]))], Vec::new());
    assert!(round.marks.len() > 60);
}
