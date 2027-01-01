//! Portfolios, their figures and their conflicts (`portfolio-views`).

use super::*;
use crate::model::plan::{Assignment, Dependency, Resource};
use crate::model::time::{Date, WorkCalendar};

fn id(text: &str) -> Id {
    Id::new(text)
}

/// A day of 2026 in March. The 2nd is a Monday.
fn march(day: i8) -> Date {
    Date::new(2026, 3, day).unwrap()
}

fn number(day: i8) -> i64 {
    march(day).day_number()
}

/// A project of one task "work", on which Alex works whole days.
fn project(name: &str, from: i8, to: i8) -> Project {
    let tasks = vec![
        Task::days(id("work"), "Work", march(from), march(to)).progress(0.5),
        Task::milestone(id("done"), "Done", march(to)),
    ];
    let links = vec![Dependency::new(id("1"), id("work"), id("done"))];
    let plan = Plan::new(tasks, links).unwrap();
    let alex = Resource::new(id("alex"), "Alex", 480);
    let assignment = Assignment::share(id("a"), id("work"), id("alex"), 1_000);
    let plan = plan.with_resources(vec![alex], vec![assignment]).unwrap();
    Project::new(id(name), name.to_uppercase(), plan)
}

fn overview(projects: Vec<Project>) -> Overview {
    let portfolio = Portfolio::new(projects).unwrap();
    Overview::new(&portfolio, &Zone::utc(), &CapacityRules::default()).unwrap()
}

#[test]
fn pfv001_projects_keep_their_parts_apart() {
    let all = Portfolio::new(vec![project("a", 2, 7), project("a/b", 9, 14)]).unwrap();
    assert_eq!(all.plan().tasks().len(), 6);
    assert_eq!(all.plan().dependencies().len(), 2);
    // Alex is one person in both.
    assert_eq!(all.plan().resources().len(), 1);
    assert_eq!(all.plan().assignments().len(), 2);
    let part = Portfolio::part(&id("a/b"), &id("work"));
    let (of, task) = all.origin(&part).unwrap();
    assert_eq!((of.id.as_str(), task), ("a/b", Some(&id("work"))));
    let (of, task) = all.origin(&Portfolio::root(&id("a"))).unwrap();
    assert_eq!((of.id.as_str(), task), ("a", None));
    assert!(all.origin(&id("work")).is_none());
    let at = all.plan().position(&part).unwrap();
    let above = all.plan().parent_of(at).unwrap();
    assert_eq!(all.plan().tasks()[above].title(), "A/B");
}

#[test]
fn pfv002_what_does_not_fit_together_is_an_error() {
    let twice = Portfolio::new(vec![project("a", 2, 7), project("a", 2, 7)]);
    assert!(matches!(twice, Err(ModelError::DuplicateId { .. })));
    let mut other = project("b", 2, 7);
    let half = Resource::new(id("alex"), "Alex", 240);
    let plan = Plan::new(other.plan.tasks().to_vec(), Vec::new()).unwrap();
    other.plan = plan.with_resources(vec![half], Vec::new()).unwrap();
    let differs = Portfolio::new(vec![project("a", 2, 7), other]);
    assert_eq!(
        differs.unwrap_err(),
        ModelError::DuplicateId { id: id("alex") }
    );
    let many = (0..=MOST_PROJECTS).map(|n| {
        let empty = Plan::new(Vec::new(), Vec::new()).unwrap();
        Project::new(Id::new(format!("p{n}")), "P", empty)
    });
    let many = Portfolio::new(many.collect());
    assert!(matches!(many, Err(ModelError::LimitExceeded { .. })));
}

#[test]
fn pfv003_each_project_has_its_figures() {
    let all = overview(vec![project("a", 2, 7), project("b", 9, 11)]);
    let a = all.project(&id("a")).unwrap();
    // The milestone at the start of the 7th takes that day.
    assert_eq!(a.days, Some([number(2), number(8)]));
    assert_eq!((a.tasks, a.off, a.over_days), (2, 0, 0));
    // Five days of eight hours, in thousandths of a minute.
    assert_eq!(a.work, 5 * 480_000);
    assert_eq!(all.projects()[1].work, 2 * 480_000);
    assert_eq!(all.days(), Some([number(2), number(12)]));
    assert!(all.conflicts().is_empty());
}

#[test]
fn pfv004_a_project_without_dates_has_none() {
    let plan = Plan::new(vec![Task::group(id("x"), "X")], Vec::new()).unwrap();
    let empty = Project::new(id("e"), "E", Plan::new(Vec::new(), Vec::new()).unwrap());
    let all = overview(vec![Project::new(id("a"), "A", plan), empty]);
    assert!(all.projects().iter().all(|p| p.days.is_none()));
    assert_eq!(all.days(), None);
    assert_eq!(end_shift(None, Some([0, 1])), None);
    assert_eq!(end_shift(Some([0, 9]), Some([0, 4])), Some(5));
}

#[test]
fn pfv005_a_conflict_names_the_projects_that_share_the_days() {
    // Alex works on A from Monday 2nd to Friday 13th, on B from Thursday 5th to Tuesday 10th.
    let all = overview(vec![
        project("a", 2, 14),
        project("b", 5, 11),
        project("c", 16, 18),
    ]);
    let [conflict] = all.conflicts() else {
        panic!("{:?}", all.conflicts());
    };
    // The weekend does not end it and does not count.
    assert_eq!((conflict.from, conflict.to), (number(5), number(11)));
    assert_eq!(conflict.days, 4);
    assert_eq!(conflict.excess, 4 * 480_000);
    assert_eq!(conflict.projects, [0, 1]);
    assert!(conflict.is_shared());
    let days: Vec<u32> = all.projects().iter().map(|p| p.over_days).collect();
    assert_eq!(days, [4, 4, 0]);
    assert_eq!(all.over_days(), 4);
}

#[test]
fn pfv005_other_projects_begin_another_conflict() {
    let all = overview(vec![
        project("a", 2, 7),
        project("b", 2, 4),
        project("c", 4, 7),
    ]);
    let who: Vec<&[usize]> = all.conflicts().iter().map(|c| &c.projects[..]).collect();
    assert_eq!(who, [&[0, 1][..], &[0, 2][..]]);
}

#[test]
fn pfv005_a_working_day_with_room_ends_a_conflict() {
    let rules = CapacityRules {
        calendar: WorkCalendar::default(),
        ..CapacityRules::default()
    };
    let mut b = project("b", 2, 3);
    let more = project("b2", 5, 6);
    b.name = "B".into();
    let portfolio = Portfolio::new(vec![project("a", 2, 7), b, more]).unwrap();
    let all = Overview::new(&portfolio, &Zone::utc(), &rules).unwrap();
    assert_eq!(all.conflicts().len(), 2);
}

#[test]
fn pfv006_a_missed_deadline_counts_for_its_project() {
    let mut late = project("a", 2, 7);
    let mut tasks = late.plan.tasks().to_vec();
    tasks[0] = tasks[0].clone().deadline(march(5));
    late.plan = Plan::new(tasks, Vec::new()).unwrap();
    let all = overview(vec![late, project("b", 2, 7)]);
    let off: Vec<usize> = all.projects().iter().map(|p| p.off).collect();
    assert_eq!(off, [1, 0]);
}

#[test]
fn pfv050_a_project_moves_as_a_whole() {
    let all = Portfolio::new(vec![project("a", 2, 7), project("b", 2, 7)]).unwrap();
    let zone = Zone::utc();
    let moved = all.moved(&id("b"), 7, &zone).unwrap();
    let days = |p: &Portfolio| {
        let all = Overview::new(p, &zone, &CapacityRules::default()).unwrap();
        let days = all.projects().iter().map(|p| p.days.unwrap()[0]);
        (days.collect::<Vec<_>>(), all.over_days())
    };
    // Alex works on both at once before, and on one after the other then.
    assert_eq!(days(&all), (vec![number(2), number(2)], 5));
    assert_eq!(days(&moved), (vec![number(2), number(9)], 0));
    // What the project has beside its times stays, and so does the way back.
    assert_eq!(moved.plan().assignments().len(), 2);
    assert_eq!(moved.plan().dependencies().len(), 2);
    let back = moved.moved(&id("b"), -7, &zone).unwrap();
    assert_eq!(back.plan().tasks(), all.plan().tasks());
    let gone = all.moved(&id("c"), 1, &zone);
    assert!(matches!(gone, Err(ModelError::UnknownId { .. })));
    let far = all.moved(&id("a"), i64::MAX, &zone);
    assert!(matches!(far, Err(ModelError::LimitExceeded { .. })));
}
