//! `gantt-editing@v3`: creating, renaming, deleting and arranging tasks in the tree.

use rune_kit_extended::model::base::Applied;
use rune_kit_extended::model::plan::{Plan, PlanChange, Task, TaskGroup, TreePlace};
use rune_kit_extended::rune::{Key, Mods};

use crate::common::{
    ALT_SHIFT, SHIFT, announced, drag, focus, hold, hush, id, ids, keys, letter, middle, numbers,
    plan, press_at, press_twice, release, says, task, there, title, words_of,
};
use crate::gantt_host::{
    GRID, Host, WIDE, Window, agree, at_rows, choose, days, editing, open, previewing, proposed,
    row_key, the_proposal, tree, y_of,
};
use crate::support::{click, focused, press, press_with, rect, settle, swipe, type_text};

fn structure(plan: Plan) -> Host {
    let mut given = editing(plan);
    given.structure = true;
    given
}

fn at(parent: Option<&str>, before: Option<&str>) -> TreePlace {
    TreePlace {
        parent: parent.map(id),
        before: before.map(id),
    }
}

fn current(rt: &Window) -> Option<String> {
    rt.state.gantt.current().map(ToString::to_string)
}

/// The place, the first task and the number of tasks that the one proposal creates.
fn created(rt: &Window) -> (TreePlace, Task) {
    match the_proposal(rt).change {
        PlanChange::Add(branch) => {
            assert_eq!(branch.tasks.len(), 1);
            (branch.place.clone(), branch.root().unwrap().clone())
        }
        other => panic!("no new task: {other:?}"),
    }
}

fn placed(rt: &Window) -> (String, TreePlace) {
    match the_proposal(rt).change {
        PlanChange::Place { task, after, .. } => (task.to_string(), after),
        other => panic!("no new place: {other:?}"),
    }
}

/// Takes away what the field of a title holds and writes something else.
fn rewrite(rt: &mut Window, text: &str) {
    press(rt, Key::End);
    for _ in 0..40 {
        rt.key(rune_kit_extended::rune::KeyEvent {
            key: Key::Backspace,
            mods: Mods::default(),
        });
    }
    type_text(rt, text);
    settle(rt);
}

/// `GED-076`, J6.1: N or Insert open a row below the current task for its title. The task begins
/// when that one ends (on the 5th), lasts a column of the level, which is 7 days, is called
/// `task-1`, and waits in its row until the host answers.
#[test]
fn ged076_a_new_task_stands_below_the_current_one() {
    for start in [crate::common::text_key("n"), Key::Insert] {
        let mut rt = at_rows(structure(tree()), "draw");
        press(&mut rt, start);
        assert!(there(&rt, "plan/title"), "its title is written");
        assert_eq!(focused(&rt), "plan/title");
        type_text(&mut rt, "Paint");
        settle(&mut rt);
        assert!(proposed(&rt).is_empty());
        press(&mut rt, Key::Enter);
        let (place, new) = created(&rt);
        assert_eq!(place, at(Some("one"), Some("inner")));
        assert_eq!(new.title(), "Paint");
        assert_eq!(new.id(), &id("task-1"));
        assert_eq!(new.timing(), Some(days(5, 12)));
        assert!(!new.is_milestone());
        let row = row_key("task-1");
        assert!(words_of(&rt, &row).contains("[[pending]]"));
        assert!(rect(&rt, &row)[1] > rect(&rt, &row_key("draw"))[1]);
        assert!(rect(&rt, &row)[1] < rect(&rt, &row_key("inner"))[1]);
        let proposal = the_proposal(&rt);
        agree(&mut rt, proposal.number, &proposal.change);
        assert!(!words_of(&rt, &row).contains("[[pending]]"));
        assert!(rt.state.gantt.plan().task(&id("task-1")).is_some());
    }
}

/// `GED-076`, J6.1: Shift+N makes a milestone, which has no length.
#[test]
fn ged076_a_new_milestone_has_no_length() {
    let mut rt = at_rows(structure(tree()), "draw");
    press_with(&mut rt, crate::common::text_key("N"), SHIFT);
    type_text(&mut rt, "Check");
    settle(&mut rt);
    press(&mut rt, Key::Enter);
    let (_, new) = created(&rt);
    assert!(new.is_milestone());
    assert_eq!(new.timing(), Some(days(5, 5)));
}

/// `GED-076`, `GED-060`: without a current task the button makes the last one. An empty plan has no
/// current task. In the other case the current task is gone with a new plan; the contract does not
/// say if the view then chooses another one, so where it does the new task stands right below it.
#[test]
fn ged076_without_a_current_task_the_new_one_is_the_last() {
    let two = || vec![task("a", 2, 5), task("b", 5, 9)];
    for left in [vec![], two()] {
        let mut all = left.clone();
        all.push(task("gone", 9, 12));
        let mut rt = open(structure(plan(all, vec![])), WIDE);
        choose(&mut rt, "gone");
        rt.state.gantt.set_plan(plan(left, vec![]));
        settle(&mut rt);
        let before = match current(&rt).as_deref() {
            Some("a") => Some("b"),
            Some("b") | None => None,
            Some(other) => panic!("{other} is not in the plan"),
        };
        click(&mut rt, "plan/edit/item/new");
        type_text(&mut rt, "Last");
        settle(&mut rt);
        press(&mut rt, Key::Enter);
        let (place, new) = created(&rt);
        assert_eq!(place, at(None, before));
        assert_eq!(new.title(), "Last");
    }
}

/// `GED-077`, J6.1: Escape and an empty title create nothing and make the task from before current.
#[test]
fn ged077_escape_and_an_empty_title_create_nothing() {
    for (text, end) in [
        ("Paint", Key::Escape),
        ("", Key::Enter),
        ("   ", Key::Enter),
    ] {
        let mut rt = at_rows(structure(tree()), "draw");
        letter(&mut rt, "n");
        type_text(&mut rt, text);
        settle(&mut rt);
        press(&mut rt, end);
        assert!(!there(&rt, "plan/title"), "{text:?}");
        assert!(proposed(&rt).is_empty(), "{text:?}");
        assert_eq!(current(&rt).as_deref(), Some("draw"));
        assert!(!there(&rt, &row_key("task-1")));
    }
}

/// `GED-077`, J6.1: a rejection takes the row away, and the message names the title.
#[test]
fn ged077_a_rejected_task_goes_and_is_named() {
    let mut rt = at_rows(structure(tree()), "draw");
    letter(&mut rt, "n");
    type_text(&mut rt, "Paint");
    settle(&mut rt);
    press(&mut rt, Key::Enter);
    let number = the_proposal(&rt).number;
    assert_eq!(
        rt.state.gantt.reject(number, "No money left"),
        Applied::Accepted
    );
    settle(&mut rt);
    assert!(!there(&rt, &row_key("task-1")));
    let notice = rect(&rt, "plan/notice");
    let texts = crate::common::texts_in(&rt, notice);
    let all = texts
        .into_iter()
        .fold(words_of(&rt, "plan/notice"), |all, (text, _)| all + &text);
    assert!(
        all.contains("Paint") && all.contains("No money left"),
        "{all}"
    );
}

/// `GED-077`: a plan that brings the identity of the task whose title is being written: the title
/// stays, and the task gets another identity.
#[test]
fn ged077_a_taken_identity_is_changed_while_writing() {
    let mut rt = at_rows(structure(tree()), "draw");
    letter(&mut rt, "n");
    type_text(&mut rt, "Paint");
    settle(&mut rt);
    let mut tasks = tree().tasks().to_vec();
    tasks.push(task("task-1", 2, 4));
    rt.state.gantt.set_plan(plan(tasks, vec![]));
    settle(&mut rt);
    assert!(there(&rt, "plan/title"), "the field stays");
    if focused(&rt) != "plan/title" {
        focus(&mut rt, "plan/title");
    }
    press(&mut rt, Key::Enter);
    let (_, new) = created(&rt);
    assert_eq!(new.title(), "Paint");
    assert_eq!(new.id(), &id("task-2"), "the first number that is free");
}

/// `GED-078`, J6.2: R, F2, the button and two presses on the row open the title; Enter and a press
/// elsewhere propose what was written.
#[test]
fn ged078_a_title_changes_in_its_row() {
    for (way, end) in [
        ("r", "enter"),
        ("f2", "elsewhere"),
        ("button", "enter"),
        ("twice", "elsewhere"),
    ] {
        let mut rt = at_rows(structure(tree()), "sell");
        match way {
            "r" => letter(&mut rt, "r"),
            "f2" => press(&mut rt, Key::Function(2)),
            "button" => click(&mut rt, "plan/edit/item/rename"),
            _ => {
                let row = rect(&rt, &row_key("sell"));
                let place = (row[0] + 60.0, y_of(&rt, "sell"));
                press_twice(&mut rt, place);
            }
        }
        assert!(there(&rt, "plan/title"), "{way}");
        rewrite(&mut rt, "Ship");
        if end == "enter" {
            press(&mut rt, Key::Enter);
        } else {
            let row = rect(&rt, &row_key("draw"));
            let place = (row[0] + 60.0, y_of(&rt, "draw"));
            press_at(&mut rt, place);
        }
        assert!(!there(&rt, "plan/title"), "{way}");
        let want = PlanChange::Rename {
            task: id("sell"),
            before: title("sell"),
            after: "Ship".into(),
        };
        assert_eq!(the_proposal(&rt).change, want, "{way}");
    }
}

/// `GED-078`: an empty or unchanged title and Escape propose nothing.
#[test]
fn ged078_an_empty_or_unchanged_title_proposes_nothing() {
    for (text, end) in [
        (Some(""), Key::Enter),
        (None, Key::Enter),
        (Some("sell-work"), Key::Enter),
        (Some("Ship"), Key::Escape),
    ] {
        let mut rt = at_rows(structure(tree()), "sell");
        letter(&mut rt, "r");
        if let Some(text) = text {
            rewrite(&mut rt, text);
        }
        press(&mut rt, end);
        assert!(!there(&rt, "plan/title"), "{text:?}");
        assert!(proposed(&rt).is_empty(), "{text:?}");
    }
}

/// `GED-078`: 500 letters are a title, one more is not.
#[test]
fn ged078_a_title_has_at_most_500_letters() {
    for count in [500, 501] {
        let mut rt = at_rows(structure(tree()), "sell");
        letter(&mut rt, "r");
        rewrite(&mut rt, &"x".repeat(count));
        press(&mut rt, Key::Enter);
        let all = proposed(&rt);
        for proposal in &all {
            let PlanChange::Rename { after, .. } = &proposal.change else {
                panic!("a new title")
            };
            assert_eq!(after.chars().count(), 500);
        }
        if count == 500 {
            assert_eq!(all.len(), 1);
        }
    }
}

/// `GED-072`, `GED-079`, J6.3: Delete on a phase proposes at once that it goes with its three parts
/// and their dependency, says their number, and the next task that stays is current.
#[test]
fn ged079_deleting_proposes_at_once_and_says_the_parts() {
    for key in [Key::Delete, Key::Backspace] {
        let mut rt = at_rows(structure(tree()), "one");
        let before = rt.state.gantt.plan().tasks().to_vec();
        hush(&mut rt);
        press(&mut rt, key);
        let heard = announced(&mut rt);
        assert!(numbers(&heard).contains(&3), "three parts: {heard}");
        let proposal = the_proposal(&rt);
        let PlanChange::Remove(branch) = &proposal.change else {
            panic!("a deletion")
        };
        assert_eq!(branch.tasks.len(), 4);
        assert_eq!(branch.dependencies.len(), 1);
        assert_eq!(current(&rt).as_deref(), Some("sell"));
        agree(&mut rt, proposal.number, &proposal.change);
        assert_eq!(current(&rt).as_deref(), Some("sell"));
        assert!(!there(&rt, &row_key("one")));
        let back = rt.state.gantt.plan().applied(&proposal.change.inverse());
        assert_eq!(back.unwrap().tasks().len(), before.len());
    }
}

/// `GED-043`: with the tree, U begins the deletion of a dependency, and Delete or Enter propose it.
#[test]
fn ged043_u_deletes_a_dependency() {
    for end in [Key::Enter, Key::Delete, Key::Backspace] {
        let mut rt = at_rows(structure(tree()), "glue");
        letter(&mut rt, "u");
        assert!(proposed(&rt).is_empty());
        press(&mut rt, end);
        let PlanChange::Unlink(link) = the_proposal(&rt).change else {
            panic!("a dependency goes")
        };
        assert_eq!(link.id(), &id("d-g"));
    }
}

/// `GED-080`, J6.4: Alt+Shift with an arrow moves a task by one place and proposes at once.
#[test]
fn ged080_keys_arrange_a_task() {
    let cases = [
        ("sell", Key::Up, at(None, Some("one"))),
        ("sell", Key::Down, at(None, None)),
        ("sell", Key::Right, at(Some("one"), None)),
        ("draw", Key::Left, at(None, Some("sell"))),
        ("inner", Key::Up, at(Some("one"), Some("draw"))),
        ("inner", Key::Right, at(Some("draw"), None)),
    ];
    for (name, key, want) in cases {
        let mut rt = at_rows(structure(tree()), name);
        press_with(&mut rt, key.clone(), ALT_SHIFT);
        assert_eq!(placed(&rt), (name.to_owned(), want), "{key:?}");
        assert!(!previewing(&rt));
    }
}

/// `GED-080`, J6.4: where there is no such place the view says so.
#[test]
fn ged080_no_such_place_is_said() {
    let cases = [
        ("one", Key::Up),
        ("fair", Key::Down),
        ("one", Key::Right),
        ("sell", Key::Left),
        ("draw", Key::Up),
    ];
    for (name, key) in cases {
        let mut rt = at_rows(structure(tree()), name);
        press_with(&mut rt, key.clone(), ALT_SHIFT);
        assert!(says(&mut rt, "[[no_place]]"), "{name} {key:?}");
        assert!(proposed(&rt).is_empty(), "{name} {key:?}");
    }
}

/// `GED-080`: a folded task that gets a part opens.
#[test]
fn ged080_a_folded_task_that_gets_a_part_opens() {
    let mut rt = at_rows(structure(tree()), "sell");
    assert!(rt.state.gantt.set_folded(&id("one"), true));
    settle(&mut rt);
    press_with(&mut rt, Key::Right, ALT_SHIFT);
    let proposal = the_proposal(&rt);
    agree(&mut rt, proposal.number, &proposal.change);
    assert!(!rt.state.gantt.is_folded(&id("one")));
    assert!(there(&rt, &row_key("sell")));
}

/// `GED-080`, `GED-020`: the menu arranges and deletes without a key.
#[test]
fn ged080_the_menu_arranges_and_deletes() {
    let words = rune_kit_extended::view::messages::PlanEditMessages::default();
    let with = |label: &str| {
        let mut rt = at_rows(structure(tree()), "inner");
        click(&mut rt, "plan/edit/more");
        crate::common::choose_item(&mut rt, label);
        rt
    };
    let cases = [
        (&words.earlier, at(Some("one"), Some("draw"))),
        (&words.deeper, at(Some("draw"), None)),
        (&words.higher, at(None, Some("sell"))),
    ];
    for (label, want) in cases {
        assert_eq!(placed(&with(label)).1, want, "{label}");
    }
    let gone = the_proposal(&with(&words.delete)).change;
    assert!(matches!(gone, PlanChange::Remove(_)));
}

/// Where a row is taken: in its title, right of the triangle.
fn hand(rt: &Window, name: &str) -> (f32, f32) {
    let row = rect(rt, &row_key(name));
    (row[0] + 90.0, y_of(rt, name))
}

/// `GED-081`, J6.5: a row dropped between `one` and its first part becomes the first part, one
/// dropped on the middle of a row a part of that task, and one below all the last of the plan.
#[test]
fn ged081_dragging_a_row_arranges_its_task() {
    let mut rt = at_rows(structure(tree()), "sell");
    let from = hand(&rt, "sell");
    let edge = rect(&rt, &row_key("draw"))[1];
    drag(&mut rt, from, (from.0, edge));
    assert_eq!(placed(&rt), ("sell".into(), at(Some("one"), Some("draw"))));

    let mut rt = at_rows(structure(tree()), "sell");
    let (from, to) = (hand(&rt, "sell"), hand(&rt, "glue"));
    drag(&mut rt, from, to);
    assert_eq!(placed(&rt), ("sell".into(), at(Some("glue"), None)));

    let mut rt = at_rows(structure(tree()), "sell");
    let from = hand(&rt, "sell");
    let last = rect(&rt, &row_key("fair"));
    drag(&mut rt, from, (last[0] + 4.0, last[1] + last[3] + 30.0));
    assert_eq!(placed(&rt), ("sell".into(), at(None, None)));
}

/// `GED-081`: while a row is dragged its title goes with the pointer, and the picture shows where
/// it will stand.
#[test]
fn ged081_the_title_goes_with_the_pointer() {
    let mut rt = at_rows(structure(tree()), "sell");
    let from = hand(&rt, "sell");
    let edge = rect(&rt, &row_key("draw"))[1];
    let titles = |rt: &Window| {
        let all = rt.elements().into_iter().filter(|one| !one.exiting);
        all.filter(|one| one.text.as_deref().is_some_and(|t| t.contains("sell-work")))
            .map(|one| middle(one.rect).1)
            .collect::<Vec<f32>>()
    };
    let row = rect(&rt, &row_key("draw"));
    let strip = [row[0], edge - 3.0, 200.0, 6.0];
    let calm = crate::common::picture(&mut rt).part(strip);
    hold(&mut rt, from, (from.0, edge));
    let near = titles(&rt);
    assert!(
        near.iter().any(|y| (y - edge).abs() < 50.0),
        "the title is at the pointer: {near:?}"
    );
    let marked = crate::common::picture(&mut rt).part(strip);
    assert_ne!(calm, marked, "a line shows the place");
    release(&mut rt, (from.0, edge));
}

/// `GED-081`: with the pointer below the rows those out of sight come into view.
#[test]
fn ged081_rows_out_of_sight_come_into_view() {
    let all = (0..200).map(|n| task(&format!("t{n}"), 2, 5)).collect();
    let mut given = structure(plan(all, vec![]));
    given.page = true;
    let mut rt = at_rows(given, "t1");
    let from = hand(&rt, "t1");
    let grid = rect(&rt, GRID);
    let before = rt.state.gantt.viewport().y;
    let last = before.start().max(before.end());
    hold(&mut rt, from, (from.0, grid[1] + grid[3] + 12.0));
    for _ in 0..90 {
        rt.frame(1.0 / 60.0);
    }
    settle(&mut rt);
    let after = rt.state.gantt.viewport().y;
    assert!(after.start().max(after.end()) > last + 1.0, "{after:?}");
    rt.cancel_pointer();
    settle(&mut rt);
    assert!(proposed(&rt).is_empty());
}

/// `GED-082`, J6.5: a drop into its own part or at its own place, Escape and a cancelled drag
/// propose nothing.
#[test]
fn ged082_a_drop_without_a_place_proposes_nothing() {
    let mut rt = at_rows(structure(tree()), "one");
    let (from, to) = (hand(&rt, "one"), hand(&rt, "glue"));
    drag(&mut rt, from, to);
    assert!(proposed(&rt).is_empty(), "into its own part");
    for way in ["home", "escape", "cancel"] {
        let mut rt = at_rows(structure(tree()), "sell");
        let (from, to) = (hand(&rt, "sell"), hand(&rt, "draw"));
        hold(&mut rt, from, to);
        match way {
            "home" => {
                rt.pointer_move(from.0, from.1);
                release(&mut rt, from);
            }
            "escape" => {
                press(&mut rt, Key::Escape);
                release(&mut rt, to);
            }
            _ => rt.cancel_pointer(),
        }
        settle(&mut rt);
        assert!(proposed(&rt).is_empty(), "{way}");
    }
}

/// `GED-083`, J6.6: a locked and a pending task keep title, place and existence, and a phase with
/// such a part is not deleted.
#[test]
fn ged083_locked_and_pending_tasks_stay() {
    for (locked, why) in [(true, "[[no_locked]]"), (false, "[[no_waiting]]")] {
        let given = || {
            let mut given = structure(tree());
            if locked {
                given.locked = ids(&["glue"]);
            } else {
                given.pending = ids(&["glue"]);
            }
            given
        };
        for action in ["r", "delete", "higher", "parent"] {
            let name = if action == "parent" { "one" } else { "glue" };
            let mut rt = at_rows(given(), name);
            match action {
                "r" => letter(&mut rt, "r"),
                "higher" => press_with(&mut rt, Key::Left, ALT_SHIFT),
                _ => press(&mut rt, Key::Delete),
            }
            assert!(says(&mut rt, why), "{action}: {why}");
            assert!(proposed(&rt).is_empty(), "{action}");
            assert!(!there(&rt, "plan/title"), "{action}");
        }
    }
}

/// `GED-084`, J6.6: without the switch the keys, two presses and drags of rows do nothing, and the
/// menu offers nothing of it.
#[test]
fn ged084_the_tree_is_off_at_first() {
    let mut rt = at_rows(editing(tree()), "sell");
    for sign in ["n", "N", "r"] {
        letter(&mut rt, sign);
        assert!(!there(&rt, "plan/title"), "{sign}");
    }
    keys(&mut rt, &[Key::Insert, Key::Function(2)]);
    for key in [Key::Up, Key::Down, Key::Left, Key::Right] {
        press_with(&mut rt, key, ALT_SHIFT);
    }
    let (from, to) = (hand(&rt, "sell"), hand(&rt, "draw"));
    press_twice(&mut rt, from);
    assert!(!there(&rt, "plan/title"));
    drag(&mut rt, from, to);
    assert!(proposed(&rt).is_empty());
    choose(&mut rt, "sell");
    click(&mut rt, "plan/edit/more");
    let words = rune_kit_extended::view::messages::PlanEditMessages::default();
    let offered = rt.elements().iter().any(|one| {
        let name = one.accessible_name.as_deref().unwrap_or("");
        one.role.starts_with("menuitem")
            && [&words.deeper, &words.higher, &words.delete]
                .iter()
                .any(|label| name.starts_with(label.as_str()))
    });
    assert!(!offered);
}

/// `GED-084`, J6.6: while the tasks stand in groups, none is created or arranged, and the view says
/// why.
#[test]
fn ged084_with_groups_nothing_is_created_or_arranged() {
    let mut rt = open(structure(tree()), WIDE);
    let group = TaskGroup::new(id("team"), "Team", ids(&["draw", "sell"]));
    rt.state.gantt.set_groups(vec![group]).unwrap();
    choose(&mut rt, "sell");
    focus(&mut rt, GRID);
    for action in ["n", "up"] {
        hush(&mut rt);
        if action == "n" {
            letter(&mut rt, "n");
        } else {
            press_with(&mut rt, Key::Up, ALT_SHIFT);
        }
        assert!(!there(&rt, "plan/title"));
        let why = says(&mut rt, "[[no_tree]]") || says(&mut rt, "[[no_group]]");
        assert!(why, "{action}");
        press(&mut rt, Key::Enter);
        press(&mut rt, Key::Escape);
    }
    assert!(proposed(&rt).is_empty());
}

/// `GED-085`, J6.7: a finger on a row scrolls the rows; on the current row it moves the task.
#[test]
fn ged085_a_finger_scrolls_or_moves_the_current_row() {
    let all: Vec<Task> = (0..100).map(|n| task(&format!("t{n}"), 2, 5)).collect();
    let fresh = || {
        let mut rt = open(structure(plan(all.clone(), vec![])), WIDE);
        rt.set_touch_controls(true);
        settle(&mut rt);
        choose(&mut rt, "t2");
        rt
    };
    let mut rt = fresh();
    let (from, to) = (hand(&rt, "t8"), hand(&rt, "t3"));
    let before = rt.state.gantt.viewport().y;
    swipe(&mut rt, from, to, 1.0);
    assert_ne!(rt.state.gantt.viewport().y, before, "the rows scroll");
    assert!(proposed(&rt).is_empty());
    let mut rt = fresh();
    let (from, to) = (hand(&rt, "t2"), hand(&rt, "t6"));
    swipe(&mut rt, from, to, 1.0);
    assert_eq!(placed(&rt), ("t2".into(), at(Some("t6"), None)));
}

/// `GED-078`: another action proposes what was written, too. Which buttons stand there while a title
/// is written is not said, so each of these that does is tried; the zoom levels always are.
#[test]
fn ged078_another_action_proposes_the_title() {
    let mut tried = 0;
    for button in [
        "toolbar/month",
        "toolbar/day",
        "edit/item/new",
        "edit/item/move",
        "edit/item/progress",
    ] {
        let mut rt = at_rows(structure(tree()), "sell");
        letter(&mut rt, "r");
        rewrite(&mut rt, "Ship");
        let key = format!("plan/{button}");
        if !there(&rt, &key) {
            continue;
        }
        tried += 1;
        click(&mut rt, &key);
        let want = PlanChange::Rename {
            task: id("sell"),
            before: title("sell"),
            after: "Ship".into(),
        };
        let all: Vec<PlanChange> = proposed(&rt).into_iter().map(|one| one.change).collect();
        assert_eq!(all, [want], "{button}");
    }
    assert!(tried > 0, "no action can be reached");
}
