//! `planning-views@v3`: lanes on a coarse axis, and moving tasks there (J3, J6).

use rune_kit_extended::model::plan::{
    Constraint, ConstraintKind, Lane, Plan, PlanChange, Task, TreePlace,
};
use rune_kit_extended::rune::{ElementInfo, Key, Mods};
use rune_kit_extended::view::planning::{RoadmapEvent, RoadmapLevel, RoadmapState};

use crate::bench::{
    berlin, carry, control, day, day_text, drag, hold, letter, mark, middle, name, press_at, shows,
    texts,
};
use crate::planning_desk::{
    PlanDesk, Window, assert_dashed, boxes, enter, forget, is_previewed, look, new_days, open,
    open_phone, picture, plan_proposals, reason, seen_part, seen_parts, signs, stand, to_days,
    told, tool, use_tool, within,
};
use crate::planning_model::{days, id, phases};
use crate::support::{press, press_with, settle, swipe};

type Road = Window<RoadmapState>;

pub fn road(tasks: Vec<Task>) -> RoadmapState {
    let mut state = RoadmapState::new("plan", Plan::new(tasks, Vec::new()).unwrap(), berlin());
    state.set_level(RoadmapLevel::Month);
    state
}

fn bar(rt: &Road, title: &str) -> ElementInfo {
    seen_part(rt, &[title])
}

/// Two phases of weeks and a task below none: `walls` 2 to 27 March, `trees` 2 to 27 March,
/// `taxes` 2 to 27 March.
fn three_lanes() -> Vec<Task> {
    vec![
        Task::group(id("build"), "#build"),
        days("walls", "2026-03-02", "2026-03-28").parent(id("build")),
        Task::group(id("garden"), "#garden"),
        days("trees", "2026-03-02", "2026-03-28").parent(id("garden")),
        days("taxes", "2026-03-02", "2026-03-28"),
    ]
}

/// How wide a day is, from two marks that begin 26 days apart.
fn day_width() -> f32 {
    let rt = open(PlanDesk::editing(road(vec![
        days("one", "2026-03-02", "2026-03-28"),
        days("two", "2026-03-28", "2026-04-23"),
    ])));
    (bar(&rt, "#two").rect[0] - bar(&rt, "#one").rect[0]) / 26.0
}

/// `PLV-040`, J3.1: a lane for each top phase with its tasks, one for the rest, and the own lanes of
/// the host.
#[test]
fn plv040_lanes_of_the_phases_and_of_the_host() {
    let mut rt = open(PlanDesk::new(road(phases())));
    assert_eq!(rt.state.state.lanes().len(), 3);
    for title in [
        "#build", "#garden", "#walls", "#paint", "#ready", "#trees", "#taxes", "#party",
    ] {
        assert!(shows(&rt, title), "{title}");
    }
    let y = |rt: &Road, title: &str| middle(bar(rt, title).rect).1;
    assert!(y(&rt, "#walls") < y(&rt, "#trees") && y(&rt, "#trees") < y(&rt, "#taxes"));
    let lanes = vec![
        Lane {
            title: "%mine".to_owned(),
            tasks: vec![id("taxes"), id("gone")],
        },
        Lane {
            title: "%yours".to_owned(),
            tasks: vec![id("walls")],
        },
    ];
    rt.state.state.set_lanes(Some(lanes));
    settle(&mut rt);
    assert!(shows(&rt, "%mine") && shows(&rt, "%yours"));
    assert!(y(&rt, "#taxes") < y(&rt, "#walls"));
    assert!(!shows(&rt, "#trees"), "a task in no lane has no place");
    rt.state.state.set_lanes(None);
    settle(&mut rt);
    assert!(shows(&rt, "#trees"));
}

/// `PLV-041`, J3.1: tasks at the same time stand in rows of their own, one after the other in one.
#[test]
fn plv041_marks_do_not_overlap() {
    let rt = open(PlanDesk::new(road(vec![
        days("first", "2026-03-02", "2026-03-20"),
        days("same", "2026-03-10", "2026-04-10"),
        days("next", "2026-04-20", "2026-05-10"),
    ])));
    let (first, same, next) = (
        bar(&rt, "#first").rect,
        bar(&rt, "#same").rect,
        bar(&rt, "#next").rect,
    );
    assert!(same[1] >= first[1] + first[3] - 0.5, "{first:?} {same:?}");
    assert!(
        (next[1] - first[1]).abs() < 1.0,
        "the first row is free again"
    );
    assert!(next[0] >= first[0] + first[2]);
}

/// `PLV-042`, `PLV-050`, J3.2: three levels; the middle of the time stays.
#[test]
fn plv042_the_middle_of_the_time_stays() {
    // A month each for 20 years before and after the one in the middle: more than the window shows
    // at any level.
    let parts = (0..480).map(|n| {
        let month = |n: i32| format!("{}-{:02}-01", 2006 + n / 12, n % 12 + 1);
        days(&format!("m{n:03}"), &month(n), &month(n + 1))
    });
    let mut state = road(parts.collect());
    assert!(state.go_to(&id("m240")));
    let mut rt = open(PlanDesk::new(state));
    enter(&mut rt);
    let first = RoadmapLevel::Month;
    rt.state.state.set_level(first);
    settle(&mut rt);
    let view = rt.elements().into_iter().find(|e| e.focused).unwrap().rect;
    // The month in which the middle of the shown time lies: the last one that begins before it. A
    // short mark may be drawn wider than its time, but it begins where its time does.
    let shown = |rt: &Road| {
        let all = seen_parts(rt, &["#m"]);
        let left = all.iter().map(|e| e.visible[0]).fold(f32::MAX, f32::min);
        let center = left.max(view[0]).midpoint(view[0] + view[2]);
        let found = all
            .iter()
            .filter(|e| e.rect[0] <= center + 0.5)
            .max_by(|a, b| a.rect[0].total_cmp(&b.rect[0]))
            .unwrap();
        name(found).split("#m").nth(1).unwrap()[..3]
            .parse::<i32>()
            .unwrap()
    };
    let before = shown(&rt);
    for (sign, level) in [
        ("-", RoadmapLevel::Quarter),
        ("-", RoadmapLevel::Year),
        ("+", RoadmapLevel::Quarter),
    ] {
        forget(&mut rt);
        letter(&mut rt, sign);
        assert_eq!(rt.state.state.level(), level);
        let changed = |e: &&RoadmapEvent| **e == RoadmapEvent::LevelChanged(level);
        assert_eq!(rt.state.events.iter().filter(changed).count(), 1);
        assert!(
            (shown(&rt) - before).abs() <= 1,
            "{level:?}: {} instead of {before}",
            shown(&rt)
        );
    }
}

/// `PLV-043`, J3.1: a milestone has a sign and a name of its own.
#[test]
fn plv043_a_milestone_is_no_task() {
    let rt = open(PlanDesk::new(road(vec![
        days("walls", "2026-03-02", "2026-03-28"),
        Task::milestone(id("party"), "#party", day("2026-03-20")),
    ])));
    let (walls, party) = (bar(&rt, "#walls"), bar(&rt, "#party"));
    assert!(
        name(&party).contains(&mark("gantt_milestone")),
        "{}",
        name(&party)
    );
    assert!(!name(&walls).contains(&mark("gantt_milestone")));
    let shapes = |part: &ElementInfo| {
        let parts = within(&rt, part).into_iter().filter(|e| e.role != "text");
        parts
            .map(|e| format!("{} {} {}", e.radius, e.rect[2], e.rect[3]))
            .collect::<Vec<_>>()
    };
    assert!(signs(&rt, &party) != signs(&rt, &walls) || shapes(&party) != shapes(&walls));
}

/// `PLV-044`: the line of today has a name with its date, which the summary of the view says too.
#[test]
fn plv044_the_line_of_today() {
    let date = day_text(day("2026-03-16"));
    let without = open(PlanDesk::new(road(three_lanes())));
    assert!(!shows(&without, &date));
    let mut desk = PlanDesk::new(road(three_lanes()));
    desk.today = Some(day("2026-03-16"));
    let rt = open(desk);
    let told = rt.elements().into_iter().filter(|e| !e.exiting);
    let told = told
        .flat_map(|e| [e.text, e.accessible_name, e.description])
        .flatten();
    let told: std::collections::BTreeSet<_> = told.filter(|t| t.contains(&date)).collect();
    assert!(!told.is_empty(), "{:#?}", texts(&rt));
    let today =
        |t: &&String| t.contains(&mark("plan_today_on")) || t.contains(&mark("gantt_today"));
    assert!(told.iter().any(|t| today(&t)), "{told:#?}");
    let content = rt
        .elements()
        .into_iter()
        .filter(|e| e.focusable || e.role == "application" || e.role == "group");
    let summary = content
        .flat_map(|e| [e.accessible_name, e.description])
        .flatten()
        .any(|t| t.contains(&date));
    assert!(summary, "the summary of the view says it");
}

/// `PLV-044`: the line of today is wider than the lines of the units.
#[test]
fn plv044_the_line_of_today_is_wider() {
    let widest = |today| {
        let mut desk = PlanDesk::new(road(three_lanes()));
        desk.today = today;
        let rt = open(desk);
        let all = rt.elements().into_iter().filter(crate::bench::is_seen);
        let lines = all.filter(|e| e.rect[2] < 8.0 && e.rect[3] > 60.0);
        lines.map(|e| e.rect[2]).fold(0.0_f32, f32::max)
    };
    let (without, with) = (widest(None), widest(Some(day("2026-03-16"))));
    assert!(with > without, "{with} and {without}");
}

/// `PLV-044`: over its whole height the line of today is hidden where the title of a mark stands.
#[test]
fn plv044_no_line_runs_through_a_title() {
    let mut desk = PlanDesk::new(road(vec![days("walls", "2026-03-02", "2026-06-28")]));
    desk.today = Some(day("2026-03-05"));
    let rt = open(desk);
    let all: Vec<_> = rt
        .elements()
        .into_iter()
        .filter(crate::bench::is_seen)
        .collect();
    let title = all
        .iter()
        .position(|e| e.text.as_deref().is_some_and(|t| t.contains("#walls")))
        .unwrap();
    let [x, y, w, h] = all[title].rect;
    let thin = |e: &ElementInfo| e.rect[2] <= 4.0 && e.rect[3] > 4.0 && e.effective_fill.is_some();
    let crosses = |e: &ElementInfo| {
        let center = middle(e.rect).0;
        center > x && center < x + w && e.rect[1] < y + h - 1.0 && e.rect[1] + e.rect[3] > y + 1.0
    };
    // What comes later in the window is painted over what came before.
    let over = all
        .iter()
        .skip(title)
        .filter(|e| thin(e) && crosses(e))
        .count();
    assert_eq!(over, 0, "no line over the title");
}

/// `PLV-053`, `PLV-050`, J3.2: by keys through the marks and rows, and along the time.
#[test]
fn plv053_the_keys_of_the_roadmap() {
    let mut rt = open(PlanDesk::new(road(vec![
        days("one", "2026-03-02", "2026-03-20"),
        days("two", "2026-04-01", "2026-04-20"),
        days("three", "2026-05-01", "2026-05-20"),
        days("below", "2026-03-05", "2026-04-25"),
    ])));
    stand(&mut rt, "one");
    for (key, to) in [
        (Key::Right, "two"),
        (Key::End, "three"),
        (Key::Left, "two"),
        (Key::Home, "one"),
        (Key::Down, "below"),
        (Key::Up, "one"),
    ] {
        forget(&mut rt);
        press(&mut rt, key);
        assert_eq!(rt.state.state.current(), Some(&id(to)));
        let changed = |e: &&RoadmapEvent| **e == RoadmapEvent::CurrentChanged(id(to));
        assert_eq!(
            rt.state.events.iter().filter(changed).count(),
            1,
            "{:?}",
            rt.state.events
        );
        assert!(
            crate::bench::said(&mut rt).contains(&format!("#{to}")),
            "{to} is said"
        );
    }
    forget(&mut rt);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.events, [RoadmapEvent::Activated(id("one"))]);
    forget(&mut rt);
    press_with(
        &mut rt,
        Key::Right,
        Mods {
            shift: true,
            ..Mods::default()
        },
    );
    assert_eq!(rt.state.events, [RoadmapEvent::Scrolled]);
}

/// `PLV-059`: the mark of a task that waits is dashed and named so.
#[test]
fn plv059_marks_that_wait() {
    let mut desk = PlanDesk::new(road(three_lanes()));
    desk.pending = vec![id("walls")];
    let mut rt = open(desk);
    let (walls, trees) = (bar(&rt, "#walls"), bar(&rt, "#trees"));
    assert!(
        name(&walls).contains(&mark("gantt_pending")),
        "{}",
        name(&walls)
    );
    assert!(!name(&trees).contains(&mark("gantt_pending")));
    let seen = picture(&mut rt);
    assert_dashed(&seen, walls.rect, "the mark");
    assert_eq!(seen.strokes(trees.rect), 0);
}

fn moving() -> Road {
    let mut desk = PlanDesk::editing(road(three_lanes()));
    desk.structure = true;
    let mut rt = open(desk);
    stand(&mut rt, "walls");
    rt
}

fn proposed(rt: &Road) -> PlanChange {
    let all = plan_proposals(&rt.state.events);
    assert_eq!(all.len(), 1, "{:?}", rt.state.events);
    all[0].change.clone()
}

/// `PLV-060`, `PLV-071`, J6.1: three days to the right: a dashed box, a pale old mark, the new days,
/// then one proposal.
#[test]
fn plv060_a_mark_goes_to_other_days() {
    let width = day_width();
    let mut rt = moving();
    let old = bar(&rt, "#walls").rect;
    let before = look(&rt, old);
    let from = middle(old);
    let to = (from.0 + 3.0 * width, from.1);
    hold(&mut rt, from, to);
    assert!(is_previewed(&rt));
    let words = told(&mut rt);
    assert!(
        words.contains(&day_text(day("2026-03-05"))),
        "the new days: {words}"
    );
    assert_ne!(look(&rt, old), before, "the old mark is pale");
    let all = boxes(&rt);
    let moved = |b: &&[f32; 4]| {
        (b[0] - old[0] - 3.0 * width).abs() < width.max(2.0) && (b[2] - old[2]).abs() < 6.0
    };
    let new = *all
        .iter()
        .find(moved)
        .unwrap_or_else(|| panic!("no box three days on: {all:?}, {old:?}"));
    assert!(picture(&mut rt).is_dashed_box(new));
    assert!(plan_proposals(&rt.state.events).is_empty());
    rt.pointer_up(to.0, to.1);
    settle(&mut rt);
    assert_eq!(
        new_days(&proposed(&rt)),
        to_days("walls", "2026-03-05", "2026-03-31")
    );
}

/// `PLV-060`, J6.1: the view says which deadline and which constraint of the task break, and the
/// proposal names the task.
#[test]
fn plv060_a_broken_deadline_is_said() {
    let on = Constraint {
        kind: ConstraintKind::StartNoLater,
        date: day("2026-03-04"),
    };
    for task in [
        days("t", "2026-03-02", "2026-03-28").deadline(day("2026-03-28")),
        days("t", "2026-03-02", "2026-03-28").constraint(on),
    ] {
        let mut rt = open(PlanDesk::editing(road(vec![task])));
        stand(&mut rt, "t");
        letter(&mut rt, "m");
        let first = told(&mut rt);
        press(&mut rt, Key::PageDown);
        let words = told(&mut rt);
        let plain = |w: &str| w.chars().filter(|c| c.is_alphabetic()).collect::<String>();
        assert!(
            plain(&words).len() > plain(&first).len() || words.contains("2026-03-04"),
            "{first} / {words}"
        );
        press(&mut rt, Key::Enter);
        let all = plan_proposals(&rt.state.events);
        assert_eq!(all[0].breaks, [id("t")]);
    }
}

/// `PLV-061`, J6.1: a drag of one end changes that one; the current task shows where they are.
#[test]
fn plv061_one_end_goes_alone() {
    let width = day_width();
    for (at_end, by, expected) in [
        (true, 4.0, to_days("walls", "2026-03-02", "2026-04-01")),
        (true, -7.0, to_days("walls", "2026-03-02", "2026-03-21")),
        (false, 5.0, to_days("walls", "2026-03-07", "2026-03-28")),
    ] {
        let mut rt = moving();
        let [x, y, w, h] = bar(&rt, "#walls").rect;
        let from = (if at_end { x + w - 3.0 } else { x + 3.0 }, y + h / 2.0);
        drag(&mut rt, from, (from.0 + by * width, from.1));
        assert_eq!(new_days(&proposed(&rt)), expected);
    }
    let rt = moving();
    let place = bar(&rt, "#walls").rect;
    let other = bar(&rt, "#trees").rect;
    assert_ne!(
        look(&rt, place).len(),
        look(&rt, other).len(),
        "the ends of the current task"
    );
}

/// `PLV-061`: a task with no room for its ends moves as a whole, wherever it is taken.
#[test]
fn plv061_a_short_task_moves_whole() {
    let width = day_width();
    let mut rt = open(PlanDesk::editing(road(vec![days(
        "day",
        "2026-03-10",
        "2026-03-11",
    )])));
    rt.state.state.set_level(RoadmapLevel::Month);
    stand(&mut rt, "day");
    let [x, y, w, h] = bar(&rt, "#day").rect;
    let from = (x + w.min(width.max(6.0)) - 1.5, y + h / 2.0);
    drag(&mut rt, from, (from.0 + 6.0 * width, from.1));
    assert_eq!(
        new_days(&proposed(&rt)),
        to_days("day", "2026-03-16", "2026-03-17")
    );
}

fn new_parent(change: &PlanChange) -> Option<&TreePlace> {
    match change {
        PlanChange::Place { task, after, .. } if *task == id("walls") => Some(after),
        _ => None,
    }
}

/// `PLV-062`, J6.2: in the lane of another phase the task becomes its part, in the last one a part
/// of none; its days stay, even if the pointer also goes to the side.
#[test]
fn plv062_a_mark_goes_to_another_lane() {
    for (lane, parent) in [("#trees", Some(id("garden"))), ("#taxes", None)] {
        let mut rt = moving();
        let from = middle(bar(&rt, "#walls").rect);
        let to = middle(bar(&rt, lane).rect);
        drag(&mut rt, from, (to.0 + 20.0, to.1));
        let change = proposed(&rt);
        let place = new_parent(&change).unwrap_or_else(|| panic!("{change:?}"));
        assert_eq!(place.parent, parent, "{lane}");
        let next = rt.state.state.plan().applied(&change).unwrap();
        let old = rt.state.state.plan().task(&id("walls")).unwrap().timing();
        assert_eq!(next.task(&id("walls")).unwrap().timing(), old);
    }
}

/// `PLV-062`: with lanes of the host, or without its word, only the days count.
#[test]
fn plv062_only_days_count_otherwise() {
    let width = day_width();
    for own_lanes in [true, false] {
        let mut state = road(three_lanes());
        if own_lanes {
            let lane = |title: &str, task: &str| Lane {
                title: title.to_owned(),
                tasks: vec![id(task)],
            };
            state.set_lanes(Some(vec![lane("%one", "walls"), lane("%two", "trees")]));
        }
        let mut desk = PlanDesk::editing(state);
        desk.structure = own_lanes;
        let mut rt = open(desk);
        stand(&mut rt, "walls");
        let (from, to) = (
            middle(bar(&rt, "#walls").rect),
            middle(bar(&rt, "#trees").rect),
        );
        drag(&mut rt, from, (from.0 + 3.0 * width, to.1));
        assert_eq!(
            new_days(&proposed(&rt)),
            to_days("walls", "2026-03-05", "2026-03-31")
        );
    }
}

/// `PLV-063`, `PLV-064`, J6.3: steps of 1, 7 and 28 days and large ones of 7, 28 and 91, each said.
#[test]
fn plv064_days_by_keys_at_each_level() {
    for (level, small, large) in [
        (
            RoadmapLevel::Month,
            ("2026-03-03", "2026-03-29"),
            ("2026-03-09", "2026-04-04"),
        ),
        (
            RoadmapLevel::Quarter,
            ("2026-03-09", "2026-04-04"),
            ("2026-03-30", "2026-04-25"),
        ),
        // 2 March and 28 days are 30 March, and 91 days 1 June.
        (
            RoadmapLevel::Year,
            ("2026-03-30", "2026-04-25"),
            ("2026-06-01", "2026-06-27"),
        ),
    ] {
        for (key, (start, end)) in [(Key::Right, small), (Key::PageDown, large)] {
            let mut rt = moving();
            rt.state.state.set_level(level);
            stand(&mut rt, "walls");
            letter(&mut rt, "m");
            rt.take_announcements();
            press(&mut rt, key);
            let said = crate::bench::said(&mut rt);
            assert!(!said.trim().is_empty(), "the step is said");
            let words = said + &told(&mut rt);
            assert!(
                words.contains(&day_text(day(start))),
                "the time it would have: {words}"
            );
            press(&mut rt, Key::Enter);
            assert_eq!(
                new_days(&proposed(&rt)),
                to_days("walls", start, end),
                "{level:?}"
            );
        }
    }
}

/// `PLV-063`, `PLV-061`: one end by keys and by buttons.
#[test]
fn plv063_one_end_without_a_drag() {
    for (sign, action, expected) in [
        ("s", "start", to_days("walls", "2026-03-03", "2026-03-28")),
        ("e", "end", to_days("walls", "2026-03-02", "2026-03-29")),
        ("m", "move", to_days("walls", "2026-03-03", "2026-03-29")),
    ] {
        let mut rt = moving();
        letter(&mut rt, sign);
        press(&mut rt, Key::Right);
        press(&mut rt, Key::Enter);
        assert_eq!(new_days(&proposed(&rt)), expected, "{sign}");
        let mut rt = moving();
        use_tool(&mut rt, action);
        use_tool(&mut rt, "more");
        use_tool(&mut rt, "apply");
        assert_eq!(new_days(&proposed(&rt)), expected, "{action}");
    }
}

/// `PLV-063`, `PLV-062`, J6.3: another lane by keys and by buttons.
#[test]
fn plv063_another_lane_without_a_drag() {
    for by_keys in [true, false] {
        let mut rt = moving();
        if by_keys {
            letter(&mut rt, "m");
            rt.take_announcements();
            press(&mut rt, Key::Down);
            assert!(!crate::bench::said(&mut rt).trim().is_empty());
            press(&mut rt, Key::Enter);
        } else {
            use_tool(&mut rt, "move");
            use_tool(&mut rt, "down");
            use_tool(&mut rt, "apply");
        }
        let change = proposed(&rt);
        let place = new_parent(&change).unwrap_or_else(|| panic!("{change:?}"));
        assert_eq!(place.parent, Some(id("garden")));
    }
}

/// `PLV-065`, J6.4: a phase has no mark and does not move; a milestone moves, but has no ends.
#[test]
fn plv065_phases_and_milestones() {
    let party = Task::milestone(id("party"), "#party", day("2026-03-20"));
    let mut tasks = three_lanes();
    tasks.extend([party, Task::group(id("idea"), "#idea")]);
    let mut rt = open(PlanDesk::editing(road(tasks)));
    for (task, why) in [("garden", "gantt_no_summary"), ("idea", "gantt_no_dates")] {
        stand(&mut rt, task);
        letter(&mut rt, "m");
        let words = reason(&mut rt);
        assert!(words.contains(&format!("~{why}")), "{task}: {words}");
        assert!(!is_previewed(&rt));
        press(&mut rt, Key::Escape);
    }
    stand(&mut rt, "party");
    for sign in ["s", "e"] {
        forget(&mut rt);
        letter(&mut rt, sign);
        let words = reason(&mut rt);
        assert!(words.contains(&mark("gantt_no_milestone")), "{words}");
        assert!(!is_previewed(&rt));
        press(&mut rt, Key::Escape);
    }
    letter(&mut rt, "m");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    assert!(matches!(proposed(&rt), PlanChange::Time { task, .. } if task == id("party")));
}

/// `PLV-070`, `PLV-080`: a finger scrolls, except on the current task; the buttons stand below.
#[test]
fn plv070_a_finger_on_the_roadmap() {
    let mut rt = open_phone(PlanDesk::editing(road(three_lanes())));
    let (x, y) = middle(bar(&rt, "#walls").visible);
    let before = bar(&rt, "#walls").rect[0];
    swipe(&mut rt, (x, y), (x - 60.0, y), 1.0);
    assert!(plan_proposals(&rt.state.events).is_empty());
    let moved = seen_parts(&rt, &["#walls"]);
    assert!(
        moved.first().is_none_or(|b| b.rect[0] < before - 20.0),
        "it scrolls"
    );

    let mut rt = open_phone(PlanDesk::editing(road(three_lanes())));
    assert!(rt.state.state.go_to(&id("walls")));
    settle(&mut rt);
    let first = tool(&mut rt, "move").unwrap();
    assert!(
        first.rect[1] > bar(&rt, "#taxes").rect[1],
        "below the lanes"
    );
    assert!(
        first.rect[2] >= 43.9 && first.rect[3] >= 43.9,
        "{:?}",
        first.rect
    );
    let (x, y) = middle(bar(&rt, "#walls").visible);
    swipe(&mut rt, (x, y), (x + 60.0, y), 1.0);
    let change = proposed(&rt);
    assert!(matches!(change, PlanChange::Time { task, .. } if task == id("walls")));
}

/// `PLV-052`: the way to today is there only where the host gives it.
#[test]
fn plv052_today_on_the_roadmap() {
    let mut rt = open(PlanDesk::new(road(three_lanes())));
    enter(&mut rt);
    letter(&mut rt, "t");
    assert!(rt.state.events.is_empty());
    assert!(control(&rt, "gantt_today").is_none());
    let mut desk = PlanDesk::new(road(three_lanes()));
    desk.today = Some(day("2029-06-01"));
    let mut rt = open(desk);
    enter(&mut rt);
    let button = control(&rt, "gantt_today").expect("a button to go there");
    press_at(&mut rt, middle(button.rect));
    assert_eq!(rt.state.events, [RoadmapEvent::Scrolled]);
    assert!(
        !seen_parts(&rt, &[&day_text(day("2029-06-01"))]).is_empty() || shows(&rt, "<2029-06-01>")
    );
}

/// `PLV-071`: a drag that comes back to where it began changes nothing.
#[test]
fn plv071_back_to_the_start() {
    let width = day_width();
    let mut rt = moving();
    let from = middle(bar(&rt, "#walls").rect);
    let to = (from.0 + 5.0 * width, from.1);
    hold(&mut rt, from, to);
    carry(&mut rt, to, from);
    rt.pointer_up(from.0, from.1);
    settle(&mut rt);
    assert!(plan_proposals(&rt.state.events).is_empty());
    assert!(!is_previewed(&rt));
}
