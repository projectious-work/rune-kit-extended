//! A list on a canvas, as the user goes into it (canvas, CNV-240 to 259), with pictures of its layouts.

#![cfg(feature = "canvas")]
#![allow(clippy::unwrap_used, clippy::panic)]

use rune::{El, Env, Key, KeyEvent, Mods, Runtime};
use rune_kit::Kit;
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::canvas::{
    Canvas, Element, FieldKind, Form, Hue, Layout, Object, RecordChoice, RecordField, RecordValue,
    Records, TimeScale, day_of,
};
use rune_kit_extended::view::canvas::{CanvasState, CanvasView};
use rune_kit_extended::view::messages::german;

#[path = "../src/view/canvas/object/records/tests/fair.rs"]
mod fair;

use fair::fair;

const SIZE: [f32; 2] = [900.0, 480.0];

fn id(text: &str) -> Id {
    Id::new(text)
}

fn choice(text: &str) -> RecordValue {
    RecordValue::Choice(id(text))
}

fn names(list: &Records) -> Vec<&str> {
    list.shown().map(|record| list.name_of(record)).collect()
}

fn state_of(list: &Records, at: usize) -> &str {
    match list.records()[at].values.get(&id("state")) {
        Some(RecordValue::Choice(id)) => id.as_str(),
        _ => "",
    }
}

struct App {
    canvas: CanvasState,
    dark: bool,
    german: bool,
}

impl App {
    fn kit(&self) -> Kit {
        let kit = Kit::neutral(self.dark);
        if self.german { german(kit) } else { kit }
    }

    fn list(&self) -> &Records {
        let element = self.canvas.canvas().elements().next().unwrap();
        match &element.form {
            Form::Object(object) => match &**object {
                Object::Records(list) => list,
                _ => panic!("another object"),
            },
            _ => panic!("no object"),
        }
    }
}

fn app(app: &App, _: &mut rune::Cx<App>) -> El {
    let kit = app.kit();
    let view = CanvasView::new(
        "c",
        "Test",
        |a: &App| &a.canvas,
        |a: &mut App| &mut a.canvas,
    );
    rune::col().grow(1.0).fill(kit.c.page).child(
        view.today(day_of(2026, 3, 11))
            .without_toolbar()
            .build(app, &kit),
    )
}

/// A canvas with this list, which the user has gone into.
fn open(list: Records, size: [f32; 2], window: (f32, f32), dark: bool) -> Runtime<App> {
    let mut canvas = Canvas::new();
    let form = Form::Object(Box::new(Object::Records(list)));
    let area = [0.0, 0.0, size[0], size[1]];
    canvas.add(Element::new(id("list"), form, area)).unwrap();
    let mut state = CanvasState::new(canvas);
    state.choose([id("list")]);
    let app_state = App {
        canvas: state,
        dark,
        german: false,
    };
    let mut rt = Runtime::new(app_state, app, window, Env::new(dark, 2.0));
    rt.set_srgb_blend(true);
    rune::render::cpu_boot::attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    // A press chooses the list and gives the canvas the focus.
    rt.pointer_move(window.0 / 2.0, window.1 / 2.0);
    rt.pointer_down(window.0 / 2.0, window.1 / 2.0);
    rt.pointer_up(window.0 / 2.0, window.1 / 2.0);
    settle(&mut rt);
    press(&mut rt, Key::Enter);
    rt
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for dt in [1.0 / 60.0, 1.0 / 60.0, 1.0, 1.0, 1.0 / 60.0] {
        rt.frame(dt);
    }
}

fn press(rt: &mut Runtime<App>, key: Key) {
    press_with(rt, key, Mods::default());
}

fn press_with(rt: &mut Runtime<App>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn write(rt: &mut Runtime<App>, text: &str) {
    for letter in text.chars() {
        press(rt, Key::Text(letter.to_string()));
    }
}

const LIVE: &str = "c/object/list/live";

fn click(rt: &mut Runtime<App>, part: &str) {
    let key = format!("{LIVE}/{part}");
    assert!(rt.find(&key).is_some(), "{key} is not there");
    rt.click(&key);
    settle(rt);
}

fn drag(rt: &mut Runtime<App>, from: [f32; 2], to: [f32; 2], drop: bool) {
    rt.pointer_move(from[0], from[1]);
    rt.pointer_down(from[0], from[1]);
    for step in 1..=6_u8 {
        let share = f32::from(step) / 6.0;
        let at = [0, 1].map(|i| from[i] + (to[i] - from[i]) * share);
        rt.pointer_move(at[0], at[1]);
        settle(rt);
    }
    if drop {
        rt.pointer_up(to[0], to[1]);
        settle(rt);
    }
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(rt: &mut Runtime<App>, points: (f32, f32), name: &str) {
    use rune::render::cpu_boot::{CpuPainter, Scene, Target};
    let size = (points.0 as u32 * 2, points.1 as u32 * 2);
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let atlas = &rt.text.atlas;
    let scene = Scene::new(&rt.instances, atlas, &rt.images, size, rt.clear_color())
        .srgb_blend(true)
        .fade_stops(rt.fade_stops())
        .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size.0, size.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/target/gallery/canvas-records");
    let png = rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
    std::fs::create_dir_all(folder).unwrap();
    std::fs::write(format!("{folder}/{name}.png"), png).unwrap();
}

const WINDOW: (f32, f32) = (980.0, 560.0);

#[test]
fn cnv240_all_layouts_show_light_dark_and_narrow() {
    for (layout, name) in [
        (Layout::Table, "table"),
        (Layout::Columns, "board"),
        (Layout::Timeline, "timeline"),
    ] {
        for (dark, size, window, look) in [
            (false, SIZE, WINDOW, "light"),
            (true, SIZE, WINDOW, "dark"),
            (false, [340.0, 480.0], (360.0, 620.0), "narrow"),
        ] {
            let mut rt = open(fair(layout), size, window, dark);
            let tree = rt.accessibility_json().to_string();
            assert!(tree.contains("Write the press kit"), "{tree}");
            save(&mut rt, window, &format!("{name}-{look}"));
        }
        let mut list = fair(layout);
        list.sections = Some(id("area"));
        list.scale = TimeScale::Days;
        let mut rt = open(list, SIZE, WINDOW, false);
        save(&mut rt, WINDOW, &format!("{name}-sections"));
        // As it looks to those who have not gone in.
        press(&mut rt, Key::Escape);
        assert!(rt.find(&format!("{LIVE}/view")).is_none());
        save(&mut rt, WINDOW, &format!("{name}-idle"));
    }
}

#[test]
fn cnv245_the_pointer_moves_a_card_as_one_step() {
    let mut rt = open(fair(Layout::Columns), SIZE, WINDOW, false);
    let place = |rt: &Runtime<App>, record: &str| {
        let (x, y) = rt.find(&format!("{LIVE}/record/{record}")).unwrap();
        [x, y]
    };
    let from = place(&rt, "record-1");
    let to = place(&rt, "record-4");
    drag(&mut rt, from, to, false);
    save(&mut rt, WINDOW, "board-drag");
    assert_eq!(state_of(rt.state.list(), 0), "done");
    rt.pointer_up(to[0], to[1]);
    settle(&mut rt);
    let list = rt.state.list();
    let at = list.records().iter().position(|r| r.id == id("record-1"));
    assert_eq!(state_of(list, at.unwrap()), "open");
    assert_eq!(rt.state.canvas.revision(), 1);
    assert!(rt.state.canvas.undo());
    assert_eq!(state_of(rt.state.list(), 0), "done");
}

#[test]
fn cnv255_the_pointer_moves_a_bar() {
    let mut rt = open(fair(Layout::Timeline), SIZE, WINDOW, false);
    let before = rt.state.list().days_of(&rt.state.list().records()[1]);
    // The names take 200 points and the first day, 23 February, begins beside them. A day has 12.
    let days = before.map_or(0, |[from, _]| from - day_of(2026, 2, 23).unwrap());
    let plan_x = 200.0 + 12.0 * (days as f32 + 1.5);
    let (_, y) = rt.find(&format!("{LIVE}/record/record-2")).unwrap();
    let origin = (WINDOW.0 - SIZE[0]) / 2.0;
    let from = [origin + plan_x, y];
    drag(&mut rt, from, [from[0] + 48.0, from[1]], true);
    let after = rt.state.list().days_of(&rt.state.list().records()[1]);
    assert_eq!(after, before.map(|[a, b]| [a + 4, b + 4]));
}

#[test]
fn cnv258_the_keys_write_choose_and_move() {
    let mut rt = open(fair(Layout::Table), SIZE, WINDOW, false);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    write(&mut rt, "Pay the stand");
    press(&mut rt, Key::Enter);
    assert_eq!(names(rt.state.list())[0], "Pay the stand");
    let alt = Mods {
        alt: true,
        ..Mods::default()
    };
    // The keys go on in the line below.
    press_with(&mut rt, Key::Up, alt);
    assert_eq!(names(rt.state.list())[1], "Pay the stand");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    save(&mut rt, WINDOW, "table-choices");
    click(&mut rt, "pick/3");
    assert_eq!(state_of(rt.state.list(), 0), "done");
    for _ in 0..3 {
        press(&mut rt, Key::Right);
    }
    press(&mut rt, Key::Enter);
    save(&mut rt, WINDOW, "table-days");
    click(&mut rt, "day/30");
    let start = rt.state.list().records()[0].values.get(&id("start"));
    assert_eq!(
        start,
        Some(&RecordValue::Date(day_of(2026, 3, 30).unwrap()))
    );
}

#[test]
fn cnv258_a_text_is_kept_when_the_user_presses_beside_the_list() {
    let mut rt = open(fair(Layout::Table), SIZE, WINDOW, false);
    press(&mut rt, Key::Down);
    write(&mut rt, "New name");
    let (x, y) = (6.0, 6.0);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(&mut rt);
    assert_eq!(names(rt.state.list())[0], "New name");
    assert!(rt.find(&format!("{LIVE}/view")).is_none());
}

#[test]
fn cnv243_the_settings_filter_sort_and_group() {
    let mut rt = open(fair(Layout::Table), SIZE, WINDOW, false);
    click(&mut rt, "view");
    click(&mut rt, "sort/cost");
    click(&mut rt, "sort/cost");
    assert_eq!(names(rt.state.list())[0], "Book the stand");
    click(&mut rt, "filter/state");
    click(&mut rt, "allow/1");
    assert_eq!(rt.state.list().shown().len(), 2);
    save(&mut rt, WINDOW, "settings");
    click(&mut rt, "filter-clear");
    assert_eq!(rt.state.list().shown().len(), 6);
    press(&mut rt, Key::Escape);
    assert!(rt.find(&format!("{LIVE}/settings")).is_none());
    click(&mut rt, "layout/board");
    assert_eq!(rt.state.list().layout, Layout::Columns);
    click(&mut rt, "record/record-3");
    click(&mut rt, "record/record-3");
    save(&mut rt, WINDOW, "sheet");
    assert!(rt.find(&format!("{LIVE}/sheet")).is_some());
    // A small list has the layouts in its settings.
    let small = (360.0, 620.0);
    let mut rt = open(fair(Layout::Columns), [340.0, 480.0], small, false);
    click(&mut rt, "view");
    save(&mut rt, small, "settings-narrow");
    click(&mut rt, "layout/timeline");
    assert_eq!(rt.state.list().layout, Layout::Timeline);
}

#[test]
fn cnv246_a_field_is_named_and_gets_its_kind() {
    let mut rt = open(fair(Layout::Table), SIZE, WINDOW, true);
    rt.state.german = true;
    settle(&mut rt);
    click(&mut rt, "field/state");
    save(&mut rt, WINDOW, "field-german");
    click(&mut rt, "choice/0/color");
    let list = rt.state.list();
    let color = list.field(&id("state")).unwrap().choices()[0].color;
    assert_eq!(color, Hue::Red);
    click(&mut rt, "kind/0");
    let kind = &rt.state.list().field(&id("state")).unwrap().kind;
    assert_eq!(*kind, FieldKind::Text);
}

#[test]
fn cnv259_the_buttons_of_an_empty_list_fill_it() {
    let mut rt = open(Records::default(), SIZE, WINDOW, false);
    save(&mut rt, WINDOW, "empty");
    click(&mut rt, "begin");
    assert_eq!(rt.state.list().records().len(), 3);
    click(&mut rt, "add/0/0");
    write(&mut rt, "Fourth");
    press(&mut rt, Key::Enter);
    assert_eq!(names(rt.state.list())[3], "Fourth");
}
