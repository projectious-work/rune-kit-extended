//! The Gantt view (`gantt-view@v1`) without a window, along the journeys.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "planning")]

use std::path::Path;

use rune_kit_extended::model::base::{Id, Loadable};
use rune_kit_extended::model::plan::{Baseline, Dependency, DependencyKind, Plan, Planned, Task};
use rune_kit_extended::model::time::{DAY_MS, Date, Instant, Weekday, WorkCalendar, Zone};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, WheelEvent};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::messages::Locale;
use rune_kit_extended::view::planning::{GanttEvent, GanttState, GanttView, Zoom};
use serde_json::Value;

const SIZE: (u32, u32) = (1000, 420);

struct App {
    gantt: GanttState,
    events: Vec<GanttEvent>,
    today: Option<Date>,
    pending: Vec<Id>,
    data: Loadable<()>,
    dark: bool,
    first: Weekday,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let view = GanttView::new("Schedule", |a: &App| &a.gantt, |a: &mut App| &mut a.gantt)
        .pending(app.pending.clone())
        .data(app.data.clone())
        .on_event(|a: &mut App, event, _| a.events.push(event));
    let view = match app.today {
        Some(day) => view.today(day),
        None => view,
    };
    let locale = Locale::default().first_day_of_week(app.first);
    view.build(app, &Kit::neutral(app.dark).with_ext(locale))
}

fn id(text: &str) -> Id {
    Id::new(text)
}

fn march(day: i8) -> Date {
    Date::new(2026, 3, day).unwrap()
}

fn april(day: i8) -> Date {
    Date::new(2026, 4, day).unwrap()
}

fn task(name: &str, title: &str, from: Date, to: Date, parent: &str, done: f64) -> Task {
    Task::days(id(name), title, from, to)
        .parent(id(parent))
        .progress(done)
}

fn plan() -> Plan {
    let tasks = vec![
        Task::group(id("design"), "Design"),
        task("research", "Research", march(2), march(7), "design", 1.0),
        task("mockups", "Mockups", march(9), march(14), "design", 0.6),
        Task::milestone(id("signoff"), "Sign-off", march(16))
            .parent(id("design"))
            .progress(1.0),
        Task::group(id("build"), "Build"),
        task("api", "Interface", march(17), march(28), "build", 0.3),
        task("ui", "Screens", march(19), april(4), "build", 0.1),
        task("docs", "Documentation", march(30), april(9), "build", 0.0),
        Task::milestone(id("release"), "Release", april(13)),
    ];
    let link = |name: &str, from: &str, to: &str| Dependency::new(id(name), id(from), id(to));
    let dependencies = vec![
        link("1", "research", "mockups"),
        link("2", "mockups", "signoff"),
        link("3", "signoff", "api"),
        link("4", "api", "ui")
            .kind(DependencyKind::StartToStart)
            .lag_minutes(2 * 24 * 60),
        link("5", "ui", "docs").kind(DependencyKind::FinishToFinish),
        link("6", "docs", "release"),
    ];
    Plan::new(tasks, dependencies).unwrap()
}

fn app_of(plan: Plan) -> App {
    App {
        gantt: GanttState::new("gantt", plan, Zone::utc()),
        events: Vec::new(),
        today: None,
        pending: Vec::new(),
        data: Loadable::Ready(()),
        dark: false,
        first: Weekday::Monday,
    }
}

fn app() -> App {
    app_of(plan())
}

fn run(app: App) -> Runtime<App> {
    let mut rt = Runtime::new(
        app,
        view,
        (SIZE.0 as f32, SIZE.1 as f32),
        Env::new(false, 1.0),
    );
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<App>) {
    for _ in 0..4 {
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn press_with(rt: &mut Runtime<App>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn press(rt: &mut Runtime<App>, key: Key) {
    press_with(rt, key, Mods::default());
}

fn typed(rt: &mut Runtime<App>, text: &str) {
    press(rt, Key::Text(text.into()));
}

fn events(rt: &mut Runtime<App>) -> Vec<GanttEvent> {
    std::mem::take(&mut rt.state.events)
}

fn said(rt: &mut Runtime<App>) -> Vec<String> {
    let all = rt.take_announcements();
    all.into_iter().map(|(t, _)| t).collect()
}

fn nodes(rt: &Runtime<App>, role: &str) -> Vec<Value> {
    fn walk(value: &Value, role: &str, out: &mut Vec<Value>) {
        match value {
            Value::Object(map) => {
                if value["role"] == role {
                    out.push(value.clone());
                }
                map.values().for_each(|v| walk(v, role, out));
            }
            Value::Array(all) => all.iter().for_each(|v| walk(v, role, out)),
            _ => {}
        }
    }
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    let mut out = Vec::new();
    walk(&tree, role, &mut out);
    out
}

/// The names of the rows, from the top.
fn rows(rt: &Runtime<App>) -> Vec<String> {
    let all = nodes(rt, "row");
    all.iter()
        .map(|n| n["name"].as_str().unwrap_or_default().to_owned())
        .collect()
}

/// The titles of the rows that are built.
fn titles(rt: &Runtime<App>) -> Vec<String> {
    let title = |name: &String| name.split(", ").next().unwrap_or_default().to_owned();
    rows(rt).iter().map(title).collect()
}

fn current(rt: &Runtime<App>) -> String {
    rt.state
        .gantt
        .current()
        .map_or_else(String::new, ToString::to_string)
}

fn rect(rt: &Runtime<App>, key: &str) -> [f32; 4] {
    rt.presented(key).unwrap_or_else(|| panic!("no {key}")).0
}

/// Where the middle of a day is on the axis, in the window.
fn x_of(rt: &Runtime<App>, day: Date) -> f32 {
    let [left, _, width, _] = rect(rt, "gantt/axis");
    let view = rt.state.gantt.viewport().x;
    let at = (day.day_number() * DAY_MS + DAY_MS / 2) as f64;
    left + ((at - view.start()) / (view.end() - view.start())) as f32 * width
}

fn y_of(rt: &Runtime<App>, row: usize) -> f32 {
    let [_, top, _, _] = rect(rt, "gantt/axis");
    top + (row as f64 - rt.state.gantt.viewport().y.start()) as f32 * 24.0 + 12.0
}

fn tap(rt: &mut Runtime<App>, x: f32, y: f32) {
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

fn focus_rows(rt: &mut Runtime<App>) {
    for _ in 0..12 {
        press(rt, Key::Tab);
        let focused = rt.elements().into_iter().filter(|e| e.focused);
        if focused
            .map(|e| e.key)
            .any(|k| k.as_deref() == Some("gantt/grid"))
        {
            return;
        }
    }
    panic!("the rows are no tab stop");
}

// --- J1: read a plan ---

#[test]
fn gnt020_gnt040_gnt041_the_rows_say_the_plan() {
    let mut rt = run(app());
    assert_eq!(
        titles(&rt),
        [
            "Design",
            "Research",
            "Mockups",
            "Sign-off",
            "Build",
            "Interface",
            "Screens",
            "Documentation",
            "Release"
        ]
    );
    let all = rows(&rt);
    // The phase spans its tasks; five days done, five at 60 %, the milestone weighs nothing.
    assert_eq!(
        all[0],
        "Design, summary task, 2 Mar 2026 to 16 Mar 2026, 80% done"
    );
    assert_eq!(
        all[2],
        "Mockups, task, 9 Mar 2026 to 13 Mar 2026, 60% done, \
         depends on Research (finish to start)"
    );
    assert_eq!(
        all[3],
        "Sign-off, milestone, 16 Mar 2026, 100% done, depends on Mockups (finish to start)"
    );
    assert!(
        all[6].ends_with("depends on Interface (start to start, lag 2 days)"),
        "{}",
        all[6]
    );
    let tree = nodes(&rt, "tree-grid");
    assert_eq!(tree[0]["name"], "Schedule");
    assert_eq!(
        tree[0]["description"],
        // The last day is that of the milestone "Release".
        "9 tasks from 2 Mar 2026 to 13 Apr 2026"
    );
    assert_eq!(nodes(&rt, "column-header").len(), 3);
    let first = &nodes(&rt, "row")[0];
    assert_eq!(first["level"], 1);
    assert_eq!(first["states"][0], "expanded");
    rt.state.pending = vec![id("mockups")];
    settle(&mut rt);
    assert!(rows(&rt)[2].ends_with(", pending"));
}

#[test]
fn gnt009_gnt044_a_timed_plan_reads_in_its_zone() {
    let at = |text| Instant::parse(text).unwrap();
    let timed = |name: &str, from, to| Task::timed(id(name), name, at(from), at(to));
    let tasks = vec![
        timed("Freeze", "2026-03-02T08:00:00Z", "2026-03-02T16:30:00Z"),
        timed("Deploy", "2026-03-03T08:00:00Z", "2026-03-04T08:00:00Z"),
    ];
    let link = Dependency::new(id("1"), id("Freeze"), id("Deploy")).lag_minutes(-90);
    let plan = Plan::new(tasks, vec![link]).unwrap();
    let mut app = app_of(plan);
    app.gantt = GanttState::new(
        "gantt",
        app.gantt.plan().clone(),
        Zone::new("Europe/Berlin").unwrap(),
    );
    let rt = run(app);
    assert_eq!(
        rows(&rt),
        [
            "Freeze, task, 2 Mar 2026 09:00 to 2 Mar 2026 17:30, 0% done",
            "Deploy, task, 3 Mar 2026 09:00 to 4 Mar 2026 09:00, 0% done, \
             depends on Freeze (finish to start, lag -90 min)",
        ]
    );
}

// --- J2: by keyboard ---

#[test]
fn gnt030_gnt042_the_keys_move_fold_and_announce() {
    let mut rt = run(app());
    // One tab stop for all rows: from them, Tab goes on to the buttons.
    focus_rows(&mut rt);
    press(&mut rt, Key::Tab);
    let focused = rt.elements().into_iter().find(|e| e.focused);
    let focused = focused.and_then(|e| e.key).unwrap_or_default();
    assert!(focused.starts_with("gantt/toolbar/"), "{focused}");
    focus_rows(&mut rt);
    events(&mut rt);
    press(&mut rt, Key::Down);
    assert_eq!(current(&rt), "design");
    assert!(said(&mut rt)[0].starts_with("Design, summary task"));
    assert_eq!(events(&mut rt), [GanttEvent::CurrentChanged(id("design"))]);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::End);
    assert_eq!(current(&rt), "release");
    press(&mut rt, Key::Home);
    events(&mut rt);

    // Left folds the phase; the lines into it go with its rows.
    press(&mut rt, Key::Left);
    let folded = |folded| GanttEvent::Folded {
        task: id("design"),
        folded,
    };
    assert_eq!(events(&mut rt), [folded(true)]);
    assert_eq!(titles(&rt)[..2], ["Design", "Build"]);
    assert_eq!(nodes(&rt, "row")[0]["states"][0], "collapsed");
    press(&mut rt, Key::Right);
    assert_eq!(events(&mut rt), [folded(false)]);
    typed(&mut rt, " ");
    assert_eq!(events(&mut rt), [folded(true)]);
    typed(&mut rt, " ");
    events(&mut rt);

    // Right again goes to the first part, Left back to the whole.
    press(&mut rt, Key::Right);
    assert_eq!(current(&rt), "research");
    press(&mut rt, Key::Left);
    assert_eq!(current(&rt), "design");
}

#[test]
fn gnt025_gnt026_gnt031_the_keys_zoom_pan_and_go() {
    let mut rt = run(App {
        today: Some(march(20)),
        ..app()
    });
    focus_rows(&mut rt);
    press(&mut rt, Key::End);
    events(&mut rt);
    let middle = |rt: &Runtime<App>| {
        let x = rt.state.gantt.viewport().x;
        (x.start() + x.end()) / 2.0
    };
    let before = middle(&rt);
    typed(&mut rt, "+");
    assert_eq!(rt.state.gantt.zoom(), Zoom::Day);
    assert!((middle(&rt) - before).abs() < 1.0);
    let all = events(&mut rt);
    assert!(
        matches!(
            all[..],
            [
                GanttEvent::Zoomed(Zoom::Day),
                GanttEvent::ViewportChanged(_)
            ]
        ),
        "{all:?}"
    );
    typed(&mut rt, "+");
    assert!(events(&mut rt).is_empty(), "no level beyond the closest");
    for zoom in [Zoom::Week, Zoom::Month, Zoom::Quarter] {
        typed(&mut rt, "-");
        assert_eq!(rt.state.gantt.zoom(), zoom);
    }
    typed(&mut rt, "+");
    typed(&mut rt, "+");
    events(&mut rt);

    let left = |rt: &Runtime<App>| rt.state.gantt.viewport().x.start();
    let start = left(&rt);
    let shift = Mods {
        shift: true,
        ..Mods::default()
    };
    press_with(&mut rt, Key::Right, shift);
    assert!(left(&rt) > start);
    assert!(matches!(
        events(&mut rt)[..],
        [GanttEvent::ViewportChanged(_)]
    ));
    press_with(&mut rt, Key::Left, shift);
    press_with(&mut rt, Key::Left, shift);
    assert!(left(&rt) < start);

    events(&mut rt);
    press(&mut rt, Key::Enter);
    let all = events(&mut rt);
    assert_eq!(all.last(), Some(&GanttEvent::Activated(id("release"))));
    let [at, _, width, _] = rect(&rt, "gantt/axis");
    assert!((at..at + width).contains(&x_of(&rt, april(13))));
    typed(&mut rt, "t");
    let today = x_of(&rt, march(20)) - at;
    assert!(today > 0.0 && today < width / 2.0, "{today} of {width}");
}

#[test]
fn gnt031_the_buttons_do_what_the_keys_do() {
    let mut rt = run(app());
    assert!(
        rt.find("gantt/toolbar/item/today").is_none(),
        "no today given"
    );
    click(&mut rt, "gantt/toolbar/month");
    assert_eq!(rt.state.gantt.zoom(), Zoom::Month);
    click(&mut rt, "gantt/toolbar/day");
    let [_, top, _, _] = rect(&rt, "gantt/row/research");
    tap(&mut rt, 120.0, top + 10.0);
    events(&mut rt);
    click(&mut rt, "gantt/toolbar/item/go");
    let [at, _, width, _] = rect(&rt, "gantt/axis");
    assert!((at..at + width).contains(&x_of(&rt, march(2))));
    assert!(matches!(
        events(&mut rt)[..],
        [GanttEvent::ViewportChanged(_)]
    ));
}

// --- J3: by pointer ---

#[test]
fn gnt031_gnt032_the_pointer_selects_folds_pans_and_scrolls() {
    let mut rt = run(app());
    let [_, top, _, _] = rect(&rt, "gantt/row/mockups");
    tap(&mut rt, 120.0, top + 10.0);
    assert_eq!(current(&rt), "mockups");
    assert_eq!(events(&mut rt), [GanttEvent::CurrentChanged(id("mockups"))]);

    // A press on a bar makes it current; a drag of it moves nothing.
    let (x, y) = (x_of(&rt, march(4)), y_of(&rt, 1));
    let before = rt.state.gantt.viewport();
    rt.pointer_down(x, y);
    rt.pointer_move(x - 60.0, y);
    rt.pointer_up(x - 60.0, y);
    settle(&mut rt);
    assert_eq!(current(&rt), "research");
    assert_eq!(rt.state.gantt.viewport(), before);
    assert_eq!(
        events(&mut rt),
        [GanttEvent::CurrentChanged(id("research"))]
    );

    // A drag of empty axis pans, and reports once.
    let (x, y) = (x_of(&rt, march(25)), y_of(&rt, 1));
    rt.pointer_down(x, y);
    for step in [20.0, 40.0, 60.0] {
        rt.pointer_move(x - step, y);
        settle(&mut rt);
    }
    rt.pointer_up(x - 60.0, y);
    settle(&mut rt);
    let after = rt.state.gantt.viewport();
    assert!(after.x.start() > before.x.start());
    assert_eq!(events(&mut rt), [GanttEvent::ViewportChanged(after)]);

    click(&mut rt, "gantt/fold/build");
    assert!(rt.state.gantt.is_folded(&id("build")));
    assert_eq!(titles(&rt).len(), 6);
    assert!(events(&mut rt).contains(&GanttEvent::Folded {
        task: id("build"),
        folded: true
    }));
}

// --- J4: many tasks ---

fn many(count: usize) -> Plan {
    let tasks = (0..count)
        .map(|i| {
            let day = march(2).day_number() + (i % 600) as i64;
            let date = |d| Date::from_day_number(d).unwrap();
            Task::days(
                id(&i.to_string()),
                format!("Task {i}"),
                date(day),
                date(day + 3),
            )
        })
        .collect();
    let links = (1..count).map(|i| {
        let name = i.to_string();
        Dependency::new(id(&name), id(&(i - 1).to_string()), id(&name))
    });
    Plan::new(tasks, links.collect()).unwrap()
}

#[test]
fn gnt026_gnt027_ten_thousand_tasks_build_only_the_shown_rows() {
    let mut rt = run(app_of(many(10_000)));
    let built = rows(&rt).len();
    assert!((8..=16).contains(&built), "{built} rows");
    let elements = rt.elements().len();
    assert!(elements < 250, "{elements} elements");
    focus_rows(&mut rt);
    press(&mut rt, Key::End);
    assert_eq!(current(&rt), "9999");
    assert_eq!(titles(&rt).last().unwrap(), "Task 9999");
    assert!(rows(&rt).len() <= 16);
    // Its bar stays off the axis until asked for.
    press(&mut rt, Key::Enter);
    let [at, _, width, _] = rect(&rt, "gantt/axis");
    let day = Date::from_day_number(march(2).day_number() + 9999 % 600).unwrap();
    assert!((at..at + width).contains(&x_of(&rt, day)));

    // The wheel over the tree and the thumb scroll both sides.
    let top = |rt: &Runtime<App>| rt.state.gantt.viewport().y.start();
    let [x, y, _, height] = rect(&rt, "gantt/thumb");
    tap(&mut rt, x + 5.0, y + 1.0);
    assert_eq!(top(&rt), 0.0);
    tap(&mut rt, x + 5.0, y + height - 1.0);
    assert!(top(&rt) > 9_900.0);
    events(&mut rt);
    let before = top(&rt);
    rt.wheel_event(WheelEvent::new(0.0, 100.0).at(100.0, y + 50.0));
    settle(&mut rt);
    assert_ne!(top(&rt), before);
    assert!(matches!(
        events(&mut rt)[..],
        [GanttEvent::ViewportChanged(_)]
    ));
}

#[test]
fn gnt032_a_drag_of_the_thumb_reports_once_when_it_ends() {
    let mut rt = run(app_of(many(200)));
    let top = |rt: &Runtime<App>| rt.state.gantt.viewport().y.start();
    let [x, y, _, height] = rect(&rt, "gantt/thumb");
    events(&mut rt);
    rt.pointer_down(x + 5.0, y + 5.0);
    for part in [0.25, 0.5, 0.75] {
        rt.pointer_move(x + 5.0, y + height * part);
        settle(&mut rt);
    }
    assert!(top(&rt) > 50.0, "the rows follow the pointer");
    assert_eq!(events(&mut rt), []);
    rt.pointer_up(x + 5.0, y + height * 0.75);
    settle(&mut rt);
    let after = rt.state.gantt.viewport();
    assert_eq!(events(&mut rt), [GanttEvent::ViewportChanged(after)]);
    // Back where it began, there is nothing to report.
    rt.pointer_down(x + 5.0, y + height * 0.75);
    rt.pointer_move(x + 5.0, y + height * 0.25);
    rt.pointer_move(x + 5.0, y + height * 0.75);
    rt.pointer_up(x + 5.0, y + height * 0.75);
    settle(&mut rt);
    assert_eq!(rt.state.gantt.viewport(), after);
    assert_eq!(events(&mut rt), []);
}

#[test]
fn gnt026_going_to_a_task_unfolds_what_holds_it() {
    let mut app = app();
    assert!(app.gantt.set_folded(&id("build"), true));
    assert!(!app.gantt.set_folded(&id("build"), true));
    assert!(!app.gantt.set_folded(&id("api"), true), "no parts");
    assert!(!app.gantt.go_to(&id("nothing")));
    assert!(app.gantt.go_to(&id("docs")));
    assert!(!app.gantt.is_folded(&id("build")));
    assert_eq!(app.gantt.current(), Some(&id("docs")));
    // The folded task takes over from a hidden current one, also with a new plan.
    app.gantt.set_folded(&id("build"), true);
    assert_eq!(app.gantt.current(), Some(&id("build")));
    app.gantt.set_plan(plan());
    assert!(app.gantt.is_folded(&id("build")));
    assert_eq!(app.gantt.shown().count(), 6);
}

// --- J5: states ---

#[test]
fn gnt029_other_states_show_their_preset() {
    for data in [
        Loadable::Loading,
        Loadable::Empty,
        Loadable::Failed("no server".into()),
    ] {
        let rt = run(App { data, ..app() });
        assert!(nodes(&rt, "tree-grid").is_empty());
    }
    // A plan without tasks, and one without dates, draw and take keys.
    let empty = Plan::new(Vec::new(), Vec::new()).unwrap();
    let bare = Plan::new(vec![Task::group(id("a"), "Someday")], Vec::new()).unwrap();
    for plan in [empty, bare] {
        let mut rt = run(app_of(plan));
        focus_rows(&mut rt);
        press(&mut rt, Key::Down);
        press(&mut rt, Key::Enter);
        press(&mut rt, Key::Right);
    }
}

// --- Pictures ---

fn picture(rt: &mut Runtime<App>) -> Vec<u8> {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        SIZE,
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    // Without these nothing that scrolls is clipped.
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (SIZE.0 * SIZE.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, SIZE.0, SIZE.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    pixels
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(folder: &Path, name: &str, pixels: &[u8]) {
    std::fs::create_dir_all(folder).unwrap();
    let png = rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, pixels).unwrap();
    std::fs::write(folder.join(name), png).unwrap();
}

#[test]
fn gnt021_pictures_in_light_and_dark() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/gantt-view");
    for dark in [false, true] {
        for zoom in [Zoom::Day, Zoom::Week, Zoom::Month, Zoom::Quarter] {
            let mut app = App {
                dark,
                today: Some(march(20)),
                pending: vec![id("docs")],
                ..app()
            };
            app.gantt.set_calendar(Some(WorkCalendar::default()));
            app.gantt.set_zoom(zoom);
            let mut rt = run(app);
            focus_rows(&mut rt);
            press(&mut rt, Key::Down);
            press(&mut rt, Key::Down);
            press(&mut rt, Key::Down);
            for _ in 0..40 {
                rt.frame(1.0 / 60.0);
            }
            let look = if dark { "dark" } else { "light" };
            let name = format!("{}-{look}.png", format!("{zoom:?}").to_lowercase());
            save(&folder, &name, &picture(&mut rt));
        }
    }
}

/// Lines of all four types, rows between two places and the thumb.
#[test]
fn gnt022_picture_of_the_four_types_scrolled() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/gantt-view");
    let tasks = (0..30)
        .map(|i| {
            let start = march(2).day_number() + i64::from(i % 5) * 4;
            let date = |d| Date::from_day_number(d).unwrap();
            let name = i.to_string();
            let title = format!("A task with a rather long title, number {i}");
            Task::days(id(&name), title, date(start), date(start + 3)).progress(0.5)
        })
        .collect();
    let kinds = [
        DependencyKind::FinishToStart,
        DependencyKind::StartToStart,
        DependencyKind::FinishToFinish,
        DependencyKind::StartToFinish,
    ];
    let links = [(1, 2), (4, 5), (7, 8), (11, 10)];
    let links = links.iter().zip(kinds).map(|((from, to), kind)| {
        let name = from.to_string();
        Dependency::new(id(&name), id(&name), id(&to.to_string())).kind(kind)
    });
    let plan = Plan::new(tasks, links.collect()).unwrap();
    for dark in [false, true] {
        let mut app = App {
            dark,
            ..app_of(plan.clone())
        };
        app.gantt.set_zoom(Zoom::Day);
        let mut rt = run(app);
        let [_, y, _, _] = rect(&rt, "gantt/axis");
        rt.wheel_event(WheelEvent::new(0.0, -14.0).at(100.0, y + 50.0));
        for _ in 0..40 {
            rt.frame(1.0 / 60.0);
        }
        settle(&mut rt);
        let look = if dark { "dark" } else { "light" };
        save(&folder, &format!("scrolled-{look}.png"), &picture(&mut rt));
    }
}

/// Research was planned as it is, the interface two days earlier and shorter by one, the release
/// three days earlier; one entry is of a task that is gone.
fn planned() -> Baseline {
    let days = |name, from, to| Planned::days(id(name), from, to);
    let entries = vec![
        days("research", march(2), march(7)),
        days("api", march(15), march(25)),
        Planned::milestone(id("release"), april(10)),
        days("gone", march(2), march(3)),
    ];
    Baseline::new("First plan", entries).unwrap()
}

fn row_label(rt: &Runtime<App>, title: &str) -> String {
    let start = format!("{title}, ");
    rows(rt)
        .into_iter()
        .find(|name| name.starts_with(&start))
        .unwrap_or_default()
}

#[test]
fn gnt052_a_row_says_the_planned_dates_and_the_deviation() {
    let mut rt = run(app());
    let plain = row_label(&rt, "Interface");
    assert!(!plain.contains("deviation"), "{plain}");
    rt.state.gantt.set_baseline(Some(planned()));
    settle(&mut rt);
    let api = row_label(&rt, "Interface");
    let said = "First plan: 15 Mar 2026 to 24 Mar 2026, deviation in days: start +2, end +3";
    assert!(api.ends_with(said), "{api}");
    let release = row_label(&rt, "Release");
    assert!(release.contains("First plan: 10 Apr 2026, deviation in days: start +3, end +3"));
    assert!(row_label(&rt, "Research").contains("start 0, end 0"));
    // A task that the baseline does not date says nothing of it.
    assert!(!row_label(&rt, "Screens").contains("First plan"));
}

#[test]
fn gnt031_gnt051_the_button_shows_and_hides_the_baseline() {
    let mut rt = run(app());
    assert!(
        rt.find("gantt/toolbar/item/baseline").is_none(),
        "no baseline, no button"
    );
    let without = picture(&mut rt);
    rt.state.gantt.set_baseline(Some(planned()));
    settle(&mut rt);
    let with = picture(&mut rt);
    assert!(without != with, "the planned marks are drawn");
    assert!(rt.find("gantt/legend").is_some(), "a legend names them");
    click(&mut rt, "gantt/toolbar/item/baseline");
    assert_eq!(events(&mut rt), [GanttEvent::BaselineShown(false)]);
    assert!(!rt.state.gantt.baseline_shown());
    assert!(rt.find("gantt/legend").is_none());
    assert!(!row_label(&rt, "Interface").contains("First plan"));
    click(&mut rt, "gantt/toolbar/item/baseline");
    assert_eq!(events(&mut rt), [GanttEvent::BaselineShown(true)]);
    assert!(row_label(&rt, "Interface").contains("First plan"));
}

#[test]
fn gnt014_another_plan_leaves_the_baseline() {
    let mut rt = run(app());
    rt.state.gantt.set_baseline(Some(planned()));
    let moved = vec![task(
        "api",
        "Interface",
        march(20),
        march(30),
        "api-parent",
        0.0,
    )];
    let mut tasks = moved;
    tasks.push(Task::group(id("api-parent"), "Build"));
    rt.state
        .gantt
        .set_plan(Plan::new(tasks, Vec::new()).unwrap());
    settle(&mut rt);
    assert_eq!(rt.state.gantt.baseline(), Some(&planned()));
    assert!(row_label(&rt, "Interface").contains("start +5, end +5"));
}

#[test]
fn gnt050_pictures_with_a_baseline_in_light_and_dark() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/gantt-view");
    for (dark, look) in [(false, "light"), (true, "dark")] {
        let mut app = app();
        app.dark = dark;
        app.today = Some(march(19));
        // A summary with planned dates, too.
        let build = Planned::days(id("build"), march(15), march(30));
        let entries = [planned().planned(), &[build]].concat();
        let baseline = Baseline::new("First plan", entries).unwrap();
        app.gantt.set_baseline(Some(baseline));
        let mut rt = run(app);
        // Past the fading in of the rows.
        for _ in 0..40 {
            rt.frame(1.0 / 60.0);
        }
        save(&folder, &format!("baseline-{look}.png"), &picture(&mut rt));
    }
}

#[test]
fn rka082_week_columns_start_on_the_day_of_the_locale() {
    let days = |first: Weekday| -> Vec<String> {
        let mut rt = run(app_of(plan()));
        rt.state.first = first;
        rt.state.gantt.set_zoom(Zoom::Week);
        settle(&mut rt);
        rt.elements()
            .into_iter()
            .filter_map(|e| {
                let details = rt.element_details(&e.path)?;
                details.displayed_text().map(str::to_owned)
            })
            .filter(|t| t.parse::<u8>().is_ok())
            .collect()
    };
    let (monday, sunday) = (days(Weekday::Monday), days(Weekday::Sunday));
    assert!(monday.iter().any(|d| d == "9"), "{monday:?}");
    assert!(sunday.iter().any(|d| d == "8"), "{sunday:?}");
    assert!(!sunday.iter().any(|d| d == "9"), "{sunday:?}");
}
