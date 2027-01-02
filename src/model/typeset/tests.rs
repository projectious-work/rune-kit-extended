//! Tests of the preparation of pages.

use std::sync::Arc;

use rune_kit_extended_tex::drawing::{
    Clip, Drawing, Face, Glyph, Group, Item, Mask, Mixing, Page, Paint, Path, Pen, Segment,
    Shading, Shape, Transform,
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
        mask: None,
        mixing: Mixing::Normal,
        group: None,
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
            ..Page::default()
        }],
        fonts: vec![Face {
            name: "test".to_owned(),
            glyphs: [(65, glyph("A")), (66, glyph("B"))].into(),
        }],
        ..Drawing::default()
    };
    Sheet::all(&drawing).remove(0)
}

fn page(page: Page) -> Sheet {
    let drawing = Drawing {
        pages: vec![Page {
            width: 100.0,
            height: 100.0,
            ..page
        }],
        ..Drawing::default()
    };
    Sheet::all(&drawing).remove(0)
}

fn filled(path: Path, color: [f32; 3]) -> Item {
    Item {
        paint: Paint::Color(color),
        ..item(Shape::Fill {
            path,
            even_odd: false,
        })
    }
}

/// The color that a page shows at a place, on white.
fn seen(sheet: &Sheet, at: [f64; 2]) -> [f32; 3] {
    let mut out = [1.0; 3];
    for mark in sheet.marks.iter() {
        let Mark::Area {
            path,
            even_odd,
            color: [r, g, b, a],
        } = mark
        else {
            continue;
        };
        if holds(path, *even_odd, at) {
            out = [0, 1, 2].map(|i| out[i] * (1.0 - a) + [r, g, b][i] * a);
        }
    }
    out
}

fn holds(path: &[Segment], even_odd: bool, [x, y]: [f64; 2]) -> bool {
    let (mut turns, mut start, mut now) = (0, [0.0; 2], [0.0; 2]);
    for segment in path {
        let to = match segment {
            Segment::Move(p) => {
                (start, now) = (*p, *p);
                continue;
            }
            Segment::Line(p) | Segment::Curve(_, _, p) => *p,
            Segment::Close => start,
        };
        if (now[1] <= y) != (to[1] <= y) {
            let cross = now[0] + (y - now[1]) / (to[1] - now[1]) * (to[0] - now[0]);
            if cross > x {
                turns += if to[1] > now[1] { 1 } else { -1 };
            }
        }
        now = to;
    }
    if even_odd { turns % 2 != 0 } else { turns != 0 }
}

fn near(a: [f32; 3], b: [f32; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.01)
}

const RED: [f32; 3] = [1.0, 0.0, 0.0];
const CYAN: [f32; 3] = [0.0, 1.0, 1.0];
const YELLOW: [f32; 3] = [1.0, 1.0, 0.0];

#[test]
fn a_mask_lets_through_as_much_as_it_is_light() {
    let mut red = filled(rect(0.0, 0.0, 90.0, 20.0), RED);
    red.mask = Some(0);
    let light = vec![
        filled(rect(0.0, 0.0, 30.0, 20.0), [1.0; 3]),
        filled(rect(30.0, 0.0, 60.0, 20.0), [0.5; 3]),
    ];
    let sheet = page(Page {
        items: vec![red],
        masks: vec![Mask {
            items: light,
            by_light: true,
        }],
        ..Page::default()
    });
    assert!(near(seen(&sheet, [15.0, 10.0]), RED));
    assert!(near(seen(&sheet, [45.0, 10.0]), [1.0, 0.5, 0.5]));
    assert!(near(seen(&sheet, [75.0, 10.0]), [1.0; 3]));
}

#[test]
fn a_group_shows_through_as_one() {
    let mut items = vec![
        filled(rect(0.0, 0.0, 40.0, 20.0), RED),
        filled(rect(20.0, 0.0, 60.0, 20.0), CYAN),
    ];
    for item in &mut items {
        item.group = Some(0);
    }
    let sheet = page(Page {
        items,
        groups: vec![Group {
            alpha: 0.5,
            mask: None,
            mixing: Mixing::Normal,
            within: None,
        }],
        ..Page::default()
    });
    // Within the group the upper area hides the lower one.
    assert!(near(seen(&sheet, [10.0, 10.0]), [1.0, 0.5, 0.5]));
    assert!(near(seen(&sheet, [30.0, 10.0]), [0.5, 1.0, 1.0]));
}

#[test]
fn colors_mix_with_those_below() {
    let mut upper = filled(rect(20.0, 0.0, 60.0, 20.0), YELLOW);
    upper.mixing = Mixing::Multiply;
    let sheet = page(Page {
        items: vec![filled(rect(0.0, 0.0, 40.0, 20.0), CYAN), upper],
        ..Page::default()
    });
    assert!(near(seen(&sheet, [10.0, 10.0]), CYAN));
    assert!(near(seen(&sheet, [30.0, 10.0]), [0.0, 1.0, 0.0]));
    assert!(near(seen(&sheet, [50.0, 10.0]), YELLOW));
}

#[test]
fn a_round_fading_has_no_gaps() {
    let fading = Shading {
        from: [50.0, 50.0],
        to: [50.0, 50.0],
        circles: Some([0.0, 40.0]),
        stops: vec![(0.0, [1.0; 3]), (1.0, [0.0; 3])],
        extend: [true, true],
        at: Transform::SAME,
    };
    let mut red = filled(rect(0.0, 0.0, 100.0, 100.0), RED);
    red.mask = Some(0);
    let mut light = filled(rect(0.0, 0.0, 100.0, 100.0), [1.0; 3]);
    light.paint = Paint::Shading(Arc::new(fading));
    let sheet = page(Page {
        items: vec![red],
        masks: vec![Mask {
            items: vec![light],
            by_light: true,
        }],
        ..Page::default()
    });
    // From the middle outwards it gets paler, step by step and never darker again.
    let way: Vec<f32> = (0..90)
        .map(|i| seen(&sheet, [50.0 + f64::from(i) * 0.5, 50.1])[1])
        .collect();
    assert!(way.windows(2).all(|w| w[1] >= w[0] - 1e-4), "{way:?}");
    assert!(way[0] < 0.05 && way[40] > 0.4 && way[40] < 0.6 && way[85] > 0.99);
}

fn letter(code: u16, x: f64, y: f64) -> Item {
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

#[test]
fn greedy_masks_come_to_an_end() {
    let shape = |i: u32| {
        let corner = |n: u32| {
            let turn = f64::from(n * 37 + i) * 0.7;
            [50.0 + 50.0 * turn.sin(), 50.0 + 50.0 * (turn * 1.3).cos()]
        };
        let mut path = vec![Segment::Move(corner(0))];
        path.extend((1..300).map(|n| Segment::Line(corner(n))));
        path
    };
    let masks = vec![Mask {
        items: (0..400).map(|i| filled(shape(i), [0.5; 3])).collect(),
        by_light: true,
    }];
    let items = (0..2_000).map(|i| {
        let mut item = filled(shape(i + 1), RED);
        item.mask = Some(0);
        item.mixing = Mixing::Multiply;
        item
    });
    let start = std::time::Instant::now();
    let sheet = page(Page {
        items: items.collect(),
        masks,
        ..Page::default()
    });
    assert!(start.elapsed().as_secs() < 60);
    assert!(!sheet.marks.is_empty());
}
