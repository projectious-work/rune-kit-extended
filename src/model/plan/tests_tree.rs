use super::{Assignment, Branch, Dependency, Plan, PlanChange, Resource, Task, Timing, TreePlace};
use crate::model::base::{Edit, Id, Joint, ModelError};
use crate::model::time::{Date, Zone};

fn id(text: &str) -> Id {
    Id::new(text)
}

fn march(day: i8) -> Date {
    Date::new(2026, 3, day).unwrap()
}

fn task(name: &str, from: i8, to: i8) -> Task {
    Task::days(id(name), name, march(from), march(to))
}

/// p with a and b, b with c, q with d, and e at the top.
fn plan() -> Plan {
    let tasks = vec![
        Task::group(id("p"), "p"),
        task("a", 2, 4).parent(id("p")),
        Task::group(id("b"), "b").parent(id("p")),
        task("c", 4, 6).parent(id("b")),
        Task::group(id("q"), "q"),
        task("d", 9, 11).parent(id("q")),
        task("e", 16, 18),
    ];
    let link = |from: &str, to: &str| Dependency::new(id(&format!("{from}{to}")), id(from), id(to));
    let links = vec![link("a", "c"), link("c", "d"), link("d", "e")];
    let work = |task: &str| Assignment::share(id(&format!("w{task}")), id(task), id("r"), 500);
    let plan = Plan::new(tasks, links).unwrap();
    plan.with_resources(
        vec![Resource::new(id("r"), "r", 480)],
        vec![work("a"), work("c"), work("e")],
    )
    .unwrap()
}

fn place(parent: Option<&str>, before: Option<&str>) -> TreePlace {
    TreePlace {
        parent: parent.map(id),
        before: before.map(id),
    }
}

/// The tree in one line: `p(a b(c)) q(d) e`.
fn tree(plan: &Plan) -> String {
    fn walk(plan: &Plan, at: usize) -> String {
        let name = plan.tasks()[at].id().to_string();
        let parts = plan.children_of(at).iter().map(|&at| walk(plan, at));
        let parts: Vec<String> = parts.collect();
        if parts.is_empty() {
            name
        } else {
            format!("{name}({})", parts.join(" "))
        }
    }
    let top = plan.order().iter().filter(|&&at| plan.depth_of(at) == 0);
    top.map(|&at| walk(plan, at)).collect::<Vec<_>>().join(" ")
}

fn moving(plan: &Plan, task: &str, after: TreePlace) -> PlanChange {
    PlanChange::Place {
        task: id(task),
        before: plan.place_of(&id(task)).unwrap(),
        after,
    }
}

/// The identity of the task and of the resource of each assignment, as the plan has them joined.
fn joined(plan: &Plan) -> Vec<(String, String)> {
    let all = plan.assignments().iter().zip(plan.assigned());
    all.map(|(a, &[task, _])| (a.task().to_string(), plan.tasks()[task].id().to_string()))
        .collect()
}

#[test]
fn ged070_a_task_moves_in_the_tree_with_its_parts_and_back() {
    let plan = plan();
    assert_eq!(tree(&plan), "p(a b(c)) q(d) e");
    for (task, to, after) in [
        ("b", place(Some("p"), Some("a")), "p(b(c) a) q(d) e"),
        ("b", place(Some("q"), None), "p(a) q(d b(c)) e"),
        ("b", place(None, None), "p(a) q(d) e b(c)"),
        ("e", place(Some("a"), None), "p(a(e) b(c)) q(d)"),
        ("e", place(None, Some("p")), "e p(a b(c)) q(d)"),
        ("p", place(Some("q"), Some("d")), "q(p(a b(c)) d) e"),
        // The one to stand before is part of another task by now.
        ("e", place(Some("q"), Some("a")), "p(a b(c)) q(d e)"),
    ] {
        let change = moving(&plan, task, to);
        let moved = plan.applied(&change).unwrap();
        assert_eq!(tree(&moved), after);
        assert!(joined(&moved).iter().all(|(a, b)| a == b), "{after}");
        let back = moved.applied(&change.inverse()).unwrap();
        assert_eq!(back.tasks(), plan.tasks(), "{after}");
    }
    for below in ["b", "c"] {
        let error = plan.applied(&moving(&plan, "b", place(Some(below), None)));
        let Err(ModelError::ParentCycle { ids }) = error else {
            panic!("{below} took what it is part of");
        };
        assert_eq!(ids.last(), Some(&id("b")));
    }
}

#[test]
fn ged071_the_steps_in_the_tree_lead_to_the_places_beside() {
    let plan = plan();
    let step = |to: Option<TreePlace>, task: &str| {
        to.map(|to| tree(&plan.applied(&moving(&plan, task, to)).unwrap()))
    };
    let at = |name: &str| id(name);
    let said = |text: &str| Some(text.to_owned());
    let earlier = |name| step(plan.place_earlier(&at(name)), name);
    let later = |name| step(plan.place_later(&at(name)), name);
    let deeper = |name| step(plan.place_deeper(&at(name)), name);
    let higher = |name| step(plan.place_higher(&at(name)), name);
    assert_eq!(earlier("b"), said("p(b(c) a) q(d) e"));
    assert_eq!(earlier("a"), None);
    assert_eq!(later("p"), said("q(d) p(a b(c)) e"));
    assert_eq!(later("e"), None);
    assert_eq!(deeper("e"), said("p(a b(c)) q(d e)"));
    assert_eq!(deeper("p"), None);
    assert_eq!(higher("c"), said("p(a b c) q(d) e"));
    assert_eq!(higher("a"), said("p(b(c)) a q(d) e"));
    assert_eq!(higher("e"), None);
    assert!(!plan.can_place(&at("b"), &place(Some("c"), None)));
    assert!(!plan.can_place(&at("a"), &place(Some("p"), Some("b"))));
    assert!(plan.can_place(&at("a"), &place(Some("p"), None)));
}

#[test]
fn ged072_a_deleted_task_takes_all_that_hangs_on_it_and_comes_back_with_it() {
    let plan = plan();
    let gone = PlanChange::Remove(Box::new(plan.branch_of(&id("p")).unwrap()));
    let names: Vec<String> = gone.tasks().iter().map(ToString::to_string).collect();
    assert_eq!(names, ["p", "a", "b", "c"]);
    let less = plan.applied(&gone).unwrap();
    assert_eq!(tree(&less), "q(d) e");
    assert_eq!(less.dependencies().len(), 1);
    assert_eq!(joined(&less), [("e".into(), "e".into())]);
    let back = less.applied(&gone.inverse()).unwrap();
    assert_eq!(back.tasks(), plan.tasks());
    assert_eq!(back.dependencies().len(), 3);
    assert_eq!(back.assignments().len(), 3);
    // Someone linked it meanwhile, which the branch does not know.
    let link = Dependency::new(id("ae"), id("a"), id("e"));
    let more = plan.applied(&PlanChange::Link(link)).unwrap();
    assert_eq!(
        more.applied(&gone).unwrap_err(),
        ModelError::UnknownId { id: id("a") }
    );
}

#[test]
fn ged073_a_new_task_and_a_new_title_are_changes_with_a_way_back() {
    let plan = plan();
    let branch = Branch::new(task("n", 20, 21), place(Some("b"), Some("c")));
    let new = PlanChange::Add(Box::new(branch));
    let more = plan.applied(&new).unwrap();
    assert_eq!(tree(&more), "p(a b(n c)) q(d) e");
    assert_eq!(
        more.applied(&new).unwrap_err(),
        ModelError::DuplicateId { id: id("n") }
    );
    let back = more.applied(&new.inverse()).unwrap();
    assert_eq!(back.tasks(), plan.tasks());
    let title = PlanChange::Rename {
        task: id("a"),
        before: "a".into(),
        after: "Sketch it".into(),
    };
    let named = plan.applied(&title).unwrap();
    assert_eq!(named.tasks()[1].title(), "Sketch it");
    assert_eq!(joined(&named).len(), 3);
    let back = named.applied(&title.inverse()).unwrap();
    assert_eq!(back.tasks(), plan.tasks());
    // Nothing is no task, and a task needs a parent that is there.
    let nothing = Branch {
        tasks: Vec::new(),
        ..Branch::new(task("n", 20, 21), place(None, None))
    };
    assert!(plan.applied(&PlanChange::Add(Box::new(nothing))).is_err());
    // One to stand before that is gone leaves the place behind the last part.
    let gone = Branch::new(task("n", 20, 21), place(Some("p"), Some("x")));
    let last = plan.applied(&PlanChange::Add(Box::new(gone))).unwrap();
    assert_eq!(tree(&last), "p(a b(c) n) q(d) e");
    let last = moving(&plan, "a", place(Some("p"), Some("x")));
    assert_eq!(tree(&plan.applied(&last).unwrap()), "p(b(c) a) q(d) e");
    let below = moving(&plan, "a", place(Some("x"), None));
    assert!(plan.applied(&below).is_err());
    let nowhere = Branch::new(task("n", 20, 21), place(Some("x"), None));
    assert!(plan.applied(&PlanChange::Add(Box::new(nowhere))).is_err());
}

#[test]
fn ged074_a_change_of_the_tree_says_what_it_contradicts() {
    let mut tasks = plan().tasks().to_vec();
    tasks[4] = tasks[4].clone().deadline(march(12));
    let plan = Plan::new(tasks, plan().dependencies().to_vec()).unwrap();
    let zone = Zone::utc();
    let change = moving(&plan, "e", place(Some("q"), None));
    assert_eq!(plan.broken_by(&zone, &change), [id("q")]);
    let link = Dependency::new(id("eq"), id("e"), id("q"));
    let linked = plan.applied(&PlanChange::Link(link)).unwrap();
    let new = Branch::new(task("n", 4, 5), place(Some("q"), None));
    let new = PlanChange::Add(Box::new(new));
    assert_eq!(linked.contradicted(&zone, &new), [id("cd"), id("eq")][1..]);
}

#[test]
fn ged075_changes_of_the_tree_by_several_people_have_a_way_back_too() {
    let plan = plan();
    let title = |after: &str| PlanChange::Rename {
        task: id("c"),
        before: "c".into(),
        after: after.into(),
    };
    let mut now = plan.clone();
    assert!(now.apply(&Edit::Change(title("theirs"))));
    // The title that is there comes back, not the one that the change knew.
    let own = Edit::Change(title("mine"));
    let back = now.inverse(&own).unwrap();
    assert!(now.apply(&own) && now.apply(&back));
    assert_eq!(now.task(&id("c")).unwrap().title(), "theirs");
    let gone = Edit::Change(PlanChange::Remove(Box::new(
        plan.branch_of(&id("b")).unwrap(),
    )));
    let back = now.inverse(&gone).unwrap();
    assert!(now.apply(&gone) && now.apply(&back));
    assert_eq!(now.task(&id("c")).unwrap().title(), "theirs");
    assert_eq!(tree(&now), tree(&plan));
    assert!(Plan::same(&gone, &Edit::Change(title("theirs"))));
    assert!(!Plan::same(&own, &gone));
    let time = Edit::Change(PlanChange::Time {
        task: id("a"),
        before: Timing::Days {
            start: march(2),
            end: march(4),
        },
        after: Timing::Days {
            start: march(3),
            end: march(5),
        },
    });
    assert!(!Plan::same(&gone, &time));
}

#[test]
fn ged070_a_task_goes_to_the_end_of_a_deep_plan() {
    const DEEP: usize = 500;
    // Each task stands before the one that it is part of, and one more at the end.
    let name = |at: usize| format!("t{at}");
    let tasks = (0..DEEP).rev().map(|at| {
        let task = Task::group(id(&name(at)), name(at));
        if at == 0 {
            task
        } else {
            task.parent(id(&name(at - 1)))
        }
    });
    let mut tasks: Vec<Task> = tasks.collect();
    tasks.push(Task::group(id("last"), "last"));
    let plan = Plan::new(tasks, Vec::new()).unwrap();
    let moved = plan.applied(&moving(&plan, "last", place(Some("t0"), None)));
    let moved = moved.unwrap();
    assert_eq!(moved.place_of(&id("last")).unwrap().parent, Some(id("t0")));
    // Behind the last task below its parent, which is the parent itself here.
    assert_eq!(moved.tasks()[DEEP].id(), &id("last"));
}
