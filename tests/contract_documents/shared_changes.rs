//! `co-editing@v2`, the same for everyone: `COE-010` to `COE-014`, `COE-028`, `COE-037` to `COE-039`.

use rune_kit_extended::model::base::{Id, JointRows, Received, RowChange, Sent, Shared};
use rune_kit_extended::model::editor::{JointText, TextDelta, TextPart};

use crate::together::{Net, has_a_way_back, merged, same, shared};

type Rows = JointRows<String>;

fn rows() -> Rows {
    let mut rows = Rows::default();
    for row in ["a", "b", "c"] {
        rows.push(Id::new(row), [(Id::new("x"), format!("{row}0"))])
            .expect("the rows have names of their own");
    }
    rows
}

fn show(rows: &Rows) -> String {
    let one = |row: &Id| {
        let cells = rows.row(row).into_iter().flatten();
        let cells: Vec<String> = cells
            .map(|(column, value)| format!("{}={value}", column.as_str()))
            .collect();
        format!("{}({})", row.as_str(), cells.join(","))
    };
    rows.rows().iter().map(one).collect::<Vec<_>>().join(" ")
}

fn set(row: &str, column: &str, value: &str) -> RowChange<String> {
    RowChange::Set {
        row: Id::new(row),
        column: Id::new(column),
        value: Some(value.to_owned()),
    }
}

fn put(row: &str, before: Option<&str>) -> RowChange<String> {
    RowChange::Put {
        row: Id::new(row),
        before: before.map(Id::new),
        cells: [(Id::new("x"), "new".to_owned())].into(),
    }
}

fn windows(count: usize) -> Net<Shared<Rows>> {
    shared(&rows(), count)
}

/// `COE-010`: the own change shows at once, and after all messages every window holds the same.
#[test]
fn coe010_every_window_holds_the_same_in_the_end() {
    let mut net = windows(3);
    assert!(net.windows[0].change(set("a", "x", "mine"), false));
    assert_eq!(show(net.windows[0].data()), "a(x=mine) b(x=b0) c(x=c0)");
    assert!(!net.windows[0].is_settled());
    assert!(net.windows[1].change(put("d", Some("b")), false));
    assert!(net.windows[2].change(RowChange::Take(Id::new("c")), false));
    net.finish(&[2, 0, 1]);
    assert_eq!(same(&net, show), "a(x=mine) d(x=new) b(x=b0)");
}

/// `COE-010`: with every kind of change, slow messages and steps of undo in between, all hold the same. The
/// order is a fixed pattern.
#[test]
fn coe010_slow_messages_lead_to_the_same() {
    for pattern in 1..40_usize {
        let mut net = windows(3);
        for step in 0..60_usize {
            let window = (step * pattern + step / 3) % 3;
            let row = ["a", "b", "c", "d", "e"][(step * 7 + pattern) % 5];
            let other = ["c", "a", "e", "b"][(step * 3 + pattern) % 4];
            let change = match (step + pattern * 2) % 5 {
                0 => set(row, "x", &format!("{step}")),
                1 => set(row, "y", &format!("{step}")),
                2 => put(row, Some(other)),
                3 => RowChange::Take(Id::new(row)),
                _ => RowChange::Move {
                    row: Id::new(row),
                    before: Some(Id::new(other)),
                },
            };
            match step % 11 {
                9 => drop(Shared::undo(&mut net.windows[window])),
                10 => drop(Shared::redo(&mut net.windows[window])),
                _ => drop(net.windows[window].change(change, false)),
            }
            net.send((step * 2 + pattern) % 3);
            net.bring((step + pattern) % 3, step % 4);
        }
        net.finish(&[0, 1, 2]);
        same(&net, show);
    }
}

/// `COE-011`, CEJ1.3: undo takes back the last own step and nothing of the others.
#[test]
fn coe011_undo_takes_back_only_own_steps() {
    let mut net = windows(2);
    assert_eq!(net.windows[0].steps(), (false, false));
    net.windows[0].change(set("a", "x", "mine"), false);
    net.windows[0].change(set("b", "x", "mine"), false);
    net.finish(&[0, 1]);
    net.windows[1].change(set("c", "x", "other"), false);
    net.finish(&[0, 1]);
    assert_eq!(net.windows[0].steps(), (true, false));
    Shared::undo(&mut net.windows[0]);
    net.finish(&[0, 1]);
    assert_eq!(same(&net, show), "a(x=mine) b(x=b0) c(x=other)");
    Shared::undo(&mut net.windows[0]);
    net.finish(&[0, 1]);
    assert_eq!(same(&net, show), "a(x=a0) b(x=b0) c(x=other)");
    assert_eq!(net.windows[0].steps(), (false, true));
    assert!(Shared::undo(&mut net.windows[0]).is_empty());
    Shared::redo(&mut net.windows[0]);
    net.finish(&[0, 1]);
    assert_eq!(same(&net, show), "a(x=mine) b(x=b0) c(x=other)");
}

/// `COE-011`: what someone else has set anew stays as they set it.
#[test]
fn coe011_what_others_set_anew_stays() {
    let mut net = windows(2);
    net.windows[0].change(set("a", "x", "mine"), false);
    net.finish(&[0, 1]);
    net.windows[1].change(set("a", "x", "other"), false);
    net.finish(&[0, 1]);
    Shared::undo(&mut net.windows[0]);
    net.finish(&[0, 1]);
    assert_eq!(same(&net, show), "a(x=other) b(x=b0) c(x=c0)");
}

/// `COE-011`: what the user made stays where someone else has changed something in it since.
#[test]
fn coe011_what_others_changed_stays_there() {
    let mut net = windows(2);
    net.windows[0].change(put("d", None), false);
    net.finish(&[0, 1]);
    net.windows[1].change(set("d", "y", "other"), false);
    net.finish(&[0, 1]);
    Shared::undo(&mut net.windows[0]);
    net.finish(&[0, 1]);
    let all = same(&net, show);
    assert!(all.contains("d(") && all.contains("y=other"), "{all}");
}

/// `COE-011`: a change that is joined to the one before is one step with it.
#[test]
fn coe011_joined_changes_are_one_step() {
    let mut window = windows(1).windows.remove(0);
    window.change(set("a", "x", "1"), false);
    window.change(set("b", "x", "1"), false);
    window.change(set("c", "x", "1"), true);
    Shared::undo(&mut window);
    assert_eq!(show(window.data()), "a(x=1) b(x=b0) c(x=c0)");
}

/// `COE-012`: a message that comes twice counts once, and a missing or a wrong one is said.
#[test]
fn coe012_double_missing_and_wrong_messages_are_said() {
    let mut net = windows(2);
    net.windows[0].change(set("a", "x", "1"), false);
    let first = net.windows[0].outgoing().expect("a message");
    assert!(net.windows[0].outgoing().is_none(), "one at a time");
    assert_eq!((first.site.as_str(), first.changes.len()), ("window-0", 1));
    assert!(matches!(
        net.windows[0].receive(first.clone()),
        Received::Own
    ));
    let other = &mut net.windows[1];
    assert!(
        matches!(other.receive(first.clone()), Received::Others(all) if all == [set("a", "x", "1")])
    );
    assert!(matches!(other.receive(first.clone()), Received::Known));
    assert_eq!(show(other.data()), "a(x=1) b(x=b0) c(x=c0)");
    net.windows[0].change(set("a", "x", "2"), false);
    let second = net.windows[0].outgoing().expect("a message");
    assert!(matches!(
        net.windows[0].receive(second.clone()),
        Received::Own
    ));
    net.windows[0].change(set("a", "x", "3"), false);
    let third = net.windows[0].outgoing().expect("a message");
    let other = &mut net.windows[1];
    assert!(matches!(other.receive(third.clone()), Received::Gap));
    assert_eq!(show(other.data()), "a(x=1) b(x=b0) c(x=c0)");
    let wrong = Sent {
        base: first.base + 1_000_000,
        ..second.clone()
    };
    let got = other.receive(wrong);
    assert!(matches!(got, Received::Gap | Received::Late));
    assert!(matches!(other.receive(second), Received::Others(_)));
    assert!(matches!(other.receive(third), Received::Others(_)));
    assert_eq!(show(other.data()), "a(x=3) b(x=b0) c(x=c0)");
}

/// `COE-012`, CEJ3.2: someone who joins starts from a snapshot and goes on with the same messages.
#[test]
fn coe012_who_joins_starts_from_a_snapshot() {
    let mut net = windows(2);
    net.windows[0].change(set("a", "x", "1"), false);
    net.finish(&[0, 1]);
    net.windows[1].change(set("b", "x", "2"), false);
    let under_way = net.windows[1].outgoing().expect("a message");
    let mut late = Shared::join(Id::new("late"), net.windows[0].snapshot());
    assert_eq!(show(late.data()), "a(x=1) b(x=b0) c(x=c0)");
    assert_eq!(late.steps(), (false, false));
    assert!(matches!(late.receive(under_way), Received::Others(_)));
    assert_eq!(show(late.data()), "a(x=1) b(x=2) c(x=c0)");
}

/// `COE-013`: a message that 1,000 others overtook still counts; one more, and nobody takes it. Then its sender
/// sends it again.
#[test]
fn coe013_a_message_that_was_overtaken_too_often_is_sent_again() {
    for (overtaken, taken) in [(1_000, true), (1_001, false)] {
        let mut net = windows(3);
        net.windows[0].change(set("a", "slow", "1"), false);
        let slow = net.windows[0].outgoing().expect("a message");
        for n in 0..overtaken {
            net.windows[1].change(set("b", "x", &format!("{n}")), false);
            let fast = net.windows[1].outgoing().expect("a message");
            for window in &mut net.windows {
                let got = window.receive(fast.clone());
                assert!(matches!(got, Received::Own | Received::Others(_)));
            }
        }
        for (n, window) in net.windows.iter_mut().enumerate() {
            let got = window.receive(slow.clone());
            match got {
                Received::Own => assert!(taken && n == 0),
                Received::Others(_) => assert!(taken && n > 0),
                Received::Late => assert!(!taken),
                _ => panic!("the message is neither missing nor known"),
            }
        }
        if !taken {
            assert!(
                net.windows[1]
                    .data()
                    .value(&Id::new("a"), &Id::new("slow"))
                    .is_none()
            );
            let again = net.windows[0].outgoing().or_else(|| net.windows[0].again());
            let again = again.expect("its sender sends it again");
            for window in &mut net.windows {
                let got = window.receive(again.clone());
                assert!(matches!(got, Received::Own | Received::Others(_)));
            }
        }
        let all = same(&net, show);
        assert!(all.contains("slow=1"), "{all}");
    }
}

/// `COE-037`: a message holds at most 200 changes; the rest goes in further messages, in their order.
#[test]
fn coe037_a_message_holds_at_most_200_changes() {
    let mut net = windows(2);
    let all: Vec<RowChange<String>> = (0..450)
        .map(|n| set("a", &format!("c{n:03}"), "1"))
        .collect();
    for change in &all {
        net.windows[0].change(change.clone(), false);
    }
    let mut sent = Vec::new();
    while let Some(message) = net.windows[0].outgoing() {
        assert!((1..=200).contains(&message.changes.len()));
        sent.extend(message.changes.clone());
        for window in &mut net.windows {
            window.receive(message.clone());
        }
    }
    assert!(sent == all, "every change went in its order");
    same(&net, show);
}

/// `COE-038`: a message with 201 changes is taken by nobody, and every window goes on alike.
#[test]
fn coe038_a_message_with_too_many_changes_is_taken_by_nobody() {
    for (count, taken) in [(200, true), (201, false)] {
        let mut net = windows(2);
        let changes = (0..count)
            .map(|n| set("a", &format!("c{n}"), "1"))
            .collect();
        net.windows[0].change(set("b", "x", "1"), false);
        let usual = net.windows[0].outgoing().expect("a message");
        let message = Sent {
            site: Id::new("stranger"),
            changes,
            ..usual.clone()
        };
        for window in &mut net.windows {
            let got = window.receive(message.clone());
            assert_eq!(matches!(got, Received::Others(_)), taken);
            assert!(taken || matches!(got, Received::Late));
        }
        for window in &mut net.windows {
            let got = window.receive(usual.clone());
            assert!(matches!(got, Received::Own | Received::Others(_)));
        }
        assert_eq!(same(&net, show).contains("c0=1"), taken);
    }
}

/// `COE-038`: a message that is hard to fit is taken by everyone or by nobody. 200 inserted letters meet 8,000
/// others that their sender did not know. The contract gives no number for the work, so both answers are right.
#[test]
fn coe038_every_window_decides_alike() {
    let mut net = shared(&JointText::new("ab".repeat(5_000), 1_000_000), 3);
    let many = |net: &mut Net<Shared<JointText>>, window: usize, round: usize| {
        for n in 0..200 {
            let length = net.windows[window].data().text().len();
            let at = (n * 97 + round * 13) % (length - 2);
            let parts = [
                TextPart::Keep(at),
                TextPart::Put("x".into()),
                TextPart::Keep(length - at),
            ];
            assert!(net.windows[window].change(TextDelta::new(parts), false));
        }
    };
    many(&mut net, 0, 0);
    let slow = net.windows[0].outgoing().expect("a message");
    for round in 0..40 {
        many(&mut net, 1, round);
        while let Some(fast) = net.windows[1].outgoing() {
            for window in &mut net.windows {
                window.receive(fast.clone());
            }
        }
    }
    let got: Vec<bool> = net
        .windows
        .iter_mut()
        .map(|window| matches!(window.receive(slow.clone()), Received::Late))
        .collect();
    assert!(got.iter().all(|late| *late == got[0]), "{got:?}");
    net.refused[0] = got[0];
    assert!(net.windows[1].data().text() == net.windows[2].data().text());
    net.finish(&[0, 1, 2]);
    let text = |data: &JointText| data.text().to_owned();
    let all = same(&net, text);
    assert_eq!(all.matches('x').count(), 200 * 41);
}

/// `COE-039`, limits of the catalog: at most 1,000 steps can be taken back; the oldest are forgotten.
#[test]
fn coe039_the_oldest_steps_are_forgotten() {
    let mut window = windows(1).windows.remove(0);
    for n in 0..=1_000 {
        window.change(set("a", "x", &format!("{n}")), false);
    }
    let mut count = 0;
    while !Shared::undo(&mut window).is_empty() {
        count += 1;
        assert!(count <= 1_000);
    }
    assert_eq!(count, 1_000);
    assert_eq!(show(window.data()), "a(x=0) b(x=b0) c(x=c0)");
}

/// `COE-039`: after very many changes of others undo takes back at most the own steps and nothing else.
#[test]
fn coe039_undo_stays_right_beside_many_changes() {
    let mut net = shared(&JointText::new("", 10_000_000), 2);
    let insert = |net: &mut Net<Shared<JointText>>, window: usize, at: usize, word: &str| {
        let length = net.windows[window].data().text().len();
        let at = at.min(length);
        let parts = [
            TextPart::Keep(at),
            TextPart::Put(word.into()),
            TextPart::Keep(length - at),
        ];
        assert!(net.windows[window].change(TextDelta::new(parts), false));
    };
    for n in 0..1_000 {
        insert(&mut net, 0, n / 2, "a");
    }
    net.finish(&[0, 1]);
    for round in 0..20 {
        for n in 0..200 {
            insert(&mut net, 1, n * 3 + round, "B");
        }
        net.finish(&[0, 1]);
    }
    let mut count = 0;
    while !Shared::undo(&mut net.windows[0]).is_empty() {
        count += 1;
        assert!(count <= 1_000);
    }
    net.finish(&[0, 1]);
    let all = same(&net, |data: &JointText| data.text().to_owned());
    assert_eq!(all.matches('B').count(), 4_000);
    assert_eq!(all.matches('a').count(), 1_000 - count);
}

/// `COE-014`: different columns of one row both count; in one column the last one in the common order counts.
#[test]
fn coe014_rows_merge_by_row_and_column() {
    let both = [set("a", "x", "one"), set("a", "y", "two")];
    for order in [[0, 1], [1, 0]] {
        assert_eq!(
            merged(&rows(), &both, &order, show),
            "a(x=one,y=two) b(x=b0) c(x=c0)"
        );
    }
    let same_cell = [set("a", "x", "one"), set("a", "x", "two")];
    let last = merged(&rows(), &same_cell, &[0, 1], show);
    assert_eq!(last, "a(x=two) b(x=b0) c(x=c0)");
    let last = merged(&rows(), &same_cell, &[1, 0], show);
    assert_eq!(last, "a(x=one) b(x=b0) c(x=c0)");
}

/// `COE-014`: every change of rows has a way back, and every two of them lead to the same in both orders.
#[test]
fn coe014_every_two_changes_of_rows_merge() {
    let all = [
        set("a", "x", "1"),
        set("a", "y", "2"),
        RowChange::Set {
            row: Id::new("a"),
            column: Id::new("x"),
            value: None,
        },
        put("d", None),
        put("e", Some("a")),
        RowChange::Take(Id::new("a")),
        RowChange::Take(Id::new("b")),
        RowChange::Move {
            row: Id::new("c"),
            before: Some(Id::new("a")),
        },
        RowChange::Move {
            row: Id::new("a"),
            before: None,
        },
    ];
    for one in &all {
        has_a_way_back(&rows(), one, show);
        for two in &all {
            for order in [[0, 1], [1, 0]] {
                merged(&rows(), &[one.clone(), two.clone()], &order, show);
            }
        }
    }
}

fn insert(text: &JointText, at: usize, word: &str) -> TextDelta {
    let length = text.text().len();
    TextDelta::new([
        TextPart::Keep(at),
        TextPart::Put(word.into()),
        TextPart::Keep(length - at),
    ])
}

/// `COE-028`: a change that leads above a limit has no effect for anyone; its window says so, and its own changes after
/// it stay. Here ten letters are allowed, eight are there, and both add two.
#[test]
fn coe028_a_change_above_a_limit_has_no_effect() {
    let start = JointText::new("12345678", 10);
    let text = |data: &JointText| data.text().to_owned();
    let mut net = shared(&start, 2);
    assert!(!net.windows[0].change(insert(&start, 0, "abc"), false));
    assert_eq!(net.windows[0].data().text(), "12345678");
    assert!(net.windows[0].change(insert(&start, 0, "ab"), false));
    assert!(net.windows[1].change(insert(&start, 8, "cd"), false));
    let parts = [TextPart::Cut(1), TextPart::Keep(9)];
    assert!(net.windows[1].change(TextDelta::new(parts), false));
    assert!(!net.windows[1].lost());
    net.finish(&[0, 1]);
    assert_eq!(same(&net, text), "ab2345678");
    assert!(net.windows[1].lost() && !net.windows[0].lost());
}
