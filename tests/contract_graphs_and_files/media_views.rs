//! `media-views@v1`: a carousel of images and the comparison of two.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{ElementInfo, Pixels, Runtime, col};
use rune_kit_extended::view::messages::{Messages, ViewerMessages};
use rune_kit_extended::view::viewers::{
    Carousel, CarouselState, CompareState, ImageCompare, MediaItem,
};

use crate::support::{nodes, press, settle, swipe};
use crate::tools::*;

const WIDTH: u32 = 800;
const HEIGHT: u32 = 700;
const ONE: [u8; 3] = [210, 30, 120];
const TWO: [u8; 3] = [20, 190, 90];

fn plain(width: u32, height: u32, color: [u8; 3]) -> Pixels {
    let [r, g, b] = color;
    Pixels::from_rgba(
        width,
        height,
        [r, g, b, 255].repeat((width * height) as usize),
    )
}

struct Desk {
    items: Vec<MediaItem>,
    carousel: CarouselState,
    shown: Vec<Id>,
    touch: bool,
}

fn view(s: &Desk, _: &mut Cx<Desk>) -> El {
    let kit = kit().with_touch_controls(s.touch);
    let carousel = Carousel::new(
        "media",
        "Harbour",
        |s: &Desk| &s.carousel,
        |s: &mut Desk| &mut s.carousel,
        |s: &Desk| s.items.as_slice(),
    );
    let carousel = carousel
        .on_shown(|s: &mut Desk, id, _| s.shown.push(id))
        .build(s, &kit);
    col().w_full().h_full().child(carousel)
}

/// A wide image, a high one, one that failed and one on its way.
fn items() -> Vec<MediaItem> {
    vec![
        MediaItem::new("crane", "A yellow crane")
            .image(plain(400, 100, ONE))
            .caption("The crane"),
        MediaItem::new("ship", "A ship at night")
            .image(plain(100, 200, TWO))
            .caption("The ship"),
        MediaItem::new("quay", "An empty quay")
            .failed("The archive is closed")
            .caption("The quay"),
        MediaItem::new("gull", "A white gull").caption("The gull"),
    ]
}

fn window() -> Runtime<Desk> {
    let desk = Desk {
        items: items(),
        carousel: CarouselState::default(),
        shown: Vec::new(),
        touch: false,
    };
    start(desk, view, (WIDTH as f32, HEIGHT as f32))
}

fn text() -> ViewerMessages {
    ViewerMessages::default()
}

/// Which image shows; before the first change the state may hold none, and the first one shows.
fn shown(rt: &Runtime<Desk>) -> String {
    let state = rt.state.carousel.shown();
    state.map_or("crane".into(), |id| id.as_str().to_owned())
}

/// Left, top, right and bottom of the largest area of this color, without the strip of small images:
/// the rows in which most of the color stands.
fn area(rt: &mut Runtime<Desk>, color: [u8; 3]) -> Option<[u32; 4]> {
    let all = picture(rt, WIDTH, HEIGHT);
    let is = |x: u32, y: u32| {
        let c = all[(y * WIDTH + x) as usize];
        (0..3).all(|part| c[part].abs_diff(color[part]) <= 4)
    };
    let spans: Vec<Option<(u32, u32)>> = (0..HEIGHT)
        .map(|y| {
            let columns: Vec<u32> = (0..WIDTH).filter(|x| is(*x, y)).collect();
            Some((*columns.first()?, *columns.last()?))
        })
        .collect();
    let mut best: Option<[u32; 4]> = None;
    let mut start = None;
    for y in 0..=HEIGHT as usize {
        match (spans.get(y).copied().flatten(), start) {
            (Some(_), None) => start = Some(y),
            (None, Some(from)) => {
                let rows = &spans[from..y];
                let left = rows.iter().flatten().map(|span| span.0).min()?;
                let right = rows.iter().flatten().map(|span| span.1).max()?;
                let size = |b: [u32; 4]| (b[2] - b[0] + 1) * (b[3] - b[1] + 1);
                let found = [left, from as u32, right, y as u32 - 1];
                if best.is_none_or(|old| size(old) < size(found)) {
                    best = Some(found);
                }
                start = None;
            }
            _ => {}
        }
    }
    best
}

/// `MVW-001`, `MVW-002`, `MVW-010`, MJ1.1: one image shows whole, with its description, its title and
/// its place.
#[test]
fn mvw010_one_image_shows_whole() {
    let mut rt = window();
    let [left, top, right, bottom] = area(&mut rt, ONE).expect("the first image shows");
    let (width, height) = ((right - left + 1) as f32, (bottom - top + 1) as f32);
    assert!(
        width > 200.0 && close(width / height, 4.0, 0.15),
        "{width} by {height}"
    );
    assert!(nodes(&mut rt).iter().any(|n| {
        n["role"] == "image"
            && n["name"]
                .as_str()
                .is_some_and(|name| name.contains("A yellow crane"))
    }));
    assert!(says(&mut rt, "The crane"));
    assert!(tells(&mut rt, &text().carousel_place));
    let place = words(&mut rt)
        .into_iter()
        .filter(|said| fills(&text().carousel_place, said));
    assert!(
        place
            .into_iter()
            .any(|said| said.contains('1') && said.contains('4'))
    );
    press_named(&mut rt, "button", &text().carousel_next);
    let [left, top, right, bottom] = area(&mut rt, TWO).expect("the second image shows");
    let (width, height) = ((right - left + 1) as f32, (bottom - top + 1) as f32);
    assert!(close(height / width, 2.0, 0.1), "{width} by {height}");
    assert!(says(&mut rt, "The ship"));
}

/// `MVW-002`, MJ1.1: an image that failed says so with the reason, and one on its way says that.
#[test]
fn mvw002_images_say_what_keeps_them() {
    let mut rt = window();
    rt.state.carousel.show(id("quay"));
    settle(&mut rt);
    assert!(says(&mut rt, "The archive is closed"));
    rt.state.carousel.show(id("gull"));
    settle(&mut rt);
    assert!(!says(&mut rt, "The archive is closed"));
    assert!(says(&mut rt, &Messages::default().loading));
}

/// `MVW-010`: when the shown image leaves the list, the first one shows.
#[test]
fn mvw010_the_first_shows_when_the_shown_one_leaves() {
    let mut rt = window();
    rt.state.carousel.show(id("ship"));
    settle(&mut rt);
    rt.state.items.remove(1);
    settle(&mut rt);
    assert!(says(&mut rt, "The crane") && area(&mut rt, ONE).is_some());
}

/// Something that takes a press and has this name, the smallest one.
fn small(rt: &Runtime<Desk>, name: &str) -> ElementInfo {
    let all = live(rt).into_iter().filter(|e| {
        e.focusable
            && e.accessible_name
                .as_deref()
                .is_some_and(|n| n.contains(name))
    });
    let size = |e: &ElementInfo| e.rect[2] * e.rect[3];
    let found = all.min_by(|a, b| size(a).total_cmp(&size(b)));
    found.unwrap_or_else(|| panic!("nothing to press named {name}"))
}

/// `MVW-011`, MJ1.1: buttons and the strip show another image, each told once. At an end the button
/// does nothing and keeps the focus.
#[test]
fn mvw011_buttons_and_the_strip_show_images() {
    let mut rt = window();
    press_named(&mut rt, "button", &text().carousel_next);
    press_named(&mut rt, "button", &text().carousel_previous);
    assert_eq!(rt.state.shown, [id("ship"), id("crane")]);
    press_named(&mut rt, "button", &text().carousel_previous);
    assert_eq!((rt.state.shown.len(), shown(&rt)), (2, "crane".into()));
    let at = middle(small(&rt, "A white gull").rect);
    click_at(&mut rt, at);
    assert_eq!(rt.state.shown.last(), Some(&id("gull")));
    assert_eq!(rt.state.shown.len(), 3);
    let on_next = |rt: &Runtime<Desk>| {
        let now = live(rt).into_iter().find(|e| e.focused);
        now.is_some_and(|e| e.accessible_name.as_deref() == Some(text().carousel_next.as_str()))
    };
    for _ in 0..40 {
        if on_next(&rt) {
            break;
        }
        press(&mut rt, Key::Tab);
    }
    assert!(on_next(&rt), "the button takes the focus at the end");
    press(&mut rt, Key::Enter);
    assert!(on_next(&rt) && rt.state.shown.len() == 3);
}

/// `MVW-011`, MJ2.1: the arrow keys, Home and End go through the images.
#[test]
fn mvw011_keys_show_images() {
    let mut rt = window();
    let at = middle(small(&rt, "A yellow crane").rect);
    click_at(&mut rt, at);
    rt.state.shown.clear();
    for (key, wanted) in [
        (Key::Right, "ship"),
        (Key::Right, "quay"),
        (Key::Left, "ship"),
        (Key::End, "gull"),
        (Key::Home, "crane"),
    ] {
        press(&mut rt, key);
        assert_eq!(rt.state.shown.last(), Some(&id(wanted)));
    }
    assert_eq!(rt.state.shown.len(), 5);
}

/// `MVW-011`, MJ3.1: a swipe shows the next image, and one back the one before.
#[test]
fn mvw011_a_swipe_shows_the_next_image() {
    let mut rt = window();
    let [left, top, right, bottom] = area(&mut rt, ONE).unwrap();
    let (x, y) = ((left + right) as f32 / 2.0, (top + bottom) as f32 / 2.0);
    swipe(&mut rt, (x + 120.0, y), (x - 120.0, y), 10.0);
    settle(&mut rt);
    assert_eq!(rt.state.shown, [id("ship")]);
    swipe(&mut rt, (x - 120.0, y), (x + 120.0, y), 20.0);
    settle(&mut rt);
    assert_eq!(rt.state.shown, [id("ship"), id("crane")]);
}

/// `MVW-012`: two minutes without an action change no image.
#[test]
fn mvw012_the_carousel_does_not_move_by_itself() {
    let mut rt = window();
    for _ in 0..120 {
        rt.frame(1.0);
    }
    assert!(rt.state.shown.is_empty() && shown(&rt) == "crane");
}

// The comparison

struct Pair {
    after: (u32, u32),
    state: CompareState,
    touch: bool,
}

fn compare(s: &Pair, _: &mut Cx<Pair>) -> El {
    let kit = kit().with_touch_controls(s.touch);
    let before = MediaItem::new("before", "Before the work").image(plain(300, 200, ONE));
    let after = MediaItem::new("after", "After the work").image(plain(s.after.0, s.after.1, TWO));
    let view = ImageCompare::new(
        "pair",
        before,
        after,
        |s: &Pair| &s.state,
        |s: &mut Pair| &mut s.state,
    );
    col().w_full().h_full().child(view.build(s, &kit))
}

fn pair(after: (u32, u32)) -> Runtime<Pair> {
    let desk = Pair {
        after,
        state: CompareState::default(),
        touch: false,
    };
    start(desk, compare, (WIDTH as f32, HEIGHT as f32))
}

/// Left, top, right and bottom of both images together, and how many pixels each has.
fn stage(rt: &mut Runtime<Pair>) -> ([f32; 4], [usize; 2]) {
    let all = picture(rt, WIDTH, HEIGHT);
    let of = |color: [u8; 3]| {
        let is = move |c: &[u8; 3]| (0..3).all(|part| c[part].abs_diff(color[part]) <= 4);
        all.iter()
            .enumerate()
            .filter(move |(_, c)| is(c))
            .map(|(at, _)| at as u32)
    };
    let both = of(ONE).chain(of(TWO));
    let bounds = both.fold([WIDTH, HEIGHT, 0, 0], |b, at| {
        let (x, y) = (at % WIDTH, at / WIDTH);
        [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)]
    });
    (
        bounds.map(|side| side as f32),
        [of(ONE).count(), of(TWO).count()],
    )
}

fn slider(rt: &Runtime<Pair>) -> ElementInfo {
    live(rt)
        .into_iter()
        .find(|e| e.role == "slider")
        .expect("a slider")
}

/// `MVW-013`, MJ4.1: the line starts in the middle and follows a press and a drag, from edge to edge.
#[test]
fn mvw013_the_line_follows_the_pointer() {
    let mut rt = pair((300, 200));
    assert!(close(rt.state.state.at(), 0.5, 0.000_1));
    let (area, count) = stage(&mut rt);
    let share = count[0] as f32 / (count[0] + count[1]) as f32;
    assert!(close(share, 0.5, 0.05), "{count:?}");
    let place = |x: f32| (area[0] + (area[2] - area[0]) * x, (area[1] + area[3]) / 2.0);
    click_at(&mut rt, place(0.25));
    assert!(
        close(rt.state.state.at(), 0.25, 0.02),
        "{}",
        rt.state.state.at()
    );
    let (_, count) = stage(&mut rt);
    let first = count[0] as f32 / (count[0] + count[1]) as f32;
    assert!(
        close(first, 0.25, 0.05) || close(first, 0.75, 0.05),
        "{count:?}"
    );
    drag(&mut rt, place(0.25), place(0.8));
    assert!(
        close(rt.state.state.at(), 0.8, 0.02),
        "{}",
        rt.state.state.at()
    );
    for (to, wanted) in [(1.3, 1.0), (-0.2, 0.0)] {
        let from = place(rt.state.state.at().clamp(0.02, 0.98));
        drag(&mut rt, from, place(to));
        assert!(
            close(rt.state.state.at(), wanted, 0.001),
            "{}",
            rt.state.state.at()
        );
    }
}

/// `MVW-013`: a drag that is called off puts the line back.
#[test]
fn mvw013_a_called_off_drag_puts_the_line_back() {
    let mut rt = pair((300, 200));
    let (area, _) = stage(&mut rt);
    let place = |x: f32| (area[0] + (area[2] - area[0]) * x, (area[1] + area[3]) / 2.0);
    hold(&mut rt, place(0.5), place(0.9));
    assert!(rt.state.state.at() > 0.7);
    rt.cancel_pointer();
    settle(&mut rt);
    assert!(close(rt.state.state.at(), 0.5, 0.000_1));
}

/// `MVW-013`, MJ4.1: the line is a slider with its share as value, and the arrow keys lead it from one
/// edge to the other.
#[test]
fn mvw013_the_line_is_a_slider() {
    let mut rt = pair((300, 200));
    let value = |rt: &mut Runtime<Pair>| {
        let all = nodes(rt);
        let found = all
            .iter()
            .find(|n| n["role"] == "slider")
            .expect("a slider");
        format!("{} {}", found["value"], found["name"])
    };
    let said = value(&mut rt);
    assert!(said.contains("50") || said.contains("0.5"), "{said}");
    assert!(slider(&rt).focusable);
    for _ in 0..40 {
        press(&mut rt, Key::Tab);
        if slider(&rt).focused {
            break;
        }
    }
    assert!(slider(&rt).focused);
    press(&mut rt, Key::Right);
    assert!(rt.state.state.at() > 0.5);
    for (key, wanted) in [(Key::Left, 0.0), (Key::Right, 1.0)] {
        for _ in 0..200 {
            tap_key(&mut rt, key.clone());
        }
        assert!(close(rt.state.state.at(), wanted, 0.000_1));
    }
}

/// `MVW-014`: the first image gives the shape, and a second of another shape is told.
#[test]
fn mvw014_another_shape_is_told() {
    let mut rt = pair((600, 400));
    assert!(!tells(&mut rt, &text().compare_sizes), "the same shape");
    let mut rt = pair((200, 200));
    assert!(tells(&mut rt, &text().compare_sizes));
    let (area, _) = stage(&mut rt);
    let shape = (area[2] - area[0] + 1.0) / (area[3] - area[1] + 1.0);
    assert!(close(shape, 1.5, 0.05), "300 by 200: {area:?}");
}

/// `MVW-020`: both views fit into 360 points, with controls of 44 points for touch and 8 points apart.
#[test]
fn mvw020_everything_fits_a_phone() {
    let desk = Desk {
        items: items(),
        carousel: CarouselState::default(),
        shown: Vec::new(),
        touch: true,
    };
    let rt = start(desk, view, (360.0, 700.0));
    assert_fits(&rt, 360.0);
    assert_touch(&rt);
    assert_apart(&rt);
    let desk = Pair {
        after: (200, 200),
        state: CompareState::default(),
        touch: true,
    };
    let rt = start(desk, compare, (360.0, 700.0));
    assert_fits(&rt, 360.0);
    assert_touch(&rt);
}
