//! `gantt-editing@v3`: the changes of a plan, their way back and their checks.

use rune_kit_extended::model::base::{Edit, Id, Received, Shared};
use rune_kit_extended::model::plan::{
    Assignment, Branch, Constraint, ConstraintKind, Dependency, Part, Parts, Plan, PlanChange,
    Resource, Task, Timing, TreePlace, shift,
};
use rune_kit_extended::model::time::{DAY_MS, Zone};

use crate::common::{HOUR_MS, berlin, id, ids, instant, link, march, plan, task, title};

fn days(from: i64, to: i64) -> Timing {
    Timing::Days {
        start: march(from),
        end: march(to),
    }
}

fn times(from: &str, to: &str) -> Timing {
    Timing::Times {
        start: instant(from),
        end: instant(to),
    }
}

fn place(parent: Option<&str>, before: Option<&str>) -> TreePlace {
    TreePlace {
        parent: parent.map(id),
        before: before.map(id),
    }
}

fn time(name: &str, before: Timing, after: Timing) -> PlanChange {
    PlanChange::Time {
        task: id(name),
        before,
        after,
    }
}

/// A phase with two tasks and a phase within it, then two tasks and a milestone beside it.
fn tree() -> Plan {
    plan(
        vec![
            Task::group(id("one"), title("one")),
            task("draw", 2, 5).parent(id("one")),
            Task::group(id("inner"), title("inner")).parent(id("one")),
            task("glue", 5, 9).parent(id("inner")),
            task("sell", 9, 12),
            Task::milestone(id("fair"), title("fair"), march(12)),
        ],
        vec![
            link("d-g", "draw", "glue"),
            link("g-s", "glue", "sell"),
            link("s-f", "sell", "fair"),
        ],
    )
}

/// The identities in the order of the tree.
fn order(plan: &Plan) -> Vec<String> {
    let all = plan.order().iter();
    all.map(|at| plan.tasks()[*at].id().to_string()).collect()
}

/// Tasks in the order of the tree and dependencies by identity: the contract asks for the same
/// places, not for the same positions in memory.
fn facts(plan: &Plan) -> (Vec<Task>, Vec<Dependency>) {
    let tasks = plan.order().iter().map(|at| plan.tasks()[*at].clone());
    let mut links = plan.dependencies().to_vec();
    links.sort_by(|a, b| a.id().cmp(b.id()));
    (tasks.collect(), links)
}

/// Checks that a change gives a plan and that its inverse gives the one from before.
fn there_and_back(from: &Plan, change: &PlanChange) -> Plan {
    let kept = from.clone();
    let next = from.applied(change).unwrap();
    assert_eq!(facts(from), facts(&kept), "the old plan stays");
    assert_ne!(facts(&next), facts(from), "{change:?} changes something");
    let back = next.applied(&change.inverse()).unwrap();
    assert_eq!(facts(&back), facts(from), "{change:?}");
    assert_eq!(&change.inverse().inverse(), change);
    next
}

/// `GED-001`, `GED-002`, J1.2: time, progress and dependencies change and come back; a change names
/// its task or both ends.
#[test]
fn ged002_every_change_has_a_way_back() {
    let base = tree();
    let moved = there_and_back(&base, &time("draw", days(2, 5), days(4, 7)));
    assert_eq!(
        moved.task(&id("draw")).unwrap().timing(),
        Some(days(4, 7)),
        "the new value"
    );
    assert_eq!(moved.task(&id("glue")), base.task(&id("glue")));
    let progress = PlanChange::Progress {
        task: id("draw"),
        before: 0.0,
        after: 0.35,
    };
    let done = there_and_back(&base, &progress);
    assert!((done.task(&id("draw")).unwrap().done() - 0.35).abs() < 1e-9);
    let new = link("d-s", "draw", "sell");
    let linked = there_and_back(&base, &PlanChange::Link(new.clone()));
    assert_eq!(linked.dependencies().len(), 4);
    let gone = there_and_back(&base, &PlanChange::Unlink(base.dependencies()[1].clone()));
    assert_eq!(gone.dependencies().len(), 2);
    assert_eq!(
        PlanChange::Link(new.clone()).inverse(),
        PlanChange::Unlink(new.clone())
    );
    assert_eq!(progress.tasks(), [&id("draw")]);
    assert_eq!(
        PlanChange::Link(new).tasks(),
        [&id("draw"), &id("sell")],
        "both ends"
    );
}

/// `GED-002`: a change that the checks of a plan refuse gives their error.
#[test]
fn ged002_a_change_passes_all_checks_of_the_plan() {
    let base = tree();
    let wrong = [
        (time("draw", days(2, 5), days(5, 3)), "invalid_interval"),
        (
            PlanChange::Progress {
                task: id("draw"),
                before: 0.0,
                after: 1.01,
            },
            "invalid_domain",
        ),
        (
            PlanChange::Link(link("s-d", "sell", "draw")),
            "dependency_cycle",
        ),
        (
            PlanChange::Link(link("d-g", "draw", "sell")),
            "duplicate_id",
        ),
        (
            PlanChange::Link(link("new", "draw", "nobody")),
            "unknown_id",
        ),
    ];
    for (change, code) in wrong {
        assert_eq!(
            base.applied(&change).unwrap_err().code(),
            code,
            "{change:?}"
        );
    }
}

/// `GED-003`: a timed task of three hours that is moved by a day over the change of the clock in
/// Berlin (29 March 2026, 02:00) still starts at 22:00 and still lasts three hours: 22:00 is 21:00Z
/// before and 20:00Z after the change. A task of three days stays one of three days.
#[test]
fn ged003_moving_keeps_the_duration() {
    let before = times("2026-03-28T21:00:00Z", "2026-03-29T00:00:00Z");
    let after = shift(before, Part::Move, (DAY_MS, DAY_MS), &berlin());
    assert_eq!(
        after,
        Some(times("2026-03-29T20:00:00Z", "2026-03-29T23:00:00Z"))
    );
    assert_eq!(
        shift(days(2, 5), Part::Move, (3 * DAY_MS, DAY_MS), &berlin()),
        Some(days(5, 8))
    );
    assert_eq!(
        shift(days(2, 5), Part::Move, (-DAY_MS, DAY_MS), &berlin()),
        Some(days(1, 4))
    );
}

/// `GED-003`: the pauses of a moved task keep their distance to its start.
#[test]
fn ged003_pauses_move_with_their_task() {
    let base = plan(vec![task("a", 2, 12).pauses([days(5, 7)])], vec![]);
    let next = there_and_back(&base, &time("a", days(2, 12), days(6, 16)));
    assert_eq!(next.task(&id("a")).unwrap().paused(), [days(9, 11)]);
}

/// `GED-004`: one end moves and the other stays; the task lasts at least one step, or what it had
/// if that was shorter.
#[test]
fn ged004_one_end_moves_and_a_step_is_left() {
    let zone = Zone::utc();
    let of = |part, delta: i64| shift(days(2, 5), part, (delta * DAY_MS, DAY_MS), &zone);
    assert_eq!(of(Part::End, 2), Some(days(2, 7)));
    assert_eq!(of(Part::Start, 1), Some(days(3, 5)));
    assert_eq!(of(Part::Start, -2), Some(days(0, 5)));
    assert_eq!(of(Part::End, -10), Some(days(2, 3)), "one day is left");
    assert_eq!(of(Part::Start, 10), Some(days(4, 5)), "one day is left");
    let short = times("2026-03-02T08:00:00Z", "2026-03-02T08:30:00Z");
    let less = shift(short, Part::End, (-3 * HOUR_MS, HOUR_MS), &zone);
    assert!(
        less.is_none() || less == Some(short),
        "half an hour is shorter than a step and stays: {less:?}"
    );
}

/// `GED-004`: pauses stay where they are, with one step of work before the first and behind the
/// last, or what there was. The pause is on the 5th and 6th: the task cannot start after the 4th
/// and not end before the 8th.
#[test]
fn ged004_work_is_left_around_the_pauses() {
    let zone = Zone::utc();
    let split = task("a", 2, 12).pauses([days(5, 7)]);
    let of = |part, delta: i64| split.shifted(part, (delta * DAY_MS, DAY_MS), &zone);
    assert_eq!(of(Part::Start, 20), Some(days(4, 12)));
    assert_eq!(of(Part::End, -20), Some(days(2, 8)));
    assert_eq!(of(Part::End, 1), Some(days(2, 13)));
    let moved = times("2026-03-02T08:00:00Z", "2026-03-02T12:00:00Z");
    let Timing::Times { start, end } = moved else {
        unreachable!()
    };
    let timed = Task::timed(id("t"), "t", start, end)
        .pauses([times("2026-03-02T08:30:00Z", "2026-03-02T09:00:00Z")]);
    let less = timed.shifted(Part::Start, (5 * HOUR_MS, HOUR_MS), &zone);
    assert!(
        less.is_none() || less == Some(moved),
        "the half hour before the pause stays: {less:?}"
    );
}

/// `GED-005`: `b` waits for `a`, which ends as `b` starts. Moving `a` a day later contradicts the
/// dependency, a day earlier does not; no date of `b` changes.
#[test]
fn ged005_contradicted_dependencies_are_a_fact() {
    let base = plan(
        vec![task("a", 2, 5), task("b", 5, 8), task("c", 5, 8)],
        vec![link("a-b", "a", "b"), link("b-c", "a", "c")],
    );
    let zone = Zone::utc();
    let later = time("a", days(2, 5), days(3, 6));
    assert_eq!(base.contradicted(&zone, &later), ids(&["a-b", "b-c"]));
    let earlier = time("a", days(2, 5), days(1, 4));
    assert!(base.contradicted(&zone, &earlier).is_empty());
    let one = time("b", days(5, 8), days(4, 7));
    assert_eq!(base.contradicted(&zone, &one), ids(&["a-b"]));
    let next = base.applied(&later).unwrap();
    assert_eq!(next.task(&id("b")), base.task(&id("b")));
}

/// `GED-050`: pauses with the time, the deadline and the constraint are changes with a way back,
/// also from and to none.
#[test]
fn ged050_details_are_changes() {
    let base = plan(vec![task("a", 2, 12), task("b", 2, 3)], vec![]);
    let parts = base.task(&id("a")).unwrap().parts().unwrap();
    let split = PlanChange::Pauses {
        task: id("a"),
        before: parts.clone(),
        after: parts.split(4 * DAY_MS, 2 * DAY_MS).unwrap(),
    };
    let next = there_and_back(&base, &split);
    let changed = next.task(&id("a")).unwrap();
    assert_eq!(changed.timing(), Some(days(2, 14)));
    assert_eq!(changed.paused(), [days(6, 8)]);
    let due = PlanChange::Deadline {
        task: id("a"),
        before: None,
        after: Some(march(9)),
    };
    let next = there_and_back(&base, &due);
    assert_eq!(next.task(&id("a")).unwrap().due(), Some(march(9)));
    let constraint = Constraint {
        kind: ConstraintKind::FinishOn,
        date: march(9),
    };
    let bound = PlanChange::Constraint {
        task: id("a"),
        before: None,
        after: Some(constraint),
    };
    let next = there_and_back(&base, &bound);
    let changed = next.task(&id("a")).unwrap();
    assert_eq!(changed.constrained(), Some(constraint));
    for change in [split, due, bound] {
        assert_eq!(change.tasks(), [&id("a")]);
    }
}

/// `GED-051`: the work of ten days stays at each place of a split: the pause begins behind the
/// work and everything after it moves by its length. Joining restores the task.
#[test]
fn ged051_a_split_keeps_the_work_and_joining_restores() {
    let whole = Parts {
        timing: days(2, 12),
        pauses: vec![],
    };
    assert_eq!(whole.worked_ms(), 10 * DAY_MS);
    for place in 1..10 {
        for length in [1, 3] {
            let split = whole.split(place * DAY_MS, length * DAY_MS).unwrap();
            assert_eq!(split.timing, days(2, 12 + length));
            assert_eq!(split.pauses, [days(2 + place, 2 + place + length)]);
            assert_eq!(split.worked_ms(), 10 * DAY_MS, "{place}, {length}");
            assert_eq!(
                split.worked(),
                [days(2, 2 + place), days(2 + place + length, 12 + length)]
            );
            assert_eq!(split.pause_after(place * DAY_MS), Some(0));
            assert_eq!(split.join(0), Some(whole.clone()));
        }
    }
    assert_eq!(whole.join(0), None, "no pause to take out");
}

/// `GED-051`: a second pause behind the first one shifts nothing before it; taking out the first
/// moves the second back. A split right beside a pause makes that one longer.
#[test]
fn ged051_a_split_beside_a_pause_makes_it_longer() {
    let first = Parts {
        timing: days(2, 12),
        pauses: vec![],
    }
    .split(4 * DAY_MS, 2 * DAY_MS)
    .unwrap();
    let longer = first.split(4 * DAY_MS, DAY_MS).unwrap();
    assert_eq!(longer.pauses, [days(6, 9)]);
    assert_eq!(longer.timing, days(2, 15));
    assert_eq!(longer.worked_ms(), 10 * DAY_MS);
    // Six days of work are four before the pause and two behind it, until the 10th.
    let two = first.split(6 * DAY_MS, DAY_MS).unwrap();
    assert_eq!(two.pauses, [days(6, 8), days(10, 11)]);
    assert_eq!(two.timing, days(2, 15));
    let joined = two.join(0).unwrap();
    assert_eq!(joined.pauses, [days(8, 9)]);
    assert_eq!(joined.timing, days(2, 13));
}

/// `GED-057`: the changed task and the summaries above it are named where the new values miss a
/// deadline or break a constraint, and no other task.
#[test]
fn ged057_late_and_broken_tasks_are_named() {
    let base = plan(
        vec![
            Task::group(id("top"), title("top")).deadline(march(10)),
            Task::group(id("mid"), title("mid"))
                .parent(id("top"))
                .constraint(Constraint {
                    kind: ConstraintKind::FinishNoLater,
                    date: march(20),
                }),
            task("a", 2, 5).parent(id("mid")).deadline(march(6)),
            task("other", 2, 9).deadline(march(3)),
        ],
        vec![],
    );
    let zone = Zone::utc();
    let broken = |from: i64, to: i64| {
        let mut all = base.broken_by(&zone, &time("a", days(2, 5), days(from, to)));
        all.sort();
        all
    };
    assert!(broken(3, 7).is_empty(), "its last day is the 6th");
    assert_eq!(broken(4, 8), ids(&["a"]), "a day late");
    assert_eq!(broken(8, 11), ids(&["a"]), "the 10th is the last for top");
    assert_eq!(broken(9, 12), ids(&["a", "top"]));
    assert_eq!(broken(19, 22), ids(&["a", "mid", "top"]));
}

/// `GED-070`: title, place, a new task and a deletion are changes with a way back; a task moves
/// with its parts.
#[test]
fn ged070_the_tree_changes_and_comes_back() {
    let base = tree();
    let named = PlanChange::Rename {
        task: id("sell"),
        before: title("sell"),
        after: "Ship".into(),
    };
    let next = there_and_back(&base, &named);
    assert_eq!(next.task(&id("sell")).unwrap().title(), "Ship");
    let placed = PlanChange::Place {
        task: id("inner"),
        before: base.place_of(&id("inner")).unwrap(),
        after: place(None, Some("fair")),
    };
    let next = there_and_back(&base, &placed);
    assert_eq!(
        order(&next),
        ["one", "draw", "sell", "inner", "glue", "fair"]
    );
    let glue = next.position(&id("glue")).unwrap();
    assert_eq!(next.parent_of(glue), next.position(&id("inner")));
    let added = PlanChange::Add(Box::new(Branch::new(
        task("new", 20, 22),
        place(Some("one"), Some("inner")),
    )));
    let next = there_and_back(&base, &added);
    assert_eq!(
        order(&next),
        ["one", "draw", "new", "inner", "glue", "sell", "fair"]
    );
    assert_eq!(added.tasks(), [&id("new")]);
}

/// `GED-071`: the places one step up, down, deeper (the last part of the task above) and higher
/// (right behind its parent), or none.
#[test]
fn ged071_the_plan_gives_the_neighboring_places() {
    let base = tree();
    let of = |name: &str| {
        let name = id(name);
        [
            base.place_of(&name),
            base.place_earlier(&name),
            base.place_later(&name),
            base.place_deeper(&name),
            base.place_higher(&name),
        ]
    };
    assert_eq!(
        of("one"),
        [
            Some(place(None, Some("sell"))),
            None,
            Some(place(None, Some("fair"))),
            None,
            None
        ]
    );
    assert_eq!(
        of("draw"),
        [
            Some(place(Some("one"), Some("inner"))),
            None,
            Some(place(Some("one"), None)),
            None,
            Some(place(None, Some("sell")))
        ]
    );
    assert_eq!(
        of("inner"),
        [
            Some(place(Some("one"), None)),
            Some(place(Some("one"), Some("draw"))),
            None,
            Some(place(Some("draw"), None)),
            Some(place(None, Some("sell")))
        ]
    );
    assert_eq!(
        of("fair"),
        [
            Some(place(None, None)),
            Some(place(None, Some("sell"))),
            None,
            Some(place(Some("sell"), None)),
            None
        ]
    );
    assert_eq!(of("nobody"), [None, None, None, None, None]);
}

/// `GED-072`, J6.3: deleting a phase names its parts and the dependencies and assignments of all
/// of them; the inverse brings everything back to its place.
#[test]
fn ged072_a_deletion_names_all_that_goes_and_brings_it_back() {
    let base = tree()
        .with_resources(
            vec![Resource::new(id("ann"), "Ann", 480)],
            vec![
                Assignment::work(id("a1"), id("glue"), id("ann"), 480),
                Assignment::work(id("a2"), id("sell"), id("ann"), 480),
            ],
        )
        .unwrap();
    let branch = base.branch_of(&id("one")).unwrap();
    assert_eq!(branch.root().unwrap().id(), &id("one"));
    assert_eq!(branch.place, place(None, Some("sell")));
    let sorted = |mut all: Vec<Id>| {
        all.sort();
        all
    };
    let tasks = branch.tasks.iter().map(|one| one.id().clone()).collect();
    assert_eq!(sorted(tasks), ids(&["draw", "glue", "inner", "one"]));
    let links = branch.dependencies.iter().map(|one| one.id().clone());
    assert_eq!(sorted(links.collect()), ids(&["d-g", "g-s"]));
    let work: Vec<Id> = branch
        .assignments
        .iter()
        .map(|one| one.id().clone())
        .collect();
    assert_eq!(work, ids(&["a1"]));
    let change = PlanChange::Remove(Box::new(branch));
    assert_eq!(change.tasks().len(), 4, "all tasks of the branch");
    let next = there_and_back(&base, &change);
    assert_eq!(order(&next), ["sell", "fair"]);
    assert_eq!(next.dependencies().len(), 1);
    assert_eq!(next.assignments().len(), 1);
    let back = next.applied(&change.inverse()).unwrap();
    let mut work: Vec<Id> = back
        .assignments()
        .iter()
        .map(|one| one.id().clone())
        .collect();
    work.sort();
    assert_eq!(work, ids(&["a1", "a2"]));
    let inner = base.branch_of(&id("inner")).unwrap();
    let next = there_and_back(&base, &PlanChange::Remove(Box::new(inner)));
    assert_eq!(order(&next), ["one", "draw", "sell", "fair"]);
    assert!(base.branch_of(&id("nobody")).is_none());
}

/// `GED-073`: an identity that exists, a place within the task itself and one below an unknown task
/// are errors; a next task that is gone counts as none.
#[test]
fn ged073_impossible_places_are_errors() {
    let base = tree();
    let to = |name: &str, after: TreePlace| PlanChange::Place {
        task: id(name),
        before: base.place_of(&id(name)).unwrap(),
        after,
    };
    let add =
        |name: &str, at: TreePlace| PlanChange::Add(Box::new(Branch::new(task(name, 2, 3), at)));
    let wrong = [
        add("sell", place(None, None)),
        add("new", place(Some("nobody"), None)),
        to("one", place(Some("one"), None)),
        to("one", place(Some("inner"), None)),
        to("one", place(Some("nobody"), None)),
    ];
    for change in wrong {
        assert!(base.applied(&change).is_err(), "{change:?}");
    }
    assert!(!base.can_place(&id("one"), &place(Some("inner"), None)));
    assert!(!base.can_place(&id("one"), &place(Some("nobody"), None)));
    assert!(base.can_place(&id("sell"), &place(Some("inner"), None)));
    let next = base
        .applied(&to("draw", place(Some("one"), Some("gone"))))
        .unwrap();
    assert_eq!(
        order(&next),
        ["one", "inner", "glue", "draw", "sell", "fair"]
    );
}

/// `GED-074`: placing or creating an early task below `top` makes `top` begin on the 2nd, before
/// `before` ends, and a late one makes it miss its deadline.
#[test]
fn ged074_a_new_place_names_what_it_contradicts_and_breaks() {
    let base = plan(
        vec![
            task("before", 2, 9),
            Task::group(id("top"), title("top")).deadline(march(15)),
            task("part", 9, 12).parent(id("top")),
            task("early", 2, 4),
            task("late", 20, 22),
        ],
        vec![link("b-t", "before", "top")],
    );
    let zone = Zone::utc();
    let below = place(Some("top"), None);
    let moved = |name: &str| PlanChange::Place {
        task: id(name),
        before: base.place_of(&id(name)).unwrap(),
        after: below.clone(),
    };
    let added = |from: i64, to: i64| {
        PlanChange::Add(Box::new(Branch::new(task("new", from, to), below.clone())))
    };
    for change in [moved("early"), added(2, 4)] {
        assert_eq!(base.contradicted(&zone, &change), ids(&["b-t"]));
        assert!(base.broken_by(&zone, &change).is_empty(), "{change:?}");
    }
    for change in [moved("late"), added(20, 22)] {
        assert!(base.contradicted(&zone, &change).is_empty(), "{change:?}");
        assert_eq!(base.broken_by(&zone, &change), ids(&["top"]));
    }
}

type Window = Shared<Plan>;

/// Hands every message of these windows to both of them, in the order of the windows.
fn exchange(first: &mut Window, second: &mut Window) {
    let sent = [first.outgoing(), second.outgoing()];
    for message in sent.into_iter().flatten() {
        for window in [&mut *first, &mut *second] {
            let got = window.receive(message.clone());
            assert!(
                matches!(got, Received::Own | Received::Others(_)),
                "the message is taken"
            );
        }
    }
    assert_eq!(first.data().tasks(), second.data().tasks());
    assert_eq!(order(first.data()), order(second.data()));
}

/// `GED-075`: while one person deletes a phase or puts a task elsewhere, another one renames and
/// moves the task. Taking the change of the tree back leaves what the other one did.
#[test]
fn ged075_taking_back_a_change_of_the_tree_keeps_the_changes_of_others() {
    let base = tree();
    let removed = PlanChange::Remove(Box::new(base.branch_of(&id("one")).unwrap()));
    let placed = PlanChange::Place {
        task: id("draw"),
        before: base.place_of(&id("draw")).unwrap(),
        after: place(None, Some("fair")),
    };
    for (mine, other_first) in [
        (removed.clone(), true),
        (removed, false),
        (placed.clone(), true),
        (placed, false),
    ] {
        let mut me = Shared::new(id("me"), base.clone());
        let mut other = Shared::join(id("other"), me.snapshot());
        assert!(me.change(Edit::Change(mine.clone()), false));
        let named = PlanChange::Rename {
            task: id("draw"),
            before: title("draw"),
            after: "Sketch".into(),
        };
        assert!(other.change(Edit::Change(named), false));
        assert!(other.change(Edit::Change(time("draw", days(2, 5), days(3, 6))), false));
        for _ in 0..3 {
            if other_first {
                exchange(&mut other, &mut me);
            } else {
                exchange(&mut me, &mut other);
            }
        }
        assert!(!me.undo().is_empty(), "there is something to take back");
        exchange(&mut me, &mut other);
        let draw = me.data().task(&id("draw")).unwrap();
        assert_eq!(draw.title(), "Sketch", "{mine:?}");
        assert_eq!(draw.timing(), Some(days(3, 6)), "{mine:?}");
        assert_eq!(order(me.data()), order(&base), "the tree is back");
    }
}
