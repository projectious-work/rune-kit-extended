//! `planning-views@v3`: what holds for all three views, and the answers of the host (J4 to J7).

use rune_kit_extended::model::base::{Applied, Id, Loadable};
use rune_kit_extended::model::plan::{Plan, Task};
use rune_kit_extended::model::time::Date;
use rune_kit_extended::rune::{Cx, El, Env, Key, Mods, Runtime};
use rune_kit_extended::rune_kit::{Kit, root};
use rune_kit_extended::view::messages::{Messages, PlanEditMessages, PlanWorkMessages};
use rune_kit_extended::view::planning::ResourceState;
use rune_kit_extended::view::stories::{Story, stories};
use rune_kit_extended::view::tokens::Density;

use crate::bench::{
    assert_fingers_fit, day, drag, letter, mark, middle, name, press_on, shows, texts,
};
use crate::planning_calendar::month;
use crate::planning_desk::{
    HasProposal, PlanDesk, Shown, TOOLS, Window, assert_dashed, enter, forget, is_previewed, look,
    new_days, notice, open, open_phone, picture, plan_proposals, reason, seen_part, seen_parts,
    stand, to_days, tool, use_tool,
};
use crate::planning_model::{days, id, share};
use crate::planning_resources::{MONDAY, TUESDAY, plan_of, state};
use crate::planning_roadmap::road;
use crate::support::{click, press, press_with, settle};

/// `walls` on five days, `roof` in the next week, and one task each without a time and without
/// anyone who works on it.
fn tasks() -> Vec<Task> {
    vec![
        days("walls", MONDAY, "2026-03-07"),
        days("roof", "2026-03-09", "2026-03-14"),
        Task::group(id("idea"), "#idea"),
        days("alone", "2026-03-18", "2026-03-21"),
    ]
}

fn resources() -> ResourceState {
    let all = vec![
        share("a", "walls", "ann", 500),
        share("b", "roof", "ann", 500),
    ];
    state(tasks(), &["ann", "bo"], all)
}

/// Runs a check for each view.
macro_rules! each_view {
    ($check:ident) => {
        $check(resources);
        $check(|| month(tasks()));
        $check(|| road(tasks()));
    };
}

/// Runs a check for both views whose tasks move, with the key that moves.
macro_rules! both_moving {
    ($check:ident) => {
        $check(|| month(tasks()), "v");
        $check(|| road(tasks()), "m");
    };
}

fn content(plan: &Plan) -> String {
    format!(
        "{:?} {:?} {:?}",
        plan.tasks(),
        plan.resources(),
        plan.assignments()
    )
}

/// `PLV-050`: nothing that the user does changes the plan, and the state already holds what an
/// event tells.
#[test]
fn plv050_views_change_no_data() {
    fn check<T: Shown>(start: fn() -> T) {
        let mut desk = PlanDesk::editing(start());
        desk.today = Some(day(TUESDAY));
        let mut rt = open(desk);
        let before = content(rt.state.state.plan());
        stand(&mut rt, "walls");
        for key in [
            Key::Right,
            Key::Down,
            Key::Left,
            Key::Up,
            Key::End,
            Key::Home,
            Key::PageDown,
        ] {
            press(&mut rt, key.clone());
            assert!(
                rt.state.events.is_empty() || rt.state.at_event == rt.state.state.snapshot(),
                "{key:?}"
            );
        }
        for sign in ["t", "m", "v", "s", "e", "a", "g", "+", "-"] {
            letter(&mut rt, sign);
            press(&mut rt, Key::Right);
            press(&mut rt, Key::Enter);
            press(&mut rt, Key::Escape);
        }
        press(&mut rt, Key::Delete);
        assert_eq!(content(rt.state.state.plan()), before);
    }
    each_view!(check);
}

/// `PLV-050`: at the first and the last day that a date can name the views stay as they are.
#[test]
fn plv050_views_stay_within_the_years() {
    fn check<T: Shown>(mut state: T, show: fn(&mut T, Date), to: Date) {
        show(&mut state, to);
        let mut rt = open(PlanDesk::new(state));
        enter(&mut rt);
        let shift = Mods {
            shift: true,
            ..Mods::default()
        };
        for key in [
            Key::Right,
            Key::Down,
            Key::End,
            Key::PageDown,
            Key::Left,
            Key::Up,
            Key::Home,
            Key::PageUp,
        ] {
            press(&mut rt, key.clone());
            press_with(&mut rt, key, shift);
        }
        assert!(!texts(&rt).is_empty());
    }
    // The bounds: 1 January of year 1 and 31 December 9999 (`PLV-050` names none; both are dates).
    for to in [
        Date::new(9_999, 12, 31).unwrap(),
        Date::new(1, 1, 1).unwrap(),
    ] {
        check(resources(), |s, to| s.show(to), to);
        check(month(tasks()), |s, to| s.show(to), to);
        let far = vec![Task::milestone(id("far"), "#far", to)];
        check(road(far), |s, _| assert!(s.go_to(&id("far"))), to);
    }
}

/// `PLV-051`: each task can become current, also without people, time or lane; the views show and
/// mark it.
#[test]
fn plv051_each_task_can_be_current() {
    fn check<T: Shown>(start: fn() -> T) {
        let mut rt = open(PlanDesk::new(start()));
        for task in ["walls", "roof", "idea", "alone"] {
            assert!(rt.state.state.go_to(&id(task)), "{task}");
            assert_eq!(rt.state.state.current(), Some(&id(task)));
            settle(&mut rt);
        }
        assert!(!rt.state.state.go_to(&id("gone")));
        assert_eq!(rt.state.state.current(), Some(&id("alone")));
    }
    each_view!(check);

    fn marked<T: Shown>(start: fn() -> T, _: &str) {
        let mut rt = open(PlanDesk::new(start()));
        let place = seen_part(&rt, &["#walls"]).rect;
        let before = look(&rt, place);
        assert!(rt.state.state.go_to(&id("walls")));
        settle(&mut rt);
        assert_ne!(look(&rt, seen_part(&rt, &["#walls"]).rect), before);
    }
    both_moving!(marked);
}

/// `PLV-051`, J5.1: a task that is years away comes into view.
#[test]
fn plv051_going_to_a_task_shows_it() {
    fn check<T: Shown>(mut state: T) {
        assert!(state.go_to(&id("far")));
        let rt = open(PlanDesk::new(state));
        assert!(shows(&rt, "#far"), "{:#?}", texts(&rt));
    }
    let far = || {
        vec![
            days("walls", MONDAY, TUESDAY),
            days("far", "2029-06-05", "2029-06-07"),
        ]
    };
    check(month(far()));
    check(road(far()));
    let all = vec![share("a", "far", "ann", 500)];
    let mut people = state(far(), &["ann"], all);
    assert!(people.go_to(&id("far")));
    let rt = open(PlanDesk::new(people));
    assert!(shows(&rt, "<2029-06-05>"));
}

/// `PLV-051`, `PLV-050`, J5: the chosen task stays chosen when the host gives a changed plan.
#[test]
fn plv051_the_choice_stays_with_a_new_plan() {
    fn check<T: Shown>(start: fn() -> T) {
        let mut rt = open(PlanDesk::new(start()));
        assert!(rt.state.state.go_to(&id("roof")));
        settle(&mut rt);
        let people = rt.state.state.plan().resources().to_vec();
        let all = rt.state.state.plan().assignments().to_vec();
        let mut changed = tasks();
        changed[1] = days("roof", "2026-03-10", "2026-03-15");
        rt.state.state.take(plan_of(changed, people, all));
        settle(&mut rt);
        assert_eq!(rt.state.state.current(), Some(&id("roof")));
    }
    each_view!(check);
    let mut rt = open(PlanDesk::new(month(tasks())));
    let before = seen_part(&rt, &["#roof"]).rect;
    let mut changed = tasks();
    changed[1] = days("roof", "2026-03-10", "2026-03-15");
    rt.state
        .state
        .set_plan(Plan::new(changed, Vec::new()).unwrap());
    settle(&mut rt);
    assert!(
        seen_part(&rt, &["#roof"]).rect[0] > before[0] + 1.0,
        "the new days are drawn"
    );
}

/// `PLV-052`: in the resource view too there is no today without the host.
#[test]
fn plv052_today_comes_from_the_host() {
    let mut rt = open(PlanDesk::new(resources()));
    enter(&mut rt);
    letter(&mut rt, "t");
    assert!(rt.state.events.is_empty());
    assert!(!shows(&rt, &mark("gantt_today")) && !shows(&rt, &mark("plan_today_on")));
    let mut desk = PlanDesk::new(resources());
    desk.today = Some(day("2029-06-05"));
    let mut rt = open(desk);
    enter(&mut rt);
    letter(&mut rt, "t");
    assert_eq!(
        rt.state.state.cursor().map(|(_, date)| date),
        Some(day("2029-06-05"))
    );
    assert!(shows(&rt, "<2029-06-05>"));
}

/// `PLV-053`: one stop of the Tab key for the content; the others are buttons.
#[test]
fn plv053_one_stop_for_the_content() {
    fn check<T: Shown>(start: fn() -> T) {
        let mut rt = open(PlanDesk::editing(start()));
        let mut stops: Vec<(String, &'static str)> = Vec::new();
        for _ in 0..60 {
            press(&mut rt, Key::Tab);
            let Some(here) = rt.elements().into_iter().find(|e| e.focused) else {
                continue;
            };
            if stops.first().is_some_and(|(path, _)| *path == here.path) {
                break;
            }
            stops.push((here.path, here.role));
        }
        let controls = [
            "button", "radio", "tab", "switch", "checkbox", "toggle", "combo",
        ];
        let content = stops
            .iter()
            .filter(|(_, role)| !controls.iter().any(|c| role.contains(c)));
        assert_eq!(content.count(), 1, "{stops:#?}");
    }
    each_view!(check);
}

/// `PLV-054`, J4.1: twenty times the tasks and people build the same number of elements.
#[test]
fn plv054_a_frame_builds_what_is_visible() {
    fn many(count: i64) -> (Vec<Task>, Vec<String>) {
        let start = day(MONDAY).day_number();
        let date = |n: i64| Date::from_day_number(start + n).unwrap();
        let task = |n: i64| {
            let from = n % 40;
            Task::days(
                Id::new(format!("t{n}")),
                format!("#t{n}"),
                date(from),
                date(from + 20),
            )
        };
        (
            (0..count).map(task).collect(),
            (0..count).map(|n| format!("p{n}")).collect(),
        )
    }
    fn parts<T: Shown>(state: T) -> usize {
        open(PlanDesk::new(state)).elements().len()
    }
    let few = many(200);
    let lots = many(4_000);
    let people = |(tasks, names): &(Vec<Task>, Vec<String>)| {
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let all = names
            .iter()
            .enumerate()
            .map(|(n, who)| share(&format!("a{n}"), &format!("t{n}"), who, 500));
        parts(state(tasks.clone(), &names, all.collect()))
    };
    for (what, few, lots) in [
        ("resources", people(&few), people(&lots)),
        (
            "calendar",
            parts(month(few.0.clone())),
            parts(month(lots.0.clone())),
        ),
        (
            "roadmap",
            parts(road(few.0.clone())),
            parts(road(lots.0.clone())),
        ),
    ] {
        // A few more are fine, for example in the list of rows that come next.
        assert!(
            lots <= few + few / 4,
            "{what}: {few} parts for 200 and {lots} for 4,000 tasks"
        );
    }
}

/// `PLV-055`, J4.2: the presets while data are loading, empty or failed.
#[test]
fn plv055_presets_for_the_state_of_the_data() {
    fn check<T: Shown>(start: fn() -> T) {
        for (data, expected) in [
            (Loadable::Loading, mark("loading")),
            (Loadable::Empty, mark("empty")),
            (
                Loadable::Failed("The disk is full".to_owned()),
                mark("failed"),
            ),
        ] {
            let failed = matches!(data, Loadable::Failed(_));
            let mut desk = PlanDesk::new(start());
            desk.data = data;
            let rt = open(desk);
            assert!(shows(&rt, &expected), "{expected} in {:#?}", texts(&rt));
            assert_eq!(shows(&rt, "The disk is full"), failed);
            assert!(
                !shows(&rt, "#walls") && !shows(&rt, "%ann"),
                "no data beside it"
            );
        }
    }
    each_view!(check);
}

/// The texts without a place for a value that differ between English and German.
fn english_only() -> Vec<String> {
    macro_rules! pairs {
        ($kind:ident: $($field:ident)+) => {
            vec![$(($kind::default().$field, $kind::german().$field)),+]
        };
    }
    let mut all = pairs!(Messages:
        plan_close plan_list_next plan_list_previous plan_next plan_no_tasks plan_non_working
        plan_other_lane plan_previous plan_lanes plan_resources plan_toolbar gantt_day gantt_week
        gantt_month gantt_quarter gantt_today gantt_pending gantt_locked gantt_milestone gantt_move
        gantt_apply gantt_cancel gantt_change_start gantt_change_end gantt_choose gantt_more gantt_less
        gantt_dismiss gantt_toolbar gantt_zoom);
    all.extend(pairs!(PlanWorkMessages: amount join leave more less above below));
    all.extend(pairs!(PlanEditMessages: roadmap_keys calendar_keys lane_before lane_after));
    let german: Vec<String> = all.iter().map(|(_, german)| german.clone()).collect();
    let all = all
        .into_iter()
        .filter(|(english, german)| english != german);
    let all = all.map(|(english, _)| english);
    all.filter(|t| !t.contains('{') && !t.is_empty() && !german.contains(t))
        .collect()
}

/// `PLV-056`: with German texts no English one is left, and the host writes the dates.
#[test]
fn plv056_every_text_comes_from_the_messages() {
    fn check<T: Shown>(start: fn() -> T) {
        let mut desk = PlanDesk::editing(start());
        desk.german = true;
        desk.today = Some(day(TUESDAY));
        desk.pending = vec![id("walls")];
        desk.locked = vec![id("roof")];
        let mut rt = open(desk);
        stand(&mut rt, "alone");
        let english = english_only();
        assert!(english.len() > 10);
        let all = texts(&rt);
        let found: Vec<_> = all.iter().filter(|t| english.contains(t)).collect();
        assert!(found.is_empty(), "{found:#?}");
        assert!(rt.state.dated.get() > 0, "the host writes the dates");
        assert!(all.iter().any(|t| t.contains("<2026-03-")), "{all:#?}");
    }
    each_view!(check);
}

/// `PLV-057`: lines are higher where the design gives more room, and large enough for a finger on
/// touch.
#[test]
fn plv057_heights_follow_the_design() {
    fn check<T: Shown>(start: fn() -> T, title: &str) {
        let height = |density| {
            let mut desk = PlanDesk::new(start());
            desk.density = Some(density);
            let rt = open(desk);
            seen_part(&rt, &[title]).rect[3]
        };
        let (small, large) = (height(Density::Compact), height(Density::Comfortable));
        assert!(small < large, "{title}: {small} and {large}");
        let phone = open_phone(PlanDesk::editing(start()));
        assert_fingers_fit(&phone);
    }
    check(resources, "%ann");
    check(|| month(tasks()), "#walls");
    check(|| road(tasks()), "#walls");
}

/// `PLV-058`: a story for each view, which shows something by itself and answers to nothing.
#[test]
fn plv058_each_view_has_a_story() {
    for wanted in [
        "planning.resources.day",
        "planning.calendar.month",
        "planning.roadmap.month",
    ] {
        assert_story(wanted);
    }
}

fn story(wanted: &'static str) -> Story {
    let mut all: Vec<_> = stories().into_iter().filter(|s| s.id == wanted).collect();
    assert_eq!(all.len(), 1, "{wanted}");
    all.remove(0)
}

fn story_view((wanted, dark): &(&'static str, bool), _: &mut Cx<(&'static str, bool)>) -> El {
    root((story(wanted).build)(&Kit::neutral(*dark)), Vec::new())
}

/// The story is there, shows its view in light and dark and has no handlers.
pub fn assert_story(wanted: &'static str) {
    assert_eq!(story(wanted).feature, "planning");
    for dark in [false, true] {
        let mut rt = Runtime::new(
            (wanted, dark),
            story_view,
            (1200.0, 800.0),
            Env::new(dark, 1.0),
        );
        settle(&mut rt);
        let before = texts(&rt);
        assert!(before.len() > 5, "{wanted} shows {before:#?}");
        let place = rt
            .elements()
            .into_iter()
            .filter(|e| e.role != "text" && !name(e).is_empty());
        let place = place
            .min_by(|a, b| a.rect[2].total_cmp(&b.rect[2]))
            .unwrap();
        press_on(&mut rt, &place);
        rt.pointer_move(0.5, 0.5);
        settle(&mut rt);
        assert_eq!(texts(&rt), before, "a story does nothing");
    }
}

/// `PLV-066`, J6.5: without the host's word there is no key, drag or button to move a task.
#[test]
fn plv066_moving_is_off_at_first() {
    fn check<T: Shown>(start: fn() -> T, _: &str)
    where
        T::Event: HasProposal,
    {
        let mut rt = open(PlanDesk::new(start()));
        for name in TOOLS {
            assert!(tool(&mut rt, name).is_none(), "{name}");
        }
        stand(&mut rt, "walls");
        for sign in ["v", "s", "e", "m"] {
            letter(&mut rt, sign);
            assert!(!is_previewed(&rt), "{sign}");
            press(&mut rt, Key::Right);
            press(&mut rt, Key::Enter);
            press(&mut rt, Key::Escape);
        }
        let mut rt = open(PlanDesk::new(start()));
        assert!(rt.state.state.go_to(&id("walls")));
        settle(&mut rt);
        let walls = seen_part(&rt, &["#walls"]);
        let (x, y) = middle(walls.rect);
        drag(&mut rt, (x, y), (x + walls.rect[2] * 0.4, y));
        assert!(plan_proposals(&rt.state.events).is_empty());
    }
    both_moving!(check);
}

/// `PLV-065`, J6.4: locked and waiting tasks stay, and the view says why; a locked one is named so.
#[test]
fn plv065_locked_and_waiting_tasks_stay() {
    fn check<T: Shown>(start: fn() -> T, sign: &str)
    where
        T::Event: HasProposal,
    {
        for (waits, why) in [(false, "gantt_no_locked"), (true, "gantt_no_waiting")] {
            let mut desk = PlanDesk::editing(start());
            if waits {
                desk.pending = vec![id("walls")];
            } else {
                desk.locked = vec![id("walls")];
            }
            let mut rt = open(desk);
            let locked = mark("gantt_locked");
            assert_eq!(name(&seen_part(&rt, &["#walls"])).contains(&locked), !waits);
            assert!(!name(&seen_part(&rt, &["#roof"])).contains(&locked));
            stand(&mut rt, "walls");
            for key in [sign, "s", "e"] {
                forget(&mut rt);
                letter(&mut rt, key);
                let words = reason(&mut rt);
                assert!(words.contains(&mark(why)), "{key}: {words}");
                assert!(!is_previewed(&rt));
                press(&mut rt, Key::Escape);
            }
            let walls = seen_part(&rt, &["#walls"]);
            let (x, y) = middle(walls.rect);
            drag(&mut rt, (x, y), (x + walls.rect[2] * 0.4, y));
            assert!(plan_proposals(&rt.state.events).is_empty());
        }
    }
    both_moving!(check);
}

/// `PLV-071`, J6.3: what changes nothing, Escape, the button for it and a cancelled drag propose
/// nothing.
#[test]
fn plv071_nothing_changed_proposes_nothing() {
    fn check<T: Shown>(start: fn() -> T, sign: &str)
    where
        T::Event: HasProposal,
    {
        let mut rt = open(PlanDesk::editing(start()));
        stand(&mut rt, "walls");
        letter(&mut rt, sign);
        press(&mut rt, Key::Enter);
        press(&mut rt, Key::Escape);
        letter(&mut rt, sign);
        press(&mut rt, Key::Right);
        press(&mut rt, Key::Left);
        press(&mut rt, Key::Enter);
        press(&mut rt, Key::Escape);
        letter(&mut rt, sign);
        press(&mut rt, Key::Right);
        press(&mut rt, Key::Escape);
        assert!(!is_previewed(&rt));
        use_tool(&mut rt, "move");
        use_tool(&mut rt, "more");
        use_tool(&mut rt, "cancel");
        assert!(!is_previewed(&rt));
        let walls = seen_part(&rt, &["#walls"]);
        let (x, y) = middle(walls.rect);
        crate::bench::hold(&mut rt, (x, y), (x + walls.rect[2] * 0.4, y));
        assert!(is_previewed(&rt));
        rt.cancel_pointer();
        settle(&mut rt);
        assert!(!is_previewed(&rt));
        assert!(plan_proposals(&rt.state.events).is_empty());
    }
    both_moving!(check);
}

/// `PLV-071`, `PLV-059`, J6: the task waits with a dashed outline until the host answers. A refusal
/// shows its reason until the user dismisses it; an answer to something else is `Stale`.
#[test]
fn plv071_the_host_answers() {
    fn check<T: Shown>(start: fn() -> T, sign: &str)
    where
        T::Event: HasProposal,
    {
        let mut rt = open(PlanDesk::editing(start()));
        let propose = |rt: &mut Window<T>| {
            stand(rt, "walls");
            letter(rt, sign);
            press(rt, Key::Right);
            press(rt, Key::Enter);
            let all = plan_proposals(&rt.state.events);
            assert_eq!(all.len(), 1, "{:?}", rt.state.events);
            all[0].clone()
        };
        let first = propose(&mut rt);
        assert_eq!(
            new_days(&first.change),
            to_days("walls", TUESDAY, "2026-03-08")
        );
        assert!(first.contradicts.is_empty() && first.breaks.is_empty());
        assert_eq!(rt.state.state.open_numbers(), [first.number]);
        let walls = seen_part(&rt, &["#walls"]);
        assert!(
            name(&walls).contains(&mark("gantt_pending")),
            "{}",
            name(&walls)
        );
        assert_dashed(&picture(&mut rt), walls.rect, "the task that waits");

        for answer in [T::accept as fn(&mut T, u64) -> Applied, |s, n| {
            s.reject(n, "no")
        }] {
            assert_eq!(
                answer(&mut rt.state.state, first.number + 1_000),
                Applied::Stale
            );
        }
        assert_eq!(rt.state.state.open_numbers(), [first.number]);
        assert_eq!(
            rt.state.state.reject(first.number, "It rains"),
            Applied::Accepted
        );
        settle(&mut rt);
        assert!(rt.state.state.open_numbers().is_empty());
        assert!(notice(&rt).is_some_and(|n| n.contains("It rains")));
        assert!(!name(&seen_part(&rt, &["#walls"])).contains(&mark("gantt_pending")));
        click(&mut rt, "plan/notice/dismiss");
        assert!(notice(&rt).is_none());

        let second = propose(&mut rt);
        let next = rt.state.state.plan().applied(&second.change).unwrap();
        rt.state.state.take(next);
        assert_eq!(rt.state.state.accept(second.number), Applied::Accepted);
        settle(&mut rt);
        assert_eq!(rt.state.state.accept(second.number), Applied::Stale);
        assert!(!name(&seen_part(&rt, &["#walls"])).contains(&mark("gantt_pending")));
        let back = rt
            .state
            .state
            .plan()
            .applied(&second.change.inverse())
            .unwrap();
        assert_eq!(
            back.tasks(),
            start().plan().tasks(),
            "the inverse restores the plan"
        );
    }
    both_moving!(check);
}

/// `PLV-071`: a new plan in which the task is gone or has another time ends the action; one that
/// changes something else does not.
#[test]
fn plv071_a_new_plan_ends_the_action() {
    fn check<T: Shown>(start: fn() -> T, sign: &str)
    where
        T::Event: HasProposal,
    {
        let mut gone = tasks();
        gone.remove(0);
        let mut other = tasks();
        other[0] = days("walls", TUESDAY, "2026-03-08");
        let mut aside = tasks();
        aside[3] = days("alone", "2026-03-19", "2026-03-22");
        for (tasks, goes_on) in [(gone, false), (other, false), (aside, true)] {
            let mut rt = open(PlanDesk::editing(start()));
            stand(&mut rt, "walls");
            letter(&mut rt, sign);
            press(&mut rt, Key::Right);
            assert!(is_previewed(&rt));
            rt.state.state.take(Plan::new(tasks, Vec::new()).unwrap());
            settle(&mut rt);
            assert_eq!(is_previewed(&rt), goes_on);
            if !goes_on {
                press(&mut rt, Key::Enter);
                assert!(plan_proposals(&rt.state.events).is_empty());
            }
        }
    }
    both_moving!(check);
}

/// `PLV-033`, `PLV-059`: in the list of a day a task that waits says so.
#[test]
fn plv059_entries_of_a_list_that_wait() {
    let mut desk = PlanDesk::new(month(tasks()));
    desk.pending = vec![id("walls")];
    let mut rt = open(desk);
    enter(&mut rt);
    press(&mut rt, Key::Enter);
    let all = seen_parts(&rt, &["#walls", &mark("gantt_pending")]);
    assert!(all.len() > 1, "the bar and the entry: {all:#?}");
}
