//! What a user does with the pointer and the fingers (`CNV-001` to `CNV-075`), journeys CJ1 and CJ3.

use std::f32::consts::FRAC_PI_6;

use rune_kit_extended::model::canvas::{
    Canvas, Course, Dashes, Element, Form, Hand, Kind, Outline, group, move_part, turned,
};
use rune_kit_extended::rune::image::Pixels;
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{
    Key, KeyEvent, MagnifyEvent, Mods, PhysicalInput, PhysicalKeyCode, PointerButton, TouchPhase,
    WheelEvent,
};
use rune_kit_extended::view::canvas::{CanvasCommand, CanvasEvent, CanvasStyle, CanvasTool};

use crate::board::{
    Desk, arrow, assert_near, assert_points, connector, drawing, frame, full, id, ids, labelled,
    line, line_of, near, note, plain_look, shape, way_of,
};
use crate::drawing::picture;
use crate::support::{settle, type_text};

const SHIFT: Mods = Mods {
    shift: true,
    cmd: false,
    alt: false,
    ctrl: false,
    logo: false,
};
const ALT: Mods = Mods {
    shift: false,
    cmd: false,
    alt: true,
    ctrl: false,
    logo: false,
};

/// `CNV-001`
#[test]
fn cnv001_every_kind_of_element_can_be_drawn() {
    type Is = fn(&Form) -> bool;
    let kinds: [(CanvasTool, Is); 7] = [
        (CanvasTool::Rectangle, |f| *f == Form::Rectangle),
        (CanvasTool::Diamond, |f| *f == Form::Diamond),
        (CanvasTool::Ellipse, |f| *f == Form::Ellipse),
        (CanvasTool::Frame, |f| matches!(f, Form::Frame(_))),
        (CanvasTool::Arrow, |f| matches!(f, Form::Line(_))),
        (CanvasTool::Line, |f| matches!(f, Form::Line(_))),
        (CanvasTool::Pen, |f| matches!(f, Form::Pen(_))),
    ];
    for (tool, is) in kinds {
        let mut desk = Desk::open(&Canvas::new());
        desk.take(tool);
        desk.drag([100.0, 100.0], [300.0, 220.0]);
        let drawn: Vec<_> = desk.canvas().elements().cloned().collect();
        assert!(
            drawn.len() == 1 && is(&drawn[0].form),
            "{tool:?}: {drawn:?}"
        );
        let points = drawn[0].points();
        if matches!(tool, CanvasTool::Arrow | CanvasTool::Line) {
            assert_points(&points, &[[100.0, 100.0], [300.0, 220.0]], 0.6);
        }
    }
    let mut desk = Desk::open(&Canvas::new());
    desk.take(CanvasTool::Text);
    desk.press([200.0, 200.0]);
    type_text(&mut desk.rt, "Words");
    desk.press_ground();
    assert_eq!(desk.last().words().unwrap().text, "Words");
}

/// `CNV-001`: the host gives the picture when the canvas asks for it.
#[test]
fn cnv001_a_picture_of_the_host_is_put_on_the_canvas() {
    let mut desk = Desk::open(&Canvas::new());
    desk.take(CanvasTool::Image);
    desk.press([300.0, 200.0]);
    let at = desk.rt.state.events.iter().find_map(|e| match e {
        CanvasEvent::PictureWanted(at) => Some(*at),
        _ => None,
    });
    let at = at.unwrap_or_else(|| panic!("no picture wanted in {:?}", desk.rt.state.events));
    assert_near(&at, &[300.0, 200.0], 0.6);
    let pixels = Pixels::from_rgba(40, 20, vec![200; 40 * 20 * 4]);
    let new = desk
        .board()
        .put_image(picture(1), pixels, (40, 20), Some(at))
        .unwrap();
    settle(&mut desk.rt);
    let e = desk.get(new.as_str());
    assert!(matches!(e.form, Form::Image(_)));
    assert!(
        near(e.area[2] / e.area[3], 2.0, 0.05),
        "twice as wide as high: {:?}",
        e.area
    );
    assert!(desk.board().undo() && desk.canvas().is_empty());
}

/// `CNV-001`, `CNV-003`, `CNV-040`, `CNV-047`, CJ1
#[test]
fn cnv003_cj1_two_shapes_an_arrow_and_words() {
    let mut desk = Desk::open(&Canvas::new());
    let mut names = Vec::new();
    for (tool, from, to, words) in [
        (
            CanvasTool::Rectangle,
            [100.0, 100.0],
            [250.0, 200.0],
            "Start",
        ),
        (CanvasTool::Ellipse, [500.0, 100.0], [650.0, 200.0], "End"),
    ] {
        desk.take(tool);
        desk.drag(from, to);
        names.push(desk.last().id);
        assert_eq!(desk.chosen(), names[names.len() - 1..]);
        desk.key(Key::Enter);
        type_text(&mut desk.rt, words);
        desk.press_ground();
        assert_eq!(desk.last().label.unwrap().text, words);
    }
    desk.take(CanvasTool::Arrow);
    desk.drag([245.0, 150.0], [505.0, 150.0]);
    let before = desk.last();
    let ends = line_of(&before)
        .ends
        .map(|e| e.expect("the arrow holds on").to);
    assert_eq!(ends.to_vec(), names);
    desk.press_ground();
    desk.press([175.0, 120.0]);
    desk.drag([175.0, 120.0], [175.0, 420.0]);
    assert_near(&desk.get(names[0].as_str()).area[..2], &[100.0, 400.0], 1.0);
    let after = desk.last();
    assert_eq!(line_of(&after).ends[0].as_ref().unwrap().to, names[0]);
    let start = after.points()[0];
    // The end stands on the edge of the shape, at most the gap and a few points beside it.
    let inside = |by: f32| {
        start[0] >= 100.0 - by
            && start[0] <= 250.0 + by
            && start[1] >= 400.0 - by
            && start[1] <= 500.0 + by
    };
    assert!(
        inside(14.0) && !inside(-2.0),
        "{start:?} is on the edge of the moved shape"
    );
}

/// `CNV-012`: dashes of a line with corners, seen in the picture. Runs that start or end in a corner
/// count along the way as any other.
#[test]
fn cnv012_dashes_keep_their_length_around_corners() {
    // Legs of 83, 61, 97 and 71 points.
    let points = [
        [100.0, 100.0],
        [183.0, 100.0],
        [183.0, 161.0],
        [280.0, 161.0],
        [280.0, 232.0],
    ];
    let mut e = line("x", &points);
    (e.look.hand, e.look.dashes, e.look.width) = (Hand::Ruler, Dashes::Dashed, 2.0);
    connector(&mut e).course = Course::Sharp;
    let mut desk = Desk::open(&drawing([e, shape("far", [600.0, 400.0, 20.0, 20.0])]));
    assert!(near(desk.view_scale(), 1.0, 0.01), "life size");
    let darkness = pixels(&mut desk);
    let mut runs: Vec<(bool, f32)> = Vec::new();
    for leg in points.windows(2) {
        let length = (leg[1][0] - leg[0][0]).abs() + (leg[1][1] - leg[0][1]).abs();
        let steps = (length * 4.0) as u16;
        for step in 0..steps {
            let part = f32::from(step) / f32::from(steps);
            let at = desk.to_window([
                leg[0][0] + (leg[1][0] - leg[0][0]) * part,
                leg[0][1] + (leg[1][1] - leg[0][1]) * part,
            ]);
            let on = darkness(at);
            match runs.last_mut() {
                Some((before, run)) if *before == on => *run += 0.25,
                _ => runs.push((on, 0.25)),
            }
        }
    }
    assert!(runs.len() > 9, "dashes and gaps: {runs:?}");
    for kind in [true, false] {
        let inner: Vec<_> = runs[1..runs.len() - 1]
            .iter()
            .filter(|(on, _)| *on == kind)
            .map(|(_, run)| *run)
            .collect();
        let (least, most) = (
            inner.iter().copied().fold(f32::MAX, f32::min),
            inner.iter().copied().fold(0.0, f32::max),
        );
        assert!(most - least <= 2.5, "drawn: {kind}, {inner:?}");
    }
}

/// The window as a picture with two pixels for each point, and how many of them are in a line.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn paint(desk: &mut Desk) -> (Vec<u8>, usize) {
    let (w, h) = desk.rt.state.size;
    let (width, height) = ((w * 2.0) as u32, (h * 2.0) as u32);
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut desk.rt.text.atlas);
    let clear = desk.rt.clear_color();
    let scene = Scene::new(
        &desk.rt.instances,
        &desk.rt.text.atlas,
        &desk.rt.images,
        (width, height),
        clear,
    )
    .srgb_blend(true)
    .fade_stops(desk.rt.fade_stops())
    .spatial_nodes(desk.rt.spatial_nodes());
    let mut bytes = vec![0_u8; (width * height * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut bytes, width, height));
    (bytes, width as usize)
}

/// Paints the window and tells where it is darker than half way from its ground to its darkest point.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn pixels(desk: &mut Desk) -> impl Fn((f32, f32)) -> bool + use<> {
    let (bytes, width) = paint(desk);
    let light: Vec<u8> = bytes.as_chunks::<4>().0.iter().map(|p| p[1]).collect();
    // The ground is what most of the window shows, here the point beside the line.
    let ground = light[600 * width + 1200];
    move |(x, y)| {
        let at = (y * 2.0) as usize * width + (x * 2.0) as usize;
        light[at].abs_diff(ground) > ground / 2
    }
}

/// `CNV-020`
#[test]
fn cnv020_the_point_below_the_pointer_stays() {
    let at = (700.0, 200.0);
    for larger in [true, false] {
        for by_wheel in [false, true] {
            let mut desk = Desk::open(&drawing([shape("a", [0.0, 0.0, 400.0, 300.0])]));
            desk.press_ground();
            desk.rt.pointer_move(at.0, at.1);
            settle(&mut desk.rt);
            let ([x, y], scale) = desk.measure();
            let before = [(at.0 - x) / scale, (at.1 - y) / scale];
            desk.rt.pointer_move(at.0, at.1);
            settle(&mut desk.rt);
            if by_wheel {
                let mut wheel = WheelEvent::new(0.0, if larger { 60.0 } else { -60.0 });
                (wheel.x, wheel.y, wheel.mods) = (at.0, at.1, crate::board::CTRL);
                desk.rt.wheel_event(wheel);
            } else {
                let mut magnify = MagnifyEvent::new(if larger { 0.5 } else { -0.3 });
                (magnify.x, magnify.y) = at;
                desk.rt.magnify_event(magnify);
            }
            settle(&mut desk.rt);
            desk.measure_again();
            let ratio = desk.view_scale() / scale;
            assert!(
                if larger { ratio > 1.05 } else { ratio < 0.95 },
                "the scale changed by {ratio}"
            );
            let (x, y) = desk.to_window(before);
            assert_near(&[x, y], &[at.0, at.1], 1.5);
        }
    }
}

/// `CNV-020`: two fingers 200 points apart come 300 apart around the same middle.
#[test]
fn cnv020_the_point_between_two_fingers_stays() {
    let mut desk = Desk::open(&drawing([shape("a", [0.0, 0.0, 400.0, 300.0])]));
    desk.press_ground();
    let ([x, y], scale) = desk.measure();
    let middle = (600.0, 300.0);
    let before = [(middle.0 - x) / scale, (middle.1 - y) / scale];
    desk.rt.touch(1, TouchPhase::Started, 500.0, 300.0, 10.0);
    desk.rt.touch(2, TouchPhase::Started, 700.0, 300.0, 10.0);
    desk.rt.frame(1.0 / 60.0);
    for step in 1..=10_u8 {
        let by = f32::from(step) * 5.0;
        let time = 10.0 + f64::from(step) / 60.0;
        desk.rt.touch(1, TouchPhase::Moved, 500.0 - by, 300.0, time);
        desk.rt.touch(2, TouchPhase::Moved, 700.0 + by, 300.0, time);
        desk.rt.frame(1.0 / 60.0);
    }
    desk.rt.touch(1, TouchPhase::Ended, 450.0, 300.0, 10.5);
    desk.rt.touch(2, TouchPhase::Ended, 750.0, 300.0, 10.5);
    settle(&mut desk.rt);
    desk.measure_again();
    assert!(
        desk.view_scale() / scale > 1.3,
        "by about a half: {}",
        desk.view_scale() / scale
    );
    let (x, y) = desk.to_window(before);
    assert_near(&[x, y], &[middle.0, middle.1], 3.0);
}

/// `CNV-021`: 2,000 by 1,400 fits into 1,000 by 700 at a half, 10,000 would need a tenth.
#[test]
fn cnv021_the_first_look_shows_all_or_the_first_frame() {
    let desk = Desk::open(&drawing([shape("a", [300.0, 200.0, 200.0, 100.0])]));
    assert!(desk.view_scale() <= 1.001 && desk.shows([300.0, 200.0, 200.0, 100.0]));
    let desk = Desk::open(&drawing([shape("a", [-500.0, -200.0, 2_000.0, 1_400.0])]));
    assert!(desk.view_scale() <= 0.501 && desk.shows([-500.0, -200.0, 2_000.0, 1_400.0]));
    let wide = [
        shape("a", [0.0, 0.0, 10_000.0, 100.0]),
        frame("f", [4_000.0, 500.0, 600.0, 400.0]),
    ];
    let desk = Desk::open(&drawing(wide));
    assert!(desk.shows([4_000.0, 500.0, 600.0, 400.0]), "the frame");
    assert!(desk.view_scale() >= 0.3);
}

/// `CNV-021`
#[test]
fn cnv021_after_the_first_press_the_ground_stays() {
    let mut desk = Desk::open(&drawing([shape("a", [0.0, 0.0, 200.0, 100.0])]));
    desk.press_ground();
    let (origin, scale) = desk.measure();
    desk.board().edit(|canvas| {
        canvas
            .add(shape("far", [5_000.0, 3_000.0, 200.0, 100.0]))
            .unwrap()
    });
    settle(&mut desk.rt);
    let (now, same) = desk.measure();
    assert_near(&[now[0], now[1], same], &[origin[0], origin[1], scale], 0.2);
}

/// `CNV-022`: 3,000 elements stand where nobody looks.
#[test]
fn cnv022_only_what_shows_is_built() {
    let near_by = (0_u8..10).map(|i| {
        labelled(
            &format!("n{i}"),
            [f32::from(i) * 80.0, 100.0, 60.0, 40.0],
            "Words",
        )
    });
    let few: Vec<Element> = near_by.collect();
    let far = (0_u16..3_000).map(|i| {
        labelled(
            &format!("f{i}"),
            [
                f32::from(i % 60) * 80.0,
                20_000.0 + f32::from(i / 60) * 60.0,
                60.0,
                40.0,
            ],
            "Words",
        )
    });
    let many: Vec<Element> = few.iter().cloned().chain(far).collect();
    let count = |elements: Vec<Element>| {
        let mut desk = Desk::open(&drawing(elements));
        desk.press_ground();
        desk.board().show([0.0, 0.0, 800.0, 400.0]);
        settle(&mut desk.rt);
        desk.rt.elements().len()
    };
    let (few, many) = (count(few), count(many));
    assert!(
        many <= few + 20,
        "{few} for 10 elements and {many} for 3,010"
    );
}

/// The corner of an element, which counts from the left top one with the clock, where it shows.
fn corner(e: &Element, at: usize) -> [f32; 2] {
    let [x, y, w, h] = e.area;
    let flat = [[x, y], [x + w, y], [x + w, y + h], [x, y + h]][at];
    turned(flat, [x + w / 2.0, y + h / 2.0], e.angle)
}

/// `CNV-031`
#[test]
fn cnv031_the_opposite_corner_stays() {
    for angle in [0.0, FRAC_PI_6] {
        for at in 0..4 {
            let mut a = full("a", [200.0, 150.0, 200.0, 120.0]);
            let fill = a.look.fill;
            (a.angle, a.look) = (angle, plain_look());
            a.look.fill = fill;
            let mut desk = Desk::open(&drawing([a.clone()]));
            desk.focus();
            desk.choose(&["a"]);
            let (from, still) = (corner(&a, at), corner(&a, (at + 2) % 4));
            // Away from the middle, so that the shape becomes larger.
            let middle = [300.0, 210.0];
            let to = [
                from[0] + (from[0] - middle[0]) * 0.5,
                from[1] + (from[1] - middle[1]) * 0.5,
            ];
            desk.drag(from, to);
            let now = desk.get("a");
            assert!(
                now.area[2] > 210.0 && now.area[3] > 125.0,
                "corner {at} at {angle}: {:?}",
                now.area
            );
            assert_near(&corner(&now, (at + 2) % 4), &still, 0.6);
            assert_near(&corner(&now, at), &to, 8.0);
            assert!(near(now.angle, angle, 0.001));
        }
    }
}

/// `CNV-031`
#[test]
fn cnv031_the_opposite_side_stays() {
    for angle in [0.0, FRAC_PI_6] {
        let mut a = full("a", [200.0, 150.0, 200.0, 120.0]);
        a.angle = angle;
        let mut desk = Desk::open(&drawing([a.clone()]));
        desk.focus();
        desk.choose(&["a"]);
        let [p, q] = [corner(&a, 1), corner(&a, 2)];
        let from = [f32::midpoint(p[0], q[0]), f32::midpoint(p[1], q[1])];
        let to = [from[0] + 60.0 * angle.cos(), from[1] + 60.0 * angle.sin()];
        desk.drag(from, to);
        let now = desk.get("a");
        assert_near(&corner(&now, 0), &corner(&a, 0), 0.6);
        assert_near(&corner(&now, 3), &corner(&a, 3), 0.6);
        assert_near(&now.area[2..], &[260.0, 120.0], 2.0);
    }
}

/// `CNV-032`: 200 by 100 keeps twice as wide as high, and the middle at (300, 200).
#[test]
fn cnv032_shift_keeps_the_proportions_and_alt_the_middle() {
    let start = drawing([full("a", [200.0, 150.0, 200.0, 100.0])]);
    let pulled = |mods: Mods| {
        let mut desk = Desk::open(&start);
        desk.focus();
        desk.choose(&["a"]);
        desk.drag_holding(mods, [400.0, 250.0], [480.0, 270.0]);
        desk.get("a").area
    };
    let [x, y, w, h] = pulled(SHIFT);
    assert!(w > 210.0 && near(w / h, 2.0, 0.02), "{w} by {h}");
    assert_near(&[x, y], &[200.0, 150.0], 0.6);
    let [x, y, w, h] = pulled(ALT);
    assert!(w > 210.0);
    assert_near(&[x + w / 2.0, y + h / 2.0], &[300.0, 200.0], 0.6);
}

/// `CNV-040`
#[test]
fn cnv040_a_shape_is_drawn_from_corner_to_corner_and_chosen() {
    for (from, to) in [
        ([100.0, 100.0], [300.0, 220.0]),
        ([300.0, 220.0], [100.0, 100.0]),
        ([100.0, 220.0], [300.0, 100.0]),
    ] {
        for keeps in [false, true] {
            let mut desk = Desk::open(&Canvas::new());
            desk.board().set_keeps_tool(keeps);
            desk.take(CanvasTool::Diamond);
            desk.drag(from, to);
            let new = desk.last();
            assert_near(&new.area, &[100.0, 100.0, 200.0, 120.0], 0.6);
            assert_eq!(desk.chosen(), [new.id]);
            assert_eq!(
                desk.board().tool(),
                if keeps {
                    CanvasTool::Diamond
                } else {
                    CanvasTool::Select
                }
            );
        }
    }
}

/// `CNV-041`
#[test]
fn cnv041_a_press_sets_down_a_shape_of_the_usual_size() {
    let mut desk = Desk::open(&Canvas::new());
    let mut sizes = Vec::new();
    for at in [[200.0, 200.0], [600.0, 400.0]] {
        desk.take(CanvasTool::Rectangle);
        desk.press(at);
        let [x, y, w, h] = desk.last().area;
        assert!(w >= 20.0 && h >= 20.0);
        assert!(
            at[0] >= x - 0.6 && at[0] <= x + w + 0.6 && at[1] >= y - 0.6 && at[1] <= y + h + 0.6,
            "where it was pressed"
        );
        sizes.push([w, h]);
    }
    assert_eq!(desk.canvas().elements().len(), 2);
    assert_near(&sizes[0], &sizes[1], 0.01);
}

/// `CNV-042`
#[test]
fn cnv042_a_gesture_is_one_step() {
    let start = drawing([full("a", [200.0, 150.0, 200.0, 100.0])]);
    let gestures: [fn(&mut Desk); 3] = [
        |desk| desk.drag([300.0, 200.0], [420.0, 310.0]),
        |desk| desk.drag([400.0, 250.0], [460.0, 320.0]),
        |desk| {
            desk.take(CanvasTool::Ellipse);
            desk.drag([500.0, 300.0], [600.0, 400.0]);
        },
    ];
    for (at, gesture) in gestures.into_iter().enumerate() {
        let mut desk = Desk::open(&start);
        desk.focus();
        desk.choose(&["a"]);
        gesture(&mut desk);
        let after = desk.canvas();
        assert!(after != start, "gesture {at} changes something");
        assert!(
            desk.board().undo() && desk.canvas() == start,
            "one step back"
        );
        assert!(!desk.board().can_undo());
        assert!(desk.board().redo() && desk.canvas() == after && !desk.board().can_redo());
    }
}

/// `CNV-031`, `CNV-042`, CJ3
#[test]
fn cnv042_cj3_escape_calls_a_gesture_off() {
    let start = drawing([full("a", [200.0, 150.0, 200.0, 100.0])]);
    for (from, to) in [
        ([400.0, 250.0], [480.0, 330.0]),
        ([300.0, 200.0], [400.0, 350.0]),
    ] {
        let mut desk = Desk::open(&start);
        desk.focus();
        desk.choose(&["a"]);
        desk.down(from);
        desk.glide(from, to);
        desk.key(Key::Escape);
        desk.up(to);
        assert!(
            desk.canvas() == start && !desk.board().can_undo(),
            "nothing has changed"
        );
        desk.choose(&["a"]);
        desk.drag(from, to);
        assert!(desk.canvas() != start);
        desk.command('z');
        assert!(desk.canvas() == start, "the keys undo it");
    }
    let mut desk = Desk::open(&start);
    desk.focus();
    desk.take(CanvasTool::Rectangle);
    desk.down([500.0, 300.0]);
    desk.glide([500.0, 300.0], [600.0, 400.0]);
    desk.key(Key::Escape);
    desk.up([600.0, 400.0]);
    assert!(desk.canvas() == start && !desk.board().can_undo());
}

/// `CNV-043`
#[test]
fn cnv043_a_line_goes_on_from_press_to_press() {
    let points = [[100.0, 100.0], [300.0, 130.0], [250.0, 300.0]];
    for end in ["enter", "escape", "double"] {
        let mut desk = Desk::open(&Canvas::new());
        desk.take(CanvasTool::Line);
        for (at, point) in points.into_iter().enumerate() {
            if at == 2 && end == "double" {
                desk.double(point);
            } else {
                desk.press(point);
            }
        }
        match end {
            "enter" => desk.key(Key::Enter),
            "escape" => desk.key(Key::Escape),
            _ => {}
        }
        assert_eq!(desk.canvas().elements().len(), 1, "{end}");
        assert_points(&desk.last().points(), &points, 0.6);
        // A press now begins nothing and goes on with nothing.
        desk.press([600.0, 400.0]);
        assert_eq!(
            desk.canvas()
                .elements()
                .map(|e| e.points().len())
                .collect::<Vec<_>>(),
            [3],
            "{end}"
        );
    }
}

/// `CNV-044`
#[test]
fn cnv044_points_come_from_the_middle_and_go_onto_a_neighbor() {
    let mut desk = Desk::open(&drawing([line("x", &[[100.0, 100.0], [400.0, 100.0]])]));
    desk.focus();
    desk.choose(&["x"]);
    desk.drag([250.0, 100.0], [250.0, 250.0]);
    assert_points(
        &desk.get("x").points(),
        &[[100.0, 100.0], [250.0, 250.0], [400.0, 100.0]],
        1.0,
    );
    desk.choose(&["x"]);
    desk.drag([250.0, 250.0], [400.0, 100.0]);
    assert_points(
        &desk.get("x").points(),
        &[[100.0, 100.0], [400.0, 100.0]],
        1.0,
    );
}

/// `CNV-045`: the pointer is reported at both ends of its way only.
#[test]
fn cnv045_the_eraser_misses_nothing_between_two_reports() {
    let mut canvas = drawing([
        full("a", [100.0, 100.0, 50.0, 50.0]),
        full("b", [300.0, 100.0, 4.0, 50.0]),
        full("c", [300.0, 400.0, 50.0, 50.0]),
        full("beside", [200.0, 300.0, 50.0, 50.0]),
        line("x", &[[400.0, 50.0], [400.0, 200.0]]),
    ]);
    group(&mut canvas, &ids(&["b", "c"]));
    let mut desk = Desk::open(&canvas);
    desk.take(CanvasTool::Eraser);
    desk.down([50.0, 125.0]);
    let (x, y) = desk.to_window([500.0, 125.0]);
    desk.rt.pointer_move(x, y);
    desk.up([500.0, 125.0]);
    let left: Vec<_> = desk.canvas().elements().map(|e| e.id.clone()).collect();
    assert_eq!(left, ids(&["beside"]));
    assert!(desk.board().undo() && desk.canvas() == canvas, "one step");
}

/// `CNV-046`
#[test]
fn cnv046_a_group_is_chosen_as_a_whole_until_a_double_click() {
    let mut canvas = drawing([
        full("a", [100.0, 100.0, 90.0, 90.0]),
        full("b", [400.0, 100.0, 90.0, 90.0]),
    ]);
    group(&mut canvas, &ids(&["a", "b"]));
    let mut desk = Desk::open(&canvas);
    desk.focus();
    desk.press([145.0, 145.0]);
    let mut both = desk.chosen();
    both.sort_by(|a, b| a.as_str().cmp(b.as_str()));
    assert_eq!(both, ids(&["a", "b"]));
    desk.double([145.0, 145.0]);
    assert_eq!(desk.chosen(), ids(&["a"]));
}

/// `CNV-047`
#[test]
fn cnv047_an_empty_text_goes_away_and_a_shape_grows_with_its_label() {
    let mut desk = Desk::open(&drawing([full("a", [400.0, 100.0, 80.0, 40.0])]));
    for words in ["", "  "] {
        desk.take(CanvasTool::Text);
        desk.press([100.0, 200.0]);
        type_text(&mut desk.rt, words);
        desk.press_ground();
        assert_eq!(desk.canvas().elements().len(), 1, "{words:?} is no text");
    }
    desk.double([440.0, 120.0]);
    type_text(
        &mut desk.rt,
        "These are many more words than a shape of this size can hold",
    );
    desk.press_ground();
    let [_, _, w, h] = desk.get("a").area;
    assert!(w * h > 2.0 * 80.0 * 40.0, "it has grown to {w} by {h}");
}

/// `CNV-048`: the band reaches from (50, 50) to (350, 250).
#[test]
fn cnv048_alt_moves_a_copy_and_a_band_chooses_what_it_holds() {
    let start = drawing([
        full("a", [100.0, 100.0, 90.0, 90.0]),
        full("b", [220.0, 120.0, 90.0, 90.0]),
        full("c", [500.0, 100.0, 90.0, 90.0]),
    ]);
    let mut desk = Desk::open(&start);
    desk.focus();
    desk.drag([50.0, 50.0], [350.0, 250.0]);
    let mut chosen = desk.chosen();
    chosen.sort_by(|a, b| a.as_str().cmp(b.as_str()));
    assert_eq!(chosen, ids(&["a", "b"]));
    assert!(desk.canvas() == start);
    desk.press_ground();
    desk.drag_holding(ALT, [545.0, 145.0], [545.0, 345.0]);
    assert_near(&desk.get("c").area, &[500.0, 100.0, 90.0, 90.0], 0.01);
    assert_eq!(desk.canvas().elements().len(), 4);
    assert_near(&desk.last().area, &[500.0, 300.0, 90.0, 90.0], 1.0);
}

/// `CNV-049`
#[test]
fn cnv049_nothing_is_written_into_a_canvas_to_read() {
    let start = drawing([
        labelled("a", [200.0, 150.0, 200.0, 100.0], "Start"),
        note("n", [500.0, 150.0, 200.0, 200.0], "Milk"),
    ]);
    for (name, middle) in [("a", [300.0, 200.0]), ("n", [600.0, 250.0])] {
        let mut desk = Desk::open(&start);
        desk.board().set_read_only(true);
        desk.focus();
        desk.double(middle);
        type_text(&mut desk.rt, "New");
        desk.press_ground();
        assert!(desk.canvas() == start, "a double click on {name}");
        desk.take(CanvasTool::Select);
        desk.choose(&[name]);
        desk.key(Key::Enter);
        type_text(&mut desk.rt, "New");
        desk.press_ground();
        assert!(desk.canvas() == start, "Enter on {name}");
        desk.choose(&[name]);
        desk.board().run(CanvasCommand::Turn(Kind::Card));
        desk.board().run(CanvasCommand::Duplicate);
        desk.board().put_lines("one\ntwo", false);
        desk.rt.paste("three");
        settle(&mut desk.rt);
        assert!(desk.canvas() == start, "commands with {name}");
    }
}

/// `CNV-049`
#[test]
fn cnv049_locked_elements_and_a_canvas_to_read_do_not_change() {
    let mut a = full("a", [200.0, 150.0, 200.0, 100.0]);
    let free = drawing([a.clone()]);
    a.locked = true;
    let locked = drawing([a]);
    for (start, reads) in [(locked, false), (free, true)] {
        let mut desk = Desk::open(&start);
        desk.board().set_read_only(reads);
        desk.focus();
        desk.choose(&["a"]);
        desk.drag([300.0, 200.0], [420.0, 310.0]);
        desk.choose(&["a"]);
        desk.drag([400.0, 250.0], [460.0, 320.0]);
        desk.choose(&["a"]);
        desk.key(Key::Right);
        desk.key(Key::Delete);
        desk.take(CanvasTool::Eraser);
        desk.drag([150.0, 200.0], [450.0, 200.0]);
        assert!(desk.canvas() == start, "only read: {reads}");
        desk.board().set_tool(CanvasTool::Rectangle);
        desk.drag([500.0, 300.0], [600.0, 400.0]);
        assert_eq!(desk.canvas().elements().len(), if reads { 1 } else { 2 });
    }
}

/// `CNV-053`: the ground moves by what the pointer moves, whatever the tool.
#[test]
fn cnv053_the_space_bar_and_the_middle_button_move_the_drawing() {
    for tool in [
        CanvasTool::Select,
        CanvasTool::Rectangle,
        CanvasTool::Pen,
        CanvasTool::Eraser,
    ] {
        for by_space in [true, false] {
            let start = drawing([full("a", [200.0, 150.0, 200.0, 100.0])]);
            let mut desk = Desk::open(&start);
            desk.focus();
            let (before, _) = desk.measure();
            let start = desk.canvas();
            desk.take(tool);
            let (from, to) = ([300.0, 200.0], [420.0, 290.0]);
            if by_space {
                space(&mut desk, true);
                desk.down(from);
                desk.glide(from, to);
                desk.up(to);
                space(&mut desk, false);
            } else {
                let ((x, y), (right, bottom)) = (desk.to_window(from), desk.to_window(to));
                desk.rt.pointer_move(x, y);
                desk.rt.button_down(x, y, PointerButton::Middle);
                desk.rt.frame(1.0 / 60.0);
                for step in 1..=10_u8 {
                    let part = f32::from(step) / 10.0;
                    desk.rt
                        .pointer_move(x + (right - x) * part, y + (bottom - y) * part);
                    desk.rt.frame(1.0 / 60.0);
                }
                desk.rt.button_up(right, bottom, PointerButton::Middle);
                settle(&mut desk.rt);
            }
            assert!(desk.canvas() == start, "{tool:?} draws nothing");
            let (after, scale) = desk.measure();
            assert_near(
                &[after[0] - before[0], after[1] - before[1]],
                &[120.0 * scale, 90.0 * scale],
                3.0,
            );
        }
    }
}

fn space(desk: &mut Desk, pressed: bool) {
    let text = pressed.then(|| " ".to_owned());
    desk.rt.physical_input(PhysicalInput::Key {
        key: PhysicalKeyCode::Space,
        mods: Mods::NONE,
        pressed,
        repeat: false,
        text,
        consumed_mods: Mods::NONE,
    });
    let key = KeyEvent {
        key: Key::Text(" ".to_owned()),
        mods: Mods::NONE,
    };
    if pressed {
        desk.rt.key(key);
    } else {
        desk.rt.key_up(key);
    }
    settle(&mut desk.rt);
}

/// `CNV-069`
#[test]
fn cnv069_an_element_belongs_to_the_frame_it_lies_in_from_the_same_step_on() {
    let start = drawing([
        full("a", [50.0, 100.0, 60.0, 60.0]),
        frame("f", [300.0, 50.0, 300.0, 300.0]),
    ]);
    let mut desk = Desk::open(&start);
    desk.focus();
    desk.drag([80.0, 130.0], [450.0, 200.0]);
    assert_eq!(desk.get("a").frame, Some(id("f")));
    assert!(
        desk.board().undo() && desk.canvas() == start,
        "one step for both"
    );
    assert!(desk.board().redo());
    settle(&mut desk.rt);
    desk.press_ground();
    desk.drag([450.0, 200.0], [80.0, 130.0]);
    assert_eq!(desk.get("a").frame, None);
    desk.take(CanvasTool::Ellipse);
    desk.drag([350.0, 100.0], [400.0, 150.0]);
    let drawn = desk
        .canvas()
        .elements()
        .find(|e| e.form == Form::Ellipse)
        .unwrap()
        .clone();
    assert_eq!(drawn.frame, Some(id("f")), "what is drawn in it");
}

/// `CNV-073`
#[test]
fn cnv073_a_double_click_takes_a_point_away() {
    let mut desk = Desk::open(&drawing([line(
        "x",
        &[[100.0, 100.0], [250.0, 250.0], [400.0, 100.0]],
    )]));
    desk.focus();
    desk.choose(&["x"]);
    desk.double([250.0, 250.0]);
    assert_points(
        &desk.get("x").points(),
        &[[100.0, 100.0], [400.0, 100.0]],
        0.6,
    );
}

fn elbow(name: &str, from: [f32; 2], to: [f32; 2]) -> Element {
    let mut x = arrow(name, &[from, to], None, None);
    connector(&mut x).course = Course::Elbow;
    x
}

/// The longest part of an elbow line that is no end, and its middle.
fn inner_part(e: &Element) -> (usize, [f32; 2], bool) {
    let way = way_of(e);
    let long =
        |at: usize| (way[at + 1][0] - way[at][0]).abs() + (way[at + 1][1] - way[at][1]).abs();
    let part = (1..way.len() - 2)
        .max_by(|a, b| long(*a).total_cmp(&long(*b)))
        .expect("a part between two others");
    let [a, b] = [way[part], way[part + 1]];
    (
        part,
        [f32::midpoint(a[0], b[0]), f32::midpoint(a[1], b[1])],
        near(a[0], b[0], 0.01),
    )
}

/// `CNV-073`
#[test]
fn cnv073_a_double_click_frees_a_part_that_was_moved() {
    let mut canvas = drawing([elbow("x", [100.0, 100.0], [500.0, 400.0])]);
    let free = way_of(canvas.get(&id("x")).unwrap());
    let (part, [x, y], upright) = inner_part(canvas.get(&id("x")).unwrap());
    assert!(
        move_part(
            &mut canvas,
            &id("x"),
            part,
            if upright {
                [x + 90.0, y]
            } else {
                [x, y + 90.0]
            }
        )
        .is_some()
    );
    let mut desk = Desk::open(&canvas);
    desk.focus();
    desk.choose(&["x"]);
    let (_, at, _) = inner_part(&desk.get("x"));
    desk.double(at);
    assert!(line_of(&desk.get("x")).pinned.is_empty());
    assert_points(&way_of(&desk.get("x")), &free, 0.6);
}

/// `CNV-074`
#[test]
fn cnv074_an_arrow_from_an_element_to_itself_goes_around_its_corner() {
    let mut desk = Desk::open(&drawing([full("a", [200.0, 200.0, 200.0, 120.0])]));
    desk.take(CanvasTool::Arrow);
    desk.down([395.0, 260.0]);
    desk.glide([395.0, 260.0], [480.0, 150.0]);
    desk.glide([480.0, 150.0], [300.0, 205.0]);
    desk.up([300.0, 205.0]);
    let e = desk.last();
    let ends = line_of(&e).ends.map(|end| end.expect("it holds on").to);
    assert_eq!(ends, [id("a"), id("a")]);
    let way = way_of(&e);
    let out = |p: &[f32; 2]| p[0] > 400.0 && p[1] < 200.0;
    assert!(
        way.iter().any(out),
        "past the corner at (400, 200): {way:?}"
    );
}

/// `CNV-075`
#[test]
fn cnv075_each_shape_grows_until_its_label_fits() {
    let place = |at: usize| {
        [
            (at % 8) as f32 * 1_000.0,
            (at / 8) as f32 * 1_000.0,
            60.0,
            40.0,
        ]
    };
    let start = drawing(
        Outline::ALL
            .iter()
            .enumerate()
            .map(|(at, o)| Element::new(id(o.name()), Form::Shape(*o), place(at))),
    );
    let mut desk = Desk::open(&start);
    desk.focus();
    for (at, outline) in Outline::ALL.iter().enumerate() {
        desk.choose(&[outline.name()]);
        desk.key(Key::Enter);
        type_text(&mut desk.rt, "Words that need more room");
        desk.press_ground();
        let e = desk.get(outline.name());
        assert_eq!(
            e.label.as_ref().expect("a label").text,
            "Words that need more room",
            "{outline:?}"
        );
        let [x, y, w, h] = place(at);
        desk.board()
            .show([x - 200.0, y - 200.0, w + 400.0, h + 400.0]);
        settle(&mut desk.rt);
        desk.measure_again();
        let room = outline.room([e.area[2], e.area[3]]);
        let (left, top) = desk.to_window([e.area[0] + room[0], e.area[1] + room[1]]);
        let (right, bottom) =
            desk.to_window([e.area[0] + room[0] + room[2], e.area[1] + room[1] + room[3]]);
        let all = desk.rt.elements();
        let shown: Vec<_> = all
            .iter()
            .filter(|e| {
                e.text.as_deref().is_some_and(|t| {
                    "Words that need more room".contains(t.trim()) && !t.trim().is_empty()
                })
            })
            .collect();
        assert!(!shown.is_empty(), "{outline:?} shows its label");
        for text in shown {
            let [x, y, w, h] = text.rect;
            let fits =
                x >= left - 1.5 && y >= top - 1.5 && x + w <= right + 1.5 && y + h <= bottom + 1.5;
            assert!(
                fits && !text.text_cut,
                "{outline:?}: {:?} in {left}, {top}, {right}, {bottom}",
                text.rect
            );
        }
    }
}

/// `CNV-134`
#[test]
fn cnv134_an_elbow_arrow_is_drawn_by_a_drag_or_two_presses() {
    for by_drag in [true, false] {
        let mut desk = Desk::open(&Canvas::new());
        desk.board().set_style(CanvasStyle {
            course: Course::Elbow,
            ..CanvasStyle::default()
        });
        desk.take(CanvasTool::Arrow);
        if by_drag {
            desk.drag([100.0, 100.0], [500.0, 400.0]);
        } else {
            desk.press([100.0, 100.0]);
            desk.press([500.0, 400.0]);
        }
        let e = desk.last();
        assert_eq!(line_of(&e).course, Course::Elbow);
        let way = way_of(&e);
        assert_near(&way[0], &[100.0, 100.0], 0.6);
        assert_near(way.last().unwrap(), &[500.0, 400.0], 0.6);
        assert!(
            way.windows(2)
                .all(|p| near(p[0][0], p[1][0], 0.02) || near(p[0][1], p[1][1], 0.02)),
            "{way:?}"
        );
        // It has ended, so that the next press draws nothing more.
        desk.press_ground();
        assert_eq!(desk.canvas().elements().len(), 1);
    }
}

/// `CNV-134`
#[test]
fn cnv134_parts_and_ends_of_an_elbow_arrow_are_moved_by_their_handles() {
    let mut desk = Desk::open(&drawing([elbow("x", [100.0, 100.0], [500.0, 400.0])]));
    desk.focus();
    desk.choose(&["x"]);
    let (_, [x, y], upright) = inner_part(&desk.get("x"));
    let to = if upright {
        [x + 90.0, y]
    } else {
        [x, y + 90.0]
    };
    desk.drag([x, y], to);
    let moved = desk.get("x");
    assert!(!line_of(&moved).pinned.is_empty());
    let axis = usize::from(!upright);
    assert!(
        way_of(&moved)
            .windows(2)
            .any(|p| near(p[0][axis], to[axis], 1.0) && near(p[1][axis], to[axis], 1.0)),
        "{:?}",
        way_of(&moved)
    );
    desk.choose(&["x"]);
    desk.drag([500.0, 400.0], [560.0, 330.0]);
    desk.choose(&["x"]);
    desk.drag([100.0, 100.0], [60.0, 150.0]);
    let way = way_of(&desk.get("x"));
    assert_near(&way[0], &[60.0, 150.0], 1.0);
    assert_near(way.last().unwrap(), &[560.0, 330.0], 1.0);
}
