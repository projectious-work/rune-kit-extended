//! Limits, rules, steps and estimates of lists as values, and boards of templates, `CNV-374` to `CNV-388`.

use rune_kit_extended::model::canvas::{
    Canvas, Card, CardTask, Element, FieldKind, Form, Layout, Note, Object, RecordChoice,
    RecordField, RecordValue, Records, Tag, Template, TemplateWords, read_excalidraw,
    write_excalidraw,
};
use rune_kit_extended::model::time::Date;
use rune_kit_extended::rune_kit::KitTheme;
use rune_kit_extended::view::canvas::CanvasState;
use serde_json::Value;

use crate::lists::{choice, fill, list, on, step};
use crate::rig::{Setup, holds, id, note, object, open_with, spots};

fn todo(list: &Records) -> RecordChoice {
    let field = list.field(&id("state")).unwrap();
    field.choice(&id("todo")).unwrap().clone()
}

/// `CNV-374`: a column counts its entries, also hidden ones, and the sum of the estimates.
#[test]
fn cnv374_a_column_knows_its_load() {
    let mut list = list();
    let own = fill(
        &mut list,
        &[("A", "todo"), ("B", "todo"), ("C", "todo"), ("D", "done")],
    );
    for (own, size) in own.iter().zip([1.0, 2.5, 8.0, 100.0]) {
        list.set(own, &id("size"), Some(RecordValue::Number(size)))
            .unwrap();
    }
    list.estimate = Some(id("size"));
    list.set_choice(&id("state"), todo(&list).limited(2))
        .unwrap();
    list.filters = vec![rune_kit_extended::model::canvas::RecordFilter {
        field: id("name"),
        test: rune_kit_extended::model::canvas::FilterTest::Contains("A".into()),
    }];
    let field = list.field(&id("state")).unwrap();
    let groups = list.groups_by(field);
    let group = |name: &str| {
        groups
            .iter()
            .find(|g| g.value == Some(choice(name)))
            .unwrap()
    };
    let load = list.load(field, group("todo"));
    // 1 + 2.5 + 8 = 11.5, of three entries where two are allowed.
    assert_eq!(
        (load.count, load.limit, load.estimate),
        (3, Some(2), Some(11.5))
    );
    assert!(load.is_over());
    let load = list.load(field, group("done"));
    assert_eq!((load.count, load.limit), (1, None));
    assert!(!load.is_over());
    // A full column still takes entries.
    assert!(
        list.set(&own[3], &id("state"), Some(choice("todo")))
            .is_ok()
    );
    let field = list.field(&id("state")).unwrap();
    assert_eq!(list.load(field, group("todo")).count, 4);
    list.set_choice(&id("state"), todo(&list).limited(4))
        .unwrap();
    let field = list.field(&id("state")).unwrap();
    assert!(
        !list.load(field, group("todo")).is_over(),
        "as many as the limit"
    );
}

/// `CNV-375`: a limit from 1 to 5,000 and a rule of at most 2,000 bytes.
#[test]
fn cnv375_limits_and_rules_have_a_range() {
    let mut list = list();
    let own = todo(&list);
    for limit in [1, 5_000] {
        list.set_choice(&id("state"), own.clone().limited(limit))
            .unwrap();
        assert_eq!(todo(&list).limit, Some(limit));
    }
    for limit in [0, 5_001] {
        let mut wrong = own.clone();
        wrong.limit = Some(limit);
        assert!(list.set_choice(&id("state"), wrong).is_err(), "{limit}");
        assert_eq!(todo(&list).limit, Some(5_000));
    }
    list.set_choice(&id("state"), own.clone().ruled("r".repeat(2_000)))
        .unwrap();
    assert_eq!(todo(&list).rule.len(), 2_000);
    let mut wrong = own;
    wrong.rule = "r".repeat(2_001);
    assert!(list.set_choice(&id("state"), wrong).is_err());
    assert_eq!(todo(&list).rule.len(), 2_000);
}

/// A list with a field for everything that a card can bring along.
fn wide(title: &str) -> Records {
    let labels = vec![RecordChoice::new(
        format!("{title}-red"),
        "urgent",
        rune_kit_extended::model::canvas::Hue::Red,
    )];
    Records::new(
        title,
        vec![
            RecordField::new(format!("{title}-name"), "Name", FieldKind::Text),
            RecordField::new(format!("{title}-who"), "Who", FieldKind::Person),
            RecordField::new(format!("{title}-day"), "Day", FieldKind::Date),
            RecordField::new(format!("{title}-steps"), "Steps", FieldKind::Tasks),
            RecordField::new(format!("{title}-label"), "Label", FieldKind::Choice(labels)),
        ],
    )
    .unwrap()
}

fn card() -> Card {
    Card {
        due: Date::new(2026, 3, 1),
        person: Some("Ben Okafor".into()),
        progress: None,
        tags: vec![Tag::named("urgent")],
        tasks: vec![step("Measure", true), step("Cut", false)],
        text: String::new(),
        title: "Build a shelf".into(),
    }
}

/// `CNV-379`: between lists everything goes to the field that can hold it, choices by their names.
#[test]
fn cnv379_what_a_card_knows_goes_to_the_fields() {
    let mut first = wide("one");
    let own = first.take_card(&card()).unwrap();
    let mut second = wide("two");
    let record = first.record(&own).unwrap().clone();
    let moved = second.take_record(&first, &record).unwrap();
    for (list, own, title) in [(&first, &own, "one"), (&second, &moved, "two")] {
        let record = list.record(own).unwrap();
        let value = |field: &str| record.values.get(&id(&format!("{title}-{field}"))).cloned();
        assert_eq!(list.name_of(record), "Build a shelf");
        assert_eq!(value("who"), Some(RecordValue::Person("Ben Okafor".into())));
        assert_eq!(value("label"), Some(choice(&format!("{title}-red"))));
        let steps = vec![step("Measure", true), step("Cut", false)];
        assert_eq!(value("steps"), Some(RecordValue::Tasks(steps)));
        // 1970-01-01 is day 0, and 2026-03-01 is day 20,513: 56 years with 14 leap days are 20,454
        // days, and January and February of 2026 have 59.
        assert_eq!(value("day"), Some(RecordValue::Date(20_513)));
    }
    let back = second.card_of(second.record(&moved).unwrap());
    assert_eq!(
        (back.title, back.person),
        ("Build a shelf".to_owned(), card().person)
    );
    assert_eq!((back.due, back.tasks), (card().due, card().tasks));
    assert!(
        back.tags.iter().any(|t| t.name == "urgent"),
        "{:?}",
        back.tags
    );
}

/// `CNV-379`: what has no field stays in the text, but for the author of a note.
#[test]
fn cnv379_what_has_no_field_stays_in_the_text() {
    let plain = || {
        let fields = vec![RecordField::new("text", "Text", FieldKind::Text)];
        Records::new("Plain", fields).unwrap()
    };
    let words = |list: &Records| {
        let all = list.records()[0].values.values();
        all.map(|v| format!("{v:?}")).collect::<String>()
    };
    let mut list = plain();
    list.take_card(&card()).unwrap();
    let text = words(&list);
    for part in ["Build a shelf", "Ben Okafor", "urgent", "Measure", "Cut"] {
        assert!(text.contains(part), "{part} in {text}");
    }
    let mut list = plain();
    let mut note = Note::new("Buy paint");
    note.author = Some("Cleo Marsh".into());
    note.tags = vec![Tag::named("urgent")];
    list.take_note(&note).unwrap();
    let text = words(&list);
    assert!(
        text.contains("Buy paint") && text.contains("urgent"),
        "{text}"
    );
    assert!(!text.contains("Cleo"), "{text}");
}

fn records_in(canvas: &Canvas) -> Vec<(&Element, &Records)> {
    let all = canvas.elements().filter_map(|e| match &e.form {
        Form::Object(object) => match &**object {
            Object::Records(records) => Some((e, records)),
            _ => None,
        },
        _ => None,
    });
    all.collect()
}

/// A list with a limit, a rule, an estimate and steps, whose numbers and words stand nowhere else.
fn special() -> Canvas {
    let mut list = list();
    let own = fill(&mut list, &[("Alpha", "todo")]);
    let steps = list.add_field("Steps", FieldKind::Tasks).unwrap();
    let tasks: Vec<CardTask> = vec![step("Measure", true), step("Cut", false)];
    list.set(&own[0], &steps, Some(RecordValue::Tasks(tasks)))
        .unwrap();
    list.set_choice(
        &id("state"),
        todo(&list).limited(4_321).ruled("Only when ready"),
    )
    .unwrap();
    list.estimate = Some(id("size"));
    on(list, Layout::Columns, [0.0, 0.0, 800.0, 500.0])
}

/// `CNV-387`: a file keeps limits, rules, the estimate and steps.
#[test]
fn cnv387_a_file_keeps_what_a_board_knows() {
    let canvas = special();
    let opened = read_excalidraw(&write_excalidraw(&canvas)).unwrap();
    assert!(opened.losses.is_empty(), "{:?}", opened.losses);
    assert_eq!(records_in(&opened.canvas)[0].1, records_in(&canvas)[0].1);
}

/// Changes every value of a text in JSON, or takes it away; also in texts that are JSON themselves.
fn change(value: &mut Value, f: &dyn Fn(&Value) -> Option<Option<Value>>) {
    match value {
        Value::Array(all) => all.iter_mut().for_each(|v| change(v, f)),
        Value::Object(all) => {
            let keys: Vec<String> = all.keys().cloned().collect();
            for key in keys {
                match f(&all[&key]) {
                    Some(Some(new)) => {
                        all.insert(key, new);
                    }
                    Some(None) => {
                        all.remove(&key);
                    }
                    None => change(all.get_mut(&key).unwrap(), f),
                }
            }
        }
        _ => {}
    }
}

/// `CNV-387`: a list with a limit outside of its range is refused, and a file without these values opens.
#[test]
fn cnv387_a_limit_outside_of_its_range_is_refused() {
    let text = write_excalidraw(&special());
    let limit = Value::from(4_321);
    for wrong in [Value::from(0), Value::from(5_001)] {
        let mut file: Value = serde_json::from_str(&text).unwrap();
        change(&mut file, &|v| (*v == limit).then(|| Some(wrong.clone())));
        let file = file.to_string();
        assert!(
            file != text && !file.contains("4321"),
            "the file holds the limit as a number"
        );
        if let Ok(opened) = read_excalidraw(&file) {
            assert!(records_in(&opened.canvas).is_empty(), "{wrong}");
            assert!(!opened.losses.is_empty());
        }
    }
    // As a file from before, which knew neither limits nor rules.
    let mut file: Value = serde_json::from_str(&text).unwrap();
    let rule = Value::from("Only when ready");
    change(&mut file, &|v| (*v == limit || *v == rule).then_some(None));
    let opened = read_excalidraw(&file.to_string()).unwrap();
    let (_, list) = records_in(&opened.canvas)[0];
    assert_eq!(list.records().len(), 1);
    assert_eq!((todo(list).limit, todo(list).rule.as_str()), (None, ""));
}

/// The templates that hold lists as boards.
fn with_boards(words: &TemplateWords) -> Vec<(Template, Canvas)> {
    let all = Template::ALL.iter().map(|t| (*t, t.canvas(words).unwrap()));
    let boards = |canvas: &Canvas| {
        let all = records_in(canvas);
        all.iter().any(|(_, r)| matches!(r.layout, Layout::Columns))
    };
    all.filter(|(_, canvas)| boards(canvas)).collect()
}

/// `CNV-386`: each card of a board shows without scrolling, in English and in German.
#[test]
fn cnv386_a_board_shows_all_of_its_cards() {
    for words in [TemplateWords::default(), TemplateWords::german()] {
        let all = with_boards(&words);
        assert!(all.iter().any(|(t, _)| *t == Template::Kanban));
        for (template, canvas) in all {
            let setup = Setup {
                size: (3_600.0, 2_400.0),
                ..Setup::default()
            };
            let boards: Vec<_> = records_in(&canvas)
                .into_iter()
                .filter(|(_, r)| matches!(r.layout, Layout::Columns))
                .map(|(e, r)| (e.area, r.clone()))
                .collect();
            let rt = open_with(CanvasState::new(canvas), setup);
            for (area, list) in boards {
                let (left, top) = crate::rig::place(&rt, [area[0], area[1]]);
                let scale = rt.state.state.scale();
                let outer = [left, top, area[2] * scale, area[3] * scale];
                for record in list.records() {
                    let name = list.name_of(record);
                    let there = spots(&rt, name);
                    let inside = there.iter().any(|r| holds(outer, *r));
                    assert!(inside, "{template:?}: {name} at {there:?} in {outer:?}");
                }
            }
        }
    }
}

/// `CNV-386`: the lanes share the room of their board: with few cards in one and many in another, all show.
#[test]
fn cnv386_lanes_share_the_room() {
    let mut list = list();
    let lanes = FieldKind::Choice(vec![
        RecordChoice::new("fast", "Fast", rune_kit_extended::model::canvas::Hue::Red),
        RecordChoice::new("calm", "Calm", rune_kit_extended::model::canvas::Hue::Blue),
    ]);
    let lane = list.add_field("Lane", lanes).unwrap();
    let all = [
        ("Single", "todo"),
        ("Many1", "todo"),
        ("Many2", "todo"),
        ("Many3", "todo"),
    ];
    let own = fill(&mut list, &all);
    for (own, name) in own.iter().zip(["fast", "calm", "calm", "calm"]) {
        list.set(own, &lane, Some(choice(name))).unwrap();
    }
    list.sections = Some(lane);
    let area = [20.0, 20.0, 1_000.0, 850.0];
    let canvas = on(list, Layout::Columns, area);
    let rt = open_with(CanvasState::new(canvas), Setup::default());
    let (left, top) = crate::rig::place(&rt, [area[0], area[1]]);
    let scale = rt.state.state.scale();
    let outer = [left, top, area[2] * scale, area[3] * scale];
    for (name, _) in all {
        assert!(spots(&rt, name).iter().any(|r| holds(outer, *r)), "{name}");
    }
}

/// `CNV-388`: boards show in both themes, light and dark, 360 points wide.
#[test]
fn cnv388_boards_show_in_both_themes() {
    let themes = [
        KitTheme::neutral(),
        #[cfg(feature = "theme-projectious")]
        rune_kit_extended::view::theme_projectious::kit_theme(
            rune_kit_extended::view::theme_projectious::AppearanceChoice::System,
        ),
    ];
    for theme in themes {
        for dark in [false, true] {
            let mut list = list();
            fill(&mut list, &[("Alpha", "todo")]);
            let canvas = on(list, Layout::Columns, [0.0, 0.0, 340.0, 500.0]);
            let size = (360.0, 720.0);
            let setup = Setup {
                size,
                dark,
                theme: theme.clone(),
                ..Setup::default()
            };
            let mut rt = open_with(CanvasState::new(canvas), setup);
            let name = spots(&rt, "Alpha")[0];
            assert!(holds([0.0, 0.0, 360.0, 720.0], name));
            let contrast = crate::rig::Picture::of(&mut rt, size).contrast(name);
            assert!(contrast >= 4.5, "the letters have a contrast of {contrast}");
        }
    }
}

/// `CNV-371`: what lands on a list comes from notes and cards only; the helper keeps both kinds ready.
pub fn beside(list: Records) -> Canvas {
    let mut canvas = on(list, Layout::Columns, [40.0, 40.0, 720.0, 600.0]);
    canvas.add(note("n2", "Second", [860.0, 420.0])).unwrap();
    canvas.add(note("n1", "First", [860.0, 100.0])).unwrap();
    let own = object("c", Object::Card(card()), [860.0, 660.0, 240.0, 200.0]);
    canvas.add(own).unwrap();
    canvas
}
