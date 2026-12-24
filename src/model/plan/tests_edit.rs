use super::{
    Dependency, DependencyKind, Grip, Grips, Kind, Part, Plan, PlanChange, Task, Timing, shift,
};
use crate::model::base::{Id, ModelError};
use crate::model::time::{DAY_MS, Date, Instant, Zone};

const HOUR: i64 = 3_600_000;

fn id(text: &str) -> Id {
    Id::new(text)
}

fn date(text: &str) -> Date {
    Date::parse(text).unwrap()
}

fn days(start: &str, end: &str) -> Timing {
    Timing::Days {
        start: date(start),
        end: date(end),
    }
}

fn times(start: &str, end: &str) -> Timing {
    Timing::Times {
        start: Instant::parse(start).unwrap(),
        end: Instant::parse(end).unwrap(),
    }
}

fn plan() -> Plan {
    let task = |name: &str, from: &str, to: &str| {
        Task::days(id(name), name, date(from), date(to)).parent(id("p"))
    };
    let tasks = vec![
        Task::group(id("p"), "p"),
        task("a", "2026-03-02", "2026-03-05"),
        task("b", "2026-03-05", "2026-03-07"),
        task("c", "2026-03-09", "2026-03-10"),
    ];
    let links = vec![
        Dependency::new(id("ab"), id("a"), id("b")),
        Dependency::new(id("bc"), id("b"), id("c")),
    ];
    Plan::new(tasks, links).unwrap()
}

#[test]
fn ged004_a_task_of_days_keeps_one_day_and_a_milestone_only_moves() {
    let zone = Zone::utc();
    let by = |timing, part, n: i64| shift(timing, part, (n * DAY_MS, DAY_MS), &zone);
    let task = days("2026-03-02", "2026-03-05");
    assert_eq!(
        by(task, Part::Move, 2),
        Some(days("2026-03-04", "2026-03-07"))
    );
    assert_eq!(
        by(task, Part::Start, 9),
        Some(days("2026-03-04", "2026-03-05"))
    );
    assert_eq!(
        by(task, Part::End, -9),
        Some(days("2026-03-02", "2026-03-03"))
    );
    assert_eq!(
        by(task, Part::End, 1),
        Some(days("2026-03-02", "2026-03-06"))
    );
    assert_eq!(by(task, Part::Move, 0), None);
    let milestone = days("2026-03-02", "2026-03-02");
    assert_eq!(by(milestone, Part::Start, -1), None);
    assert_eq!(by(milestone, Part::End, 1), None);
    assert_eq!(
        by(milestone, Part::Move, -1),
        Some(days("2026-03-01", "2026-03-01"))
    );
}

#[test]
fn ged003_a_timed_task_keeps_its_elapsed_time_over_a_change_of_the_clock() {
    let zone = Zone::new("Europe/Berlin").unwrap();
    // 28 March 09:00 to 17:00 in Berlin; the clock is set forward in the night to 29 March.
    let task = times("2026-03-28T08:00:00Z", "2026-03-28T16:00:00Z");
    assert_eq!(
        shift(task, Part::Move, (DAY_MS, DAY_MS), &zone),
        Some(times("2026-03-29T07:00:00Z", "2026-03-29T15:00:00Z"))
    );
    // A step past the other end leaves one step, or the old length if that is shorter.
    let start = shift(task, Part::Start, (20 * HOUR, HOUR), &zone);
    assert_eq!(
        start,
        Some(times("2026-03-28T15:00:00Z", "2026-03-28T16:00:00Z"))
    );
    let short = times("2026-03-28T08:00:00Z", "2026-03-28T08:15:00Z");
    assert_eq!(shift(short, Part::End, (-HOUR, HOUR), &zone), None);
}

#[test]
fn ged002_a_change_applies_and_its_inverse_takes_it_back() {
    let plan = plan();
    let change = PlanChange::Time {
        task: id("a"),
        before: days("2026-03-02", "2026-03-05"),
        after: days("2026-03-03", "2026-03-06"),
    };
    let moved = plan.applied(&change).unwrap();
    assert_ne!(moved.tasks(), plan.tasks());
    assert_eq!(
        moved.applied(&change.inverse()).unwrap().tasks(),
        plan.tasks()
    );
    let link = PlanChange::Link(Dependency::new(id("ac"), id("a"), id("c")));
    let linked = plan.applied(&link).unwrap();
    assert_eq!(linked.dependencies().len(), 3);
    let back = linked.applied(&link.inverse()).unwrap();
    assert_eq!(back.dependencies(), plan.dependencies());
    let progress = PlanChange::Progress {
        task: id("a"),
        before: 0.0,
        after: 2.0,
    };
    let refused = plan.applied(&progress).unwrap_err();
    assert_eq!(refused, ModelError::InvalidProgress { index: 1 });
    let unknown = plan.applied(&link.inverse()).unwrap_err();
    assert_eq!(unknown, ModelError::UnknownId { id: id("ac") });
}

#[test]
fn ged024_a_cycle_is_found_also_over_proposed_dependencies() {
    let plan = plan();
    let cycle = plan.cycle_with(&[], &id("c"), &id("a"));
    assert_eq!(cycle, Some(vec![id("a"), id("b"), id("c")]));
    assert_eq!(plan.cycle_with(&[], &id("a"), &id("c")), None);
    let extra = [(id("c"), id("p"))];
    let cycle = plan.cycle_with(&extra, &id("p"), &id("c"));
    assert_eq!(cycle, Some(vec![id("c"), id("p")]));
}

#[test]
fn ged005_contradicted_dependencies_are_told() {
    let plan = plan();
    let zone = Zone::utc();
    let later = PlanChange::Time {
        task: id("a"),
        before: days("2026-03-02", "2026-03-05"),
        after: days("2026-03-03", "2026-03-06"),
    };
    assert_eq!(plan.contradicted(&zone, &later), [id("ab")]);
    assert!(plan.contradicted(&zone, &later.inverse()).is_empty());
    let new = |from: &str, to: &str, kind| {
        let d = Dependency::new(id("n"), id(from), id(to)).kind(kind);
        plan.contradicted(&zone, &PlanChange::Link(d))
    };
    assert!(new("a", "c", DependencyKind::FinishToStart).is_empty());
    let zero = new("a", "c", DependencyKind::StartToFinish);
    assert!(zero.is_empty());
    let d = Dependency::new(id("n"), id("a"), id("c")).lag_minutes(10 * 24 * 60);
    assert_eq!(plan.contradicted(&zone, &PlanChange::Link(d)), [id("n")]);
}

#[test]
fn ged040_every_zone_is_as_wide_as_a_grip_and_narrow_bars_still_move() {
    let size = 24.0;
    for width in [0.0, 1.2, 24.0, 71.0, 72.0, 96.0, 400.0] {
        let grips = Grips::new([100.0, 100.0 + width], 0.5, Kind::Task, size);
        let count = |grip| {
            (0..6000)
                .filter(|&i| grips.at(i as f32 * 0.1) == Some(grip))
                .count() as f32
                * 0.1
        };
        for grip in [
            Grip::Move,
            Grip::Start,
            Grip::End,
            Grip::LinkStart,
            Grip::LinkEnd,
        ] {
            assert!(count(grip) >= size - 0.3, "{grip:?} at width {width}");
        }
        // A bar narrower than three grips moves over its whole width.
        if width < 3.0 * size {
            assert_eq!(grips.at(100.0 + width / 2.0), Some(Grip::Move));
            assert_eq!(grips.at(100.0), Some(Grip::Move));
            assert_eq!(grips.at(100.0 + width), Some(Grip::Move));
        }
        assert_eq!(grips.progress().is_some(), width >= 4.0 * size, "{width}");
    }
    let done = Grips::new([0.0, 200.0], 1.0, Kind::Task, size);
    assert_eq!(done.progress(), Some(180.0));
    assert_eq!(done.at(199.0), Some(Grip::End));
    let milestone = Grips::new([93.0, 107.0], 0.0, Kind::Milestone, size);
    assert_eq!(milestone.at(86.0), Some(Grip::LinkStart));
    assert_eq!(milestone.at(100.0), Some(Grip::Move));
    let none = Grips::new([0.0, 100.0], 0.0, Kind::Unscheduled, size);
    assert_eq!(none.at(50.0), None);
}
