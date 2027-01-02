//! `project-exchange@v1`

use roxmltree::{Document, Node};
use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::exchange::{
    ExchangeError, ExchangeLimits, Loss, LossKind, ReadProject, WriteProject, read_project,
    write_project,
};
use rune_kit_extended::model::plan::{
    Assignment, Baseline, Constraint, ConstraintKind, Dependency, DependencyKind, Plan, Planned,
    Resource, Task, Timing, Units,
};
use rune_kit_extended::model::time::{Date, Instant, Weekday, WorkCalendar, WorkInterval, Zone};

use crate::harness::{close, id};

const MORNING: WorkInterval = WorkInterval::new(8 * 60, 12 * 60);
const AFTERNOON: WorkInterval = WorkInterval::new(13 * 60, 17 * 60);

/// Monday to Friday, 8 to 12 and 13 to 17 o'clock.
fn office() -> WorkCalendar {
    let days = [
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
    ];
    WorkCalendar::new(&days)
        .hours(&[MORNING, AFTERNOON])
        .unwrap()
}

fn day(month: i8, day: i8) -> Date {
    Date::new(2026, month, day).unwrap()
}

fn at(text: &str) -> Instant {
    Instant::parse(text).unwrap()
}

fn read(text: &str) -> ReadProject {
    read_project(text, &Zone::utc(), ExchangeLimits::default())
        .unwrap_or_else(|e| panic!("{e:?}: {text}"))
}

fn write(plan: &Plan, calendar: &WorkCalendar) -> (String, Vec<Loss>) {
    write_project(
        plan,
        WriteProject {
            name: "P",
            zone: &Zone::utc(),
            calendar,
            baseline: None,
        },
    )
}

fn has(losses: &[Loss], kind: LossKind) -> Option<&Loss> {
    losses.iter().find(|loss| loss.kind == kind)
}

/// A plan with all that `MPX-001` names. 5 January 2026 is a Monday.
fn rich() -> Plan {
    let week = Timing::Days {
        start: day(1, 19),
        end: day(1, 21),
    };
    let tasks = vec![
        Task::group(id("1"), "Phase <one> & \"two\""),
        Task::days(id("2"), "Design", day(1, 5), day(1, 10))
            .parent(id("1"))
            .progress(0.5)
            .deadline(day(1, 12)),
        Task::timed(
            id("3"),
            "Review",
            at("2026-01-12T09:00:00Z"),
            at("2026-01-12T11:30:00Z"),
        )
        .parent(id("1")),
        Task::days(id("4"), "Build", day(1, 15), day(1, 24))
            .constraint(Constraint {
                kind: ConstraintKind::StartNoEarlier,
                date: day(1, 15),
            })
            .pauses([week]),
        Task::timed_milestone(id("5"), "Done", at("2026-01-26T08:00:00Z")),
        Task::days(id("6"), "After", day(1, 26), day(1, 28)),
    ];
    let link = |key: &str, from: &str, to: &str| Dependency::new(id(key), id(from), id(to));
    let links = vec![
        link("a", "2", "3"),
        link("b", "3", "4")
            .kind(DependencyKind::StartToStart)
            .lag_minutes(1440),
        link("c", "4", "5").kind(DependencyKind::FinishToFinish),
        link("d", "2", "6")
            .kind(DependencyKind::StartToFinish)
            .lag_minutes(-60),
    ];
    let people = vec![
        Resource::new(id("1"), "Ada", 480),
        Resource::new(id("2"), "Bo", 480),
    ];
    let shares = vec![
        Assignment::share(id("1"), id("2"), id("1"), 1000),
        Assignment::share(id("2"), id("4"), id("2"), 500),
    ];
    Plan::new(tasks, links)
        .unwrap()
        .with_resources(people, shares)
        .unwrap()
}

/// `MPX-001`, MJ2.1: what was written comes back.
#[test]
fn mpx001_a_plan_comes_back_as_it_was_written() {
    let plan = rich();
    let calendar = office()
        .holiday(day(1, 6))
        .exception(day(1, 10), &[MORNING])
        .unwrap();
    let baseline =
        Baseline::new("First", vec![Planned::days(id("2"), day(1, 5), day(1, 9))]).unwrap();
    let with = WriteProject {
        name: "My <plan>",
        zone: &Zone::utc(),
        calendar: &calendar,
        baseline: Some(&baseline),
    };
    let (text, losses) = write_project(&plan, with);
    assert!(losses.is_empty(), "{losses:?}");
    let back = read(&text);
    assert!(back.losses.is_empty(), "{:?}", back.losses);
    assert_eq!(back.name, "My <plan>");
    let tasks = |plan: &Plan| {
        plan.tasks()
            .iter()
            .map(|t| {
                format!(
                    "{} {} {:?} {:?} {} {:?} {:?} {:?} {}",
                    t.id(),
                    t.title(),
                    t.parent_id(),
                    t.timing(),
                    t.done(),
                    t.due(),
                    t.constrained(),
                    t.paused(),
                    t.is_milestone()
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(tasks(&back.plan), tasks(&plan));
    let links = |plan: &Plan| {
        let mut all: Vec<String> = plan
            .dependencies()
            .iter()
            .map(|d| {
                format!(
                    "{} {} {:?} {}",
                    d.from(),
                    d.to(),
                    d.dependency_kind(),
                    d.lag()
                )
            })
            .collect();
        all.sort();
        all
    };
    assert_eq!(links(&back.plan), links(&plan));
    let people = |plan: &Plan| {
        plan.resources()
            .iter()
            .map(|r| r.name().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(people(&back.plan), ["Ada", "Bo"]);
    let shares = |plan: &Plan| {
        let mut all: Vec<String> = plan
            .assignments()
            .iter()
            .map(|a| format!("{} {} {:?}", a.task(), a.resource(), a.units()))
            .collect();
        all.sort();
        all
    };
    assert_eq!(shares(&back.plan), shares(&plan));
    for date in [day(1, 5), day(1, 6), day(1, 7), day(1, 10), day(1, 11)] {
        assert_eq!(
            back.calendar.intervals_on(date),
            calendar.intervals_on(date),
            "{date:?}"
        );
        assert_eq!(
            back.calendar.is_working(date),
            calendar.is_working(date),
            "{date:?}"
        );
    }
    let planned = back
        .baseline
        .expect("the baseline")
        .schedule(&plan, &Zone::utc());
    assert_eq!(
        format!("{planned:?}"),
        format!("{:?}", baseline.schedule(&plan, &Zone::utc()))
    );
}

const CALENDAR: &str = "<CalendarUID>1</CalendarUID><Calendars><Calendar><UID>1</UID><Name>Standard</Name>\
<IsBaseCalendar>1</IsBaseCalendar><WeekDays>DAYS</WeekDays></Calendar>MORE</Calendars>";

/// The days of the week as Project writes them: 1 is Sunday.
fn week(hours: &str) -> String {
    let free = |kind: u8| {
        format!("<WeekDay><DayType>{kind}</DayType><DayWorking>0</DayWorking></WeekDay>")
    };
    let work = (2..=6).map(|kind| {
        format!("<WeekDay><DayType>{kind}</DayType><DayWorking>1</DayWorking><WorkingTimes>{hours}</WorkingTimes></WeekDay>")
    });
    format!("{}{}{}", free(1), work.collect::<String>(), free(7))
}

fn hours(from: &str, to: &str) -> String {
    format!("<WorkingTime><FromTime>{from}</FromTime><ToTime>{to}</ToTime></WorkingTime>")
}

fn office_hours() -> String {
    hours("08:00:00", "12:00:00") + &hours("13:00:00", "17:00:00")
}

/// A file of Project with these tasks and what follows them.
fn project(tasks: &str, rest: &str) -> String {
    let calendar = CALENDAR
        .replace("DAYS", &week(&office_hours()))
        .replace("MORE", "");
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Project xmlns=\"http://schemas.microsoft.com/project\">\
         <Name>P</Name>{calendar}<Tasks>{tasks}</Tasks>{rest}</Project>"
    )
}

fn task(key: u32, start: &str, finish: &str, more: &str) -> String {
    format!(
        "<Task><UID>{key}</UID><ID>{key}</ID><Name>T{key}</Name><Manual>1</Manual><OutlineLevel>1</OutlineLevel>\
         <Start>{start}</Start><Finish>{finish}</Finish>{more}</Task>"
    )
}

const MONDAY: [&str; 2] = ["2026-01-05T08:00:00", "2026-01-05T17:00:00"];

fn simple(key: u32, more: &str) -> String {
    task(key, MONDAY[0], MONDAY[1], more)
}

/// `MPX-002`: whole days from the first to the last working minute, otherwise times.
#[test]
fn mpx002_whole_days_and_times_are_told_apart() {
    let all = [
        (MONDAY[0], MONDAY[1], true),
        (MONDAY[0], "2026-01-07T17:00:00", true),
        ("2026-01-05T09:00:00", "2026-01-07T17:00:00", false),
        (MONDAY[0], "2026-01-07T16:59:00", false),
        ("2026-01-05T00:00:00", "2026-01-06T00:00:00", false),
    ];
    let tasks: String = (1..)
        .zip(all)
        .map(|(key, (start, finish, _))| task(key, start, finish, ""))
        .collect();
    let plan = read(&project(&tasks, "")).plan;
    for (task, (start, finish, whole)) in plan.tasks().iter().zip(all) {
        match task.timing() {
            Some(Timing::Days { start: first, end }) => {
                assert!(whole, "{start} to {finish}");
                assert_eq!(first, day(1, 5));
                assert_eq!(
                    end.day_number(),
                    Date::parse(&finish[..10]).unwrap().day_number() + 1
                );
            }
            Some(Timing::Times { start: from, end }) => {
                assert!(!whole, "{start} to {finish}");
                assert_eq!(
                    (from, end),
                    (at(&format!("{start}Z")), at(&format!("{finish}Z")))
                );
            }
            None => panic!("{start} to {finish} has no time"),
        }
    }
}

/// `MPX-003`: kinds of `[loss_kind]` that a file brings, each with the task that it concerns.
#[test]
fn mpx003_what_a_plan_cannot_hold_is_named() {
    let link = |more: &str| {
        format!(
            "<PredecessorLink><PredecessorUID>1</PredecessorUID><Type>1</Type>{more}</PredecessorLink>"
        )
    };
    for (kind, more) in [
        (LossKind::Cost, "<Cost>120000</Cost>".to_owned()),
        (LossKind::Notes, "<Notes>SECRET</Notes>".to_owned()),
        (LossKind::Inactive, "<Active>0</Active>".to_owned()),
        (
            LossKind::Constraint,
            "<ConstraintType>1</ConstraintType>".to_owned(),
        ),
        (
            LossKind::Deadline,
            "<Deadline>2026-01-09T10:00:00</Deadline>".to_owned(),
        ),
        (
            LossKind::LongMilestone,
            "<Milestone>1</Milestone>".to_owned(),
        ),
        (
            LossKind::Link,
            "<PredecessorLink><PredecessorUID>99</PredecessorUID><Type>1</Type></PredecessorLink>"
                .to_owned(),
        ),
        (
            LossKind::WorkingLag,
            link("<LinkLag>4800</LinkLag><LagFormat>7</LagFormat>"),
        ),
    ] {
        let back = read(&project(&(simple(1, "") + &simple(2, &more)), ""));
        let loss = has(&back.losses, kind).unwrap_or_else(|| panic!("{kind:?}: {:?}", back.losses));
        assert_eq!(loss.count, 1, "{kind:?}");
        assert!(back.plan.tasks().len() == 2 || kind == LossKind::Inactive);
        assert!(!format!("{:?}", back.losses).contains("SECRET"));
    }
    let clean = read(&project(&simple(1, "<Active>1</Active><Cost>0</Cost>"), ""));
    assert!(clean.losses.is_empty(), "{:?}", clean.losses);

    let more: String = (1..=25)
        .map(|key| simple(key, "<Notes>n</Notes>"))
        .collect();
    let back = read(&project(&more, ""));
    let loss = has(&back.losses, LossKind::Notes).unwrap();
    assert_eq!(
        (loss.count, loss.items.len()),
        (25, 20),
        "the number of all and the first 20"
    );
    let first: Vec<Id> = (1..=20).map(|key| id(&key.to_string())).collect();
    assert_eq!(loss.items, first);
}

/// `MPX-003`: a task that ends before it starts, a delay in parts of the work before it, and a second
/// baseline, of which a plan has one.
#[test]
fn mpx003_dates_delays_and_further_baselines_are_named() {
    let back = read(&project(
        &task(1, "2026-01-07T08:00:00", "2026-01-05T17:00:00", ""),
        "",
    ));
    assert!(
        has(&back.losses, LossKind::Dates).is_some(),
        "{:?}",
        back.losses
    );

    // `LagFormat` 19 is a percentage of the task before.
    let link = "<PredecessorLink><PredecessorUID>1</PredecessorUID><Type>1</Type>\
        <LinkLag>50</LinkLag><LagFormat>19</LagFormat></PredecessorLink>";
    let back = read(&project(&(simple(1, "") + &simple(2, link)), ""));
    assert!(
        has(&back.losses, LossKind::Lag).is_some(),
        "{:?}",
        back.losses
    );

    let baseline = |number: u8| {
        format!(
            "<Baseline><Number>{number}</Number><Start>{}</Start><Finish>{}</Finish></Baseline>",
            MONDAY[0], MONDAY[1]
        )
    };
    let back = read(&project(&simple(1, &baseline(0)), ""));
    assert!(back.baseline.is_some());
    assert!(has(&back.losses, LossKind::Baselines).is_none());
    let back = read(&project(&simple(1, &(baseline(0) + &baseline(1))), ""));
    assert!(
        has(&back.losses, LossKind::Baselines).is_some(),
        "{:?}",
        back.losses
    );
}

/// `MPX-003`: material and a share of nobody known.
#[test]
fn mpx003_material_and_lost_assignments_are_named() {
    let rest = "<Resources><Resource><UID>1</UID><ID>1</ID><Name>Ada</Name><Type>1</Type></Resource>\
        <Resource><UID>2</UID><ID>2</ID><Name>Concrete</Name><Type>0</Type></Resource></Resources>\
        <Assignments><Assignment><UID>1</UID><TaskUID>77</TaskUID><ResourceUID>1</ResourceUID><Units>1</Units></Assignment></Assignments>";
    let back = read(&project(&simple(1, ""), rest));
    assert_eq!(
        has(&back.losses, LossKind::Material).map(|loss| loss.count),
        Some(1),
        "{:?}",
        back.losses
    );
    assert_eq!(
        has(&back.losses, LossKind::Assignment).map(|loss| loss.count),
        Some(1),
        "{:?}",
        back.losses
    );
    assert!(
        back.plan
            .resources()
            .iter()
            .any(|person| person.name() == "Ada")
    );
}

/// A calendar of a person on the base of the standard one.
const ADA: &str = "<Calendar><UID>2</UID><Name>Ada</Name><IsBaseCalendar>0</IsBaseCalendar>\
<BaseCalendarUID>1</BaseCalendarUID><WeekDays><WeekDay><DayType>6</DayType><DayWorking>0</DayWorking></WeekDay>\
</WeekDays></Calendar>";

/// `MPX-004`: working days, hours and exceptions, and a person without Fridays.
#[test]
fn mpx004_calendars_are_read_with_what_they_build_on() {
    let exception = "<WeekDay><DayType>0</DayType><DayWorking>0</DayWorking><TimePeriod>\
        <FromDate>2026-01-06T00:00:00</FromDate><ToDate>2026-01-07T23:59:00</ToDate></TimePeriod></WeekDay>";
    let calendar = CALENDAR
        .replace("DAYS", &(week(&office_hours()) + exception))
        .replace("MORE", ADA);
    let rest = "<Resources><Resource><UID>1</UID><ID>1</ID><Name>Ada</Name><Type>1</Type><CalendarUID>2</CalendarUID>\
        </Resource></Resources>";
    let text = project(&simple(1, ""), rest);
    let (start, end) = (
        text.find("<CalendarUID>1").unwrap(),
        text.find("<Tasks>").unwrap(),
    );
    let text = format!("{}{calendar}{}", &text[..start], &text[end..]);
    let back = read(&text);
    let calendar = &back.calendar;
    assert_eq!(calendar.intervals_on(day(1, 5)), [MORNING, AFTERNOON]);
    assert!(
        !calendar.is_working(day(1, 6)) && !calendar.is_working(day(1, 7)),
        "the exception"
    );
    assert!(calendar.is_working(day(1, 8)) && calendar.is_working(day(1, 9)));
    assert!(
        !calendar.is_working(day(1, 10)) && !calendar.is_working(day(1, 11)),
        "the weekend"
    );
    let own = back.plan.resources()[0]
        .work_calendar()
        .expect("the calendar of Ada");
    assert_eq!(
        own.intervals_on(day(1, 5)),
        [MORNING, AFTERNOON],
        "from the base"
    );
    assert!(!own.is_working(day(1, 6)), "the exception of the base");
    assert!(!own.is_working(day(1, 9)), "the own Friday");
}

/// `MPX-005`, MJ2.3: a calendar without hours.
#[test]
fn mpx005_assumed_hours_are_named() {
    let plan = Plan::new(vec![Task::days(id("1"), "T", day(1, 5), day(1, 6))], vec![]).unwrap();
    let (text, losses) = write(&plan, &WorkCalendar::default());
    assert!(
        has(&losses, LossKind::AssumedHours).is_some_and(|loss| loss.count > 0),
        "{losses:?}"
    );
    let plan = read(&text).plan;
    assert_eq!(
        format!("{:?}", plan.tasks()[0].timing()),
        format!(
            "{:?}",
            Some(Timing::Days {
                start: day(1, 5),
                end: day(1, 6)
            })
        )
    );
    assert!(has(&write(&plan, &office()).1, LossKind::AssumedHours).is_none());
}

/// `MPX-005`, `LossKind::WorkAmount`: an assignment of 90 minutes instead of a share.
#[test]
fn mpx005_an_amount_of_work_is_named() {
    let plan = Plan::new(vec![Task::days(id("1"), "T", day(1, 5), day(1, 6))], vec![]).unwrap();
    let plan = plan
        .with_resources(
            vec![Resource::new(id("1"), "Ada", 480)],
            vec![Assignment::work(id("1"), id("1"), id("1"), 90)],
        )
        .unwrap();
    let (text, losses) = write(&plan, &office());
    let loss = has(&losses, LossKind::WorkAmount).unwrap_or_else(|| panic!("{losses:?}"));
    assert_eq!(loss.count, 1);
    assert_eq!(read(&text).plan.assignments().len(), 1);
}

/// `MPX-005`: parts of a second are named, and there is a file.
#[test]
fn mpx005_times_finer_than_the_file_are_named() {
    let start = Instant::from_millis(at("2026-01-05T09:00:00Z").millis() + 250).unwrap();
    let task = Task::timed(id("7"), "T", start, at("2026-01-05T11:00:00Z"));
    let (text, losses) = write(&Plan::new(vec![task], vec![]).unwrap(), &office());
    let loss = has(&losses, LossKind::Milliseconds).unwrap_or_else(|| panic!("{losses:?}"));
    assert_eq!((loss.count, &loss.items[..]), (1, &[id("7")][..]));
    assert_eq!(read(&text).plan.tasks().len(), 1);
}

/// `MPX-007`: 10 o'clock UTC is 11 o'clock in Berlin in winter, and the file tells it without a zone.
#[test]
fn mpx007_times_are_told_on_the_clock_of_the_zone() {
    let zone = Zone::new("Europe/Berlin").unwrap();
    let (start, end) = (at("2026-01-05T10:00:00Z"), at("2026-01-05T12:30:00Z"));
    let plan = Plan::new(vec![Task::timed(id("1"), "T", start, end)], vec![]).unwrap();
    let (text, _) = write_project(
        &plan,
        WriteProject {
            name: "P",
            zone: &zone,
            calendar: &office(),
            baseline: None,
        },
    );
    let document = Document::parse(&text).unwrap();
    let task = nodes(&document, "Task")
        .into_iter()
        .find(|n| child(*n, "Name") == Some("T"))
        .unwrap();
    assert_eq!(child(task, "Start"), Some("2026-01-05T11:00:00"));
    assert_eq!(child(task, "Finish"), Some("2026-01-05T13:30:00"));
    let back = read_project(&text, &zone, ExchangeLimits::default())
        .unwrap()
        .plan;
    assert!(
        matches!(back.tasks()[0].timing(), Some(Timing::Times { start: a, end: b }) if a == start && b == end)
    );
}

fn nodes<'a>(document: &'a Document<'a>, name: &str) -> Vec<Node<'a, 'a>> {
    document
        .descendants()
        .filter(|n| n.tag_name().name() == name)
        .collect()
}

fn child<'a>(node: Node<'a, 'a>, name: &str) -> Option<&'a str> {
    node.children()
        .find(|n| n.tag_name().name() == name)
        .and_then(|n| n.text())
}

/// `MPX-008`: manual tasks; good numbers stay, others make all count from 1.
#[test]
fn mpx008_tasks_are_manual_and_numbers_are_kept_or_made() {
    let numbers = |keys: [&str; 2]| -> Vec<String> {
        let tasks = keys.map(|key| Task::days(id(key), format!("T{key}"), day(1, 5), day(1, 6)));
        let (text, _) = write(&Plan::new(tasks.to_vec(), vec![]).unwrap(), &office());
        let document = Document::parse(&text).unwrap();
        assert_eq!(
            document.root_element().tag_name().namespace(),
            Some("http://schemas.microsoft.com/project")
        );
        let own = nodes(&document, "Task")
            .into_iter()
            .filter(|n| child(*n, "Name").is_some_and(|name| name.starts_with('T')));
        own.map(|n| {
            assert_eq!(child(n, "Manual"), Some("1"));
            child(n, "UID").unwrap().to_owned()
        })
        .collect()
    };
    assert_eq!(numbers(["7", "2147483647"]), ["7", "2147483647"]);
    assert_eq!(numbers(["7", "abc"]), ["1", "2"]);
    assert_eq!(numbers(["0", "9"]), ["1", "2"]);
    assert_eq!(numbers(["5", "2147483648"]), ["1", "2"]);
}

/// `MPX-009`, `[details]`: constraints of the types 2 to 7 and the deadline at the end of its day.
#[test]
fn mpx009_deadline_and_constraint_are_days() {
    for (number, kind) in [
        (2, ConstraintKind::StartOn),
        (3, ConstraintKind::FinishOn),
        (4, ConstraintKind::StartNoEarlier),
        (5, ConstraintKind::StartNoLater),
        (6, ConstraintKind::FinishNoEarlier),
        (7, ConstraintKind::FinishNoLater),
    ] {
        let hour = if kind.is_start() {
            "08:00:00"
        } else {
            "17:00:00"
        };
        let more = format!(
            "<ConstraintType>{number}</ConstraintType><ConstraintDate>2026-01-07T{hour}</ConstraintDate>\
             <Deadline>2026-01-09T17:00:00</Deadline>"
        );
        let back = read(&project(&simple(1, &more), ""));
        assert!(back.losses.is_empty(), "{:?}", back.losses);
        let task = &back.plan.tasks()[0];
        let found = task.constrained().unwrap();
        assert!(found.kind == kind && found.date == day(1, 7), "{found:?}");
        assert_eq!(task.due(), Some(day(1, 9)));

        let (text, _) = write(&back.plan, &office());
        let document = Document::parse(&text).unwrap();
        let task = nodes(&document, "Task")
            .into_iter()
            .find(|n| child(*n, "Name") == Some("T1"))
            .unwrap();
        assert_eq!(
            child(task, "ConstraintType"),
            Some(number.to_string().as_str())
        );
        assert_eq!(child(task, "Deadline"), Some("2026-01-09T17:00:00"));
    }
    // Another time of the day: the day is read, and the time is a loss.
    let more =
        "<ConstraintType>4</ConstraintType><ConstraintDate>2026-01-07T10:00:00</ConstraintDate>";
    let back = read(&project(&simple(1, more), ""));
    assert_eq!(
        back.plan.tasks()[0].constrained().map(|c| c.date),
        Some(day(1, 7))
    );
    assert!(
        has(&back.losses, LossKind::Constraint).is_some(),
        "{:?}",
        back.losses
    );
}

/// The work of an assignment over time: type 1 is work that remains.
fn work(from: &str, to: &str, hours: u32) -> String {
    format!(
        "<TimephasedData><Type>1</Type><UID>1</UID><Start>{from}</Start><Finish>{to}</Finish><Unit>1</Unit>\
         <Value>PT{hours}H0M0S</Value></TimephasedData>"
    )
}

fn assigned(parts: &str) -> String {
    format!(
        "<Resources><Resource><UID>1</UID><ID>1</ID><Name>Ada</Name><Type>1</Type></Resource></Resources><Assignments>\
         <Assignment><UID>1</UID><TaskUID>1</TaskUID><ResourceUID>1</ResourceUID><Units>1</Units>\
         <Start>2026-01-05T08:00:00</Start><Finish>2026-01-09T17:00:00</Finish>{parts}</Assignment></Assignments>"
    )
}

/// `MPX-010`: Monday and Friday have work, the days between have none.
#[test]
fn mpx010_a_gap_in_the_work_is_a_pause() {
    let task = || task(1, "2026-01-05T08:00:00", "2026-01-09T17:00:00", "");
    let parts = work("2026-01-05T08:00:00", "2026-01-05T17:00:00", 8)
        + &work("2026-01-09T08:00:00", "2026-01-09T17:00:00", 8);
    let back = read(&project(&task(), &assigned(&parts)));
    let found = back.plan.tasks()[0].paused();
    assert!(
        matches!(found, [Timing::Days { start, end }] if *start == day(1, 6) && *end == day(1, 9)),
        "{found:?}"
    );
    let all = (5..=9).map(|d| {
        work(
            &format!("2026-01-0{d}T08:00:00"),
            &format!("2026-01-0{d}T17:00:00"),
            8,
        )
    });
    let back = read(&project(&task(), &assigned(&all.collect::<String>())));
    assert!(back.plan.tasks()[0].paused().is_empty(), "nobody rests");

    // Work on Monday morning only: the pause is no whole day, and the task becomes one with times.
    let parts = work("2026-01-05T08:00:00", "2026-01-05T12:00:00", 4)
        + &work("2026-01-09T08:00:00", "2026-01-09T17:00:00", 8);
    let back = read(&project(&task(), &assigned(&parts)));
    let task = &back.plan.tasks()[0];
    assert!(
        matches!(task.timing(), Some(Timing::Times { .. })),
        "{:?}",
        task.timing()
    );
    assert!(
        matches!(task.paused(), [Timing::Times { end, .. }] if *end == at("2026-01-09T08:00:00Z")),
        "{:?}",
        task.paused()
    );
}

/// `MPX-010`: a day on which nobody works is no pause.
#[test]
fn mpx010_a_weekend_is_no_pause() {
    let task = task(1, "2026-01-08T08:00:00", "2026-01-12T17:00:00", "");
    let parts = ["08", "09", "12"].map(|d| {
        work(
            &format!("2026-01-{d}T08:00:00"),
            &format!("2026-01-{d}T17:00:00"),
            8,
        )
    });
    let back = read(&project(&task, &assigned(&parts.concat())));
    assert!(back.plan.tasks()[0].paused().is_empty());
}

/// `MPX-010`, `[details]`: type 2 is work that was done. It counts like the work that remains.
#[test]
fn mpx010_work_that_was_done_counts_too() {
    let task = task(1, "2026-01-05T08:00:00", "2026-01-09T17:00:00", "");
    let done = work("2026-01-05T08:00:00", "2026-01-05T17:00:00", 8)
        .replace("<Type>1</Type>", "<Type>2</Type>");
    let left = work("2026-01-09T08:00:00", "2026-01-09T17:00:00", 8);
    let back = read(&project(&task, &assigned(&(done + &left))));
    let found = back.plan.tasks()[0].paused();
    assert!(
        matches!(found, [Timing::Days { start, end }] if *start == day(1, 6) && *end == day(1, 9)),
        "{found:?}"
    );
}

/// `MPX-010`: Ada does not work on Fridays, so a Friday without work is no pause of her task.
#[test]
fn mpx010_free_time_of_a_person_is_no_pause() {
    let task = task(1, "2026-01-08T08:00:00", "2026-01-12T17:00:00", "");
    let parts = ["08", "12"].map(|d| {
        work(
            &format!("2026-01-{d}T08:00:00"),
            &format!("2026-01-{d}T17:00:00"),
            8,
        )
    });
    let text = project(&task, &assigned(&parts.concat()));
    let pauses = |text: &str| read(text).plan.tasks()[0].paused().len();
    assert_eq!(pauses(&text), 1, "whoever works on Fridays rests");
    let text = text
        .replace("</Calendars>", &format!("{ADA}</Calendars>"))
        .replace(
            "<Type>1</Type></Resource>",
            "<Type>1</Type><CalendarUID>2</CalendarUID></Resource>",
        );
    assert_eq!(pauses(&text), 0);
}

/// `MPX-011`: pauses of a summary task are left out: no assignment carries them.
#[test]
fn mpx011_pauses_of_a_summary_task_are_left_out() {
    let pause = Timing::Days {
        start: day(1, 6),
        end: day(1, 9),
    };
    let tasks = vec![
        Task::group(id("1"), "Group").pauses([pause]),
        Task::days(id("2"), "Part", day(1, 5), day(1, 10)).parent(id("1")),
    ];
    let (text, _) = write(&Plan::new(tasks, vec![]).unwrap(), &office());
    let document = Document::parse(&text).unwrap();
    let of_group = |n: &Node<'_, '_>| child(*n, "TaskUID") == Some("1");
    assert!(!nodes(&document, "Assignment").iter().any(of_group));
    let back = read(&text);
    assert!(
        back.plan
            .tasks()
            .iter()
            .all(|task| task.paused().is_empty())
    );
}

/// `MPX-011`, MJ2.2: a task rests from Tuesday to Thursday: nobody does it, so an assignment without
/// a resource says so. Monday and Friday are 16 hours.
#[test]
fn mpx011_pauses_are_written_as_work_over_time() {
    let pause = || {
        [Timing::Days {
            start: day(1, 6),
            end: day(1, 9),
        }]
    };
    let plan = Plan::new(
        vec![
            Task::group(id("1"), "Group"),
            Task::days(id("2"), "Rests", day(1, 5), day(1, 10))
                .parent(id("1"))
                .pauses(pause()),
        ],
        vec![],
    )
    .unwrap();
    let (text, losses) = write(&plan, &office());
    assert!(losses.is_empty(), "{losses:?}");
    let document = Document::parse(&text).unwrap();
    let all = nodes(&document, "Assignment");
    assert_eq!(all.len(), 1);
    assert_eq!(
        (child(all[0], "TaskUID"), child(all[0], "ResourceUID")),
        (Some("2"), Some("-65535"))
    );
    let starts: Vec<_> = nodes(&document, "TimephasedData")
        .iter()
        .map(|n| child(*n, "Start").unwrap().to_owned())
        .collect();
    assert!(
        starts.iter().any(|t| t.starts_with("2026-01-05"))
            && starts.iter().any(|t| t.starts_with("2026-01-09")),
        "{starts:?}"
    );
    let task = nodes(&document, "Task")
        .into_iter()
        .find(|n| child(*n, "Name") == Some("Rests"))
        .unwrap();
    assert_eq!(child(task, "Duration"), Some("PT16H0M0S"));
    let back = read(&text);
    assert_eq!(
        format!("{:?}", back.plan.tasks()[1].paused()),
        format!("{:?}", pause())
    );
    assert!(
        back.plan.assignments().is_empty() && back.plan.resources().is_empty(),
        "nobody is no person"
    );
}

fn refused(text: &str) -> ExchangeError {
    match read_project(text, &Zone::utc(), ExchangeLimits::default()) {
        Err(error) => error,
        Ok(_) => panic!("the text is taken"),
    }
}

/// `MPX-020`, MJ1.2.
#[test]
fn mpx020_what_is_no_project_is_refused() {
    for text in ["", "SECRET", "\u{89}PNG\r\n", "<Project", "<a><SECRET></a>"] {
        let error = refused(text);
        assert!(
            matches!(error, ExchangeError::Xml { .. }),
            "{text:?}: {error:?}"
        );
        assert!(!format!("{error:?} {error}").contains("SECRET"));
    }
    let good = project(&simple(1, ""), "");
    let broken = good.replace("</Tasks>", "\n\n</Broken>");
    assert!(
        matches!(refused(&broken), ExchangeError::Xml { line: 3 }),
        "{:?}",
        refused(&broken)
    );
    for text in [
        "<SECRET/>",
        "<html><body/></html>",
        "<Plan xmlns=\"http://schemas.microsoft.com/project\"/>",
    ] {
        let error = refused(text);
        assert!(
            matches!(error, ExchangeError::NotAProject),
            "{text:?}: {error:?}"
        );
        assert!(!format!("{error:?} {error}").contains("SECRET"));
    }
    let typed = good.replace(
        "?><Project",
        "?><!DOCTYPE Project [<!ENTITY a \"b\">]><Project",
    );
    assert!(matches!(refused(&typed), ExchangeError::Xml { .. }));
}

fn is_limit(error: &ExchangeError) -> bool {
    matches!(
        error,
        ExchangeError::Model(ModelError::LimitExceeded { .. })
    )
}

/// `MPX-020`, `[limits]`.
#[test]
fn mpx020_too_large_texts_are_refused() {
    let limits = ExchangeLimits::default();
    assert_eq!((limits.bytes, limits.items), (67_108_864, 50_000));
    let text = project(&simple(1, ""), "");
    let with = |bytes: usize, items: usize| {
        read_project(&text, &Zone::utc(), ExchangeLimits { bytes, items })
    };
    assert!(with(text.len(), 50_000).is_ok());
    assert!(with(text.len() - 1, 50_000).is_err_and(|e| is_limit(&e)));
    let many: String = (1..=30).map(|key| simple(key, "")).collect();
    let many = project(&many, "");
    // What else than tasks counts as an item is not said: 10 are fewer than the tasks, 1,000 are
    // more than all elements that stand for something.
    let with = |items: usize| {
        read_project(
            &many,
            &Zone::utc(),
            ExchangeLimits {
                bytes: 1 << 20,
                items,
            },
        )
    };
    assert!(with(1_000).is_ok());
    assert!(with(10).is_err_and(|e| is_limit(&e)));
}

/// `MPX-021`, `[limits]`: nesting, attributes and namespaces.
#[test]
fn mpx021_nesting_attributes_and_namespaces_are_bounded() {
    let inside = |more: &str| project(&simple(1, more), "");
    // A task stands on the third level.
    let nested = |levels: usize| {
        inside(&format!(
            "{}{}",
            "<x>".repeat(levels),
            "</x>".repeat(levels)
        ))
    };
    assert!(read_project(&nested(40), &Zone::utc(), ExchangeLimits::default()).is_ok());
    assert!(is_limit(&refused(&nested(64))));
    assert!(is_limit(&refused(&nested(500_000))));
    let attributes = |count: usize| {
        let all: String = (0..count).map(|i| format!(" a{i}=\"1\"")).collect();
        inside(&format!("<x{all}/>"))
    };
    assert!(read_project(&attributes(32), &Zone::utc(), ExchangeLimits::default()).is_ok());
    assert!(is_limit(&refused(&attributes(33))));
    let spaces = |count: usize| {
        inside(
            &(0..count)
                .map(|i| format!("<x xmlns:n{i}=\"urn:{i}\"/>"))
                .collect::<String>(),
        )
    };
    assert!(read_project(&spaces(30), &Zone::utc(), ExchangeLimits::default()).is_ok());
    assert!(is_limit(&refused(&spaces(10_000))));
}

/// `MPX-021`: one exception of 200 years is 73,000 days. Ten of them in each of ten calendars are
/// more than the 500,000 that are allowed.
#[test]
fn mpx021_exceptions_of_calendars_are_bounded() {
    let exceptions: String = (0..10)
        .map(|i| {
            format!(
                "<Exception><EnteredByOccurrences>0</EnteredByOccurrences><TimePeriod><FromDate>{}-01-01T00:00:00</FromDate>\
                 <ToDate>{}-12-31T23:59:00</ToDate></TimePeriod><Name>x</Name><Type>1</Type><DayWorking>0</DayWorking></Exception>",
                2000 + i * 200,
                2199 + i * 200
            )
        })
        .collect();
    let calendars: String = (2..12)
        .map(|key| {
            format!(
                "<Calendar><UID>{key}</UID><Name>C</Name><IsBaseCalendar>1</IsBaseCalendar><WeekDays/>\
                 <Exceptions>{exceptions}</Exceptions></Calendar>"
            )
        })
        .collect();
    let text =
        project(&simple(1, ""), "").replace("</Calendars>", &format!("{calendars}</Calendars>"));
    assert!(is_limit(&refused(&text)));
}

/// `MPX-022`, `LossKind::Depth`: level 101 stands on level 100.
#[test]
fn mpx022_tasks_that_are_too_deep_stand_on_the_deepest_level() {
    let chain = |levels: usize| -> String {
        (1..=levels)
            .map(|key| {
                simple(key as u32, "").replace("<OutlineLevel>1<", &format!("<OutlineLevel>{key}<"))
            })
            .collect()
    };
    let depth = |plan: &Plan| {
        (0..plan.tasks().len())
            .map(|at| plan.depth_of(at))
            .collect::<Vec<_>>()
    };
    let back = read(&project(&chain(100), ""));
    assert!(has(&back.losses, LossKind::Depth).is_none());
    let deepest = depth(&back.plan)[99];
    let back = read(&project(&chain(103), ""));
    assert_eq!(
        has(&back.losses, LossKind::Depth).map(|loss| loss.count),
        Some(3),
        "{:?}",
        back.losses
    );
    assert_eq!(depth(&back.plan)[99..], [deepest; 4]);

    let mut tasks = Vec::new();
    for at in 1..=102 {
        let key = at.to_string();
        let task = if at == 102 {
            Task::days(id(&key), "T", day(1, 5), day(1, 6))
        } else {
            Task::group(id(&key), "G")
        };
        tasks.push(if at == 1 {
            task
        } else {
            task.parent(id(&(at - 1).to_string()))
        });
    }
    if let Ok(plan) = Plan::new(tasks, vec![]) {
        let (text, losses) = write(&plan, &office());
        assert!(
            has(&losses, LossKind::Depth).is_some_and(|loss| loss.count >= 1),
            "{losses:?}"
        );
        assert_eq!(read(&text).plan.tasks().len(), 102);
    }
}

/// `MPX-001`: an amount of work and a percentage of progress.
#[test]
fn mpx001_shares_and_progress_are_read_from_a_file() {
    let more = "<PercentComplete>40</PercentComplete>";
    let rest = assigned("").replace("<Units>1<", "<Units>0.25<");
    let back = read(&project(&simple(1, more), &rest));
    close(back.plan.tasks()[0].done(), 0.4, 1e-9);
    assert!(
        matches!(
            back.plan.assignments()[0].units(),
            Units::Share { permille: 250 }
        ),
        "{:?}",
        back.plan.assignments()
    );
}
