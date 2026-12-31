//! What a list of records does.

use super::day::read_day;
use super::*;
use crate::model::canvas::CanvasColor;
use crate::model::canvas::{Card, CardTask, Hue, Note, Progress, Tag};
use crate::model::time::Date;

fn id(text: &str) -> Id {
    Id::new(text)
}

fn choice(text: &str) -> Option<RecordValue> {
    Some(RecordValue::Choice(id(text)))
}

/// Tasks a, b and c in two states, with days for a and b.
fn list() -> Records {
    let states = vec![
        RecordChoice::new("open", "Open", Hue::Gray),
        RecordChoice::new("done", "Done", Hue::Green),
    ];
    let fields = vec![
        RecordField::new("name", "Name", FieldKind::Text),
        RecordField::new("state", "State", FieldKind::Choice(states)),
        RecordField::new("who", "Who", FieldKind::Person),
        RecordField::new("start", "Start", FieldKind::Date),
        RecordField::new("end", "End", FieldKind::Date),
        RecordField::new("cost", "Cost", FieldKind::Number),
        RecordField::new("paid", "Paid", FieldKind::Check),
    ];
    let mut list = Records::new("Tasks", fields).unwrap();
    for (name, state, who, days, cost) in [
        ("b", "open", "Ada", Some([10, 12]), 5.0),
        ("a", "done", "Bo", Some([3, 3]), 20.0),
        ("c", "open", "", None, -1.0),
    ] {
        let record = list.add(name, None).unwrap();
        list.set(&record, &id("state"), choice(state)).unwrap();
        let who = Some(RecordValue::Person(who.into()));
        list.set(&record, &id("who"), who).unwrap();
        list.set(&record, &id("cost"), Some(RecordValue::Number(cost)))
            .unwrap();
        if let Some(days) = days {
            list.set_days(&record, days).unwrap();
        }
    }
    list
}

fn names(list: &Records) -> String {
    list.shown().map(|record| list.name_of(record)).collect()
}

fn sort(field: &str, falling: bool) -> RecordSort {
    RecordSort {
        field: id(field),
        falling,
    }
}

fn filter(field: &str, test: FilterTest) -> RecordFilter {
    RecordFilter {
        field: id(field),
        test,
    }
}

#[test]
fn cnv240_a_new_list_finds_its_columns_and_its_days() {
    let list = list();
    assert_eq!(list.columns, Some(id("state")));
    assert_eq!(list.span, [Some(id("start")), Some(id("end"))]);
    assert_eq!(Records::new("", Vec::new()), Err(ModelError::InvalidDomain));
    let number = vec![RecordField::new("n", "N", FieldKind::Number)];
    assert_eq!(Records::new("", number), Err(ModelError::InvalidDomain));
    let twice = ["x", "x"].map(|x| RecordField::new(x, x, FieldKind::Text));
    let twice = Records::new("", twice.into());
    assert!(matches!(twice, Err(ModelError::DuplicateId { .. })));
}

#[test]
fn cnv241_a_field_takes_only_what_it_can_hold() {
    let mut list = list();
    let first = list.records()[0].id.clone();
    let before = list.clone();
    for (field, value) in [
        ("cost", RecordValue::Text("x".into())),
        ("cost", RecordValue::Number(f64::NAN)),
        ("state", RecordValue::Choice(id("nowhere"))),
        ("start", RecordValue::Date(i64::MAX)),
        ("none", RecordValue::Check(true)),
        ("name", RecordValue::Text("x".repeat(30_000))),
    ] {
        assert!(list.set(&first, &id(field), Some(value)).is_err());
        assert_eq!(list, before);
    }
    // What says nothing leaves nothing behind.
    let empty = Some(RecordValue::Text("  ".into()));
    list.set(&first, &id("name"), empty).unwrap();
    assert!(!list.records()[0].values.contains_key(&id("name")));
}

#[test]
fn cnv242_records_stand_in_the_order_of_the_sorts_with_empty_ones_last() {
    let mut list = list();
    assert_eq!(names(&list), "bac");
    for (rules, expected) in [
        (vec![sort("name", false)], "abc"),
        (vec![sort("cost", true)], "abc"),
        (vec![sort("start", false)], "abc"),
        (vec![sort("start", true)], "bac"),
        (vec![sort("state", false), sort("name", true)], "cba"),
        (vec![sort("gone", true)], "bac"),
    ] {
        list.sorts = rules;
        assert_eq!(names(&list), expected);
    }
}

#[test]
fn cnv243_filters_hide_what_does_not_meet_all_of_them() {
    let mut list = list();
    let number = |n| Some(RecordValue::Number(n));
    for (test, expected) in [
        (filter("name", FilterTest::Contains("A".into())), "a"),
        (filter("state", FilterTest::Contains("ope".into())), "bc"),
        (
            filter("state", FilterTest::OneOf(vec![choice("done")])),
            "a",
        ),
        (filter("who", FilterTest::OneOf(vec![None])), "c"),
        (filter("state", FilterTest::OneOf(Vec::new())), "bac"),
        (
            filter("cost", FilterTest::Between([number(0.0), None])),
            "ba",
        ),
        (
            filter("cost", FilterTest::Between([None, number(5.0)])),
            "bc",
        ),
        (
            filter(
                "paid",
                FilterTest::OneOf(vec![Some(RecordValue::Check(false))]),
            ),
            "bac",
        ),
    ] {
        list.filters = vec![test];
        assert_eq!(names(&list), expected, "{:?}", list.filters);
    }
    let open = filter("state", FilterTest::OneOf(vec![choice("open")]));
    let cheap = filter("cost", FilterTest::Between([None, number(0.0)]));
    list.filters = vec![open, cheap];
    assert_eq!(names(&list), "c");
}

#[test]
fn cnv244_groups_are_those_of_the_choices_the_people_or_the_check() {
    let list = list();
    let of = |field: &str| {
        let field = list.field(&id(field)).unwrap();
        let groups = list.groups_by(field);
        let sizes = groups.iter().map(|group| {
            let members = list.shown().filter(|r| list.belongs(r, field, group));
            (group.name.clone(), members.count())
        });
        sizes.collect::<Vec<_>>()
    };
    let pair = |name: &str, count| (name.to_owned(), count);
    assert_eq!(of("state"), [pair("Open", 2), pair("Done", 1)]);
    assert_eq!(of("who"), [pair("Ada", 1), pair("Bo", 1), pair("", 1)]);
    assert_eq!(of("paid"), [pair("", 3), pair("", 0)]);
}

#[test]
fn cnv245_a_move_sets_the_column_and_the_place() {
    let mut list = list();
    let ids: Vec<Id> = list.records().iter().map(|r| r.id.clone()).collect();
    let done = (id("state"), choice("done"));
    list.move_to(&ids[2], std::slice::from_ref(&done), Some(&ids[1]))
        .unwrap();
    assert_eq!(names(&list), "bca");
    assert_eq!(
        list.record(&ids[2]).unwrap().values.get(&id("state")),
        choice("done").as_ref()
    );
    list.move_to(&ids[0], &[], None).unwrap();
    assert_eq!(names(&list), "cab");
    list.move_to(&ids[0], &[], Some(&ids[0])).unwrap();
    assert_eq!(names(&list), "cab");
    let before = list.clone();
    let wrong = (id("state"), choice("nowhere"));
    assert!(list.move_to(&ids[0], &[done, wrong], None).is_err());
    assert_eq!(list, before);
}

#[test]
fn cnv246_a_field_that_changes_its_kind_keeps_what_it_can_read() {
    let mut list = list();
    list.set_kind(&id("cost"), FieldKind::Text).unwrap();
    let cost = |list: &Records| list.records()[0].values.get(&id("cost")).cloned();
    assert_eq!(cost(&list), Some(RecordValue::Text("5".into())));
    list.set_kind(&id("cost"), FieldKind::Choice(Vec::new()))
        .unwrap();
    let field = list.field(&id("cost")).unwrap();
    let offered: Vec<&str> = field.choices().iter().map(|c| c.name.as_str()).collect();
    assert_eq!(offered, ["5", "20", "-1"]);
    list.set_kind(&id("cost"), FieldKind::Date).unwrap();
    assert_eq!(cost(&list), None);
    assert!(list.set_kind(&id("name"), FieldKind::Number).is_err());
}

#[test]
fn cnv247_a_field_or_a_choice_goes_with_all_that_used_it() {
    let mut list = list();
    list.sections = Some(id("state"));
    list.sorts = vec![sort("state", false), sort("name", false)];
    list.filters = vec![filter("state", FilterTest::OneOf(vec![choice("done")]))];
    assert!(list.remove_choice(&id("state"), &id("done")));
    assert_eq!(names(&list), "bca");
    list.check().unwrap();
    assert!(list.remove_field(&id("state")) && list.remove_field(&id("start")));
    assert_eq!((&list.columns, &list.sections), (&None, &None));
    assert_eq!(list.span, [None, Some(id("end"))]);
    assert_eq!((list.sorts.len(), list.filters.len()), (1, 0));
    assert!(!list.remove_field(&id("name")));
    list.check().unwrap();
}

#[test]
fn cnv248_the_time_line_covers_all_bars_with_room_around_them() {
    let mut list = list();
    for scale in TimeScale::ALL {
        list.scale = scale;
        let [from, to] = list.time_range().unwrap();
        assert!(from <= 3 && to > 12, "{scale:?}: {from} to {to}");
        if scale == TimeScale::Months {
            assert_eq!(date_of(from).unwrap().2, 1);
        } else {
            assert_eq!([weekday_of(from), weekday_of(to)], [0, 0]);
        }
    }
    let ids: Vec<Id> = list.records().iter().map(|r| r.id.clone()).collect();
    // An end before the start is the start.
    list.set_days(&ids[0], [20, 4]).unwrap();
    assert_eq!(list.days_of(&list.records()[0]), Some([20, 20]));
    assert!(list.set_days(&ids[0], [0, i64::MAX]).is_err());
    list.span = [None, Some(id("end"))];
    assert_eq!(list.days_of(&list.records()[0]), Some([20, 20]));
    list.span = [None, None];
    assert_eq!(list.time_range(), None);
    assert!(list.set_days(&ids[0], [0, 1]).is_err());
}

#[test]
fn cnv249_a_note_and_a_card_become_records() {
    let mut list = list();
    let tag = Tag {
        name: "done".into(),
        ..Tag::default()
    };
    let note = Note {
        text: "Call the bank\nabout the loan".into(),
        tags: vec![tag.clone()],
        author: Some("Ada".into()),
        ..Note::default()
    };
    let taken = list.take_note(&note).unwrap();
    let record = list.record(&taken).unwrap();
    assert_eq!(list.name_of(record), "Call the bank\nabout the loan");
    assert_eq!(record.values.get(&id("state")), choice("done").as_ref());
    let ada = RecordValue::Person("Ada".into());
    assert_eq!(record.values.get(&id("who")), Some(&ada));
    let more = list.add_field("More", FieldKind::Text).unwrap();
    let card = Card {
        title: "Sign".into(),
        text: "Twice".into(),
        ..Card::default()
    };
    let taken = list.take_card(&card).unwrap();
    let record = list.record(&taken).unwrap();
    assert_eq!(list.name_of(record), "Sign");
    let twice = RecordValue::Text("Twice".into());
    assert_eq!(record.values.get(&more), Some(&twice));
}

#[test]
fn cnv250_lists_end_at_their_limits() {
    let mut list = list();
    list.records = (0..RECORDS)
        .map(|n| Record {
            id: Id::new(n.to_string()),
            values: BTreeMap::new(),
        })
        .collect();
    list.check().unwrap();
    assert!(list.add("one more", None).is_err());
    assert_eq!(list.records().len(), RECORDS);
    list.sorts = vec![sort("name", false); RULES + 1];
    assert!(list.check().is_err());
}

#[test]
fn cnv251_people_write_days_and_numbers_in_their_way() {
    let day = day_of(2026, 3, 2);
    for text in ["2026-03-02", "2.3.2026", " 02.03.26 ", "3/2/2026"] {
        assert_eq!(read_day(text), day, "{text}");
    }
    for text in [
        "",
        "2026",
        "31.2.2026",
        "1-2",
        "0.0.0",
        "1.2.3.4",
        "2026-13-01",
    ] {
        assert_eq!(read_day(text), None, "{text}");
    }
    let field = RecordField::new("n", "N", FieldKind::Number);
    let read = |text, decimal| match field.read(text, decimal) {
        Ok(Some(RecordValue::Number(number))) => Some(number),
        _ => None,
    };
    assert_eq!(read("1,234.5", '.'), Some(1234.5));
    assert_eq!(read("1.234,5", ','), Some(1234.5));
    assert_eq!(read("-3", ','), Some(-3.0));
    for text in ["inf", "NaN", "1e999", "two"] {
        assert_eq!(read(text, '.'), None, "{text}");
    }
    assert_eq!(field.write(&RecordValue::Number(1234.5), ','), "1234,5");
}

#[test]
fn cnv252_days_count_as_the_calendar_does() {
    assert_eq!(day_of(1970, 1, 1), Some(0));
    assert_eq!(day_of(2000, 2, 29), Some(11_016));
    assert_eq!(day_of(1900, 2, 29), None);
    assert_eq!(
        [day_of(1, 1, 1), day_of(9999, 12, 31)],
        [Some(day::DAYS[0]), Some(day::DAYS[1])]
    );
    assert_eq!(weekday_of(0), 3);
    let may = day_of(2026, 5, 31).unwrap();
    assert_eq!(date_of(month_from(may, 1)), Some((2026, 6, 1)));
    assert_eq!(date_of(month_from(may, -5)), Some((2025, 12, 1)));
}

#[test]
fn cnv252_each_day_has_one_date() {
    let mut last = (0, 0, 0);
    // Each day of the first centuries, of ours and of the last one.
    let part = |from: i64| from..from + 60_000;
    for from in [day::DAYS[0], 0, day::DAYS[1] - 59_999] {
        for day in part(from) {
            let date = date_of(day).unwrap();
            assert!(date > last, "{date:?} after {last:?}");
            assert_eq!(day_of(date.0, date.1, date.2), Some(day));
            last = date;
        }
    }
    assert_eq!(date_of(day::DAYS[1] + 1), None);
}

#[test]
fn cnv245_moves_keep_every_record() {
    let mut list = list();
    let ids: Vec<Id> = list.records().iter().map(|r| r.id.clone()).collect();
    for step in 0..60_usize {
        let before = ids.get(step * 7 % 4);
        list.move_to(&ids[step * 5 % 3], &[], before).unwrap();
        let there = |id: &&Id| list.record(id).is_some();
        assert_eq!(ids.iter().filter(there).count(), 3);
        assert_eq!(list.records().len(), 3);
    }
}

/// The list with a limit and a rule for its first state, an estimate and steps.
fn agile() -> Records {
    let mut list = list();
    let states = vec![
        RecordChoice::new("open", "Open", Hue::Gray)
            .limited(1)
            .ruled("Clear and small"),
        RecordChoice::new("done", "Done", Hue::Green),
    ];
    list.set_kind(&id("state"), FieldKind::Choice(states))
        .unwrap();
    list.fields
        .push(RecordField::new("steps", "Steps", FieldKind::Tasks));
    list.estimate = Some(id("cost"));
    list
}

fn load(list: &Records, at: usize) -> RecordLoad {
    let field = list.column_field().unwrap();
    list.load(field, &list.groups_by(field)[at])
}

fn steps() -> Vec<CardTask> {
    [("Ask", true), ("Build", false)]
        .map(|(text, done)| CardTask {
            text: text.into(),
            done,
        })
        .to_vec()
}

#[test]
fn cnv374_a_column_knows_its_cards_its_limit_and_its_sum() {
    let mut list = agile();
    let open = load(&list, 0);
    assert_eq!(
        (open.count, open.limit, open.estimate),
        (2, Some(1), Some(4.0))
    );
    assert!(open.is_over());
    // What a filter hides is work all the same.
    list.filters = vec![filter("name", FilterTest::Contains("b".into()))];
    assert_eq!(load(&list, 0).count, 2);
    let done = load(&list, 1);
    assert_eq!((done.count, done.limit), (1, None));
    assert!(!done.is_over());
    // An empty column has nothing, not less than nothing.
    let record = list.records()[1].id.clone();
    list.set(&record, &id("state"), choice("open")).unwrap();
    let sum = load(&list, 1).estimate.unwrap();
    assert!(sum == 0.0 && sum.is_sign_positive());
    // Without the field there is no sum.
    list.remove_field(&id("cost"));
    assert_eq!(
        (list.estimate.clone(), load(&list, 0).estimate),
        (None, None)
    );
}

#[test]
fn cnv375_limits_and_rules_have_limits_themselves() {
    let field = |choice| RecordField::new("state", "State", FieldKind::Choice(vec![choice]));
    let own = || RecordChoice::new("open", "Open", Hue::Gray);
    let name = || RecordField::new("name", "Name", FieldKind::Text);
    let list = |choice| Records::new("List", vec![name(), field(choice)]);
    assert!(list(own().limited(5_000).ruled("x".repeat(2_000))).is_ok());
    for broken in [
        own().limited(0),
        own().limited(5_001),
        own().ruled("x".repeat(2_001)),
    ] {
        assert!(list(broken).is_err());
    }
}

#[test]
fn cnv378_steps_are_written_and_read_as_lines() {
    let field = RecordField::new("steps", "Steps", FieldKind::Tasks);
    let value = RecordValue::Tasks(steps());
    let text = field.write(&value, '.');
    assert_eq!(text, "[x] Ask\n[ ] Build");
    assert_eq!(field.read(&text, '.').unwrap(), Some(value));
    // Lines without a mark are open steps, and too many are refused.
    let read = field.read("Ask\n\n Build ", '.').unwrap();
    let Some(RecordValue::Tasks(read)) = read else {
        panic!("no steps");
    };
    assert!(read.len() == 2 && read.iter().all(|step| !step.done));
    let mut list = agile();
    let record = list.records()[0].id.clone();
    let many = vec![steps()[0].clone(); 5_000];
    let refused = list.set(&record, &id("steps"), Some(RecordValue::Tasks(many)));
    assert!(refused.is_err());
}

#[test]
fn cnv379_a_card_goes_in_and_comes_out_again() {
    let mut list = agile();
    let card = Card {
        title: "Sign in".into(),
        tags: vec![Tag::named("PAID"), Tag::named("8")],
        person: Some("Ada".into()),
        due: crate::model::time::Date::new(2026, 3, 20),
        progress: Some(Progress::Done),
        tasks: steps(),
        ..Card::default()
    };
    let record = list.take_card(&card).unwrap();
    let values = &list.record(&record).unwrap().values;
    assert_eq!(values.get(&id("state")), choice("done").as_ref());
    assert_eq!(values[&id("cost")], RecordValue::Number(8.0));
    assert_eq!(values[&id("paid")], RecordValue::Check(true));
    assert_eq!(values[&id("steps")], RecordValue::Tasks(steps()));
    let out = list.card_of(list.record(&record).unwrap());
    let tags: Vec<&str> = out.tags.iter().map(|tag| tag.name.as_str()).collect();
    assert_eq!(tags, ["8", "Paid"]);
    assert_eq!(
        (out.title, out.person, out.due, out.progress, out.tasks),
        (card.title, card.person, card.due, card.progress, card.tasks)
    );
}

#[test]
fn cnv379_a_record_finds_the_fields_of_another_list_by_their_names() {
    let from = agile();
    // The same names with other identities, and another order.
    let states = vec![RecordChoice::new("x", "done", Hue::Red)];
    let fields = vec![
        RecordField::new("n", "Title", FieldKind::Text),
        RecordField::new("points", "Points", FieldKind::Number),
        RecordField::new("s", "STATE", FieldKind::Choice(states)),
        RecordField::new("text", "Text", FieldKind::Text),
    ];
    let mut to = Records::new("Other", fields).unwrap();
    to.estimate = Some(id("points"));
    let mut own = from.records()[1].clone();
    own.values.insert(id("steps"), RecordValue::Tasks(steps()));
    let taken = to.take_record(&from, &own).unwrap();
    let values = &to.record(&taken).unwrap().values;
    assert_eq!(values[&id("s")], RecordValue::Choice(id("x")));
    assert_eq!(values[&id("points")], RecordValue::Number(20.0));
    let RecordValue::Text(text) = &values[&id("text")] else {
        panic!("no text");
    };
    assert!(text.contains("[x] Ask"), "{text}");
}

#[test]
fn cnv379_what_has_no_field_stays_in_the_text() {
    let fields = vec![RecordField::new("task", "Task", FieldKind::Text)];
    let mut list = Records::new("Bare", fields).unwrap();
    let card = Card {
        title: "Sign".into(),
        person: Some("Ada".into()),
        due: Date::parse("2026-07-02"),
        tags: vec![Tag::new("Paid", CanvasColor::Named(Hue::Gray))],
        ..Card::default()
    };
    let record = list.take_card(&card).unwrap();
    let name = list.name_of(list.record(&record).unwrap());
    assert_eq!(name, "Sign\nAda\n2026-07-02\nPaid");
}
