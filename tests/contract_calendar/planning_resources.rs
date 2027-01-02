//! `planning-views@v3`: who works how much, for reading (J1).

use rune_kit_extended::model::plan::{Assignment, Plan, Resource, Task};
use rune_kit_extended::rune::{ElementInfo, Key, Mods};
use rune_kit_extended::view::planning::{BucketSize, ResourceEvent, ResourceState};

use crate::bench::{day, day_text, letter, mark, middle, name, press_on, shows, texts};
use crate::planning_desk::{
    PlanDesk, Window, assert_dashed, calendar, cell, enter, forget, has_numbers, look, numbers,
    open, picture, reach, seen_parts, signs, within,
};
use crate::planning_model::{days, id, person, work};
use crate::support::{press, press_with, settle};

pub const MONDAY: &str = "2026-03-02";
pub const TUESDAY: &str = "2026-03-03";
pub const WEDNESDAY: &str = "2026-03-04";
pub const THURSDAY: &str = "2026-03-05";
pub const FRIDAY: &str = "2026-03-06";

pub fn plan_of(tasks: Vec<Task>, people: Vec<Resource>, all: Vec<Assignment>) -> Plan {
    Plan::new(tasks, Vec::new())
        .unwrap()
        .with_resources(people, all)
        .unwrap()
}

pub fn state(tasks: Vec<Task>, people: &[&str], all: Vec<Assignment>) -> ResourceState {
    let people = people.iter().map(|p| person(p)).collect();
    let mut state = ResourceState::new("plan", plan_of(tasks, people, all), crate::bench::berlin());
    state.set_calendar(calendar());
    state.show(day(MONDAY));
    state
}

/// Ann works half a day on Monday, a whole one on Tuesday and nine hours on Wednesday; Bo has one
/// and a half hours on Monday.
fn week() -> ResourceState {
    state(
        vec![
            days("half", MONDAY, TUESDAY),
            days("whole", TUESDAY, WEDNESDAY),
            days("much", WEDNESDAY, THURSDAY),
        ],
        &["ann", "bo"],
        vec![
            work("a", "half", "ann", 240),
            work("b", "whole", "ann", 480),
            work("c", "much", "ann", 540),
            work("d", "half", "bo", 90),
        ],
    )
}

/// Puts the cursor of the keys on a cell by pressing it.
fn stand_on(rt: &mut Window<ResourceState>, who: &str, date: &str) {
    let found = cell(rt, who, date);
    press_on(rt, &found);
    enter(rt);
    assert_eq!(rt.state.state.cursor(), Some((&id(&who[1..]), day(date))));
    forget(rt);
}

/// `PLV-020`, J1: a row for each resource with name and capacity, columns for days.
#[test]
fn plv020_a_row_for_each_resource() {
    let rt = open(PlanDesk::new(week()));
    let (ann, bo) = (cell(&rt, "%ann", MONDAY), cell(&rt, "%bo", MONDAY));
    assert!(
        bo.rect[1] >= ann.rect[1] + ann.rect[3] - 1.0,
        "each has a row of its own"
    );
    assert!(shows(&rt, "%ann") && shows(&rt, "%bo"));
    let row = |e: &ElementInfo| (middle(e.rect).1 - middle(ann.rect).1).abs() < ann.rect[3] / 2.0;
    let left = |e: &ElementInfo| e.rect[0] + e.rect[2] <= ann.rect[0] + 1.0;
    let all = rt.elements().into_iter().filter(|e| row(e) && left(e));
    let words: String = all
        .flat_map(|e| [e.text, e.accessible_name])
        .flatten()
        .collect();
    assert!(
        words.contains("%ann") && has_numbers(&words, &["8"]),
        "name and eight hours: {words}"
    );
    let tuesday = cell(&rt, "%ann", TUESDAY);
    assert!(
        tuesday.rect[0] >= ann.rect[0] + ann.rect[2] - 1.0,
        "each day has a column of its own"
    );
}

/// `PLV-020`: weeks, from Monday or from the day that the host says.
#[test]
fn plv020_weeks_start_as_the_host_says() {
    for (sunday_first, start, other) in
        [(false, MONDAY, "2026-03-01"), (true, "2026-03-01", MONDAY)]
    {
        let mut desk = PlanDesk::new(week());
        desk.sunday_first = sunday_first;
        let mut rt = open(desk);
        enter(&mut rt);
        letter(&mut rt, "-");
        assert_eq!(rt.state.state.bucket(), BucketSize::Week);
        assert!(
            rt.state
                .events
                .contains(&ResourceEvent::BucketChanged(BucketSize::Week))
        );
        assert!(
            shows(&rt, &day_text(day(start))),
            "{start} begins a column: {:#?}",
            texts(&rt)
        );
        assert!(!shows(&rt, &day_text(day(other))), "{other} begins none");
        letter(&mut rt, "+");
        assert_eq!(rt.state.state.bucket(), BucketSize::Day);
    }
}

/// `PLV-021`, J1: load and capacity in hours and minutes.
#[test]
fn plv021_a_cell_shows_load_and_capacity() {
    let rt = open(PlanDesk::new(week()));
    let words = name(&cell(&rt, "%bo", MONDAY)).to_owned();
    assert!(
        has_numbers(&words, &["1", "30", "8"]),
        "1 h 30 of 8 h: {words}"
    );
    let free = name(&cell(&rt, "%bo", TUESDAY)).to_owned();
    assert!(has_numbers(&free, &["0", "8"]), "nothing of 8 h: {free}");
}

/// `PLV-021`: the bar of a full day is twice as long as that of half a day.
#[test]
fn plv021_the_bar_stands_for_the_load() {
    let rt = open(PlanDesk::new(week()));
    let sizes = |date| {
        let parts = within(&rt, &cell(&rt, "%ann", date)).into_iter();
        parts
            .filter(|e| e.role != "text")
            .map(|e| [e.rect[2], e.rect[3]])
            .collect::<Vec<_>>()
    };
    let (half, full) = (sizes(MONDAY), sizes(TUESDAY));
    let twice = |a: f32, b: f32| a > 1.0 && (b / a - 2.0).abs() < 0.1;
    let found = half.iter().any(|a| {
        let same = |b: &&[f32; 2]| {
            (twice(a[0], b[0]) && a[1] == b[1]) || (twice(a[1], b[1]) && a[0] == b[0])
        };
        full.iter().any(|b| same(&b))
    });
    assert!(found, "half a day {half:?}, a full one {full:?}");
}

/// `PLV-022`, J1: too much is told by a sign, a border and text, not by color alone.
#[test]
fn plv022_too_much_has_a_sign_and_a_border() {
    let rt = open(PlanDesk::new(week()));
    let (full, over) = (cell(&rt, "%ann", TUESDAY), cell(&rt, "%ann", WEDNESDAY));
    assert!(signs(&rt, &over) > signs(&rt, &full), "a sign of its own");
    let borders = |whole: &ElementInfo| {
        let parts = within(&rt, whole).into_iter();
        parts
            .filter_map(|e| e.border_color.map(|c| format!("{c:?} {:?}", e.inset)))
            .collect::<Vec<_>>()
    };
    let usual = borders(&full);
    assert!(
        borders(&over).iter().any(|b| !usual.contains(b)),
        "a border of its own"
    );
    assert!(name(&over).contains(&mark("plan_over")), "{}", name(&over));
    assert!(!name(&full).contains(&mark("plan_over")));
}

/// `PLV-022`, J1: 5 times 110 minutes are 550, 70 more than 480: 1 h 10 too much; three tasks by
/// title and two as a number.
#[test]
fn plv022_the_name_says_by_how_much_and_which_tasks() {
    let tasks = (0..5)
        .map(|n| {
            days(
                &format!("t{}", ["a", "b", "c", "d", "e"][n]),
                MONDAY,
                TUESDAY,
            )
        })
        .collect();
    let all = ["a", "b", "c", "d", "e"]
        .iter()
        .map(|n| work(n, &format!("t{n}"), "ann", 110))
        .collect();
    let rt = open(PlanDesk::new(state(tasks, &["ann"], all)));
    let words = name(&cell(&rt, "%ann", MONDAY)).to_owned();
    assert!(
        has_numbers(&words, &["1", "10", "2"]),
        "1 h 10 too much and 2 more tasks: {words}"
    );
    assert_eq!(words.matches("#t").count(), 3, "three titles: {words}");

    let rt = open(PlanDesk::new(week()));
    let words = name(&cell(&rt, "%ann", WEDNESDAY)).to_owned();
    assert!(words.contains("#much"), "{words}");
}

/// `PLV-008`, `PLV-022`, J1: a week with room keeps the conflict of its Wednesday.
#[test]
fn plv022_a_week_keeps_the_conflict() {
    let mut rt = open(PlanDesk::new(week()));
    enter(&mut rt);
    letter(&mut rt, "-");
    let week = name(&cell(&rt, "%ann", MONDAY)).to_owned();
    // 4 + 8 + 9 = 21 of 40 hours.
    assert!(has_numbers(&week, &["21", "40"]), "{week}");
    assert!(week.contains("~plan_over"), "{week}");
    let other = name(&cell(&rt, "%bo", MONDAY)).to_owned();
    assert!(!other.contains("~plan_over"), "{other}");
}

/// `PLV-023`, `PLV-050`, J1: by keys to a cell, its tasks with amounts below the rows, one becomes
/// current, and back.
#[test]
fn plv023_the_tasks_of_a_cell_by_keyboard() {
    let plan = state(
        vec![
            days("long", MONDAY, FRIDAY),
            days("short", TUESDAY, WEDNESDAY),
        ],
        &["ann", "bo"],
        vec![
            work("a", "long", "ann", 480),
            work("b", "short", "ann", 420),
        ],
    );
    let mut rt = open(PlanDesk::new(plan));
    stand_on(&mut rt, "%ann", MONDAY);
    press(&mut rt, Key::Right);
    assert_eq!(
        rt.state.events,
        [ResourceEvent::CursorMoved {
            resource: id("ann"),
            date: day(TUESDAY)
        }]
    );
    forget(&mut rt);
    let lowest = cell(&rt, "%bo", TUESDAY);
    let titled = |rt: &Window<ResourceState>, title| {
        let all = seen_parts(rt, &[title]).into_iter();
        all.filter(|e| e.rect[1] >= lowest.rect[1] + lowest.rect[3] - 1.0)
            .collect::<Vec<_>>()
    };
    assert!(titled(&rt, "#short").is_empty());
    press(&mut rt, Key::Enter);
    let opened = ResourceEvent::Opened {
        resource: id("ann"),
        date: day(TUESDAY),
    };
    assert_eq!(rt.state.events, [opened]);
    let (long, short) = (titled(&rt, "#long"), titled(&rt, "#short"));
    // 480 minutes over four days are two hours.
    assert!(
        long.iter().any(|e| has_numbers(name(e), &["2"])),
        "{long:#?}"
    );
    assert!(
        short.iter().any(|e| has_numbers(name(e), &["7"])),
        "{short:#?}"
    );

    reach(&mut rt, "#short");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.state.current(), Some(&id("short")));
    assert!(
        rt.state
            .events
            .contains(&ResourceEvent::CurrentChanged(id("short")))
    );
    press(&mut rt, Key::Escape);
    assert!(rt.state.events.contains(&ResourceEvent::Closed));
    assert!(titled(&rt, "#long").is_empty());
}

/// `PLV-024`: the column of today has a dot, the date in the accent color and a name; without today
/// there is nothing of it, and it does not look like a cell with too much.
#[test]
fn plv024_the_column_of_today() {
    let header = |rt: &Window<ResourceState>| {
        let mut all = seen_parts(rt, &[&day_text(day(TUESDAY))]).into_iter();
        let marks = [mark("gantt_today"), mark("plan_today_on")];
        let found = all.find(|e| marks.iter().any(|m| name(e).contains(m)));
        found.unwrap_or_else(|| panic!("no header of today in {:#?}", texts(rt)))
    };
    let mut desk = PlanDesk::new(week());
    desk.today = Some(day(TUESDAY));
    let rt = open(desk);
    let today = header(&rt);
    assert!(
        !name(&today).contains('%'),
        "it is no cell: {}",
        name(&today)
    );
    let parts = within(&rt, &today);
    let over = within(&rt, &cell(&rt, "%ann", WEDNESDAY));
    let borders: Vec<_> = over.iter().filter_map(|e| e.border_color).collect();
    let plain = within(&rt, &cell(&rt, "%ann", TUESDAY));
    let own = |c: &rune_kit_extended::rune::Color| {
        borders.contains(c) && !plain.iter().any(|e| e.border_color == Some(*c))
    };
    assert!(
        !parts.iter().filter_map(|e| e.border_color).any(|c| own(&c)),
        "no border of too much"
    );
    let ink = |parts: &[ElementInfo]| parts.iter().find_map(|e| e.text.as_ref().and(e.text_color));
    let before = open(PlanDesk::new(week()));
    let same_place = |e: &ElementInfo| e.rect == today.rect;
    let old = before.elements().into_iter().find(same_place);
    let old = old.map(|e| within(&before, &e)).unwrap_or_default();
    assert_ne!(ink(&parts), ink(&old), "the date has another color");
    let colors = rune_kit_extended::rune_kit::Kit::neutral(false).c;
    let accents = [colors.text_accent, colors.icon_accent, colors.bg_accent];
    let date = ink(&parts).unwrap();
    assert!(
        accents.contains(&date),
        "{date:?} is no accent of {accents:?}"
    );
    assert!(parts.len() > old.len(), "a dot");
    assert!(!shows(&before, &mark("gantt_today")) && !shows(&before, &mark("plan_today_on")));
}

/// `PLV-059`: a cell with a task that waits is dashed and says how many.
#[test]
fn plv059_cells_with_tasks_that_wait() {
    let plan = || {
        state(
            vec![
                days("one", MONDAY, TUESDAY),
                days("two", MONDAY, TUESDAY),
                days("free", WEDNESDAY, THURSDAY),
            ],
            &["ann"],
            vec![
                work("a", "one", "ann", 60),
                work("b", "two", "ann", 60),
                work("c", "free", "ann", 60),
            ],
        )
    };
    let counted = |ids: &[&str]| {
        let mut desk = PlanDesk::new(plan());
        desk.pending = ids.iter().map(|i| id(i)).collect();
        let mut rt = open(desk);
        let (waits, free) = (cell(&rt, "%ann", MONDAY), cell(&rt, "%ann", WEDNESDAY));
        assert!(!name(&free).contains(&mark("plan_pending_count")));
        let picture = picture(&mut rt);
        assert_eq!(picture.strokes(free.rect), 0);
        (waits, picture)
    };
    let (none, _) = counted(&[]);
    assert!(!name(&none).contains(&mark("plan_pending_count")));
    let (one, seen) = counted(&["one"]);
    assert!(
        name(&one).contains(&mark("plan_pending_count")),
        "{}",
        name(&one)
    );
    assert_dashed(&seen, one.rect, "the cell");
    let (two, _) = counted(&["one", "two"]);
    // The counts differ, the words do not (`PLV-056`).
    let words = |e: &ElementInfo| {
        name(e)
            .chars()
            .filter(|c| !c.is_ascii_digit())
            .collect::<String>()
    };
    assert_eq!(words(&one), words(&two));
    let count = |e: &ElementInfo, n: &str| numbers(name(e)).iter().filter(|f| *f == n).count();
    assert_eq!(
        count(&two, "2"),
        count(&one, "2") + 1,
        "{} and {}",
        name(&one),
        name(&two)
    );
}

/// The keys of the contract: Home, End, PageUp, PageDown, the arrows and the shown time.
#[test]
fn plv053_the_keys_of_the_resource_view() {
    let people: Vec<String> = (0..40).map(|n| format!("p{n:02}")).collect();
    let names: Vec<&str> = people.iter().map(String::as_str).collect();
    let all = vec![work("a", "t", "p00", 60)];
    let mut rt = open(PlanDesk::new(state(
        vec![days("t", MONDAY, TUESDAY)],
        &names,
        all,
    )));
    stand_on(&mut rt, "%p00", TUESDAY);
    let at = |rt: &Window<ResourceState>| {
        let (who, date) = rt.state.state.cursor().unwrap();
        (who.as_str().to_owned(), date)
    };
    press(&mut rt, Key::Down);
    assert_eq!(at(&rt), ("p01".to_owned(), day(TUESDAY)));
    assert!(
        crate::bench::said(&mut rt).contains("%p01"),
        "where the user is"
    );
    press(&mut rt, Key::Up);
    press(&mut rt, Key::Left);
    assert_eq!(at(&rt), ("p00".to_owned(), day(MONDAY)));
    press(&mut rt, Key::PageDown);
    let (far, _) = at(&rt);
    assert!(far.as_str() > "p01", "{far}");
    press(&mut rt, Key::PageUp);
    assert_eq!(at(&rt).0, "p00");
    press(&mut rt, Key::End);
    let last = at(&rt).1;
    assert!(last > day(TUESDAY));
    press(&mut rt, Key::Home);
    assert!(at(&rt).1 <= day(MONDAY));
    forget(&mut rt);
    press_with(
        &mut rt,
        Key::Right,
        Mods {
            shift: true,
            ..Mods::default()
        },
    );
    let scrolled = |e: &&ResourceEvent| matches!(e, ResourceEvent::Scrolled(_));
    assert_eq!(rt.state.events.iter().filter(scrolled).count(), 1);
}

/// `PLV-051`, J1: the host makes a task current; the view marks
/// it where it is shown.
#[test]
fn plv051_the_current_task_is_marked_in_its_cells() {
    let mut rt = open(PlanDesk::new(week()));
    let place = cell(&rt, "%ann", TUESDAY).rect;
    let before = look(&rt, place);
    assert!(rt.state.state.go_to(&id("whole")));
    settle(&mut rt);
    let after = look(&rt, cell(&rt, "%ann", TUESDAY).rect);
    assert_ne!(before, after, "the cell of the current task");
}
