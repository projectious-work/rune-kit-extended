//! Cards and notes that snap into boards, and out of them again (canvas, CNV-370 to 389), as a user does
//! it, with pictures in `target/gallery/canvas-landing/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::panic)]
#![cfg(feature = "canvas")]

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::canvas::{
    Canvas, CanvasColor, Card, CardTask, Element, FieldKind, Form, Hue, Layout, Note, Object,
    RecordChoice, RecordField, RecordValue, Records, Tag, Template, TemplateWords, day_of,
};
use rune_kit_extended::model::time::Date;
use rune_kit_extended::rune::{Cx, El, Env, Key, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::canvas::{CanvasCommand, CanvasState, CanvasView};
use rune_kit_extended::view::messages::german;

#[path = "support/window.rs"]
mod window;
use window::{click, focused, names, press, press_with, rect, save, settle, type_text};

const FOLDER: &str = "canvas-landing";
const WIDE: (f32, f32) = (1240.0, 860.0);
const PHONE: (f32, f32) = (360.0, 640.0);

struct App {
    kit: Kit,
    sketch: CanvasState,
}

fn view(app: &App, cx: &mut Cx<App>) -> El {
    let kit = app.kit.clone().with_touch_controls(cx.touch_controls());
    let canvas = CanvasView::new(
        "c",
        "Board",
        |a: &App| &a.sketch,
        |a: &mut App| &mut a.sketch,
    );
    col().grow(1.0).fill(kit.c.page).child(
        canvas
            .today(day_of(2026, 3, 11))
            .without_toolbar()
            .build(app, &kit),
    )
}

fn run(kit: Kit, canvas: Canvas, size: (f32, f32)) -> Runtime<App> {
    let env = Env::new(kit.dark, 2.0);
    let sketch = CanvasState::new(canvas);
    let mut rt = Runtime::new(App { kit, sketch }, view, size, env);
    rune_kit_extended::rune::render::cpu_boot::attach_text(&mut rt.text.atlas);
    rt.set_srgb_blend(true);
    settle(&mut rt);
    rt
}

fn id(text: &str) -> Id {
    Id::new(text)
}

fn choice(text: &str) -> RecordValue {
    RecordValue::Choice(id(text))
}

/// Work in four columns, two of them with a limit.
fn work() -> Records {
    let states = vec![
        RecordChoice::new("open", "To do", Hue::Gray),
        RecordChoice::new("doing", "In progress", Hue::Blue)
            .limited(2)
            .ruled("Someone works on it today"),
        RecordChoice::new("review", "In review", Hue::Violet)
            .limited(2)
            .ruled("The tests pass, and someone else reads it"),
        RecordChoice::new("done", "Done", Hue::Green),
    ];
    let areas = vec![
        RecordChoice::new("app", "App", Hue::Teal),
        RecordChoice::new("site", "Site", Hue::Orange),
    ];
    let fields = vec![
        RecordField::new("task", "Task", FieldKind::Text),
        RecordField::new("state", "Status", FieldKind::Choice(states)),
        RecordField::new("notes", "Notes", FieldKind::Text),
        RecordField::new("area", "Area", FieldKind::Choice(areas)),
        RecordField::new("who", "Person", FieldKind::Person),
        RecordField::new("due", "Due", FieldKind::Date),
        RecordField::new("size", "Estimate", FieldKind::Number),
        RecordField::new("steps", "Steps", FieldKind::Tasks),
    ];
    let mut list = Records::new("Sprint 7", fields).unwrap();
    list.layout = Layout::Columns;
    list.estimate = Some(id("size"));
    for (name, state, area, who, size, steps) in [
        ("Export the list as a file", "open", "app", "", 3.0, 0),
        ("Sign in with a link", "doing", "app", "Ada", 5.0, 4),
        ("Make the start faster", "doing", "site", "Bo", 2.0, 0),
        ("Offer a dark look", "done", "site", "Cem", 3.0, 2),
    ] {
        let record = list.add(name, None).unwrap();
        let mut set = |field: &str, value| list.set(&record, &id(field), Some(value)).unwrap();
        set("state", choice(state));
        set("area", choice(area));
        set("who", RecordValue::Person(who.into()));
        set("size", RecordValue::Number(size));
        let steps = (0..steps).map(|at| CardTask {
            text: format!("Step {}", at + 1),
            done: at < 1,
        });
        set("steps", RecordValue::Tasks(steps.collect()));
    }
    list
}

fn small() -> Records {
    let states = vec![
        RecordChoice::new("idea", "Ideas", Hue::Yellow),
        RecordChoice::new("next", "Next", Hue::Teal),
    ];
    let fields = vec![
        RecordField::new("task", "Task", FieldKind::Text),
        RecordField::new("state", "Status", FieldKind::Choice(states)),
        RecordField::new("notes", "Notes", FieldKind::Text),
        RecordField::new("who", "Person", FieldKind::Person),
    ];
    let mut list = Records::new("Later", fields).unwrap();
    list.layout = Layout::Columns;
    let record = list.add("Ask users about the new start", None).unwrap();
    list.set(&record, &id("state"), Some(choice("idea")))
        .unwrap();
    list
}

/// Two boards with a card and two notes beside them.
fn drawing() -> Canvas {
    let mut canvas = Canvas::new();
    let mut add = |name: &str, object: Object, area: [f32; 4], fill: Option<Hue>| {
        let mut element = Element::new(id(name), Form::Object(Box::new(object)), area);
        element.look.fill = fill.map(CanvasColor::Named);
        canvas.add(element).unwrap();
    };
    add(
        "work",
        Object::Records(work()),
        [0.0, 0.0, 960.0, 460.0],
        None,
    );
    add(
        "later",
        Object::Records(small()),
        [0.0, 500.0, 520.0, 320.0],
        None,
    );
    let card = Card {
        title: "Check the letters on the phone".into(),
        text: "Also the smallest one".into(),
        tags: vec![Tag::named("App"), Tag::named("8")],
        person: Some("Dana".into()),
        due: Date::new(2026, 3, 20),
        tasks: vec![CardTask {
            text: "Lend a phone".into(),
            done: true,
        }],
        ..Card::default()
    };
    add(
        "card",
        Object::Card(card),
        [560.0, 500.0, 280.0, 200.0],
        None,
    );
    for (name, text, x) in [
        ("first", "Why does it wait so long?", 860.0),
        ("second", "Thank the testers", 1010.0),
    ] {
        let note = Note {
            text: text.into(),
            ..Note::default()
        };
        let area = [x, 500.0, 140.0, 140.0];
        add(name, Object::Note(note), area, Some(Hue::Yellow));
    }
    canvas
}

fn list<'a>(rt: &'a Runtime<App>, name: &str) -> &'a Records {
    let element = rt.state.sketch.canvas().get(&id(name)).unwrap();
    match &element.form {
        Form::Object(object) => match &**object {
            Object::Records(list) => list,
            _ => panic!("another object"),
        },
        _ => panic!("no object"),
    }
}

fn card(rt: &Runtime<App>, name: &Id) -> Card {
    match &rt.state.sketch.canvas().get(name).unwrap().form {
        Form::Object(object) => match &**object {
            Object::Card(card) => card.clone(),
            _ => panic!("another object"),
        },
        _ => panic!("no object"),
    }
}

fn state_of(list: &Records, name: &str) -> Option<String> {
    let record = list.records().iter().find(|r| list.name_of(r) == name);
    let record = record.unwrap_or_else(|| panic!("{name} is not in {}", list.title));
    match record.values.get(&id("state"))? {
        RecordValue::Choice(id) => Some(id.as_str().to_owned()),
        _ => None,
    }
}

fn there(rt: &Runtime<App>, name: &str) -> bool {
    rt.state.sketch.canvas().get(&id(name)).is_some()
}

/// The place in the window of a point of an element, given as shares of its box.
fn at(rt: &Runtime<App>, name: &str, share: [f32; 2]) -> [f32; 2] {
    let [x, y, w, h] = rect(rt, &format!("c/element/{name}"));
    [x + w * share[0], y + h * share[1]]
}

fn pull(rt: &mut Runtime<App>, from: [f32; 2], to: [f32; 2]) {
    rt.pointer_move(from[0], from[1]);
    rt.pointer_down(from[0], from[1]);
    for step in 1..=8_u8 {
        let share = f32::from(step) / 8.0;
        let [x, y] = [0, 1].map(|i| from[i] + (to[i] - from[i]) * share);
        rt.pointer_move(x, y);
        settle(rt);
    }
}

fn drop_at(rt: &mut Runtime<App>, [x, y]: [f32; 2]) {
    rt.pointer_up(x, y);
    settle(rt);
}

fn alt() -> Mods {
    Mods {
        alt: true,
        ..Mods::default()
    }
}

#[test]
fn cnv370_a_card_snaps_into_the_column_under_the_pointer_in_one_step() {
    for dark in [false, true] {
        let mut rt = run(Kit::neutral(dark), drawing(), WIDE);
        let look = if dark { "dark" } else { "light" };
        save(&mut rt, WIDE, FOLDER, &format!("free-{look}"));
        let from = at(&rt, "card", [0.5, 0.2]);
        // The third column, above its middle.
        let to = at(&rt, "work", [0.6, 0.4]);
        pull(&mut rt, from, to);
        save(&mut rt, WIDE, FOLDER, &format!("over-{look}"));
        // The preview is the list as it would be, and nothing is kept yet.
        assert!(!there(&rt, "card"));
        assert_eq!(rt.state.sketch.revision(), 0);
        drop_at(&mut rt, to);
        let name = "Check the letters on the phone";
        let work = list(&rt, "work");
        assert_eq!(state_of(work, name).as_deref(), Some("review"));
        let record = work.records().iter().find(|r| work.name_of(r) == name);
        let values = &record.unwrap().values;
        assert_eq!(values[&id("area")], choice("app"));
        assert_eq!(values[&id("size")], RecordValue::Number(8.0));
        assert_eq!(values[&id("who")], RecordValue::Person("Dana".into()));
        let day = day_of(2026, 3, 20).unwrap();
        assert_eq!(values[&id("due")], RecordValue::Date(day));
        assert_eq!(rt.state.sketch.chosen(), [id("work")]);
        assert_eq!(rt.state.sketch.revision(), 1);
        save(&mut rt, WIDE, FOLDER, &format!("landed-{look}"));
        assert!(rt.state.sketch.undo());
        assert!(there(&rt, "card") && list(&rt, "work").records().len() == 4);
    }
}

#[test]
fn cnv371_several_notes_land_together_and_ctrl_keeps_them_free() {
    let mut rt = run(Kit::neutral(false), drawing(), WIDE);
    rt.state.sketch.choose([id("first"), id("second")]);
    settle(&mut rt);
    let from = at(&rt, "first", [0.5, 0.5]);
    let to = at(&rt, "later", [0.75, 0.5]);
    pull(&mut rt, from, to);
    save(&mut rt, WIDE, FOLDER, "over-two");
    drop_at(&mut rt, to);
    let later = list(&rt, "later");
    for name in ["Why does it wait so long?", "Thank the testers"] {
        assert_eq!(state_of(later, name).as_deref(), Some("next"));
    }
    assert!(!there(&rt, "first") && !there(&rt, "second"));
    assert!(rt.state.sketch.undo());
    // Escape takes the whole gesture back.
    settle(&mut rt);
    let from = at(&rt, "first", [0.5, 0.5]);
    pull(&mut rt, from, to);
    press(&mut rt, Key::Escape);
    drop_at(&mut rt, to);
    assert!(there(&rt, "first"));
    assert_eq!(list(&rt, "later").records().len(), 1);
}

/// Goes into a list with a double click on its edge.
fn go_in(rt: &mut Runtime<App>, name: &str) {
    rt.state.sketch.choose([id(name)]);
    rt.state.sketch.run(CanvasCommand::Write);
    settle(rt);
}

fn record_at(rt: &Runtime<App>, name: &str, record: &str) -> [f32; 2] {
    let key = format!("c/object/{name}/live/record/{record}");
    let [x, y, w, h] = rect(rt, &key);
    [x + w / 2.0, y + h / 2.0]
}

#[test]
fn cnv372_a_card_goes_from_board_to_board_and_onto_the_free_ground() {
    let mut rt = run(Kit::neutral(false), drawing(), WIDE);
    go_in(&mut rt, "work");
    let from = record_at(&rt, "work", "record-2");
    let to = at(&rt, "later", [0.25, 0.7]);
    pull(&mut rt, from, to);
    save(&mut rt, WIDE, FOLDER, "between-boards");
    assert_eq!(rt.state.sketch.revision(), 0);
    drop_at(&mut rt, to);
    let name = "Sign in with a link";
    assert_eq!(state_of(list(&rt, "later"), name).as_deref(), Some("idea"));
    assert_eq!(list(&rt, "work").records().len(), 3);
    assert_eq!(rt.state.sketch.revision(), 1);
    // The user is still in the first list, and takes the next one out onto the ground.
    let from = record_at(&rt, "work", "record-4");
    let to = at(&rt, "second", [0.5, 1.6]);
    pull(&mut rt, from, to);
    save(&mut rt, WIDE, FOLDER, "to-the-ground");
    drop_at(&mut rt, to);
    assert_eq!(list(&rt, "work").records().len(), 2);
    let new = rt.state.sketch.canvas().elements().last().unwrap();
    let out = card(&rt, &new.id.clone());
    assert_eq!(out.title, "Offer a dark look");
    assert_eq!(out.person.as_deref(), Some("Cem"));
    assert_eq!(out.tasks.len(), 2);
    let tags: Vec<&str> = out.tags.iter().map(|tag| tag.name.as_str()).collect();
    assert_eq!(tags, ["Site", "3"]);
    // Escape during the way leaves everything where it was.
    let revision = rt.state.sketch.revision();
    let from = record_at(&rt, "work", "record-1");
    pull(&mut rt, from, to);
    press(&mut rt, Key::Escape);
    drop_at(&mut rt, to);
    assert_eq!(rt.state.sketch.revision(), revision);
    assert_eq!(list(&rt, "work").records().len(), 2);
}

#[test]
fn cnv373_the_keys_take_a_card_out_and_put_it_into_the_other_board() {
    let mut rt = run(Kit::neutral(false), drawing(), WIDE);
    // A press gives the canvas the focus.
    let from = at(&rt, "second", [0.5, 0.5]);
    pull(&mut rt, from, from);
    drop_at(&mut rt, from);
    press_with(&mut rt, Key::Enter, alt());
    // The nearest list is not the one above, but both are near; it is where the note went.
    let name = "Thank the testers";
    let into = ["work", "later"]
        .into_iter()
        .find(|own| {
            let list = list(&rt, own);
            list.records().iter().any(|r| list.name_of(r) == name)
        })
        .unwrap();
    assert_eq!(into, "work");
    assert_eq!(state_of(list(&rt, into), name).as_deref(), Some("open"));
    // The user is in the list with the new card chosen, and moves it on.
    press_with(&mut rt, Key::Right, alt());
    assert_eq!(state_of(list(&rt, into), name).as_deref(), Some("doing"));
    save(&mut rt, WIDE, FOLDER, "over-the-limit");
    assert!(
        names(&mut rt, "heading")
            .iter()
            .any(|name| { name.starts_with("In progress is over its limit: 3 of 2") })
    );
    press_with(&mut rt, Key::Enter, alt());
    assert_eq!(list(&rt, "work").records().len(), 4);
    assert_eq!(focused(&rt), "c/stage");
    save(&mut rt, WIDE, FOLDER, "taken-out");
    // Once more, and it goes to the other board.
    press_with(&mut rt, Key::Enter, alt());
    assert_eq!(state_of(list(&rt, "later"), name).as_deref(), Some("idea"));
}

#[test]
fn cnv376_a_column_gets_a_limit_and_a_rule_and_a_card_its_steps() {
    let live = "c/object/work/live";
    let mut rt = run(Kit::neutral(false), drawing(), WIDE);
    go_in(&mut rt, "work");
    click(&mut rt, &format!("{live}/column/0"));
    click(&mut rt, &format!("{live}/column-limit"));
    type_text(&mut rt, "many");
    press(&mut rt, Key::Enter);
    // Letters are no limit; the field stays open and says so.
    assert_eq!(list(&rt, "work").fields()[1].choices()[0].limit, None);
    press(&mut rt, Key::Escape);
    click(&mut rt, &format!("{live}/column-limit"));
    type_text(&mut rt, "4");
    press(&mut rt, Key::Enter);
    click(&mut rt, &format!("{live}/column-rule"));
    type_text(&mut rt, "Clear and small");
    press(&mut rt, Key::Enter);
    let open = &list(&rt, "work").fields()[1].choices()[0];
    assert_eq!(
        (open.limit, open.rule.as_str()),
        (Some(4), "Clear and small")
    );
    save(&mut rt, WIDE, FOLDER, "column");
    press(&mut rt, Key::Escape);
    for _ in 0..2 {
        click(&mut rt, &format!("{live}/record/record-1"));
    }
    let [x, y, w, h] = rect(&rt, &format!("{live}/sheet/task"));
    rt.wheel(x + w / 2.0, y + h / 2.0, -400.0);
    settle(&mut rt);
    click(&mut rt, &format!("{live}/new-step"));
    type_text(&mut rt, "Choose a format");
    press(&mut rt, Key::Enter);
    // The next step can be written at once.
    type_text(&mut rt, "Write the file");
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Escape);
    click(&mut rt, &format!("{live}/step/0/tick"));
    let steps = &list(&rt, "work").records()[0].values[&id("steps")];
    let RecordValue::Tasks(steps) = steps else {
        panic!("no steps");
    };
    let steps: Vec<_> = steps.iter().map(|s| (s.text.as_str(), s.done)).collect();
    assert_eq!(
        steps,
        [("Choose a format", true), ("Write the file", false)]
    );
    save(&mut rt, WIDE, FOLDER, "sheet");
    click(&mut rt, &format!("{live}/take-out"));
    assert_eq!(list(&rt, "work").records().len(), 3);
    let all = names(&mut rt, "image");
    let card = all.iter().find(|name| name.starts_with("Card: Export"));
    assert!(card.is_some(), "{all:?}");
}

#[test]
fn cnv377_the_settings_reach_all_columns_and_the_estimate() {
    let live = "c/object/work/live";
    let mut rt = run(german(Kit::neutral(false)), drawing(), WIDE);
    go_in(&mut rt, "work");
    click(&mut rt, &format!("{live}/view"));
    save(&mut rt, WIDE, FOLDER, "settings-german");
    click(&mut rt, &format!("{live}/estimate/none"));
    assert_eq!(list(&rt, "work").estimate, None);
    click(&mut rt, &format!("{live}/rules/2"));
    assert!(rt.find(&format!("{live}/column-menu")).is_some());
    save(&mut rt, WIDE, FOLDER, "column-german");
}

#[test]
fn cnv388_a_card_lands_in_a_narrow_view_too() {
    let mut canvas = drawing();
    canvas.change(&[id("work")], |element| element.area[2] = 700.0);
    canvas.change(&[id("card")], |e| e.area = [0.0, 480.0, 280.0, 180.0]);
    canvas.remove(&[id("later"), id("first"), id("second")]);
    let mut rt = run(Kit::neutral(false), canvas, PHONE);
    rt.state.sketch.show([0.0, 120.0, 340.0, 540.0]);
    settle(&mut rt);
    save(&mut rt, PHONE, FOLDER, "narrow-free");
    let from = at(&rt, "card", [0.5, 0.2]);
    let to = [from[0] + 20.0, from[1] - 230.0];
    pull(&mut rt, from, to);
    save(&mut rt, PHONE, FOLDER, "narrow-over");
    drop_at(&mut rt, to);
    assert_eq!(list(&rt, "work").records().len(), 5);
}

#[test]
fn cnv388_each_button_of_a_panel_has_room_for_a_finger() {
    let live = "c/object/work/live";
    let mut rt = run(Kit::neutral(false), drawing(), WIDE);
    go_in(&mut rt, "work");
    let (mut seen, mut small) = (0, Vec::new());
    let mut check = |rt: &mut Runtime<App>, picture: &str| {
        // The mouse of the helpers has switched it off again.
        rt.set_touch_controls(true);
        settle(rt);
        save(rt, WIDE, FOLDER, picture);
        // The canvas shows it a little smaller than it is.
        let scale = rect(rt, "c/element/work")[2] / 960.0;
        for node in rt.elements() {
            let part = node.key.as_deref().and_then(|key| key.strip_prefix(live));
            let button = matches!(node.role, "button" | "checkbox");
            if let Some(part) = part.filter(|_| button) {
                let [w, h] = [node.rect[2] / scale, node.rect[3] / scale];
                if w < 43.5 || h < 43.5 {
                    small.push(format!("{part}: {w} x {h}"));
                }
                seen += 1;
            }
        }
    };
    click(&mut rt, &format!("{live}/column/1"));
    check(&mut rt, "touch-column");
    press(&mut rt, Key::Escape);
    for _ in 0..2 {
        click(&mut rt, &format!("{live}/record/record-2"));
    }
    check(&mut rt, "touch-sheet");
    assert!(small.is_empty(), "{small:#?}");
    assert!(seen > 12, "{seen}");
}

fn templates(kit: &Kit, look: &str) {
    let words = kit.ext::<TemplateWords>().into_owned();
    for template in Template::ALL {
        let canvas = template.canvas(&words).unwrap();
        let mut rt = run(kit.clone(), canvas, WIDE);
        save(
            &mut rt,
            WIDE,
            FOLDER,
            &format!("template-{}-{look}", template.name()),
        );
    }
}

#[test]
fn cnv380_the_templates_in_light() {
    templates(&Kit::neutral(false), "light");
}

#[test]
fn cnv380_the_templates_in_dark_and_german() {
    templates(&german(Kit::neutral(true)), "dark-german");
}

#[cfg(feature = "theme-projectious")]
#[test]
fn cnv388_the_projectious_theme() {
    use rune_kit_extended::rune_kit::KitEnv;
    use rune_kit_extended::view::theme_projectious::{AppearanceChoice, FAMILIES, FONTS, kit};
    for (choice, dark, look) in [
        (AppearanceChoice::Light, false, "projectious-light"),
        (AppearanceChoice::NavyDark, true, "projectious-dark"),
    ] {
        let env = KitEnv::new(dark);
        let kit = kit(choice, &env);
        let mut rt = run(kit, drawing(), WIDE);
        rt.update(|_, tx| {
            for font in FONTS {
                assert!(!tx.add_static_font(font).is_empty(), "a font loads");
            }
            tx.set_font_families(FAMILIES.0, FAMILIES.1);
        });
        settle(&mut rt);
        let from = at(&rt, "card", [0.5, 0.2]);
        let to = at(&rt, "work", [0.35, 0.4]);
        pull(&mut rt, from, to);
        save(&mut rt, WIDE, FOLDER, &format!("over-{look}"));
        drop_at(&mut rt, to);
        save(&mut rt, WIDE, FOLDER, &format!("landed-{look}"));
    }
}
