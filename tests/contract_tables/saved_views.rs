//! `saved-views@v1`: arrangements with a name.

use rune_kit_extended::model::grid::{
    Capabilities, Filter, NameRefusal, RemoteLimits, RemoteRows, SavedView, VIEW_NAME, ViewConfig,
    ViewList,
};
use rune_kit_extended::rune::Key;
use rune_kit_extended::view::grid::{DataGridState, SavedViewEvent};

use crate::fixture::{
    App, Rows, Window, arranged, code, column, dec, filter, id, ids, open, order_columns, orders,
    sort, text,
};

fn view(key: &str, name: &str, fixed: bool, config: ViewConfig) -> SavedView {
    SavedView {
        id: id(key),
        name: name.to_owned(),
        config,
        fixed,
    }
}

fn large() -> ViewConfig {
    ViewConfig {
        filters: vec![filter("amount", Filter::AtLeast(dec("10")))],
        ..ViewConfig::default()
    }
}

/// A fixed view, one that can change, one with a lost column and one of a newer version.
fn views() -> ViewList {
    let lost = ViewConfig {
        filters: vec![filter("city", Filter::Is(vec![text("Bonn")]))],
        sort: vec![sort("gone", false)],
        ..ViewConfig::default()
    };
    let newer = ViewConfig {
        schema_version: 99,
        ..large()
    };
    ViewList::new(vec![
        view("all", "All tasks", true, ViewConfig::default()),
        view("large", "Large amounts", false, large()),
        view("lost", "Old columns", false, lost),
        view("newer", "From next year", false, newer),
    ])
    .unwrap()
}

/// `SVV-001`: no two views with one identity; a fixed view neither changes nor goes.
#[test]
fn svv001_fixed_views_stay() {
    let twice = vec![
        view("a", "One", false, ViewConfig::default()),
        view("a", "Two", false, ViewConfig::default()),
    ];
    assert_eq!(code(ViewList::new(twice)), "duplicate_id");
    let mut list = views();
    assert_eq!(
        code(list.add(view("all", "New", false, large()))),
        "duplicate_id"
    );
    assert_eq!(list.views().len(), 4);
    assert!(!list.rename(&id("all"), "Other".to_owned()));
    assert!(!list.replace(&id("all"), large()));
    assert!(list.remove(&id("all")).is_none());
    let kept = list.get(&id("all")).unwrap();
    assert_eq!(kept.name, "All tasks");
    assert!(
        kept.config
            .same_as(&ViewConfig::default(), &order_columns())
    );
    assert!(list.rename(&id("large"), "Big".to_owned()));
    assert!(list.replace(&id("large"), ViewConfig::default()));
    let gone = list.remove(&id("large")).unwrap();
    assert_eq!(gone.name, "Big");
    assert!(
        gone.config
            .same_as(&ViewConfig::default(), &order_columns())
    );
    assert!(list.get(&id("large")).is_none());
}

/// `SVV-002`: a name is not empty, at most 80 characters long and not taken in other case; a view
/// may keep its own.
#[test]
fn svv002_names_are_checked() {
    assert_eq!(VIEW_NAME, 80);
    let list = views();
    for empty in ["", "   "] {
        assert!(
            matches!(list.name(empty, None), Err(NameRefusal::Empty)),
            "{empty:?}"
        );
    }
    // Characters, not bytes.
    assert_eq!(list.name(&"ü".repeat(80), None).unwrap(), "ü".repeat(80));
    assert!(matches!(
        list.name(&"ü".repeat(81), None),
        Err(NameRefusal::TooLong)
    ));
    for taken in ["All tasks", "all TASKS"] {
        assert!(
            matches!(list.name(taken, None), Err(NameRefusal::Taken)),
            "{taken}"
        );
    }
    assert_eq!(
        list.name("LARGE amounts", Some(&id("large"))).unwrap(),
        "LARGE amounts"
    );
    let other = list.name("All Tasks", Some(&id("large")));
    assert!(matches!(other, Err(NameRefusal::Taken)));
}

fn open_views() -> Window<Rows> {
    let mut app = App::new(DataGridState::new("grid", order_columns()), orders());
    app.parts.views = true;
    app.views = views();
    open(app)
}

fn told<R>(window: &mut Window<R>) -> Vec<SavedViewEvent> {
    std::mem::take(&mut window.rt.state.view_events)
}

fn take_view(window: &mut Window<Rows>, view: &str) {
    window.click(&format!("grid/views/view/{view}"));
}

fn search(window: &mut Window<Rows>, words: &str) {
    let mut config = window.app().grid.config().clone();
    config.search = words.to_owned();
    window.arrange(config);
}

/// `SVV-010`, J1.1 and J1.2: a view arranges the grid; a difference shows in words and can be
/// discarded or become part of the view.
#[test]
fn svv010_a_view_arranges_the_grid() {
    let mut window = open_views();
    let changed = window.texts().view_changed;
    take_view(&mut window, "large");
    let events = told(&mut window);
    assert!(matches!(&events[..], [SavedViewEvent::Chosen(view)] if *view == id("large")));
    assert_eq!(window.app().grid.view(), Some(&id("large")));
    assert_eq!(window.shown(), ["a", "e"]);
    assert!(window.told(&changed).is_none());
    search(&mut window, "draft");
    assert_eq!(window.shown(), ["a"]);
    assert!(window.told(&changed).is_some());
    window.click("grid/views/reset");
    assert_eq!(window.shown(), ["a", "e"]);
    assert!(
        window
            .app()
            .grid
            .config()
            .same_as(&large(), &order_columns())
    );
    assert!(window.told(&changed).is_none());
    search(&mut window, "draft");
    told(&mut window);
    window.click("grid/views/replace");
    let mut events = told(&mut window);
    assert_eq!(events.len(), 1);
    let Some(SavedViewEvent::Replaced { id: view, config }) = events.pop() else {
        panic!("{events:?}");
    };
    assert_eq!((view.as_str(), config.search.as_str()), ("large", "draft"));
    window.host(|app| assert!(app.views.replace(&view, config)));
    assert!(window.told(&changed).is_none());
    assert_eq!(window.shown(), ["a"]);
}

fn write_name(window: &mut Window<Rows>, name: &str) {
    window.click("grid/views/name");
    window.replace(name);
    window.click("grid/views/keep");
}

/// `SVV-011`, `SVV-002`, J1.3: a new view needs a name that is free and not too long.
#[test]
fn svv011_a_new_view_is_saved() {
    let mut window = open_views();
    let texts = window.texts();
    search(&mut window, "paid");
    window.click("grid/views/add");
    for (name, refusal) in [
        ("", &texts.view_name_empty),
        ("all TASKS", &texts.view_name_taken),
        (&"n".repeat(81), &texts.view_name_long),
    ] {
        write_name(&mut window, name);
        assert!(told(&mut window).is_empty(), "{name}");
        assert!(window.told(refusal).is_some(), "{refusal}");
    }
    write_name(&mut window, "Paid orders");
    let events = told(&mut window);
    let [SavedViewEvent::Added { name, config }] = &events[..] else {
        panic!("{events:?}");
    };
    assert_eq!(
        (name.as_str(), config.search.as_str()),
        ("Paid orders", "paid")
    );
    assert_eq!(
        window.app().views.views().len(),
        4,
        "the host changes its list"
    );
}

/// `SVV-011`, `SVV-001`, J1.4: a view is renamed, and deleted after a second press; the table stays.
/// A fixed view offers neither.
#[test]
fn svv011_a_view_is_renamed_and_deleted() {
    let mut window = open_views();
    take_view(&mut window, "large");
    told(&mut window);
    window.click("grid/views/rename");
    write_name(&mut window, "Big ones");
    let events = told(&mut window);
    assert!(matches!(
        &events[..],
        [SavedViewEvent::Renamed { id: view, name }] if *view == id("large") && name == "Big ones"
    ));
    window.events();
    window.click("grid/views/remove");
    assert!(told(&mut window).is_empty(), "not by one press");
    assert!(window.told(&window.texts().view_remove_sure).is_some());
    window.click("grid/views/sure");
    let events = told(&mut window);
    assert!(matches!(&events[..], [SavedViewEvent::Removed(view)] if *view == id("large")));
    window.host(|app| {
        app.views.remove(&id("large"));
        app.grid.set_view(None);
    });
    assert_eq!(window.shown(), ["a", "e"]);
    assert_eq!(arranged(&window.events()), 0);
    take_view(&mut window, "all");
    for part in ["rename", "remove"] {
        let offered = window.with_key(&format!("grid/views/{part}"));
        assert!(offered.is_none_or(|one| one.disabled), "{part}");
    }
}

/// `SVV-012`, J1.5: a view with a lost column is shown without it, and the user is told.
#[test]
fn svv012_a_lost_column_is_left_out() {
    let mut window = open_views();
    let texts = window.texts();
    take_view(&mut window, "lost");
    assert_eq!(window.shown(), ["a", "c"]);
    assert!(window.app().grid.config().sort.is_empty());
    assert!(window.told(&texts.view_lost).is_some());
    assert_eq!(told(&mut window).len(), 1);
}

/// `SVV-012`: a view of a newer version changes nothing and emits nothing, and the user is told.
#[test]
fn svv012_an_unusable_view_changes_nothing() {
    let mut window = open_views();
    let unusable = window.texts().view_unusable;
    search(&mut window, "draft");
    window.events();
    take_view(&mut window, "newer");
    assert_eq!(window.app().grid.config().search, "draft");
    assert_ne!(window.app().grid.view(), Some(&id("newer")));
    assert!(told(&mut window).is_empty() && window.events().is_empty());
    assert!(window.told(&unusable).is_some());
}

/// `SVV-012`: what the grid limits and what its provider cannot do is no difference.
#[test]
fn svv012_limits_of_the_grid_are_no_difference() {
    let can = Capabilities::default();
    let rows = RemoteRows::new(ids(&["city", "note"]), can, RemoteLimits::default());
    let columns = vec![
        column("city", "City", 140.0, None),
        column("note", "Note", 120.0, None),
    ];
    let grid = DataGridState::new("grid", columns).provided_with(can);
    let mut wide = grid.views();
    // The widest column is narrower than this.
    wide[0].width = 50_000.0;
    let config = ViewConfig {
        columns: wide,
        sort: vec![sort("city", true)],
        search: "draft".to_owned(),
        ..ViewConfig::default()
    };
    let mut app = App::new(grid, rows);
    app.parts.views = true;
    app.views = ViewList::new(vec![view("wide", "Wide", false, config)]).unwrap();
    let mut window = open(app);
    let changed = window.texts().view_changed;
    window.click("grid/views/view/wide");
    assert_eq!(window.app().grid.view(), Some(&id("wide")));
    assert!(window.told(&changed).is_none());
}

/// Chooses a view by keyboard: with Tab, or from the chosen one with the arrow keys.
fn key_view(window: &mut Window<Rows>, view: &str) {
    let key = format!("grid/views/view/{view}");
    for _ in 0..150 {
        if window.focus().contains("grid/views/view/") {
            break;
        }
        window.key(Key::Tab);
    }
    for next in [Key::Tab, Key::Right] {
        for _ in 0..4 {
            if window.focus().contains(&key) {
                window.key(Key::Enter);
                return;
            }
            window.key(next.clone());
        }
    }
    panic!("no way to {view}");
}

/// `SVV-013`, J1.4: everything works by keyboard, and Escape leaves naming and deleting.
#[test]
fn svv013_views_work_by_keyboard() {
    let mut window = open_views();
    key_view(&mut window, "large");
    assert!(matches!(
        &told(&mut window)[..],
        [SavedViewEvent::Chosen(_)]
    ));
    window.key_on("grid/views/remove");
    window.key(Key::Escape);
    assert!(window.with_key("grid/views/sure").is_none());
    for button in ["rename", "add"] {
        window.key_on(&format!("grid/views/{button}"));
        let field = window.with_key("grid/views/name").expect("a field");
        window.reach(&field);
        window.replace("Something else");
        window.key(Key::Escape);
        assert!(window.with_key("grid/views/name").is_none(), "{button}");
    }
    assert!(told(&mut window).is_empty());
    window.key_on("grid/views/rename");
    let field = window.with_key("grid/views/name").expect("a field");
    window.reach(&field);
    window.replace("Something else");
    window.key_on("grid/views/keep");
    assert!(matches!(
        &told(&mut window)[..],
        [SavedViewEvent::Renamed { .. }]
    ));
    window.key_on("grid/views/remove");
    window.key_on("grid/views/sure");
    assert!(matches!(
        &told(&mut window)[..],
        [SavedViewEvent::Removed(_)]
    ));
    search(&mut window, "draft");
    window.key_on("grid/views/reset");
    assert_eq!(window.app().grid.config().search, "");
}
