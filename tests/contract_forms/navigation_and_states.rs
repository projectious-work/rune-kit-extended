//! `navigation-and-states@v1` (`NAV-001` to `NAV-052`) and its journeys J1 to J5.

use rune_kit_extended::model::base::Loadable;
use rune_kit_extended::rune::{Cx, El, Key, Runtime, text};
use rune_kit_extended::rune_kit::{Kit, KitExt};
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::patterns::{
    BreadcrumbEvent, Breadcrumbs, Crumb, Pagination, StatePanel, Step, StepState, Stepper, loadable,
};
use rune_kit_extended::view::stories::stories;
use rune_kit_extended::view::tokens::PatternTokens;

use crate::common::{
    Picture, drawn, has_state, id, is_there, keyed, light, masked, only_replaced, page, says,
    space, tab_into, window, words,
};
use crate::support::{click, names, nodes, press};

type Build = fn(&App) -> El;

struct App {
    build: Build,
    kit: Kit,
    page: (usize, usize),
    crumbs: Vec<Crumb>,
    expanded: bool,
    steps: Vec<Step>,
    data: Loadable<String>,
    handler: bool,
    got: Vec<String>,
}

fn app(build: fn(&App) -> El) -> App {
    App {
        build,
        kit: light(),
        page: (1, 1),
        crumbs: Vec::new(),
        expanded: false,
        steps: Vec::new(),
        data: Loadable::Loading,
        handler: true,
        got: Vec::new(),
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    page((app.build)(app), Vec::new())
}

const SIZE: (f32, f32) = (900.0, 400.0);

fn show(app: App) -> Runtime<App> {
    window(app, view, SIZE)
}

fn pages(app: &App) -> El {
    let mut pages = Pagination::new("p", app.page.0, app.page.1);
    if app.handler {
        pages = pages.on_select(|app: &mut App, page, _| app.got.push(page.to_string()));
    }
    pages.build(&app.kit)
}

fn paged(at: usize, of: usize) -> Runtime<App> {
    let mut app = app(pages);
    app.page = (at, of);
    show(app)
}

/// The numbers of the pages in their order, with `...` for an ellipsis.
fn numbers(rt: &mut Runtime<App>) -> Vec<String> {
    let mut all: Vec<_> = rt
        .elements()
        .into_iter()
        .filter_map(|e| e.text.map(|t| (e.rect[0], t)))
        .filter(|(_, t)| t.parse::<usize>().is_ok() || t.contains('…') || t.contains("..."))
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all.into_iter()
        .map(|(_, t)| if t.contains('.') { "…".to_owned() } else { t })
        .collect()
}

/// `NAV-010`, J1.1: first, last, the page and its neighbours; a gap of one page is shown. That the
/// current page is marked by more than color is for a human look.
#[test]
fn nav010_j1_the_numbers_of_the_pages() {
    let cases: [(usize, usize, &[&str]); 8] = [
        (5, 10, &["1", "…", "4", "5", "6", "…", "10"]),
        (3, 5, &["1", "2", "3", "4", "5"]),
        (1, 10, &["1", "2", "…", "10"]),
        (10, 10, &["1", "…", "9", "10"]),
        // Between 1 and 3 only page 2 is missing, so it is shown.
        (4, 10, &["1", "2", "3", "4", "5", "…", "10"]),
        (7, 10, &["1", "…", "6", "7", "8", "9", "10"]),
        (1, 1, &["1"]),
        (1, 2, &["1", "2"]),
    ];
    for (at, of, wanted) in cases {
        let mut rt = paged(at, of);
        assert_eq!(numbers(&mut rt), wanted, "{at} of {of}");
        let node = keyed(&mut rt, &format!("p/page-{at}"));
        assert_eq!(node["current"], "page", "{node}");
        assert_eq!(node["role"], "button");
        assert_eq!(node["name"], format!("Page {at} of {of}"));
        let current = nodes(&mut rt)
            .iter()
            .filter(|n| n["current"] == "page")
            .count();
        assert_eq!(current, 1);
        assert_eq!(names(&mut rt, "navigation"), ["Pages"]);
    }
}

/// `NAV-011`, `NAV-051`, J1.2: another page is told once, the current one not.
#[test]
fn nav011_j1_pages_are_told_once() {
    let mut rt = paged(5, 10);
    click(&mut rt, "p/page-6");
    assert_eq!(rt.state.got, ["6"]);
    tab_into(&mut rt, "p/next");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.got, ["6", "6"], "the host kept page 5");
    click(&mut rt, "p/page-5");
    assert_eq!(rt.state.got.len(), 2);
    tab_into(&mut rt, "p/previous");
    space(&mut rt);
    click(&mut rt, "p/page-1");
    assert_eq!(rt.state.got[2..], ["4", "1"]);
}

/// `NAV-012`, `NAV-013`, J1.3 and J1.4: the ends, wrong pages, no page and very many.
#[test]
fn nav013_j1_the_ends() {
    let ends = |at: usize, of: usize| {
        let mut rt = paged(at, of);
        for (key, name) in [("p/previous", "Previous page"), ("p/next", "Next page")] {
            let node = keyed(&mut rt, key);
            assert_eq!(
                (&node["role"], &node["name"]),
                (&"button".into(), &name.into())
            );
        }
        let off = |rt: &mut Runtime<App>, key: &str| has_state(&keyed(rt, key), "disabled");
        let all = nodes(&mut rt);
        let current = all.iter().find(|n| n["current"] == "page");
        (
            off(&mut rt, "p/previous"),
            off(&mut rt, "p/next"),
            current.map(|n| words(&n["name"])),
        )
    };
    let page = |text: &str| Some(text.to_owned());
    assert_eq!(ends(1, 10), (true, false, page("Page 1 of 10")));
    assert_eq!(ends(2, 10), (false, false, page("Page 2 of 10")));
    assert_eq!(ends(10, 10), (false, true, page("Page 10 of 10")));
    assert_eq!(ends(0, 3), (true, false, page("Page 1 of 3")));
    assert_eq!(ends(9, 3), (false, true, page("Page 3 of 3")));
    assert_eq!(ends(1, 0), (true, true, None));
    assert!(numbers(&mut paged(1, 0)).is_empty());
    let mut rt = paged(usize::MAX, usize::MAX);
    let (last, before) = (usize::MAX.to_string(), (usize::MAX - 1).to_string());
    assert_eq!(numbers(&mut rt), ["1", "…", &before, &last]);
    let mut rt = paged(1, 3);
    click(&mut rt, "p/previous");
    assert!(rt.state.got.is_empty(), "disabled");
}

fn path(app: &App) -> El {
    Breadcrumbs::new("b", &app.crumbs)
        .expanded(app.expanded)
        .on_event(|app: &mut App, event, _| {
            app.got.push(match event {
                BreadcrumbEvent::Selected(id) => id.as_str().to_owned(),
                _ => "expanded".to_owned(),
            });
        })
        .build(&app.kit)
}

fn crumbs(count: usize, expanded: bool) -> Runtime<App> {
    let all = ["Home", "Work", "Plans", "Year", "May", "Week"];
    let mut app = app(path);
    app.crumbs = all[..count]
        .iter()
        .map(|label| Crumb::new(id(&label.to_lowercase()), *label))
        .collect();
    app.expanded = expanded;
    show(app)
}

/// `NAV-020`, `NAV-021`, J2.1: six crumbs are folded to the first, a button and the last two.
#[test]
fn nav021_j2_the_middle_is_folded() {
    let mut rt = crumbs(6, false);
    assert_eq!(names(&mut rt, "navigation"), ["Path"]);
    assert_eq!(names(&mut rt, "link"), ["Home", "May"]);
    assert!(says(&mut rt, "Week") && !says(&mut rt, "Plans"));
    assert_eq!(names(&mut rt, "button"), ["Show the whole path"]);
    click(&mut rt, "b/more");
    assert_eq!(rt.state.got, ["expanded"]);
    let mut rt = crumbs(6, true);
    assert_eq!(
        names(&mut rt, "link"),
        ["Home", "Work", "Plans", "Year", "May"]
    );
    assert!(!is_there(&rt, "b/more"));
    let mut rt = crumbs(4, false);
    assert_eq!(
        names(&mut rt, "link"),
        ["Home", "Work", "Plans"],
        "4 are not folded"
    );
    let mut rt = crumbs(5, false);
    assert_eq!(names(&mut rt, "link"), ["Home", "Year"]);
    let lefts: Vec<_> = ["Home", "Year", "May"]
        .iter()
        .map(|t| crate::common::text_rect(&mut rt, t)[0])
        .collect();
    assert!(lefts[0] < lefts[1] && lefts[1] < lefts[2], "{lefts:?}");
}

/// `NAV-020`, `NAV-021`, `NAV-051`, J2.2: a crumb tells its identity; the last is no link.
#[test]
fn nav020_j2_the_last_is_the_current_place() {
    let mut rt = crumbs(6, false);
    click(&mut rt, "b/crumb/home");
    tab_into(&mut rt, "b/crumb/may");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.got, ["home", "may"]);
    let all = nodes(&mut rt);
    let current: Vec<_> = all.iter().filter(|n| n["current"] == "page").collect();
    assert_eq!(current.len(), 1, "{all:#?}");
    assert_ne!(current[0]["role"], "link");
    let name = words(&current[0]["name"]) + &words(&current[0]["value"]);
    assert!(name.contains("Week"), "{}", current[0]);
}

/// `NAV-022`, J2.3: the accessibility tree has the labels and nothing else.
#[test]
fn nav022_j2_separators_are_hidden() {
    let mut rt = crumbs(4, false);
    let known = ["Home", "Work", "Plans", "Year", "Path"];
    let extra: Vec<_> = nodes(&mut rt)
        .into_iter()
        .filter(|n| {
            let name = words(&n["name"]) + &words(&n["value"]);
            !name.trim().is_empty() && !known.contains(&name.as_str()) || n["role"] == "image"
        })
        .collect();
    assert!(extra.is_empty(), "{extra:#?}");
}

/// The keys: `%` and `/` in an identity are written `%25` and `%2F`.
#[test]
fn nav021_identities_are_escaped_in_keys() {
    let mut app = app(path);
    app.crumbs = vec![Crumb::new(id("a/b%"), "Odd"), Crumb::new(id("z"), "End")];
    let mut rt = show(app);
    click(&mut rt, "b/crumb/a%2Fb%25");
    assert_eq!(rt.state.got, ["a/b%"]);
}

fn stepper(app: &App) -> El {
    let mut steps = Stepper::new("s", &app.steps);
    if app.handler {
        steps = steps.on_select(|app: &mut App, id, _| app.got.push(id.as_str().to_owned()));
    }
    steps.build(&app.kit)
}

fn four() -> App {
    let mut app = app(stepper);
    app.steps = [
        ("cart", "Cart", StepState::Done),
        ("bill", "Billing", StepState::Error),
        ("ship", "Shipping", StepState::Current),
        ("pay", "Payment", StepState::Upcoming),
    ]
    .map(|(name, label, state)| Step::new(id(name), label, state))
    .to_vec();
    app
}

/// `NAV-030`, J3.1: label, place and state are in the name; numbers stand where the signs ask.
#[test]
fn nav030_j3_steps_are_named() {
    let mut rt = show(four());
    let wanted = [
        ("cart", "Step 1 of 4: Cart, done"),
        ("bill", "Step 2 of 4: Billing, has an error"),
        ("ship", "Step 3 of 4: Shipping, current"),
        ("pay", "Step 4 of 4: Payment, not started"),
    ];
    for (key, name) in wanted {
        let node = keyed(&mut rt, &format!("s/step/{key}"));
        assert_eq!(
            (&node["role"], &node["name"]),
            (&"button".into(), &name.into())
        );
        assert_eq!(node["current"] == "step", key == "ship", "{node}");
    }
    assert_eq!(names(&mut rt, "list"), ["Steps"]);
    assert_eq!(crate::common::count_of(&mut rt, "list-item"), 4);
    let all = drawn(&mut rt);
    for label in ["Cart", "Billing", "Shipping", "Payment"] {
        assert!(all.iter().any(|t| t == label), "{label}");
    }
    // The current and the upcoming one show their number, the others a sign.
    let digits: Vec<_> = all.iter().filter(|t| t.parse::<u8>().is_ok()).collect();
    assert_eq!(digits, ["3", "4"]);
}

/// `NAV-031`, `NAV-032`, `NAV-051`, J3.2 and J3.3: another step is told once, the current never.
#[test]
fn nav031_j3_steps_are_told_once() {
    let mut rt = show(four());
    click(&mut rt, "s/step/cart");
    click(&mut rt, "s/step/ship");
    tab_into(&mut rt, "s/step/pay");
    space(&mut rt);
    assert_eq!(rt.state.got, ["cart", "pay"]);
    let mut app = four();
    app.handler = false;
    let mut rt = show(app);
    for key in ["cart", "bill", "ship", "pay"] {
        let node = keyed(&mut rt, &format!("s/step/{key}"));
        assert!(has_state(&node, "disabled"), "{node}");
    }
    assert!(drawn(&mut rt).iter().any(|t| t == "Payment"), "not hidden");
}

fn loaded(app: &App) -> El {
    loadable("l", &app.data, &app.kit, |t: &String| text(t.clone()))
}

/// `NAV-001`, `NAV-040`, `NAV-042`, J4.1: the content, or the preset of the state.
#[test]
fn nav042_j4_each_state_has_its_preset() {
    let drawn_as = |data: Loadable<String>| {
        let mut app = app(loaded);
        app.data = data;
        show(app)
    };
    let mut rt = drawn_as(Loadable::Loading);
    let node = crate::support::node(&mut rt, "status", "Loading");
    assert!(has_state(&node, "busy"), "{node}");
    let mut rt = drawn_as(Loadable::Ready("The content".to_owned()));
    assert!(says(&mut rt, "The content") && !says(&mut rt, "Loading"));
    assert!(names(&mut rt, "status").is_empty());
    let mut rt = drawn_as(Loadable::Empty);
    let node = crate::support::node(&mut rt, "status", "Nothing here yet");
    assert!(!has_state(&node, "busy"), "{node}");
    let mut rt = drawn_as(Loadable::Failed("The host is down".to_owned()));
    crate::support::node(&mut rt, "alert", "This could not be loaded");
    assert!(says(&mut rt, "The host is down"));
    // The catalog: these can be copied and compared.
    assert_eq!(Loadable::Ready(1).clone(), Loadable::Ready(1));
    assert_ne!(Loadable::Ready(1), Loadable::Empty);
}

fn failed(app: &App) -> El {
    StatePanel::failed("x")
        .title("No orders")
        .detail("The server sleeps")
        .action("Try again", |app: &mut App, _| {
            app.got.push("again".to_owned())
        })
        .build(&app.kit)
}

/// `NAV-040`, `NAV-041`, `NAV-051`, J4.2: one button, which calls once.
#[test]
fn nav041_j4_an_action_calls_once() {
    let mut rt = show(app(failed));
    assert_eq!(names(&mut rt, "button"), ["Try again"]);
    crate::support::node(&mut rt, "alert", "No orders");
    assert!(says(&mut rt, "The server sleeps"));
    tab_into(&mut rt, "x/action");
    space(&mut rt);
    assert_eq!(rt.state.got, ["again"]);
    click(&mut rt, "x/action");
    assert_eq!(rt.state.got.len(), 2);
    let mut rt = show(app(|app| StatePanel::no_results("x").build(&app.kit)));
    crate::support::node(&mut rt, "status", "No results");
    assert!(names(&mut rt, "button").is_empty());
}

/// `NAV-043`, J4.3: with reduced motion two pictures half a second apart are equal.
#[test]
fn nav043_j4_reduced_motion() {
    let mut rt = show(app(loaded));
    rt.set_system_reduced_motion(true);
    crate::support::settle(&mut rt);
    let first = Picture::of(&mut rt, SIZE);
    for _ in 0..30 {
        rt.frame(1.0 / 60.0);
    }
    let second = Picture::of(&mut rt, SIZE);
    assert_eq!(first.differs(&second, [0.0, 0.0, SIZE.0, SIZE.1]), 0);
}

/// `NAV-002`, J5.1: the defaults of the catalog, and no English text with other messages.
#[test]
fn nav002_j5_texts_come_from_the_messages() {
    let mut texts = Messages::default();
    let before = crate::common::replaced!(
        texts,
        pagination,
        previous_page,
        next_page,
        page,
        breadcrumbs,
        more_crumbs,
        steps,
        step,
        step_done,
        step_current,
        step_upcoming,
        step_error,
        loading,
        empty,
        no_results,
        failed
    );
    let wanted = [
        "Pages",
        "Previous page",
        "Next page",
        "Page {page} of {pages}",
        "Path",
        "Show the whole path",
        "Steps",
        "Step {step} of {steps}: {label}, {state}",
        "done",
        "current",
        "not started",
        "has an error",
        "Loading",
        "Nothing here yet",
        "No results",
        "This could not be loaded",
    ];
    assert_eq!(before, wanted);
    let mut all = four();
    all.page = (5, 10);
    all.crumbs = (0..6)
        .map(|at| Crumb::new(id(&format!("c{at}")), format!("№{at}")))
        .collect();
    let builds: [fn(&App) -> El; 7] = [
        pages,
        path,
        stepper,
        loaded,
        |app| StatePanel::empty("x").build(&app.kit),
        |app| StatePanel::no_results("x").build(&app.kit),
        |app| StatePanel::failed("x").build(&app.kit),
    ];
    for build in builds {
        let mut app = app(build);
        app.kit = light().with_ext(texts.clone());
        app.page = all.page;
        app.crumbs.clone_from(&all.crumbs);
        app.steps.clone_from(&all.steps);
        only_replaced(&mut show(app), &before);
    }
    assert_ne!(masked("Pages"), "Pages");
}

/// `NAV-003`, J5.2: a label with braces stays as it is, and an unknown place, too.
#[test]
fn nav003_j5_braces_stay() {
    let mut app = app(stepper);
    app.steps = vec![Step::new(id("a"), "{step}", StepState::Done)];
    let mut rt = show(app);
    assert_eq!(
        keyed(&mut rt, "s/step/a")["name"],
        "Step 1 of 1: {step}, done"
    );
    let texts = Messages {
        page: "{pages} {nothing} {page}".to_owned(),
        ..Messages::default()
    };
    let mut app = self::app(pages);
    app.page = (2, 3);
    app.kit = light().with_ext(texts);
    let mut rt = show(app);
    assert_eq!(keyed(&mut rt, "p/page-2")["name"], "3 {nothing} 2");
}

const STORIES: [&str; 7] = [
    "patterns.pagination.middle",
    "patterns.breadcrumbs.collapsed",
    "patterns.stepper.error",
    "patterns.state-panel.loading",
    "patterns.state-panel.empty",
    "patterns.state-panel.no-results",
    "patterns.state-panel.failed",
];

struct Shown(fn(&Kit) -> El, Kit);

fn story(app: &Shown, _: &mut Cx<Shown>) -> El {
    page((app.0)(&app.1), Vec::new())
}

/// `NAV-050`, J5.3: the seven stories with three kits, each with its expected nodes, twice the
/// same.
#[test]
fn nav050_j5_the_stories() {
    let all = stories();
    let strange = || {
        let mut tokens = PatternTokens::derive(&light());
        std::mem::swap(&mut tokens.step_error, &mut tokens.step_done);
        light().with_ext(tokens)
    };
    for id in STORIES {
        let found = all.iter().find(|s| s.id == id);
        let found = found.unwrap_or_else(|| panic!("no story {id}"));
        for kit in [Kit::neutral(false), Kit::neutral(true), strange()] {
            let mut rt = window(Shown(found.build, kit.clone()), story, SIZE);
            let tree = nodes(&mut rt);
            for (role, name) in found.expected {
                let there = tree
                    .iter()
                    .any(|n| n["role"] == *role && n["name"] == *name);
                assert!(there, "{id}: no {role} {name}");
            }
            assert!(!found.expected.is_empty(), "{id}");
            let picture = Picture::of(&mut rt, SIZE);
            let mut rt = window(Shown(found.build, kit), story, SIZE);
            let again = Picture::of(&mut rt, SIZE);
            assert_eq!(
                picture.differs(&again, [0.0, 0.0, SIZE.0, SIZE.1]),
                0,
                "{id}"
            );
        }
    }
}

/// `NAV-052`, J5.3: another `step_error` changes the sign of the error.
#[test]
fn nav052_j5_colors_come_from_the_tokens() {
    let mut tokens = PatternTokens::derive(&light());
    tokens.step_error = tokens.step_upcoming;
    let other = light().with_ext(tokens);
    let picture = |kit: Kit| {
        let mut app = four();
        app.kit = kit;
        let mut rt = show(app);
        let places = ["bill", "cart"].map(|k| crate::support::rect(&rt, &format!("s/step/{k}")));
        (Picture::of(&mut rt, SIZE), places)
    };
    let ((first, [error, done]), (second, _)) = (picture(light()), picture(other));
    assert!(first.differs(&second, error) > 0);
    assert_eq!(
        first.differs(&second, done),
        0,
        "the others stay as they were"
    );
}

/// `NAV-001`: the shared type holds whatever the host loads, and can be copied and compared.
#[test]
fn nav001_loadable_is_a_plain_value() {
    let all = [
        Loadable::Loading,
        Loadable::Ready(vec![1, 2]),
        Loadable::Empty,
        Loadable::Failed("down".to_owned()),
    ];
    for (at, one) in all.iter().enumerate() {
        for (other, two) in all.clone().iter().enumerate() {
            assert_eq!(one == two, at == other, "{one:?} {two:?}");
        }
    }
    assert_ne!(Loadable::Ready(vec![1]), all[1]);
}

/// `NAV-012`: the disabled ends take neither a press nor a key.
#[test]
fn nav012_disabled_ends_take_nothing() {
    for (at, key) in [(1, "p/previous"), (3, "p/next")] {
        let mut rt = paged(at, 3);
        click(&mut rt, key);
        assert!(rt.state.got.is_empty(), "{key}");
        for _ in 0..8 {
            press(&mut rt, Key::Tab);
            if crate::common::focus_in(&rt, key) {
                press(&mut rt, Key::Enter);
                assert!(rt.state.got.is_empty(), "{key}");
            }
        }
    }
}

/// `NAV-032`: without a handler no step can be activated, by press or by key.
#[test]
fn nav032_steps_without_a_handler_take_nothing() {
    let mut app = four();
    app.handler = false;
    let mut rt = show(app);
    for key in ["cart", "bill", "pay"] {
        let node = keyed(&mut rt, &format!("s/step/{key}"));
        assert!(has_state(&node, "disabled"), "{node}");
        crate::common::click_node(&mut rt, &node);
    }
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Enter);
    assert!(rt.state.got.is_empty());
    let all = drawn(&mut rt);
    assert!(all.iter().any(|t| t == "Cart") && all.iter().any(|t| t == "Billing"));
}

/// `NAV-040`: each preset with its role, its default title and busy only while it loads.
#[test]
fn nav040_the_presets() {
    type Preset = (Build, &'static str, &'static str);
    let all: [Preset; 4] = [
        (
            |a| StatePanel::loading("x").build(&a.kit),
            "status",
            "Loading",
        ),
        (
            |a| StatePanel::empty("x").build(&a.kit),
            "status",
            "Nothing here yet",
        ),
        (
            |a| StatePanel::no_results("x").build(&a.kit),
            "status",
            "No results",
        ),
        (
            |a| StatePanel::failed("x").build(&a.kit),
            "alert",
            "This could not be loaded",
        ),
    ];
    for (build, role, title) in all {
        let mut rt = show(app(build));
        let node = crate::support::node(&mut rt, role, title);
        assert_eq!(has_state(&node, "busy"), title == "Loading", "{node}");
        assert!(drawn(&mut rt).iter().any(|t| t == title), "{title}");
    }
}

/// `NAV-051`: every button and link of the four components is a stop of Tab.
#[test]
fn nav051_every_action_is_reached_by_tab() {
    type Keys = (Build, &'static [&'static str]);
    let builds: [Keys; 4] = [
        (
            pages,
            &["p/previous", "p/page-1", "p/page-4", "p/page-10", "p/next"],
        ),
        (path, &["b/crumb/c0", "b/more", "b/crumb/c4"]),
        (stepper, &["s/step/cart", "s/step/bill", "s/step/pay"]),
        (failed, &["x/action"]),
    ];
    for (build, keys) in builds {
        let mut app = four();
        app.build = build;
        app.page = (5, 10);
        app.crumbs = (0..6)
            .map(|at| Crumb::new(id(&format!("c{at}")), format!("C{at}")))
            .collect();
        let mut rt = show(app);
        for (at, key) in keys.iter().enumerate() {
            tab_into(&mut rt, key);
            if at % 2 == 0 {
                press(&mut rt, Key::Enter);
            } else {
                space(&mut rt);
            }
            assert_eq!(rt.state.got.len(), at + 1, "{key}");
        }
    }
}
