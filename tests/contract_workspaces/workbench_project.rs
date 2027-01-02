//! `workbench-examples@v2`, the page `project`: plan, work and properties with one history.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::plan::{
    Assignment, Branch, Dependency, Plan, PlanChange, Task, TreePlace, Units, WorkChange,
};
use rune_kit_extended::model::time::Date;
use rune_kit_extended::rune::{Key, Mods, Runtime};

use crate::app::{Gallery, Page, Project};
use crate::helpers::{self, CMD, CMD_ALONE, SHIFT, id, press_at, texts};
use crate::pages::{
    Rect, SIZE, ends_with, go_to, named, new_texts, open, panel, press_button, reach, replace_text,
    texts_in,
};
use crate::support;

const BOARD: &str = "project-board";
const FIELDS: [&str; 5] = ["textbox", "spinbutton", "combobox", "searchbox", "slider"];

fn page() -> Runtime<Gallery> {
    open(
        Page::from_id("project").expect("the page of the contract"),
        SIZE,
    )
}

fn bench(rt: &Runtime<Gallery>) -> &Project {
    rt.state.benches().project().unwrap()
}

fn plan(rt: &Runtime<Gallery>) -> Plan {
    bench(rt).plan().clone()
}

/// Tasks, dependencies, people and work of a plan, to compare two of them exactly.
fn whole(plan: &Plan) -> String {
    format!(
        "{:?} {:?} {:?} {:?}",
        plan.tasks(),
        plan.dependencies(),
        plan.resources(),
        plan.assignments()
    )
}

fn now(rt: &Runtime<Gallery>) -> String {
    whole(bench(rt).plan())
}

/// The tasks that have work, a duration and no tasks below them.
fn worked(plan: &Plan) -> Vec<Id> {
    let all = plan.assignments().iter().map(|one| one.task().clone());
    let mut all: Vec<_> = all.collect();
    all.dedup();
    all
}

fn title(rt: &Runtime<Gallery>, task: &Id) -> String {
    bench(rt).plan().task(task).unwrap().title().to_owned()
}

/// Chooses a task by a press on its row in the plan.
fn choose(rt: &mut Runtime<Gallery>, task: &Id) {
    let place = panel(rt, BOARD, "plan");
    let [left, top, _, height] = ends_with(rt, place, &format!("/row/{}", task.as_str()));
    rt.frame(1.0);
    press_at(rt, [left, top, 120.0, height]);
    assert_eq!(bench(rt).current(), Some(task));
}

fn key(rt: &mut Runtime<Gallery>, sign: &str) {
    support::press(rt, Key::Text(sign.to_owned()));
}

fn undo(rt: &mut Runtime<Gallery>) {
    support::press_with(rt, Key::Text("z".to_owned()), CMD);
}

fn redo(rt: &mut Runtime<Gallery>) {
    support::press_with(rt, Key::Text("y".to_owned()), CMD);
}

/// The field of the properties whose name holds one of these words.
#[track_caller]
fn field(rt: &mut Runtime<Gallery>, words: &[&str]) -> Rect {
    let place = panel(rt, BOARD, "task");
    let all = named(rt, &FIELDS, words).into_iter();
    let mut found = all.filter(|(_, rect)| helpers::contains(place, *rect));
    let all_fields: Vec<_> = named(rt, &FIELDS, &[""])
        .into_iter()
        .map(|one| one.0)
        .collect();
    found
        .next()
        .unwrap_or_else(|| panic!("no field {words:?} in {all_fields:?}"))
        .1
}

/// Writes a value into a field of the properties and takes it.
fn write(rt: &mut Runtime<Gallery>, words: &[&str], value: &str) {
    let place = field(rt, words);
    press_at(rt, place);
    replace_text(rt, value);
    support::press(rt, Key::Enter);
}

/// Opens the work of a day in the panel of the people until it lists one of these tasks, and
/// chooses it. The contract does not name the element; `planning-views@v3` says that a press leads
/// the cursor and *Enter* lists the tasks.
fn choose_in_work(rt: &mut Runtime<Gallery>, among: &[Id]) -> Id {
    let place = panel(rt, BOARD, "work");
    let names: Vec<_> = bench(rt)
        .plan()
        .resources()
        .iter()
        .map(|r| r.name().to_owned())
        .collect();
    let titles: Vec<_> = among
        .iter()
        .map(|task| (task.clone(), title(rt, task)))
        .collect();
    let lines: Vec<Rect> = rt
        .elements()
        .into_iter()
        .filter(|e| helpers::contains(place, e.rect))
        .filter(|e| e.text.as_ref().is_some_and(|text| names.contains(text)))
        .map(|e| e.rect)
        .collect();
    assert!(!lines.is_empty(), "the panel names no person");
    for line in lines {
        for step in 2..10_u8 {
            let x = place[0] + place[2] * f32::from(step) / 10.0;
            let before = places_of(rt, &titles);
            rt.frame(1.0);
            press_at(rt, [x, line[1], 1.0, line[3]]);
            support::press(rt, Key::Enter);
            let after = places_of(rt, &titles);
            let listed = after.into_iter().find(|one| !before.contains(one));
            if let Some((task, rect)) = listed {
                press_at(rt, rect);
                support::press(rt, Key::Escape);
                return task;
            }
            support::press(rt, Key::Escape);
        }
    }
    panic!("no day of the people lists a task");
}

fn places_of(rt: &Runtime<Gallery>, titles: &[(Id, String)]) -> Vec<(Id, Rect)> {
    let all = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.rect[3] > 0.0);
    all.filter_map(|e| {
        let text = e.text.as_deref()?;
        let (task, _) = titles.iter().find(|(_, title)| text.contains(title))?;
        Some((task.clone(), e.rect))
    })
    .collect()
}

/// `WBX-020`, J2.1: a task chosen in the plan or in the work is current in the plan, the work and
/// the properties.
#[test]
fn wbx020_a_chosen_task_is_current_everywhere() {
    let mut rt = page();
    assert!(
        bench(&rt).gantt().baseline().is_some(),
        "the plan has a baseline"
    );
    let tasks = worked(&plan(&rt));
    choose(&mut rt, &tasks[1]);
    let shows = |rt: &mut Runtime<Gallery>, task: &Id| {
        let place = panel(rt, BOARD, "task");
        let words = title(rt, task);
        let drawn = texts_in(rt, place).join(" ");
        let values: Vec<_> = support::nodes(rt)
            .iter()
            .filter_map(|n| n["value"].as_str().map(str::to_owned))
            .collect();
        drawn.contains(&words) || values.iter().any(|value| value.contains(&words))
    };
    assert!(shows(&mut rt, &tasks[1]));
    let work = panel(&mut rt, BOARD, "work");
    let words = title(&rt, &tasks[1]);
    let drawn = texts_in(&rt, work).join(" ") + &names_in(&mut rt, work);
    assert!(drawn.contains(&words), "the work does not name {words:?}");
    let others: Vec<_> = tasks
        .iter()
        .filter(|task| **task != tasks[1])
        .cloned()
        .collect();
    let chosen = choose_in_work(&mut rt, &others);
    assert_eq!(bench(&rt).current(), Some(&chosen));
    assert_eq!(bench(&rt).gantt().current(), Some(&chosen));
    assert!(shows(&mut rt, &chosen));
}

/// The names and descriptions that a screen reader gets inside a rectangle.
fn names_in(rt: &mut Runtime<Gallery>, place: Rect) -> String {
    let all = support::nodes(rt).into_iter();
    let all =
        all.filter(|n| crate::pages::bounds(n).is_some_and(|rect| helpers::contains(place, rect)));
    all.map(|n| format!(" {} {} {}", n["name"], n["value"], n["description"]))
        .collect()
}

/// `WBX-021`, J2.3: changes from the plan and from the properties go into one history; undoing every
/// step by keyboard gives exactly the plan of the start, and redo brings the changes back.
#[test]
fn wbx021_one_history_by_keyboard() {
    let mut rt = page();
    let start = now(&rt);
    assert!(!bench(&rt).can_undo() && !bench(&rt).is_changed());
    let task = worked(&plan(&rt))[0].clone();
    choose(&mut rt, &task);
    key(&mut rt, "m");
    support::press(&mut rt, Key::Right);
    support::press(&mut rt, Key::Enter);
    let moved = now(&rt);
    assert_ne!(moved, start, "the plan is not moved");
    write(&mut rt, &["length", "duration", "days"], "9");
    let longer = now(&rt);
    assert_ne!(longer, moved, "the length does not change");
    write(&mut rt, &["share", "percent", "%"], "35");
    let shared = now(&rt);
    assert_ne!(shared, longer, "the share does not change");
    assert!(bench(&rt).can_undo() && bench(&rt).is_changed());
    choose(&mut rt, &task);
    for before in [&longer, &moved, &start] {
        undo(&mut rt);
        assert_eq!(&now(&rt), before);
    }
    assert!(!bench(&rt).can_undo());
    for after in [&moved, &longer, &shared] {
        redo(&mut rt);
        assert_eq!(&now(&rt), after);
    }
    // On macOS *Cmd* comes without *Ctrl*.
    support::press_with(&mut rt, Key::Text("z".to_owned()), CMD_ALONE);
    assert_eq!(now(&rt), longer);
    support::press_with(&mut rt, Key::Text("y".to_owned()), CMD_ALONE);
    assert_eq!(now(&rt), shared);
}

/// `WBX-021`, J2.6: undo and redo work by buttons too; one button brings back the plan of the start,
/// and that is a step which can be undone.
#[test]
fn wbx021_one_history_by_buttons() {
    let mut rt = page();
    let start = now(&rt);
    let all = worked(&plan(&rt));
    choose(&mut rt, &all[0]);
    let mut steps = vec![start.clone()];
    for sign in ["m", "e"] {
        key(&mut rt, sign);
        support::press(&mut rt, Key::Right);
        support::press(&mut rt, Key::Enter);
        steps.push(now(&rt));
    }
    assert!(steps[0] != steps[1] && steps[1] != steps[2]);
    press_button(&mut rt, &["undo"]);
    assert_eq!(now(&rt), steps[1]);
    press_button(&mut rt, &["redo"]);
    assert_eq!(now(&rt), steps[2]);
    press_button(
        &mut rt,
        &["reset", "plan of the start", "original plan", "start over"],
    );
    assert_eq!(now(&rt), start);
    press_button(&mut rt, &["undo"]);
    assert_eq!(now(&rt), steps[2]);
}

/// `WBX-021`, J2.2: the control that gives a task to a person is a step of the history. The test
/// takes the first control of the properties that lists the people.
#[test]
fn wbx021_a_task_is_given_to_a_person() {
    let mut rt = page();
    let start = now(&rt);
    let task = worked(&plan(&rt))[0].clone();
    choose(&mut rt, &task);
    let has = |rt: &Runtime<Gallery>, person: &Id| {
        let plan = plan(rt);
        plan.assignments()
            .iter()
            .any(|one| one.task() == &task && one.resource() == person)
    };
    let people: Vec<_> = plan(&rt)
        .resources()
        .iter()
        .map(|r| (r.id().clone(), r.name().to_owned()))
        .collect();
    let (person, name) = people
        .iter()
        .find(|(person, _)| !has(&rt, person))
        .expect("a person without this task");
    let given = |rt: &mut Runtime<Gallery>| {
        let roles = [
            "button", "option", "menuitem", "radio", "segment", "checkbox", "switch",
        ];
        let all = named(rt, &roles, &[name])
            .into_iter()
            .map(|one| one.1)
            .collect::<Vec<_>>();
        for place in all {
            press_at(rt, place);
            if has(rt, person) {
                return true;
            }
        }
        false
    };
    if !given(&mut rt) {
        let place = panel(&mut rt, BOARD, "task");
        let roles = ["button", "combobox"];
        let all = named(&rt, &roles, &["person", "people", "give", "who", "assign"]);
        let inside = all.iter().find(|(_, rect)| helpers::contains(place, *rect));
        let opener = inside
            .or(all.first())
            .expect("a control gives the task to a person")
            .1;
        press_at(&mut rt, opener);
        assert!(given(&mut rt), "the task is not given to {name}");
    }
    support::press(&mut rt, Key::Escape);
    press_button(&mut rt, &["undo"]);
    assert_eq!(now(&rt), start);
}

/// `WBX-003`, `WBX-021`: the plan of the start comes back by keyboard alone.
#[test]
fn wbx003_the_plan_of_the_start_comes_back_by_keyboard() {
    let mut rt = page();
    let start = now(&rt);
    let task = worked(&plan(&rt))[0].clone();
    choose(&mut rt, &task);
    key(&mut rt, "m");
    support::press(&mut rt, Key::Right);
    support::press(&mut rt, Key::Enter);
    assert_ne!(now(&rt), start);
    let words = ["reset", "plan of the start", "original plan", "start over"];
    go_to(&mut rt, &["button"], &words);
    support::press(&mut rt, Key::Enter);
    assert_eq!(now(&rt), start);
}

/// `WBX-003`, `WBX-021`: a task is given to a person by keyboard alone. The contract does not name
/// the control: the test takes one that names a person, or else one that is about people, and
/// presses it, its first entries or the key *Space*.
#[test]
fn wbx003_a_task_is_given_by_keyboard() {
    let people = plan(&page()).resources().len();
    let work = |rt: &Runtime<Gallery>| format!("{:?}", plan(rt).assignments());
    let given = (0..=people + 1).any(|down| {
        let mut rt = page();
        let task = worked(&plan(&rt))[0].clone();
        choose(&mut rt, &task);
        let before = work(&rt);
        let place = panel(&mut rt, BOARD, "task");
        let roles = [
            "button", "option", "radio", "segment", "checkbox", "switch", "combobox",
        ];
        let plan_now = plan(&rt);
        let others: Vec<_> = plan_now
            .resources()
            .iter()
            .filter(|person| {
                let mut all = plan_now.assignments().iter();
                !all.any(|one| one.task() == &task && one.resource() == person.id())
            })
            .map(rune_kit_extended::model::plan::Resource::name)
            .collect();
        let words = ["person", "people", "give", "who", "assign"];
        let mut all = named(&rt, &roles, &others);
        all.extend(named(&rt, &roles, &words));
        let inside = all.iter().find(|(_, rect)| helpers::contains(place, *rect));
        let control = inside.or(all.first()).expect("a control gives the task").1;
        reach(&mut rt, control);
        support::press(&mut rt, Key::Enter);
        if work(&rt) != before {
            return true;
        }
        for _ in 0..down {
            support::press(&mut rt, Key::Down);
        }
        for key in [Key::Enter, Key::Text(" ".to_owned())] {
            support::press(&mut rt, key);
            if work(&rt) != before {
                return true;
            }
        }
        false
    });
    assert!(given, "no key gives the task to a person");
}

/// `WBX-022`, J2.4: a value that cannot be read, and a change that the plan does not allow, change
/// nothing and are answered with a reason.
#[test]
fn wbx022_what_cannot_be_is_refused_with_a_reason() {
    let mut rt = page();
    let start = now(&rt);
    let tasks = worked(&plan(&rt));
    choose(&mut rt, &tasks[0]);
    let before = texts(&rt);
    write(&mut rt, &["start", "begin"], "never");
    assert_eq!(now(&rt), start);
    let reason = new_texts(&rt, &before)
        .into_iter()
        .filter(|text| text != "never");
    assert!(reason.count() > 0, "no reason is shown");
    assert!(!bench(&rt).can_undo());
}

/// `WBX-022`: a change that the plan does not allow changes nothing. The page offers no sure way to
/// a circle, so the test asks the state of the example itself, as its views do. Whether the page
/// gives a reason for it can therefore not be seen here.
#[test]
fn wbx022_a_circle_changes_nothing() {
    let mut bench = Project::new().unwrap();
    let start = whole(bench.plan());
    let linked = bench.plan().dependencies()[0].clone();
    // The same two tasks the other way round make a circle.
    let circle = Dependency::new(id("circle"), linked.to().clone(), linked.from().clone());
    let change = WorkChange::Plan(PlanChange::Link(circle));
    assert!(!bench.change(&change, "a circle"));
    assert_eq!(whole(bench.plan()), start);
    assert!(!bench.can_undo());
}

/// `WBX-023`: who has twice a whole day of work has too much, and without work nobody has.
#[test]
fn wbx023_too_much_work_is_found() {
    let mut bench = Project::new().unwrap();
    for one in bench.plan().assignments().to_vec() {
        assert!(bench.change(&WorkChange::Unassign(one), "taken away"));
    }
    assert!(bench.over().is_empty());
    let person = bench.plan().resources()[0].clone();
    let task = worked_by_time(bench.plan());
    let other = Task::days(
        id("extra-task"),
        "Extra",
        Date::new(2026, 3, 2).unwrap(),
        Date::new(2026, 3, 6).unwrap(),
    );
    let place = TreePlace::default();
    let branch = Branch::new(other, place);
    assert!(bench.change(
        &WorkChange::Plan(PlanChange::Add(Box::new(branch))),
        "added"
    ));
    let timing = bench.plan().task(&task).unwrap().timing().unwrap();
    let before = bench
        .plan()
        .task(&id("extra-task"))
        .unwrap()
        .timing()
        .unwrap();
    let same_days = PlanChange::Time {
        task: id("extra-task"),
        before,
        after: timing,
    };
    assert!(bench.change(&WorkChange::Plan(same_days), "moved"));
    for (number, task) in [task, id("extra-task")].into_iter().enumerate() {
        assert!(bench.over().is_empty(), "one whole day is not too much");
        let name = id(&format!("extra{number}"));
        // 1,000 permille are the whole day of a person.
        let one = Assignment::share(name, task, person.id().clone(), 1_000);
        assert!(bench.change(&WorkChange::Assign(one), "given"));
    }
    assert_eq!(bench.over().len(), 1, "{:?}", bench.over());
}

/// `WBX-023`, J2.2: after every change the page names each person who has too much work with the
/// first week, or says that nobody has. Each task gets 1 % first and then the whole day.
#[test]
fn wbx023_the_page_names_who_has_too_much_work() {
    let mut rt = page();
    let tasks = worked(&plan(&rt));
    let words = ["share", "percent", "%"];
    for task in &tasks {
        choose(&mut rt, task);
        write(&mut rt, &words, "1");
    }
    assert!(bench(&rt).over().is_empty(), "1 % is not too much");
    let nobody = texts(&rt);
    for task in &tasks {
        choose(&mut rt, task);
        write(&mut rt, &words, "100");
        let over = bench(&rt).over().join(" ");
        for person in plan(&rt).resources() {
            let drawn = texts(&rt).into_iter();
            // The panel of the people shows the name alone; here a week stands with it.
            let mut told = drawn.filter(|text| {
                text.contains(person.name()) && text.contains(|sign: char| sign.is_ascii_digit())
            });
            if over.contains(person.name()) || over.contains(person.id().as_str()) {
                assert!(told.next().is_some(), "{} is not named", person.name());
            }
        }
    }
    assert!(
        !bench(&rt).over().is_empty(),
        "whole days never come together in this plan"
    );
    // What is said while nobody has too much goes with it and comes back after it. The same task is
    // current each time.
    let drawn = texts(&rt);
    let gone: Vec<_> = nobody
        .iter()
        .filter(|text| !text.contains(|sign: char| sign.is_ascii_digit()))
        .filter(|text| !drawn.contains(text))
        .collect();
    assert!(!gone.is_empty(), "nobody is still said, or never was");
    for task in &tasks {
        choose(&mut rt, task);
        write(&mut rt, &words, "1");
    }
    assert!(bench(&rt).over().is_empty());
    let drawn = texts(&rt);
    assert!(
        gone.iter().any(|text| drawn.contains(text)),
        "the page does not say again that nobody has too much: {gone:?}"
    );
}

/// A task with a duration.
fn worked_by_time(plan: &Plan) -> Id {
    let mut all = plan.tasks().iter();
    let found = all.find(|task| task.timing().is_some() && !task.is_milestone());
    found.expect("a task with a duration").id().clone()
}

/// `WBX-024`, J2.5: a task is created, named, moved and deleted in the plan; the properties and the
/// people follow with the same step.
#[test]
fn wbx024_tasks_are_created_arranged_and_deleted() {
    let mut rt = page();
    let task = worked(&plan(&rt))[0].clone();
    choose(&mut rt, &task);
    let before: Vec<_> = plan(&rt)
        .tasks()
        .iter()
        .map(|one| one.id().clone())
        .collect();
    key(&mut rt, "n");
    replace_text(&mut rt, "Xyzzy");
    support::press(&mut rt, Key::Enter);
    let plan_now = plan(&rt);
    let new: Vec<_> = plan_now
        .tasks()
        .iter()
        .filter(|one| !before.contains(one.id()))
        .collect();
    assert_eq!(new.len(), 1);
    assert_eq!(new[0].title(), "Xyzzy");
    let new = new[0].id().clone();
    choose(&mut rt, &new);
    let place = panel(&mut rt, BOARD, "task");
    let shown = texts_in(&rt, place).join(" ") + &names_in(&mut rt, place);
    assert!(
        shown.contains("Xyzzy"),
        "the properties do not follow: {shown}"
    );
    let at = plan_now.place_of(&new);
    let arrange = Mods { alt: true, ..SHIFT };
    let mut moved = false;
    for arrow in [Key::Up, Key::Down, Key::Left] {
        support::press_with(&mut rt, arrow, arrange);
        moved |= plan(&rt).place_of(&new) != at;
    }
    assert!(moved, "the task cannot be arranged");
    support::press(&mut rt, Key::Delete);
    assert!(plan(&rt).task(&new).is_none());
    assert!(
        !texts(&rt).iter().any(|text| text == "Xyzzy"),
        "a panel still shows it"
    );
    undo(&mut rt);
    assert!(plan(&rt).task(&new).is_some());

    choose(&mut rt, &task);
    let whole_plan = now(&rt);
    support::press(&mut rt, Key::Delete);
    let plan_now = plan(&rt);
    assert!(plan_now.task(&task).is_none());
    assert!(plan_now.assignments().iter().all(|one| one.task() != &task));
    undo(&mut rt);
    assert_eq!(
        now(&rt),
        whole_plan,
        "one step brings back the task and its work"
    );
}

/// `WBX-025`, J2.6: in the panel of the people work is moved, given to someone else, changed in its
/// amount, and people are added and removed; the keys are those of `planning-views@v3`.
#[test]
fn wbx025_work_is_changed_in_the_panel_of_the_people() {
    let tasks = |rt: &Runtime<Gallery>| worked(&plan(rt));
    let ways: [(&str, Key, &str); 3] = [
        ("m", Key::Right, "moved"),
        ("m", Key::Down, "given away"),
        ("a", Key::Right, "changed in amount"),
    ];
    for (sign, arrow, what) in ways {
        let mut rt = page();
        let start = now(&rt);
        let among = tasks(&rt);
        let chosen = choose_in_work(&mut rt, &among);
        let holders = |rt: &Runtime<Gallery>| {
            let plan = plan(rt);
            let all = plan.assignments().iter();
            let mut all: Vec<_> = all
                .filter(|one| one.task() == &chosen)
                .map(|one| one.resource().as_str().to_owned())
                .collect();
            all.sort();
            all
        };
        let held = holders(&rt);
        let changed = [arrow.clone(), opposite(&arrow)].into_iter().any(|arrow| {
            key(&mut rt, sign);
            support::press(&mut rt, arrow);
            support::press(&mut rt, Key::Enter);
            let changed = now(&rt) != start && (what != "given away" || holders(&rt) != held);
            support::press(&mut rt, Key::Escape);
            changed
        });
        assert!(changed, "work is not {what}");
        press_button(&mut rt, &["undo"]);
        assert_eq!(now(&rt), start);
    }
    let mut rt = page();
    let start = plan(&rt);
    let among = tasks(&rt);
    let task = choose_in_work(&mut rt, &among);
    key(&mut rt, "g");
    support::press(&mut rt, Key::Down);
    support::press(&mut rt, Key::Enter);
    let people = |plan: &Plan| {
        plan.assignments()
            .iter()
            .filter(|one| one.task() == &task)
            .count()
    };
    assert_eq!(people(&plan(&rt)), people(&start) + 1, "no person is added");
    press_button(&mut rt, &["undo"]);
    choose_in_work(&mut rt, std::slice::from_ref(&task));
    support::press(&mut rt, Key::Delete);
    support::press(&mut rt, Key::Enter);
    assert_eq!(
        people(&plan(&rt)),
        people(&start) - 1,
        "no person is removed"
    );
}

fn opposite(arrow: &Key) -> Key {
    if *arrow == Key::Down {
        Key::Up
    } else {
        Key::Left
    }
}

/// `WBX-025`: the properties show the share of the current task in percent and take another one.
#[test]
fn wbx025_the_properties_take_another_share() {
    let mut rt = page();
    let plan_now = plan(&rt);
    let one = plan_now
        .assignments()
        .iter()
        .find_map(|one| match one.units() {
            Units::Share { permille } => Some((one.clone(), permille)),
            _ => None,
        });
    let (one, permille) = one.expect("some work is a share");
    choose(&mut rt, one.task());
    let words = ["share", "percent", "%"];
    let place = field(&mut rt, &words);
    let shown = texts_in(&rt, place).join(" ") + &names_in(&mut rt, place);
    // 1,000 permille are 100 percent.
    assert!(
        shown.contains(&(permille / 10).to_string()),
        "{permille} permille in {shown:?}"
    );
    write(&mut rt, &words, "35");
    let units = plan(&rt).assignment(one.id()).unwrap().units();
    assert_eq!(units, Units::Share { permille: 350 });
}
