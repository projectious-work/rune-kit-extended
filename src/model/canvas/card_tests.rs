#![allow(clippy::unwrap_used)]

use super::*;

#[test]
fn cnv203_a_card_keeps_its_limits() {
    let fine = Card {
        title: "Order".into(),
        due: Date::new(2026, 12, 31),
        progress: Some(Progress::Doing),
        tasks: vec![CardTask::default(); TASKS],
        ..Card::default()
    };
    assert!(fine.check().is_ok());
    let tasks = Card {
        tasks: vec![CardTask::default(); TASKS + 1],
        ..Card::default()
    };
    let text = Card {
        text: "x".repeat(TEXT + 1),
        ..Card::default()
    };
    // Also all steps together.
    let step = CardTask {
        text: "x".repeat(TEXT / 2 + 1),
        done: false,
    };
    let steps = Card {
        tasks: vec![step; 2],
        ..Card::default()
    };
    let person = Card {
        person: Some("x".repeat(NAME + 1)),
        ..Card::default()
    };
    for wrong in [tasks, text, steps, person] {
        assert!(wrong.check().is_err());
    }
}
