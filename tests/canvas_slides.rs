//! Presentations, the list of slides, the overview map and the contents of a canvas (`canvas`), without
//! a window. Pictures go to `target/gallery/canvas-slides/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "canvas")]

use std::rc::Rc;

#[path = "support/window.rs"]
mod window;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::canvas::{
    Attachment, Canvas, CanvasColor, Deck, Element, Form, Head, Hue, Paint, Stroke, Words, bounds,
    strokes,
};
use rune_kit_extended::rune::{
    Cx, El, Env, Key, LineCap, Mods, Runtime, Shape, canvas as drawing, col, el, row, text,
};
use rune_kit_extended::rune_kit::{self, Kit};
use rune_kit_extended::view::canvas::{
    ContentsList, DrawPart, OverviewMap, OverviewState, Presentation, SlideList, SlidesEvent,
    SlidesState,
};
use rune_kit_extended::view::messages::german;
use rune_kit_extended::view::tokens::CanvasTokens;
use window::{click, focused, names, node, press, press_with, rect, save, settle, tab_to};

struct App {
    kit: Kit,
    canvas: Canvas,
    deck: Deck,
    slides: SlidesState,
    overview: OverviewState,
    /// The part of the drawing that the canvas would show.
    visible: [f32; 4],
    chosen: Option<Id>,
    log: Vec<SlidesEvent>,
    part: Part,
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    All,
    Slides,
    Contents,
    Nothing,
}

fn shape(id: &str, form: Form, area: [f32; 4], hue: Hue, frame: &str) -> Element {
    let mut element = Element::new(Id::new(id), form, area);
    element.look.fill = Some(CanvasColor::Named(hue));
    element.look.ink = CanvasColor::Named(hue);
    element.label = Some(Words::new(id));
    element.frame = Some(Id::new(frame));
    element
}

fn canvas() -> Canvas {
    let mut all = Vec::new();
    for (at, name) in ["Welcome", "How it works", "", "Thanks"].iter().enumerate() {
        let area = [at as f32 * 1_000.0, 0.0, 960.0, 540.0];
        let id = Id::new(format!("frame {at}"));
        all.push(Element::new(id, Form::Frame((*name).to_owned()), area));
    }
    all.push(shape(
        "Hello",
        Form::Rectangle,
        [280.0, 180.0, 400.0, 180.0],
        Hue::Blue,
        "frame 0",
    ));
    all.push(shape(
        "Order",
        Form::Rectangle,
        [1_080.0, 200.0, 220.0, 120.0],
        Hue::Teal,
        "frame 1",
    ));
    all.push(shape(
        "Check",
        Form::Diamond,
        [1_420.0, 180.0, 200.0, 160.0],
        Hue::Orange,
        "frame 1",
    ));
    all.push(shape(
        "Ship",
        Form::Ellipse,
        [1_720.0, 200.0, 200.0, 120.0],
        Hue::Green,
        "frame 1",
    ));
    all.push(shape(
        "Numbers",
        Form::Ellipse,
        [2_300.0, 100.0, 340.0, 340.0],
        Hue::Violet,
        "frame 2",
    ));
    all.push(shape(
        "Bye",
        Form::Rectangle,
        [3_300.0, 200.0, 340.0, 140.0],
        Hue::Red,
        "frame 3",
    ));
    for (id, ends, x) in [
        ("first", ["Order", "Check"], [1_300.0, 1_420.0]),
        ("second", ["Check", "Ship"], [1_620.0, 1_720.0]),
    ] {
        let points = [[x[0], 260.0], [x[1], 260.0]];
        let mut arrow = Element::line(Id::new(id), &points, [Head::None, Head::Arrow]);
        arrow.frame = Some(Id::new("frame 1"));
        if let Form::Line(line) = &mut arrow.form {
            line.ends = ends.map(|to| {
                Some(Attachment {
                    to: Id::new(to),
                    at: [0.5; 2],
                    gap: 0.0,
                })
            });
        }
        all.push(arrow);
    }
    let idea = [1_200.0, 800.0, 200.0, 100.0];
    let mut outside = shape("An idea", Form::Rectangle, idea, Hue::Yellow, "none");
    outside.frame = None;
    all.push(outside);
    let mut canvas = Canvas::new();
    canvas.add_all(all).unwrap();
    canvas
}

/// A plain drawing in place of that of the canvas view.
fn draw(canvas: &Canvas, kit: &Kit) -> DrawPart<App> {
    let (canvas, kit) = (canvas.clone(), kit.clone());
    Rc::new(
        move |_: &App, [left, top, w, _]: [f32; 4], size: [f32; 2]| {
            let tokens = kit.ext::<CanvasTokens>();
            let scale = size[0] / w;
            let mut shape = Shape::new();
            let mut words = Vec::new();
            for element in canvas.elements() {
                if matches!(element.form, Form::Frame(_)) {
                    continue;
                }
                let [x, y, w, h] = element.area;
                let hue = |color| match color {
                    CanvasColor::Named(hue) => Hue::ALL.iter().position(|h| *h == hue).unwrap(),
                    CanvasColor::Rgb(_) => 0,
                };
                let (ink, fill) = (hue(element.look.ink), element.look.fill.map_or(0, hue));
                for stroke in strokes(element) {
                    let place =
                        |p: &[f32; 2]| [(p[0] + x - left) * scale, (p[1] + y - top) * scale];
                    shape = match stroke {
                        Stroke::Line { points, width, .. } => shape.stroke_with(
                            points.iter().map(place).collect::<Vec<_>>(),
                            false,
                            width * scale,
                            LineCap::Round,
                            tokens.ink[ink],
                        ),
                        Stroke::Area { points, paint } => {
                            assert_eq!(paint, Paint::Fill);
                            let points: Vec<_> = points.iter().map(place).collect();
                            shape.fill(points, tokens.area[fill])
                        }
                    };
                }
                if let Some(label) = &element.label {
                    let mut style = kit.ty.ui;
                    (style.size, style.line_height) = (label.size * 1.6 * scale, 0.0);
                    words.push(
                        col()
                            .absolute((x - left) * scale, (y - top) * scale)
                            .size(w * scale, h * scale)
                            .center()
                            .child(text(label.text.clone()).font(style).color(tokens.ink[0])),
                    );
                }
            }
            el().size(size[0], size[1])
                .fill(tokens.ground)
                .child(drawing(shape).absolute(0.0, 0.0).w_full().h_full())
                .children(words)
        },
    )
}

fn app(kit: Kit, part: Part) -> App {
    let mut deck = Deck::new();
    deck.set_notes(
        Id::new("frame 1"),
        "Start with the order.\nThen say why each one is checked, and that this takes a minute at most.",
    )
    .unwrap();
    deck.leave_out(Id::new("frame 2"), true);
    App {
        kit,
        canvas: canvas(),
        deck,
        slides: SlidesState::default(),
        overview: OverviewState::default(),
        visible: [900.0, 0.0, 1_200.0, 800.0],
        chosen: None,
        log: Vec::new(),
        part,
    }
}

fn event(app: &mut App, event: SlidesEvent) {
    if let SlidesEvent::Changed(change) = event.clone() {
        app.deck.apply(&app.canvas, change).unwrap();
    }
    app.log.push(event);
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = &app.kit;
    let mut layer = Vec::new();
    let way = app.overview.way(&app.canvas, &app.deck);
    let slides = app.deck.slides(&app.canvas);
    let draw = draw(&app.canvas, kit);
    Presentation::new(
        "show",
        &app.deck,
        slides.clone(),
        Rc::clone(&way),
        |a: &mut App| &mut a.slides,
        Rc::clone(&draw),
    )
    .on_event(|a: &mut App, e, _| event(a, e))
    .build(app, &app.slides, kit, &mut layer);
    let list = || {
        SlideList::new(
            "slides",
            &app.deck,
            slides.clone(),
            |a: &mut App| &mut a.slides,
            Rc::clone(&draw),
        )
        .on_event(|a: &mut App, e, _| event(a, e))
        .build(&app.slides, kit)
    };
    let contents = || {
        ContentsList::new(
            "contents",
            Rc::clone(&way),
            app.chosen.as_ref(),
            |a: &mut App, stop, _| {
                a.chosen = stop.ids.first().cloned();
            },
        )
        .build(kit)
    };
    let map = || {
        OverviewMap::new(
            "map",
            &app.canvas,
            app.visible,
            |a: &mut App| &mut a.overview,
            |a: &mut App, [x, y], _| {
                let [_, _, w, h] = a.visible;
                a.visible = [x - w / 2.0, y - h / 2.0, w, h];
            },
        )
        .build(&app.overview, kit)
    };
    let column = |part: El| {
        col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .padding(12.0)
            .child(part)
    };
    let page = match app.part {
        Part::All => row()
            .child(col().w(320.0).h_full().child(column(list())))
            .child(col().w(320.0).h_full().child(column(contents())))
            .child(col().padding(12.0).child(map())),
        Part::Slides => col().child(column(list())),
        Part::Contents => col()
            .child(column(contents()))
            .child(col().padding(12.0).child(map())),
        Part::Nothing => col()
            .child(column(list()))
            .child(column(contents()))
            .child(map()),
    };
    let page = page.w_full().h_full().fill(kit.c.bg_base);
    rune_kit::root(page, layer)
}

type Rt = Runtime<App>;

const WIDE: (f32, f32) = (1_200.0, 800.0);
const PHONE: (f32, f32) = (360.0, 740.0);

fn open(app: App, size: (f32, f32)) -> Rt {
    let mut rt = Runtime::new(app, view, size, Env::new(false, 2.0));
    settle(&mut rt);
    rt
}

fn started(kit: Kit, size: (f32, f32)) -> Rt {
    let mut rt = open(app(kit, Part::Slides), size);
    click(&mut rt, "slides/present");
    rt
}

fn neutral() -> Kit {
    Kit::neutral(false)
}

fn shows(rt: &Rt) -> &str {
    rt.state.slides.presents().map_or("nothing", Id::as_str)
}

fn order(rt: &Rt) -> Vec<String> {
    let slides = rt.state.deck.slides(&rt.state.canvas);
    slides.iter().map(|slide| slide.id.to_string()).collect()
}

#[test]
fn cnv330_the_keyboard_goes_through_a_presentation_and_back_to_the_list() {
    let mut rt = open(app(neutral(), Part::Slides), WIDE);
    tab_to(&mut rt, "slides/present");
    press(&mut rt, Key::Enter);
    assert_eq!(shows(&rt), "frame 0");
    assert_eq!(focused(&rt), "show/stage");
    let _ = rt.take_announcements();
    press(&mut rt, Key::Right);
    let said = format!("{:?}", rt.take_announcements());
    assert!(said.contains("Slide 2 of 3: How it works"), "{said}");
    // The third frame is left out.
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(shows(&rt), "frame 3");
    press(&mut rt, Key::PageDown);
    assert_eq!(shows(&rt), "frame 3", "it stays at the end");
    press(&mut rt, Key::Left);
    assert_eq!(shows(&rt), "frame 1");
    press(&mut rt, Key::Home);
    assert_eq!(shows(&rt), "frame 0");
    press(&mut rt, Key::End);
    press(&mut rt, Key::Escape);
    assert_eq!(shows(&rt), "nothing");
    assert_eq!(focused(&rt), "slides/present");
    assert_eq!(
        rt.state.log.last(),
        Some(&SlidesEvent::Ended(Id::new("frame 3")))
    );
}

#[test]
fn cnv330_a_button_with_the_focus_acts_once() {
    let mut rt = started(neutral(), WIDE);
    tab_to(&mut rt, "show/next");
    press(&mut rt, Key::Enter);
    assert_eq!(shows(&rt), "frame 1");
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(shows(&rt), "frame 3");
    tab_to(&mut rt, "show/laser");
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(shows(&rt), "frame 3");
    let laser = node(&mut rt, "button", "Laser pointer");
    let states = laser["states"].as_array().unwrap();
    assert!(states.iter().any(|s| s == "checked"), "{laser}");
}

#[test]
fn cnv331_a_press_goes_on_and_one_at_the_left_goes_back() {
    let mut rt = started(neutral(), WIDE);
    let [x, y, w, h] = rect(&rt, "show/stage");
    let tap = |rt: &mut Rt, share: f32| {
        let at = (x + w * share, y + h / 2.0);
        rt.pointer_move(at.0, at.1);
        rt.pointer_down(at.0, at.1);
        rt.pointer_up(at.0, at.1);
        settle(rt);
    };
    tap(&mut rt, 0.7);
    assert_eq!(shows(&rt), "frame 1");
    tap(&mut rt, 0.1);
    assert_eq!(shows(&rt), "frame 0");
}

#[test]
fn cnv332_the_pointer_draws_a_trail_that_fades_and_turns_no_slide() {
    let mut rt = started(neutral(), WIDE);
    press(&mut rt, Key::Text("l".into()));
    let [x, y, ..] = rect(&rt, "show/stage");
    rt.pointer_move(x + 200.0, y + 200.0);
    settle(&mut rt);
    assert!(rt.find("show/pointer").is_some());
    rt.pointer_down(x + 200.0, y + 200.0);
    for step in 0..12 {
        rt.pointer_move(
            x + 200.0 + step as f32 * 20.0,
            y + 200.0 + (step % 4) as f32 * 12.0,
        );
        rt.frame(1.0 / 60.0);
    }
    assert!(rt.find("show/trail").is_some());
    save(&mut rt, WIDE, "canvas-slides", "laser");
    rt.pointer_up(x + 420.0, y + 236.0);
    settle(&mut rt);
    assert!(rt.find("show/trail").is_none());
    assert_eq!(shows(&rt), "frame 0");
}

#[test]
fn cnv333_the_notes_stand_beside_the_slide_and_a_screen_reader_hears_what_is_on_it() {
    let mut rt = started(neutral(), WIDE);
    press(&mut rt, Key::Text("n".into()));
    assert!(names(&mut rt, "region").contains(&"Speaker notes".to_owned()));
    press(&mut rt, Key::Right);
    let slide = node(&mut rt, "image", "Slide 2 of 3: How it works");
    let said = slide["description"].as_str().unwrap();
    assert!(
        said.starts_with("Rectangle: Order. Arrow, from Order to Check. Diamond: Check"),
        "{said}"
    );
}

#[test]
fn cnv330_a_frame_that_is_gone_does_not_hold_the_window() {
    let mut rt = started(neutral(), WIDE);
    let frames: Vec<Id> = (0..4).map(|at| Id::new(format!("frame {at}"))).collect();
    rt.state.canvas.remove(&frames);
    settle(&mut rt);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Escape);
    assert_eq!(shows(&rt), "nothing");
}

#[test]
fn cnv336_a_slide_is_chosen_and_moved_with_keys() {
    let mut rt = open(app(neutral(), Part::Slides), WIDE);
    tab_to(&mut rt, "slides/list");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Down);
    assert_eq!(rt.state.slides.chosen(), Some(&Id::new("frame 1")));
    assert!(matches!(&rt.state.log[1], SlidesEvent::Chosen(slide) if slide.name == "How it works"));
    let alt = Mods {
        alt: true,
        ..Mods::default()
    };
    let _ = rt.take_announcements();
    press_with(&mut rt, Key::Up, alt);
    assert_eq!(order(&rt)[..2], ["frame 1", "frame 0"]);
    let said = format!("{:?}", rt.take_announcements());
    assert!(said.contains("How it works is now slide 1 of 4"), "{said}");
    press_with(&mut rt, Key::End, alt);
    assert_eq!(order(&rt)[3], "frame 1");
    assert_eq!(focused(&rt), "slides/list");
}

#[test]
fn cnv336_a_slide_is_dragged_to_another_place() {
    let mut rt = open(app(neutral(), Part::Slides), WIDE);
    let [x, y, _, h] = rect(&rt, "slides/slide/frame 0");
    rt.pointer_move(x + 60.0, y + 10.0);
    rt.pointer_down(x + 60.0, y + 10.0);
    for step in 1..=10 {
        rt.pointer_move(x + 60.0, y + 10.0 + step as f32 * h / 5.0);
        rt.frame(1.0 / 60.0);
    }
    settle(&mut rt);
    let now = rect(&rt, "slides/slide/frame 0");
    assert!((now[1] - y - 2.0 * h).abs() < 1.0, "it shows where it goes");
    assert_eq!(order(&rt)[0], "frame 0", "nothing has changed yet");
    rt.pointer_up(x + 60.0, y + 10.0 + 2.0 * h);
    settle(&mut rt);
    assert_eq!(order(&rt), ["frame 1", "frame 2", "frame 0", "frame 3"]);
}

#[test]
fn cnv337_notes_are_reported_when_the_user_leaves_them() {
    let mut rt = open(app(neutral(), Part::Slides), WIDE);
    click(&mut rt, "slides/slide/frame 0");
    tab_to(&mut rt, "input");
    window::type_text(&mut rt, "Smile");
    let first = Id::new("frame 0");
    assert_eq!(rt.state.deck.notes(&first), "");
    click(&mut rt, "slides/down");
    assert_eq!(rt.state.deck.notes(&first), "Smile");
    assert_eq!(order(&rt)[1], "frame 0", "and the button still works");
    click(&mut rt, "slides/slide/frame 1");
    click(&mut rt, "slides/leave-out");
    assert!(rt.state.deck.left_out().any(|id| id.as_str() == "frame 1"));
    let notes = rt.state.log.iter().filter(|e| {
        matches!(
            e,
            SlidesEvent::Changed(rune_kit_extended::model::canvas::DeckChange::Notes(..))
        )
    });
    assert_eq!(
        notes.count(),
        1,
        "notes that nobody changed are not reported"
    );
}

#[test]
fn cnv338_the_frame_on_the_map_moves_with_the_pointer_and_the_keys() {
    let mut rt = open(app(neutral(), Part::All), WIDE);
    let start = rt.state.visible;
    let [x, y, w, h] = rect(&rt, "map");
    // The middle of the view on the map: it holds the frame and moves it.
    let whole = Canvas::elements(&rt.state.canvas)
        .map(bounds)
        .fold(start, |a, b| {
            let low = [a[0].min(b[0]), a[1].min(b[1])];
            [
                low[0],
                low[1],
                (a[0] + a[2]).max(b[0] + b[2]) - low[0],
                (a[1] + a[3]).max(b[1] + b[3]) - low[1],
            ]
        });
    let share = [0, 1].map(|i| (start[i] + start[i + 2] / 2.0 - whole[i]) / whole[i + 2]);
    let at = [x + w * share[0], y + h * share[1]];
    rt.pointer_move(at[0], at[1]);
    rt.pointer_down(at[0], at[1]);
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.visible, start, "taking it moves nothing");
    let mut last = start[0];
    for step in 1..=20 {
        rt.pointer_move(at[0] - step as f32 * 6.0, at[1]);
        rt.frame(1.0 / 60.0);
        rt.frame(1.0 / 60.0);
        let by = last - rt.state.visible[0];
        assert!(by > 0.0);
        if step > 1 {
            // Evenly, also where the view leaves the drawing and the map would grow.
            assert!(
                (by - (start[0] - last) / (step - 1) as f32).abs() < 1.0,
                "{by}"
            );
        }
        last = rt.state.visible[0];
    }
    rt.pointer_up(at[0] - 120.0, at[1]);
    settle(&mut rt);
    rt.state.visible = start;
    settle(&mut rt);
    tab_to(&mut rt, "map");
    press(&mut rt, Key::Right);
    assert_eq!(
        rt.state.visible,
        [start[0] + 300.0, start[1], start[2], start[3]]
    );
}

#[test]
fn cnv339_the_contents_lead_through_the_canvas_in_reading_order() {
    let mut rt = open(app(neutral(), Part::Contents), WIDE);
    let all = names(&mut rt, "list-box-option");
    assert_eq!(
        all[..3],
        ["Frame: Welcome", "Rectangle: Hello", "Frame: How it works"]
    );
    assert_eq!(all.last().unwrap(), "Rectangle: An idea");
    tab_to(&mut rt, "contents");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Down);
    assert_eq!(rt.state.chosen, Some(Id::new("Hello")));
    press(&mut rt, Key::End);
    assert_eq!(rt.state.chosen, Some(Id::new("An idea")));
}

#[test]
fn cnv339_a_canvas_of_20_000_elements_stays_quick() {
    let mut app = app(neutral(), Part::Contents);
    let mut canvas = Canvas::new();
    let one = |at: usize| {
        let place = [(at % 200) as f32 * 120.0, (at / 200) as f32 * 80.0];
        shape(
            &at.to_string(),
            Form::Rectangle,
            [place[0], place[1], 100.0, 60.0],
            Hue::Blue,
            "x",
        )
    };
    canvas.add_all((0..20_000).map(one)).unwrap();
    app.canvas = canvas;
    let mut rt = open(app, WIDE);
    let rows = rt
        .elements()
        .iter()
        .filter(|e| {
            e.key
                .as_deref()
                .is_some_and(|key| key.starts_with("contents/stop/"))
        })
        .count();
    assert!(
        rows > 5 && rows < 200,
        "only what is near the view is built: {rows}"
    );
    tab_to(&mut rt, "contents");
    press(&mut rt, Key::End);
    assert_eq!(rt.state.chosen, Some(Id::new("19999")));
}

#[test]
fn an_empty_canvas_says_so() {
    let mut app = app(german(neutral()), Part::Nothing);
    (app.canvas, app.deck) = (Canvas::new(), Deck::new());
    let mut rt = open(app, WIDE);
    let said = format!("{:?}", window::nodes(&mut rt));
    assert!(said.contains("Noch keine Folien"));
    assert!(said.contains("Die Zeichenfläche ist leer"));
}

fn looks() -> Vec<(&'static str, Kit)> {
    vec![("light", Kit::neutral(false)), ("dark", Kit::neutral(true))]
}

#[test]
fn pictures_in_both_looks_and_on_a_phone() {
    for (look, kit) in looks() {
        let kit = german(kit);
        let mut rt = open(app(kit.clone(), Part::All), WIDE);
        click(&mut rt, "slides/slide/frame 1");
        rt.state.chosen = Some(Id::new("Check"));
        settle(&mut rt);
        save(&mut rt, WIDE, "canvas-slides", &format!("panels-{look}"));
        click(&mut rt, "slides/present-here");
        save(&mut rt, WIDE, "canvas-slides", &format!("show-{look}"));
        press(&mut rt, Key::Text("n".into()));
        save(&mut rt, WIDE, "canvas-slides", &format!("notes-{look}"));

        let kit = kit.with_touch_controls(true);
        for (name, part) in [("slides", Part::Slides), ("contents", Part::Contents)] {
            let mut rt = open(app(kit.clone(), part), PHONE);
            rt.set_touch_controls(true);
            settle(&mut rt);
            if part == Part::Slides {
                click(&mut rt, "slides/slide/frame 1");
            }
            save(
                &mut rt,
                PHONE,
                "canvas-slides",
                &format!("phone-{name}-{look}"),
            );
            if part == Part::Slides {
                click(&mut rt, "slides/present-here");
                press(&mut rt, Key::Text("n".into()));
                for part in ["back", "next", "laser", "speaker", "full", "end"] {
                    let [x, _, w, h] = rect(&rt, &format!("show/{part}"));
                    assert!(
                        w >= 44.0 && h >= 44.0 && x >= 0.0 && x + w <= PHONE.0,
                        "{part}"
                    );
                }
                save(
                    &mut rt,
                    PHONE,
                    "canvas-slides",
                    &format!("phone-notes-{look}"),
                );
            }
        }
    }
}
