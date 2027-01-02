//! `image-editing@v1`: edits as a value, what they do to the pixels, and the editor.

use rune_kit_extended::model::viewers::{ImageEdits, ImageMark, MarkForm, RasterImage};
use rune_kit_extended::rune::{ElementInfo, Runtime};
use rune_kit_extended::view::messages::ViewerMessages;
use rune_kit_extended::view::viewers::{
    ImageEditor, ImageEditorEvent, ImageEditorState, ImageTool,
};

use crate::support::{press, press_with, settle};
use crate::tools::*;

const RED: [u8; 3] = [255, 0, 0];
const WHITE: [u8; 3] = [255, 255, 255];

/// An image whose pixels have the color that `color` gives for their column and row.
fn image(width: u32, height: u32, color: impl Fn(u32, u32) -> [u8; 3]) -> RasterImage {
    let places = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
    let bytes = places.flat_map(|(x, y)| {
        let [r, g, b] = color(x, y);
        [r, g, b, 255]
    });
    RasterImage::new(width, height, bytes.collect()).unwrap()
}

/// Every pixel has its own color.
fn numbered(width: u32, height: u32) -> RasterImage {
    image(width, height, |x, y| [x as u8 * 20, y as u8 * 20, 100])
}

fn at(image: &RasterImage, x: u32, y: u32) -> [u8; 3] {
    let place = ((y * image.size().0 + x) * 4) as usize;
    image.rgba()[place..place + 3].try_into().unwrap()
}

fn mark(form: MarkForm) -> ImageMark {
    ImageMark {
        form,
        color: RED,
        width: 0.05,
    }
}

/// What the edits make of an image of 200 by 200 white pixels.
fn marked(form: MarkForm) -> RasterImage {
    let mut edits = ImageEdits::default();
    edits.add(mark(form)).unwrap();
    edits.apply(&image(200, 200, |_, _| WHITE))
}

/// `IME-002`: quarters to both sides, and the mirror image.
#[test]
fn ime002_images_turn_and_mirror() {
    let (w, h) = (5, 3);
    let old = numbered(w, h);
    let same = |new: &RasterImage, size: (u32, u32), from: &dyn Fn(u32, u32) -> (u32, u32)| {
        assert_eq!(new.size(), size);
        for y in 0..size.1 {
            for x in 0..size.0 {
                let (column, row) = from(x, y);
                assert_eq!(at(new, x, y), at(&old, column, row), "{x}, {y}");
            }
        }
    };
    let mut edits = ImageEdits::default();
    assert!(edits.is_empty());
    edits.turn_right();
    assert_eq!(edits.turned_size((w, h)), (h, w));
    // To the right the lower left corner comes to the upper left one.
    same(&edits.apply(&old), (h, w), &|x, y| (y, h - 1 - x));
    edits.turn_left();
    same(&edits.apply(&old), (w, h), &|x, y| (x, y));
    edits.turn_left();
    same(&edits.apply(&old), (h, w), &|x, y| (w - 1 - y, x));
    edits.turn_left();
    same(&edits.apply(&old), (w, h), &|x, y| (w - 1 - x, h - 1 - y));
    let mut edits = ImageEdits::default();
    edits.mirror();
    assert!(edits.mirrored() && !edits.is_empty());
    same(&edits.apply(&old), (w, h), &|x, y| (w - 1 - x, y));
    edits.mirror();
    same(&edits.apply(&old), (w, h), &|x, y| (x, y));
}

/// `IME-002`: a cut keeps its part of the image and at least 2 percent of each side.
#[test]
fn ime002_images_are_cut() {
    let old = numbered(10, 8);
    let mut edits = ImageEdits::default();
    assert_eq!(edits.crop(), [0.0, 0.0, 1.0, 1.0]);
    // The contract does not say whether the last two numbers are a size or a corner. For a cut that
    // begins at the upper left corner both are the same.
    edits.set_crop([0.0, 0.0, 0.5, 0.25]);
    let new = edits.apply(&old);
    assert_eq!(new.size(), (5, 2));
    assert_eq!(
        (at(&new, 0, 0), at(&new, 4, 1)),
        (at(&old, 0, 0), at(&old, 4, 1))
    );
    edits.set_crop([0.0, 0.0, 0.0, 0.001]);
    let crop = edits.crop();
    assert!(
        close(crop[2], 0.02, 0.001) && close(crop[3], 0.02, 0.001),
        "{crop:?}"
    );
    assert_eq!(edits.apply(&image(100, 200, |_, _| WHITE)).size(), (2, 4));
}

/// `IME-003`: marks stay on what they mark when the image is turned, mirrored and cut.
#[test]
fn ime003_marks_keep_their_place() {
    let white = image(40, 20, |_, _| WHITE);
    let mut edits = ImageEdits::default();
    edits
        .add(mark(MarkForm::Cover([0.0, 0.0, 0.5, 0.5])))
        .unwrap();
    let red = |edits: &ImageEdits, x: u32, y: u32| at(&edits.apply(&white), x, y) == RED;
    assert!(red(&edits, 5, 5) && !red(&edits, 30, 5) && !red(&edits, 5, 15));
    edits.turn_right();
    // The upper left quarter is now the upper right one of an image of 20 by 40.
    assert!(red(&edits, 15, 5) && !red(&edits, 5, 5) && !red(&edits, 15, 30));
    edits.mirror();
    assert!(red(&edits, 5, 5) && !red(&edits, 15, 5) && !red(&edits, 5, 30));
    edits.set_crop([0.0, 0.0, 1.0, 0.75]);
    assert_eq!(edits.apply(&white).size(), (20, 30));
    assert!(red(&edits, 5, 5) && !red(&edits, 5, 25));
}

/// `IME-004`: the marks are drawn in their color, the first four with their width, which is 10 pixels
/// here: 0.05 of 200.
#[test]
fn ime004_marks_are_drawn() {
    let pen = marked(MarkForm::Pen(vec![[0.1, 0.5], [0.5, 0.5], [0.9, 0.5]]));
    assert_eq!((at(&pen, 100, 100), at(&pen, 60, 103)), (RED, RED));
    assert_eq!((at(&pen, 100, 110), at(&pen, 5, 100)), (WHITE, WHITE));
    let arrow = marked(MarkForm::Arrow([0.1, 0.5], [0.9, 0.5]));
    assert_eq!(at(&arrow, 60, 100), RED);
    let rows = |from: u32, to: u32| {
        let places = (from..to).flat_map(|x| (0..200).map(move |y| (x, y)));
        places.filter(|(x, y)| at(&arrow, *x, *y) != WHITE).count()
    };
    assert!(rows(140, 180) > rows(20, 60) + 50, "the head is at the end");
    let area = [0.0, 0.0, 0.5, 0.5];
    let rectangle = marked(MarkForm::Rectangle(area));
    assert_eq!((at(&rectangle, 99, 50), at(&rectangle, 50, 99)), (RED, RED));
    assert_eq!(
        (at(&rectangle, 50, 50), at(&rectangle, 120, 50)),
        (WHITE, WHITE)
    );
    let ellipse = marked(MarkForm::Ellipse(area));
    assert_eq!((at(&ellipse, 99, 50), at(&ellipse, 50, 99)), (RED, RED));
    for (x, y) in [(50, 50), (4, 4), (97, 97), (120, 50)] {
        assert_eq!(at(&ellipse, x, y), WHITE, "{x}, {y}");
    }
    let cover = marked(MarkForm::Cover(area));
    for (x, y) in [(0, 0), (50, 50), (98, 98), (1, 98)] {
        assert_eq!(at(&cover, x, y), RED, "{x}, {y}");
    }
    assert_eq!(at(&cover, 103, 50), WHITE);
    let thick = |width: f32| {
        let mut edits = ImageEdits::default();
        let form = MarkForm::Pen(vec![[0.1, 0.5], [0.9, 0.5]]);
        edits
            .add(ImageMark {
                form,
                color: [0, 0, 255],
                width,
            })
            .unwrap();
        let drawn = edits.apply(&image(200, 200, |_, _| WHITE));
        (0..200).filter(|y| at(&drawn, 100, *y)[0] < 128).count()
    };
    assert!((9..=11).contains(&thick(0.05)) && (19..=21).contains(&thick(0.1)));
}

/// `IME-005`: the new image holds nothing of what was covered or cut away: two images that differ only
/// there become the same.
#[test]
fn ime005_nothing_of_what_was_covered_is_left() {
    let secret = |color: [u8; 3]| {
        image(10, 10, move |x, y| {
            if x < 3 && y < 3 || x >= 8 {
                color
            } else {
                WHITE
            }
        })
    };
    let mut edits = ImageEdits::default();
    // 3.3 pixels wide and high, so that its edge lies within a pixel.
    edits
        .add(mark(MarkForm::Cover([0.0, 0.0, 0.33, 0.33])))
        .unwrap();
    edits.set_crop([0.0, 0.0, 0.8, 1.0]);
    for turned in [false, true] {
        let (one, two) = (
            edits.apply(&secret([0, 0, 0])),
            edits.apply(&secret([9, 200, 90])),
        );
        assert_eq!(one.size(), two.size());
        assert!(one.rgba() == two.rgba(), "turned: {turned}");
        assert_eq!(one.rgba().len(), 10 * 8 * 4);
        edits.turn_left();
    }
}

/// `IME-001`: the image of the host stays as it is.
#[test]
fn ime001_the_image_of_the_host_stays() {
    let old = numbered(5, 3);
    let before = old.rgba().to_vec();
    let mut edits = ImageEdits::default();
    edits.turn_right();
    edits
        .add(mark(MarkForm::Cover([0.0, 0.0, 1.0, 1.0])))
        .unwrap();
    let _ = edits.apply(&old);
    assert!(old.rgba() == before && old.size() == (5, 3));
    let kept = ImageEditorState::with_edits(&old, edits.clone());
    assert_eq!(kept.edits().marks().len(), 1);
    assert_eq!(kept.edits().turns(), edits.turns());
}

/// `IME-010`: images that are empty, too large or do not fit their bytes are refused.
#[test]
fn ime010_bad_images_are_refused() {
    assert_eq!(code(RasterImage::new(0, 5, vec![])), "invalid_domain");
    assert_eq!(code(RasterImage::new(5, 0, vec![])), "invalid_domain");
    assert_eq!(code(RasterImage::new(2, 2, vec![0; 15])), "invalid_domain");
    assert_eq!(code(RasterImage::new(2, 2, vec![0; 17])), "invalid_domain");
    assert_eq!(code(RasterImage::new(2, 2, vec![0; 16])), "accepted");
    assert_eq!(
        code(RasterImage::new(8_000, 8_000, vec![0; 256_000_000])),
        "accepted"
    );
    assert_eq!(
        limit(RasterImage::new(64_000_001, 1, vec![0; 256_000_004])),
        "image_pixels"
    );
}

/// `IME-010`: 500 marks and 5,000 points of a line are taken, and not one more; places are finite.
#[test]
fn ime010_marks_have_limits() {
    let line = |points: usize| {
        mark(MarkForm::Pen(
            (0..points).map(|at| [at as f32 / 9_000.0, 0.5]).collect(),
        ))
    };
    let mut edits = ImageEdits::default();
    assert_eq!(limit(edits.add(line(5_001))), "mark_points");
    assert_eq!(limit(edits.add(line(5_000))), "accepted");
    assert_eq!(limit(edits.replace(0, line(5_001))), "mark_points");
    for form in [
        MarkForm::Arrow([f32::NAN, 0.0], [1.0, 1.0]),
        MarkForm::Pen(vec![[0.0, 0.0], [f32::INFINITY, 0.0]]),
        MarkForm::Cover([0.0, 0.0, f32::NAN, 1.0]),
    ] {
        assert_eq!(code(edits.add(mark(form))), "non_finite");
    }
    assert_eq!(edits.marks().len(), 1);
    let cover = || mark(MarkForm::Cover([0.0, 0.0, 0.1, 0.1]));
    for _ in 1..500 {
        edits.add(cover()).unwrap();
    }
    assert_eq!(limit(edits.add(cover())), "image_marks");
    assert_eq!(edits.marks().len(), 500);
    edits.remove(499);
    assert_eq!(limit(edits.add(cover())), "accepted");
}

// The editor

struct Desk {
    editor: ImageEditorState,
    events: Vec<ImageEditorEvent>,
    touch: bool,
}

fn view(s: &Desk, _: &mut Cx<Desk>) -> El {
    let kit = kit().with_touch_controls(s.touch);
    let mut layer = Vec::new();
    let main = ImageEditor::new(
        "edit",
        "Photo",
        |s: &Desk| &s.editor,
        |s: &mut Desk| &mut s.editor,
    )
    .on_event(|s: &mut Desk, event, _| s.events.push(event))
    .build_in(s, &kit, &mut layer);
    with_layers(main, layer)
}

const WIDTH: u32 = 1000;
const HEIGHT: u32 = 800;
/// A color that nothing else in the window has.
const PHOTO: [u8; 3] = [40, 200, 160];

fn photo() -> RasterImage {
    image(300, 200, |_, _| PHOTO)
}

fn desk(edits: ImageEdits) -> Runtime<Desk> {
    let editor = ImageEditorState::with_edits(&photo(), edits);
    let size = (WIDTH as f32, HEIGHT as f32);
    start(
        Desk {
            editor,
            events: Vec::new(),
            touch: false,
        },
        view,
        size,
    )
}

fn window() -> Runtime<Desk> {
    desk(ImageEdits::default())
}

fn text() -> ViewerMessages {
    ViewerMessages::default()
}

/// Where the image shows: left, top, width and height. Its color stands nowhere else.
fn stage(rt: &mut Runtime<Desk>) -> [f32; 4] {
    let all = picture(rt, WIDTH, HEIGHT);
    let is = |c: &[u8; 3]| (0..3).all(|part| c[part].abs_diff(PHOTO[part]) <= 6);
    let places = all.iter().enumerate().filter(|(_, c)| is(c));
    let bounds = places.fold([WIDTH, HEIGHT, 0, 0], |b, (at, _)| {
        let (x, y) = (at as u32 % WIDTH, at as u32 / WIDTH);
        [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)]
    });
    assert!(bounds[2] > bounds[0] + 50, "the image shows");
    let [left, top, right, bottom] = bounds.map(|side| side as f32);
    [left, top, right - left + 1.0, bottom - top + 1.0]
}

/// The place in the window for shares of the image.
fn place(stage: [f32; 4], x: f32, y: f32) -> (f32, f32) {
    (stage[0] + stage[2] * x, stage[1] + stage[3] * y)
}

fn choose(rt: &mut Runtime<Desk>, tool: ImageTool) {
    rt.state.editor.set_tool(tool);
    settle(rt);
}

/// Draws with a tool from one place of the image to another.
fn draw(rt: &mut Runtime<Desk>, tool: ImageTool, from: [f32; 2], to: [f32; 2]) {
    let stage = stage(rt);
    choose(rt, tool);
    drag(
        rt,
        place(stage, from[0], from[1]),
        place(stage, to[0], to[1]),
    );
}

fn marks(rt: &Runtime<Desk>) -> Vec<ImageMark> {
    rt.state.editor.edits().marks().cloned().collect()
}

fn near(one: [f32; 2], two: [f32; 2]) -> bool {
    close(one[0], two[0], 0.03) && close(one[1], two[1], 0.03)
}

/// A control with this name, whatever its role.
fn control(rt: &Runtime<Desk>, name: &str) -> ElementInfo {
    let all = live(rt)
        .into_iter()
        .filter(|e| e.focusable && e.visible[2] > 1.0);
    let mut all = all.filter(|e| e.accessible_name.as_deref() == Some(name));
    all.next().unwrap_or_else(|| panic!("no control {name}"))
}

fn use_control(rt: &mut Runtime<Desk>, name: &str) {
    let at = middle(control(rt, name).rect);
    click_at(rt, at);
}

/// `IME-002`, `IME-020`, `IME-021`: buttons turn and mirror, each one step; undo and redo go through
/// them, and a new edit ends the way forward.
#[test]
fn ime020_each_edit_is_one_step() {
    let mut rt = window();
    assert!(!rt.state.editor.can_undo() && !rt.state.editor.can_redo());
    use_control(&mut rt, &text().image_right);
    assert_eq!(rt.state.editor.edits().turned_size((300, 200)), (200, 300));
    use_control(&mut rt, &text().image_left);
    assert_eq!(rt.state.editor.edits().turned_size((300, 200)), (300, 200));
    use_control(&mut rt, &text().image_mirror);
    assert!(rt.state.editor.edits().mirrored());
    use_control(&mut rt, &text().image_undo);
    assert!(!rt.state.editor.edits().mirrored());
    use_control(&mut rt, &text().image_undo);
    assert_eq!(rt.state.editor.edits().turned_size((300, 200)), (200, 300));
    use_control(&mut rt, &text().image_redo);
    assert_eq!(rt.state.editor.edits().turned_size((300, 200)), (300, 200));
    assert!(rt.state.editor.can_redo());
    use_control(&mut rt, &text().image_right);
    assert!(!rt.state.editor.can_redo());
    for _ in 0..3 {
        assert!(rt.state.editor.can_undo());
        rt.state.editor.undo();
    }
    assert!(!rt.state.editor.can_undo() && rt.state.editor.edits().is_empty());
}

/// `IME-004`, IJ2.1: an arrow, a box, an ellipse, a cover and a line are drawn where the pointer goes.
#[test]
fn ime004_tools_draw_their_marks() {
    let (from, to) = ([0.2, 0.3], [0.6, 0.7]);
    for tool in [
        ImageTool::Arrow,
        ImageTool::Rectangle,
        ImageTool::Ellipse,
        ImageTool::Cover,
        ImageTool::Pen,
    ] {
        let mut rt = window();
        draw(&mut rt, tool, from, to);
        let all = marks(&rt);
        assert_eq!(all.len(), 1);
        match &all[0].form {
            MarkForm::Arrow(start, end) => {
                assert!(tool == ImageTool::Arrow && near(*start, from) && near(*end, to));
            }
            MarkForm::Pen(points) => {
                assert!(tool == ImageTool::Pen && points.len() > 1);
                assert!(near(points[0], from) && near(*points.last().unwrap(), to));
            }
            MarkForm::Rectangle(area) | MarkForm::Ellipse(area) | MarkForm::Cover(area) => {
                assert!(near([area[0], area[1]], from), "{area:?}");
                // The last two numbers are a size or the other corner.
                let size = near([area[2], area[3]], [0.4, 0.4]);
                assert!(size || near([area[2], area[3]], to), "{area:?}");
            }
            _ => panic!("another form"),
        }
        assert!(rt.state.editor.can_undo());
        rt.state.editor.undo();
        assert!(
            marks(&rt).is_empty() && !rt.state.editor.can_undo(),
            "one step"
        );
    }
}

/// `IME-004`, `IME-032`: colors and widths have names, and a mark is drawn in those that are chosen.
#[test]
fn ime032_colors_and_widths_have_names() {
    let words = text();
    let mut rt = window();
    choose(&mut rt, ImageTool::Arrow);
    let mut colors = Vec::new();
    for name in [
        &words.image_red,
        &words.image_orange,
        &words.image_blue,
        &words.image_black,
        &words.image_white,
    ] {
        use_control(&mut rt, name);
        draw(&mut rt, ImageTool::Arrow, [0.2, 0.2], [0.7, 0.6]);
        let color = marks(&rt).last().unwrap().color;
        assert!(!colors.contains(&color), "{name}");
        colors.push(color);
    }
    assert!(
        colors[0][0] > colors[0][2] && colors[2][2] > colors[2][0],
        "red and blue"
    );
    let mut widths = Vec::new();
    for name in [&words.image_thin, &words.image_medium, &words.image_thick] {
        use_control(&mut rt, name);
        draw(&mut rt, ImageTool::Arrow, [0.2, 0.2], [0.7, 0.6]);
        widths.push(marks(&rt).last().unwrap().width);
    }
    assert!(widths[0] < widths[1] && widths[1] < widths[2], "{widths:?}");
}

/// `IME-002`, `IME-020`, IJ1.1: the image is cut in the shape 1:1, that is undone, and it is cut
/// freely.
#[test]
fn ime002_the_image_is_cut_in_a_shape_and_freely() {
    let mut rt = window();
    choose(&mut rt, ImageTool::Crop);
    if text_of(&rt, "1:1").is_none() {
        use_control(&mut rt, &text().image_shape);
    }
    let square = text_of(&rt, "1:1").expect("the shape 1:1").rect;
    click_at(&mut rt, middle(square));
    let size = rt.state.editor.edits().apply(&photo()).size();
    assert!(size.0.abs_diff(size.1) <= 1 && size.0 > 20, "{size:?}");
    while rt.state.editor.can_undo() {
        rt.state.editor.undo();
    }
    assert_eq!(rt.state.editor.edits().crop(), [0.0, 0.0, 1.0, 1.0]);
    let mut rt = window();
    let area = stage(&mut rt);
    choose(&mut rt, ImageTool::Crop);
    // The cut has a handle at its lower right corner.
    drag(&mut rt, place(area, 0.995, 0.995), place(area, 0.6, 0.5));
    let size = rt.state.editor.edits().apply(&photo()).size();
    assert!(
        size.0.abs_diff(180) <= 12 && size.1.abs_diff(100) <= 10,
        "{size:?}"
    );
    rt.state.editor.undo();
    assert!(!rt.state.editor.can_undo(), "the cut was one step");
}

/// `IME-020`: a drag that is called off changes nothing.
#[test]
fn ime020_a_drag_that_is_called_off_changes_nothing() {
    for tool in [ImageTool::Arrow, ImageTool::Pen, ImageTool::Crop] {
        let mut rt = window();
        let area = stage(&mut rt);
        choose(&mut rt, tool);
        let from = if tool == ImageTool::Crop { 0.995 } else { 0.3 };
        hold(&mut rt, place(area, from, from), place(area, 0.6, 0.6));
        rt.cancel_pointer();
        settle(&mut rt);
        assert!(rt.state.editor.edits().is_empty() && !rt.state.editor.can_undo());
    }
}

/// `IME-010`: a line drawn by hand ends at 5,000 points and stays; the editor says so.
#[test]
fn ime010_a_long_line_ends_and_stays() {
    let mut rt = window();
    let area = stage(&mut rt);
    choose(&mut rt, ImageTool::Pen);
    let at = |step: u16| {
        let turn = f32::from(step) * 0.35;
        let far = 0.1 + 0.3 * f32::from(step % 97) / 97.0;
        place(area, 0.5 + far * turn.cos(), 0.5 + far * turn.sin())
    };
    let first = at(0);
    rt.pointer_move(first.0, first.1);
    rt.pointer_down(first.0, first.1);
    for step in 1..5_600 {
        let (x, y) = at(step);
        rt.pointer_move(x, y);
    }
    settle(&mut rt);
    let last = at(5_600);
    rt.pointer_up(last.0, last.1);
    settle(&mut rt);
    let all = marks(&rt);
    assert_eq!(all.len(), 1);
    let MarkForm::Pen(points) = &all[0].form else {
        panic!("a line")
    };
    assert!(
        points.len() <= 5_000 && points.len() > 1_000,
        "{} points",
        points.len()
    );
    assert!(heard(&mut rt, &text().image_long));
}

/// `IME-010`: with 500 marks no further one fits, and the editor says so.
#[test]
fn ime010_the_editor_says_when_it_is_full() {
    let mut edits = ImageEdits::default();
    for _ in 0..500 {
        edits
            .add(mark(MarkForm::Cover([0.0, 0.0, 0.05, 0.05])))
            .unwrap();
    }
    let mut rt = desk(edits);
    let area = stage(&mut rt);
    choose(&mut rt, ImageTool::Arrow);
    drag(&mut rt, place(area, 0.4, 0.4), place(area, 0.8, 0.8));
    assert_eq!(marks(&rt).len(), 500);
    assert!(heard(&mut rt, &text().image_full));
}

/// `IME-022`, `IME-003`, IJ4.1: a mark is chosen on the image and moved, and it stays on what it marks
/// when the image turns.
#[test]
fn ime022_marks_are_moved_on_the_image() {
    let mut rt = window();
    let area = stage(&mut rt);
    draw(&mut rt, ImageTool::Cover, [0.1, 0.1], [0.3, 0.3]);
    choose(&mut rt, ImageTool::Select);
    drag(&mut rt, place(area, 0.2, 0.2), place(area, 0.5, 0.6));
    let all = marks(&rt);
    assert_eq!(all.len(), 1);
    let MarkForm::Cover(moved) = all[0].form else {
        panic!("a cover")
    };
    assert!(near([moved[0], moved[1]], [0.4, 0.5]), "{moved:?}");
    let color = all[0].color;
    let drawn = |rt: &Runtime<Desk>, x: u32, y: u32| {
        at(&rt.state.editor.edits().apply(&photo()), x, y) == color
    };
    // The middle of the cover, at a half and six tenths of 300 by 200.
    assert!(drawn(&rt, 150, 120) && !drawn(&rt, 60, 40));
    use_control(&mut rt, &text().image_right);
    // A quarter to the right brings (x, y) to (200 - y, x).
    assert!(drawn(&rt, 80, 150));
}

/// `IME-022`, `IME-032`: the list below the image names the marks; one is chosen there and removed.
#[test]
fn ime022_marks_are_chosen_and_removed_in_a_list() {
    let mut rt = window();
    draw(&mut rt, ImageTool::Arrow, [0.1, 0.1], [0.4, 0.4]);
    draw(&mut rt, ImageTool::Ellipse, [0.5, 0.5], [0.9, 0.9]);
    choose(&mut rt, ImageTool::Select);
    let bottom = {
        let area = stage(&mut rt);
        area[1] + area[3] - 1.0
    };
    let entry = live(&rt).into_iter().find(|e| {
        let name = e.accessible_name.as_deref().unwrap_or("");
        e.focusable && e.rect[1] >= bottom && name.contains(&text().image_arrow)
    });
    let entry = entry.expect("the arrow in the list");
    click_at(&mut rt, middle(entry.rect));
    use_control(&mut rt, &text().image_remove);
    let all = marks(&rt);
    assert!(matches!(
        &all[..],
        [ImageMark {
            form: MarkForm::Ellipse(_),
            ..
        }]
    ));
    rt.state.editor.undo();
    assert_eq!(marks(&rt).len(), 2);
}

/// `IME-032`: what the list says about a mark changes when the mark is chosen.
#[test]
fn ime032_the_list_tells_the_chosen_mark() {
    let mut rt = window();
    draw(&mut rt, ImageTool::Arrow, [0.1, 0.1], [0.4, 0.4]);
    draw(&mut rt, ImageTool::Ellipse, [0.5, 0.5], [0.9, 0.9]);
    choose(&mut rt, ImageTool::Select);
    let bottom = {
        let area = stage(&mut rt);
        area[1] + area[3] - 1.0
    };
    let entry = |rt: &mut Runtime<Desk>, name: &str| {
        let all = live(rt).into_iter();
        let mut all = all.filter(|e| {
            let named = e.accessible_name.as_deref().unwrap_or("");
            e.focusable && e.rect[1] >= bottom && named.contains(name)
        });
        all.next().unwrap_or_else(|| panic!("{name} in the list"))
    };
    // What the list says as a whole: the entries with their states and the words around them.
    let told = |rt: &mut Runtime<Desk>| {
        let all = crate::support::nodes(rt).into_iter();
        all.map(|node| told_of(&node)).collect::<Vec<_>>()
    };
    let mut seen = Vec::new();
    for name in [&text().image_arrow, &text().image_ellipse] {
        let at = middle(entry(&mut rt, name).rect);
        click_at(&mut rt, at);
        seen.push(told(&mut rt));
    }
    assert_ne!(seen[0], seen[1], "the choice is told");
}

/// `IME-022`: the pointer changes the size of a chosen mark at its lower right corner.
#[test]
fn ime022_marks_change_their_size_on_the_image() {
    let mut rt = window();
    let area = stage(&mut rt);
    draw(&mut rt, ImageTool::Cover, [0.2, 0.2], [0.5, 0.5]);
    choose(&mut rt, ImageTool::Select);
    click_at(&mut rt, place(area, 0.35, 0.35));
    drag(&mut rt, place(area, 0.5, 0.5), place(area, 0.8, 0.7));
    let all = marks(&rt);
    assert_eq!(all.len(), 1);
    let now = corners(&all[0].form);
    assert!(near([now[0], now[1]], [0.2, 0.2]), "{now:?}");
    assert!(near([now[2], now[3]], [0.8, 0.7]), "{now:?}");
}

/// `IME-031`: Ctrl as well as Cmd with Z takes the last step back.
#[test]
fn ime031_both_keys_undo() {
    for mac in [false, true] {
        let mut rt = window();
        choose(&mut rt, ImageTool::Rectangle);
        focus_image(&mut rt);
        press(&mut rt, Key::Enter);
        assert_eq!(marks(&rt).len(), 1);
        command_on(&mut rt, mac, 'z', false);
        assert!(marks(&rt).is_empty(), "on a Mac: {mac}");
    }
}

/// Gives the image the focus.
fn focus_image(rt: &mut Runtime<Desk>) {
    enter_pane(rt);
}

/// `IME-031`, `IME-022`, IJ3.1: with the keyboard a mark is added in the middle, moved, changed in size
/// and removed, and the last step is undone.
#[test]
fn ime031_marks_need_no_pointer() {
    for tool in [
        ImageTool::Arrow,
        ImageTool::Rectangle,
        ImageTool::Ellipse,
        ImageTool::Cover,
        ImageTool::Pen,
    ] {
        let mut rt = window();
        choose(&mut rt, tool);
        focus_image(&mut rt);
        press(&mut rt, Key::Enter);
        assert_eq!(marks(&rt).len(), 1);
        // A middle that is a sum of corners fits a size as well as a corner for the last two.
        let shape = |rt: &Runtime<Desk>| corners(&marks(rt)[0].form);
        let first = shape(&rt);
        let centre = [
            f32::midpoint(first[0], first[2]),
            f32::midpoint(first[1], first[3]),
        ];
        assert!(
            close(centre[0], 0.5, 0.05) && close(centre[1], 0.5, 0.05),
            "{first:?}"
        );
        press(&mut rt, Key::Right);
        press(&mut rt, Key::Down);
        let second = shape(&rt);
        assert!(second[0] > first[0] && second[1] > first[1]);
        assert!(
            close(second[2] - second[0], first[2] - first[0], 0.001),
            "only moved"
        );
        press_with(&mut rt, Key::Right, SHIFT);
        let third = shape(&rt);
        assert!(
            (third[2] - third[0]) > (second[2] - second[0]) + 0.000_1,
            "{second:?} {third:?}"
        );
        command(&mut rt, 'z', false);
        assert!(close(shape(&rt)[2], second[2], 0.000_1));
        press(&mut rt, Key::Delete);
        assert!(marks(&rt).is_empty());
        command(&mut rt, 'z', false);
        assert_eq!(marks(&rt).len(), 1);
    }
}

/// Left, top, right and bottom of a mark. The editor and the model measure areas alike: which of the
/// two readings of an area holds is told by a mark that the keyboard puts in the middle.
fn corners(form: &MarkForm) -> [f32; 4] {
    let around = |points: &[[f32; 2]]| {
        points
            .iter()
            .fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, p| {
                [
                    b[0].min(p[0]),
                    b[1].min(p[1]),
                    b[2].max(p[0]),
                    b[3].max(p[1]),
                ]
            })
    };
    match form {
        MarkForm::Arrow(from, to) => around(&[*from, *to]),
        MarkForm::Pen(points) => around(points),
        MarkForm::Rectangle(area) | MarkForm::Ellipse(area) | MarkForm::Cover(area) => {
            if is_size() {
                [area[0], area[1], area[0] + area[2], area[1] + area[3]]
            } else {
                *area
            }
        }
        _ => panic!("another form"),
    }
}

/// Whether the last two numbers of an area are its size: a cover from the middle of the image with
/// half of its size then reaches the lower right corner.
fn is_size() -> bool {
    let drawn = marked(MarkForm::Cover([0.5, 0.5, 0.5, 0.5]));
    at(&drawn, 180, 180) == RED
}

/// `IME-031`: the arrow keys change the size of the cut with Shift and move it without.
#[test]
fn ime031_the_cut_needs_no_pointer() {
    let mut rt = window();
    choose(&mut rt, ImageTool::Crop);
    focus_image(&mut rt);
    let size = |rt: &Runtime<Desk>| rt.state.editor.edits().apply(&photo()).size();
    for _ in 0..3 {
        press_with(&mut rt, Key::Left, SHIFT);
        press_with(&mut rt, Key::Up, SHIFT);
    }
    let smaller = size(&rt);
    assert!(smaller.0 < 300 && smaller.1 < 200, "{smaller:?}");
    let before = rt.state.editor.edits().crop();
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Left);
    press(&mut rt, Key::Right);
    let after = rt.state.editor.edits().crop();
    assert!(after[0] > before[0] && close(after[1], before[1], 0.000_1));
    let now = size(&rt);
    assert!(
        now.0.abs_diff(smaller.0) <= 1 && now.1 == smaller.1,
        "only moved"
    );
}

/// `IME-023`, IJ2.1: saving gives the edits to the host, cancelling tells it, and both change nothing.
#[test]
fn ime023_the_host_gets_the_edits() {
    let mut rt = window();
    draw(&mut rt, ImageTool::Arrow, [0.1, 0.1], [0.4, 0.4]);
    draw(&mut rt, ImageTool::Cover, [0.5, 0.5], [0.9, 0.9]);
    use_control(&mut rt, &text().image_save);
    let [ImageEditorEvent::Saved(edits)] = &rt.state.events[..] else {
        panic!("one event")
    };
    assert_eq!(edits.marks().len(), 2);
    let saved = edits.apply(&photo());
    let cover = edits.marks().last().unwrap().color;
    // The middle of the cover is at seven tenths of 300 by 200.
    assert_eq!(at(&saved, 210, 140), cover);
    assert_eq!(saved.size(), (300, 200));
    rt.state.events.clear();
    use_control(&mut rt, &text().image_cancel);
    assert!(matches!(rt.state.events[..], [ImageEditorEvent::Cancelled]));
    assert_eq!(marks(&rt).len(), 2);
}

/// `IME-030`: everything fits into 360 points, with controls of 44 points for touch.
#[test]
fn ime030_everything_fits_a_phone() {
    for tool in [
        ImageTool::Select,
        ImageTool::Crop,
        ImageTool::Arrow,
        ImageTool::Cover,
    ] {
        let mut edits = ImageEdits::default();
        edits
            .add(mark(MarkForm::Arrow([0.1, 0.1], [0.5, 0.5])))
            .unwrap();
        let editor = ImageEditorState::with_edits(&photo(), edits);
        let desk = Desk {
            editor,
            events: Vec::new(),
            touch: true,
        };
        let mut rt = start(desk, view, (360.0, 800.0));
        choose(&mut rt, tool);
        assert_fits(&rt, 360.0);
        assert_touch(&rt);
    }
}

/// `IME-030`: a handle of the cut takes the pointer within the least size for touch: 15 points beside
/// the corner, which is less than half of 44.
#[test]
fn ime030_handles_are_large_enough() {
    let mut rt = window();
    let area = stage(&mut rt);
    choose(&mut rt, ImageTool::Crop);
    let corner = place(area, 1.0, 1.0);
    let from = (corner.0 - 15.0, corner.1 - 15.0);
    drag(&mut rt, from, (from.0 - 90.0, from.1 - 70.0));
    let size = rt.state.editor.edits().apply(&photo()).size();
    assert!(size.0 < 295 && size.1 < 195, "{size:?}");
}
