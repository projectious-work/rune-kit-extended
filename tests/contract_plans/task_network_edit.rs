//! `task-network@v2`: changing the plan in the network.

use rune_kit_extended::model::base::Applied;
use rune_kit_extended::model::plan::{Dependency, DependencyKind, Plan, PlanChange, TreePlace};
use rune_kit_extended::rune::Key;

use crate::common::{
    announced, apart, drag, ground, hold, hush, id, ids, letter, link, middle, picture, plan,
    press_at, release, says, task, there, title,
};
use crate::gantt_host::days;
use crate::network_host::{
    Host, WIDE, Window, box_of, box_words, focus_net, fork, host, of_link, of_task, offers, open,
    push, rewrite, the_change,
};
use crate::support::{press, settle, swipe, type_text};

/// Lets the user change dependencies and tasks.
fn free(plan: Plan) -> Host {
    let mut given = host(plan);
    given.editable = true;
    given.structure = true;
    given
}

fn selecting(given: Host, item: rune_kit_extended::view::planning::NetworkItem) -> Window {
    let mut rt = open(given, WIDE);
    focus_net(&mut rt);
    assert!(rt.state.net.select(Some(item)));
    settle(&mut rt);
    hush(&mut rt);
    rt
}

fn new_link(rt: &Window) -> Dependency {
    match the_change(rt) {
        PlanChange::Link(link) => link,
        other => panic!("no new dependency: {other:?}"),
    }
}

/// `TNW-060`, `TNW-069`, J6.1: a drag from one box to another shows a line to the pointer, moves no
/// box, and gives one proposal of a dependency from the end of the first to the start of the second.
/// The box under the pointer has a dashed edge; afterwards both tasks have a dashed outline.
#[test]
fn tnw060_a_drag_draws_a_dependency() {
    let mut rt = open(free(fork()), WIDE);
    let (from, to) = (middle(box_of(&rt, "a")), middle(box_of(&rt, "z")));
    let before = box_of(&rt, "d");
    let target = box_of(&rt, "z");
    let around = [
        target[0] - 3.0,
        target[1] - 3.0,
        target[2] + 6.0,
        target[3] + 6.0,
    ];
    let (first, other) = (box_of(&rt, "a"), box_of(&rt, "b"));
    rt.pointer_move(2.0, 2.0);
    settle(&mut rt);
    let image = picture(&mut rt);
    let calm = image.part(around);
    let edges = [first, target, other].map(|place| image.dashes(place));
    hold(&mut rt, from, to);
    assert!(rt.state.proposals.is_empty());
    assert_eq!(box_of(&rt, "d"), before, "the network does not move");
    let image = picture(&mut rt);
    assert_ne!(image.part(around), calm, "the edge of the box");
    assert!(image.dashes(target) >= edges[1] + 6, "it is dashed");
    release(&mut rt, to);
    rt.pointer_move(2.0, 2.0);
    settle(&mut rt);
    let image = picture(&mut rt);
    let waits = [first, target, other].map(|place| image.dashes(place));
    assert!(waits[0] >= edges[0] + 6, "{edges:?} {waits:?}");
    assert!(waits[1] >= edges[1] + 6, "{edges:?} {waits:?}");
    assert!(waits[2] < edges[2] + 6, "only these: {edges:?} {waits:?}");
    let new = new_link(&rt);
    assert_eq!((new.from(), new.to()), (&id("a"), &id("z")));
    assert_eq!(new.dependency_kind(), DependencyKind::FinishToStart);
    assert_eq!(rt.state.net.plan().dependencies().len(), 4, "only proposed");
    for name in ["a", "z"] {
        assert!(box_words(&rt, name).contains("[[pending]]"), "{name}");
    }
    assert!(!box_words(&rt, "b").contains("[[pending]]"));
}

/// `TNW-060`, `TNW-040`: letting go over no box, over the own one, and a cancelled drag change
/// nothing.
#[test]
fn tnw060_letting_go_elsewhere_changes_nothing() {
    for end in ["empty", "own", "cancel", "escape"] {
        let mut rt = open(free(fork()), WIDE);
        let from = middle(box_of(&rt, "a"));
        let low = ["a", "b", "c", "d", "z"]
            .map(|name| box_of(&rt, name))
            .iter()
            .map(|one| one[1] + one[3])
            .fold(0.0, f32::max);
        let to = if end == "own" {
            (from.0 + 12.0, from.1 + 8.0)
        } else if end == "empty" {
            (from.0, low + 30.0)
        } else {
            middle(box_of(&rt, "z"))
        };
        hold(&mut rt, from, to);
        match end {
            "cancel" => rt.cancel_pointer(),
            "escape" => {
                press(&mut rt, Key::Escape);
                release(&mut rt, to);
            }
            _ => release(&mut rt, to),
        }
        settle(&mut rt);
        assert!(rt.state.proposals.is_empty(), "{end}");
    }
}

/// `TNW-061`, `TNW-069`, J6.1: C, an arrow to the nearest box, T for the type and Enter. Right of
/// `a` stand `b` and `c`; each step is announced.
#[test]
fn tnw061_a_dependency_by_keys() {
    let given = || {
        plan(
            vec![task("a", 2, 5), task("b", 9, 12), task("c", 2, 5)],
            vec![link("c-b", "c", "b")],
        )
    };
    let mut rt = selecting(free(given()), of_task("a"));
    letter(&mut rt, "c");
    let mut told = announced(&mut rt);
    press(&mut rt, Key::Right);
    told += &announced(&mut rt);
    assert!(told.contains(&title("b")), "the box is announced: {told}");
    press(&mut rt, Key::Enter);
    let plain = new_link(&rt);
    assert_eq!((plain.from(), plain.to()), (&id("a"), &id("b")));
    assert_eq!(plain.dependency_kind(), DependencyKind::FinishToStart);

    let mut kinds = Vec::new();
    for turns in 1..4 {
        let mut rt = selecting(free(given()), of_task("a"));
        letter(&mut rt, "c");
        press(&mut rt, Key::Right);
        for _ in 0..turns {
            hush(&mut rt);
            letter(&mut rt, "t");
            assert!(!announced(&mut rt).is_empty(), "the type is announced");
        }
        press(&mut rt, Key::Enter);
        kinds.push(new_link(&rt).dependency_kind());
    }
    for kind in [
        DependencyKind::StartToStart,
        DependencyKind::FinishToFinish,
        DependencyKind::StartToFinish,
    ] {
        assert!(kinds.contains(&kind), "{kind:?} in {kinds:?}");
    }
    let mut rt = selecting(free(given()), of_task("a"));
    letter(&mut rt, "c");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Escape);
    press(&mut rt, Key::Enter);
    assert!(rt.state.proposals.is_empty(), "Escape cancels");
}

/// `TNW-061`, J6.1: the same with buttons: link, a press on the other box, type, apply.
#[test]
fn tnw061_a_dependency_by_buttons() {
    let mut rt = selecting(free(fork()), of_task("a"));
    push(&mut rt, "Tool link");
    let place = middle(box_of(&rt, "z"));
    press_at(&mut rt, place);
    push(&mut rt, "Tool type");
    push(&mut rt, "Tool apply");
    let new = new_link(&rt);
    assert_eq!((new.from(), new.to()), (&id("a"), &id("z")));
    assert_ne!(new.dependency_kind(), DependencyKind::FinishToStart);
    let mut rt = selecting(free(fork()), of_task("a"));
    push(&mut rt, "Tool link");
    push(&mut rt, "Tool cancel");
    assert!(rt.state.proposals.is_empty());
}

/// `TNW-062`, J6.1: a cycle, a dependency that is there and one that ends at a locked or a pending
/// task are not proposed, and the view says why while it is drawn.
#[test]
fn tnw062_what_is_not_possible_says_why() {
    let cases = [
        ("d", "a", "[[no_cycle]]"),
        ("a", "b", "[[no_twice]]"),
        ("z", "c", "[[no_locked]]"),
        ("z", "b", "[[no_waiting]]"),
    ];
    for (from, to, why) in cases {
        let mut given = free(fork());
        given.locked = ids(&["c"]);
        let mut rt = open(given, WIDE);
        if why == "[[no_waiting]]" {
            // A new title of `b` is proposed and not answered yet.
            focus_net(&mut rt);
            assert!(rt.state.net.select(Some(of_task("b"))));
            settle(&mut rt);
            letter(&mut rt, "r");
            rewrite(&mut rt, "Waits");
            press(&mut rt, Key::Enter);
            assert_eq!(rt.state.proposals.len(), 1);
            rt.state.proposals.clear();
        }
        let (start, end) = (middle(box_of(&rt, from)), middle(box_of(&rt, to)));
        hold(&mut rt, start, end);
        assert!(says(&mut rt, why), "{from} to {to}: {why}");
        release(&mut rt, end);
        assert!(rt.state.proposals.is_empty(), "{from} to {to}");
    }
}

/// `TNW-063`, J6.2: Delete takes the selected dependency or task away at once, a task with its
/// dependencies; the selection goes to a neighbor.
#[test]
fn tnw063_delete_takes_the_selected_one_away() {
    for by_key in [true, false] {
        let mut rt = selecting(free(fork()), of_link("a-b"));
        if by_key {
            press(&mut rt, Key::Delete);
        } else if offers(&rt, "Tool unlink") {
            push(&mut rt, "Tool unlink");
        } else {
            push(&mut rt, "Tool delete");
        }
        let PlanChange::Unlink(gone) = the_change(&rt) else {
            panic!("the dependency goes")
        };
        assert_eq!(gone.id(), &id("a-b"));
        let now = rt.state.net.selected().cloned();
        assert!(now.is_some() && now != Some(of_link("a-b")), "{now:?}");

        let mut rt = selecting(free(fork()), of_task("b"));
        if by_key {
            press(&mut rt, Key::Delete);
        } else {
            push(&mut rt, "Tool delete");
        }
        let PlanChange::Remove(branch) = the_change(&rt) else {
            panic!("the task goes")
        };
        assert_eq!(branch.root().unwrap().id(), &id("b"));
        assert_eq!(branch.dependencies.len(), 2, "a-b and b-d");
        let now = rt.state.net.selected().cloned();
        assert!(now.is_some() && now != Some(of_task("b")), "{now:?}");
    }
}

/// `TNW-064`, J6.2: A or the button open a field for the title; then a task of seven days is
/// proposed that begins when the selected one ends, stands below it and depends on it.
#[test]
fn tnw064_a_new_task_follows_the_selected_one() {
    for by_key in [true, false] {
        let mut rt = selecting(free(fork()), of_task("b"));
        if by_key {
            letter(&mut rt, "a");
        } else {
            push(&mut rt, "Tool new");
        }
        type_text(&mut rt, "Paint");
        settle(&mut rt);
        assert!(rt.state.proposals.is_empty());
        press(&mut rt, Key::Enter);
        let PlanChange::Add(branch) = the_change(&rt) else {
            panic!("a new task")
        };
        let new = branch.root().unwrap();
        assert_eq!(new.title(), "Paint");
        assert_eq!(new.timing(), Some(days(12, 19)));
        let below = TreePlace {
            parent: None,
            before: Some(id("c")),
        };
        assert_eq!(branch.place, below);
        assert_eq!(branch.dependencies.len(), 1);
        let link = &branch.dependencies[0];
        assert_eq!((link.from(), link.to()), (&id("b"), new.id()));
        assert_eq!(link.dependency_kind(), DependencyKind::FinishToStart);
    }
    for (text, end) in [("", Key::Enter), ("Paint", Key::Escape)] {
        let mut rt = selecting(free(fork()), of_task("b"));
        letter(&mut rt, "a");
        type_text(&mut rt, text);
        settle(&mut rt);
        press(&mut rt, end);
        assert!(rt.state.proposals.is_empty(), "{text:?}");
    }
}

/// `TNW-065`, J6.2: R or the button give the selected task another title.
#[test]
fn tnw065_a_task_gets_another_title() {
    for by_key in [true, false] {
        let mut rt = selecting(free(fork()), of_task("b"));
        if by_key {
            letter(&mut rt, "r");
        } else {
            push(&mut rt, "Tool rename");
        }
        rewrite(&mut rt, "Glue");
        press(&mut rt, Key::Enter);
        let want = PlanChange::Rename {
            task: id("b"),
            before: title("b"),
            after: "Glue".into(),
        };
        assert_eq!(the_change(&rt), want);
    }
}

/// `TNW-066`, J6.3: with `editable` alone only dependencies change; `structure` alone turns on
/// nothing.
#[test]
fn tnw066_tasks_need_their_own_switch() {
    let mut given = free(fork());
    given.structure = false;
    let mut rt = selecting(given, of_task("b"));
    assert!(offers(&rt, "Tool link"));
    for tool in ["new", "rename", "delete"] {
        assert!(!offers(&rt, &format!("Tool {tool}")), "{tool}");
    }
    press(&mut rt, Key::Delete);
    for sign in ["a", "r"] {
        letter(&mut rt, sign);
        type_text(&mut rt, "x");
        press(&mut rt, Key::Enter);
    }
    assert!(rt.state.proposals.is_empty());
    assert!(rt.state.net.select(Some(of_link("a-b"))));
    settle(&mut rt);
    focus_net(&mut rt);
    press(&mut rt, Key::Delete);
    assert!(matches!(the_change(&rt), PlanChange::Unlink(_)));
    let mut given = free(fork());
    given.editable = false;
    let mut rt = selecting(given, of_task("b"));
    press(&mut rt, Key::Delete);
    assert!(rt.state.proposals.is_empty());
}

/// `TNW-067`, J6.2: in the list the selected task is renamed, deleted and followed by a new one as
/// in the picture, and a dependency is made with a press on the other task and deleted.
#[test]
fn tnw067_the_list_offers_the_same_changes() {
    let listing = || {
        let mut rt = selecting(free(fork()), of_task("b"));
        push(&mut rt, "Tool list");
        assert!(rt.state.net.listed());
        assert_eq!(rt.state.net.selected(), Some(&of_task("b")));
        rt
    };
    let mut rt = listing();
    assert!(offers(&rt, "Tool link"));
    push(&mut rt, "Tool delete");
    assert!(matches!(the_change(&rt), PlanChange::Remove(_)));
    let mut rt = listing();
    push(&mut rt, "Tool rename");
    rewrite(&mut rt, "Glue");
    press(&mut rt, Key::Enter);
    assert!(matches!(the_change(&rt), PlanChange::Rename { .. }));
    let mut rt = listing();
    push(&mut rt, "Tool new");
    type_text(&mut rt, "Paint");
    settle(&mut rt);
    press(&mut rt, Key::Enter);
    assert!(matches!(the_change(&rt), PlanChange::Add(_)));

    let mut rt = listing();
    push(&mut rt, "Tool link");
    let all = rt.elements();
    let other = all
        .iter()
        .find(|one| !one.exiting && one.text.as_deref() == Some(title("z").as_str()));
    let place = middle(other.expect("z stands in the list").rect);
    press_at(&mut rt, place);
    push(&mut rt, "Tool apply");
    let new = new_link(&rt);
    assert_eq!((new.from(), new.to()), (&id("b"), &id("z")));

    let mut rt = selecting(free(fork()), of_link("a-b"));
    push(&mut rt, "Tool list");
    assert_eq!(rt.state.net.selected(), Some(&of_link("a-b")));
    let unlink = offers(&rt, "Tool unlink");
    push(&mut rt, if unlink { "Tool unlink" } else { "Tool delete" });
    assert!(matches!(the_change(&rt), PlanChange::Unlink(one) if one.id() == &id("a-b")));
}

/// `TNW-068`, J6.3: a finger on a box that is not selected moves the network; from the selected one
/// it draws.
#[test]
fn tnw068_a_finger_draws_only_from_the_selected_task() {
    for selected in [false, true] {
        let mut rt = open(free(fork()), WIDE);
        rt.set_touch_controls(true);
        settle(&mut rt);
        if selected {
            assert!(rt.state.net.select(Some(of_task("a"))));
            settle(&mut rt);
        }
        let (from, to) = (middle(box_of(&rt, "a")), middle(box_of(&rt, "z")));
        let before = box_of(&rt, "d");
        swipe(&mut rt, from, to, 1.0);
        if selected {
            assert_eq!(new_link(&rt).to(), &id("z"));
            assert_eq!(box_of(&rt, "d"), before);
        } else {
            assert!(rt.state.proposals.is_empty());
            assert_ne!(box_of(&rt, "d"), before, "the network moves");
        }
    }
}

/// `TNW-068`: below the breakpoint the buttons for changing stand below the network, on a desk above
/// it.
#[test]
fn tnw068_in_a_narrow_view_the_buttons_stand_below() {
    for (size, below) in [(WIDE, false), ((360.0, 700.0), true)] {
        let mut rt = open(free(fork()), size);
        assert!(rt.state.net.go_to(&id("a")));
        settle(&mut rt);
        let all = rt.elements();
        let edits: Vec<f32> = all
            .iter()
            .filter(|one| !one.exiting && one.visible[2] > 0.0)
            .filter(|one| {
                one.key
                    .as_deref()
                    .is_some_and(|key| key.starts_with("net/edit/"))
            })
            .map(|one| middle(one.rect).1)
            .collect();
        assert!(!edits.is_empty(), "the buttons are there");
        let own = middle(box_of(&rt, "a")).1;
        assert!(
            edits.iter().all(|y| (*y > own) == below),
            "{edits:?} and {own}"
        );
    }
}

/// `TNW-069`, `TNW-062`: for the answers of the host the rules of the Gantt view hold: the reason of
/// a rejection is shown until it is dismissed, an answer to no open proposal is stale.
#[test]
fn tnw069_the_host_answers() {
    let propose = || {
        let mut rt = open(free(fork()), WIDE);
        let (from, to) = (middle(box_of(&rt, "a")), middle(box_of(&rt, "z")));
        drag(&mut rt, from, to);
        rt
    };
    let mut rt = propose();
    let number = rt.state.proposals[0].number;
    assert_eq!(rt.state.net.proposals(), rt.state.proposals);
    assert_eq!(rt.state.net.accept(number), Applied::Accepted);
    let change = the_change(&rt);
    let next = rt.state.net.plan().applied(&change).unwrap();
    rt.state.net.set_plan(next).unwrap();
    settle(&mut rt);
    assert!(rt.state.net.proposals().is_empty());
    assert!(!box_words(&rt, "z").contains("[[pending]]"));
    assert_eq!(rt.state.net.plan().dependencies().len(), 5);
    assert_eq!(rt.state.net.accept(number), Applied::Stale);

    let mut rt = propose();
    let number = rt.state.proposals[0].number;
    hush(&mut rt);
    let answer = rt.state.net.reject(number, "Not before May");
    assert_eq!(answer, Applied::Accepted);
    settle(&mut rt);
    assert!(rt.find("net/notice").is_some());
    assert!(says(&mut rt, "Not before May"));
    assert_eq!(rt.state.net.reject(number, "Twice"), Applied::Stale);
    focus_net(&mut rt);
    press(&mut rt, Key::Escape);
    assert!(rt.find("net/notice").is_none(), "Escape dismisses it");
    assert_eq!(rt.state.net.plan().dependencies().len(), 4);
}

/// `TNW-060`, J6.1: a dashed line follows the pointer. The plan has no dependency, so all that is
/// drawn between the box and the pointer belongs to this line: several pieces with gaps.
#[test]
fn tnw060_a_dashed_line_follows_the_pointer() {
    let given = plan(vec![task("a", 2, 5), task("b", 2, 5)], vec![]);
    let mut rt = open(free(given), WIDE);
    let own = box_of(&rt, "a");
    let from = middle(own);
    for down in [30.0, -20.0] {
        let to = (own[0] + own[2] + 200.0, from.1 + down);
        hold(&mut rt, from, to);
        assert!(there(&rt, "net/preview"));
        // The columns of pixels from the box to shortly before the pointer that show the line.
        let (left, wide) = (own[0] + own[2] + 6.0, 170.0);
        let area = [left, from.1 - 60.0, wide, 120.0];
        let image = picture(&mut rt);
        let back = ground(&image.part(area));
        let shown: Vec<bool> = (0..wide as u16)
            .map(|x| {
                let column = image.part([left + f32::from(x), area[1], 1.0, area[3]]);
                column.iter().any(|pixel| apart(*pixel, back) > 24)
            })
            .collect();
        let pieces = shown.windows(2).filter(|two| !two[0] && two[1]).count();
        assert!(pieces >= 3, "{pieces} pieces: {shown:?}");
        rt.cancel_pointer();
        settle(&mut rt);
    }
}

/// `TNW-068`, `TNW-063`, J6.3: in a view of 320 points each tool for the selected task is a button
/// within the view or a choice in a menu. The contract does not name the button of the menu, so
/// each other button for changing is tried.
#[test]
fn tnw068_what_has_no_room_stands_in_a_menu() {
    let small = || {
        let mut rt = open(free(fork()), (320.0, 700.0));
        assert!(rt.state.net.select(Some(of_task("a"))));
        settle(&mut rt);
        rt
    };
    let shown = |rt: &Window, label: &str| {
        rt.elements().iter().any(|one| {
            let name = one.accessible_name.as_deref().unwrap_or("");
            let [x, _, width, _] = one.visible;
            !one.exiting && name.starts_with(label) && width > 0.0 && x >= 0.0 && x + width <= 320.5
        })
    };
    let rt = small();
    let all = rt.elements();
    let others: Vec<(f32, f32)> = all
        .iter()
        .filter(|one| !one.exiting && one.visible[2] > 0.0 && one.role == "button")
        .filter(|one| {
            let name = one.accessible_name.as_deref().unwrap_or("");
            let key = one.key.as_deref().unwrap_or("");
            key.starts_with("net/") && !name.starts_with("Tool")
        })
        .map(|one| middle(one.rect))
        .collect();
    for tool in ["link", "new", "rename", "delete"] {
        let label = format!("Tool {tool}");
        let in_menu = others.iter().any(|place| {
            let mut rt = small();
            press_at(&mut rt, *place);
            shown(&rt, &label)
        });
        assert!(shown(&rt, &label) || in_menu, "{tool} has no place");
    }
}
