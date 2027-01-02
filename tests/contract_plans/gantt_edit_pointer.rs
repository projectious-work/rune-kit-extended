//! `gantt-editing@v3`: the same actions by pointer, by buttons without a drag and by touch.
//!
//! At the level Week a day is 12 points wide. The grips stand outside the bar of the current task
//! and are at least 24 points wide, the handles for new dependencies beyond them.

use rune_kit_extended::model::plan::{
    Dependency, DependencyKind, Grip, Grips, Kind, Plan, PlanChange,
};
use rune_kit_extended::rune::Key;
use rune_kit_extended::view::messages::Messages;

use crate::common::{
    choose_item, drag, focus, hold, id, letter, link, plan, press_at, release, says, task, there,
};
use crate::gantt_host::{
    GRID, WIDE, Window, choose, days, editing, new_time, open, previewing, proposed, spot,
    the_proposal, tree,
};
use crate::support::{click, press, rect, settle, swipe};

/// `a` of ten days, 120 points wide and done to 40 %, and two tasks far behind it.
fn three() -> Plan {
    plan(
        vec![
            task("a", 9, 19).progress(0.4),
            task("b", 30, 38),
            task("c", 30, 38),
        ],
        vec![],
    )
}

fn chosen(plan: Plan, name: &str) -> Window {
    let mut rt = open(editing(plan), WIDE);
    choose(&mut rt, name);
    rt
}

fn beside((x, y): (f32, f32), by: f32) -> (f32, f32) {
    (x + by, y)
}

/// `GED-040`: for a bar from 100 to 220 and grips of 24 points: start and end lie outside, the
/// handles beyond them, progress at 100 + 0.4 · 120 = 148; the rest of the bar moves it.
#[test]
fn ged040_grips_lie_outside_the_bar_and_handles_beyond() {
    let grips = Grips::new([100.0, 220.0], 0.4, Kind::Task, 24.0);
    let places = [
        (88.0, Grip::Start),
        (232.0, Grip::End),
        (148.0, Grip::Progress),
        (110.0, Grip::Move),
        (200.0, Grip::Move),
        (64.0, Grip::LinkStart),
        (256.0, Grip::LinkEnd),
    ];
    for (x, want) in places {
        assert_eq!(grips.at(x), Some(want), "at {x}");
    }
    assert_eq!(grips.at(0.0), None);
    assert_eq!(grips.at(320.0), None);
}

/// `GED-040`: every grip is as wide as asked for, also the part that moves of a bar of 4 points;
/// progress has a grip from four grips on, and a bar narrower than three is free of grips.
#[test]
fn ged040_grips_are_wide_enough_and_leave_narrow_bars_free() {
    for size in [24.0_f32, 44.0] {
        let wide = 4.0 * size;
        for width in [4.0, size, 3.0 * size - 1.0, wide - 1.0, wide, 300.0] {
            let grips = Grips::new([500.0, 500.0 + width], 0.5, Kind::Task, size);
            let steps = (0..4_000).map(|step| 200.0 + step as f32 / 4.0);
            let found: Vec<Grip> = steps.clone().filter_map(|x| grips.at(x)).collect();
            let wide_of =
                |grip: Grip| found.iter().filter(|one| **one == grip).count() as f32 / 4.0;
            for grip in [
                Grip::Start,
                Grip::End,
                Grip::LinkStart,
                Grip::LinkEnd,
                Grip::Move,
            ] {
                assert!(wide_of(grip) >= size - 0.5, "{grip:?} of {width} at {size}");
            }
            let progress = wide_of(Grip::Progress);
            assert_eq!(progress > 0.0, width >= wide, "{width} at {size}");
            if progress > 0.0 {
                assert!(progress >= size - 0.5);
            }
            if width < 3.0 * size {
                for part in [0.1, 0.5, 0.9] {
                    assert_eq!(grips.at(500.0 + part * width), Some(Grip::Move));
                }
            }
        }
    }
}

/// `GED-020`, `GED-021`, `GED-023`, J2.1: dragging the bar by 24 points moves the task by two days:
/// a preview meanwhile, one proposal at the end.
#[test]
fn ged020_dragging_the_bar_moves_the_task() {
    let mut rt = chosen(three(), "a");
    let from = spot(&rt, "a", 17.5);
    hold(&mut rt, from, beside(from, 24.0));
    assert!(previewing(&rt));
    assert!(says(&mut rt, "11 Mar"), "the preview says the new start");
    assert!(proposed(&rt).is_empty(), "nothing before the end");
    release(&mut rt, beside(from, 24.0));
    assert_eq!(new_time(&rt, "a"), days(11, 21));
    assert!(!previewing(&rt));
}

/// `GED-020`, `GED-040`, J2.1: the grips of start, end and progress. The start stands 12 points
/// before the bar, the end 12 behind it, progress at 40 %, which is the 13th; 24 points are two
/// days or 20 % of the bar.
#[test]
fn ged040_the_grips_change_start_end_and_progress() {
    let mut rt = chosen(three(), "a");
    let from = beside(spot(&rt, "a", 9.0), -12.0);
    drag(&mut rt, from, beside(from, 24.0));
    assert_eq!(new_time(&rt, "a"), days(11, 19));
    let mut rt = chosen(three(), "a");
    let from = beside(spot(&rt, "a", 19.0), 12.0);
    drag(&mut rt, from, beside(from, 24.0));
    assert_eq!(new_time(&rt, "a"), days(9, 21));
    let mut rt = chosen(three(), "a");
    let from = spot(&rt, "a", 13.0);
    drag(&mut rt, from, beside(from, 24.0));
    let PlanChange::Progress { after, .. } = the_proposal(&rt).change else {
        panic!("a new progress")
    };
    assert!((after - 0.6).abs() < 1e-9, "{after}");
}

/// `GED-020`, `GED-041`, J2.2: a handle is dragged to the start or end of another bar; the two ends
/// give each of the four types.
#[test]
fn ged041_the_two_ends_give_the_type() {
    let cases = [
        (true, true, DependencyKind::FinishToStart),
        (false, true, DependencyKind::StartToStart),
        (true, false, DependencyKind::FinishToFinish),
        (false, false, DependencyKind::StartToFinish),
    ];
    for (from_end, to_start, kind) in cases {
        let mut rt = chosen(three(), "a");
        let from = if from_end {
            beside(spot(&rt, "a", 19.0), 36.0)
        } else {
            beside(spot(&rt, "a", 9.0), -36.0)
        };
        let to = spot(&rt, "b", if to_start { 30.5 } else { 37.5 });
        drag(&mut rt, from, to);
        let PlanChange::Link(new) = the_proposal(&rt).change else {
            panic!("a new dependency")
        };
        assert_eq!((new.from(), new.to()), (&id("a"), &id("b")));
        assert_eq!(new.dependency_kind(), kind);
    }
}

/// `GED-024`: a handle dropped on its own task or on a task that the current one waits for is
/// refused with a message; one dropped on empty ground proposes nothing.
#[test]
fn ged024_a_drop_that_is_not_possible_is_refused() {
    let given = || {
        plan(
            vec![task("a", 9, 19), task("b", 30, 38)],
            vec![link("b-a", "b", "a")],
        )
    };
    let end = |rt: &Window| beside(spot(rt, "a", 19.0), 36.0);
    let mut rt = chosen(given(), "a");
    let (from, to) = (end(&rt), spot(&rt, "a", 11.0));
    drag(&mut rt, from, to);
    assert!(proposed(&rt).is_empty());
    assert!(says(&mut rt, "[[no_self]]"));
    let mut rt = chosen(given(), "a");
    let (from, to) = (end(&rt), spot(&rt, "b", 30.5));
    drag(&mut rt, from, to);
    assert!(proposed(&rt).is_empty());
    assert!(says(&mut rt, "[[no_cycle]]"));
    let mut rt = chosen(given(), "a");
    let (from, to) = (end(&rt), spot(&rt, "b", 50.0));
    drag(&mut rt, from, to);
    assert!(proposed(&rt).is_empty());
}

/// `GED-041`, J2.2: a press on the line of a dependency offers to delete it, and applying proposes
/// that. The line leaves `a` at its end in the middle of its row; half way to `b` only it is there.
#[test]
fn ged041_a_press_on_a_line_offers_to_delete_it() {
    let given = plan(
        vec![task("a", 9, 12), task("b", 30, 38), task("c", 2, 5)],
        vec![link("a-b", "a", "b")],
    );
    let want: Dependency = given.dependencies()[0].clone();
    let mut rt = chosen(given, "c");
    let line = spot(&rt, "a", 21.0);
    press_at(&mut rt, line);
    assert!(there(&rt, "plan/toolbar/apply"), "it is offered");
    assert!(proposed(&rt).is_empty());
    click(&mut rt, "plan/toolbar/apply");
    assert_eq!(the_proposal(&rt).change, PlanChange::Unlink(want));
}

/// `GED-022`, `GED-023`, J2.3: a cancelled gesture, Escape during a drag and a drag back to where it
/// began propose nothing and leave no preview.
#[test]
fn ged022_a_cancelled_gesture_proposes_nothing() {
    for way in ["cancel", "escape", "back"] {
        let mut rt = chosen(three(), "a");
        let from = spot(&rt, "a", 17.5);
        let to = beside(from, 48.0);
        hold(&mut rt, from, to);
        assert!(previewing(&rt));
        match way {
            "cancel" => rt.cancel_pointer(),
            "escape" => press(&mut rt, Key::Escape),
            _ => {
                rt.pointer_move(from.0, from.1);
                release(&mut rt, from);
            }
        }
        settle(&mut rt);
        assert!(!previewing(&rt), "{way}");
        if way == "escape" {
            release(&mut rt, to);
        }
        assert!(proposed(&rt).is_empty(), "{way}");
    }
}

/// `GED-020`, J2.3: each action by buttons alone.
#[test]
fn ged020_everything_works_without_a_drag() {
    let words = Messages::default();
    let apply = |rt: &mut Window, buttons: &[&str]| {
        for button in buttons {
            click(rt, &format!("plan/toolbar/{button}"));
        }
        click(rt, "plan/toolbar/apply");
    };
    let mut rt = chosen(three(), "a");
    click(&mut rt, "plan/edit/item/move");
    apply(&mut rt, &["more", "more", "less"]);
    assert_eq!(new_time(&rt, "a"), days(10, 20));

    for (label, want) in [
        (&words.gantt_change_start, days(10, 19)),
        (&words.gantt_change_end, days(9, 20)),
    ] {
        let mut rt = chosen(three(), "a");
        click(&mut rt, "plan/edit/more");
        choose_item(&mut rt, label);
        apply(&mut rt, &["more"]);
        assert_eq!(new_time(&rt, "a"), want, "{label}");
    }

    let mut rt = chosen(three(), "a");
    click(&mut rt, "plan/edit/item/progress");
    apply(&mut rt, &["more"]);
    let PlanChange::Progress { after, .. } = the_proposal(&rt).change else {
        panic!("a new progress")
    };
    assert!((after - 0.45).abs() < 1e-9);

    let created = |buttons: &[&str]| {
        let mut rt = chosen(three(), "a");
        click(&mut rt, "plan/edit/item/link");
        apply(&mut rt, buttons);
        match the_proposal(&rt).change {
            PlanChange::Link(link) => link,
            other => panic!("a new dependency: {other:?}"),
        }
    };
    let (first, next, typed) = (created(&[]), created(&["next"]), created(&["type"]));
    assert_ne!(first.to(), next.to());
    assert_eq!(created(&["next", "previous"]).to(), first.to());
    assert_ne!(first.dependency_kind(), typed.dependency_kind());

    let mut rt = chosen(tree(), "glue");
    click(&mut rt, "plan/edit/more");
    choose_item(&mut rt, &words.gantt_unlink);
    apply(&mut rt, &[]);
    assert!(matches!(the_proposal(&rt).change, PlanChange::Unlink(_)));
}

/// `GED-042`, J2.4: in a page that scrolls, dragging the bar of the current task moves the task and
/// not the page, by mouse and by finger.
#[test]
fn ged042_an_editing_drag_does_not_scroll_the_page() {
    for touch in [false, true] {
        let mut given = editing(three());
        given.page = true;
        let mut rt = open(given, WIDE);
        rt.set_touch_controls(touch);
        settle(&mut rt);
        choose(&mut rt, "a");
        let top = rect(&rt, GRID)[1];
        let from = spot(&rt, "a", 17.5);
        let to = (from.0 + 24.0, from.1 - 30.0);
        if touch {
            swipe(&mut rt, from, to, 1.0);
        } else {
            drag(&mut rt, from, to);
        }
        assert!((rect(&rt, GRID)[1] - top).abs() < 0.5, "the page stays");
        assert_eq!(new_time(&rt, "a"), days(11, 21), "touch: {touch}");
    }
}

/// `GED-030`, `GED-040`: a pending task has no preview by pointer either.
#[test]
fn ged030_a_pending_task_is_not_dragged() {
    let mut rt = chosen(three(), "a");
    focus(&mut rt, GRID);
    letter(&mut rt, "m");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    let from = spot(&rt, "a", 17.5);
    drag(&mut rt, from, beside(from, 48.0));
    assert_eq!(proposed(&rt).len(), 1, "only the first one");
}
