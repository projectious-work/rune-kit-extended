//! The list with which the tests of this library and the pictures of `tests/canvas_records.rs` work.

use super::{
    FieldKind, Hue, Layout, RecordChoice, RecordField, RecordValue, Records, choice, day_of, id,
};

/// The plan of a small fair, as an application would fill it.
pub fn fair(layout: Layout) -> Records {
    let states = vec![
        RecordChoice::new("open", "To do", Hue::Gray),
        RecordChoice::new("doing", "In progress", Hue::Blue),
        RecordChoice::new("wait", "Waiting", Hue::Orange),
        RecordChoice::new("done", "Done", Hue::Green),
    ];
    let areas = vec![
        RecordChoice::new("stand", "Stand", Hue::Violet),
        RecordChoice::new("press", "Press", Hue::Teal),
    ];
    let mut list = Records::new(
        "Trade fair in May",
        vec![
            RecordField::new("task", "Task", FieldKind::Text),
            RecordField::new("state", "Status", FieldKind::Choice(states)),
            RecordField::new("who", "Person", FieldKind::Person),
            RecordField::new("area", "Area", FieldKind::Choice(areas)),
            RecordField::new("start", "Start", FieldKind::Date),
            RecordField::new("end", "End", FieldKind::Date),
            RecordField::new("cost", "Cost", FieldKind::Number),
            RecordField::new("paid", "Paid", FieldKind::Check),
        ],
    )
    .unwrap();
    for (name, state, who, area, days, cost, paid) in [
        (
            "Book the stand",
            "done",
            "Ada",
            "stand",
            Some((2, 5)),
            4200.0,
            true,
        ),
        (
            "Order the wall with the new pictures",
            "doing",
            "Bo",
            "stand",
            Some((6, 17)),
            1850.5,
            false,
        ),
        (
            "Write the press kit",
            "doing",
            "Cem",
            "press",
            Some((9, 20)),
            0.0,
            false,
        ),
        (
            "Invite the papers",
            "open",
            "Cem",
            "press",
            Some((23, 27)),
            120.0,
            false,
        ),
        (
            "Rent the chairs",
            "wait",
            "Ada",
            "stand",
            Some((19, 19)),
            310.0,
            false,
        ),
        (
            "Plan the evening for the guests",
            "open",
            "",
            "",
            None,
            0.0,
            false,
        ),
    ] {
        let record = list.add(name, None).unwrap();
        let mut set = |field: &str, value| list.set(&record, &id(field), Some(value)).unwrap();
        set("state", choice(state));
        set("who", RecordValue::Person(who.into()));
        if !area.is_empty() {
            set("area", choice(area));
        }
        if cost > 0.0 {
            set("cost", RecordValue::Number(cost));
        }
        set("paid", RecordValue::Check(paid));
        if let Some((from, to)) = days {
            let day = |day| day_of(2026, 3, day).unwrap();
            list.set_days(&record, [day(from), day(to)]).unwrap();
        }
    }
    list.layout = layout;
    list
}
