//! Things that land in a list and entries that leave it, heads of columns and steps, `CNV-370` to
//! `CNV-378` and `CNV-389`.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::canvas::{
    Canvas, FieldKind, Form, Layout, Object, RecordChoice, RecordField, RecordValue, Records,
};
use rune_kit_extended::rune::{Key, Mods, PhysicalInput, Runtime};
use rune_kit_extended::view::canvas::CanvasState;
use rune_kit_extended::view::messages::{CanvasMessages, CanvasRecordsMessages};

use crate::boards::beside;
use crate::lists::{choice, fill, list, on, step};
use crate::rig::{
    ALT, App, CTRL, Setup, act, announced, assert_targets, canvas, controls, double_at, drag,
    drawing, edit, fits, has_words, hold, holds, id, middle, note, object, object_of, open,
    open_with, place, press_at, said, shape, shows, spot, spots,
};
use crate::support::{focused, nodes, press, press_with, settle, type_text};

fn words() -> CanvasRecordsMessages {
    CanvasRecordsMessages::default()
}

fn two() -> Records {
    let mut list = list();
    fill(&mut list, &[("Alpha", "todo"), ("Gamma", "done")]);
    list
}

fn records<'a>(rt: &'a Runtime<App>, name: &str) -> &'a Records {
    let Object::Records(records) = object_of(canvas(rt), name) else {
        panic!("{name} is a list");
    };
    records
}

fn entry(rt: &Runtime<App>, list: &str, name: &str) -> Option<(Id, Option<RecordValue>)> {
    let list = records(rt, list);
    let own = list.records().iter().find(|r| list.name_of(r) == name)?;
    Some((own.id.clone(), own.values.get(&id("state")).cloned()))
}

/// The middle of an element in the window.
fn at(rt: &Runtime<App>, name: &str) -> (f32, f32) {
    let [x, y, w, h] = canvas(rt).get(&id(name)).unwrap().area;
    place(rt, [x + w / 2.0, y + h / 2.0])
}

/// A little above the card "Gamma" in the column of what is done.
fn before_gamma(rt: &Runtime<App>) -> (f32, f32) {
    let [x, y, w, _] = spot(rt, "Gamma");
    (x + w / 2.0, y - 2.0)
}

/// `CNV-370`: a dragged note shows as a card of the list at the pointer, and becomes an entry as one step.
#[test]
fn cnv370_a_note_becomes_an_entry() {
    let mut rt = open(beside(two()));
    let whole = canvas(&rt).clone();
    let (from, to) = (at(&rt, "n1"), before_gamma(&rt));
    let below = spot(&rt, "Gamma")[1];
    hold(&mut rt, from, to);
    let near = |r: &[f32; 4]| {
        let wide = [r[0] - 40.0, r[1] - 40.0, r[2] + 80.0, r[3] + 80.0];
        holds(wide, [to.0, to.1, 0.0, 0.0])
    };
    let floating = spots(&rt, "First");
    assert!(floating.iter().any(near), "{floating:?} at {to:?}");
    // It is a card of the list and no longer a note of 160 by 160 points.
    let side = 160.0 * rt.state.state.scale();
    let all = rt.elements();
    let mut notes = all.iter().filter(|e| {
        let names = [&e.accessible_name, &e.label, &e.text];
        let named = names
            .iter()
            .any(|n| n.as_deref().is_some_and(|n| has_words(n, "First")));
        let square = (e.rect[2] - side).abs() < 1.0 && (e.rect[3] - side).abs() < 1.0;
        named && square && near(&e.rect)
    });
    assert!(notes.next().is_none(), "it is still a note");
    assert!(
        spot(&rt, "Gamma")[1] > below + 10.0,
        "there is a gap above the card that follows"
    );
    assert_eq!(
        records(&rt, "l").records().len(),
        2,
        "nothing landed so far"
    );
    rt.pointer_up(to.0, to.1);
    settle(&mut rt);
    assert!(canvas(&rt).get(&id("n1")).is_none());
    let (_, state) = entry(&rt, "l", "First").expect("an entry");
    assert_eq!(state, Some(choice("done")));
    // It stands where it was let go, above "Gamma".
    assert!(spot(&rt, "First")[1] < spot(&rt, "Gamma")[1]);
    edit(&mut rt, |s| assert!(s.undo()));
    assert_eq!(*canvas(&rt), whole);
}

/// `CNV-371`: several notes and cards land together, from top to bottom.
#[test]
fn cnv371_several_things_land_in_their_order() {
    let mut rt = open(beside(two()));
    edit(&mut rt, |s| s.choose([id("n2"), id("c"), id("n1")]));
    let (from, to) = (at(&rt, "n1"), before_gamma(&rt));
    drag(&mut rt, from, to);
    let list = records(&rt, "l");
    assert_eq!(list.records().len(), 5);
    let mut done: Vec<(f32, &str)> = ["First", "Second", "Build a shelf"]
        .iter()
        .map(|name| (spot(&rt, name)[1], *name))
        .collect();
    done.sort_by(|a, b| a.0.total_cmp(&b.0));
    let order: Vec<_> = done.iter().map(|d| d.1).collect();
    assert_eq!(order, ["First", "Second", "Build a shelf"]);
    assert_eq!(canvas(&rt).elements().len(), 1);
    edit(&mut rt, |s| assert!(s.undo()));
    assert_eq!(canvas(&rt).elements().len(), 4);
}

/// `CNV-371`: with anything else in the choice, or on a locked list, nothing lands.
#[test]
fn cnv371_nothing_lands_with_other_things_or_on_a_locked_list() {
    let mut drawing = beside(two());
    drawing
        .add(shape("s", "", [900.0, 340.0, 60.0, 60.0]))
        .unwrap();
    let mut rt = open(drawing);
    edit(&mut rt, |s| s.choose([id("n1"), id("s")]));
    let (from, to) = (at(&rt, "n1"), before_gamma(&rt));
    drag(&mut rt, from, to);
    assert_eq!(records(&rt, "l").records().len(), 2);
    assert!(canvas(&rt).get(&id("n1")).is_some());

    let mut drawing = beside(two());
    drawing.change(&[id("l")], |e| e.locked = true);
    let mut rt = open(drawing);
    let (from, to) = (at(&rt, "n1"), before_gamma(&rt));
    drag(&mut rt, from, to);
    assert_eq!(records(&rt, "l").records().len(), 2);
    assert!(canvas(&rt).get(&id("n1")).is_some());
}

/// `CNV-371`: things stay free while Ctrl or Alt is held, and Escape takes the whole drag back.
#[test]
fn cnv371_keys_keep_things_free_or_take_the_drag_back() {
    for mods in [CTRL, ALT] {
        let mut rt = open(beside(two()));
        let (from, to) = (at(&rt, "n1"), before_gamma(&rt));
        hold(&mut rt, from, to);
        rt.physical_with_fallback(PhysicalInput::Modifiers(mods), None);
        rt.pointer_move(to.0 + 1.0, to.1);
        rt.frame(1.0 / 60.0);
        rt.pointer_up(to.0 + 1.0, to.1);
        settle(&mut rt);
        rt.physical_with_fallback(PhysicalInput::Modifiers(Mods::NONE), None);
        assert_eq!(records(&rt, "l").records().len(), 2);
        assert!(canvas(&rt).elements().len() >= 4);
    }
    let mut rt = open(beside(two()));
    let whole = canvas(&rt).clone();
    let (from, to) = (at(&rt, "n1"), before_gamma(&rt));
    hold(&mut rt, from, to);
    press(&mut rt, Key::Escape);
    rt.pointer_up(to.0, to.1);
    settle(&mut rt);
    assert_eq!(*canvas(&rt), whole);
}

/// Two lists side by side with room below them.
fn lists() -> Canvas {
    let mut other = list();
    fill(&mut other, &[("Omega", "doing")]);
    other.layout = Layout::Columns;
    let mut canvas = on(two(), Layout::Columns, [20.0, 20.0, 560.0, 500.0]);
    let area = [620.0, 20.0, 560.0, 500.0];
    canvas
        .add(object("m", Object::Records(other), area))
        .unwrap();
    canvas
}

/// Goes into the list "l" with a double press below its cards.
fn go_in(rt: &mut Runtime<App>) {
    let [x, y, w, h] = canvas(rt).get(&id("l")).unwrap().area;
    let at = place(rt, [x + w / 2.0, y + h - 20.0]);
    double_at(rt, at);
}

fn cards(rt: &Runtime<App>) -> Vec<(Id, String)> {
    let all = canvas(rt).elements().filter_map(|e| match &e.form {
        Form::Object(object) => match &**object {
            Object::Card(card) => Some((e.id.clone(), card.title.clone())),
            _ => None,
        },
        _ => None,
    });
    all.collect()
}

/// `CNV-372`: an entry that is dragged out becomes a card where it is let go, as one step.
#[test]
fn cnv372_an_entry_becomes_a_card() {
    let mut rt = open(lists());
    go_in(&mut rt);
    let whole = canvas(&rt).clone();
    let (from, to) = (middle(spot(&rt, "Alpha")), place(&rt, [400.0, 680.0]));
    hold(&mut rt, from, to);
    assert_eq!(*canvas(&rt), whole, "nothing changes until it is let go");
    rt.pointer_up(to.0, to.1);
    settle(&mut rt);
    let new = cards(&rt);
    assert_eq!(new.len(), 1);
    assert_eq!(new[0].1, "Alpha");
    assert!(entry(&rt, "l", "Alpha").is_none());
    let [x, y, w, h] = canvas(&rt).get(&new[0].0).unwrap().area;
    assert!(
        holds([x, y, w, h], [400.0, 680.0, 0.0, 0.0]),
        "{:?}",
        [x, y, w, h]
    );
    edit(&mut rt, |s| assert!(s.undo()));
    assert_eq!(*canvas(&rt), whole);
}

/// `CNV-372`: an entry goes into another list at the place under the pointer, as one step.
#[test]
fn cnv372_an_entry_goes_into_another_list() {
    let mut rt = open(lists());
    go_in(&mut rt);
    let whole = canvas(&rt).clone();
    let (from, to) = (middle(spot(&rt, "Alpha")), middle(spot(&rt, "Omega")));
    drag(&mut rt, from, (to.0, to.1 + 30.0));
    assert!(entry(&rt, "l", "Alpha").is_none());
    let (_, state) = entry(&rt, "m", "Alpha").expect("an entry of the other list");
    assert_eq!(state, Some(choice("doing")));
    assert!(cards(&rt).is_empty());
    edit(&mut rt, |s| assert!(s.undo()));
    assert_eq!(*canvas(&rt), whole);
}

/// `CNV-373`: Alt+Enter puts the chosen things into the nearest list and leads the user there.
#[test]
fn cnv373_the_keys_land_a_note() {
    let mut rt = open(beside(two()));
    let first = at(&rt, "n1");
    press_at(&mut rt, first);
    announced(&mut rt);
    press_with(&mut rt, Key::Enter, ALT);
    assert!(entry(&rt, "l", "First").is_some());
    assert!(canvas(&rt).get(&id("n1")).is_none());
    let heard = announced(&mut rt);
    assert!(heard.iter().any(|t| fits(&words().landed, t)), "{heard:?}");
    // The keys belong to the new entry: Alt with an arrow moves it.
    let (_, before) = entry(&rt, "l", "First").unwrap();
    let key = if before == Some(choice("done")) {
        Key::Left
    } else {
        Key::Right
    };
    press_with(&mut rt, key, ALT);
    let (_, after) = entry(&rt, "l", "First").unwrap();
    assert_ne!(before, after);
}

/// `CNV-373`: in a list Alt+Enter takes the entry out, and once more leads on to the other list.
#[test]
fn cnv373_the_keys_take_an_entry_to_another_list() {
    let mut rt = open(lists());
    go_in(&mut rt);
    let alpha = middle(spot(&rt, "Alpha"));
    press_at(&mut rt, alpha);
    announced(&mut rt);
    press_with(&mut rt, Key::Enter, ALT);
    assert!(entry(&rt, "l", "Alpha").is_none());
    assert_eq!(cards(&rt).len(), 1);
    let heard = announced(&mut rt);
    assert!(
        heard.iter().any(|t| fits(&words().taken_out, t)),
        "{heard:?}"
    );
    press_with(&mut rt, Key::Enter, ALT);
    assert!(entry(&rt, "m", "Alpha").is_some(), "the other list has it");
    assert!(cards(&rt).is_empty());
}

fn limited(limit: u32) -> Records {
    let mut list = list();
    let own = fill(
        &mut list,
        &[("Alpha", "todo"), ("Bravo", "todo"), ("Gamma", "done")],
    );
    for (own, size) in own.iter().zip([2.0, 5.5, 1.0]) {
        list.set(own, &id("size"), Some(RecordValue::Number(size)))
            .unwrap();
    }
    list.estimate = Some(id("size"));
    let first = RecordChoice::new("todo", "To do", rune_kit_extended::model::canvas::Hue::Gray);
    let first = first.limited(limit).ruled("Only what is ready");
    list.set_choice(&id("state"), first).unwrap();
    list
}

/// All that is read or shown.
fn heard(rt: &mut Runtime<App>) -> Vec<String> {
    let shown = rt
        .elements()
        .into_iter()
        .filter_map(|e| e.text.as_ref().map(ToString::to_string));
    let mut all: Vec<String> = shown.collect();
    for node in nodes(rt) {
        for part in ["name", "value", "description"] {
            all.extend(node[part].as_str().map(str::to_owned));
        }
    }
    all
}

/// `CNV-374`, `CNV-375`: the head shows limit, sum and rule, and says when there are too many.
#[test]
fn cnv374_cnv375_the_head_of_a_column() {
    let area = [20.0, 20.0, 1_100.0, 700.0];
    let mut full = open(on(limited(1), Layout::Columns, area));
    let over = said(&mut full, &words().over);
    assert!(!over.is_empty(), "two entries where one is allowed");
    assert!(shows(&mut full, "Only what is ready"));
    // 2 + 5.5 = 7.5
    let all = heard(&mut full);
    assert!(all.iter().any(|t| has_words(t, "7.5")), "{all:?}");
    let mut fine = open(on(limited(3), Layout::Columns, area));
    assert!(said(&mut fine, &words().over).is_empty());
    let all = heard(&mut fine);
    assert!(
        all.iter().any(|t| has_words(t, "2") && has_words(t, "3")),
        "two of three: {all:?}"
    );
}

/// The fields that this message names.
fn field(rt: &Runtime<App>, name: &str) -> Option<[f32; 4]> {
    let all = rt.elements();
    let found = all.iter().find(|e| {
        let own = e.accessible_name.as_deref().or(e.label.as_deref());
        ["textbox", "spinbutton"].contains(&e.role) && own.is_some_and(|n| fits(name, n))
    });
    found.map(|e| e.rect)
}

/// Opens the head of the column "To do" in the list "l".
fn open_head(rt: &mut Runtime<App>) {
    let head = spots(rt, "To do")
        .into_iter()
        .min_by(|a, b| a[1].total_cmp(&b[1]));
    press_at(rt, middle(head.expect("a head")));
}

fn head_of_list(list: Records) -> Runtime<App> {
    let mut rt = open(on(list, Layout::Columns, [20.0, 20.0, 1_100.0, 700.0]));
    go_in(&mut rt);
    open_head(&mut rt);
    rt
}

fn column(rt: &Runtime<App>) -> RecordChoice {
    let field = records(rt, "l").field(&id("state")).unwrap();
    field.choice(&id("todo")).unwrap().clone()
}

fn write(rt: &mut Runtime<App>, at: [f32; 4], text: &str) {
    press_at(rt, middle(at));
    press_with(rt, Key::Command('a'), CTRL);
    type_text(rt, text);
}

/// `CNV-376`: a press on the head opens name, limit and rule; a wrong limit keeps the field open.
#[test]
fn cnv376_the_head_opens_the_column() {
    let words = words();
    let mut rt = head_of_list(limited(1));
    let limit = field(&rt, &words.limit).expect("a field for the limit");
    assert!(field(&rt, &words.name).is_some() && field(&rt, &words.rule).is_some());
    assert!(shows(&mut rt, &words.color));
    for wrong in ["many", "0", "5001", "2.5"] {
        write(&mut rt, limit, wrong);
        let own = focused(&rt);
        press(&mut rt, Key::Enter);
        assert_eq!(focused(&rt), own, "{wrong}");
        let marked = nodes(&mut rt).iter().any(|n| {
            let states = n["states"].as_array();
            states.is_some_and(|all| all.iter().any(|s| s == "invalid"))
        });
        assert!(marked, "{wrong}");
        assert_eq!(column(&rt).limit, Some(1));
    }
    write(&mut rt, limit, "7");
    press(&mut rt, Key::Enter);
    assert_eq!(column(&rt).limit, Some(7));
}

/// `CNV-376`: a written name and a written rule change the column.
#[test]
fn cnv376_the_name_and_the_rule_of_a_column_change() {
    let mut rt = head_of_list(limited(1));
    let name = field(&rt, &words().name).expect("a field for the name");
    write(&mut rt, name, "Waiting");
    press(&mut rt, Key::Enter);
    assert_eq!(column(&rt).name, "Waiting");
    let rule = field(&rt, &words().rule).expect("a field for the rule");
    write(&mut rt, rule, "Ask first");
    // Which key ends a field that may have several lines is not said; Tab leaves every field.
    press(&mut rt, Key::Tab);
    let now = column(&rt).rule;
    assert!(now.trim() == "Ask first", "{now:?}");
    assert_eq!(records(&rt, "l").records().len(), 3);
}

/// Presses what opens the settings of a list, until this shows.
fn find_setting(rt: &mut Runtime<App>, name: &str) {
    let words = words();
    for opener in [&words.view, &words.columns, &words.table, &words.estimate] {
        if !controls(rt, name).is_empty() || !spots(rt, name).is_empty() {
            return;
        }
        if let Some(c) = controls(rt, opener).iter().find(|c| !c.disabled) {
            press_at(rt, c.middle());
        }
    }
    assert!(
        !controls(rt, name).is_empty() || !spots(rt, name).is_empty(),
        "{name}"
    );
}

/// Everything with this name that takes the keys.
fn named_stops(rt: &Runtime<App>, name: &str) -> Vec<[f32; 4]> {
    let all = rt.elements().into_iter().filter(|e| {
        let own = e.accessible_name.as_deref().or(e.label.as_deref());
        e.focusable && !e.exiting && own.is_some_and(|n| has_words(n, name))
    });
    all.map(|e| e.rect).collect()
}

/// `CNV-377`: the settings lead to each column, also to one that has no entries.
#[test]
fn cnv377_the_settings_lead_to_every_column() {
    let words = words();
    for name in ["To do", "Doing", "Done"] {
        let area = [20.0, 20.0, 1_100.0, 700.0];
        let mut rt = open(on(limited(1), Layout::Columns, area));
        go_in(&mut rt);
        // The heads on the canvas have these names, too, so only what comes with the settings counts.
        let before = named_stops(&rt, name);
        find_setting(&mut rt, &words.column_rules);
        let entry = |rt: &Runtime<App>| {
            let now = named_stops(rt, name).into_iter();
            let mut new = now.filter(|r| !before.iter().any(|b| b == r));
            new.next()
        };
        if entry(&rt).is_none() {
            act(&mut rt, &words.column_rules);
        }
        let entry = entry(&rt).unwrap_or_else(|| panic!("no way to {name}"));
        press_at(&mut rt, middle(entry));
        assert!(field(&rt, &words.limit).is_some(), "{name} opens");
    }
}

/// Opens the settings of the list and takes this field for the estimate.
fn take_estimate(rt: &mut Runtime<App>, names: &[&str]) {
    let words = words();
    find_setting(rt, &words.estimate);
    let choice = |rt: &Runtime<App>| {
        let all = names.iter().flat_map(|name| controls(rt, name));
        all.map(|c| c.middle()).next()
    };
    if choice(rt).is_none() {
        act(rt, &words.estimate);
    }
    let at = choice(rt).unwrap_or_else(|| panic!("none of {names:?} is offered"));
    press_at(rt, at);
}

/// `CNV-377`: the settings choose the field with the estimate, or none.
#[test]
fn cnv377_the_settings_choose_the_estimate() {
    let words = words();
    let mut list = limited(1);
    let hours = list.add_field("Hours", FieldKind::Number).unwrap();
    for (names, wanted) in [
        (vec!["Hours"], Some(hours)),
        (vec![words.none.as_str(), words.without.as_str()], None),
    ] {
        let area = [20.0, 20.0, 1_100.0, 700.0];
        let mut rt = open(on(list.clone(), Layout::Columns, area));
        go_in(&mut rt);
        assert_eq!(records(&rt, "l").estimate, Some(id("size")));
        take_estimate(&mut rt, &names);
        assert_eq!(records(&rt, "l").estimate, wanted);
    }
}

fn with_steps() -> Canvas {
    let mut list = list();
    let own = fill(&mut list, &[("Alpha", "todo")]);
    let steps = RecordField::new("steps", "Steps", FieldKind::Tasks);
    let steps = list.add_field(steps.name, steps.kind).unwrap();
    let tasks = vec![
        step("Measure", true),
        step("Cut", false),
        step("Paint", false),
    ];
    list.set(&own[0], &steps, Some(RecordValue::Tasks(tasks)))
        .unwrap();
    on(list, Layout::Columns, [20.0, 20.0, 1_100.0, 700.0])
}

fn steps(rt: &Runtime<App>) -> Vec<(String, bool)> {
    let list = records(rt, "l");
    let all = list.records()[0].values.values();
    let tasks = all.filter_map(|v| match v {
        RecordValue::Tasks(tasks) => Some(tasks.clone()),
        _ => None,
    });
    tasks.flatten().map(|t| (t.text, t.done)).collect()
}

/// `CNV-378`: a card shows how many of its steps are done.
#[test]
fn cnv378_a_card_shows_its_steps() {
    let mut rt = open(with_steps());
    let all = heard(&mut rt);
    // One of three.
    let fine = |t: &String| has_words(t, "1") && has_words(t, "3");
    assert!(all.iter().any(fine), "{all:?}");
}

/// Opens the sheet of the entry "Alpha".
fn open_sheet(rt: &mut Runtime<App>) {
    go_in(rt);
    let alpha = middle(spot(rt, "Alpha"));
    press_at(rt, alpha);
    if field(rt, &words().new_step).is_none() {
        press(rt, Key::Enter);
    }
    if field(rt, &words().new_step).is_none() {
        act(rt, &words().full);
    }
}

/// `CNV-378`: the sheet ticks and adds steps, and Enter goes on with the next new one.
#[test]
fn cnv378_the_sheet_changes_the_steps() {
    let words = words();
    let mut rt = open(with_steps());
    open_sheet(&mut rt);
    let new = field(&rt, &words.new_step).expect("a field for a new step");
    press_at(&mut rt, middle(new));
    for text in ["Sand", "Oil"] {
        type_text(&mut rt, text);
        press(&mut rt, Key::Enter);
    }
    let now = steps(&rt);
    let texts: Vec<_> = now.iter().map(|s| s.0.as_str()).collect();
    assert_eq!(texts, ["Measure", "Cut", "Paint", "Sand", "Oil"]);
    let ticks: Vec<_> = rt
        .elements()
        .into_iter()
        .filter(|e| ["checkbox", "switch"].contains(&e.role))
        .collect();
    let cut = ticks.iter().find(|e| {
        let own = e.accessible_name.as_deref().or(e.label.as_deref());
        own.is_some_and(|n| has_words(n, "Cut"))
    });
    let at = middle(cut.expect("a tick for the step").target);
    press_at(&mut rt, at);
    assert!(steps(&rt)[1].1);
}

/// `CNV-389`: what is open over a list lies above an element that stands in front of it.
#[test]
fn cnv389_what_is_open_lies_above_other_elements() {
    let words = words();
    let head = head_of_list(limited(1));
    let limit = field(&head, &words.limit).expect("a field for the limit");
    let corner = crate::rig::drawn(&head, (limit[0], limit[1]));
    // The same list, with a note in front of it where the field for the limit opens.
    let mut canvas = on(limited(1), Layout::Columns, [20.0, 20.0, 1_100.0, 700.0]);
    let mut above = note("above", "", [corner[0] - 20.0, corner[1] - 20.0]);
    above.area = [
        corner[0] - 20.0,
        corner[1] - 20.0,
        limit[2] + 40.0,
        limit[3] + 40.0,
    ];
    canvas.add(above).unwrap();
    let mut rt = open(canvas);
    go_in(&mut rt);
    open_head(&mut rt);
    let now = field(&rt, &words.limit).expect("a field for the limit");
    write(&mut rt, now, "7");
    press(&mut rt, Key::Enter);
    assert_eq!(column(&rt).limit, Some(7));
}

/// `CNV-389`: the actions for an entry stay in view, also at the edge.
#[test]
fn cnv389_the_actions_for_an_entry_stay_in_view() {
    let words = words();
    let mut list = list();
    fill(&mut list, &[("Zulu", "done")]);
    let mut rt = open(on(list, Layout::Columns, [500.0, 200.0, 690.0, 690.0]));
    go_in(&mut rt);
    let zulu = middle(spot(&rt, "Zulu"));
    press_at(&mut rt, zulu);
    let actions = controls(&rt, &words.take_out);
    assert!(!actions.is_empty());
    for action in actions.iter().chain(&controls(&rt, &words.remove_entry)) {
        assert!(
            holds([0.0, 0.0, 1_200.0, 900.0], action.rect),
            "{:?}",
            action.rect
        );
    }
}

/// `CNV-373`: the act to land stands also in the menu of the canvas, and is off without a list.
#[test]
fn cnv373_without_a_list_nothing_lands() {
    use rune_kit_extended::view::canvas::CanvasCommand;
    assert!(!CanvasMessages::default().land.is_empty());
    let mut rt = open(drawing([note("n", "Alone", [100.0, 100.0])]));
    edit(&mut rt, |s| s.choose([id("n")]));
    assert!(!rt.state.state.can(CanvasCommand::Land));
    press_with(&mut rt, Key::Enter, ALT);
    assert!(canvas(&rt).get(&id("n")).is_some());
}

/// `CNV-388`: on touch and at full size, targets are at least 44 points, 360 points wide.
#[test]
fn cnv388_targets_for_fingers() {
    let setup = Setup {
        size: (360.0, 720.0),
        touch: true,
        ..Setup::default()
    };
    let canvas = on(limited(1), Layout::Columns, [10.0, 80.0, 340.0, 560.0]);
    let mut rt = open_with(CanvasState::new(canvas), setup);
    edit(&mut rt, |s| {
        s.run(rune_kit_extended::view::canvas::CanvasCommand::ZoomReset);
    });
    go_in(&mut rt);
    assert!((rt.state.state.scale() - 1.0).abs() < 0.01);
    assert_targets(&rt, |c| !c.disabled);
}

/// `CNV-378`: the sheet writes a step anew and takes one away.
#[test]
fn cnv378_the_sheet_writes_and_removes_steps() {
    let words = words();
    let mut rt = open(with_steps());
    open_sheet(&mut rt);
    let of = |rt: &Runtime<App>, roles: &[&str], text: &str| {
        let all = rt.elements();
        let found = all.iter().find(|e| {
            let names = [&e.text, &e.accessible_name, &e.label];
            let named = names
                .iter()
                .any(|n| n.as_deref().is_some_and(|n| has_words(n, text)));
            (roles.is_empty() || roles.contains(&e.role)) && named && !e.exiting
        });
        found.map(|e| e.rect)
    };
    let field = of(&rt, &["textbox"], "Cut").or_else(|| {
        // A text that becomes a field when it is pressed; the tick has the same name.
        let all = rt.elements();
        let own = all.iter().find(|e| {
            e.text.as_deref() == Some("Cut") && !["checkbox", "switch"].contains(&e.role)
        });
        own.map(|e| e.rect)
    });
    write(&mut rt, field.expect("the text of a step"), "Saw");
    press(&mut rt, Key::Enter);
    assert_eq!(steps(&rt)[1], ("Saw".to_owned(), false));
    let line = of(&rt, &[], "Paint").expect("the last step");
    let mut all = controls(&rt, &words.remove);
    all.sort_by(|a, b| {
        let by = |c: &crate::rig::Control| (c.middle().1 - middle(line).1).abs();
        by(a).total_cmp(&by(b))
    });
    press_at(&mut rt, all.first().expect("a button to remove").middle());
    let texts: Vec<_> = steps(&rt).into_iter().map(|s| s.0).collect();
    assert_eq!(texts[..2], ["Measure", "Saw"]);
    assert!(!texts.contains(&"Paint".to_owned()), "{texts:?}");
}

/// `CNV-373`: of two lists the nearer one takes the thing.
#[test]
fn cnv373_the_nearest_list_takes_a_note() {
    for (x, near, far) in [(480.0, "l", "m"), (580.0, "m", "l")] {
        let list = |name: &str, left: f32| {
            let area = [left, 40.0, 400.0, 400.0];
            object(name, Object::Records(two()), area)
        };
        let mut own = note("n1", "First", [x, 160.0]);
        own.area = [x, 160.0, 60.0, 60.0];
        let mut rt = open(drawing([list("l", 40.0), list("m", 680.0), own]));
        let at = at(&rt, "n1");
        press_at(&mut rt, at);
        press_with(&mut rt, Key::Enter, ALT);
        assert!(entry(&rt, near, "First").is_some(), "{near} is nearer");
        assert!(entry(&rt, far, "First").is_none());
    }
}
