//! Resource catalog and status cards (`resource-catalog@v1`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "operations")]

use std::time::{Duration, Instant};

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::messages::OperationsMessages;
use rune_kit_extended::view::operations::{
    Resource, ResourceCatalog, ResourceEvent, ResourceState, ResourceStatus, StatusCard, Usage,
    UsageLevel,
};

#[path = "support/window.rs"]
mod window;
use window::{
    click, focused, has, names, node, nodes, press, rect, save, settle, tab_to, type_text,
};

struct App {
    kit: Kit,
    catalog: ResourceState,
    events: Vec<ResourceEvent>,
    size: (f32, f32),
    compact: bool,
    pressed: usize,
}

fn resources() -> Vec<Resource> {
    vec![
        Resource::new("web", "shop-web", "Service", ResourceStatus::Healthy)
            .place("Frankfurt")
            .usage(Usage::new("CPU", 0.34, "34 %"))
            .usage(Usage::new("Memory", 0.61, "2.4 of 4 GB")),
        Resource::new("api", "shop-api", "Service", ResourceStatus::Changing)
            .place("Frankfurt")
            .note("Version 4.2 starts")
            .usage(Usage::new("CPU", 0.78, "78 %"))
            .usage(Usage::new("Memory", 0.55, "2.2 of 4 GB")),
        Resource::new("orders", "orders", "Database", ResourceStatus::Degraded)
            .place("Frankfurt")
            .note("The copy is 40 s behind")
            .usage(Usage::new("Storage", 0.93, "465 of 500 GB"))
            .usage(Usage::new("Connections", 0.42, "84 of 200")),
        Resource::new("mail", "mail", "Service", ResourceStatus::Failed)
            .place("Dublin")
            .note("No answer since 09:14")
            .usage(Usage::unknown("CPU")),
        Resource::new("archive", "archive", "Storage", ResourceStatus::Healthy)
            .place("Dublin")
            .usage(Usage::new("Storage", 0.18, "1.8 of 10 TB")),
        Resource::new("test", "shop-test", "Service", ResourceStatus::Stopped).place("Dublin"),
    ]
}

fn app() -> App {
    let mut catalog = ResourceState::new("r");
    catalog.set_resources(resources()).unwrap();
    App {
        kit: Kit::neutral(false),
        catalog,
        events: Vec::new(),
        size: (960.0, 640.0),
        compact: false,
        pressed: 0,
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let catalog = ResourceCatalog::new(|a: &App| &a.catalog, |a: &mut App| &mut a.catalog)
        .on_event(|a, event, _| a.events.push(event))
        .compact(app.compact);
    col()
        .size(app.size.0, app.size.1)
        .padding(16.0)
        .fill(app.kit.c.bg_base)
        .child(catalog.build(app, &app.kit))
}

fn run(app: App) -> Runtime<App> {
    let (size, dark) = (app.size, app.kit.dark);
    let mut rt = Runtime::new(app, view, size, Env::new(dark, 2.0));
    settle(&mut rt);
    rt
}

#[test]
fn rca010_a_card_says_state_and_use_and_what_needs_help_comes_first() {
    let mut rt = run(app());
    let cards = names(&mut rt, "list-box-option");
    assert_eq!(
        cards[..2],
        [
            "mail, Service, Dublin, Failed, No answer since 09:14, CPU: Not known",
            "orders, Database, Frankfurt, Degraded, The copy is 40 s behind, \
             Storage: 465 of 500 GB, critical, Connections: 84 of 200",
        ]
    );
    assert_eq!(cards.len(), 6);
    node(&mut rt, "status", "6 of 6 resources");
}

#[test]
fn rca012_a_state_a_kind_and_the_search_narrow_the_catalog() {
    let mut rt = run(app());
    let healthy = "Healthy: 2";
    node(&mut rt, "button", healthy);
    let place = ResourceStatus::ALL
        .iter()
        .position(|s| *s == ResourceStatus::Healthy)
        .unwrap();
    let card = format!("r/status/{place}");
    click(&mut rt, &card);
    assert!(has(&mut rt, "2 of 6 resources"));
    let said = node(&mut rt, "button", healthy).to_string();
    assert!(
        said.contains("checked") || said.contains("pressed"),
        "{said}"
    );
    click(&mut rt, &card);
    // The kinds: all, then in the order of the resources.
    click(&mut rt, "r/kind/2");
    assert!(has(&mut rt, "1 of 6 resources"));
    click(&mut rt, "r/kind/0");
    click(&mut rt, "r/query");
    type_text(&mut rt, "dublin");
    assert!(has(&mut rt, "3 of 6 resources"));
    type_text(&mut rt, "x");
    assert!(has(&mut rt, "No resource matches"));
    let all = nodes(&mut rt);
    assert!(all.iter().any(|n| n["name"] == "Show all resources"));
    assert!(rt.state.events.contains(&ResourceEvent::Filtered));
}

#[test]
fn rca021_a_press_chooses_and_a_second_one_opens() {
    let mut rt = run(app());
    let id = Id::new("web");
    let card = format!("r/resource/{}", id.as_str());
    click(&mut rt, &card);
    assert_eq!(focused(&rt), "r/list", "the keys go on from there");
    click(&mut rt, &card);
    assert_eq!(
        rt.state.events,
        [
            ResourceEvent::Chosen(Some(id.clone())),
            ResourceEvent::Opened(id)
        ]
    );
}

#[test]
fn rca020_the_cards_are_reached_by_keys() {
    let mut rt = run(app());
    tab_to(&mut rt, "r/list");
    press(&mut rt, Key::Down);
    assert_eq!(rt.state.catalog.chosen(), Some(&Id::new("mail")));
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.catalog.chosen(), Some(&Id::new("orders")));
    // The key goes to the card that the user sees below.
    let below = |rt: &Runtime<App>, id: &Id| rect(rt, &format!("r/resource/{}", id.as_str()));
    let first = below(&rt, &Id::new("orders"));
    press(&mut rt, Key::Down);
    let chosen = rt.state.catalog.chosen().unwrap().clone();
    let next = below(&rt, &chosen);
    assert!(
        (next[0] - first[0]).abs() < 1.0 && next[1] > first[1],
        "{first:?} {next:?}"
    );
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.events.last(), Some(&ResourceEvent::Opened(chosen)));
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.catalog.chosen(), None);
    assert_eq!(focused(&rt), "r/list");
}

#[test]
fn rca003_a_use_is_measured_by_its_own_limits_and_never_breaks_the_bar() {
    let level = |share| Usage::new("CPU", share, "x").level();
    assert_eq!(level(0.2), Some(UsageLevel::Usual));
    assert_eq!(level(0.75), Some(UsageLevel::High));
    assert_eq!(level(7.0), Some(UsageLevel::Critical));
    assert_eq!((level(f64::NAN), level(f64::INFINITY)), (None, None));
    let strict = Usage::new("CPU", 0.2, "x").limits(0.1, 0.5);
    assert_eq!(strict.level(), Some(UsageLevel::High));
    let mut app = app();
    let odd = [f64::NAN, f64::INFINITY, -3.0, 12.0];
    let odd = odd.into_iter().enumerate().map(|(at, share)| {
        Resource::new(format!("{at}"), "odd", "Kind", ResourceStatus::Unknown)
            .usage(Usage::new("CPU", share, "x"))
    });
    app.catalog.set_resources(odd.collect()).unwrap();
    let mut rt = run(app);
    assert_eq!(names(&mut rt, "list-box-option").len(), 4);
}

#[test]
fn rca030_a_status_card_is_a_button_only_with_a_handler() {
    fn cards(app: &App, _: &mut Cx<App>) -> El {
        let card =
            |key: &str| StatusCard::new(key, "Waiting jobs", "1,204", ResourceStatus::Degraded);
        let button = card("b")
            .note("Twice as many as an hour ago")
            .on_press(|a: &mut App, _| a.pressed += 1);
        col().children([
            card("a").build(&app.kit).w_full(),
            button.build(&app.kit).w_full(),
        ])
    }
    let mut rt = Runtime::new(app(), cards, (400.0, 400.0), Env::new(false, 1.0));
    settle(&mut rt);
    let said = "Waiting jobs: 1,204, Degraded";
    node(&mut rt, "group", said);
    node(
        &mut rt,
        "button",
        &format!("{said}, Twice as many as an hour ago"),
    );
    click(&mut rt, "b");
    tab_to(&mut rt, "b");
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(rt.state.pressed, 3);
}

#[test]
fn rca040_the_host_replaces_every_text() {
    let mut app = app();
    app.kit = app.kit.with_ext(OperationsMessages {
        catalog: "Ressourcen".into(),
        state_failed: "Ausgefallen".into(),
        ..OperationsMessages::default()
    });
    let mut rt = run(app);
    node(&mut rt, "list-box", "Ressourcen");
    node(&mut rt, "button", "Ausgefallen: 1");
}

#[test]
#[allow(clippy::disallowed_methods)] // A test measures the time.
fn rca041_many_resources_and_hostile_names_do_not_hold_the_window() {
    let mut app = app();
    let slow = "👩\u{200d}".repeat(20_000);
    let mut many: Vec<_> = (0..20_000)
        .map(|at| {
            Resource::new(
                format!("{at}"),
                format!("node {at}"),
                format!("Machine {at}"),
                ResourceStatus::Healthy,
            )
        })
        .collect();
    many.push(
        Resource::new("slow", slow.clone(), slow.clone(), ResourceStatus::Failed)
            .place(slow.clone())
            .note(slow.clone())
            .usage(Usage::new(slow.clone(), 0.5, slow)),
    );
    let start = Instant::now();
    app.catalog.set_resources(many).unwrap();
    let mut rt = run(app);
    let took = start.elapsed();
    assert!(took < Duration::from_secs(12), "{took:?}");
    assert!(
        names(&mut rt, "list-box-option").len() < 200,
        "only those in view"
    );
    assert!(rt.find("r/kind/20").is_some() && rt.find("r/kind/21").is_none());
}

#[test]
fn rca042_the_catalog_fits_a_narrow_window() {
    let mut app = app();
    (app.size, app.compact) = ((390.0, 760.0), true);
    let rt = run(app);
    for element in rt.elements() {
        let [x, _, width, height] = element.rect;
        let inside = x >= -0.5 && x + width <= 390.5;
        let seen = element.visible[2] > 0.5 && height > 0.0;
        assert!(inside || !seen, "{:?} {:?}", element.key, element.rect);
    }
    assert!(rect(&rt, "r/list")[3] > 200.0);
}

#[test]
#[allow(clippy::disallowed_methods)] // A test measures the time.
fn rca041_a_hostile_paste_into_the_search_is_cut() {
    for text in ["\u{200d}", "\u{fe0f}", "\u{202e}a", "word "] {
        let mut rt = run(app());
        click(&mut rt, "r/query");
        let start = Instant::now();
        rt.paste(text.repeat(60_000));
        rt.frame(1.0 / 60.0);
        let took = start.elapsed();
        assert!(took < Duration::from_secs(3), "{took:?}");
        settle(&mut rt);
        let field = rect(&rt, "r/query");
        assert!(field[2] < 400.0, "{field:?}");
    }
}

#[test]
fn the_catalog_is_drawn_light_dark_and_narrow() {
    for (name, dark, size) in [
        ("light", false, (960.0, 640.0)),
        ("dark", true, (960.0, 640.0)),
        ("narrow-light", false, (390.0, 760.0)),
        ("narrow-dark", true, (390.0, 760.0)),
    ] {
        let mut app = app();
        app.kit = Kit::neutral(dark);
        (app.size, app.compact) = (size, size.0 < 600.0);
        app.catalog.choose(Some(Id::new("orders")));
        let mut rt = run(app);
        save(&mut rt, size, "resource-catalog", name);
    }
}
