//! Tests of the preparation of pages.

use std::sync::Arc;

use rune_kit_extended_tex::drawing::{
    Clip, Drawing, Face, Figure, Glyph, Group, Item, Mask, Mixing, Page, Paint, Path, Pen, Picture,
    Segment, Shading, Transform,
};

use super::{Mark, Raster, Sheet};

fn rect(l: f64, t: f64, r: f64, b: f64) -> Path {
    vec![
        Segment::Move([l, t]),
        Segment::Line([r, t]),
        Segment::Line([r, b]),
        Segment::Line([l, b]),
        Segment::Close,
    ]
}

fn item(shape: Figure) -> Item {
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
        ..item(Figure::Fill {
            path,
            even_odd: false,
        })
    }
}

/// The color that a page shows at a place, of the parts that are calculated place by place.
fn seen(sheet: &Sheet, at: [f64; 2]) -> [f32; 3] {
    seen_with(sheet, at, &|_| None)
}

fn seen_with(
    sheet: &Sheet,
    [x, y]: [f64; 2],
    read: &dyn Fn(&Picture) -> Option<Raster>,
) -> [f32; 3] {
    let parts = sheet.marks.iter().filter_map(|mark| match mark {
        Mark::Exact(part) => Some(part.render(2.0, read)),
        _ => None,
    });
    let inside = |[l, t, r, b]: [f64; 4]| x >= l && x < r && y >= t && y < b;
    let Some(([l, t, r, _], [wide, _], pixels)) = { parts }.find(|p| inside(p.0)) else {
        return [1.0; 3];
    };
    let fine = f64::from(wide) / (r - l);
    let (across, down) = (((x - l) * fine) as usize, ((y - t) * fine) as usize);
    let first = 4 * (down * wide as usize + across);
    [0, 1, 2].map(|i| f32::from(pixels[first + i]) / 255.0)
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
    // What lies beside the upper area stays a drawing.
    assert!(matches!(sheet.marks[0], Mark::Area { .. }));
    assert!(near(seen(&sheet, [30.0, 10.0]), [0.0, 1.0, 0.0]));
    assert!(near(seen(&sheet, [50.0, 10.0]), YELLOW));
}

#[test]
fn a_picture_is_mixed_masked_and_cut_as_it_is() {
    // Two pixels beside each other, cyan and white.
    let read = |_: &Picture| {
        Some(Raster {
            width: 2,
            height: 1,
            pixels: [[0, 255, 255, 255], [255; 4]].concat(),
        })
    };
    let picture = item(Figure::Picture {
        picture: 0,
        at: Transform([80.0, 0.0, 0.0, -40.0, 0.0, 40.0]),
    });
    let mut upper = filled(rect(0.0, 0.0, 80.0, 20.0), YELLOW);
    upper.mixing = Mixing::Multiply;
    let mut masked = picture.clone();
    masked.mask = Some(0);
    let mut cut = picture.clone();
    cut.clip = Some(0);
    let show = |items: Vec<Item>| {
        let drawing = Drawing {
            pages: vec![Page {
                width: 100.0,
                height: 100.0,
                items,
                clips: vec![Clip {
                    path: vec![
                        Segment::Move([0.0, 0.0]),
                        Segment::Line([80.0, 0.0]),
                        Segment::Line([0.0, 40.0]),
                        Segment::Close,
                    ],
                    even_odd: false,
                    within: None,
                }],
                masks: vec![Mask {
                    items: vec![filled(rect(0.0, 0.0, 80.0, 20.0), [0.5; 3])],
                    by_light: true,
                }],
                ..Page::default()
            }],
            pictures: vec![Picture {
                name: "two".to_owned(),
                content: Arc::new([]),
            }],
            ..Drawing::default()
        };
        Sheet::all(&drawing).remove(0)
    };
    let mixed = show(vec![picture, upper]);
    assert!(near(seen_with(&mixed, [5.0, 10.0], &read), [0.0, 1.0, 0.0]));
    assert!(near(seen_with(&mixed, [75.0, 10.0], &read), YELLOW));
    let masked = show(vec![masked]);
    assert!(near(
        seen_with(&masked, [5.0, 10.0], &read),
        [0.5, 1.0, 1.0]
    ));
    assert!(near(seen_with(&masked, [5.0, 30.0], &read), [1.0; 3]));
    let cut = show(vec![cut]);
    assert!(near(seen_with(&cut, [5.0, 10.0], &read), CYAN));
    assert!(near(seen_with(&cut, [15.0, 38.0], &read), [1.0; 3]));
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
    item(Figure::Letter {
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
        ..item(Figure::Fill {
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
        ..item(Figure::Stroke {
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
        ..item(Figure::Fill {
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
    let sheet = page(Page {
        items: items.collect(),
        masks,
        ..Page::default()
    });
    // It is calculated, as far as the limits allow.
    let _ = seen(&sheet, [50.0, 50.0]);
    assert!(!sheet.marks.is_empty());
}
