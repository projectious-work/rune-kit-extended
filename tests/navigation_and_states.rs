//! Pagination, breadcrumbs, stepper and state presets (`navigation-and-states@v1`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "patterns")]

use rune_kit_extended::model::base::{Id, Loadable};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col, text};
use rune_kit_extended::rune_kit::{Kit, KitExt};
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::patterns::{
    BreadcrumbEvent, Breadcrumbs, Crumb, Pagination, StatePanel, Step, StepState, Stepper, loadable,
};
use rune_kit_extended::view::tokens::{Design, PatternTokens};
use serde_json::Value;

/// The host: what it passes to the components and what it got back.
struct App {
    kit: Kit,
    page: (usize, usize),
    crumbs: Vec<Crumb>,
    expanded: bool,
    steps: Vec<Step>,
    data: Loadable<&'static str>,
    handlers: bool,
    log: Vec<String>,
}

fn app() -> App {
    let crumbs = ["a", "b", "c", "d", "e", "f"];
    let steps = [
        ("one", StepState::Done),
        ("two", StepState::Error),
        ("three", StepState::Current),
        ("four", StepState::Upcoming),
    ];
    App {
        kit: Kit::neutral(false),
        page: (5, 10),
        crumbs: crumbs
            .map(|c| Crumb {
                id: Id::new(c),
                label: format!("Place {c}"),
            })
            .into(),
        expanded: false,
        steps: steps
            .map(|(s, state)| Step {
                id: Id::new(s),
                label: format!("Label {s}"),
                state,
            })
            .into(),
        data: Loadable::Loading,
        handlers: true,
        log: Vec::new(),
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut pages = Pagination::new("pages", app.page.0, app.page.1);
    let mut path = Breadcrumbs::new("path", &app.crumbs).expanded(app.expanded);
    let mut steps = Stepper::new("steps", &app.steps);
    let mut failed = StatePanel::failed("failed");
    if app.handlers {
        pages = pages.on_select(|a: &mut App, page, _| a.log.push(format!("page {page}")));
        path = path.on_event(|a: &mut App, event, _| {
            a.log.push(match event {
                BreadcrumbEvent::Selected(id) => format!("crumb {id}"),
                BreadcrumbEvent::Expanded => "expanded".into(),
                _ => "another event".into(),
            });
        });
        steps = steps.on_select(|a: &mut App, id, _| a.log.push(format!("step {id}")));
        failed = failed.action("Again", |a: &mut App, _| a.log.push("again".into()));
    }
    let data = loadable("data", &app.data, &app.kit, |d| text(*d).key("content"));
    col().children([
        pages.build(&app.kit),
        path.build(&app.kit),
        steps.build(&app.kit),
        failed.build(&app.kit),
        data,
    ])
}

fn run(app: App) -> Runtime<App> {
    let mut rt = Runtime::new(app, view, (900.0, 700.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

/// Draws the state again, also after the test changed it.
fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..3 {
        rt.frame(1.0 / 60.0);
    }
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn press(rt: &mut Runtime<App>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(rt);
}

fn log(rt: &mut Runtime<App>) -> Vec<String> {
    std::mem::take(&mut rt.state.log)
}

/// Every node of the accessibility tree.
fn nodes(rt: &mut Runtime<App>) -> Vec<Value> {
    fn walk(value: &Value, out: &mut Vec<Value>) {
        match value {
            Value::Object(map) => {
                if map.contains_key("role") {
                    out.push(value.clone());
                }
                map.values().for_each(|v| walk(v, out));
            }
            Value::Array(all) => all.iter().for_each(|v| walk(v, out)),
            _ => {}
        }
    }
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    let mut out = Vec::new();
    walk(&tree, &mut out);
    out
}

fn node(rt: &mut Runtime<App>, role: &str, name: &str) -> Value {
    let all = nodes(rt);
    let found = all.iter().find(|n| n["role"] == role && n["name"] == name);
    found
        .unwrap_or_else(|| panic!("{role} {name} in {all:#?}"))
        .clone()
}

fn has_state(node: &Value, state: &str) -> bool {
    node["states"]
        .as_array()
        .is_some_and(|all| all.iter().any(|s| s == state))
}

fn shown(rt: &Runtime<App>, key: &str) -> bool {
    rt.find(key).is_some()
}

#[test]
fn j1_pages_are_chosen_by_pointer_and_keyboard() {
    let mut rt = run(app());
    for page in [1, 4, 5, 6, 10] {
        assert!(shown(&rt, &format!("pages/page-{page}")), "{page}");
    }
    assert!(!shown(&rt, "pages/page-2"));
    assert_eq!(node(&mut rt, "button", "Page 5 of 10")["current"], "page");
    click(&mut rt, "pages/page-6");
    assert_eq!(log(&mut rt), ["page 6"]);
    // The focus is on 6; the next stops are 10 and the arrow.
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(log(&mut rt), ["page 6", "page 6"]);
    click(&mut rt, "pages/page-5");
    assert!(log(&mut rt).is_empty(), "the current page reports nothing");
}

#[test]
fn j1_the_ends_and_impossible_pages() {
    for (page, pages, previous, next) in [
        (1, 10, true, false),
        (10, 10, false, true),
        (0, 3, true, false),
        (9, 3, false, true),
        (1, 0, true, true),
        (7, usize::MAX, false, false),
    ] {
        let mut rt = run(App {
            page: (page, pages),
            ..app()
        });
        let arrows = ["Previous page", "Next page"];
        let disabled = arrows.map(|name| has_state(&node(&mut rt, "button", name), "disabled"));
        assert_eq!(disabled, [previous, next], "page {page} of {pages}");
        let current = page.clamp(1, pages.max(1));
        assert_eq!(shown(&rt, &format!("pages/page-{current}")), pages > 0);
    }
}

#[test]
fn j2_a_long_path_hides_its_middle() {
    let mut rt = run(app());
    let visible = |rt: &Runtime<App>| {
        ["a", "b", "c", "d", "e", "f"].map(|c| shown(rt, &format!("path/crumb/{c}")))
    };
    assert_eq!(visible(&rt), [true, false, false, false, true, true]);
    click(&mut rt, "path/more");
    click(&mut rt, "path/crumb/a");
    click(&mut rt, "path/crumb/f");
    assert_eq!(log(&mut rt), ["expanded", "crumb a"]);
    node(&mut rt, "button", "Show the whole path");
    node(&mut rt, "link", "Place a");
    let all = nodes(&mut rt);
    let last: Vec<_> = all
        .iter()
        .filter(|n| n["name"] == "Place f" || n["value"] == "Place f")
        .collect();
    assert!(last.iter().any(|n| n["current"] == "page"), "{last:?}");
    assert!(last.iter().all(|n| n["role"] != "link"), "{last:?}");
    rt.state.expanded = true;
    settle(&mut rt);
    assert_eq!(visible(&rt), [true; 6]);
    assert!(!shown(&rt, "path/more"));
}

#[test]
fn j2_separators_are_silent_and_short_paths_whole() {
    let mut short = app();
    short.crumbs.truncate(4);
    let mut rt = run(short);
    let path = node(&mut rt, "navigation", "Path");
    let children = path["children"].as_array().unwrap();
    assert_eq!(children.len(), 4, "{path:#}");
    for count in 0..3 {
        let mut few = app();
        few.crumbs.truncate(count);
        run(few);
    }
}

#[test]
fn j3_steps_tell_their_state() {
    let mut rt = run(app());
    node(&mut rt, "button", "Step 1 of 4: Label one, done");
    node(&mut rt, "button", "Step 2 of 4: Label two, has an error");
    let current = node(&mut rt, "button", "Step 3 of 4: Label three, current");
    assert_eq!(current["current"], "step");
    node(&mut rt, "button", "Step 4 of 4: Label four, not started");
    assert_eq!(
        nodes(&mut rt)
            .iter()
            .filter(|n| n["role"] == "list-item")
            .count(),
        4
    );
    for step in ["one", "three", "four"] {
        click(&mut rt, &format!("steps/step/{step}"));
    }
    assert_eq!(log(&mut rt), ["step one", "step four"]);
}

#[test]
fn nav032_without_handlers_controls_are_shown_disabled() {
    let mut rt = run(App {
        handlers: false,
        ..app()
    });
    for name in [
        "Step 1 of 4: Label one, done",
        "Page 6 of 10",
        "Next page",
        "Show the whole path",
    ] {
        assert!(
            has_state(&node(&mut rt, "button", name), "disabled"),
            "{name}"
        );
    }
}

#[test]
fn j4_each_state_of_the_data_has_its_preset() {
    let mut rt = run(app());
    assert!(has_state(&node(&mut rt, "status", "Loading"), "busy"));
    rt.state.data = Loadable::Empty;
    settle(&mut rt);
    assert!(!has_state(
        &node(&mut rt, "status", "Nothing here yet"),
        "busy"
    ));
    rt.state.data = Loadable::Failed("no {page} answer".into());
    settle(&mut rt);
    let tree = format!("{:?}", nodes(&mut rt));
    assert!(tree.contains("no {page} answer"), "{tree}");
    rt.state.data = Loadable::Ready("the content");
    settle(&mut rt);
    assert!(shown(&rt, "content") && !shown(&rt, "data"));
    node(&mut rt, "alert", "This could not be loaded");
    click(&mut rt, "failed/action");
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(log(&mut rt), ["again", "again"]);
}

#[test]
fn nav043_loading_holds_still_with_reduced_motion() {
    for reduced in [true, false] {
        let mut rt = run(app());
        rt.set_system_reduced_motion(reduced);
        settle(&mut rt);
        let before = format!("{:?}", rt.instances);
        for _ in 0..30 {
            rt.frame(1.0 / 60.0);
        }
        // Without the setting it moves, so the comparison can fail.
        assert_eq!(before == format!("{:?}", rt.instances), reduced);
    }
}

#[test]
fn j5_every_text_can_be_replaced() {
    let x = |name: &str| format!("ü-{name}");
    let german = Messages {
        pagination: x("pagination"),
        previous_page: x("previous"),
        next_page: x("next"),
        page: "Seite {page} von {pages} {unknown}".into(),
        breadcrumbs: x("path"),
        more_crumbs: x("more"),
        steps: x("steps"),
        step: "Schritt {step} von {steps}: {label}, {state}".into(),
        step_done: x("done"),
        step_current: x("current"),
        step_upcoming: x("upcoming"),
        step_error: x("error"),
        loading: x("loading"),
        empty: x("empty"),
        no_results: x("none"),
        failed: x("failed"),
        ..Messages::default()
    };
    let mut host = app();
    host.steps = vec![Step {
        id: Id::new("s"),
        label: "{step} {".into(),
        state: StepState::Done,
    }];
    host.kit = host.kit.with_ext(german);
    let mut rt = run(host);
    node(&mut rt, "button", "Schritt 1 von 1: {step} {, ü-done");
    node(&mut rt, "button", "Seite 5 von 10 {unknown}");
    let tree = format!("{:?}", nodes(&mut rt));
    let kit = Kit::neutral(false);
    let english = Messages::derive(&kit);
    for text in [
        english.pagination,
        english.previous_page,
        english.next_page,
        english.breadcrumbs,
        english.more_crumbs,
        english.steps,
        english.step_done,
        english.loading,
        english.failed,
    ] {
        assert!(!tree.contains(&format!("\"{text}\"")), "{text} remains");
    }
}

#[test]
fn nav052_the_error_sign_uses_the_token() {
    let mut themed = app();
    let step_error = themed.kit.c.info.icon;
    let tokens = PatternTokens {
        step_error,
        ..PatternTokens::derive(&themed.kit)
    };
    themed.kit = themed.kit.with_ext(tokens);
    let pictures = [app(), themed].map(|a| format!("{:?}", run(a).instances));
    assert_ne!(pictures[0], pictures[1]);
}

#[test]
fn rka092_the_separators_take_their_size_from_the_design_layer() {
    let last = |icon: f32| {
        let mut app = app();
        let mut layer = Design::derive(&app.kit);
        layer.icon.small = icon;
        app.kit = app.kit.clone().with_ext(layer);
        run(app).presented("path/crumb/f").unwrap().0[0]
    };
    // Three separators stand before the last place of a path that hides its middle.
    let moved = last(36.0) - last(12.0);
    assert!((moved - 72.0).abs() < 0.5, "{moved}");
}

#[test]
fn a_crumb_may_have_any_identity() {
    let mut app = app();
    app.crumbs[0].id = Id::new("more");
    // Rune refuses two siblings with one key.
    let mut rt = Runtime::new(app, view, (900.0, 700.0), Env::new(false, 1.0)).strict_keys(true);
    settle(&mut rt);
}
