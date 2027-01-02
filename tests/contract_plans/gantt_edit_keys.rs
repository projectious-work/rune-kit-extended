//! `gantt-editing@v3`: moving, resizing, progress and dependencies by keyboard, what is refused and
//! the answers of the host.

use rune_kit_extended::model::base::Applied;
use rune_kit_extended::model::plan::{
    Baseline, Dependency, DependencyKind, Plan, PlanChange, Planned, Task, Timing,
};
use rune_kit_extended::rune::Key;
use rune_kit_extended::view::planning::Zoom;

use crate::common::{
    HOUR_MS, announced, hush, id, ids, instant, keys, letter, link, march, plan, says, task, there,
    title, words_of,
};
use crate::gantt_host::{
    Window, agree, at_rows, choose, days, editing, host, new_time, previewing, proposed, row_key,
    the_proposal, tree,
};
use crate::support::{click, press, settle};

fn pair() -> Plan {
    plan(vec![task("a", 2, 5), task("b", 16, 19)], vec![])
}

/// `GED-010`, `GED-043`, J1.1: where the host does not turn editing on, the keys do nothing and no
/// button offers it.
#[test]
fn ged010_editing_is_off_at_first() {
    let mut rt = at_rows(host(tree()), "glue");
    for sign in [
        "m", "s", "e", "p", "l", "x", "j", "d", "c", "n", "N", "r", "u",
    ] {
        letter(&mut rt, sign);
        assert!(!previewing(&rt), "{sign}");
        assert!(!there(&rt, "plan/title"), "{sign}");
    }
    keys(
        &mut rt,
        &[Key::Delete, Key::Backspace, Key::Insert, Key::Function(2)],
    );
    press(&mut rt, Key::Enter);
    assert!(proposed(&rt).is_empty());
    for key in ["choose", "more", "item/move", "item/progress", "item/link"] {
        assert!(!there(&rt, &format!("plan/edit/{key}")), "{key}");
    }
}

/// `GED-002`, `GED-021`, `GED-023`, `GED-030`, `GED-031`, J1.2: two steps to the right and Enter
/// give one proposal with the old and the new days. Until the host answers the plan is as before
/// and the task is pending; the applied plan then ends that, and the inverse gives the old one.
#[test]
fn ged023_moving_by_keys_gives_one_proposal() {
    let mut rt = at_rows(editing(tree()), "draw");
    letter(&mut rt, "m");
    assert!(previewing(&rt));
    for day in ["3 Mar", "4 Mar"] {
        hush(&mut rt);
        press(&mut rt, Key::Right);
        assert!(announced(&mut rt).contains(day), "{day} is announced");
        assert!(words_of(&rt, "plan/preview").contains(day) || says(&mut rt, day));
    }
    assert!(proposed(&rt).is_empty(), "nothing before Enter");
    press(&mut rt, Key::Enter);
    let proposal = the_proposal(&rt);
    let change = PlanChange::Time {
        task: id("draw"),
        before: days(2, 5),
        after: days(4, 7),
    };
    assert_eq!(proposal.change, change);
    assert!(proposal.contradicts.is_empty() && proposal.breaks.is_empty());
    assert!(!previewing(&rt), "the action is over");
    let plan = rt.state.gantt.plan();
    assert_eq!(plan.task(&id("draw")).unwrap().timing(), Some(days(2, 5)));
    assert_eq!(rt.state.gantt.proposals(), std::slice::from_ref(&proposal));
    assert!(words_of(&rt, &row_key("draw")).contains("[[pending]]"));
    agree(&mut rt, proposal.number, &change);
    assert!(rt.state.gantt.proposals().is_empty());
    assert!(!words_of(&rt, &row_key("draw")).contains("[[pending]]"));
    let plan = rt.state.gantt.plan();
    assert_eq!(plan.task(&id("draw")).unwrap().timing(), Some(days(4, 7)));
    let back = plan.applied(&change.inverse()).unwrap();
    assert_eq!(back.task(&id("draw")).unwrap().timing(), Some(days(2, 5)));
}

/// `GED-005`, `GED-023`: a move of `a` to where it ends after `b` starts names the dependency; `b`
/// stays.
#[test]
fn ged005_the_proposal_names_contradicted_dependencies() {
    let plan = plan(
        vec![task("a", 2, 5), task("b", 5, 8)],
        vec![link("a-b", "a", "b")],
    );
    let mut rt = at_rows(editing(plan), "a");
    letter(&mut rt, "m");
    keys(&mut rt, &[Key::Right, Key::Enter]);
    assert_eq!(the_proposal(&rt).contradicts, ids(&["a-b"]));
}

/// `GED-004`, `GED-012`, J1.3: S and E change one end by days; the task keeps one day.
#[test]
fn ged012_start_and_end_change_by_days() {
    let cases: [(&str, Vec<Key>, Timing); 4] = [
        ("s", vec![Key::Left], days(1, 5)),
        ("s", vec![Key::Right; 9], days(4, 5)),
        ("e", vec![Key::Right, Key::Right], days(2, 7)),
        ("e", vec![Key::Left; 9], days(2, 3)),
    ];
    for (sign, steps, want) in cases {
        let mut rt = at_rows(editing(tree()), "draw");
        letter(&mut rt, sign);
        keys(&mut rt, &steps);
        press(&mut rt, Key::Enter);
        assert_eq!(new_time(&rt, "draw"), want, "{sign} {steps:?}");
    }
}

/// `GED-012`: the page keys go by one column of the zoom level, which is 1, 7, 28 or 91 days; one
/// of them forward and the other back.
#[test]
fn ged012_page_keys_go_by_a_column() {
    let levels = [
        (Zoom::Day, 1),
        (Zoom::Week, 7),
        (Zoom::Month, 28),
        (Zoom::Quarter, 91),
    ];
    for (zoom, wide) in levels {
        let moved = [Key::PageUp, Key::PageDown].map(|key| {
            let mut rt = at_rows(editing(tree()), "draw");
            let _ = rt.state.gantt.set_zoom(zoom);
            settle(&mut rt);
            letter(&mut rt, "m");
            keys(&mut rt, &[key, Key::Enter]);
            let Timing::Days { start, .. } = new_time(&rt, "draw") else {
                panic!("a task of days stays one")
            };
            start.day_number() - march(2).day_number()
        });
        assert!(
            moved == [-wide, wide] || moved == [wide, -wide],
            "{moved:?}"
        );
    }
}

/// `GED-012`: a timed task moves by an hour at the level Day and by a day at the others; its two
/// hours stay.
#[test]
fn ged012_a_timed_task_moves_by_hours_or_days() {
    let (from, to) = ("2026-03-03T08:00:00Z", "2026-03-03T10:00:00Z");
    for (zoom, step) in [(Zoom::Day, HOUR_MS), (Zoom::Week, 24 * HOUR_MS)] {
        let one = Task::timed(id("t"), title("t"), instant(from), instant(to));
        let mut rt = at_rows(editing(plan(vec![one], vec![])), "t");
        let _ = rt.state.gantt.set_zoom(zoom);
        settle(&mut rt);
        letter(&mut rt, "m");
        keys(&mut rt, &[Key::Right, Key::Enter]);
        let Timing::Times { start, end } = new_time(&rt, "t") else {
            panic!("a timed task stays one")
        };
        assert_eq!(start.millis() - instant(from).millis(), step);
        assert_eq!(end.millis() - start.millis(), 2 * HOUR_MS);
    }
}

/// `GED-012`, `GED-020`, J1.3: progress goes by 5 %, with Home to none and End to all.
#[test]
fn ged012_progress_goes_by_five_percent() {
    let cases = [
        (vec![Key::Right], 0.45),
        (vec![Key::Left, Key::Left], 0.3),
        (vec![Key::Home], 0.0),
        (vec![Key::End], 1.0),
        (vec![Key::End, Key::Right], 1.0),
        (vec![Key::Home, Key::Right], 0.05),
    ];
    for (steps, want) in cases {
        let given = plan(vec![task("a", 2, 9).progress(0.4)], vec![]);
        let mut rt = at_rows(editing(given), "a");
        letter(&mut rt, "p");
        keys(&mut rt, &steps);
        press(&mut rt, Key::Enter);
        let PlanChange::Progress { before, after, .. } = the_proposal(&rt).change else {
            panic!("a new progress")
        };
        assert!((before - 0.4).abs() < 1e-9);
        assert!((after - want).abs() < 1e-9, "{steps:?}: {after}");
    }
}

/// `GED-022`, `GED-023`, J1.3: Escape proposes nothing, and neither does an action that ends where
/// it began.
#[test]
fn ged022_escape_and_no_change_propose_nothing() {
    for last in [
        vec![Key::Right, Key::Escape],
        vec![Key::Right, Key::Left, Key::Enter],
    ] {
        for sign in ["m", "s", "e", "p"] {
            let given = plan(vec![task("a", 2, 9).progress(0.4)], vec![]);
            let mut rt = at_rows(editing(given), "a");
            letter(&mut rt, sign);
            keys(&mut rt, &last);
            assert!(!previewing(&rt), "{sign} {last:?}");
            assert!(proposed(&rt).is_empty(), "{sign} {last:?}");
        }
    }
}

/// `GED-022`: a new plan with another time for the edited task, or without it, clears the preview;
/// one that changes another task leaves it.
#[test]
fn ged022_a_new_plan_that_changes_the_value_clears_the_preview() {
    let plans = [
        (
            plan(vec![task("a", 3, 6), task("b", 16, 19)], vec![]),
            false,
        ),
        (plan(vec![task("b", 16, 19)], vec![]), false),
        (plan(vec![task("a", 2, 5), task("b", 20, 22)], vec![]), true),
    ];
    for (next, stays) in plans {
        let mut rt = at_rows(editing(pair()), "a");
        letter(&mut rt, "m");
        press(&mut rt, Key::Right);
        rt.state.gantt.set_plan(next);
        settle(&mut rt);
        assert_eq!(previewing(&rt), stays);
        press(&mut rt, Key::Enter);
        assert_eq!(proposed(&rt).len(), usize::from(stays));
    }
}

/// `GED-022`: a new plan without the task of an open proposal drops the proposal without a message.
#[test]
fn ged022_a_proposal_goes_with_its_task() {
    let mut rt = at_rows(editing(pair()), "a");
    letter(&mut rt, "m");
    keys(&mut rt, &[Key::Right, Key::Enter]);
    let number = the_proposal(&rt).number;
    rt.state
        .gantt
        .set_plan(plan(vec![task("b", 16, 19)], vec![]));
    settle(&mut rt);
    assert!(rt.state.gantt.proposals().is_empty());
    assert!(!there(&rt, "plan/notice"));
    assert_eq!(rt.state.gantt.accept(number), Applied::Stale);
}

fn linked(rt: &Window) -> Dependency {
    match the_proposal(rt).change {
        PlanChange::Link(link) => link,
        other => panic!("no new dependency: {other:?}"),
    }
}

/// `GED-020`, J1.4: Down goes to another task and Right through the four types; the dependency
/// begins at the current task and its identity is made of both.
#[test]
fn ged020_dependencies_are_created_by_keys() {
    let three = || {
        plan(
            vec![task("a", 2, 5), task("b", 9, 12), task("c", 16, 19)],
            vec![],
        )
    };
    let create = |downs: usize, rights: usize| {
        let mut rt = at_rows(editing(three()), "a");
        letter(&mut rt, "l");
        keys(&mut rt, &vec![Key::Down; downs]);
        keys(&mut rt, &vec![Key::Right; rights]);
        press(&mut rt, Key::Enter);
        linked(&rt)
    };
    let links: Vec<Dependency> = (0..4).map(|rights| create(0, rights)).collect();
    let all = [
        DependencyKind::FinishToStart,
        DependencyKind::StartToStart,
        DependencyKind::FinishToFinish,
        DependencyKind::StartToFinish,
    ];
    for kind in all {
        let of_kind = links.iter().filter(|one| one.dependency_kind() == kind);
        assert_eq!(of_kind.count(), 1, "{kind:?}");
    }
    let other = create(1, 0);
    assert_ne!(links[0].to(), other.to(), "Down goes to another task");
    for one in links.iter().chain([&other]) {
        assert_eq!(one.from(), &id("a"));
        assert!([id("b"), id("c")].contains(one.to()));
        assert_eq!(one.id(), &id(&format!("a-{}", one.to())));
    }
}

/// `GED-020`, `GED-024`: the same tasks with another type are another dependency; its identity has
/// a number behind it because `a-b` is taken. The same type is refused.
#[test]
fn ged024_a_dependency_that_exists_is_refused() {
    let given = || {
        plan(
            vec![task("a", 2, 5), task("b", 9, 12)],
            vec![link("a-b", "a", "b")],
        )
    };
    let mut rt = at_rows(editing(given()), "a");
    letter(&mut rt, "l");
    press(&mut rt, Key::Enter);
    assert!(proposed(&rt).is_empty());
    assert!(says(&mut rt, "[[no_twice]]"));
    let mut rt = at_rows(editing(given()), "a");
    letter(&mut rt, "l");
    keys(&mut rt, &[Key::Right, Key::Enter]);
    let new = linked(&rt);
    assert_ne!(new.dependency_kind(), DependencyKind::FinishToStart);
    let name = new.id().to_string();
    assert!(name.starts_with("a-b") && name != "a-b", "{name}");
}

/// `GED-020`, J1.4: Delete begins with a dependency of the task, Down goes to the next one, Enter
/// proposes its deletion.
#[test]
fn ged020_dependencies_are_deleted_by_keys() {
    let given = || {
        plan(
            vec![task("a", 2, 5), task("b", 2, 5), task("c", 16, 19)],
            vec![link("a-c", "a", "c"), link("b-c", "b", "c")],
        )
    };
    let delete = |start: Key, downs: usize| {
        let mut rt = at_rows(editing(given()), "c");
        press(&mut rt, start);
        assert!(proposed(&rt).is_empty(), "nothing before Enter");
        keys(&mut rt, &vec![Key::Down; downs]);
        press(&mut rt, Key::Enter);
        match the_proposal(&rt).change {
            PlanChange::Unlink(link) => link,
            other => panic!("no deletion: {other:?}"),
        }
    };
    let first = delete(Key::Delete, 0);
    let second = delete(Key::Backspace, 1);
    assert_ne!(first.id(), second.id());
    for one in [first, second] {
        assert!(given().dependencies().contains(&one));
    }
    let mut rt = at_rows(editing(pair()), "a");
    press(&mut rt, Key::Delete);
    assert!(says(&mut rt, "[[no_links]]"));
}

/// Tries every other task as the second one of a dependency from `from`. Gives what was announced
/// and the ends of what was proposed.
fn tries(setup: &dyn Fn() -> Window, others: usize) -> (Vec<String>, Vec<String>) {
    let (mut heard, mut ends) = (Vec::new(), Vec::new());
    for downs in 0..others {
        let mut rt = setup();
        rt.state.events.clear();
        hush(&mut rt);
        letter(&mut rt, "l");
        heard.push(announced(&mut rt));
        for _ in 0..downs {
            press(&mut rt, Key::Down);
            heard.push(announced(&mut rt));
        }
        press(&mut rt, Key::Enter);
        heard.push(announced(&mut rt));
        for proposal in proposed(&rt) {
            if let PlanChange::Link(link) = proposal.change {
                ends.push(link.to().to_string());
            }
        }
    }
    let lines = heard.iter().flat_map(|text| text.lines());
    (lines.map(ToOwned::to_owned).collect(), ends)
}

/// `GED-024`, J3.2: `a`, `b` and `c` follow each other; a dependency from `c` to either of the
/// others closes a cycle. The message names its tasks, and nothing is proposed.
#[test]
fn ged024_a_cycle_is_refused_and_names_its_tasks() {
    let setup = || {
        let given = plan(
            vec![task("a", 2, 5), task("b", 9, 12), task("c", 16, 19)],
            vec![link("a-b", "a", "b"), link("b-c", "b", "c")],
        );
        at_rows(editing(given), "c")
    };
    let (heard, ends) = tries(&setup, 2);
    assert!(ends.is_empty(), "{ends:?}");
    let full = heard.iter().find(|line| {
        line.contains("[[no_cycle]]")
            && ["a", "b", "c"]
                .iter()
                .all(|name| line.contains(&title(name)))
    });
    assert!(full.is_some(), "{heard:?}");
}

/// `GED-024`: open proposals count. `d` to `a` and `b` to `c` exist and `a` to `b` is proposed: now
/// `c` to `d` closes the ring of four, before it did not.
#[test]
fn ged024_open_proposals_count_for_a_cycle() {
    let base = || {
        plan(
            ["a", "b", "c", "d"].map(|name| task(name, 2, 5)).to_vec(),
            vec![link("d-a", "d", "a"), link("b-c", "b", "c")],
        )
    };
    let (_, ends) = tries(&|| at_rows(editing(base()), "c"), 3);
    assert!(ends.contains(&"d".to_owned()), "{ends:?}");
    let with_open = || {
        for downs in 0..3 {
            let mut rt = at_rows(editing(base()), "a");
            letter(&mut rt, "l");
            keys(&mut rt, &vec![Key::Down; downs]);
            press(&mut rt, Key::Enter);
            if proposed(&rt).len() == 1 && linked(&rt).to() == &id("b") {
                choose(&mut rt, "c");
                return rt;
            }
        }
        panic!("the dependency from a to b is possible")
    };
    let (_, ends) = tries(&with_open, 3);
    assert!(ends.is_empty(), "{ends:?}");
}

/// `GED-011`, J3.1: what is not possible proposes nothing and says why.
#[test]
fn ged011_impossible_actions_say_why() {
    let cases = [
        ("one", vec!["m", "s", "e", "p"], "[[no_summary]]"),
        ("sell", vec!["m", "s", "e", "p"], "[[no_locked]]"),
        ("fair", vec!["s", "e", "p"], "[[no_milestone]]"),
        ("open", vec!["m", "s", "e"], "[[no_dates]]"),
    ];
    let given = || {
        let mut tasks = tree().tasks().to_vec();
        tasks.push(Task::group(id("open"), title("open")));
        let mut given = editing(plan(tasks, vec![]));
        given.locked = ids(&["sell"]);
        given
    };
    for (name, signs, why) in cases {
        for sign in signs {
            let mut rt = at_rows(given(), name);
            letter(&mut rt, sign);
            assert!(says(&mut rt, why), "{sign} on {name}: {why}");
            keys(&mut rt, &[Key::Right, Key::Enter]);
            assert!(proposed(&rt).is_empty(), "{sign} on {name}");
        }
    }
    let mut rt = at_rows(given(), "fair");
    letter(&mut rt, "m");
    keys(&mut rt, &[Key::Right, Key::Enter]);
    assert_eq!(new_time(&rt, "fair"), days(26, 26), "a milestone moves");
    let mut rt = at_rows(given(), "open");
    letter(&mut rt, "p");
    keys(&mut rt, &[Key::Right, Key::Enter]);
    assert_eq!(proposed(&rt).len(), 1, "progress without a time");
    let mut rt = at_rows(given(), "open");
    letter(&mut rt, "l");
    press(&mut rt, Key::Enter);
    assert_eq!(proposed(&rt).len(), 1, "a dependency without a time");
}

/// `GED-011`: no dependency that ends at a locked task is created or deleted; one that begins there
/// is possible.
#[test]
fn ged011_a_lock_protects_the_dependencies_that_end_there() {
    let given = |links| {
        let mut given = editing(plan(vec![task("a", 2, 5), task("b", 9, 12)], links));
        given.locked = ids(&["b"]);
        given
    };
    let mut rt = at_rows(given(vec![]), "a");
    letter(&mut rt, "l");
    press(&mut rt, Key::Enter);
    assert!(proposed(&rt).is_empty());
    assert!(says(&mut rt, "[[no_locked]]"));
    let mut rt = at_rows(given(vec![link("a-b", "a", "b")]), "a");
    keys(&mut rt, &[Key::Delete, Key::Enter]);
    assert!(proposed(&rt).is_empty());
    let mut rt = at_rows(given(vec![]), "b");
    letter(&mut rt, "l");
    press(&mut rt, Key::Enter);
    assert_eq!(linked(&rt).to(), &id("a"));
}

/// `GED-030`, J3.1: a task with an open proposal cannot be changed again and says why.
#[test]
fn ged030_a_pending_task_waits_for_the_answer() {
    let mut rt = at_rows(editing(pair()), "a");
    letter(&mut rt, "m");
    keys(&mut rt, &[Key::Right, Key::Enter]);
    for sign in ["m", "s", "e", "p"] {
        letter(&mut rt, sign);
        assert!(says(&mut rt, "[[no_waiting]]"), "{sign}");
        keys(&mut rt, &[Key::Right, Key::Enter, Key::Escape]);
    }
    assert_eq!(proposed(&rt).len(), 1);
}

/// `GED-032`, `GED-033`, J4.1: the reason of the host stands with the task in a live element; the
/// plan is as before. Dismiss removes it, and a second answer is stale and changes nothing.
#[test]
fn ged032_a_rejection_shows_the_reason_of_the_host() {
    let mut rt = at_rows(editing(pair()), "a");
    let reject = |rt: &mut Window, reason: &str| {
        rt.state.events.clear();
        letter(rt, "m");
        keys(rt, &[Key::Right, Key::Enter]);
        let number = the_proposal(rt).number;
        assert!(
            !there(rt, "plan/notice"),
            "the action took the old one away"
        );
        hush(rt);
        let answer = rt.state.gantt.reject(number, reason);
        assert_eq!(answer, Applied::Accepted);
        settle(rt);
        number
    };
    let number = reject(&mut rt, "The crane is taken");
    assert!(there(&rt, "plan/notice"));
    assert!(announced(&mut rt).contains("The crane is taken"));
    assert!(says(&mut rt, "The crane is taken"));
    assert!(!words_of(&rt, &row_key("a")).contains("[[pending]]"));
    let plan = rt.state.gantt.plan();
    assert_eq!(plan.task(&id("a")).unwrap().timing(), Some(days(2, 5)));
    assert_eq!(rt.state.gantt.reject(number, "Twice"), Applied::Stale);
    assert_eq!(rt.state.gantt.accept(number), Applied::Stale);
    assert_eq!(rt.state.gantt.accept(number + 100), Applied::Stale);
    settle(&mut rt);
    assert!(!says(&mut rt, "Twice"));
    assert!(says(&mut rt, "The crane is taken"));
    // The message stands while the next action starts, which takes it away.
    reject(&mut rt, "The crane is late");
    assert!(!says(&mut rt, "The crane is taken"));
    click(&mut rt, "plan/notice/dismiss");
    assert!(!there(&rt, "plan/notice"));
    crate::common::focus(&mut rt, crate::gantt_host::GRID);
    reject(&mut rt, "The crane is broken");
    press(&mut rt, Key::Escape);
    assert!(!there(&rt, "plan/notice"), "Escape dismisses it");
}

/// `GED-032`: a second rejection replaces the message of the first one.
#[test]
fn ged032_a_second_rejection_replaces_the_first() {
    let mut rt = at_rows(editing(pair()), "a");
    for name in ["a", "b"] {
        choose(&mut rt, name);
        letter(&mut rt, "m");
        keys(&mut rt, &[Key::Right, Key::Enter]);
    }
    let open: Vec<u64> = rt
        .state
        .gantt
        .proposals()
        .iter()
        .map(|p| p.number)
        .collect();
    assert_eq!(open.len(), 2);
    for (number, reason) in open.into_iter().zip(["First reason", "Second reason"]) {
        assert_eq!(rt.state.gantt.reject(number, reason), Applied::Accepted);
        settle(&mut rt);
        assert!(says(&mut rt, reason));
    }
    assert!(!says(&mut rt, "First reason"));
}

/// `GNT-014`, `GED-031`: an edit that the host accepted changes the plan and not the baseline. `a`
/// goes a day later, from 2 to 3 March; planned are still 2 to 4 March.
#[test]
fn gnt014_an_accepted_edit_leaves_the_baseline() {
    let planned = Planned::days(id("a"), march(2), march(5));
    let baseline = Baseline::new("First plan", vec![planned]).unwrap();
    let mut given = editing(pair());
    given.gantt.set_baseline(Some(baseline.clone()));
    let mut rt = at_rows(given, "a");
    letter(&mut rt, "m");
    keys(&mut rt, &[Key::Right, Key::Enter]);
    let proposal = the_proposal(&rt);
    agree(&mut rt, proposal.number, &proposal.change);
    let now = rt.state.gantt.plan().task(&id("a")).unwrap().timing();
    assert_eq!(now, Some(days(3, 6)));
    assert_eq!(rt.state.gantt.baseline(), Some(&baseline));
    let words = words_of(&rt, &row_key("a"));
    for part in ["First plan", "2 Mar 2026", "4 Mar 2026", "3 Mar 2026"] {
        assert!(words.contains(part), "{part} in {words}");
    }
}
