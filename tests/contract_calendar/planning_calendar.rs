//! `planning-views@v3`: the month and the week of a plan, and moving its tasks there (J2, J7).

use rune_kit_extended::model::plan::{Plan, Task};
use rune_kit_extended::rune::{ElementInfo, Key};
use rune_kit_extended::view::planning::{CalendarEvent, CalendarMode, CalendarState};

use crate::bench::{
    berlin, control, day, day_text, drag, hold, letter, mark, middle, name, press_at, press_on,
    texts,
};
use crate::planning_desk::{
    PlanDesk, Window, assert_dashed, boxes, calendar, enter, forget, has_numbers, is_previewed,
    look, new_days, numbers, open, open_phone, picture, plan_proposals, reach, reason, seen_parts,
    signs, stand, to_days, told, tool, use_tool,
};
use crate::planning_model::{days, id};
use crate::support::{press, settle, swipe};

type Month = Window<CalendarState>;

pub fn month(tasks: Vec<Task>) -> CalendarState {
    let mut state = CalendarState::new("plan", Plan::new(tasks, Vec::new()).unwrap(), berlin());
    state.set_calendar(calendar());
    state.show(day("2026-03-03"));
    state
}

/// `walls` from Tuesday 3 to Thursday 5, `roof` from Thursday 12 to Tuesday 17 March.
fn two() -> CalendarState {
    month(vec![
        days("walls", "2026-03-03", "2026-03-06"),
        days("roof", "2026-03-12", "2026-03-18"),
    ])
}

fn dates_of(part: &ElementInfo) -> Vec<String> {
    let all = name(part)
        .split('<')
        .skip(1)
        .filter_map(|t| t.split_once('>'));
    all.map(|(date, _)| date.to_owned()).collect()
}

/// The cells of the days with their dates: their names have one date and no task.
fn cells(rt: &Month) -> Vec<(String, ElementInfo)> {
    let mut found: std::collections::BTreeMap<String, ElementInfo> =
        std::collections::BTreeMap::new();
    for part in seen_parts(rt, &["<"]) {
        let dates = dates_of(&part);
        if dates.len() != 1 || name(&part).contains('#') || part.rect[2] > 400.0 {
            continue;
        }
        let area = |e: &ElementInfo| e.rect[2] * e.rect[3];
        let larger = found
            .get(&dates[0])
            .is_none_or(|old| area(&part) > area(old));
        if larger {
            found.insert(dates[0].clone(), part);
        }
    }
    found.into_iter().collect()
}

fn cell(rt: &Month, date: &str) -> ElementInfo {
    let all = cells(rt);
    let found = all
        .iter()
        .find(|(d, _)| d == date)
        .map(|(_, part)| part.clone());
    found.unwrap_or_else(|| {
        panic!(
            "no day {date} in {:?}",
            all.iter().map(|(d, _)| d).collect::<Vec<_>>()
        )
    })
}

/// The column of a day and the height of a bar in its week.
fn on(rt: &Month, bar: &ElementInfo, date: &str) -> (f32, f32) {
    (middle(cell(rt, date).rect).0, middle(bar.rect).1)
}

fn bar(rt: &Month, title: &str) -> ElementInfo {
    let all = seen_parts(rt, &[title]);
    all.into_iter()
        .next()
        .unwrap_or_else(|| panic!("no {title} in {:#?}", texts(rt)))
}

/// `PLV-030`, J2.1: whole weeks: March 2026 begins on a Sunday and ends on a Tuesday.
#[test]
fn plv030_a_month_as_whole_weeks() {
    for (sunday_first, first, last, count) in [
        (false, "2026-02-23", "2026-04-05", 42),
        (true, "2026-03-01", "2026-04-04", 35),
    ] {
        let mut desk = PlanDesk::new(two());
        desk.sunday_first = sunday_first;
        let rt = open(desk);
        let all = cells(&rt);
        assert_eq!(
            all.len(),
            count,
            "{:?}",
            all.iter().map(|(d, _)| d).collect::<Vec<_>>()
        );
        assert_eq!(
            (all[0].0.as_str(), all[count - 1].0.as_str()),
            (first, last)
        );
        let second = &all[7].1;
        assert!(
            (second.rect[0] - all[0].1.rect[0]).abs() < 1.0,
            "a week is a row"
        );
        assert!(second.rect[1] > all[0].1.rect[1] + 1.0);
    }
}

/// `PLV-030`, `PLV-050`, J2.3: a week, and the month again.
#[test]
fn plv030_a_week_of_the_day_under_the_cursor() {
    let mut rt = open(PlanDesk::new(two()));
    enter(&mut rt);
    assert_eq!(rt.state.state.mode(), CalendarMode::Month);
    letter(&mut rt, "w");
    assert_eq!(
        rt.state.events,
        [CalendarEvent::ModeChanged(CalendarMode::Week)]
    );
    let all: Vec<_> = cells(&rt).into_iter().map(|(date, _)| date).collect();
    assert_eq!(all.len(), 7);
    assert_eq!(
        (all[0].as_str(), all[6].as_str()),
        ("2026-03-02", "2026-03-08")
    );
    forget(&mut rt);
    letter(&mut rt, "m");
    assert_eq!(
        rt.state.events,
        [CalendarEvent::ModeChanged(CalendarMode::Month)]
    );
    assert_eq!(cells(&rt).len(), 42);
}

/// `PLV-031`, J2.1: a task goes on in the next week, with a sign at both ends; a phase and a task
/// without a time are not there.
#[test]
fn plv031_tasks_go_on_in_the_next_week() {
    let rt = open(PlanDesk::new(month(vec![
        Task::group(id("phase"), "#phase"),
        days("roof", "2026-03-12", "2026-03-18").parent(id("phase")),
        days("walls", "2026-03-03", "2026-03-06").parent(id("phase")),
        Task::group(id("idea"), "#idea"),
    ])));
    let roof = seen_parts(&rt, &["#roof"]);
    assert_eq!(roof.len(), 2, "{roof:#?}");
    let covers = |bar: &ElementInfo, first: &str, last: &str| {
        let (from, to) = (cell(&rt, first).rect, cell(&rt, last).rect);
        let (x, y) = middle(bar.rect);
        assert!(
            (bar.rect[0] - from[0]).abs() < 12.0,
            "from {first}: {:?} {from:?}",
            bar.rect
        );
        assert!(
            (bar.rect[0] + bar.rect[2] - to[0] - to[2]).abs() < 12.0,
            "to {last}"
        );
        assert!(
            x > from[0] && y > from[1] && y < from[1] + from[3],
            "in its week"
        );
    };
    covers(&roof[0], "2026-03-12", "2026-03-15");
    covers(&roof[1], "2026-03-16", "2026-03-17");
    let walls = bar(&rt, "#walls");
    covers(&walls, "2026-03-03", "2026-03-05");
    for half in &roof {
        assert!(
            signs(&rt, half) > signs(&rt, &walls),
            "a sign that it goes on: {half:#?}"
        );
    }
    let all = texts(&rt).join("\n");
    assert!(!all.contains("#phase") && !all.contains("#idea"), "{all}");
}

fn crowd(count: usize) -> Vec<Task> {
    (0..count)
        .map(|n| days(&format!("t{n:02}"), "2026-03-11", "2026-03-12"))
        .collect()
}

/// `PLV-032`, J2.2: bars side by side do not overlap, and what has no room is counted.
#[test]
fn plv032_more_tasks_than_there_is_room_for() {
    let mut tasks = crowd(20);
    tasks.push(days("long", "2026-03-10", "2026-03-14"));
    let rt = open(PlanDesk::new(month(tasks)));
    let bars: Vec<_> = seen_parts(&rt, &["#"])
        .into_iter()
        .filter(|e| e.rect[2] < 900.0)
        .collect();
    assert!(bars.len() > 1);
    for (n, a) in bars.iter().enumerate() {
        for b in &bars[n + 1..] {
            let apart = a.rect[0] + a.rect[2] <= b.rect[0] + 0.5
                || b.rect[0] + b.rect[2] <= a.rect[0] + 0.5
                || a.rect[1] + a.rect[3] <= b.rect[1] + 0.5
                || b.rect[1] + b.rect[3] <= a.rect[1] + 0.5;
            assert!(apart, "{} and {}", name(a), name(b));
        }
    }
    let more = rt.elements().into_iter().filter_map(|e| e.text);
    let more: Vec<_> = more.filter(|t| t.contains(&mark("plan_more"))).collect();
    // All 21 tasks are on the 11th, other days have `long` only.
    let hidden = (21 - bars.len()).to_string();
    assert_eq!(more.len(), 1, "{more:?}");
    assert!(
        has_numbers(&more[0], &[&hidden]),
        "{hidden} are hidden: {more:?}"
    );
}

/// `PLV-033`, `PLV-050`, J2.2: the list of the day reaches all its tasks by keyboard.
#[test]
fn plv033_the_list_of_a_day() {
    let mut state = month(crowd(12));
    state.show(day("2026-03-11"));
    let mut rt = open(PlanDesk::new(state));
    enter(&mut rt);
    assert_eq!(rt.state.state.day(), Some(day("2026-03-11")));
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.events, [CalendarEvent::Opened(day("2026-03-11"))]);
    for n in 0..12 {
        let title = format!("#t{n:02}");
        let listed = |rt: &Month| {
            let bottom = cell(rt, "2026-04-05").rect;
            let all = seen_parts(rt, &[&title]).into_iter();
            all.filter(|e| e.rect[1] > bottom[1] + bottom[3] - 1.0 || e.rect[2] > 400.0)
                .count()
        };
        while listed(&rt) == 0 {
            let next = control(&rt, "plan_list_next").filter(|e| !e.disabled);
            let next = next.unwrap_or_else(|| panic!("{title} is not in {:#?}", texts(&rt)));
            press_on(&mut rt, &next);
        }
    }
    reach(&mut rt, "#t11");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.state.current(), Some(&id("t11")));
    assert!(
        rt.state
            .events
            .contains(&CalendarEvent::CurrentChanged(id("t11")))
    );
    press(&mut rt, Key::Escape);
    assert!(rt.state.events.contains(&CalendarEvent::Closed));
}

/// `PLV-034`, J2.1: a weekend and a holiday are shaded and named.
#[test]
fn plv034_days_off_are_shaded_and_named() {
    let mut state = month(Vec::new());
    state.set_calendar(calendar().holiday(day("2026-03-18")));
    let rt = open(PlanDesk::new(state));
    let off = mark("plan_non_working");
    let fill = |date: &str| {
        let part = cell(&rt, date);
        let inside = look(&rt, part.rect).join("\n");
        let words = name(&part).to_owned();
        (
            words.contains(&off),
            inside.replace(&words, "").replace(char::is_numeric, ""),
        )
    };
    assert!(!fill("2026-03-17").0);
    for date in ["2026-03-14", "2026-03-15", "2026-03-18"] {
        assert!(fill(date).0, "{date} is named as a day off");
        let color = |date: &str| cell(&rt, date).effective_fill;
        let parts = |date: &str| {
            let [x, y, w, h] = cell(&rt, date).rect;
            let all = rt.elements().into_iter();
            let here = all.filter(|e| {
                let (left, top) = middle(e.rect);
                left >= x && left <= x + w && top >= y && top <= y + h
            });
            here.filter_map(|e| e.effective_fill.map(|c| format!("{c:?}")))
                .collect::<Vec<_>>()
        };
        assert!(
            color(date) != color("2026-03-17") || parts(date) != parts("2026-03-17"),
            "{date} is shaded"
        );
    }
}

/// `PLV-059`: the bar of a task that waits is dashed, the day says how many; a task that is only
/// counted does not make its day dashed.
#[test]
fn plv059_days_and_bars_that_wait() {
    let mut desk = PlanDesk::new(two());
    desk.pending = vec![id("walls")];
    let mut rt = open(desk);
    let (walls, roof) = (bar(&rt, "#walls"), bar(&rt, "#roof"));
    assert!(
        name(&walls).contains(&mark("gantt_pending")),
        "{}",
        name(&walls)
    );
    assert!(!name(&roof).contains(&mark("gantt_pending")));
    let seen = picture(&mut rt);
    assert_dashed(&seen, walls.rect, "the bar");
    assert_eq!(seen.strokes(roof.rect), 0);
    let fourth = name(&cell(&rt, "2026-03-04")).to_owned();
    assert!(
        fourth.contains(&mark("plan_pending_count")) && numbers(&fourth).contains(&"1".to_owned())
    );
    assert!(!name(&cell(&rt, "2026-03-09")).contains(&mark("plan_pending_count")));

    let mut desk = PlanDesk::new(month(crowd(20)));
    let first = open(PlanDesk::new(month(crowd(20))));
    let hidden = (0..20)
        .map(|n| format!("t{n:02}"))
        .find(|t| seen_parts(&first, &[&format!("#{t}")]).is_empty());
    desk.pending = vec![id(&hidden.unwrap())];
    let mut rt = open(desk);
    let place = cell(&rt, "2026-03-11");
    assert!(name(&place).contains(&mark("plan_pending_count")));
    assert_eq!(
        picture(&mut rt).strokes(place.rect),
        0,
        "only counted in `+N more`"
    );
}

/// The keys of the calendar: a day, a week, the ends of the week and a month, each said.
#[test]
fn plv053_the_keys_of_the_calendar() {
    let mut rt = open(PlanDesk::new(two()));
    enter(&mut rt);
    for (key, to) in [
        (Key::Right, "2026-03-04"),
        (Key::Down, "2026-03-11"),
        (Key::Left, "2026-03-10"),
        (Key::Up, "2026-03-03"),
        (Key::End, "2026-03-08"),
        (Key::Home, "2026-03-02"),
    ] {
        forget(&mut rt);
        press(&mut rt, key);
        assert_eq!(rt.state.events, [CalendarEvent::DayChanged(day(to))]);
        assert_eq!(rt.state.state.day(), Some(day(to)));
        assert!(
            crate::bench::said(&mut rt).contains(&day_text(day(to))),
            "{to} is said"
        );
    }
    press(&mut rt, Key::PageDown);
    assert!(rt.state.state.day().is_some_and(|d| d.month() == 4));
    press(&mut rt, Key::PageUp);
    assert!(rt.state.state.day().is_some_and(|d| d.month() == 3));
}

fn moving() -> Month {
    open(PlanDesk::editing(two()))
}

fn proposed(rt: &Month) -> Option<(String, String, String)> {
    let all = plan_proposals(&rt.state.events);
    assert_eq!(all.len(), 1, "{:?}", rt.state.events);
    new_days(&all[0].change)
}

/// `PLV-067`, `PLV-071`, J7.1: a bar goes to another week; until then a dashed box shows where.
#[test]
fn plv067_a_bar_goes_to_another_week() {
    let mut rt = moving();
    stand(&mut rt, "walls");
    let walls = bar(&rt, "#walls");
    // Taken on Wednesday 4, let go on Friday 20: 16 days later.
    let (from, to) = (
        on(&rt, &walls, "2026-03-04"),
        middle(cell(&rt, "2026-03-20").rect),
    );
    let before = look(&rt, walls.rect);
    hold(&mut rt, from, to);
    assert!(is_previewed(&rt));
    assert!(plan_proposals(&rt.state.events).is_empty());
    assert_ne!(look(&rt, walls.rect), before, "the old bar is pale");
    let (x, y) = middle(cell(&rt, "2026-03-20").rect);
    let week = cell(&rt, "2026-03-20").rect[3];
    let all = boxes(&rt);
    let near =
        |b: &&[f32; 4]| x >= b[0] && x <= b[0] + b[2] && (middle(**b).1 - y).abs() < week / 2.0;
    let new = all
        .iter()
        .find(near)
        .unwrap_or_else(|| panic!("no box on 20 March: {all:?}"));
    assert!(picture(&mut rt).is_dashed_box(*new));
    rt.pointer_up(to.0, to.1);
    settle(&mut rt);
    assert_eq!(proposed(&rt), to_days("walls", "2026-03-19", "2026-03-22"));
}

/// `PLV-067`: a bar goes to another day of its week, also if it was not current.
#[test]
fn plv067_a_bar_goes_to_another_day() {
    let mut rt = moving();
    let walls = bar(&rt, "#walls");
    let (from, to) = (on(&rt, &walls, "2026-03-04"), on(&rt, &walls, "2026-03-05"));
    drag(&mut rt, from, to);
    assert_eq!(proposed(&rt), to_days("walls", "2026-03-04", "2026-03-07"));
}

/// `PLV-068`, J7.1: the real ends change alone; where the week cuts the bar, the whole task moves.
#[test]
fn plv068_ends_and_cuts() {
    let mut rt = moving();
    stand(&mut rt, "roof");
    let halves = seen_parts(&rt, &["#roof"]);
    let end = (
        halves[1].rect[0] + halves[1].rect[2] - 3.0,
        middle(halves[1].rect).1,
    );
    let to = on(&rt, &halves[1], "2026-03-19");
    drag(&mut rt, end, to);
    assert_eq!(proposed(&rt), to_days("roof", "2026-03-12", "2026-03-20"));

    let mut rt = moving();
    stand(&mut rt, "roof");
    let halves = seen_parts(&rt, &["#roof"]);
    let start = (halves[0].rect[0] + 3.0, middle(halves[0].rect).1);
    let to = on(&rt, &halves[0], "2026-03-13");
    drag(&mut rt, start, to);
    assert_eq!(proposed(&rt), to_days("roof", "2026-03-13", "2026-03-18"));

    let mut rt = moving();
    stand(&mut rt, "roof");
    let halves = seen_parts(&rt, &["#roof"]);
    let cut = (
        halves[0].rect[0] + halves[0].rect[2] - 3.0,
        middle(halves[0].rect).1,
    );
    // From Sunday 15 to Friday 13: two days earlier.
    let to = on(&rt, &halves[0], "2026-03-13");
    drag(&mut rt, cut, to);
    assert_eq!(proposed(&rt), to_days("roof", "2026-03-10", "2026-03-16"));
}

/// `PLV-069`, `PLV-064`, J7.2: V, S and E with the steps of a day, a week and four weeks.
#[test]
fn plv069_days_by_keys() {
    let cases: [(&str, &[Key], _); 6] = [
        (
            "v",
            &[Key::Down, Key::Left],
            to_days("walls", "2026-03-09", "2026-03-12"),
        ),
        (
            "v",
            &[Key::PageDown],
            to_days("walls", "2026-03-31", "2026-04-03"),
        ),
        (
            "v",
            &[Key::PageDown, Key::PageUp, Key::Up],
            to_days("walls", "2026-02-24", "2026-02-27"),
        ),
        (
            "s",
            &[Key::Right],
            to_days("walls", "2026-03-04", "2026-03-06"),
        ),
        (
            "e",
            &[Key::Down],
            to_days("walls", "2026-03-03", "2026-03-13"),
        ),
        (
            "e",
            &[Key::Left],
            to_days("walls", "2026-03-03", "2026-03-05"),
        ),
    ];
    for (sign, steps, expected) in cases {
        let mut rt = moving();
        stand(&mut rt, "walls");
        letter(&mut rt, sign);
        assert!(is_previewed(&rt), "{sign}");
        for step in steps {
            rt.take_announcements();
            press(&mut rt, step.clone());
            assert!(
                !crate::bench::said(&mut rt).trim().is_empty(),
                "each step is said"
            );
        }
        let start = expected.as_ref().map(|e| day_text(day(&e.1))).unwrap();
        let words = told(&mut rt);
        assert!(
            words.contains(&start) || sign == "e",
            "the time it would have, {start}: {words}"
        );
        press(&mut rt, Key::Enter);
        assert_eq!(proposed(&rt), expected, "{sign} {steps:?}");
    }
}

/// `PLV-069`, J7.2: the same by buttons.
#[test]
fn plv069_days_by_buttons() {
    for (action, step, expected) in [
        ("move", "more", to_days("walls", "2026-03-04", "2026-03-07")),
        ("move", "less", to_days("walls", "2026-03-02", "2026-03-05")),
        (
            "start",
            "less",
            to_days("walls", "2026-03-02", "2026-03-06"),
        ),
        ("end", "more", to_days("walls", "2026-03-03", "2026-03-07")),
    ] {
        let mut rt = moving();
        stand(&mut rt, "walls");
        use_tool(&mut rt, action);
        use_tool(&mut rt, step);
        use_tool(&mut rt, "apply");
        assert_eq!(proposed(&rt), expected, "{action} {step}");
    }
}

/// `PLV-069`, J7.2: a task without room is chosen in the list of its day and moved; the cursor goes
/// with it, and comes back when the user gives up.
#[test]
fn plv069_a_task_from_the_list_of_a_day() {
    let mut state = month(crowd(20));
    state.show(day("2026-03-11"));
    let mut rt = open(PlanDesk::editing(state));
    let shown = |t: &String| !seen_parts(&rt, &[&format!("#{t}")]).is_empty();
    let hidden = (0..20)
        .map(|n| format!("t{n:02}"))
        .find(|t| !shown(t))
        .unwrap();
    enter(&mut rt);
    press(&mut rt, Key::Enter);
    let title = format!("#{hidden}");
    while seen_parts(&rt, &[&title]).is_empty() {
        let next = control(&rt, "plan_list_next")
            .filter(|e| !e.disabled)
            .unwrap();
        press_on(&mut rt, &next);
    }
    reach(&mut rt, &title);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.state.current(), Some(&id(&hidden)));
    press(&mut rt, Key::Escape);
    enter(&mut rt);
    forget(&mut rt);
    letter(&mut rt, "v");
    press(&mut rt, Key::Down);
    assert_eq!(
        rt.state.state.day(),
        Some(day("2026-03-18")),
        "the cursor goes with the task"
    );
    press(&mut rt, Key::Escape);
    assert_eq!(
        rt.state.state.day(),
        Some(day("2026-03-11")),
        "and comes back"
    );
    assert!(plan_proposals(&rt.state.events).is_empty());
    letter(&mut rt, "v");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    assert_eq!(proposed(&rt), to_days(&hidden, "2026-03-12", "2026-03-13"));
}

/// `PLV-065`: a milestone has no ends; it moves as a whole.
#[test]
fn plv065_a_milestone_has_no_ends() {
    let party = Task::milestone(id("party"), "#party", day("2026-03-11"));
    let mut rt = open(PlanDesk::editing(month(vec![party])));
    stand(&mut rt, "party");
    for sign in ["s", "e"] {
        forget(&mut rt);
        letter(&mut rt, sign);
        assert!(!is_previewed(&rt));
        let words = reason(&mut rt);
        assert!(
            words.contains(&mark("gantt_no_milestone")),
            "{sign}: {words}"
        );
        press(&mut rt, Key::Escape);
    }
    letter(&mut rt, "v");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    assert_eq!(plan_proposals(&rt.state.events).len(), 1);
}

/// `PLV-070`, J7.3: a finger scrolls, except on the current task; the buttons stand below.
#[test]
fn plv070_a_finger_moves_only_the_current_task() {
    let go = |rt: &mut Month| {
        let walls = bar(rt, "#walls");
        let days = |date: &str| {
            let all = cells(rt);
            all.into_iter()
                .find(|(d, _)| d == date)
                .map(|(_, e)| middle(e.rect).0)
        };
        let width = walls.rect[2] / 3.0;
        let (x, y) = middle(walls.rect);
        let step = days("2026-03-05")
            .zip(days("2026-03-04"))
            .map_or(width, |(a, b)| a - b);
        swipe(rt, (x, y), (x + step, y), 1.0);
    };
    let mut rt = open_phone(PlanDesk::editing(two()));
    go(&mut rt);
    assert!(plan_proposals(&rt.state.events).is_empty());

    let mut rt = open_phone(PlanDesk::editing(two()));
    assert!(rt.state.state.go_to(&id("walls")));
    settle(&mut rt);
    let lowest = cells(&rt)
        .iter()
        .map(|(_, e)| e.rect[1])
        .fold(0.0_f32, f32::max);
    let first = tool(&mut rt, "move").unwrap();
    assert!(first.rect[1] > lowest, "the buttons stand below the weeks");
    assert!(
        first.rect[2] >= 43.9 && first.rect[3] >= 43.9,
        "{:?}",
        first.rect
    );
    go(&mut rt);
    assert_eq!(proposed(&rt), to_days("walls", "2026-03-04", "2026-03-07"));
}

/// `PLV-052`, J2.3: today is marked and can be gone to only where the host gives it.
#[test]
fn plv052_today_in_the_calendar() {
    let mut rt = open(PlanDesk::new(two()));
    enter(&mut rt);
    letter(&mut rt, "t");
    assert!(rt.state.events.is_empty(), "no today, no way there");
    assert!(control(&rt, "gantt_today").is_none());
    let mut desk = PlanDesk::new(two());
    desk.today = Some(day("2026-05-20"));
    let mut rt = open(desk);
    enter(&mut rt);
    let button = control(&rt, "gantt_today").expect("a button to go there");
    press_at(&mut rt, middle(button.rect));
    assert_eq!(rt.state.state.day(), Some(day("2026-05-20")));
    let today = name(&cell(&rt, "2026-05-20")).to_owned();
    let other = name(&cell(&rt, "2026-05-21")).to_owned();
    let words =
        |t: &str| t.split('<').next().unwrap_or("").to_owned() + t.rsplit('>').next().unwrap_or("");
    assert_ne!(words(&today), words(&other), "the day is named as today");
}
