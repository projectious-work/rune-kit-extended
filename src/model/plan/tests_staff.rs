use super::{
    Assignment, Capacity, CapacityRules, Loads, Plan, PlanChange, Resource, Task, Timing, Units,
    WorkChange,
};
use crate::model::base::{Id, ModelError};
use crate::model::time::{Date, WorkCalendar, Zone};

fn id(text: &str) -> Id {
    Id::new(text)
}

fn plan() -> Plan {
    let day = |day| Date::new(2026, 3, day).unwrap();
    let tasks = vec![
        Task::days(id("a"), "A", day(2), day(5)),
        Task::days(id("b"), "B", day(5), day(7)),
    ];
    let people = ["ana", "ben"].map(|name| Resource::new(id(name), name, 480));
    let work = vec![
        Assignment::share(id("1"), id("a"), id("ana"), 1_000),
        Assignment::work(id("2"), id("b"), id("ana"), 600),
    ];
    let plan = Plan::new(tasks, Vec::new()).unwrap();
    plan.with_resources(people.to_vec(), work).unwrap()
}

fn changes(plan: &Plan) -> Vec<WorkChange> {
    let [first, last] = [0, 1].map(|at| plan.assignments()[at].clone());
    vec![
        WorkChange::Reassign {
            before: first.clone(),
            after: first.given_to(id("ben")),
        },
        WorkChange::Reassign {
            before: last.clone(),
            after: last.clone().taking(Units::Work { minutes: 90 }),
        },
        WorkChange::Assign(Assignment::share(id("3"), id("b"), id("ben"), 500)),
        WorkChange::Unassign(last),
    ]
}

#[test]
fn plv072_each_change_of_the_work_has_an_inverse() {
    let plan = plan();
    for change in changes(&plan) {
        let after = plan.worked(&change).unwrap();
        assert_ne!(after.assignments(), plan.assignments(), "{change:?}");
        let back = after.worked(&change.inverse()).unwrap();
        assert_eq!(back.assignments(), plan.assignments(), "{change:?}");
        assert_eq!(back.assigned(), plan.assigned());
        assert_eq!(change.tasks().len(), 1);
    }
}

#[test]
fn plv072_a_change_of_unknown_work_is_refused() {
    let plan = plan();
    let gone = Assignment::share(id("9"), id("a"), id("ana"), 500);
    let unknown = |change: &WorkChange| {
        let error = plan.worked(change).map(|_| ()).unwrap_err();
        assert!(matches!(error, ModelError::UnknownId { .. }), "{error}");
    };
    unknown(&WorkChange::Unassign(gone.clone()));
    unknown(&WorkChange::Reassign {
        before: gone.clone(),
        after: gone.clone(),
    });
    unknown(&WorkChange::Assign(gone.clone().given_to(id("nobody"))));
    let twice = WorkChange::Assign(plan.assignments()[0].clone());
    assert!(matches!(
        plan.worked(&twice),
        Err(ModelError::DuplicateId { .. })
    ));
    let nothing = WorkChange::Assign(gone.taking(Units::Share { permille: 0 }));
    assert!(matches!(
        plan.worked(&nothing),
        Err(ModelError::InvalidUnits { .. })
    ));
}

/// What a drag computes at each step is the same as an analysis from the start.
#[test]
fn plv073_cpa053_sums_that_follow_a_change_are_those_of_the_new_plan() {
    let day = |day| Date::new(2026, 3, day).unwrap();
    let own = plan();
    let mut tasks: Vec<Task> = own.tasks().to_vec();
    tasks.push(Task::group(id("sum"), "Sum"));
    tasks.push(Task::days(id("part"), "Part", day(3), day(6)).parent(id("sum")));
    let mut work = own.assignments().to_vec();
    // The summary task and its part load different people.
    work.push(Assignment::share(id("4"), id("sum"), id("ben"), 800));
    work.push(Assignment::share(id("5"), id("part"), id("ana"), 400));
    let plan = Plan::new(tasks, Vec::new()).unwrap();
    let plan = plan.with_resources(own.resources().to_vec(), work).unwrap();
    let time = |task: &str, [start, end]: [i8; 2]| {
        let before = plan.task(&id(task)).and_then(Task::timing).unwrap();
        let after = Timing::Days {
            start: day(start),
            end: day(end),
        };
        let task = id(task);
        WorkChange::Plan(PlanChange::Time {
            task,
            before,
            after,
        })
    };
    let mut all = changes(&plan);
    all.extend([time("a", [9, 20]), time("part", [12, 14])]);
    let (zone, calendar, rules) = (
        Zone::utc(),
        WorkCalendar::default(),
        CapacityRules::default(),
    );
    let loads = Loads::new(&plan, &zone, &calendar);
    let capacity = Capacity::new(&plan, &zone, &rules).unwrap();
    for change in all {
        let after = plan.worked(&change).unwrap();
        let Some(touched) = plan.touched(&change) else {
            assert!(matches!(change, WorkChange::Unassign(_)));
            continue;
        };
        let new = Loads::new(&after, &zone, &calendar);
        let follows = loads.reworked(&after, (&zone, &calendar), &touched);
        assert_eq!(format!("{follows:?}"), format!("{new:?}"), "{change:?}");
        let new = Capacity::new(&after, &zone, &rules).unwrap();
        let follows = capacity.reworked(&after, (&zone, &rules), &touched);
        let follows = follows.unwrap();
        assert_eq!(format!("{follows:?}"), format!("{new:?}"), "{change:?}");
    }
}
