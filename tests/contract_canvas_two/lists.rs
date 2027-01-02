//! Lists as table, board and timeline, `CNV-240` to `CNV-252`: the model.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::canvas::{
    Canvas, Card, CardTask, FieldKind, FilterTest, Hue, Layout, Note, Object, RecordChoice,
    RecordField, RecordFilter, RecordGroup, RecordSort, RecordValue, Records, Tag, TimeScale,
    date_of, day_of, weekday_of,
};

use crate::rig::{id, named, object};

/// 2026-03-02.
pub const START: i64 = 20_514;

pub fn choices() -> FieldKind {
    FieldKind::Choice(vec![
        RecordChoice::new("todo", "To do", Hue::Gray),
        RecordChoice::new("doing", "Doing", Hue::Blue),
        RecordChoice::new("done", "Done", Hue::Green),
    ])
}

/// A list with a name, a state, a number, two dates, a person and a check.
pub fn list() -> Records {
    Records::new(
        "Tasks",
        vec![
            RecordField::new("name", "Name", FieldKind::Text),
            RecordField::new("state", "State", choices()),
            RecordField::new("size", "Size", FieldKind::Number),
            RecordField::new("from", "From", FieldKind::Date),
            RecordField::new("to", "To", FieldKind::Date),
            RecordField::new("who", "Who", FieldKind::Person),
            RecordField::new("ok", "Ok", FieldKind::Check),
        ],
    )
    .unwrap()
}

pub fn choice(name: &str) -> RecordValue {
    RecordValue::Choice(id(name))
}

/// Adds records with these names and states at the end.
pub fn fill(list: &mut Records, all: &[(&str, &str)]) -> Vec<Id> {
    all.iter()
        .map(|(name, state)| {
            let last = list.records().last().map(|r| r.id.clone());
            let own = list.add(name, last.as_ref()).unwrap();
            if !state.is_empty() {
                list.set(&own, &id("state"), Some(choice(state))).unwrap();
            }
            own
        })
        .collect()
}

pub fn names(list: &Records) -> Vec<&str> {
    list.shown().map(|r| list.name_of(r)).collect()
}

fn every_name(list: &Records) -> Vec<&str> {
    list.records().iter().map(|r| list.name_of(r)).collect()
}

fn value<'a>(list: &'a Records, record: &Id, field: &str) -> Option<&'a RecordValue> {
    list.record(record).unwrap().values.get(&id(field))
}

/// `CNV-240`: without a choice, the columns come from the first field with choices and the days from the
/// first two with dates.
#[test]
fn cnv240_fields_are_found_without_a_choice() {
    let list = list();
    assert_eq!(list.columns, None);
    assert_eq!(list.column_field().unwrap().id, id("state"));
    assert_eq!(list.span_fields(), [Some(&id("from")), Some(&id("to"))]);
    let texts = vec![RecordField::new("name", "Name", FieldKind::Text)];
    let plain = Records::new("Plain", texts).unwrap();
    assert!(plain.column_field().is_none());
    assert_eq!(plain.span_fields(), [None, None]);
}

/// `CNV-241`: each kind of field takes its values and refuses all others.
#[test]
fn cnv241_a_value_that_does_not_fit_is_refused() {
    let mut list = list();
    let own = fill(&mut list, &[("One", "todo")]).remove(0);
    let fitting = [
        ("name", RecordValue::Text("Other".into())),
        ("state", choice("done")),
        ("size", RecordValue::Number(3.5)),
        ("from", RecordValue::Date(START)),
        ("who", RecordValue::Person("Ada".into())),
        ("ok", RecordValue::Check(true)),
    ];
    for (field, new) in &fitting {
        list.set(&own, &id(field), Some(new.clone())).unwrap();
        assert_eq!(value(&list, &own, field), Some(new));
    }
    let before = list.clone();
    for (field, _) in &fitting {
        for (other, new) in &fitting {
            // A name is a text as well; only values of clearly other kinds count here.
            if field == other || [*field, *other].iter().all(|f| ["name", "who"].contains(f)) {
                continue;
            }
            let refused = list.set(&own, &id(field), Some(new.clone()));
            assert!(refused.is_err(), "{new:?} in {field}");
            assert_eq!(list, before);
        }
    }
    assert!(
        list.set(&own, &id("state"), Some(choice("unknown")))
            .is_err()
    );
    let nothing = Some(RecordValue::Number(f64::NAN));
    assert!(list.set(&own, &id("size"), nothing).is_err());
    assert_eq!(list, before);
}

/// `CNV-242`: the first sort first, equal records in their order, those without a value last.
#[test]
fn cnv242_records_stand_in_the_order_of_the_sorts() {
    let mut list = list();
    let all = [
        ("a", "done"),
        ("b", "todo"),
        ("c", "todo"),
        ("d", ""),
        ("e", "done"),
    ];
    let ids = fill(&mut list, &all);
    for (own, size) in ids.iter().zip([2.0, 1.0, 3.0, 9.0, 2.0]) {
        list.set(own, &id("size"), Some(RecordValue::Number(size)))
            .unwrap();
    }
    list.set(&ids[3], &id("size"), None).unwrap();
    let sort = |field: &str, falling| RecordSort {
        field: id(field),
        falling,
    };
    list.sorts = vec![sort("size", false)];
    assert_eq!(names(&list), ["b", "a", "e", "c", "d"]);
    list.sorts = vec![sort("size", true)];
    assert_eq!(names(&list), ["c", "a", "e", "b", "d"]);
    // First by the check, which only c and e have; then by size.
    for own in [2, 4] {
        list.set(&ids[own], &id("ok"), Some(RecordValue::Check(true)))
            .unwrap();
    }
    for own in [0, 1, 3] {
        list.set(&ids[own], &id("ok"), None).unwrap();
    }
    list.sorts = vec![sort("ok", false), sort("size", false)];
    assert_eq!(names(&list), ["e", "c", "b", "a", "d"]);
}

/// `CNV-243`: only the records that meet all filters show.
#[test]
fn cnv243_all_filters_have_to_be_met() {
    let mut list = list();
    let all = [
        ("to write", "todo"),
        ("draw", "todo"),
        ("rewrite", "done"),
        ("write more", ""),
    ];
    fill(&mut list, &all);
    let has = |text: &str| RecordFilter {
        field: id("name"),
        test: FilterTest::Contains(text.into()),
    };
    list.filters = vec![has("write")];
    assert_eq!(names(&list), ["to write", "rewrite", "write more"]);
    list.filters.push(RecordFilter {
        field: id("state"),
        test: FilterTest::OneOf(vec![Some(choice("todo")), None]),
    });
    assert_eq!(names(&list), ["to write", "write more"]);
    assert_eq!(list.shown().len(), 2);
    assert_eq!(list.records().len(), 4);
}

/// `CNV-243`: a filter between two values lets both ends through.
#[test]
fn cnv243_a_filter_between_two_days() {
    let mut list = list();
    let ids = fill(&mut list, &[("a", ""), ("b", ""), ("c", "")]);
    for (own, day) in ids.iter().zip(0..) {
        let day = RecordValue::Date(START + day);
        list.set(own, &id("from"), Some(day)).unwrap();
    }
    let ends = [1, 2].map(|day| Some(RecordValue::Date(START + day)));
    list.filters = vec![RecordFilter {
        field: id("from"),
        test: FilterTest::Between(ends),
    }];
    assert_eq!(names(&list), ["b", "c"]);
}

fn members<'a>(list: &'a Records, field: &RecordField, group: &RecordGroup) -> Vec<&'a str> {
    let all = list.records().iter();
    let all = all.filter(|r| list.belongs(r, field, group));
    all.map(|r| list.name_of(r)).collect()
}

/// `CNV-244`: groups from choices, people and checks; choices without records show as well.
#[test]
fn cnv244_groups_come_from_choices_people_and_checks() {
    let mut list = list();
    let ids = fill(&mut list, &[("a", "todo"), ("b", "done"), ("c", "")]);
    let person = |name: &str| Some(RecordValue::Person(name.into()));
    list.set(&ids[0], &id("who"), person("Ada")).unwrap();
    list.set(&ids[1], &id("who"), person("Ben")).unwrap();
    let field = list.field(&id("state")).unwrap();
    let groups = list.groups_by(field);
    let with: Vec<&RecordGroup> = groups.iter().filter(|g| g.value.is_some()).collect();
    let titles: Vec<&str> = with.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(titles, ["To do", "Doing", "Done"]);
    assert_eq!(members(&list, field, with[0]), ["a"]);
    assert!(members(&list, field, with[1]).is_empty());
    let without = groups.iter().find(|g| g.value.is_none()).unwrap();
    assert_eq!(members(&list, field, without), ["c"]);
    for (field, count) in [("who", 2), ("ok", 1)] {
        let field = list.field(&id(field)).unwrap();
        assert!(field.groups());
        let groups = list.groups_by(field);
        assert!(groups.iter().filter(|g| g.value.is_some()).count() >= count);
        // Each record is in exactly one group.
        for record in list.records() {
            let own = groups.iter().filter(|g| list.belongs(record, field, g));
            assert_eq!(own.count(), 1, "{:?} {}", record.id, field.name);
        }
    }
    assert!(!list.field(&id("size")).unwrap().groups());
}

/// `CNV-245`: a move sets the value of the group and the place, and loses no record.
#[test]
fn cnv245_a_move_sets_the_value_and_the_place() {
    let mut list = list();
    let all = [("a", "todo"), ("b", "done"), ("c", "done"), ("d", "todo")];
    let ids = fill(&mut list, &all);
    let to = [(id("state"), Some(choice("done")))];
    list.move_to(&ids[0], &to, Some(&ids[2])).unwrap();
    assert_eq!(every_name(&list), ["b", "a", "c", "d"]);
    assert_eq!(value(&list, &ids[0], "state"), Some(&choice("done")));
    list.move_to(&ids[1], &[(id("state"), None)], None).unwrap();
    assert_eq!(every_name(&list), ["a", "c", "d", "b"]);
    assert_eq!(value(&list, &ids[1], "state"), None);
    let before = list.clone();
    let wrong = [(id("state"), Some(RecordValue::Number(1.0)))];
    assert!(list.move_to(&ids[0], &wrong, None).is_err());
    assert_eq!(list, before);
}

/// `CNV-246`: another kind of field keeps the values that it can read.
#[test]
fn cnv246_another_kind_keeps_what_it_can_read() {
    let mut list = list();
    let note = list.add_field("Note", FieldKind::Text).unwrap();
    let ids = fill(&mut list, &[("a", ""), ("b", "")]);
    for (own, text) in ids.iter().zip(["12", "many"]) {
        list.set(own, &note, Some(RecordValue::Text(text.into())))
            .unwrap();
    }
    list.set_kind(&note, FieldKind::Number).unwrap();
    let at = |list: &Records, n: usize| value(list, &ids[n], note.as_str()).cloned();
    assert_eq!(at(&list, 0), Some(RecordValue::Number(12.0)));
    assert_eq!(at(&list, 1), None);
    list.set_kind(&note, FieldKind::Text).unwrap();
    assert_eq!(at(&list, 0), Some(RecordValue::Text("12".into())));
}

/// `CNV-247`: a removed field takes along the values, sorts, filters and groupings that used it.
#[test]
fn cnv247_a_removed_field_leaves_nothing_behind() {
    let mut list = list();
    let own = fill(&mut list, &[("a", "todo")]).remove(0);
    let size = Some(RecordValue::Number(2.0));
    list.set(&own, &id("size"), size).unwrap();
    let day = Some(RecordValue::Date(START));
    list.set(&own, &id("from"), day).unwrap();
    for field in ["state", "size", "from"] {
        list.sorts.push(RecordSort {
            field: id(field),
            falling: false,
        });
        list.filters.push(RecordFilter {
            field: id(field),
            test: FilterTest::OneOf(vec![None]),
        });
    }
    list.columns = Some(id("state"));
    list.sections = Some(id("state"));
    list.estimate = Some(id("size"));
    list.span = [Some(id("from")), Some(id("to"))];
    for field in ["state", "size", "from"] {
        assert!(list.remove_field(&id(field)));
        assert!(list.field(&id(field)).is_none());
        assert!(value(&list, &own, field).is_none());
        assert!(list.sorts.iter().all(|s| s.field != id(field)));
        assert!(list.filters.iter().all(|f| f.field != id(field)));
    }
    assert_eq!((&list.columns, &list.sections), (&None, &None));
    assert_eq!(list.estimate, None);
    assert!(!list.span.contains(&Some(id("from"))));
    assert_eq!(names(&list), ["a"]);
}

/// `CNV-247`: a removed choice takes along its values and its part of filters.
#[test]
fn cnv247_a_removed_choice_leaves_nothing_behind() {
    let mut list = list();
    let ids = fill(&mut list, &[("a", "todo"), ("b", "done")]);
    list.filters = vec![RecordFilter {
        field: id("state"),
        test: FilterTest::OneOf(vec![Some(choice("done"))]),
    }];
    assert!(list.remove_choice(&id("state"), &id("done")));
    assert_eq!(list.field(&id("state")).unwrap().choices().len(), 2);
    assert_eq!(value(&list, &ids[1], "state"), None);
    assert_eq!(value(&list, &ids[0], "state"), Some(&choice("todo")));
    let used = list.filters.iter().any(|f| match &f.test {
        FilterTest::OneOf(all) => all.contains(&Some(choice("done"))),
        _ => false,
    });
    assert!(!used, "{:?}", list.filters);
}

/// `CNV-248`: the axis covers the days of the records that show, with room around them, in each scale.
#[test]
fn cnv248_the_axis_covers_what_shows() {
    let mut list = list();
    let ids = fill(&mut list, &[("a", "todo"), ("b", "todo"), ("far", "done")]);
    for (own, days) in ids.iter().zip([[0, 4], [10, 20], [900, 910]]) {
        list.set_days(own, days.map(|d| START + d)).unwrap();
    }
    list.filters = vec![RecordFilter {
        field: id("state"),
        test: FilterTest::OneOf(vec![Some(choice("todo"))]),
    }];
    for scale in TimeScale::ALL {
        list.scale = scale;
        let [from, to] = list.time_range().unwrap();
        assert!(from < START && to > START + 20, "{scale:?}: {from} {to}");
        // The record that is filtered out does not count.
        assert!(to < START + 900, "{scale:?}: {to}");
    }
}

/// `CNV-249`: a note and a card become records with their text, person and tags.
#[test]
fn cnv249_notes_and_cards_become_records() {
    let mut list = list();
    let tags = FieldKind::Choice(vec![RecordChoice::new("red", "urgent", Hue::Red)]);
    list.add_field("Label", tags).unwrap();
    let mut note = Note::new("Buy paint");
    note.tags = vec![Tag::named("urgent")];
    let own = list.take_note(&note).unwrap();
    assert_eq!(list.name_of(list.record(&own).unwrap()), "Buy paint");
    assert!(
        list.record(&own)
            .unwrap()
            .values
            .values()
            .any(|v| *v == choice("red"))
    );
    let card = Card {
        due: None,
        person: Some("Ada".into()),
        progress: None,
        tags: vec![Tag::new("urgent", named(Hue::Red))],
        tasks: Vec::new(),
        text: String::new(),
        title: "Hang it up".into(),
    };
    let own = list.take_card(&card).unwrap();
    assert_eq!(list.name_of(list.record(&own).unwrap()), "Hang it up");
    assert_eq!(
        value(&list, &own, "who"),
        Some(&RecordValue::Person("Ada".into()))
    );
    assert!(
        list.record(&own)
            .unwrap()
            .values
            .values()
            .any(|v| *v == choice("red"))
    );
}

/// `CNV-250`: at most 60 fields and 5,000 records.
#[test]
fn cnv250_a_list_has_at_most_60_fields_and_5000_records() {
    let field = |n: usize| RecordField::new(format!("f{n}"), format!("F{n}"), FieldKind::Text);
    assert!(Records::new("Many", (0..61).map(field).collect()).is_err());
    let mut list = Records::new("Many", (0..60).map(field).collect()).unwrap();
    assert!(list.add_field("More", FieldKind::Text).is_err());
    assert_eq!(list.fields().len(), 60);
    let mut list = Records::new("Many", vec![field(0)]).unwrap();
    for n in 0..5_000 {
        list.add(&format!("r{n}"), None).unwrap();
    }
    assert_eq!(list.records().len(), 5_000);
    let first = list.records()[0].id.clone();
    assert!(list.add("more", None).is_err());
    assert!(list.duplicate(&first).is_err());
    assert_eq!(list.records().len(), 5_000);
}

/// `CNV-250`: at most 20 rules (sorts and filters together) and 4,000,000 bytes of text.
#[test]
fn cnv250_a_list_has_at_most_20_rules_and_4_million_bytes() {
    let rule = || RecordSort {
        field: id("name"),
        falling: false,
    };
    let put = |list: &Records| {
        let own = Object::Records(list.clone());
        Canvas::new().add(object("l", own, [0.0, 0.0, 600.0, 400.0]))
    };
    let mut list = list();
    list.sorts = (0..20).map(|_| rule()).collect();
    assert!(put(&list).is_ok());
    list.sorts.push(rule());
    assert!(put(&list).is_err());
    list.sorts.clear();
    // 200 names of 20,000 bytes alone are 4,000,000 bytes.
    let long = "x".repeat(20_000);
    for n in 0..190 {
        assert!(list.add(&long, None).is_ok(), "{n}");
    }
    let mut refused = 0;
    for _ in 0..15 {
        let before = list.records().len();
        if list.add(&long, None).is_err() {
            refused += 1;
            assert_eq!(list.records().len(), before);
        }
    }
    assert!(refused >= 5 && list.records().len() <= 200, "{refused}");
}

/// `CNV-251`: numbers and dates as people write them.
#[test]
fn cnv251_numbers_and_dates_are_read_as_people_write_them() {
    let size = RecordField::new("size", "Size", FieldKind::Number);
    let read = |text: &str, sign| size.read(text, sign).unwrap();
    assert_eq!(read("1234,5", ','), Some(RecordValue::Number(1234.5)));
    assert_eq!(read("1.234,5", ','), Some(RecordValue::Number(1234.5)));
    assert_eq!(read("1234.5", '.'), Some(RecordValue::Number(1234.5)));
    assert_eq!(read("1,234.5", '.'), Some(RecordValue::Number(1234.5)));
    assert_eq!(read("", '.'), None);
    assert!(size.read("many", '.').is_err());
    let half = RecordValue::Number(2.5);
    assert_eq!(size.write(&half, ','), "2,5");
    assert_eq!(size.write(&half, '.'), "2.5");
    let day = RecordField::new("from", "From", FieldKind::Date);
    let iso = day.read("2026-03-02", '.').unwrap();
    assert_eq!(iso, Some(RecordValue::Date(START)));
    assert!(day.read("2026-02-30", '.').is_err());
    // What is written for a day is read as the same day.
    for sign in ['.', ','] {
        let text = day.write(&RecordValue::Date(START), sign);
        assert_eq!(day.read(&text, sign).unwrap(), iso, "{text}");
    }
}

/// `CNV-252`: days count as in the Gregorian calendar from 1970-01-01 on.
#[test]
fn cnv252_days_count_as_in_the_gregorian_calendar() {
    // 54 years of 365 days and 13 leap days up to 2024, then 31 + 28 days: 19,782.
    let known = [
        ((1970, 1, 1), 0),
        ((1969, 12, 31), -1),
        ((2024, 2, 29), 19_782),
        ((2026, 3, 2), START),
    ];
    for ((year, month, day), number) in known {
        assert_eq!(day_of(year, month, day), Some(number));
        assert_eq!(date_of(number), Some((year, month, day)));
    }
    // 2000 is a leap year, 1900 and 2100 are none.
    assert!(day_of(2000, 2, 29).is_some());
    for (year, month, day) in [(1900, 2, 29), (2100, 2, 29), (2026, 4, 31), (2026, 13, 1)] {
        assert_eq!(day_of(year, month, day), None);
    }
    // A week has seven days, each of its own.
    let mut week: Vec<u8> = (0..7).map(|d| weekday_of(START + d)).collect();
    assert!((0..7).all(|d| weekday_of(START + d) == weekday_of(START + d + 7)));
    week.sort_unstable();
    week.dedup();
    assert_eq!(week.len(), 7);
}

/// A step of a card.
pub fn step(text: &str, done: bool) -> CardTask {
    CardTask {
        done,
        text: text.into(),
    }
}

/// The list as an element of a drawing.
pub fn on(list: Records, layout: Layout, area: [f32; 4]) -> Canvas {
    let mut list = list;
    list.layout = layout;
    crate::rig::drawing([object("l", Object::Records(list), area)])
}
