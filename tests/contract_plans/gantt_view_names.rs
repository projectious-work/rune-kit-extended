//! `gantt-view@v2`: what the rows say to a screen reader, and the switches of the baseline, the
//! critical path, the details and the groups.

use rune_kit_extended::model::plan::{
    Baseline, Constraint, ConstraintKind, Dependency, DependencyKind, Plan, Planned, SlackRules,
    Task, TaskGroup, Timing,
};
use rune_kit_extended::view::messages::{GanttDetailMessages, Messages};
use rune_kit_extended::view::planning::GanttEvent;

use crate::common::{
    get, id, ids, link, march, numbers, picture, plan, says, task, there, title, without, words_of,
};
use crate::gantt_host::{GRID, Host, WIDE, Window, host, open, row_key, spot};
use crate::support::{click, rect, settle};

fn row_words(rt: &Window, name: &str) -> String {
    words_of(rt, &row_key(name))
}

/// The words of one row of a plan, in a fresh window.
fn said(given: Host, name: &str) -> String {
    row_words(&open(given, WIDE), name)
}

/// `GNT-041`, `GNT-044`, J1.2: a row names title, first and last day, progress and what it depends
/// on. A task from 2 March up to and without 5 March ends on the 4th.
#[test]
fn gnt041_a_row_names_title_dates_progress_and_dependencies() {
    let given = plan(
        vec![task("draw", 2, 5).progress(0.4), task("glue", 9, 12)],
        vec![link("d-g", "draw", "glue")],
    );
    let rt = open(host(given), WIDE);
    let draw = row_words(&rt, "draw");
    for part in [title("draw").as_str(), "2 Mar 2026", "4 Mar 2026", "40"] {
        assert!(draw.contains(part), "{part} in {draw}");
    }
    assert!(!draw.contains("5 Mar 2026"), "the excluded end: {draw}");
    assert!(!draw.contains("glue"), "it depends on nothing: {draw}");
    let glue = row_words(&rt, "glue");
    assert!(glue.contains(&title("draw")), "{glue}");
}

/// `GNT-041`, J1.2: the type and the lag of a dependency are told: each of the four types, a lag
/// and a lead give another name.
#[test]
fn gnt041_type_and_lag_of_a_dependency_are_told() {
    let with = |link: Dependency| {
        let tasks = vec![task("draw", 2, 5), task("glue", 9, 12)];
        said(host(plan(tasks, vec![link])), "glue")
    };
    let base = || link("d-g", "draw", "glue");
    let mut all: Vec<String> = [
        DependencyKind::FinishToStart,
        DependencyKind::StartToStart,
        DependencyKind::FinishToFinish,
        DependencyKind::StartToFinish,
    ]
    .map(|kind| with(base().kind(kind)))
    .to_vec();
    let late = with(base().lag_minutes(2 * 1_440));
    assert!(
        numbers(&without(&late, &["2 Mar 2026"])).contains(&2),
        "{late}"
    );
    all.push(late);
    all.push(with(base().lag_minutes(-2 * 1_440)));
    for (index, one) in all.iter().enumerate() {
        assert!(!all[index + 1..].contains(one), "told twice alike: {one}");
    }
}

/// `GNT-043`, `GNT-041`: with the same title and the same days a task and a summary differ by
/// name; a milestone is called so.
#[test]
fn gnt043_the_three_kinds_differ_by_name() {
    let simple = plan(
        vec![Task::days(id("a"), "Same", march(2), march(5))],
        vec![],
    );
    let summary = plan(
        vec![
            Task::group(id("a"), "Same"),
            task("part", 2, 5).parent(id("a")),
        ],
        vec![],
    );
    assert_ne!(said(host(simple), "a"), said(host(summary), "a"));
    let words = Messages {
        gantt_milestone: "[[milestone]]".into(),
        ..Messages::default()
    };
    let mut given = host(plan(
        vec![
            task("work", 2, 5),
            Task::milestone(id("fair"), title("fair"), march(5)),
        ],
        vec![],
    ));
    given.kit = given.kit.with_ext(words);
    let rt = open(given, WIDE);
    assert!(row_words(&rt, "fair").contains("[[milestone]]"));
    assert!(!row_words(&rt, "work").contains("[[milestone]]"));
}

/// `GNT-044`: the dates of the host stand for those of the library in the tree and in the names,
/// and the tools speak with the words of the Kit.
#[test]
fn gnt044_texts_and_dates_come_from_the_host() {
    let words = Messages {
        gantt_go_to: "[[go]]".into(),
        gantt_today: "[[today]]".into(),
        gantt_milestone: "[[milestone]]".into(),
        gantt_pending: "[[pending]]".into(),
        ..Messages::german()
    };
    let mut given = host(plan(
        vec![
            task("draw", 2, 5),
            Task::milestone(id("fair"), title("fair"), march(9)),
        ],
        vec![],
    ));
    given.kit = given.kit.with_ext(words);
    given.dates = Some(|date| format!("<{}/{}>", date.day(), date.month()));
    given.today = Some(march(3));
    given.pending = ids(&["draw"]);
    let mut rt = open(given, WIDE);
    let name = row_words(&rt, "draw");
    assert!(name.contains("<2/3>") && name.contains("<4/3>"), "{name}");
    assert!(!name.contains("2026"), "no date of the library: {name}");
    assert!(name.contains("[[pending]]"), "{name}");
    for text in ["[[go]]", "[[today]]", "[[milestone]]", "<9/3>"] {
        assert!(says(&mut rt, text), "{text}");
    }
}

/// `GNT-028`: a task that the host marks as pending says so, and its picture has the outline; the
/// others do not.
#[test]
fn gnt028_pending_tasks_say_so() {
    let words = Messages {
        gantt_pending: "[[pending]]".into(),
        ..Messages::default()
    };
    let open_with = |pending: &[&str]| {
        let mut given = host(plan(vec![task("a", 2, 9), task("b", 2, 9)], vec![]));
        given.kit = given.kit.with_ext(words.clone());
        given.pending = ids(pending);
        open(given, WIDE)
    };
    let mut plain = open_with(&[]);
    let mut rt = open_with(&["b"]);
    assert!(row_words(&rt, "b").contains("[[pending]]"));
    assert!(!row_words(&rt, "a").contains("[[pending]]"));
    assert!(!row_words(&plain, "b").contains("[[pending]]"));
    let ((left, y), (right, _)) = (spot(&rt, "b", 2.0), spot(&rt, "b", 9.0));
    let area = [left - 4.0, y - 14.0, right - left + 8.0, 28.0];
    let changed = picture(&mut rt).part(area) != picture(&mut plain).part(area);
    assert!(changed, "the outline");
}

/// The plan of the baseline tests: `build` was planned for 3 to 5 March and is now from 10 to 13,
/// 7 days later at its start and 8 at its end. `free` was not planned.
fn compared() -> (Plan, Baseline) {
    let now = plan(vec![task("build", 10, 14), task("free", 2, 4)], vec![]);
    let planned = vec![
        Planned::days(id("build"), march(3), march(6)),
        Planned::days(id("gone"), march(3), march(6)),
    ];
    (now, Baseline::new("First plan", planned).unwrap())
}

/// `GNT-052`, `GNT-050`, J6.1: a dated row says the name of the baseline, its dates and by how many
/// days start and end deviate; a task without planned dates says nothing of it. A legend has the
/// name.
#[test]
fn gnt052_dated_rows_say_the_baseline_and_the_deviation() {
    let (now, baseline) = compared();
    let mut rt = open(host(now), WIDE);
    assert!(!says(&mut rt, "First plan"));
    rt.state.gantt.set_baseline(Some(baseline));
    settle(&mut rt);
    let build = row_words(&rt, "build");
    for part in ["First plan", "3 Mar 2026", "5 Mar 2026", "10 Mar 2026"] {
        assert!(build.contains(part), "{part} in {build}");
    }
    let dates = ["3 Mar 2026", "5 Mar 2026", "10 Mar 2026", "13 Mar 2026"];
    // The longer dates first, since "3 Mar 2026" also ends "13 Mar 2026".
    let left = without(&build, &[dates[3], dates[2], dates[1], dates[0]]);
    let days = numbers(&left);
    assert!(days.contains(&7) && days.contains(&8), "{build}");
    assert!(!row_words(&rt, "free").contains("First plan"));
    let legend = rt.elements().into_iter().filter_map(|one| one.text);
    assert!(legend.into_iter().any(|text| text.contains("First plan")));
}

/// `GNT-051`, `GNT-014`, J6.2: only with a baseline there is a switch; it hides and shows the
/// baseline, each time with one event. Another plan leaves the baseline as it is.
#[test]
fn gnt051_a_switch_hides_and_shows_the_baseline() {
    let (now, baseline) = compared();
    let mut rt = open(host(now), WIDE);
    let key = "plan/toolbar/item/baseline";
    assert!(!there(&rt, key), "no switch without a baseline");
    rt.state.gantt.set_baseline(Some(baseline.clone()));
    settle(&mut rt);
    assert!(rt.state.gantt.baseline_shown(), "shown at first");
    for shown in [false, true] {
        rt.state.events.clear();
        click(&mut rt, key);
        assert_eq!(rt.state.events, [GanttEvent::BaselineShown(shown)]);
        assert_eq!(rt.state.gantt.baseline_shown(), shown);
        assert_eq!(row_words(&rt, "build").contains("First plan"), shown);
    }
    rt.state
        .gantt
        .set_plan(plan(vec![task("build", 20, 24)], vec![]));
    settle(&mut rt);
    assert_eq!(rt.state.gantt.baseline(), Some(&baseline));
    assert!(row_words(&rt, "build").contains("3 Mar 2026"));
}

/// `a` takes two days and holds back `b` of two days; `c` takes one of these four days and has the
/// three others as slack. 2 March is a Monday.
fn delayed() -> Plan {
    plan(
        vec![task("a", 2, 4), task("b", 4, 6), task("c", 2, 3)],
        vec![link("a-b", "a", "b")],
    )
}

fn marked_critical() -> Host {
    let mut given = host(delayed());
    given.kit = given.kit.with_ext(GanttDetailMessages {
        critical_count: "[[count]]".into(),
        no_critical: "[[none]]".into(),
        ..GanttDetailMessages::default()
    });
    given.kit = given.kit.with_ext(Messages {
        slack_critical: "[[critical]]".into(),
        ..Messages::default()
    });
    given
}

/// `GNT-060`, `GNT-061`, `GNT-062`, J7.1, J7.2: only with rules the rows say who is critical and
/// how much slack the others have, and the summary counts them; the switch hides and shows it,
/// each time with one event, and the choice stays for other rules.
#[test]
fn gnt061_rows_and_summary_say_the_critical_path() {
    let mut rt = open(marked_critical(), WIDE);
    let key = "plan/toolbar/item/critical";
    assert!(rt.state.gantt.critical_path().is_none());
    assert!(!there(&rt, key), "no switch without rules");
    let plain = row_words(&rt, "c");
    assert!(!words_of(&rt, GRID).contains("[[count]]"));
    rt.state.gantt.set_slack_rules(Some(SlackRules::default()));
    settle(&mut rt);
    let all_plain = [row_words(&open(marked_critical(), WIDE), "a")];
    if !rt.state.gantt.critical_shown() {
        click(&mut rt, key);
    }
    assert_ne!(row_words(&rt, "a"), all_plain[0], "a says it");
    let slack = row_words(&rt, "c");
    let more = without(&slack, &["2 Mar 2026", "c-work"]);
    assert!(numbers(&more).contains(&3), "three days of slack: {slack}");
    assert!(words_of(&rt, GRID).contains("[[count]]"));
    for shown in [false, true] {
        rt.state.events.clear();
        click(&mut rt, key);
        assert_eq!(rt.state.events, [GanttEvent::CriticalShown(shown)]);
        assert_eq!(rt.state.gantt.critical_shown(), shown);
        assert_eq!(row_words(&rt, "c") == plain, !shown);
        assert_eq!(words_of(&rt, GRID).contains("[[count]]"), shown);
    }
    click(&mut rt, key);
    let other = SlackRules {
        near_minutes: 1_440,
        ..SlackRules::default()
    };
    rt.state.gantt.set_slack_rules(Some(other));
    settle(&mut rt);
    assert!(!rt.state.gantt.critical_shown(), "the choice stays");
    assert!(rt.state.gantt.critical_path().is_some());
}

/// `GNT-061`: the summary of the view says how many tasks are critical: in a plan of three tasks
/// with two of them critical another number than with one.
#[test]
fn gnt061_the_summary_counts_the_critical_tasks() {
    let count = |given: Plan| {
        let mut rt = open(host(given), WIDE);
        rt.state.gantt.set_slack_rules(Some(SlackRules::default()));
        let _ = rt.state.gantt.set_critical_shown(true);
        settle(&mut rt);
        words_of(&rt, GRID)
    };
    let two = count(delayed());
    let one = count(plan(
        vec![task("a", 2, 6), task("b", 4, 5), task("c", 2, 3)],
        vec![],
    ));
    assert!(numbers(&two).contains(&2), "{two}");
    assert!(numbers(&one).contains(&1), "{one}");
    assert_ne!(two, one);
}

/// `GNT-063`, J7.3: with the plan that the host accepted `c` takes seven days and is the critical
/// one, at once.
#[test]
fn gnt063_a_new_plan_changes_the_critical_path() {
    let mut rt = open(host(delayed()), WIDE);
    rt.state.gantt.set_slack_rules(Some(SlackRules::default()));
    let minutes = |rt: &Window, name: &str| {
        let slack = rt.state.gantt.slack_of(&id(name)).unwrap();
        slack.total_minutes
    };
    assert_eq!(minutes(&rt, "a"), Some(0));
    assert_eq!(minutes(&rt, "c"), Some(3 * 1_440));
    rt.state.gantt.set_plan(plan(
        vec![task("a", 2, 4), task("b", 4, 6), task("c", 2, 7)],
        vec![link("a-b", "a", "b")],
    ));
    assert_eq!(minutes(&rt, "a"), Some(1_440));
    assert_eq!(minutes(&rt, "c"), Some(0));
}

/// `GNT-064`, J7.3: a circle through a summary task has no critical path: the view says so and the
/// host gets the error.
#[test]
fn gnt064_a_circle_through_a_summary_is_said() {
    let mut given = marked_critical();
    given.gantt.set_plan(plan(
        vec![
            Task::group(id("top"), title("top")),
            task("a", 2, 4).parent(id("top")),
            task("b", 4, 6),
        ],
        vec![link("t-b", "top", "b"), link("b-a", "b", "a")],
    ));
    given.gantt.set_slack_rules(Some(SlackRules::default()));
    let _ = given.gantt.set_critical_shown(true);
    let mut rt = open(given, WIDE);
    let error = rt.state.gantt.critical_path().unwrap().unwrap_err();
    assert_eq!(error.code(), "dependency_cycle");
    assert!(there(&rt, "plan/critical"));
    assert!(says(&mut rt, "[[none]]"));
    assert!(!there(&open(marked_critical(), WIDE), "plan/critical"));
}

/// `GNT-071`, `GNT-070`, J8.1: the outline number stands in the name only where the host shows it.
#[test]
fn gnt071_outline_numbers_are_told_where_they_are_shown() {
    let given = || {
        plan(
            vec![
                task("zero", 2, 4),
                Task::group(id("top"), title("top")),
                task("x", 2, 4).parent(id("top")),
                task("y", 2, 4).parent(id("top")),
            ],
            vec![],
        )
    };
    for shown in [false, true] {
        let mut with = host(given());
        with.outline = shown;
        let rt = open(with, WIDE);
        assert_eq!(row_words(&rt, "y").contains("2.2"), shown);
        assert_eq!(row_words(&rt, "x").contains("2.1"), shown);
    }
}

/// `GNT-071`, `GNT-072`, `GNT-074`, J8.1: a row says its deadline with the days by which it is
/// missed (ends on the 13th, due on the 11th: 2), its constraint and whether it is kept, and the
/// number of its parts. The task has not moved.
#[test]
fn gnt071_rows_say_deadline_constraint_and_parts() {
    let base = || task("build", 9, 14);
    let say = |task: Task| said(host(plan(vec![task], vec![])), "build");
    let plain = say(base());
    let all = ["9 Mar 2026", "13 Mar 2026", "11 Mar 2026", "20 Mar 2026"];

    let late = say(base().deadline(march(11)));
    assert!(late.contains("11 Mar 2026"), "{late}");
    assert!(numbers(&without(&late, &all)).contains(&2), "{late}");
    let kept = say(base().deadline(march(20)));
    assert!(kept.contains("20 Mar 2026"), "{kept}");
    assert_ne!(
        without(&late, &all),
        without(&kept, &all),
        "missed or not is told"
    );

    let mut seen = vec![plain.clone()];
    for kind in ConstraintKind::ALL {
        let name = say(base().constraint(Constraint {
            kind,
            date: march(20),
        }));
        assert!(name.contains("20 Mar 2026"), "{kind:?}: {name}");
        let words = without(&name, &all);
        assert!(!seen.contains(&words), "{kind:?} is told: {name}");
        seen.push(words);
    }
    let broken = GanttDetailMessages::default();
    let broken = GanttDetailMessages {
        broken: "[[broken]]".into(),
        ..broken
    };
    for (day, is_broken) in [(9, false), (20, true)] {
        let constraint = Constraint {
            kind: ConstraintKind::StartNoEarlier,
            date: march(day),
        };
        let mut given = host(plan(vec![base().constraint(constraint)], vec![]));
        given.kit = given.kit.with_ext(broken.clone());
        assert_eq!(said(given, "build").contains("[[broken]]"), is_broken);
    }

    let pause = Timing::Days {
        start: march(10),
        end: march(11),
    };
    let split = plan(vec![base().pauses([pause])], vec![]);
    let rt = open(host(split), WIDE);
    let name = row_words(&rt, "build");
    assert!(numbers(&without(&name, &all)).contains(&2), "{name}");
    assert!(name.contains("9 Mar 2026") && name.contains("13 Mar 2026"));
}

fn teams() -> Vec<TaskGroup> {
    vec![
        TaskGroup::new(id("blue"), "Team Blue", ids(&["sell", "draw"])),
        TaskGroup::new(id("red"), "Team Red", ids(&["glue", "nobody"])),
        TaskGroup::new(id("idle"), "Team Idle", ids(&["nobody"])),
    ]
}

fn phased() -> Plan {
    plan(
        vec![
            Task::group(id("one"), title("one")),
            task("draw", 2, 5).parent(id("one")),
            task("glue", 5, 9).parent(id("one")),
            task("sell", 9, 12),
            task("rest", 9, 12),
        ],
        vec![link("d-g", "draw", "glue")],
    )
}

/// `GNT-073`, J8.2: the tasks without children stand under the groups in their order, those of no
/// group follow; numbers, plan and critical path stay, also for a new plan; without the groups the
/// tree is folded as before.
#[test]
fn gnt073_groups_of_the_host_stand_for_the_parents() {
    let given = phased();
    let mut with = host(given.clone());
    with.outline = true;
    let mut rt = open(with, WIDE);
    rt.state.gantt.set_slack_rules(Some(SlackRules::default()));
    let path = rt.state.gantt.critical_path().unwrap().unwrap().clone();
    assert!(rt.state.gantt.set_folded(&id("one"), true));
    rt.state.gantt.set_groups(teams()).unwrap();
    settle(&mut rt);
    assert_eq!(rt.state.gantt.groups(), teams());
    let shown: Vec<String> = rt.state.gantt.shown().map(ToString::to_string).collect();
    let order = ["blue", "draw", "sell", "red", "glue", "rest"];
    let other = ["blue", "sell", "draw", "red", "glue", "rest"];
    assert!(shown == order || shown == other, "{shown:?}");
    assert!(says(&mut rt, "Team Blue") && says(&mut rt, "Team Red"));
    assert!(!says(&mut rt, "Team Idle"), "a group without tasks");
    assert!(get(&rt, &row_key("blue")).open.is_some());
    assert!(row_words(&rt, "glue").contains("1.2"), "its number stays");
    assert_eq!(rt.state.gantt.plan().tasks(), given.tasks());
    assert_eq!(rt.state.gantt.critical_path(), Some(Ok(&path)));
    rt.state.gantt.set_plan(given);
    settle(&mut rt);
    assert_eq!(rt.state.gantt.groups(), teams(), "they stay");
    assert!(there(&rt, &row_key("blue")));
    rt.state.gantt.set_groups(vec![]).unwrap();
    settle(&mut rt);
    assert!(rt.state.gantt.is_folded(&id("one")), "folded as before");
    let shown: Vec<String> = rt.state.gantt.shown().map(ToString::to_string).collect();
    assert_eq!(shown, ["one", "sell", "rest"]);
}

/// `GNT-073`, J8.2: groups that share an identity with a task or with each other, or that share a
/// task, are refused and nothing changes.
#[test]
fn gnt073_groups_that_share_are_refused() {
    let mut rt = open(host(phased()), WIDE);
    rt.state.gantt.set_groups(teams()).unwrap();
    let group = |name: &str, tasks: &[&str]| TaskGroup::new(id(name), "New", ids(tasks));
    let wrong = [
        vec![group("rest", &["draw"])],
        vec![group("x", &["draw"]), group("x", &["glue"])],
        vec![group("x", &["draw"]), group("y", &["draw", "glue"])],
    ];
    for groups in wrong {
        let error = rt.state.gantt.set_groups(groups.clone()).unwrap_err();
        assert_eq!(error.code(), "duplicate_id", "{groups:?}");
        assert_eq!(rt.state.gantt.groups(), teams(), "nothing changes");
    }
}

/// `GNT-065`: the tree does not mark critical tasks again. With and without the critical path the
/// part of the row left of the axis is the same picture, the part on the axis is not.
#[test]
fn gnt065_the_tree_does_not_mark_critical_tasks() {
    let mut given = marked_critical();
    given.gantt.set_slack_rules(Some(SlackRules::default()));
    let mut rt = open(given, WIDE);
    let mut row = |shown: bool| {
        let _ = rt.state.gantt.set_critical_shown(shown);
        rt.pointer_move(2.0, 2.0);
        settle(&mut rt);
        settle(&mut rt);
        let place = rect(&rt, &row_key("a"));
        let axis = rect(&rt, "plan/axis");
        let image = picture(&mut rt);
        let tree = image.part([place[0], place[1], axis[0] - 2.0 - place[0], place[3]]);
        (tree, image.part([axis[0], place[1], axis[2], place[3]]))
    };
    let (with, without) = (row(true), row(false));
    assert!(!with.0.is_empty() && with.0 == without.0, "the tree");
    assert_ne!(with.1, without.1, "the bar");
}
