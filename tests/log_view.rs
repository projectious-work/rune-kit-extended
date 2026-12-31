//! Log view (`log-view@v1`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "operations")]

use std::time::{Duration, Instant};

use rune_kit_extended::model::log::{LogEntry, LogFilter, LogLevel, LogLimits};
use rune_kit_extended::rune::{Cx, El, Env, Key, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::messages::OperationsMessages;
use rune_kit_extended::view::operations::{LogEvent, LogState, LogView};

#[path = "support/window.rs"]
mod window;
use window::{
    click, focused, has, names, node, press, press_with, rect, save, settle, tab_to, type_text,
};

struct App {
    kit: Kit,
    log: LogState,
    events: Vec<LogEvent>,
    size: (f32, f32),
    compact: bool,
}

fn app(lines: usize) -> App {
    let mut log = LogState::new("log", LogLimits::default());
    for number in 1..=lines {
        log.push(&line(number));
    }
    App {
        kit: Kit::neutral(false),
        log,
        events: Vec::new(),
        size: (900.0, 560.0),
        compact: false,
    }
}

/// Every tenth line is an error of the mail service.
fn line(number: usize) -> LogEntry {
    if number.is_multiple_of(10) {
        LogEntry::new(
            LogLevel::Error,
            format!("Mail {number} was not sent\n  at send\n  at run"),
        )
        .time("09:14:09")
        .source("mail")
    } else {
        LogEntry::new(LogLevel::Info, format!("Order {number} is stored"))
            .time("09:14:02")
            .source("api")
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let log = LogView::new(|a: &App| &a.log, |a: &mut App| &mut a.log)
        .on_event(|a, event, _| a.events.push(event))
        .compact(app.compact);
    col()
        .size(app.size.0, app.size.1)
        .padding(16.0)
        .fill(app.kit.c.bg_base)
        .child(log.build(app, &app.kit))
}

fn run(app: App) -> Runtime<App> {
    let (size, dark) = (app.size, app.kit.dark);
    let mut rt = Runtime::new(app, view, size, Env::new(dark, 2.0));
    settle(&mut rt);
    rt
}

fn shown(rt: &Runtime<App>, number: u64) -> bool {
    let list = rect(rt, "log/lines");
    let key = format!("log/line/{number}");
    let all = rt.elements();
    let line = all.iter().find(|e| e.key.as_deref() == Some(&key));
    line.is_some_and(|line| {
        let middle = line.rect[1] + line.rect[3] / 2.0;
        middle > list[1] && middle < list[1] + list[3]
    })
}

#[test]
fn log020_a_line_says_its_level_time_source_and_text() {
    let mut rt = run(app(10));
    let rows = names(&mut rt, "list-box-option");
    assert_eq!(rows[0], "Info, 09:14:02, api, Order 1 is stored");
    assert_eq!(
        rows[9],
        "Error, 09:14:09, mail, Mail 10 was not sent, further lines: 2"
    );
    node(&mut rt, "list-box", "Log");
    assert!(has(&mut rt, "10 of 10 lines"));
}

#[test]
fn log030_the_view_follows_the_newest_line_until_the_user_looks_back() {
    let mut rt = run(app(200));
    assert!(shown(&rt, 200) && rt.state.log.is_following());
    rt.state.log.push(&line(201));
    settle(&mut rt);
    assert!(shown(&rt, 201), "it follows");
    let [x, y, width, height] = rect(&rt, "log/lines");
    rt.wheel(x + width / 2.0, y + height / 2.0, 2_000.0);
    settle(&mut rt);
    assert!(!shown(&rt, 201), "it scrolled");
    assert!(!rt.state.log.is_following());
    let first = (1..=201).find(|number| shown(&rt, *number)).unwrap();
    for number in 202..=204 {
        rt.state.log.push(&line(number));
    }
    settle(&mut rt);
    assert!(shown(&rt, first), "what the user reads stays in its place");
    node(&mut rt, "button", "New lines: 3");
    click(&mut rt, "log/newest");
    assert!(shown(&rt, 204) && rt.state.log.is_following());
    assert!(rt.find("log/newest").is_none());
}

#[test]
fn log031_a_full_log_drops_its_oldest_lines_and_still_follows() {
    let mut app = app(0);
    let limits = LogLimits {
        lines: 100,
        ..LogLimits::default()
    };
    app.log = LogState::new("log", limits);
    let mut rt = run(app);
    assert!(has(&mut rt, "No lines yet"));
    for number in 1..=250 {
        rt.state.log.push(&line(number));
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
    settle(&mut rt);
    assert!(shown(&rt, 250) && !shown(&rt, 151));
    assert!(has(&mut rt, "100 of 100 lines"));
}

#[test]
fn log023_a_level_and_a_source_filter_and_the_way_back() {
    let mut rt = run(app(40));
    click(&mut rt, "log/levels/error");
    assert_eq!(names(&mut rt, "list-box-option").len(), 4);
    assert!(has(&mut rt, "4 of 40 lines"));
    let LogEvent::Filtered(filter) = rt.state.events.remove(0) else {
        panic!("another event")
    };
    assert_eq!(filter.least, LogLevel::Error);
    click(&mut rt, "log/levels/all");
    click(&mut rt, "log/line/39");
    click(&mut rt, "log/details/source");
    assert_eq!(rt.state.log.log().shown().len(), 36);
    assert!(has(&mut rt, "Only api"));
    click(&mut rt, "log/all-sources");
    assert_eq!(rt.state.log.log().shown().len(), 40);
    let nothing = LogFilter {
        query: "nowhere".into(),
        only_matches: true,
        ..LogFilter::default()
    };
    rt.state.log.set_filter(nothing);
    settle(&mut rt);
    assert!(has(&mut rt, "No line matches"));
    let reset = names(&mut rt, "button");
    assert!(reset.iter().any(|name| name == "Show all lines"));
}

#[test]
fn log022_the_search_goes_through_the_matches_by_keys() {
    let mut rt = run(app(40));
    click(&mut rt, "log/query");
    type_text(&mut rt, "mail");
    assert!(has(&mut rt, "0 of 4"));
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.log.selected(), Some(40), "the newest first");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.log.selected(), Some(10));
    assert!(shown(&rt, 10) && has(&mut rt, "1 of 4"));
    let back = Mods {
        shift: true,
        ..Mods::default()
    };
    press_with(&mut rt, Key::Enter, back);
    assert_eq!(rt.state.log.selected(), Some(40));
    click(&mut rt, "log/next");
    assert_eq!(rt.state.log.selected(), Some(10));
    click(&mut rt, "log/only-matches");
    assert!(has(&mut rt, "4 of 40 lines"));
    assert_eq!(focused(&rt), "log/only-matches");
}

#[test]
fn log024_the_lines_are_read_by_keys() {
    let mut rt = run(app(40));
    tab_to(&mut rt, "log/lines");
    press(&mut rt, Key::Up);
    assert_eq!(rt.state.log.selected(), Some(40));
    press(&mut rt, Key::Home);
    assert_eq!(rt.state.log.selected(), Some(1));
    assert!(shown(&rt, 1) && !rt.state.log.is_following());
    press(&mut rt, Key::Down);
    assert_eq!(rt.state.log.selected(), Some(2));
    assert_eq!(focused(&rt), "log/lines", "the focus stays on the list");
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.log.selected(), None);
    let selected: Vec<_> = rt.state.events.clone();
    assert_eq!(
        selected,
        [Some(40), Some(1), Some(2), None].map(LogEvent::Selected)
    );
}

#[test]
fn log021_a_selected_line_is_shown_whole_and_copied() {
    let mut rt = run(app(40));
    click(&mut rt, "log/line/40");
    assert_eq!(focused(&rt), "log/lines", "the keys go on from there");
    node(&mut rt, "region", "Line 40");
    let words = format!("{:?}", window::nodes(&mut rt));
    assert!(words.contains("at run"), "{words}");
    click(&mut rt, "log/details/copy");
    let copied = rt.take_copy_request().unwrap();
    assert_eq!(
        copied.content().text(),
        "09:14:09 Error mail Mail 40 was not sent\n  at send\n  at run"
    );
    click(&mut rt, "log/details/close");
    assert!(rt.find("log/details").is_none());
}

#[test]
fn log040_the_host_replaces_every_text() {
    let mut app = app(1);
    app.kit = app.kit.with_ext(OperationsMessages {
        log: "Protokoll".into(),
        log_count: "{shown} von {count} Zeilen".into(),
        level_info: "Hinweis".into(),
        ..OperationsMessages::default()
    });
    let mut rt = run(app);
    node(&mut rt, "list-box", "Protokoll");
    assert!(has(&mut rt, "1 von 1 Zeilen"));
    assert!(has(&mut rt, "Hinweis, 09:14:02, api, Order 1 is stored"));
}

// Text that Rune lays out slowly may not hold the window, in the list and in the details.
#[test]
#[allow(clippy::disallowed_methods)] // A test measures the time.
fn log013_a_hostile_line_does_not_hold_the_window() {
    for text in [
        "\u{200d}".repeat(30_000),
        "👩\u{200d}".repeat(10_000),
        "a\u{301}".repeat(20_000),
        "\u{202e}abc".repeat(5_000),
        "x".repeat(60_000),
    ] {
        let mut app = app(0);
        app.log.push(&LogEntry::new(LogLevel::Error, text));
        app.log.select(Some(1));
        let start = Instant::now();
        let mut rt = run(app);
        let mut took = start.elapsed();
        assert!(rt.find("log/details").is_some());
        let start = Instant::now();
        settle(&mut rt);
        took = took.max(start.elapsed());
        assert!(took < Duration::from_secs(4), "{took:?}");
    }
}

#[test]
#[allow(clippy::disallowed_methods)] // A test measures the time.
fn log041_a_full_log_is_drawn_quickly() {
    let mut app = app(20_000);
    app.log.set_filter(LogFilter {
        query: "order".into(),
        ..LogFilter::default()
    });
    let mut rt = run(app);
    let start = Instant::now();
    settle(&mut rt);
    let took = start.elapsed();
    assert!(took < Duration::from_secs(2), "{took:?}");
    assert!(
        names(&mut rt, "list-box-option").len() < 100,
        "only those in view"
    );
}

#[test]
fn log042_the_view_fits_a_narrow_window() {
    let mut app = app(60);
    (app.size, app.compact) = ((390.0, 760.0), true);
    app.log.select(Some(60));
    app.log.set_filter(LogFilter {
        query: "mail".into(),
        source: Some("mail".into()),
        ..LogFilter::default()
    });
    app.log.select(Some(60));
    let rt = run(app);
    for element in rt.elements() {
        let [x, _, width, height] = element.rect;
        let inside = x >= -0.5 && x + width <= 390.5;
        let seen = element.visible[2] > 0.5 && height > 0.0;
        assert!(inside || !seen, "{:?} {:?}", element.key, element.rect);
    }
    let list = rect(&rt, "log/lines");
    assert!(list[3] > 120.0, "room for lines: {list:?}");
}

#[test]
fn log042_every_control_is_large_enough_for_a_finger() {
    let mut app = app(60);
    app.kit = app.kit.with_touch_controls(true);
    (app.size, app.compact) = ((390.0, 760.0), true);
    app.log.set_filter(LogFilter {
        query: "mail".into(),
        source: Some("mail".into()),
        ..LogFilter::default()
    });
    app.log.select(Some(60));
    let rt = run(app);
    for key in [
        "query",
        "previous",
        "next",
        "only-matches",
        "levels",
        "all-sources",
        "line/60",
        "details/copy",
        "details/close",
    ] {
        let height = rect(&rt, &format!("log/{key}"))[3];
        assert!(height >= 44.0, "{key}: {height}");
    }
}

#[test]
#[allow(clippy::disallowed_methods)] // A test measures the time.
fn log013_a_hostile_paste_into_the_search_is_cut() {
    for text in ["\u{200d}", "\u{fe0f}", "\u{202e}a", "word "] {
        let mut rt = run(app(20));
        click(&mut rt, "log/query");
        let start = Instant::now();
        rt.paste(text.repeat(60_000));
        rt.frame(1.0 / 60.0);
        let took = start.elapsed();
        assert!(took < Duration::from_secs(3), "{took:?}");
        settle(&mut rt);
        let field = rect(&rt, "log/query");
        assert!(field[2] < 400.0, "{field:?}");
        let letters = rt.state.log.log().filter().query.chars().count();
        assert!(letters <= 200, "{letters}");
    }
}

#[test]
fn the_log_is_drawn_light_dark_and_narrow() {
    for (name, dark, size) in [
        ("light", false, (900.0, 560.0)),
        ("dark", true, (900.0, 560.0)),
        ("narrow-light", false, (390.0, 760.0)),
        ("narrow-dark", true, (390.0, 760.0)),
    ] {
        let mut app = app(60);
        app.kit = Kit::neutral(dark);
        (app.size, app.compact) = (size, size.0 < 600.0);
        app.log.push(
            &LogEntry::new(LogLevel::Warning, "The answer took 2.4 s")
                .time("09:14:11")
                .source("mail"),
        );
        app.log.set_filter(LogFilter {
            query: "sent".into(),
            ..LogFilter::default()
        });
        app.log.select(Some(60));
        let mut rt = run(app);
        save(&mut rt, size, "log-view", name);
    }
}
