//! `portfolio-views@v2`: several projects in one plan, their figures and conflicts, and moving one.
//!
//! The 2nd of March 2026 is a Monday. Mira and Bob work 480 minutes a day from Monday to Friday.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::plan::{
    Assignment, Capacity, CapacityRules, Constraint, ConstraintKind, MOST_PROJECTS, Overview, Plan,
    Portfolio, Project, Resource, Task, end_shift,
};
use rune_kit_extended::model::time::Zone;

use crate::common::{berlin, id, instant, link, march, plan, task, title};
use crate::gantt_host::days;

pub fn mira() -> Resource {
    Resource::new(id("mira"), "Mira", 480)
}

pub fn bob() -> Resource {
    Resource::new(id("bob"), "Bob", 480)
}

/// A project of tasks that one person works on, each with its minutes.
pub fn project(name: &str, person: &Resource, tasks: Vec<(Task, u32)>) -> Project {
    let work = tasks.iter().map(|(one, minutes)| {
        Assignment::work(
            id(&format!("w-{}", one.id())),
            one.id().clone(),
            person.id().clone(),
            *minutes,
        )
    });
    let work = work.collect();
    let all = plan(tasks.into_iter().map(|(one, _)| one).collect(), vec![]);
    let all = all.with_resources(vec![person.clone()], work).unwrap();
    Project::new(id(name), format!("{name} project"), all)
}

/// `web` fills the first week of Mira; `app` takes them fully on Thursday, Friday and the two days
/// after the weekend; `sun` is work of Bob that ends a day after its deadline.
pub fn three() -> Vec<Project> {
    vec![
        project(
            "web",
            &mira(),
            vec![(task("build", 2, 7).progress(0.4), 2_400)],
        ),
        project(
            "app",
            &mira(),
            vec![(task("build", 5, 7), 960), (task("next", 9, 11), 960)],
        ),
        project(
            "sun",
            &bob(),
            vec![(task("roof", 16, 18).deadline(march(16)), 960)],
        ),
    ]
}

fn overview(projects: Vec<Project>) -> Overview {
    let all = Portfolio::new(projects).unwrap();
    Overview::new(&all, &Zone::utc(), &CapacityRules::default()).unwrap()
}

fn day(number: i64) -> i64 {
    march(number).day_number()
}

/// `PFV-001`: each project is a summary task with its tasks below it, and the way back leads to the
/// project and its task.
#[test]
fn pfv001_projects_are_summaries_of_one_plan() {
    let all = Portfolio::new(three()).unwrap();
    let whole = all.plan();
    assert_eq!(whole.tasks().len(), 3 + 4);
    for project in all.projects() {
        let root = Portfolio::root(&project.id);
        let at = whole.position(&root).unwrap();
        assert_eq!(whole.tasks()[at].title(), project.name);
        assert_eq!(whole.children_of(at).len(), project.plan.tasks().len());
        let (back, none) = all.origin(&root).unwrap();
        assert_eq!((&back.id, none), (&project.id, None));
        for one in project.plan.tasks() {
            let part = Portfolio::part(&project.id, one.id());
            let found = whole.task(&part).unwrap();
            assert_eq!(found.title(), one.title());
            assert_eq!(found.timing(), one.timing());
            let (back, own) = all.origin(&part).unwrap();
            assert_eq!((&back.id, own), (&project.id, Some(one.id())));
        }
    }
    assert!(all.origin(&id("nobody")).is_none());
    assert_eq!(all.project(&id("app")).unwrap().plan.tasks().len(), 2);
    assert!(all.project(&id("nobody")).is_none());
}

/// `PFV-001`, J4.4: identities with strokes and percent signs stay apart, for tasks, dependencies
/// and assignments; a task without an identity is refused.
#[test]
fn pfv001_identities_stay_apart_whatever_their_characters() {
    let odd = |name: &str, first: &str, second: &str| {
        let given = plan(
            vec![task(first, 2, 3), task(second, 3, 4)],
            vec![link("l/%", first, second)],
        );
        let given = given
            .with_resources(
                vec![mira()],
                vec![Assignment::work(id("w/%"), id(first), id("mira"), 60)],
            )
            .unwrap();
        Project::new(id(name), name, given)
    };
    let given = vec![
        odd("a", "b/c", "d"),
        odd("a/b", "c", "d"),
        odd("a%2Fb", "c", "%2F"),
        odd("%", "/", "//"),
        odd("/", "/%/", "%"),
    ];
    let count = given.len();
    let all = Portfolio::new(given).unwrap();
    assert_eq!(all.plan().tasks().len(), 3 * count);
    assert_eq!(all.plan().dependencies().len(), count);
    assert_eq!(all.plan().assignments().len(), count);
    for project in all.projects() {
        let root = Portfolio::root(&project.id);
        assert!(all.origin(&root).unwrap().1.is_none());
        for one in project.plan.tasks() {
            let (back, own) = all.origin(&Portfolio::part(&project.id, one.id())).unwrap();
            assert_eq!((&back.id, own), (&project.id, Some(one.id())));
        }
    }
    let nameless = Plan::new(vec![task("", 2, 3)], vec![]);
    if let Ok(nameless) = nameless {
        let error = Portfolio::new(vec![Project::new(id("a"), "a", nameless)]).unwrap_err();
        assert_eq!(error.code(), "duplicate_id");
    }
}

/// `PFV-002`: a person of several projects is one resource; a project twice and a person who is
/// described differently are refused, and so are more than 10,000 projects.
#[test]
fn pfv002_resources_are_shared_and_the_limits_hold() {
    let all = Portfolio::new(three()).unwrap();
    let people: Vec<&Id> = all.plan().resources().iter().map(Resource::id).collect();
    assert_eq!(people, [&id("mira"), &id("bob")]);

    let twice = Portfolio::new(vec![three().remove(0), three().remove(0)]);
    assert_eq!(twice.unwrap_err().code(), "duplicate_id");
    let other = Resource::new(id("mira"), "Mira", 240);
    let differs = vec![
        project("a", &mira(), vec![(task("x", 2, 3), 60)]),
        project("b", &other, vec![(task("x", 2, 3), 60)]),
    ];
    assert_eq!(Portfolio::new(differs).unwrap_err().code(), "duplicate_id");
    let many = |count: usize| {
        let all = (0..count).map(|n| Project::new(id(&n.to_string()), "p", Plan::default()));
        Portfolio::new(all.collect())
    };
    assert_eq!(MOST_PROJECTS, 10_000);
    assert_eq!(many(10_000).unwrap().projects().len(), 10_000);
    let error = many(10_001).unwrap_err();
    assert_eq!(error.code(), "limit_exceeded");
    assert!(format!("{error:?}").contains("portfolio_projects"));
}

/// `PFV-003`, `PFV-006`, J1.1: days, share, tasks, work (in thousandths of a minute), overloaded
/// days and dates that are not kept, by hand.
#[test]
fn pfv003_the_figures_of_each_project() {
    let all = overview(three());
    let want = [
        ("web", [2, 7], 0.4, 1, 2_400_000, 2, 0),
        ("app", [5, 11], 0.0, 2, 1_920_000, 2, 0),
        ("sun", [16, 18], 0.0, 1, 960_000, 0, 1),
    ];
    assert_eq!(all.projects().len(), 3);
    for (one, (name, span, done, tasks, work, over, off)) in all.projects().iter().zip(want) {
        assert_eq!(one.id, id(name));
        assert_eq!(one.name, format!("{name} project"));
        assert_eq!(one.days, Some(span.map(day)), "{name}");
        assert!((one.done - done).abs() < 1e-9, "{name}");
        assert_eq!((one.tasks, one.work), (tasks, work), "{name}");
        assert_eq!((one.over_days, one.off), (over, off), "{name}");
        assert_eq!(all.project(&id(name)).unwrap().id, one.id);
    }
    assert_eq!(all.days(), Some([day(2), day(18)]));
    assert_eq!(all.over_days(), 2);
}

/// `PFV-003`, quality: the overloaded days agree with those of the capacity of the joined plan.
#[test]
fn pfv003_overloaded_days_agree_with_the_capacity() {
    for shift in 0..8 {
        let mut projects = three();
        projects[1] = project(
            "app",
            &mira(),
            vec![(task("build", 2 + shift, 5 + shift), 900)],
        );
        let all = Portfolio::new(projects).unwrap();
        let rules = CapacityRules::default();
        let figures = Overview::new(&all, &Zone::utc(), &rules).unwrap();
        let capacity = Capacity::new(all.plan(), &Zone::utc(), &rules).unwrap();
        let people = capacity.lines().iter().enumerate();
        let over: usize = people
            .filter(|(_, line)| !line.is_group())
            .map(|(line, _)| capacity.over_days(line, day(1), day(40)).len())
            .sum();
        assert_eq!(figures.over_days() as usize, over, "shift {shift}");
        let conflicts: u32 = figures.conflicts().iter().map(|one| one.days).sum();
        assert_eq!(conflicts as usize, over, "shift {shift}");
    }
}

/// `PFV-004`: a project without a date has no days, and the difference to it is none; the shift of
/// the end is positive where it is later.
#[test]
fn pfv004_a_project_without_a_date() {
    let empty = Project::new(
        id("open"),
        "open",
        plan(vec![Task::group(id("x"), "x")], vec![]),
    );
    let all = overview(vec![empty]);
    assert_eq!(all.projects()[0].days, None);
    assert_eq!(all.days(), None);
    assert_eq!(end_shift(None, Some([1, 5])), None);
    assert_eq!(end_shift(Some([1, 5]), None), None);
    assert_eq!(end_shift(Some([1, 9]), Some([3, 5])), Some(4));
    assert_eq!(end_shift(Some([1, 2]), Some([3, 5])), Some(-3));
}

/// `PFV-005`, J1.2: on Thursday and Friday Mira has 960 minutes instead of 480: one conflict of two
/// days with an excess of 960 minutes, of `web` and `app`.
#[test]
fn pfv005_a_conflict_is_a_run_of_days() {
    let all = overview(three());
    assert_eq!(all.conflicts().len(), 1);
    let one = &all.conflicts()[0];
    assert_eq!(one.resource, 0);
    assert_eq!([one.from, one.to], [day(5), day(7)]);
    assert_eq!((one.days, one.excess), (2, 960_000));
    assert_eq!(one.projects, [0, 1]);
    assert!(one.is_shared());
    let alone = overview(vec![project("one", &mira(), vec![(task("a", 2, 3), 500)])]);
    assert_eq!(alone.conflicts()[0].excess, 20_000);
    assert!(!alone.conflicts()[0].is_shared());
}

/// `PFV-005`: a weekend does not end a conflict, and up to 31 days without capacity do not, 32 do;
/// a working day without overload and other projects end it, too.
#[test]
fn pfv005_what_ends_a_conflict() {
    let busy = |from: i64, to: i64, minutes: u32| {
        project(
            "busy",
            &mira(),
            vec![
                (task("a", from, from + 1), minutes),
                (task("b", to, to + 1), minutes),
            ],
        )
    };
    let runs = |project: Project, rules: &CapacityRules| {
        let all = Portfolio::new(vec![project]).unwrap();
        let all = Overview::new(&all, &Zone::utc(), rules).unwrap();
        all.conflicts()
            .iter()
            .map(|one| ([one.from, one.to], one.days))
            .collect::<Vec<_>>()
    };
    let plain = CapacityRules::default();
    // Friday the 6th and Monday the 9th.
    assert_eq!(
        runs(busy(6, 9, 600), &plain),
        [([day(6), day(10)], 2)],
        "over the weekend"
    );
    assert_eq!(
        runs(busy(3, 5, 600), &plain),
        [([day(3), day(4)], 1), ([day(5), day(6)], 1)],
        "Wednesday has room"
    );
    // Days off from the 3rd on, 31 or 32 of them.
    for (off, count) in [(31, 1), (32, 2)] {
        let every = [
            rune_kit_extended::model::time::Weekday::Monday,
            rune_kit_extended::model::time::Weekday::Tuesday,
            rune_kit_extended::model::time::Weekday::Wednesday,
            rune_kit_extended::model::time::Weekday::Thursday,
            rune_kit_extended::model::time::Weekday::Friday,
            rune_kit_extended::model::time::Weekday::Saturday,
            rune_kit_extended::model::time::Weekday::Sunday,
        ];
        let calendar = rune_kit_extended::model::time::WorkCalendar::new(&every);
        let calendar = (3..3 + off).fold(calendar, |all, day| all.holiday(march(day)));
        let rules = CapacityRules {
            calendar,
            ..CapacityRules::default()
        };
        assert_eq!(runs(busy(2, 3 + off, 600), &rules).len(), count, "{off}");
    }
    let mut both = three();
    both[1] = project("app", &mira(), vec![(task("x", 4, 5), 480)]);
    both.push(project("law", &mira(), vec![(task("x", 5, 6), 480)]));
    let all = overview(both);
    let projects: Vec<&Vec<usize>> = all.conflicts().iter().map(|one| &one.projects).collect();
    assert_eq!(projects, [&vec![0, 1], &vec![0, 3]], "other projects");
}

/// `PFV-006`: late and broken tasks of a project are counted, those without children once each.
#[test]
fn pfv006_tasks_that_miss_their_dates_are_counted() {
    let bound = |kind, day| Constraint {
        kind,
        date: march(day),
    };
    let given = plan(
        vec![
            task("late", 2, 5).deadline(march(3)),
            task("kept", 2, 5).deadline(march(4)),
            task("broken", 2, 5).constraint(bound(ConstraintKind::StartNoEarlier, 3)),
            task("held", 2, 5).constraint(bound(ConstraintKind::StartOn, 2)),
            task("both", 2, 5)
                .deadline(march(3))
                .constraint(bound(ConstraintKind::FinishOn, 3)),
        ],
        vec![],
    );
    let all = overview(vec![Project::new(id("p"), "p", given)]);
    assert_eq!(all.projects()[0].off, 3);
}

/// `PFV-050`: all dated tasks of one project are a week later; the wall-clock time of ten in the
/// morning stays over the change of the clock in Berlin (29 March): 09:00Z before, 08:00Z after it.
/// The deadline, the undated task and the other project stay.
#[test]
fn pfv050_a_moved_project_keeps_its_wall_clock_times() {
    let given = plan(
        vec![
            task("days", 25, 27).deadline(march(30)),
            Task::timed(
                id("timed"),
                title("timed"),
                instant("2026-03-27T09:00:00Z"),
                instant("2026-03-27T11:00:00Z"),
            ),
            Task::group(id("open"), title("open")),
        ],
        vec![],
    );
    let mut projects = three();
    projects.push(Project::new(id("move"), "move", given));
    let all = Portfolio::new(projects).unwrap();
    let next = all.moved(&id("move"), 7, &berlin()).unwrap();
    let moved = &next.project(&id("move")).unwrap().plan;
    assert_eq!(
        moved.task(&id("days")).unwrap().timing(),
        Some(days(32, 34))
    );
    assert_eq!(moved.task(&id("days")).unwrap().due(), Some(march(30)));
    let timed = moved.task(&id("timed")).unwrap().timing();
    let want = rune_kit_extended::model::plan::Timing::Times {
        start: instant("2026-04-03T08:00:00Z"),
        end: instant("2026-04-03T10:00:00Z"),
    };
    assert_eq!(timed, Some(want));
    assert_eq!(moved.task(&id("open")).unwrap().timing(), None);
    for name in ["web", "app", "sun"] {
        let of = |all: &Portfolio| all.project(&id(name)).unwrap().plan.tasks().to_vec();
        assert_eq!(of(&next), of(&all), "{name}");
    }
    let back = next.moved(&id("move"), -7, &berlin()).unwrap();
    let of = |all: &Portfolio| all.project(&id("move")).unwrap().plan.tasks().to_vec();
    assert_eq!(of(&back), of(&all));
}

/// `PFV-050`: an unknown project and a time outside the calendar are refused.
#[test]
fn pfv050_what_cannot_be_moved_is_refused() {
    let all = Portfolio::new(three()).unwrap();
    let error = all.moved(&id("nobody"), 1, &Zone::utc()).unwrap_err();
    assert_eq!(error.code(), "unknown_id");
    for days in [1_i64 << 40, -(1_i64 << 40), i64::MAX, i64::MIN] {
        let error = all.moved(&id("web"), days, &Zone::utc()).unwrap_err();
        assert_eq!(error.code(), "limit_exceeded", "{days}");
        assert!(format!("{error:?}").contains("calendar"), "{error:?}");
    }
}
