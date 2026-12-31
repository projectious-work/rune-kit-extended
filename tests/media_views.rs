//! The carousel and the comparison of two images (`media-views@v1`), without a window.

#![allow(clippy::unwrap_used)]
#![cfg(feature = "viewers")]

#[path = "support/viewer.rs"]
mod viewer;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{Cx, El, Key, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::viewers::{
    Carousel, CarouselState, CompareState, ImageCompare, MediaItem,
};
use viewer::{click, focused, has, names, nodes, press, quarters, rect, run, settle, tab_to};

struct App {
    kit: Kit,
    size: (f32, f32),
    images: Vec<MediaItem>,
    shown: CarouselState,
    seen: Vec<Id>,
    pair: [MediaItem; 2],
    divider: CompareState,
}

impl viewer::Host for App {
    fn kit(&mut self) -> &mut Kit {
        &mut self.kit
    }
    fn size(&mut self) -> &mut (f32, f32) {
        &mut self.size
    }
}

fn app() -> App {
    App {
        kit: Kit::neutral(false),
        size: (480.0, 900.0),
        images: vec![
            MediaItem::new("a", "The front").image(quarters(300, 200)),
            MediaItem::new("b", "The hall")
                .image(quarters(100, 200))
                .caption("After the paint has dried"),
            MediaItem::new("c", "The garden").failed("The file is damaged."),
            MediaItem::new("d", "The roof"),
        ],
        shown: CarouselState::default(),
        seen: Vec::new(),
        pair: [
            MediaItem::new("before", "The front in May")
                .caption("May")
                .image(quarters(300, 200)),
            MediaItem::new("after", "The front in June")
                .caption("June")
                .image(quarters(600, 400)),
        ],
        divider: CompareState::default(),
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let carousel = Carousel::new(
        "c",
        "Our house",
        |app: &App| &app.shown,
        |app: &mut App| &mut app.shown,
        |app: &App| &app.images,
    )
    .on_shown(|app, id, _| app.seen.push(id));
    let [before, after] = app.pair.clone();
    let compare = ImageCompare::new(
        "v",
        before,
        after,
        |app: &App| &app.divider,
        |app: &mut App| &mut app.divider,
    );
    let both = col()
        .w_full()
        .gap(24.0)
        .child(carousel.build(app, &app.kit))
        .child(compare.build(app, &app.kit));
    viewer::page(&app.kit, app.size, both, Vec::new())
}

#[test]
fn mj1_a_person_goes_through_the_images() {
    let mut rt = run(app(), view);
    assert!(has(&mut rt, "Image 1 of 4"));
    assert!(names(&mut rt, "image").contains(&"The front".to_owned()));
    click(&mut rt, "c/previous");
    assert_eq!(rt.state.seen, [], "there is none before the first");
    click(&mut rt, "c/next");
    assert!(has(&mut rt, "Image 2 of 4"));
    assert!(has(&mut rt, "After the paint has dried"));
    click(&mut rt, "c/next");
    assert!(has(&mut rt, "The file is damaged."));
    click(&mut rt, "c/small/a");
    assert!(has(&mut rt, "Image 1 of 4"));
    assert_eq!(rt.state.seen, ["b", "c", "a"].map(Id::new));
    // The host takes the shown image away.
    rt.state.shown.show(Id::new("d"));
    rt.state.images.pop();
    settle(&mut rt);
    assert!(has(&mut rt, "Image 1 of 3"));
    rt.state.images.clear();
    settle(&mut rt);
    assert!(rt.find("c/next").is_none());
}

#[test]
fn mj2_the_keyboard_is_enough_for_the_images() {
    let mut rt = run(app(), view);
    tab_to(&mut rt, "Next image");
    press(&mut rt, Key::Enter);
    assert!(has(&mut rt, "Image 2 of 4"));
    tab_to(&mut rt, "All images");
    press(&mut rt, Key::End);
    press(&mut rt, Key::Right);
    assert!(has(&mut rt, "Image 4 of 4"));
    press(&mut rt, Key::Left);
    press(&mut rt, Key::Home);
    assert_eq!(rt.state.seen, ["b", "d", "c", "a"].map(Id::new));
}

#[test]
fn mj3_a_swipe_shows_the_next_image() {
    let mut rt = run(app(), view);
    let [x, y, w, h] = rect(&rt, "c/stage");
    let (from, y) = (x + w * 0.7, y + h / 2.0);
    rt.pointer_move(from, y);
    rt.pointer_down(from, y);
    rt.pointer_move(from - 20.0, y);
    rt.pointer_up(from - 20.0, y);
    settle(&mut rt);
    assert!(has(&mut rt, "Image 1 of 4"), "too short");
    rt.pointer_move(from, y);
    rt.pointer_down(from, y);
    rt.pointer_move(from - 90.0, y);
    rt.pointer_up(from - 90.0, y);
    settle(&mut rt);
    assert!(has(&mut rt, "Image 2 of 4"));
}

#[test]
fn mj4_the_divider_moves_by_pointer_and_keys() {
    let mut rt = run(app(), view);
    let slider = "Divider between May and June";
    assert!(
        names(&mut rt, "slider").contains(&slider.to_owned()),
        "{:?}",
        nodes(&mut rt)
    );
    let [x, y, w, h] = rect(&rt, "v/images");
    rt.pointer_move(x + w * 0.5, y + h * 0.5);
    rt.pointer_down(x + w * 0.5, y + h * 0.5);
    rt.pointer_move(x + w * 0.25, y + h * 0.5);
    rt.pointer_up(x + w * 0.25, y + h * 0.5);
    settle(&mut rt);
    assert!((rt.state.divider.at() - 0.25).abs() < 0.01);
    tab_to(&mut rt, slider);
    press(&mut rt, Key::Right);
    assert!((rt.state.divider.at() - 0.3).abs() < 0.01);
    press(&mut rt, Key::End);
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.divider.at(), 1.0);
    press(&mut rt, Key::Home);
    assert_eq!(rt.state.divider.at(), 0.0);
    assert_eq!(focused(&mut rt), slider);
    rt.state.divider.set(f32::NAN);
    assert_eq!(rt.state.divider.at(), 0.0);
}

#[test]
fn mvw014_images_of_other_shapes_say_so() {
    let differ = "The images have different shapes, so only parts of them can be compared.";
    let mut rt = run(app(), view);
    assert!(!has(&mut rt, differ));
    rt.state.pair[1] = MediaItem::new("after", "June").image(quarters(100, 200));
    settle(&mut rt);
    assert!(has(&mut rt, differ));
    rt.state.pair[1] = MediaItem::new("after", "June").failed("It is gone.");
    settle(&mut rt);
    assert!(has(&mut rt, "It is gone."));
    assert!(rt.find("v/images").is_none());
}

#[test]
fn mvw020_controls_stand_apart() {
    let mut rt = run(app(), view);
    viewer::no_control_is_too_close(&mut rt);
}

#[test]
fn mj5_pictures() {
    viewer::pictures("media-views", "both", app, view, |rt| {
        click(rt, "c/next");
        rt.state.divider.set(0.35);
    });
}

#[test]
fn mvw020_a_finger_is_enough_on_a_phone() {
    viewer::a_finger_is_enough(app(), view);
}
