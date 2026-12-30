//! Headless tests of notes and cards on a canvas. They also write pictures to
//! `target/gallery/canvas-notes/`: light, dark and in German.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "canvas")]

use std::path::Path;

use rune::render::cpu_boot::{CpuPainter, Scene, Target, attach_text};
use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::canvas::{
    Canvas, CanvasColor, Card, CardTask, Element, Form, Hue, Note, NoteReaction, Object, Paper,
    Progress, ReactionSign, Tag,
};
use rune_kit_extended::model::time::Date;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::canvas::{CanvasState, CanvasView};
use rune_kit_extended::view::messages::german;

const SIZE: (f32, f32) = (1200.0, 800.0);

struct App {
    canvas: CanvasState,
    dark: bool,
    german: bool,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark);
    let kit = if app.german { german(kit) } else { kit };
    let view = CanvasView::new(
        "c",
        "Ideas",
        |a: &App| &a.canvas,
        |a: &mut App| &mut a.canvas,
    );
    let view = view
        .without_toolbar()
        .today(Date::new(2027, 1, 20).map(Date::day_number))
        .build(app, &kit);
    col().size(SIZE.0, SIZE.1).fill(kit.c.page).child(view)
}

fn settle(rt: &mut Runtime<App>) {
    for dt in [1.0 / 60.0, 1.0 / 60.0, 1.0, 1.0, 1.0 / 60.0] {
        rt.frame(dt);
    }
}

fn open(canvas: Canvas, dark: bool, german: bool) -> Runtime<App> {
    let app = App {
        canvas: CanvasState::new(canvas),
        dark,
        german,
    };
    let mut rt = Runtime::new(app, view, SIZE, Env::new(dark, 2.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    rt.invalidate();
    settle(&mut rt);
    rt
}

fn key(rt: &mut Runtime<App>, key: Key) {
    let mods = Mods::default();
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn write(rt: &mut Runtime<App>, words: &str) {
    for letter in words.chars() {
        key(rt, Key::Text(letter.to_string()));
    }
}

fn click(rt: &mut Runtime<App>, key: &str) {
    assert!(rt.find(key).is_some(), "{key} is not there: {}", tree(rt));
    rt.click(key);
    settle(rt);
}

fn tree(rt: &Runtime<App>) -> String {
    rt.accessibility_json().to_string()
}

/// Chooses an element and goes into it with the Enter key.
fn enter(rt: &mut Runtime<App>, id: &str) {
    click(rt, &format!("c/element/{id}"));
    key(rt, Key::Enter);
}

fn note(rt: &Runtime<App>, id: &str) -> (Note, [f32; 4]) {
    let element = rt.state.canvas.canvas().get(&Id::new(id)).unwrap();
    match &element.form {
        Form::Object(object) => match &**object {
            Object::Note(note) => (note.clone(), element.area),
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

fn card(rt: &Runtime<App>, id: &str) -> (Card, [f32; 4]) {
    let element = rt.state.canvas.canvas().get(&Id::new(id)).unwrap();
    match &element.form {
        Form::Object(object) => match &**object {
            Object::Card(card) => (card.clone(), element.area),
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

fn put(id: &str, object: Object, area: [f32; 4], color: Option<Hue>) -> Element {
    let mut element = Element::new(Id::new(id), Form::Object(Box::new(object)), area);
    element.look.fill = color.map(CanvasColor::Named);
    element
}

fn one(object: Object) -> Runtime<App> {
    let [w, h] = object.usual_size();
    let mut canvas = Canvas::new();
    canvas
        .add(put("x", object, [0.0, 0.0, w, h], None))
        .unwrap();
    open(canvas, false, false)
}

fn step(text: &str, done: bool) -> CardTask {
    CardTask {
        text: text.into(),
        done,
    }
}

fn wall() -> Canvas {
    let given = |sign, count, mine| NoteReaction { sign, count, mine };
    let tags = |names: &[&str]| names.iter().map(|n| Tag::named(*n)).collect::<Vec<_>>();
    let notes = [
        (Note::new("Ask"), Hue::Yellow),
        (
            Note {
                tags: tags(&["customers", "soon"]),
                author: Some("Ada Brandt".into()),
                reactions: vec![
                    given(ReactionSign::Agree, 3, true),
                    given(ReactionSign::Idea, 1, false),
                ],
                ..Note::new("Send the parcel before noon")
            },
            Hue::Green,
        ),
        (
            Note {
                author: Some("Ben".into()),
                ..Note::new(
                    "Many customers write twice because the first answer comes only after two days. \
                     A short message on the same day would help them, and us too.",
                )
            },
            Hue::Blue,
        ),
        (
            Note {
                paper: Paper::Round,
                tags: tags(&["open"]),
                ..Note::new("Who decides?")
            },
            Hue::Orange,
        ),
        (
            Note {
                paper: Paper::Wide,
                reactions: vec![given(ReactionSign::Love, 12, false)],
                ..Note::new("Donaudampfschifffahrtsgesellschaft")
            },
            Hue::Violet,
        ),
    ];
    let mut canvas = Canvas::new();
    let mut left = 0.0;
    for (at, (note, hue)) in notes.into_iter().enumerate() {
        let [w, h] = note.paper.usual_size();
        let area = [left, 0.0, w, h];
        left += w + 20.0;
        let id = format!("n{at}");
        canvas
            .add(put(&id, Object::Note(note), area, Some(hue)))
            .unwrap();
    }
    let small = Card {
        title: "Order boxes".into(),
        ..Card::default()
    };
    let full = Card {
        title: "Answer on the same day".into(),
        text: "Write a first answer that says when the full one comes.".into(),
        tags: tags(&["customers", "text"]),
        person: Some("Ada Brandt".into()),
        due: Date::new(2027, 1, 15),
        progress: Some(Progress::Doing),
        tasks: vec![
            step("Collect the ten most frequent questions", true),
            step("Write the text", false),
            step("Try it for a week", false),
        ],
    };
    let blocked = Card {
        title: "New printer for the labels".into(),
        progress: Some(Progress::Blocked),
        person: Some("Ben".into()),
        ..Card::default()
    };
    let done = Card {
        progress: Some(Progress::Done),
        ..small.clone()
    };
    let cards = [
        ("c0", small, 130.0, None),
        ("c1", full, 290.0, None),
        ("c2", blocked, 130.0, None),
        ("c3", done, 130.0, Some(Hue::Green)),
    ];
    for (at, (id, card, high, hue)) in cards.into_iter().enumerate() {
        let area = [at as f32 * 300.0, 240.0, 280.0, high];
        canvas.add(put(id, Object::Card(card), area, hue)).unwrap();
    }
    canvas
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(rt: &mut Runtime<App>, name: &str) {
    let size = (SIZE.0 as u32 * 2, SIZE.1 as u32 * 2);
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
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/canvas-notes");
    let png = rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(format!("{name}.png")), png).unwrap();
}

#[test]
fn pictures_of_notes_and_cards() {
    for (dark, german, name) in [
        (false, false, "light"),
        (true, false, "dark"),
        (false, true, "german"),
    ] {
        let mut rt = open(wall(), dark, german);
        save(&mut rt, name);
        enter(&mut rt, "n1");
        click(&mut rt, "c/object/n1/tag-add");
        save(&mut rt, &format!("{name}-note"));
        key(&mut rt, Key::Escape);
        enter(&mut rt, "c1");
        click(&mut rt, "c/object/c1/state/Doing");
        save(&mut rt, &format!("{name}-card"));
    }
}

#[test]
fn cnv207_a_note_is_written_where_it_stands_as_one_step() {
    let mut rt = one(Object::Note(Note::default()));
    enter(&mut rt, "x");
    write(&mut rt, "Call");
    key(&mut rt, Key::Enter);
    write(&mut rt, "Ada");
    assert_eq!(note(&rt, "x").0.text, "");
    key(&mut rt, Key::Escape);
    assert_eq!(note(&rt, "x").0.text, "Call\nAda");
    assert_eq!(rt.state.canvas.revision(), 1);
    assert!(rt.state.canvas.undo());
    assert_eq!(note(&rt, "x").0.text, "");
}

#[test]
fn cnv208_a_note_grows_when_its_text_does_not_fit_with_the_smallest_letters() {
    let words = "All that we know about the parcels of this week. ".repeat(30);
    let mut rt = one(Object::Note(Note::new(words)));
    enter(&mut rt, "x");
    click(&mut rt, "c/object/x/react/Agree");
    let (_, area) = note(&rt, "x");
    assert!(area[2] == 200.0 && area[3] > 400.0, "{area:?}");
}

#[test]
fn cnv205_tags_and_reactions_are_given_and_taken_back() {
    let mut rt = one(Object::Note(Note::new("Idea")));
    enter(&mut rt, "x");
    click(&mut rt, "c/object/x/tag-add");
    write(&mut rt, "soon");
    key(&mut rt, Key::Enter);
    write(&mut rt, "open");
    key(&mut rt, Key::Enter);
    write(&mut rt, "soon");
    key(&mut rt, Key::Enter);
    let names = |rt: &Runtime<App>| {
        let tags = note(rt, "x").0.tags.into_iter();
        tags.map(|tag| tag.name).collect::<Vec<_>>()
    };
    assert_eq!(names(&rt), ["soon", "open"]);
    click(&mut rt, "c/object/x/tag/0/remove");
    assert_eq!(names(&rt), ["open"]);
    click(&mut rt, "c/object/x/react/Love");
    assert_eq!(note(&rt, "x").0.reactions.len(), 1);
    click(&mut rt, "c/object/x/react/Love");
    assert_eq!(note(&rt, "x").0.reactions, []);
    // A step inside is taken back without leaving the note, and what follows builds on it.
    assert!(rt.state.canvas.undo());
    settle(&mut rt);
    assert_eq!(note(&rt, "x").0.reactions.len(), 1);
}

#[test]
fn cnv206_a_card_is_filled_in_with_the_keyboard() {
    let mut rt = one(Object::Card(Card::default()));
    enter(&mut rt, "x");
    write(&mut rt, "Move");
    key(&mut rt, Key::Enter);
    write(&mut rt, "In May");
    click(&mut rt, "c/object/x/add/task");
    write(&mut rt, "Boxes");
    key(&mut rt, Key::Enter);
    write(&mut rt, "Van");
    key(&mut rt, Key::Enter);
    key(&mut rt, Key::Backspace);
    click(&mut rt, "c/object/x/add/person");
    write(&mut rt, "Ada");
    click(&mut rt, "c/object/x/add/due");
    write(&mut rt, "2027-01-15");
    click(&mut rt, "c/object/x/add/state");
    click(&mut rt, "c/object/x/state/Doing");
    click(&mut rt, "c/object/x/task/1/done");
    key(&mut rt, Key::Escape);
    let (card, area) = card(&rt, "x");
    assert_eq!(
        (card.title.as_str(), card.text.as_str()),
        ("Move", "In May")
    );
    assert_eq!(card.tasks, [step("Boxes", false), step("Van", true)]);
    assert_eq!(card.person.as_deref(), Some("Ada"));
    assert_eq!(card.due, Date::new(2027, 1, 15));
    assert_eq!(card.progress, Some(Progress::Doing));
    assert!(area[3] > 160.0, "{area:?}");
}

#[test]
fn cnv209_a_date_that_cannot_be_read_says_how_and_keeps_the_old_one() {
    let day = Date::new(2027, 1, 15);
    let mut canvas = Canvas::new();
    let card_of = Card {
        due: day,
        ..Card::default()
    };
    let element = put("x", Object::Card(card_of), [0.0, 0.0, 280.0, 160.0], None);
    canvas.add(element).unwrap();
    let mut rt = open(canvas, false, true);
    enter(&mut rt, "x");
    let field = "c/object/x/due";
    click(&mut rt, field);
    write(&mut rt, "x");
    assert!(tree(&rt).contains("31.12.2026"), "{}", tree(&rt));
    key(&mut rt, Key::Escape);
    assert_eq!(card(&rt, "x").0.due, day);
}
