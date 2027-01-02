//! `capacity-analysis@v2`: the view of the utilization (J1 to J6).

use rune_kit_extended::model::base::Loadable;
use rune_kit_extended::model::plan::{Assignment, CapacityRules, Group, LineKey, Period, Task};
use rune_kit_extended::rune::{ElementInfo, Key};
use rune_kit_extended::view::planning::{CapacityEvent, CapacityMode, CapacityState};

use crate::bench::{
    berlin, can_use, control, day, letter, mark, middle, name, press_on, shows, texts, use_control,
};
use crate::planning_desk::{
    PlanDesk, Window, cell, enter, forget, has_numbers, numbers, open, reach, seen_parts, signs,
    within,
};
use crate::planning_model::{days, id, office, person, share, work};
use crate::planning_resources::{MONDAY, THURSDAY, TUESDAY, WEDNESDAY, plan_of};
use crate::planning_shared::assert_story;
use crate::support::{nodes, press, press_with, settle};

pub type Capacities = Window<CapacityState>;

pub fn capacity(
    tasks: Vec<Task>,
    people: &[&str],
    all: Vec<Assignment>,
    groups: &[(&str, &[&str])],
) -> CapacityState {
    let groups = groups.iter().map(|(name, members)| {
        Group::new(id(name), format!("%{name}"), members.iter().map(|m| id(m)))
    });
    let rules = CapacityRules {
        calendar: office(),
        groups: groups.collect(),
        ..CapacityRules::default()
    };
    let people = people.iter().map(|p| person(p)).collect();
    let mut state =
        CapacityState::new("plan", plan_of(tasks, people, all), berlin(), rules).unwrap();
    state.show(day(MONDAY));
    state
}

/// Ann has nine hours on Tuesday 3, two on Wednesday 4, and ten hours on Tuesday 17 March; Bo ten
/// on Monday 9 March. Cy has half of the week of 2 March.
fn crew() -> CapacityState {
    capacity(
        vec![
            days("much", TUESDAY, WEDNESDAY),
            days("bit", WEDNESDAY, THURSDAY),
            days("later", "2026-03-17", "2026-03-18"),
            days("bos", "2026-03-09", "2026-03-10"),
            days("half", MONDAY, "2026-03-07"),
        ],
        &["ann", "bo", "cy"],
        vec![
            work("a", "much", "ann", 540),
            work("b", "bit", "ann", 120),
            work("c", "later", "ann", 600),
            work("d", "bos", "bo", 600),
            share("e", "half", "cy", 500),
        ],
        &[("crew", &["ann", "bo"])],
    )
}

pub fn resource(name: &str) -> LineKey {
    LineKey::Resource(id(name))
}

fn selected(name: &str, from: &str, to: &str) -> CapacityEvent {
    CapacityEvent::Selected {
        line: resource(name),
        from: day(from),
        to: day(to),
    }
}

fn is_at(rt: &Capacities, name: &str, date: &str) -> bool {
    rt.state.state.selection() == Some((&resource(name), day(date)))
}

/// `CPA-030`, J1: a row for each group and resource, a column for each period, the utilization in
/// words.
#[test]
fn cpa030_rows_columns_and_words() {
    let rt = open(PlanDesk::new(crew()));
    assert_eq!(rt.state.state.period(), Period::Week);
    let rows: Vec<f32> = ["%crew", "%ann", "%bo", "%cy"]
        .iter()
        .map(|who| cell(&rt, who, MONDAY).rect[1])
        .collect();
    for (n, a) in rows.iter().enumerate() {
        assert!(
            rows[n + 1..].iter().all(|b| (a - b).abs() > 4.0),
            "rows of their own: {rows:?}"
        );
    }
    let first = cell(&rt, "%cy", MONDAY);
    let next = cell(&rt, "%cy", "2026-03-09");
    assert!(next.rect[0] > first.rect[0] + first.rect[2] - 2.0);
    // Half of each day is 50 %.
    let words: String = within(&rt, &first)
        .into_iter()
        .filter_map(|e| e.text)
        .collect();
    assert!(words.contains("50"), "{words}");
    // Ann has 11 of 40 hours: 27.5 %.
    let words: String = within(&rt, &cell(&rt, "%ann", MONDAY))
        .into_iter()
        .filter_map(|e| e.text)
        .collect();
    assert!(words.contains("27") || words.contains("28"), "{words}");
}

/// The bars of a cell from left to right, without the cell itself.
fn bars(rt: &Capacities, whole: &ElementInfo) -> Vec<[f32; 2]> {
    let parts = within(rt, whole).into_iter();
    let parts = parts.filter(|e| e.role != "text" && e.effective_fill.is_some());
    let parts = parts.filter(|e| e.rect[2] < whole.rect[2] - 1.0 && e.rect[2] > 2.0);
    parts
        .map(|e| [e.rect[0] - whole.rect[0], e.rect[2]])
        .collect()
}

/// Days with a half, a whole and one and a half of the capacity.
fn three_loads() -> CapacityState {
    capacity(
        vec![
            days("half", MONDAY, TUESDAY),
            days("full", TUESDAY, WEDNESDAY),
            days("over", WEDNESDAY, THURSDAY),
        ],
        &["ann"],
        vec![
            work("a", "half", "ann", 240),
            work("b", "full", "ann", 480),
            work("c", "over", "ann", 720),
        ],
        &[],
    )
}

/// `CPA-030`: the track is as long in every cell, the bar of a half is half of it, and a load beyond
/// the capacity goes on after its end.
#[test]
fn cpa030_bars_against_a_track() {
    let mut rt = open(PlanDesk::new(three_loads()));
    enter(&mut rt);
    letter(&mut rt, "d");
    let of = |date| bars(&rt, &cell(&rt, "%ann", date));
    let (half, full, over) = (of(MONDAY), of(TUESDAY), of(WEDNESDAY));
    let widest = |all: &[[f32; 2]]| all.iter().map(|b| b[1]).fold(0.0_f32, f32::max);
    let track = widest(&half);
    assert!(
        (widest(&full) - track).abs() < 1.0,
        "half {half:?}, full {full:?}"
    );
    assert!(
        half.iter().any(|b| (b[1] - track / 2.0).abs() < 1.5),
        "half of {track}: {half:?}"
    );
    let end = |all: &[[f32; 2]]| all.iter().map(|b| b[0] + b[1]).fold(0.0_f32, f32::max);
    assert!(
        end(&over) > end(&full) + 1.0,
        "full {full:?}, over {over:?}"
    );
    assert!(
        over.iter().any(|b| (b[1] - track).abs() < 1.5),
        "the same track: {over:?}"
    );
}

/// `CPA-031`, J1: a week with room that has too much on one day: a sign, a text, a second part of
/// the bar, and a name with load, capacity, excess and tasks.
#[test]
fn cpa031_a_week_with_too_much_on_one_day() {
    let rt = open(PlanDesk::new(crew()));
    let (ann, cy) = (cell(&rt, "%ann", MONDAY), cell(&rt, "%cy", MONDAY));
    let words = name(&ann).to_owned();
    // 11 of 40 hours, and one hour too much on Tuesday.
    assert!(has_numbers(&words, &["11", "40", "1"]), "{words}");
    assert!(words.contains("#much"), "{words}");
    assert!(signs(&rt, &ann) > signs(&rt, &cy), "a sign of its own");
    assert!(
        bars(&rt, &ann).len() > bars(&rt, &cy).len(),
        "a second part of the bar"
    );
    let text = |e: &ElementInfo| {
        within(&rt, e)
            .into_iter()
            .filter_map(|e| e.text)
            .collect::<String>()
    };
    assert!(
        numbers(&text(&ann)).contains(&"1".to_owned()),
        "1 day over: {}",
        text(&ann)
    );
    assert!(
        text(&ann).contains("~capacity_over") || text(&ann).contains("~plan_over"),
        "{}",
        text(&ann)
    );
    assert!(!text(&cy).contains("~capacity_over") && !text(&cy).contains("~plan_over"));
}

/// `CPA-031`: at most three of the tasks that cause it.
#[test]
fn cpa031_at_most_three_tasks() {
    let names = ["a", "b", "c", "d", "e"];
    let tasks = names
        .iter()
        .map(|n| days(&format!("t{n}"), MONDAY, TUESDAY))
        .collect();
    let all = names
        .iter()
        .map(|n| work(n, &format!("t{n}"), "ann", 110))
        .collect();
    let rt = open(PlanDesk::new(capacity(tasks, &["ann"], all, &[])));
    let words = name(&cell(&rt, "%ann", MONDAY)).to_owned();
    assert_eq!(words.matches("#t").count(), 3, "{words}");
}

fn select(rt: &mut Capacities, who: &str, date: &str) {
    let found = cell(rt, who, date);
    press_on(rt, &found);
    enter(rt);
    assert!(
        is_at(rt, &who[1..], date),
        "{:?}",
        rt.state.state.selection()
    );
    forget(rt);
}

/// `CPA-032`, J3: N, P and the buttons go through the periods with too much; at the last one there
/// is no way on.
#[test]
fn cpa032_from_one_to_the_next() {
    for by_keys in [true, false] {
        let mut rt = open(PlanDesk::new(crew()));
        let step = |rt: &mut Capacities, next: bool| match (by_keys, next) {
            (true, true) => letter(rt, "n"),
            (true, false) => letter(rt, "p"),
            (false, true) => use_control(rt, &["capacity_next_over"]),
            (false, false) => use_control(rt, &["capacity_previous_over"]),
        };
        select(&mut rt, "%ann", MONDAY);
        assert!(can_use(&rt, "capacity_next_over"));
        step(&mut rt, true);
        // "In the order of time and then of rows": Bo on 9 March, then Ann again on 17 March.
        assert!(
            is_at(&rt, "bo", "2026-03-09"),
            "{:?}",
            rt.state.state.selection()
        );
        let selected = |e: &&CapacityEvent| matches!(e, CapacityEvent::Selected { .. });
        assert_eq!(rt.state.events.iter().filter(selected).count(), 1);
        step(&mut rt, true);
        assert!(
            is_at(&rt, "ann", "2026-03-16"),
            "{:?}",
            rt.state.state.selection()
        );
        step(&mut rt, false);
        assert!(
            is_at(&rt, "bo", "2026-03-09"),
            "{:?}",
            rt.state.state.selection()
        );
    }
}

/// `CPA-032`, J3: all of them are reached, and at the last one nothing happens.
#[test]
fn cpa032_each_one_is_reached() {
    let mut rt = open(PlanDesk::new(crew()));
    enter(&mut rt);
    let place = |rt: &Capacities| {
        let found = rt.state.state.selection();
        found.map(|(line, date)| (format!("{line:?}"), date.to_string()))
    };
    let mut reached = std::collections::BTreeSet::new();
    for _ in 0..10 {
        letter(&mut rt, "n");
        reached.extend(place(&rt));
    }
    let last = place(&rt);
    assert!(
        !can_use(&rt, "capacity_next_over"),
        "the button is off at the last one"
    );
    forget(&mut rt);
    letter(&mut rt, "n");
    assert_eq!(place(&rt), last);
    assert!(rt.state.events.is_empty());
    for _ in 0..10 {
        letter(&mut rt, "p");
        reached.extend(place(&rt));
    }
    assert!(!can_use(&rt, "capacity_previous_over"));
    for (who, date) in [("ann", MONDAY), ("ann", "2026-03-16"), ("bo", "2026-03-09")] {
        let wanted = (format!("{:?}", resource(who)), date.to_owned());
        assert!(reached.contains(&wanted), "{wanted:?} in {reached:?}");
    }
}

/// `CPA-032`: without any the buttons are off.
#[test]
fn cpa032_nothing_to_go_to() {
    let calm = capacity(
        vec![days("t", MONDAY, TUESDAY)],
        &["ann"],
        vec![work("a", "t", "ann", 60)],
        &[],
    );
    let rt = open(PlanDesk::new(calm));
    assert!(!can_use(&rt, "capacity_next_over") && !can_use(&rt, "capacity_previous_over"));
}

/// `CPA-033`, `CPA-025`, J2: one event, figures, the day and the tasks below; the same again is no
/// event; a task becomes current and is opened; the selection ends.
#[test]
fn cpa033_what_is_behind_a_period() {
    let mut rt = open(PlanDesk::new(crew()));
    let lowest = cell(&rt, "%cy", MONDAY).rect;
    let below = |rt: &Capacities, words: &str| {
        let all = seen_parts(rt, &[words]).into_iter();
        all.filter(|e| e.rect[1] >= lowest[1] + lowest[3] - 1.0 && !name(e).contains('%'))
            .count()
    };
    assert_eq!(below(&rt, "#much"), 0);
    let found = cell(&rt, "%ann", MONDAY);
    press_on(&mut rt, &found);
    assert_eq!(rt.state.events, [selected("ann", MONDAY, "2026-03-09")]);
    assert!(
        below(&rt, "#much") > 0 && below(&rt, "#bit") > 0,
        "{:#?}",
        texts(&rt)
    );
    let bottom: String = rt
        .elements()
        .into_iter()
        .filter(|e| e.rect[1] >= lowest[1] + lowest[3] - 1.0)
        .filter_map(|e| e.text)
        .collect();
    assert!(
        bottom.contains("<2026-03-03>"),
        "the day with too much: {bottom}"
    );
    assert!(has_numbers(&bottom, &["11", "40"]), "the figures: {bottom}");
    forget(&mut rt);
    let found = cell(&rt, "%ann", MONDAY);
    press_on(&mut rt, &found);
    assert!(rt.state.events.is_empty(), "{:?}", rt.state.events);

    enter(&mut rt);
    press(&mut rt, Key::Enter);
    reach(&mut rt, "#bit");
    press(&mut rt, Key::Enter);
    assert!(
        rt.state
            .events
            .contains(&CapacityEvent::CurrentChanged(id("bit"))),
        "{:?}",
        rt.state.events
    );
    assert_eq!(rt.state.state.current(), Some(&id("bit")));
    forget(&mut rt);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.events, [CapacityEvent::Activated(id("bit"))]);
    forget(&mut rt);
    press(&mut rt, Key::Escape);
    if rt.state.state.selection().is_some() {
        press(&mut rt, Key::Escape);
    }
    assert!(
        rt.state.events.contains(&CapacityEvent::Cleared),
        "{:?}",
        rt.state.events
    );
    assert!(rt.state.state.selection().is_none());
    assert_eq!(below(&rt, "#bit"), 0);
}

/// `CPA-033`, `CPA-020`, J4: one event for each period; the keys D, W and M.
#[test]
fn cpa034_periods() {
    let mut rt = open(PlanDesk::new(crew()));
    enter(&mut rt);
    for (sign, period) in [
        ("d", Period::Day),
        ("m", Period::Month),
        ("w", Period::Week),
    ] {
        forget(&mut rt);
        letter(&mut rt, sign);
        assert_eq!(rt.state.state.period(), period);
        let changed = |e: &&CapacityEvent| **e == CapacityEvent::PeriodChanged(period);
        assert_eq!(
            rt.state.events.iter().filter(changed).count(),
            1,
            "{:?}",
            rt.state.events
        );
    }
}

/// `CPA-034`, J4: the periods of the row of the cursor as a table, and a summary with the number of
/// days with too much.
#[test]
fn cpa034_a_table_and_a_summary() {
    let mut rt = open(PlanDesk::new(crew()));
    select(&mut rt, "%ann", MONDAY);
    use_control(&mut rt, &["capacity_table"]);
    assert!(
        rt.state
            .events
            .contains(&CapacityEvent::ModeChanged(CapacityMode::Table))
    );
    assert_eq!(rt.state.state.mode(), CapacityMode::Table);
    let all = nodes(&mut rt);
    let table = |n: &&serde_json::Value| {
        n["role"]
            .as_str()
            .is_some_and(|r| r.contains("table") || r.contains("grid"))
    };
    assert!(all.iter().any(|n| table(&n)), "a table for a screen reader");
    let shown = texts(&rt).join("\n");
    for start in ["<2026-03-02>", "<2026-03-09>", "<2026-03-16>"] {
        assert!(shown.contains(start), "{start} in {shown}");
    }
    assert!(has_numbers(&shown, &["11", "40", "10"]), "{shown}");

    let rt = open(PlanDesk::new(crew()));
    let all = rt
        .elements()
        .into_iter()
        .flat_map(|e| [e.text, e.accessible_name, e.description])
        .flatten();
    // Ann on two days and Bo on one.
    let summary = all
        .filter(|t| t.contains(&mark("capacity_summary")))
        .find(|t| has_numbers(t, &["3"]));
    assert!(
        summary.is_some(),
        "a summary with 3 days: {:#?}",
        texts(&rt)
    );
}

/// `CPA-035`, J5: the wheel goes along the time, and the selection stays.
#[test]
fn cpa035_scrolling_keeps_the_selection() {
    let mut rt = open(PlanDesk::new(crew()));
    select(&mut rt, "%ann", MONDAY);
    let (x, y) = middle(cell(&rt, "%ann", "2026-03-09").rect);
    rt.pointer_move(x, y);
    rt.wheel_xy(x, y, -400.0, 0.0);
    settle(&mut rt);
    let scrolled = |e: &CapacityEvent| matches!(e, CapacityEvent::Scrolled(_));
    if !rt.state.events.iter().any(scrolled) {
        rt.wheel_xy(x, y, 400.0, 0.0);
        settle(&mut rt);
    }
    assert!(
        rt.state.events.iter().any(scrolled),
        "{:?}",
        rt.state.events
    );
    assert!(rt.state.events.iter().all(scrolled));
    assert!(is_at(&rt, "ann", MONDAY));
    forget(&mut rt);
    let shift = rune_kit_extended::rune::Mods {
        shift: true,
        ..Default::default()
    };
    press_with(&mut rt, Key::Right, shift);
    assert!(rt.state.events.iter().any(scrolled));
}

/// `CPA-035`, J5: the presets while data are loading, empty or failed.
#[test]
fn cpa035_presets() {
    for (data, expected) in [
        (Loadable::Loading, mark("loading")),
        (Loadable::Empty, mark("empty")),
        (
            Loadable::Failed("The disk is full".to_owned()),
            mark("failed"),
        ),
    ] {
        let mut desk = PlanDesk::new(crew());
        let failed = matches!(data, Loadable::Failed(_));
        desk.data = data;
        let rt = open(desk);
        assert!(shows(&rt, &expected), "{:#?}", texts(&rt));
        assert_eq!(shows(&rt, "The disk is full"), failed);
        assert!(!shows(&rt, "%ann"));
    }
}

/// `CPA-035`: with German texts no English one is left; today is there only from the host; the
/// story.
#[test]
fn cpa035_texts_today_and_story() {
    use rune_kit_extended::view::messages::Messages;
    let (english, german) = (Messages::default(), Messages::german());
    macro_rules! differ {
        ($($field:ident)+) => { [$((english.$field.clone(), german.$field.clone())),+] };
    }
    let all = differ!(capacity_table capacity_next_over capacity_previous_over capacity_rows
        capacity_utilization capacity_load capacity_capacity capacity_group capacity_none
        capacity_choose capacity_period gantt_day gantt_week gantt_month gantt_today);
    let mut desk = PlanDesk::new(crew());
    desk.german = true;
    desk.today = Some(day(TUESDAY));
    let rt = open(desk);
    let shown = texts(&rt);
    for (english, german) in all {
        let plain = !english.contains('{') && english != german;
        assert!(
            !plain || !shown.contains(&english),
            "{english} instead of {german}"
        );
    }
    let mut rt = open(PlanDesk::new(crew()));
    assert!(control(&rt, "gantt_today").is_none());
    enter(&mut rt);
    letter(&mut rt, "t");
    assert!(
        !rt.state
            .events
            .iter()
            .any(|e| matches!(e, CapacityEvent::Scrolled(_))),
        "no clock is read"
    );
    assert_story("planning.capacity.week");
}

/// `CPA-035`, J6: a task's row and time come into view; new data keep the selection, bad rules are
/// refused and change nothing.
#[test]
fn cpa035_the_host_goes_to_a_task_and_gives_new_data() {
    let far = vec![
        days("t", MONDAY, TUESDAY),
        days("far", "2029-06-05", "2029-06-06"),
    ];
    let all = vec![work("a", "t", "ann", 60), work("b", "far", "bo", 60)];
    let mut state = capacity(far, &["ann", "bo"], all, &[]);
    assert!(state.go_to(&id("far")) && !state.go_to(&id("gone")));
    assert_eq!(state.current(), Some(&id("far")));
    let rt = open(PlanDesk::new(state));
    // 5 June 2029 is a Tuesday: its week begins on the 4th.
    assert!(shows(&rt, "<2029-06-04>"), "{:#?}", texts(&rt));

    let mut rt = open(PlanDesk::new(crew()));
    select(&mut rt, "%ann", MONDAY);
    let (plan, rules) = (
        rt.state.state.plan().clone(),
        rt.state.state.rules().clone(),
    );
    rt.state
        .state
        .set_data(plan.clone(), rules.clone())
        .unwrap();
    settle(&mut rt);
    assert!(is_at(&rt, "ann", MONDAY));
    let mut bad = rules.clone();
    bad.groups = vec![Group::new(id("g"), "%g", [id("gone")])];
    let refused = rt.state.state.set_data(plan, bad);
    assert_eq!(refused.map_err(|e| e.code()), Err("unknown_id"));
    assert_eq!(rt.state.state.rules(), &rules);
    assert!(is_at(&rt, "ann", MONDAY));
}

/// `CPA-036`: twenty times the people and tasks build about the same number of elements.
#[test]
fn cpa036_a_frame_builds_what_is_visible() {
    let parts = |count: usize| {
        let names: Vec<String> = (0..count).map(|n| format!("p{n}")).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let tasks = (0..count)
            .map(|n| days(&format!("t{n}"), MONDAY, TUESDAY))
            .collect();
        let all = (0..count)
            .map(|n| work(&format!("a{n}"), &format!("t{n}"), names[n], 60))
            .collect();
        open(PlanDesk::new(capacity(tasks, &names, all, &[])))
            .elements()
            .len()
    };
    let (few, lots) = (parts(200), parts(4_000));
    assert!(
        lots <= few + few / 4,
        "{few} parts for 200 and {lots} for 4,000 people"
    );
}
