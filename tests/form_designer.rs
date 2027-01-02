//! The designer for forms (`form-designer`), used without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "form-designer")]

use std::collections::BTreeMap;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::form::{
    AnswerHarm, AnsweredField, DesignChange, DesignField, DesignGroup, DesignKind, DesignNode,
    DesignPage, DesignSection, FieldValue, FormDesign,
};
use rune_kit_extended::rune::{Cx, El, Env, Key, Mods, Runtime, col};
use rune_kit_extended::rune_kit::{self, Kit};
use rune_kit_extended::view::patterns::{FormDesigner, FormDesignerEvent, FormDesignerState};
use rune_kit_extended::view::tokens::Design;

#[path = "support/window.rs"]
mod window;

use window::{click, focused, has, names, node, press, press_with, rect, save, settle, type_text};

const WIDE: (f32, f32) = (1180.0, 860.0);
const PHONE: (f32, f32) = (360.0, 2400.0);

struct App {
    kit: Kit,
    design: FormDesign,
    designer: FormDesignerState,
    answers: BTreeMap<Id, usize>,
    undo: Vec<DesignChange>,
    redo: Vec<DesignChange>,
    affected: Vec<AnsweredField>,
    /// Whether the host applies what is proposed.
    applies: bool,
}

fn id(text: &str) -> Id {
    Id::new(text)
}

/// Registration for a stay: three fields, a group, and a second page.
fn design() -> FormDesign {
    let who = DesignSection::new(
        "who",
        "About you",
        vec![
            DesignField::new("name", "Your name", DesignKind::Text)
                .required()
                .into(),
            DesignField::new("nights", "Nights", DesignKind::Number)
                .limits("1", "14")
                .into(),
            DesignField::new("room", "Room", DesignKind::Choice)
                .options(&[("single", "Single"), ("double", "Double")])
                .into(),
        ],
    );
    let child = DesignField::new("child", "First name", DesignKind::Text);
    let children = DesignGroup::new("children", "Children", "Child", vec![child]);
    let more = DesignSection::new("more", "Who comes with you", vec![children.into()]);
    let wishes = DesignField::new("wishes", "Wishes", DesignKind::Lines);
    let last = DesignSection::new("last", "", vec![wishes.into()]);
    FormDesign::new(
        "Registration",
        vec![
            DesignPage::new("first", "Your stay", vec![who, more]),
            DesignPage::new("second", "", vec![last]),
        ],
    )
    .unwrap()
}

fn app(design: FormDesign) -> App {
    App {
        kit: Design::look(Kit::neutral(false)),
        design,
        designer: FormDesignerState::new("d"),
        answers: BTreeMap::new(),
        undo: Vec::new(),
        redo: Vec::new(),
        affected: Vec::new(),
        applies: true,
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    let designer = FormDesigner::new(
        |app: &App| &app.designer,
        |app: &mut App| &mut app.designer,
        |app: &App| &app.design,
    )
    .answers(|app: &App| &app.answers)
    .on_event(|app: &mut App, event, _| {
        let FormDesignerEvent::Changed {
            change,
            joins,
            affected,
            ..
        } = event
        else {
            return;
        };
        app.affected = affected;
        if !app.applies {
            return;
        }
        let undo = app.design.apply(change).unwrap();
        if !joins {
            app.undo.push(undo);
        }
        app.redo.clear();
    })
    .build_in(app, &app.kit, &mut layer);
    let page = col()
        .w_full()
        .h_full()
        .padding(16.0)
        .fill(app.kit.c.page)
        .child(designer);
    rune_kit::root(page, layer)
}

fn run_at(app: App, size: (f32, f32)) -> Runtime<App> {
    let mut rt = Runtime::new(app, view, size, Env::new(false, 2.0));
    settle(&mut rt);
    rt
}

fn run() -> Runtime<App> {
    run_at(app(design()), WIDE)
}

fn undo(rt: &mut Runtime<App>) {
    let app = &mut rt.state;
    let change = app.undo.pop().unwrap();
    app.redo.push(app.design.apply(change).unwrap());
    settle(rt);
}

fn redo(rt: &mut Runtime<App>) {
    let app = &mut rt.state;
    let change = app.redo.pop().unwrap();
    app.undo.push(app.design.apply(change).unwrap());
    settle(rt);
}

fn parts(design: &FormDesign, section: &str) -> Vec<String> {
    let mut sections = design.sections();
    let section = sections.find(|s| s.id.as_str() == section).unwrap();
    let ids = section.parts.iter().map(|part| part.id().to_string());
    ids.collect()
}

fn field<'a>(rt: &'a Runtime<App>, name: &str) -> &'a DesignField {
    rt.state.design.field(&id(name)).unwrap()
}

/// The focus on a line of the form.
fn on_line(rt: &mut Runtime<App>, name: &str) {
    click(rt, &format!("d/part/{name}"));
}

fn alt(rt: &mut Runtime<App>, key: Key) {
    let mods = Mods {
        alt: true,
        ..Mods::default()
    };
    press_with(rt, key, mods);
}

fn carry(rt: &mut Runtime<App>, from: &str, to: (f32, f32)) {
    let from = rt.find(from).unwrap();
    rt.pointer_down(from.0, from.1);
    for step in 1..=8_u8 {
        let share = f32::from(step) / 8.0;
        rt.pointer_move(
            from.0 + (to.0 - from.0) * share,
            from.1 + (to.1 - from.1) * share,
        );
        rt.frame(1.0 / 60.0);
    }
}

fn drag(rt: &mut Runtime<App>, from: &str, to: (f32, f32)) {
    carry(rt, from, to);
    rt.pointer_up(to.0, to.1);
    settle(rt);
}

/// A place in the upper or lower half of an element.
fn half(rt: &Runtime<App>, key: &str, lower: bool) -> (f32, f32) {
    let [x, y, w, h] = rect(rt, key);
    (x + w / 2.0, y + if lower { h - 6.0 } else { 6.0 })
}

/// `FDS-030`: a press on a kind adds a field behind the chosen one, and its name can be typed at once.
#[test]
fn fds030_the_palette_adds_a_field_behind_the_chosen_one() {
    let mut rt = run();
    save(&mut rt, WIDE, "form-designer", "start");
    on_line(&mut rt, "name");
    assert_eq!(rt.state.designer.chosen(), Some(&id("name")));
    click(&mut rt, "d/add/date");
    let new = rt.state.designer.chosen().unwrap().clone();
    assert_eq!(parts(&rt.state.design, "who")[1], new.to_string());
    assert_eq!(field(&rt, new.as_str()).label, "Date");
    type_text(&mut rt, " of arrival");
    assert_eq!(field(&rt, new.as_str()).label, "Date of arrival");
    save(&mut rt, WIDE, "form-designer", "added");
    // The field and its name are two steps, however many letters the name has.
    assert_eq!(rt.state.undo.len(), 2);
    undo(&mut rt);
    assert_eq!(field(&rt, new.as_str()).label, "Date");
    undo(&mut rt);
    assert_eq!(rt.state.design, design());
    redo(&mut rt);
    redo(&mut rt);
    assert_eq!(field(&rt, new.as_str()).label, "Date of arrival");
}

/// `FDS-030`: into a chosen group, behind a chosen group, and into a form without pages.
#[test]
fn fds030_the_palette_finds_a_place() {
    let mut rt = run();
    on_line(&mut rt, "children");
    click(&mut rt, "d/add/number");
    let Some(DesignNode::Group(group)) = rt.state.design.node(&id("children")) else {
        panic!("no group");
    };
    assert_eq!(group.fields.len(), 2);
    // A group cannot stand in a group, so it goes behind it.
    click(&mut rt, "d/add/group");
    assert_eq!(parts(&rt.state.design, "more").len(), 2);

    let mut rt = run_at(app(FormDesign::new("", Vec::new()).unwrap()), WIDE);
    click(&mut rt, "d/add/list");
    let fields: Vec<_> = rt.state.design.fields().collect();
    assert_eq!(fields[0].options.len(), 2);
    assert!(rt.state.design.problems().is_empty());
    assert_eq!(rt.state.undo.len(), 1);
}

/// `FDS-031`: a field moves by the pointer, and a new one comes in where it is dropped.
#[test]
fn fds031_fields_move_by_the_pointer() {
    let mut rt = run();
    let gap = half(&rt, "d/line/name", false);
    carry(&mut rt, "d/part/room", gap);
    settle(&mut rt);
    save(&mut rt, WIDE, "form-designer", "carried");
    rt.pointer_up(gap.0, gap.1);
    settle(&mut rt);
    assert_eq!(parts(&rt.state.design, "who"), ["room", "name", "nights"]);
    // Down within one list: behind the one that it is dropped on.
    let gap = half(&rt, "d/line/nights", true);
    drag(&mut rt, "d/part/room", gap);
    assert_eq!(parts(&rt.state.design, "who"), ["name", "nights", "room"]);
    assert_eq!(rt.state.undo.len(), 2);
    // Where it stands already: nothing.
    let gap = half(&rt, "d/line/room", false);
    drag(&mut rt, "d/part/room", gap);
    assert_eq!(rt.state.undo.len(), 2);
    // A new field into the group.
    let gap = half(&rt, "d/line/child", true);
    drag(&mut rt, "d/add/flag", gap);
    let Some(DesignNode::Group(group)) = rt.state.design.node(&id("children")) else {
        panic!("no group");
    };
    assert_eq!(group.fields[1].kind, DesignKind::Flag);
    // A group is not taken by a group, but by the section around it.
    let gap = half(&rt, "d/line/child", true);
    drag(&mut rt, "d/add/group", gap);
    assert_eq!(parts(&rt.state.design, "more").len(), 2);
}

/// `FDS-032`: the keys move a field through sections and groups, and remove it.
#[test]
fn fds032_fields_move_by_keyboard() {
    let mut rt = run();
    on_line(&mut rt, "nights");
    alt(&mut rt, Key::Down);
    assert_eq!(parts(&rt.state.design, "who"), ["name", "room", "nights"]);
    assert_eq!(focused(&rt), "d/part/nights");
    alt(&mut rt, Key::Down);
    assert_eq!(parts(&rt.state.design, "more"), ["nights", "children"]);
    alt(&mut rt, Key::Down);
    let inside = rt.state.design.place_of(&id("nights")).unwrap().inside;
    assert_eq!(inside, Some(id("children")));
    alt(&mut rt, Key::Up);
    alt(&mut rt, Key::Up);
    alt(&mut rt, Key::Up);
    assert_eq!(rt.state.design, design());
    // Without Alt the arrows only go along.
    press(&mut rt, Key::Down);
    assert_eq!(focused(&rt), "d/part/room");
    press(&mut rt, Key::Delete);
    assert_eq!(parts(&rt.state.design, "who"), ["name", "nights"]);
    assert_eq!(focused(&rt), "d/part/nights");
    undo(&mut rt);
    assert_eq!(rt.state.design, design());
}

/// `FDS-033`: pages and sections are added, named, moved and removed.
#[test]
fn fds033_pages_and_sections() {
    let mut rt = run();
    click(&mut rt, "d/add-page");
    type_text(&mut rt, "The end");
    assert_eq!(rt.state.design.pages()[2].title, "The end");
    click(&mut rt, "d/add-section/second");
    click(&mut rt, "d/settings/field/columns/input");
    assert!(rt.state.design.pages()[1].sections[1].two_columns);
    on_line(&mut rt, "second");
    alt(&mut rt, Key::Up);
    assert_eq!(rt.state.design.pages()[0].id, id("second"));
    click(&mut rt, "d/part/second/more");
    click(&mut rt, "d/part/second/more/remove");
    assert_eq!(rt.state.design.pages().len(), 2);
    assert_eq!(rt.state.designer.chosen(), None);
}

/// `FDS-034`: the menu of a field moves, copies and removes it.
#[test]
fn fds034_the_menu_does_what_the_keys_do() {
    let mut rt = run();
    click(&mut rt, "d/part/name/more");
    save(&mut rt, WIDE, "form-designer", "menu");
    click(&mut rt, "d/part/name/more/down");
    assert_eq!(parts(&rt.state.design, "who"), ["nights", "name", "room"]);
    click(&mut rt, "d/part/room/more");
    click(&mut rt, "d/part/room/more/duplicate");
    let copy = rt.state.designer.chosen().unwrap().clone();
    assert_eq!(parts(&rt.state.design, "who")[3], copy.to_string());
    assert_eq!(field(&rt, copy.as_str()).options.len(), 2);
    click(&mut rt, "d/part/nights/more");
    click(&mut rt, "d/part/nights/more/remove");
    assert_eq!(parts(&rt.state.design, "who").len(), 3);
}

/// `FDS-040`: the settings of a field: help, required, limits and the value to start with.
#[test]
fn fds040_the_settings_of_a_field() {
    let mut rt = run();
    on_line(&mut rt, "nights");
    click(&mut rt, "d/settings/field/help/input");
    type_text(&mut rt, "At most two weeks");
    click(&mut rt, "d/settings/field/required/input");
    click(&mut rt, "d/settings/field/least/input");
    press(&mut rt, Key::End);
    press(&mut rt, Key::Backspace);
    type_text(&mut rt, "2");
    click(&mut rt, "d/start/field/start/input");
    type_text(&mut rt, "3");
    let nights = field(&rt, "nights");
    assert_eq!(nights.help, "At most two weeks");
    assert!(nights.required);
    assert_eq!((nights.least.as_str(), nights.most.as_str()), ("2", "14"));
    assert_eq!(nights.start, Some(FieldValue::Text("3".into())));
    assert!(rt.state.design.problems().is_empty());
    save(&mut rt, WIDE, "form-designer", "settings");
    // A start outside the limits is named, and stays what the user typed.
    type_text(&mut rt, "0");
    assert!(has(&mut rt, "The starting value does not fit the field"));
}

/// `FDS-041`: options are added, renamed and removed; a new one counts once it has a name.
#[test]
fn fds041_the_options_of_a_field() {
    let mut rt = run();
    on_line(&mut rt, "room");
    let steps = rt.state.undo.len();
    click(&mut rt, "d/settings/group/options/add");
    assert_eq!(rt.state.undo.len(), steps, "an option without a name");
    type_text(&mut rt, "Suite");
    let labels = |rt: &Runtime<App>| -> Vec<String> {
        let options = field(rt, "room").options.iter();
        options.map(|option| option.label.clone()).collect()
    };
    assert_eq!(labels(&rt), ["Single", "Double", "Suite"]);
    assert_eq!(rt.state.undo.len(), steps + 1);
    save(&mut rt, WIDE, "form-designer", "options");
    click(&mut rt, "d/settings/group/options/row/3/up");
    assert_eq!(labels(&rt), ["Single", "Suite", "Double"]);
    click(&mut rt, "d/settings/group/options/row/1/remove");
    assert_eq!(labels(&rt), ["Suite", "Double"]);
    undo(&mut rt);
    assert_eq!(labels(&rt), ["Single", "Suite", "Double"]);
    let inputs = names(&mut rt, "text-input");
    assert_eq!(inputs.iter().filter(|n| *n == "Option").count(), 3);
}

/// `FDS-042`: another kind asks first if the field has answers, and keeps them if the user says so.
#[test]
fn fds042_a_change_that_costs_answers_asks_first() {
    let mut app = app(design());
    app.answers = BTreeMap::from([(id("room"), 12), (id("name"), 30)]);
    let mut rt = run_at(app, WIDE);
    assert!(has(&mut rt, "Your name, Short text, Required, Answers: 30"));
    on_line(&mut rt, "room");
    press(&mut rt, Key::Delete);
    assert_eq!(rt.state.design, design(), "nothing before the answer");
    assert!(has(&mut rt, "This field already has answers"));
    save(&mut rt, WIDE, "form-designer", "question");
    click(&mut rt, "d/ask/keep");
    assert_eq!(rt.state.design, design());
    assert_eq!(focused(&rt), "d/part/room");
    click(&mut rt, "d/settings/group/options/row/1/remove");
    click(&mut rt, "d/ask/go-on");
    assert_eq!(field(&rt, "room").options.len(), 1);
    assert_eq!(
        rt.state.affected[0].harm,
        AnswerHarm::OptionsGone(vec!["Single".into()])
    );
    undo(&mut rt);
    assert_eq!(rt.state.design, design());
    // A rule that answers may break is made at once, and named.
    click(&mut rt, "d/settings/field/required/input");
    assert!(field(&rt, "room").required);
    assert_eq!(rt.state.affected[0].harm, AnswerHarm::Stricter);
    assert!(
        node(
            &mut rt,
            "alert",
            "“Room” already has answers (12). They stay, even if they break the new rule."
        )
        .is_object()
    );
}

/// `FDS-043`: what the host refuses does not stay in the settings.
#[test]
fn fds043_the_settings_show_what_the_host_has() {
    let mut refuses = app(design());
    refuses.applies = false;
    let mut rt = run_at(refuses, WIDE);
    on_line(&mut rt, "name");
    click(&mut rt, "d/settings/field/label/input");
    type_text(&mut rt, "x");
    let shown = nodes_value(&mut rt, "Name");
    assert_eq!(shown, "Your name");
    // Numbers of rows that do not fit are not proposed, and named.
    rt.state.applies = true;
    on_line(&mut rt, "children");
    click(&mut rt, "d/settings/field/min/input");
    press(&mut rt, Key::End);
    type_text(&mut rt, "9");
    press(&mut rt, Key::Backspace);
    press(&mut rt, Key::Backspace);
    type_text(&mut rt, "90");
    assert!(has(
        &mut rt,
        "Enter whole numbers from 0 to 500, the fewest first."
    ));
}

fn nodes_value(rt: &mut Runtime<App>, name: &str) -> String {
    let node = node(rt, "text-input", name);
    node["value"].as_str().unwrap_or("").to_owned()
}

/// `FDS-050`: the preview is the form itself, with its pages, rules and groups.
#[test]
fn fds050_the_preview_is_the_form() {
    let mut rt = run();
    rt.state.designer.show_preview(true);
    settle(&mut rt);
    save(&mut rt, WIDE, "form-designer", "preview");
    click(&mut rt, "d/preview/next");
    assert!(has(&mut rt, "Your stay"), "the first page has an error");
    click(&mut rt, "d/preview/field/name/input");
    type_text(&mut rt, "Ada");
    click(&mut rt, "d/preview/next");
    click(&mut rt, "d/preview/submit");
    assert!(has(
        &mut rt,
        "The form is complete. The preview sends nothing."
    ));
    // Another design begins anew.
    let title = DesignChange::Titled("Stay".into());
    rt.state.design.apply(title).unwrap();
    settle(&mut rt);
    assert!(rt.find("d/preview-done").is_none());
    click(&mut rt, "d/preview/field/name/input");
    type_text(&mut rt, "B");
    assert_eq!(nodes_value(&mut rt, "Your name (required)"), "B");
}

/// `FDS-051`: on a phone the settings stand below what is chosen, and nothing is cut off.
#[test]
fn fds051_it_works_at_360_points() {
    let mut rt = run_at(app(design()), PHONE);
    save(&mut rt, PHONE, "form-designer", "phone");
    on_line(&mut rt, "room");
    save(&mut rt, PHONE, "form-designer", "phone-settings");
    let (line, settings) = (rect(&rt, "d/part/room"), rect(&rt, "d/settings-panel"));
    assert!(settings[1] > line[1]);
    assert!(settings[1] < rect(&rt, "d/part/more")[1]);
    for element in rt.elements() {
        let Some(key) = element.key.filter(|key| key.starts_with("d/")) else {
            continue;
        };
        let [x, _, w, _] = element.rect;
        assert!(x >= 0.0 && x + w <= 360.5, "{key} is cut off: {x} {w}");
    }
    click(&mut rt, "d/settings/field/label/input");
    type_text(&mut rt, "s");
    assert_eq!(field(&rt, "room").label.len(), 5);
}

/// `FDS-044`: a field is shown only on a condition, which the same editor makes as elsewhere.
#[test]
fn fds044_the_condition_of_a_field() {
    let mut rt = run();
    on_line(&mut rt, "name");
    assert!(has(
        &mut rt,
        "No field stands before this one, so there is nothing to ask for."
    ));
    on_line(&mut rt, "wishes");
    save(&mut rt, WIDE, "form-designer", "condition-none");
    click(&mut rt, "d/condition/0/add");
    // The first field that can be asked for comes first.
    click(&mut rt, "d/condition/1/value");
    let steps = rt.state.undo.len();
    type_text(&mut rt, "Ada");
    assert_eq!(rt.state.undo.len(), steps + 1, "typing is one step");
    save(&mut rt, WIDE, "form-designer", "condition");
    let wishes = field(&rt, "wishes");
    assert!(!wishes.shown_if.is_empty());
    assert!(rt.state.design.problems().is_empty());
    assert!(has(&mut rt, "Wishes, Long text, Shown on a condition"));
    // The preview follows it.
    rt.state.designer.show_preview(true);
    settle(&mut rt);
    assert!(rt.find("d/preview/next").is_none(), "one page is left");
    click(&mut rt, "d/preview/field/name/input");
    type_text(&mut rt, "Ada");
    assert!(rt.find("d/preview/next").is_some());
    // Behind the field that it asks for, the condition has nothing to ask.
    rt.state.designer.show_preview(false);
    let to = rt.state.design.place_of(&id("wishes")).unwrap();
    rt.state
        .design
        .apply(DesignChange::Moved { id: id("name"), to })
        .unwrap();
    assert!(rt.state.design.problems().is_empty());
    rt.state
        .design
        .apply(DesignChange::Removed(id("name")))
        .unwrap();
    settle(&mut rt);
    save(&mut rt, WIDE, "form-designer", "condition-fault");
    assert_eq!(rt.state.design.problems().len(), 1);
}

/// The host renames a field itself.
fn rename(rt: &mut Runtime<App>, name: &str, label: &str) {
    let mut changed = field(rt, name).clone();
    changed.label = label.into();
    let change = DesignChange::Edited(DesignNode::Field(changed));
    let undo = rt.state.design.apply(change).unwrap();
    rt.state.undo.push(undo);
    settle(rt);
}

/// `FDS-042`: an open question is void once the host has changed the form.
#[test]
fn fds042_a_question_ends_when_the_form_changes() {
    let mut rt = run();
    rt.state.answers = BTreeMap::from([(id("room"), 7)]);
    on_line(&mut rt, "room");
    click(&mut rt, "d/settings/group/options/row/1/remove");
    assert!(rt.find("d/ask/go-on").is_some());
    rename(&mut rt, "room", "By another");
    assert!(!rt.find("d/ask/go-on").is_some());
    let room = field(&rt, "room");
    assert_eq!((room.label.as_str(), room.options.len()), ("By another", 2));
    let back = rt.state.undo.pop().unwrap();
    rt.state.design.apply(back).unwrap();
    settle(&mut rt);
    assert!(
        rt.find("d/ask/go-on").is_none(),
        "it does not come back with the undo"
    );
}

/// `FDS-032`: with the keys a field with answers goes past a group without a question, and the menu
/// takes it into the group.
#[test]
fn fds032_a_field_with_answers_goes_past_a_group() {
    let mut rt = run();
    rt.state.answers = BTreeMap::from([(id("room"), 7)]);
    on_line(&mut rt, "room");
    alt(&mut rt, Key::Down);
    assert_eq!(parts(&rt.state.design, "more"), ["room", "children"]);
    alt(&mut rt, Key::Down);
    assert_eq!(parts(&rt.state.design, "more"), ["children", "room"]);
    assert!(!rt.find("d/ask/go-on").is_some());
    click(&mut rt, "d/part/room/more");
    click(&mut rt, "d/part/room/more/across");
    assert!(
        rt.find("d/ask/go-on").is_some(),
        "there it loses its answers"
    );
    click(&mut rt, "d/ask/go-on");
    let inside = rt.state.design.place_of(&id("room")).unwrap().inside;
    assert_eq!(inside, Some(id("children")));
}

/// `FDS-043`, `FDS-045`: a step of someone else ends the step of typing, and the field that the user
/// types in keeps the focus.
#[test]
fn fds045_typing_goes_on_after_a_step_of_someone_else() {
    let mut rt = run();
    on_line(&mut rt, "room");
    click(&mut rt, "d/settings/field/label/input");
    press(&mut rt, Key::End);
    type_text(&mut rt, "ab");
    assert_eq!(rt.state.undo.len(), 1);
    let title = DesignChange::Titled("By another".into());
    let undo = rt.state.design.apply(title).unwrap();
    rt.state.undo.push(undo);
    settle(&mut rt);
    type_text(&mut rt, "c");
    assert_eq!(field(&rt, "room").label, "Roomabc");
    assert_eq!(rt.state.undo.len(), 3);
    rename(&mut rt, "room", "Bed");
    type_text(&mut rt, "s");
    assert_eq!(field(&rt, "room").label.len(), 4, "the letter is there");
}

/// `FDS-012`: a value to start with that is not there stays, and is named, until the user sets one.
#[test]
fn fds012_an_unknown_start_stays() {
    let mut design = design();
    let mut room = design.field(&id("room")).unwrap().clone();
    room.start = Some(FieldValue::Choice(Some(id("gone"))));
    let start = room.start.clone();
    design
        .apply(DesignChange::Edited(DesignNode::Field(room)))
        .unwrap();
    let mut rt = run_at(app(design), WIDE);
    on_line(&mut rt, "room");
    click(&mut rt, "d/settings/field/help/input");
    type_text(&mut rt, "Help");
    assert_eq!(field(&rt, "room").help, "Help");
    assert_eq!(field(&rt, "room").start, start);
}
