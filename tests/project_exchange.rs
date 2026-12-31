//! Exchange with Microsoft Project (`project-exchange@v1`). It writes a file for other programs to
//! `target/gallery/project-exchange/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "exchange")]

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::exchange::{
    ExchangeError, ExchangeLimits, LossKind, ReadProject, WriteProject, read_project, write_project,
};
use rune_kit_extended::model::plan::{
    Assignment, Baseline, Constraint, ConstraintKind, Dependency, DependencyKind, Plan, Planned,
    Resource, Task, Timing, Units,
};
use rune_kit_extended::model::time::{Date, Instant, Weekday, WorkCalendar, WorkInterval, Zone};

fn id(text: &str) -> Id {
    Id::new(text)
}

fn day(number: i8) -> Date {
    Date::new(2026, 3, number).unwrap()
}

fn read(text: &str) -> Result<ReadProject, ExchangeError> {
    read_project(text, &Zone::utc(), ExchangeLimits::default())
}

fn project(inside: &str) -> ReadProject {
    read(&format!(
        "<Project xmlns=\"http://schemas.microsoft.com/project\">{inside}</Project>"
    ))
    .unwrap()
}

fn kinds(read: &ReadProject) -> Vec<LossKind> {
    read.losses.iter().map(|l| l.kind).collect()
}

fn task(uid: u32, more: &str) -> String {
    format!("<Task><UID>{uid}</UID><Name>T{uid}</Name>{more}</Task>")
}

fn dates(start: &str, end: &str) -> String {
    format!("<Start>2026-03-{start}</Start><Finish>2026-03-{end}</Finish>")
}

fn rule(kind: ConstraintKind, number: i8) -> Constraint {
    let date = day(number);
    Constraint { kind, date }
}

/// Dates and times of March 2026 as Project writes them, and hours of work between them.
fn work(kind: u8, start: &str, end: &str, hours: u8) -> String {
    format!(
        "<TimephasedData><Type>{kind}</Type><UID>1</UID>{}<Unit>2</Unit><Value>PT{hours}H0M0S</Value>\
         </TimephasedData>",
        dates(start, end)
    )
}

fn assignment(uid: u32, task: u32, resource: i32, work: &str) -> String {
    format!(
        "<Assignment><UID>{uid}</UID><TaskUID>{task}</TaskUID><ResourceUID>{resource}</ResourceUID>\
         {work}</Assignment>"
    )
}

/// The plan after it was written without a new kind of loss and read again.
fn back(plan: &Plan, calendar: &WorkCalendar) -> ReadProject {
    let with = WriteProject {
        name: "",
        zone: &Zone::utc(),
        calendar,
        baseline: None,
    };
    let (text, losses) = write_project(plan, with);
    assert!(losses.iter().all(|l| l.kind == LossKind::WorkAmount));
    read(&text).unwrap()
}

/// A plan with everything that both sides know.
fn full() -> (Plan, WorkCalendar, Baseline) {
    let noon = Instant::parse("2026-03-12T10:30:00Z").unwrap();
    let later = Instant::parse("2026-03-13T14:00:00Z").unwrap();
    let tasks = vec![
        Task::group(id("1"), "Build <the> \"house\" & more"),
        Task::days(id("2"), "Dig", day(2), day(6))
            .parent(id("1"))
            .progress(0.5)
            .deadline(day(6))
            .constraint(rule(ConstraintKind::StartNoEarlier, 2)),
        Task::days(id("3"), "On a weekend", day(7), day(9)).parent(id("1")),
        Task::timed(id("4"), "Meeting", noon, later),
        Task::milestone(id("5"), "Done", day(30)),
        Task::timed_milestone(id("6"), "Call", noon),
        Task::group(id("9"), "Not planned yet").deadline(day(31)),
        // Over a weekend, one that begins on a day without work, and one that nobody has.
        Task::days(id("10"), "With pauses", day(9), day(28)).pauses([
            Timing::Days {
                start: day(12),
                end: day(17),
            },
            Timing::Days {
                start: day(22),
                end: day(24),
            },
        ]),
        Task::timed(id("11"), "For hours", noon, later).pauses([Timing::Times {
            start: Instant::parse("2026-03-12T12:00:00Z").unwrap(),
            end: Instant::parse("2026-03-13T09:15:30Z").unwrap(),
        }]),
    ];
    let link = |n: &str, from: &str, to: &str, kind, lag| {
        Dependency::new(id(n), id(from), id(to))
            .kind(kind)
            .lag_minutes(lag)
    };
    let links = vec![
        link("link-1", "2", "3", DependencyKind::FinishToStart, 0),
        link("link-2", "2", "4", DependencyKind::StartToStart, 2 * 1440),
        link("link-3", "3", "5", DependencyKind::FinishToFinish, -90),
        link("link-4", "4", "6", DependencyKind::StartToFinish, 7),
    ];
    let usual = [WorkInterval::new(420, 720), WorkInterval::new(750, 930)];
    let days = WorkCalendar::new(&Weekday::ALL[..5]);
    let calendar = Weekday::ALL[..5]
        .iter()
        .fold(days, |c, &day| c.hours_on(day, &usual).unwrap())
        .hours_on(Weekday::Friday, &[WorkInterval::new(420, 1440)])
        .unwrap()
        .exception(day(4), &[])
        .unwrap()
        .exception(day(8), &[WorkInterval::new(600, 660)])
        .unwrap();
    let nights = WorkCalendar::new(&[Weekday::Saturday])
        .hours_on(Weekday::Saturday, &[WorkInterval::new(0, 300)])
        .unwrap();
    let resources = vec![
        Resource::new(id("1"), "Ada", 600),
        Resource::new(id("2"), "Ben", 300).calendar(nights),
    ];
    let assignments = vec![
        Assignment::share(id("1"), id("2"), id("1"), 500),
        Assignment::share(id("2"), id("2"), id("2"), 1000),
        Assignment::share(id("3"), id("10"), id("1"), 250),
    ];
    let plan = Plan::new(tasks, links).unwrap();
    let plan = plan.with_resources(resources, assignments).unwrap();
    let planned = vec![
        Planned::days(id("2"), day(2), day(5)),
        Planned::timed(id("4"), noon, later),
        Planned::milestone(id("5"), day(27)),
    ];
    (plan, calendar, Baseline::new("Baseline", planned).unwrap())
}

/// For other programs to open.
#[allow(clippy::disallowed_methods)] // The rule protects the library, not its tests.
fn save(text: &str) {
    let folder = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/target/gallery/project-exchange"
    );
    std::fs::create_dir_all(folder).unwrap();
    std::fs::write(format!("{folder}/plan.xml"), text).unwrap();
}

#[test]
fn mpx001_what_is_written_reads_back() {
    let (plan, calendar, baseline) = full();
    let zone = Zone::new("Europe/Berlin").unwrap();
    let with = WriteProject {
        name: "Hall & roof",
        zone: &zone,
        calendar: &calendar,
        baseline: Some(&baseline),
    };
    let (text, losses) = write_project(&plan, with);
    assert_eq!(losses, []);
    let back = read_project(&text, &zone, ExchangeLimits::default()).unwrap();
    assert_eq!(
        (back.name.as_str(), &back.losses),
        ("Hall & roof", &Vec::new())
    );
    assert_eq!(back.plan.tasks(), plan.tasks());
    let sorted = |plan: &Plan| {
        let key = |d: &Dependency| {
            (
                d.from().clone(),
                d.to().clone(),
                d.dependency_kind() as u8,
                d.lag(),
            )
        };
        let mut all: Vec<_> = plan.dependencies().iter().map(key).collect();
        all.sort();
        all
    };
    assert_eq!(sorted(&back.plan), sorted(&plan));
    assert_eq!(back.plan.assignments(), plan.assignments());
    assert_eq!(back.plan.resources(), plan.resources());
    assert_eq!(back.calendar, calendar);
    assert_eq!(back.baseline.unwrap().planned(), baseline.planned());
    save(&text);
    // The same plan gives the same text.
    assert_eq!(write_project(&plan, with).0, text);
}

#[test]
fn mpx002_a_file_of_project_becomes_a_plan() {
    let read = project(&format!(
        "<Name>file.xml</Name><MinutesPerDay>480</MinutesPerDay><Tasks>{}{}{}{}{}</Tasks>",
        "<Task><UID>0</UID><Name>All</Name><OutlineLevel>0</OutlineLevel></Task>",
        task(1, "<OutlineLevel>1</OutlineLevel><Summary>1</Summary>"),
        task(
            2,
            &format!(
                "<OutlineLevel>2</OutlineLevel>{}<PercentComplete>25</PercentComplete>",
                dates("02T08:00:00", "04T17:00:00")
            )
        ),
        task(
            3,
            &format!(
                "<OutlineLevel>2</OutlineLevel>{}<PredecessorLink><PredecessorUID>2</PredecessorUID>\
                 <Type>1</Type><LinkLag>4800</LinkLag><LagFormat>7</LagFormat></PredecessorLink>",
                dates("06T13:00:00", "06T15:30:00")
            )
        ),
        task(4, &dates("06T17:00:00", "06T17:00:00")),
    ));
    let plan = &read.plan;
    let titles: Vec<&str> = plan.tasks().iter().map(Task::title).collect();
    assert_eq!(titles, ["T1", "T2", "T3", "T4"]);
    assert_eq!(plan.tasks()[1], {
        let task = Task::days(id("2"), "T2", day(2), day(5));
        task.parent(id("1")).progress(0.25)
    });
    assert!(plan.tasks()[3].is_milestone());
    // A lag of one working day is one day.
    assert_eq!(plan.dependencies()[0].lag(), 1440);
    assert_eq!(kinds(&read), [LossKind::WorkingLag]);
    assert_eq!(read.name, "file.xml");
    let hours = read.calendar.intervals_of(Weekday::Monday);
    assert_eq!(
        hours,
        [WorkInterval::new(480, 720), WorkInterval::new(780, 1020)]
    );
}

#[test]
fn mpx003_everything_left_out_is_named() {
    let link = |from: u32, more: &str| {
        format!("<PredecessorLink><PredecessorUID>{from}</PredecessorUID>{more}</PredecessorLink>")
    };
    let read = project(&format!(
        "<Tasks>{}{}{}{}{}{}</Tasks><Resources><Resource><UID>1</UID><Type>0</Type></Resource></Resources>\
         <Assignments><Assignment><UID>1</UID><TaskUID>1</TaskUID><ResourceUID>1</ResourceUID></Assignment>\
         <Assignment><UID>2</UID><TaskUID>1</TaskUID><ResourceUID>-65535</ResourceUID></Assignment></Assignments>",
        task(
            1,
            &format!(
                "{}<ConstraintType>1</ConstraintType><Deadline>2026-04-01T10:30:00</Deadline>\
                 <Cost>5</Cost><Notes>Secret</Notes>{}",
                dates("02T08:00:00", "02T17:00:00"),
                link(2, "")
            )
        ),
        task(
            2,
            &format!(
                "{}{}{}",
                dates("02T08:00:00", "02T17:00:00"),
                link(1, ""),
                link(77, "")
            )
        ),
        task(3, "<Active>0</Active>"),
        task(4, &dates("09T08:00:00", "02T17:00:00")),
        task(
            5,
            &format!(
                "{}<Milestone>1</Milestone>",
                dates("09T08:00:00", "10T17:00:00")
            )
        ),
        task(
            6,
            &link(5, "<LinkLag>50</LinkLag><LagFormat>19</LagFormat>")
        ),
    ));
    use LossKind::{
        Assignment, Constraint, Cost, Dates, Deadline, Inactive, Lag, Link, LongMilestone,
        Material, Notes,
    };
    assert_eq!(
        kinds(&read),
        [
            Constraint,
            Deadline,
            Cost,
            Notes,
            Inactive,
            Dates,
            LongMilestone,
            Link,
            Lag,
            Material,
            Assignment
        ]
    );
    let links = read.losses.iter().find(|l| l.kind == Link).unwrap();
    assert_eq!(links.count, 2);
    assert_eq!(read.plan.dependencies().len(), 2);
    assert!(!format!("{:?}", read.losses).contains("Secret"));
}

#[test]
fn mpx004_calendars_keep_their_days() {
    let read = project(
        "<CalendarUID>3</CalendarUID><Calendars><Calendar><UID>3</UID><BaseCalendarUID>1</BaseCalendarUID>\
         <WeekDays><WeekDay><DayType>1</DayType><DayWorking>1</DayWorking></WeekDay></WeekDays><Exceptions>\
         <Exception><TimePeriod><FromDate>2026-03-10T00:00:00</FromDate><ToDate>2026-03-12T23:59:00</ToDate>\
         </TimePeriod><Type>1</Type><DayWorking>0</DayWorking></Exception>\
         <Exception><TimePeriod><FromDate>2026-03-10T00:00:00</FromDate><ToDate>2036-03-12T23:59:00</ToDate>\
         </TimePeriod><Type>4</Type><DayWorking>0</DayWorking></Exception></Exceptions></Calendar>\
         <Calendar><UID>1</UID><WeekDays><WeekDay><DayType>2</DayType><DayWorking>0</DayWorking></WeekDay>\
         </WeekDays></Calendar></Calendars>",
    );
    let works = Weekday::ALL.map(|day| read.calendar.works_on(day));
    assert_eq!(works, [false, true, true, true, true, false, true]);
    let off = |n| !read.calendar.is_working(day(n));
    assert!(off(10) && off(11) && off(12) && !off(13));
    assert_eq!(kinds(&read), [LossKind::CalendarException]);
}

#[test]
fn mpx005_what_the_format_cannot_tell_is_named_when_written() {
    let start = Instant::from_millis(1_500).unwrap();
    let end = Instant::from_millis(7_200_000).unwrap();
    let plan = Plan::new(vec![Task::timed(id("a"), "Old", start, end)], Vec::new()).unwrap();
    let plan = plan
        .with_resources(
            vec![Resource::new(id("r"), "Ada", 480)],
            vec![Assignment::work(id("x"), id("a"), id("r"), 90)],
        )
        .unwrap();
    let calendar = WorkCalendar::default().holiday(Date::new(1970, 5, 1).unwrap());
    let with = WriteProject {
        name: "",
        zone: &Zone::utc(),
        calendar: &calendar,
        baseline: None,
    };
    let (text, losses) = write_project(&plan, with);
    let kinds: Vec<LossKind> = losses.iter().map(|l| l.kind).collect();
    assert_eq!(
        kinds,
        [
            LossKind::AssumedHours,
            LossKind::WrittenException,
            LossKind::WorkAmount,
            LossKind::Milliseconds,
            LossKind::Years
        ]
    );
    // Identities that are no numbers become numbers from 1 on.
    let back = read(&text).unwrap();
    assert_eq!(back.plan.tasks()[0].id(), &id("1"));
    let units = back.plan.assignments()[0].units();
    assert!(matches!(units, Units::Share { permille: 188 }), "{units:?}");
}

#[test]
fn mpx020_other_text_is_refused() {
    let line = |text: &str| match read(text) {
        Err(ExchangeError::Xml { line }) => line,
        other => panic!("{other:?}"),
    };
    assert_eq!(line(""), 1);
    assert_eq!(line("<Project>\n<Tasks></Project>"), 2);
    assert_eq!(
        line("<!DOCTYPE p [<!ENTITY a \"b\">]>\n<Project>&a;</Project>"),
        1
    );
    assert_eq!(read("<html/>").unwrap_err(), ExchangeError::NotAProject);
    let small = ExchangeLimits { bytes: 5, items: 1 };
    let limit = |limit| ExchangeError::Model(ModelError::LimitExceeded { limit });
    let zone = Zone::utc();
    let refused = |text: &str, limits| read_project(text, &zone, limits).unwrap_err();
    assert_eq!(refused("<Project/>", small), limit("exchange_bytes"));
    let two = "<Project><Tasks><Task/><Task/></Tasks></Project>";
    let small = ExchangeLimits {
        bytes: 500,
        items: 1,
    };
    assert_eq!(refused(two, small), limit("exchange_items"));
    let twice = format!(
        "<Project><Tasks>{}{}</Tasks></Project>",
        task(1, ""),
        task(1, "")
    );
    let error = ExchangeError::Model(ModelError::DuplicateId { id: id("1") });
    assert_eq!(read(&twice).unwrap_err(), error);
    // An empty project is one.
    assert!(project("").plan.tasks().is_empty());
}

/// Texts that make a parser slow or fill its stack end at once.
#[test]
#[allow(clippy::disallowed_methods)] // The time is what is tested.
fn mpx021_hostile_text_takes_no_time() {
    let wide: String = (0..300_000).map(|n| format!(" a{n}=\">\"")).collect();
    let spaces: String = (0..50_000)
        .map(|n| format!("<a xmlns:b{n}=\"c{n}\"/>"))
        .collect();
    let hidden = format!("<Project><!-- {} --></Project>", "<a>".repeat(100_000));
    let exceptions: String = (0..40_000)
        .map(|n| {
            format!(
                "<Calendar><UID>{n}</UID><BaseCalendarUID>-1</BaseCalendarUID><Exceptions><Exception><TimePeriod>\
                 <FromDate>2000-01-01T00:00:00</FromDate><ToDate>2009-12-31T00:00:00</ToDate></TimePeriod>\
                 </Exception></Exceptions></Calendar>"
            )
        })
        .collect();
    let links: String = (1..=300)
        .map(|to| {
            let links: String = (1..=300)
                .filter(|from| *from != to)
                .take(150)
                .map(|from| {
                    format!(
                        "<PredecessorLink><PredecessorUID>{from}</PredecessorUID></PredecessorLink>"
                    )
                })
                .collect();
            task(to, &links)
        })
        .collect();
    let long = format!(
        "<Task><UID>1</UID><Name>{}</Name></Task>",
        "x".repeat(20_000_000)
    );
    for (text, fine) in [
        ("<a>".repeat(1_000_000), false),
        ("<".repeat(1_000_000), false),
        ("<!--".repeat(1_000_000), false),
        ("<a '".repeat(1_000_000), false),
        (format!("<Project{wide}/>"), false),
        (format!("<Project>{spaces}</Project>"), false),
        (hidden, true),
        (
            format!("<Project><Calendars>{exceptions}</Calendars></Project>"),
            true,
        ),
        (format!("<Project><Tasks>{links}</Tasks></Project>"), true),
        (format!("<Project><Tasks>{long}</Tasks></Project>"), true),
    ] {
        let begun = std::time::Instant::now();
        assert_eq!(read(&text).is_ok(), fine);
        assert!(begun.elapsed().as_secs() < 5, "{} bytes", text.len());
    }
}

/// Calendars that many others and many resources use are not copied without end.
#[test]
#[allow(clippy::disallowed_methods)] // The time is what is tested.
fn mpx021_shared_calendars_stay_small() {
    let period = "<Exception><TimePeriod><FromDate>2000-01-01T00:00:00</FromDate>\
                  <ToDate>2009-12-31T00:00:00</ToDate></TimePeriod></Exception>";
    // Later exceptions take the place of the same days, so each spans ten years of its own.
    let long: String = (0..50)
        .map(|n| period.replace("200", &format!("{}", 200 + n)))
        .collect();
    let base = format!(
        "<Calendar><UID>1</UID><BaseCalendarUID>-1</BaseCalendarUID><Exceptions>{long}</Exceptions></Calendar>"
    );
    let derived: String = (2..40_000)
        .map(|n| format!("<Calendar><UID>{n}</UID><BaseCalendarUID>1</BaseCalendarUID></Calendar>"))
        .collect();
    let people: String = (1..=40_000)
        .map(|n| format!("<Resource><UID>{n}</UID><CalendarUID>1</CalendarUID></Resource>"))
        .collect();
    let begun = std::time::Instant::now();
    let read = project(&format!(
        "<Calendars>{base}{derived}</Calendars><Resources>{people}</Resources>"
    ));
    assert!(begun.elapsed().as_secs() < 10, "{:?}", begun.elapsed());
    assert_eq!(kinds(&read), [LossKind::CalendarException]);
    let copied: usize = read
        .plan
        .resources()
        .iter()
        .filter_map(|r| r.work_calendar())
        .map(|c| c.exceptions().count())
        .sum();
    assert!((100_000..=1_000_000).contains(&copied), "{copied}");
}

/// Deep levels end at the hundredth, read and written.
#[test]
fn mpx022_levels_have_an_end() {
    let tasks: String = (1..=20_000)
        .map(|n| task(n, &format!("<OutlineLevel>{n}</OutlineLevel>")))
        .collect();
    let read = project(&format!("<Tasks>{tasks}</Tasks>"));
    let depth = |plan: &Plan| {
        let all = 0..plan.tasks().len();
        all.map(|at| plan.depth_of(at)).max()
    };
    assert_eq!(depth(&read.plan), Some(99));
    let loss = &read.losses[0];
    assert_eq!((loss.kind, loss.count), (LossKind::Depth, 19_900));

    let mut deep = vec![Task::group(id("1"), "")];
    for n in 2..=20_000 {
        deep.push(Task::group(id(&n.to_string()), "").parent(id(&(n - 1).to_string())));
    }
    let plan = Plan::new(deep, Vec::new()).unwrap();
    let with = WriteProject {
        name: "",
        zone: &Zone::utc(),
        calendar: &WorkCalendar::default(),
        baseline: None,
    };
    let (text, losses) = write_project(&plan, with);
    assert!(text.len() < 30_000_000, "{}", text.len());
    assert!(
        losses
            .iter()
            .any(|l| l.kind == LossKind::Depth && l.count == 19_900)
    );
}

/// Every kind of rule comes back, also for a milestone, in groups and where a day ends at midnight.
#[test]
fn mpx009_rules_and_deadlines_come_back() {
    let mut tasks = Vec::new();
    for (at, kind) in ConstraintKind::ALL.into_iter().enumerate() {
        for (more, number) in [(1, 6), (2, 9), (3, 15)] {
            let uid = (at * 10 + more).to_string();
            tasks.push(match more {
                1 => Task::days(id(&uid), "Days", day(2), day(7)),
                2 => Task::milestone(id(&uid), "Milestone", day(9)),
                _ => Task::group(id(&uid), "Open"),
            });
            let task = tasks.pop().unwrap().deadline(day(number));
            tasks.push(task.constraint(rule(kind, number)));
        }
    }
    let plan = Plan::new(tasks, Vec::new()).unwrap();
    let late = WorkCalendar::default()
        .hours(&[WorkInterval::new(0, 1440)])
        .unwrap()
        .hours_on(Weekday::Monday, &[WorkInterval::new(600, 1200)])
        .unwrap();
    for calendar in [full().1, late] {
        let with = WriteProject {
            name: "",
            zone: &Zone::utc(),
            calendar: &calendar,
            baseline: None,
        };
        let (text, losses) = write_project(&plan, with);
        assert_eq!(losses, []);
        let back = read(&text).unwrap();
        assert_eq!(back.losses, []);
        assert_eq!(back.plan.tasks(), plan.tasks());
    }
}

/// A midnight is the end of the day before in this calendar, but not for a milestone.
#[test]
fn mpx009_a_milestone_keeps_the_day_of_its_rule() {
    let whole = WorkCalendar::default()
        .hours(&[WorkInterval::new(0, 1440)])
        .unwrap();
    for kind in ConstraintKind::ALL {
        let done = Task::milestone(id("1"), "Done", day(11)).deadline(day(11));
        let plan = Plan::new(vec![done.constraint(rule(kind, 11))], Vec::new()).unwrap();
        let back = back(&plan, &whole);
        assert_eq!(back.losses, []);
        assert_eq!(back.plan.tasks(), plan.tasks());
    }
}

/// From midnight to midnight is whole days, but pauses of hours need the times.
#[test]
fn mpx010_hours_of_pause_keep_the_times_of_the_task() {
    let at = |text: &str| Instant::parse(text).unwrap();
    let pause = Timing::Times {
        start: at("2026-03-03T09:00:00Z"),
        end: at("2026-03-03T15:00:00Z"),
    };
    let (start, end) = (at("2026-03-02T00:00:00Z"), at("2026-03-05T00:00:00Z"));
    let task = Task::timed(id("1"), "Nights", start, end).pauses([pause]);
    let plan = Plan::new(vec![task], Vec::new()).unwrap();
    let back = back(&plan, &project("").calendar);
    assert_eq!(back.losses, []);
    assert_eq!(back.plan.tasks(), plan.tasks());
}

/// 40 hours in five days with a week of pause between them are full days of work.
#[test]
fn mpx011_paused_days_do_no_work() {
    let pause = Timing::Days {
        start: day(4),
        end: day(11),
    };
    let task = Task::days(id("1"), "Walls", day(2), day(14)).pauses([pause]);
    let plan = Plan::new(vec![task], Vec::new()).unwrap();
    let plan = plan
        .with_resources(
            vec![Resource::new(id("1"), "Ada", 480)],
            vec![Assignment::work(id("1"), id("1"), id("1"), 2400)],
        )
        .unwrap();
    let back = back(&plan, &project("").calendar);
    let units = back.plan.assignments()[0].units();
    assert!(
        matches!(units, Units::Share { permille: 1000 }),
        "{units:?}"
    );
}

#[test]
fn mpx009_what_a_rule_says_besides_its_day_is_named() {
    let rule = |kind: u8, time: &str| {
        let date = format!("<ConstraintDate>2026-03-{time}</ConstraintDate>");
        project(&format!(
            "<Tasks>{}</Tasks>",
            task(1, &format!("<ConstraintType>{kind}</ConstraintType>{date}"))
        ))
    };
    let kept = |read: &ReadProject| read.plan.tasks()[0].constrained().map(|c| c.date);
    let read = rule(4, "10T09:00:00");
    assert_eq!(
        (kept(&read), kinds(&read)),
        (Some(day(10)), vec![LossKind::Constraint])
    );
    // The end of a day as a start and the start of one as an end are whole days where they can be.
    let read = rule(7, "10T17:00:00");
    assert_eq!((kept(&read), kinds(&read)), (Some(day(10)), vec![]));
    for unknown in [
        rule(1, "10T08:00:00"),
        rule(9, "10T08:00:00"),
        rule(2, "77"),
    ] {
        assert_eq!(
            (kept(&unknown), kinds(&unknown)),
            (None, vec![LossKind::Constraint])
        );
    }
}

/// Work as Project tells it: day by day, with nothing or zero hours for a pause.
#[test]
fn mpx010_pauses_come_from_the_work_of_the_assignments() {
    let days = [
        work(2, "02T08:00:00", "03T08:00:00", 8),
        work(1, "03T08:00:00", "03T17:00:00", 8),
        work(1, "04T08:00:00", "05T17:00:00", 0),
        work(1, "06T08:00:00", "06T17:00:00", 8),
        work(1, "09T08:00:00", "09T17:00:00", 8),
        work(1, "11T08:00:00", "11T17:00:00", 8),
        // A baseline is no work.
        work(4, "10T08:00:00", "10T17:00:00", 8),
    ]
    .concat();
    let read = |assignments: &str| {
        let calendar = "<Calendars><Calendar><UID>5</UID><Exceptions><Exception><TimePeriod>\
             <FromDate>2026-03-04T00:00:00</FromDate><ToDate>2026-03-05T23:59:00</ToDate></TimePeriod>\
             <Type>1</Type><DayWorking>0</DayWorking></Exception></Exceptions></Calendar></Calendars>";
        project(&format!(
            "{calendar}<Tasks>{}</Tasks><Resources><Resource><UID>1</UID><Type>1</Type>\
             <CalendarUID>5</CalendarUID></Resource><Resource><UID>2</UID><Type>1</Type></Resource>\
             <Resource><UID>3</UID><Type>0</Type></Resource></Resources>\
             <Assignments>{assignments}</Assignments>",
            task(1, &dates("02T08:00:00", "11T17:00:00"))
        ))
    };
    let of_days = |start, end| Timing::Days {
        start: day(start),
        end: day(end),
    };
    let first = of_days(4, 6);
    let second = of_days(10, 11);
    let found = read(&assignment(1, 1, -65_535, &days));
    assert_eq!(found.plan.tasks()[0].paused(), [first, second]);
    assert_eq!(kinds(&found), [LossKind::Material]);
    // Free days of the person are no pause.
    let found = read(&assignment(1, 1, 1, &days));
    assert_eq!(found.plan.tasks()[0].paused(), [second]);
    // Somebody else works meanwhile; material does not.
    let whole = work(1, "02T08:00:00", "11T17:00:00", 64);
    let two = |other| assignment(1, 1, 2, &days) + &assignment(2, 1, other, &whole);
    assert_eq!(read(&two(1)).plan.tasks()[0].paused(), []);
    assert_eq!(read(&two(3)).plan.tasks()[0].paused(), [first, second]);
    // Part of a day makes it a task with times.
    let hours =
        work(1, "02T08:00:00", "02T10:00:00", 2) + &work(1, "02T14:00:00", "11T17:00:00", 9);
    let found = read(&assignment(1, 1, 2, &hours));
    let at = |text: &str| Instant::parse(text).unwrap();
    let task = &found.plan.tasks()[0];
    assert_eq!(
        (task.timing().unwrap(), task.paused()),
        (
            Timing::Times {
                start: at("2026-03-02T08:00:00Z"),
                end: at("2026-03-11T17:00:00Z")
            },
            &[Timing::Times {
                start: at("2026-03-02T10:00:00Z"),
                end: at("2026-03-02T14:00:00Z")
            }][..]
        )
    );
    // Work outside the task.
    let outside = days + &work(1, "20T08:00:00", "20T17:00:00", 8);
    let found = read(&assignment(1, 1, 2, &outside));
    assert_eq!(found.plan.tasks()[0].paused(), []);
    assert_eq!(kinds(&found), [LossKind::Material, LossKind::Pause]);
}

#[test]
fn mpx010_a_pause_without_work_to_leave_out_is_named() {
    let pause = Timing::Days {
        start: day(7),
        end: day(9),
    };
    let paused = Task::days(id("1"), "Weekend", day(2), day(12)).pauses([pause]);
    let plan = Plan::new(vec![paused], Vec::new()).unwrap();
    let (_, calendar, _) = full();
    let calendar = calendar.exception(day(8), &[]).unwrap();
    let with = WriteProject {
        name: "",
        zone: &Zone::utc(),
        calendar: &calendar,
        baseline: None,
    };
    let (text, losses) = write_project(&plan, with);
    let kinds: Vec<LossKind> = losses.iter().map(|l| l.kind).collect();
    assert_eq!(kinds, [LossKind::Pause]);
    assert_eq!(read(&text).unwrap().plan.tasks()[0].paused(), []);
}

/// A calendar without work and gaps of centuries take no time.
#[test]
#[allow(clippy::disallowed_methods)] // The time is what is tested.
fn mpx021_gaps_without_work_take_no_time() {
    let free: String = (1..=7)
        .map(|day| format!("<WeekDay><DayType>{day}</DayType><DayWorking>0</DayWorking></WeekDay>"))
        .collect();
    let data = |year: u32| {
        format!(
            "<TimephasedData><Type>1</Type><Start>{year}-01-01T08:00:00</Start>\
             <Finish>{year}-01-01T17:00:00</Finish><Value>PT8H0M0S</Value></TimephasedData>"
        )
    };
    let work = data(1000) + &data(9000);
    let tasks: String = (1..=20_000)
        .map(|uid| task(uid, &dates("02T08:00:00", "11T17:00:00")))
        .collect();
    let assignments: String = (1..=20_000).map(|n| assignment(n, n, -1, &work)).collect();
    let begun = std::time::Instant::now();
    let read = project(&format!(
        "<CalendarUID>1</CalendarUID><Calendars><Calendar><UID>1</UID><WeekDays>{free}</WeekDays>\
         </Calendar></Calendars><Tasks>{tasks}</Tasks><Assignments>{assignments}</Assignments>"
    ));
    assert_eq!(kinds(&read), [LossKind::Pause]);
    // All gaps of a file share one number of days to look at, which a busy machine takes some seconds
    // for. Without it, these gaps take hours.
    assert!(begun.elapsed().as_secs() < 30);
}
