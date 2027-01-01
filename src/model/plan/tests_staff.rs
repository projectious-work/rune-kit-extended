use super::{Assignment, Plan, Resource, Task, Units, WorkChange};
use crate::model::base::{Id, ModelError};
use crate::model::time::Date;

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
