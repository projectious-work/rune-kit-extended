//! `log-view@v1`, the view: reading, finding and following lines.

use rune_kit_extended::model::log::{LogEntry, LogFilter, LogLevel, LogLimits};
use rune_kit_extended::rune::{Cx, El, Key, Runtime, col};
use rune_kit_extended::view::messages::OperationsMessages;
use rune_kit_extended::view::operations::{LogEvent, LogState, LogView};

use crate::helpers::{
    self, SHIFT, by_key, contains, fits, is, marked, middle, name_of, press_named, said, says,
    texts, there, window,
};
use crate::support;

const SIZE: (f32, f32) = (900.0, 600.0);

struct Host {
    log: LogState,
    messages: OperationsMessages,
    compact: bool,
    events: Vec<LogEvent>,
}

fn view(s: &Host, _: &mut Cx<Host>) -> El {
    let kit = helpers::kit().with_ext(s.messages.clone());
    let view = LogView::new(|s: &Host| &s.log, |s: &mut Host| &mut s.log)
        .on_event(|s, event, _| s.events.push(event))
        .compact(s.compact);
    col().w_full().h_full().child(view.build(s, &kit))
}

fn host(limits: LogLimits) -> Host {
    Host {
        log: LogState::new("log", limits),
        messages: OperationsMessages::default(),
        compact: false,
        events: Vec::new(),
    }
}

fn entry(level: LogLevel, text: &str) -> LogEntry {
    LogEntry::new(level, text).time("12:30").source("house")
}

/// A log with this many lines named by their number: `line 1.`, `line 2.` and so on.
fn many(count: u64) -> Runtime<Host> {
    let mut state = host(LogLimits::default());
    for n in 1..=count {
        state
            .log
            .push(&entry(LogLevel::Info, &format!("line {n}.")));
    }
    window(state, view, SIZE)
}

fn with(entries: &[LogEntry]) -> Runtime<Host> {
    let mut state = host(LogLimits::default());
    for entry in entries {
        state.log.push(entry);
    }
    window(state, view, SIZE)
}

fn row(number: u64) -> String {
    format!("log/line/{number}")
}

/// Whether the row of a line is in view.
fn in_view(rt: &Runtime<Host>, number: u64) -> bool {
    there(rt, &row(number))
        && contains(
            support::rect(rt, "log/lines"),
            support::rect(rt, &row(number)),
        )
}

fn push(rt: &mut Runtime<Host>, text: &str) -> u64 {
    let number = rt.state.log.push(&entry(LogLevel::Info, text));
    support::settle(rt);
    number
}

fn messages() -> OperationsMessages {
    OperationsMessages::default()
}

fn selected(rt: &Runtime<Host>) -> u64 {
    rt.state.log.selected().expect("a line is selected")
}

/// The words inside one element, from the drawn texts that lie in it.
fn inside(rt: &Runtime<Host>, key: &str) -> Vec<String> {
    let area = support::rect(rt, key);
    let all = rt.elements().into_iter();
    all.filter(|e| e.visible[2] > 0.0 && e.visible[3] > 0.0 && contains(area, e.visible))
        .filter_map(|e| e.text)
        .collect()
}

/// `LOG-020`, `LOG-040`: a row tells level, time, source, the first line of the text and how many
/// lines follow, on screen and in its name.
#[test]
fn log020_a_row_tells_everything_about_a_line() {
    let long = "door opens\nsecond\nthird\nfourth\nfifth\nsixth\nseventh\neighth";
    let mut rt = with(&[entry(LogLevel::Warning, long)]);
    let node = by_key(&mut rt, &row(1));
    assert_eq!(node["role"], "list-box-option");
    let name = node["name"].as_str().unwrap();
    let word = messages().level_warning;
    for part in [word.as_str(), "12:30", "house", "door opens", "7"] {
        assert!(name.contains(part), "{part:?} is not in {name:?}");
    }
    let drawn = inside(&rt, &row(1)).join(" ");
    for part in [word.as_str(), "12:30", "house", "door opens", "7"] {
        assert!(drawn.contains(part), "{part:?} is not in {drawn:?}");
    }
    assert!(!drawn.contains("second"), "{drawn}");
    assert_eq!(by_key(&mut rt, "log/lines")["role"], "list-box");
    assert_eq!(support::names(&mut rt, "list-box"), [messages().log]);
}

/// `LOG-020`: a row draws at most 400 letters of the first line.
#[test]
fn log020_a_row_draws_at_most_400_letters() {
    let rt = with(&[entry(LogLevel::Info, &"w".repeat(1_000))]);
    let drawn = inside(&rt, &row(1)).concat();
    let letters = drawn.matches('w').count();
    assert!((1..=400).contains(&letters), "{letters}");
}

/// `LOG-020`: where the words of the levels are taken away, their signs still have different shapes.
#[test]
fn log020_each_level_has_a_sign_of_its_own_shape() {
    let drawn = |level| {
        let mut state = host(LogLimits::default());
        for word in [
            &mut state.messages.level_trace,
            &mut state.messages.level_debug,
            &mut state.messages.level_info,
            &mut state.messages.level_warning,
            &mut state.messages.level_error,
        ] {
            "same".clone_into(word);
        }
        state.log.push(&entry(level, "words"));
        let mut rt = window(state, view, SIZE);
        let place = support::rect(&rt, &row(1));
        helpers::crop(
            &helpers::shape(&helpers::picture(&mut rt, SIZE)),
            900,
            place,
        )
    };
    let all = LogLevel::ALL.map(drawn);
    for (n, one) in all.iter().enumerate() {
        for other in &all[n + 1..] {
            assert!(
                helpers::differences(one, other) > 3,
                "two levels look the same"
            );
        }
    }
}

/// `LOG-021`, `LOG-012`, J3.4: the details show the whole line with its number and the missing
/// bytes, and copy it with level, time and source.
#[test]
fn log021_the_details_show_and_copy_the_whole_line() {
    let mut state = host(LogLimits {
        entry_bytes: 30,
        ..LogLimits::default()
    });
    // Six short lines before it, so that its number, 7, stands nowhere else in the details.
    for _ in 0..6 {
        state.log.push(&entry(LogLevel::Info, "short"));
    }
    state.log.push(&entry(
        LogLevel::Error,
        "door opens\nsecond line abcdefghijklm",
    ));
    let mut rt = window(state, view, SIZE);
    assert!(!there(&rt, "log/details"));
    support::click(&mut rt, &row(7));
    assert_eq!(rt.state.log.selected(), Some(7));
    assert!(there(&rt, "log/details"));
    let drawn = inside(&rt, "log/details").join(" ");
    // 10 + 1 + 25 = 36 bytes, of which 30 are kept: 6 are missing.
    let text = "door opens\nsecond line abcdefghijklm";
    let missing = text.len() - 30;
    let kept = &text[..30];
    for part in kept.lines().chain(["7", "12:30", "house"]) {
        assert!(drawn.contains(part), "{part:?} is not in {drawn:?}");
    }
    assert!(drawn.contains(&messages().level_error), "{drawn}");
    let said_so = texts(&rt)
        .into_iter()
        .any(|words| fits(&messages().log_cut, &words) && words.contains(&missing.to_string()));
    assert!(said_so, "{drawn}");
    press_named(&mut rt, &messages().log_copy);
    let write = rt.take_copy_request().expect("a copy is asked for");
    let copied = write.content().text().to_owned();
    for part in [kept, "12:30", "house", &messages().level_error] {
        assert!(copied.contains(part), "{part:?} is not in {copied:?}");
    }
    press_named(&mut rt, &messages().log_close);
    assert!(!there(&rt, "log/details"));
    assert_eq!(rt.state.log.selected(), None);
}

/// `LOG-021`, `LOG-023`, J3.4: the details narrow the log to a source; above the lines that can be
/// ended, and in the details too.
#[test]
fn log021_the_log_can_be_narrowed_to_a_source() {
    let other = LogEntry::new(LogLevel::Info, "grass grows").source("garden");
    let mut rt = with(&[entry(LogLevel::Info, "door opens"), other]);
    support::click(&mut rt, &row(1));
    press_named(&mut rt, &messages().log_only_source);
    assert_eq!(rt.state.log.log().filter().source.as_deref(), Some("house"));
    assert!(there(&rt, &row(1)) && !there(&rt, &row(2)));
    assert!(matches!(
        rt.state.events.last(),
        Some(LogEvent::Filtered(_))
    ));
    let list = support::rect(&rt, "log/lines");
    let ends: Vec<_> = rt
        .elements()
        .into_iter()
        .filter(|e| e.accessible_name.as_deref() == Some(messages().log_all_sources.as_str()))
        .filter(|e| e.role == "button")
        .map(|e| e.rect)
        .collect();
    let above = ends.iter().find(|rect| rect[1] < list[1]);
    let above = *above.expect("a way to end it stands above the lines");
    helpers::press_at(&mut rt, above);
    assert_eq!(rt.state.log.log().filter().source, None);
    assert!(there(&rt, &row(2)));
    // And the same in the details.
    if rt.state.log.selected().is_none() {
        support::click(&mut rt, &row(1));
    }
    press_named(&mut rt, &messages().log_only_source);
    let area = support::rect(&rt, "log/details");
    let all = rt.elements();
    let end = all.iter().find(|e| {
        e.role == "button"
            && contains(area, e.rect)
            && e.accessible_name.as_deref() == Some(messages().log_all_sources.as_str())
    });
    let end = end.expect("the details end it").rect;
    helpers::press_at(&mut rt, end);
    assert_eq!(rt.state.log.log().filter().source, None);
}

/// Types a query into the search field.
fn search(rt: &mut Runtime<Host>, words: &str) {
    support::click(rt, "log/query");
    support::type_text(rt, words);
}

fn doors() -> Runtime<Host> {
    with(&[
        entry(LogLevel::Info, "door one"),
        entry(LogLevel::Info, "window"),
        entry(LogLevel::Info, "door two"),
        entry(LogLevel::Info, "roof"),
        entry(LogLevel::Info, "door three"),
    ])
}

/// `LOG-022`, J3.2: `Enter` goes from match to match and starts over, `Shift+Enter` goes back; the
/// place among the matches is said.
#[test]
fn log022_enter_leads_through_the_matches() {
    let mut rt = doors();
    search(&mut rt, "door");
    assert_eq!(rt.state.log.log().filter().query, "door");
    let mut way = Vec::new();
    for _ in 0..4 {
        support::press(&mut rt, Key::Enter);
        way.push(selected(&rt));
        let place = way.last().map(|number| number.div_ceil(2)).unwrap();
        // Lines 1, 3 and 5 are the matches 1, 2 and 3.
        let words = inside(&rt, "log/place").join(" ");
        assert!(
            words.contains(&place.to_string()) && words.contains('3'),
            "{words:?} for the match {place} of 3"
        );
    }
    let next = |number: u64| if number == 5 { 1 } else { number + 2 };
    assert!([1, 3, 5].contains(&way[0]), "{way:?}");
    assert!(
        way.windows(2).all(|pair| pair[1] == next(pair[0])),
        "{way:?}"
    );
    for _ in 0..4 {
        let before = selected(&rt);
        support::press_with(&mut rt, Key::Enter, SHIFT);
        assert_eq!(before, next(selected(&rt)));
    }
}

/// `LOG-022`: two buttons lead to the match before and after, and go on at the other end.
#[test]
fn log022_buttons_lead_through_the_matches() {
    let mut rt = doors();
    search(&mut rt, "door");
    rt.state.log.select(Some(3));
    support::settle(&mut rt);
    for (name, expected) in [
        (messages().log_next, [5, 1, 3]),
        (messages().log_previous, [1, 5, 3]),
    ] {
        for number in expected {
            press_named(&mut rt, &name);
            assert_eq!(selected(&rt), number, "{name}");
        }
    }
}

/// `LOG-022`: the matches are marked in the rows, and no others.
#[test]
fn log022_matches_are_marked_in_the_rows() {
    let drawn = |query: &str| {
        let mut rt = doors();
        rt.state.log.set_filter(LogFilter {
            query: query.to_owned(),
            ..LogFilter::default()
        });
        support::settle(&mut rt);
        let places = [1, 2].map(|n| support::rect(&rt, &row(n)));
        let picture = helpers::picture(&mut rt, SIZE);
        places.map(|place| helpers::crop(&picture, 900, place))
    };
    let (marked, plain) = (drawn("door"), drawn("nowhere"));
    assert!(helpers::differences(&marked[0], &plain[0]) > 20);
    assert_eq!(helpers::differences(&marked[1], &plain[1]), 0);
}

/// `LOG-003`, `LOG-022`: only the matches are shown when the user asks for it.
#[test]
fn log003_the_user_can_see_only_the_matches() {
    let mut rt = doors();
    search(&mut rt, "door");
    assert!(there(&rt, &row(2)));
    support::click(&mut rt, "log/only-matches");
    assert!(rt.state.log.log().filter().only_matches);
    assert!(!there(&rt, &row(2)) && there(&rt, &row(5)));
}

/// `LOG-013`: the search field keeps the first 200 letters of what is pasted.
#[test]
fn log013_the_search_field_keeps_200_letters() {
    let mut rt = doors();
    support::click(&mut rt, "log/query");
    rt.paste(format!("{}{}", "ä".repeat(200), "b".repeat(500)));
    support::settle(&mut rt);
    assert_eq!(rt.state.log.log().filter().query, "ä".repeat(200));
}

/// `LOG-023`, `LOG-025`, J3.1: the least levels are offered; the count says how many lines are
/// shown.
#[test]
fn log023_the_least_level_can_be_chosen() {
    let entries = LogLevel::ALL.map(|level| entry(level, "words"));
    let mut rt = with(&entries);
    let all = messages();
    for (name, least, shown) in [
        (&all.log_from_error, LogLevel::Error, 1),
        (&all.log_from_warning, LogLevel::Warning, 2),
        (&all.log_from_info, LogLevel::Info, 3),
        (&all.log_from_all, LogLevel::Trace, 5),
    ] {
        press_named(&mut rt, name);
        assert_eq!(rt.state.log.log().filter().least, least);
        assert_eq!(rt.state.log.log().shown().len(), shown);
        let count = inside(&rt, "log/count").join(" ");
        assert!(
            count.contains(&shown.to_string()) && count.contains('5'),
            "{count:?} for {shown} of 5"
        );
    }
}

/// `LOG-024`, J3.3: the keys of the catalog select a line and bring it into view.
#[test]
fn log024_keys_select_lines() {
    let mut rt = many(100);
    // A press selects, a second one on the same row selects none; the list has the focus then.
    support::click(&mut rt, &row(99));
    assert_eq!(rt.state.log.selected(), Some(99));
    support::click(&mut rt, &row(99));
    assert_eq!(rt.state.log.selected(), None);
    for (key, expected) in [
        (Key::Up, 100),
        (Key::Up, 99),
        (Key::Down, 100),
        (Key::PageUp, 90),
        (Key::PageUp, 80),
        (Key::PageDown, 90),
        (Key::Home, 1),
        (Key::Down, 2),
        (Key::End, 100),
    ] {
        support::press(&mut rt, key.clone());
        assert_eq!(selected(&rt), expected, "after {key:?}");
        assert!(in_view(&rt, expected), "{expected} is not in view");
        assert!(is(&by_key(&mut rt, &row(expected)), "selected"));
    }
    support::press(&mut rt, Key::Escape);
    assert_eq!(rt.state.log.selected(), None);
    support::press(&mut rt, Key::Down);
    assert_eq!(selected(&rt), 100);
    let changes = rt.state.events.iter();
    let last = changes.last();
    assert!(
        matches!(last, Some(LogEvent::Selected(Some(100)))),
        "{last:?}"
    );
}

/// `LOG-024`: the keys go on from the pressed row, and only among the shown lines.
#[test]
fn log024_keys_go_on_from_the_pressed_row() {
    let mut rt = doors();
    rt.state.log.set_filter(LogFilter {
        query: "door".to_owned(),
        only_matches: true,
        ..LogFilter::default()
    });
    support::settle(&mut rt);
    support::click(&mut rt, &row(3));
    support::press(&mut rt, Key::Down);
    assert_eq!(selected(&rt), 5);
    support::press(&mut rt, Key::Home);
    assert_eq!(selected(&rt), 1);
}

/// `LOG-025`: an empty log and one whose lines are all hidden say so; the second shows all again.
#[test]
fn log025_empty_and_hidden_are_told_apart() {
    let rt = with(&[]);
    assert!(says(&rt, &messages().log_empty));
    assert!(!says(&rt, &messages().log_nothing));
    let mut rt = doors();
    press_named(&mut rt, &messages().log_from_error);
    assert!(says(&rt, &messages().log_nothing), "{:?}", texts(&rt));
    press_named(&mut rt, &messages().log_reset);
    assert_eq!(rt.state.log.log().shown().len(), 5);
    assert!(there(&rt, &row(5)));
    assert!(!says(&rt, &messages().log_nothing));
}

/// `LOG-030`, `LOG-031`, J2.1: while the end is in view the newest line stays in view, also when
/// the log is full.
#[test]
fn log030_the_view_follows_the_end() {
    let mut rt = many(60);
    assert!(rt.state.log.is_following() && in_view(&rt, 60));
    for n in 0..3 {
        let number = push(&mut rt, &format!("more {n}"));
        assert!(in_view(&rt, number), "{number}");
    }
    let mut state = host(LogLimits {
        lines: 50,
        ..LogLimits::default()
    });
    for n in 0..50 {
        state.log.push(&entry(LogLevel::Info, &format!("line {n}")));
    }
    let mut rt = window(state, view, SIZE);
    for n in 0..20 {
        let number = push(&mut rt, &format!("more {n}"));
        assert!(in_view(&rt, number), "{number}");
        assert!(rt.state.log.is_following());
    }
}

/// `LOG-030`, `LOG-032`, J2.2: scrolled up the lines stay where they are; a button counts the new
/// ones and leads to the end.
#[test]
fn log032_a_button_counts_the_new_lines() {
    let mut rt = many(100);
    let (x, y) = middle(support::rect(&rt, "log/lines"));
    rt.wheel(x, y, 400.0);
    support::settle(&mut rt);
    assert!(!rt.state.log.is_following());
    assert!(!in_view(&rt, 100));
    let seen = (1..=100)
        .find(|n| in_view(&rt, *n))
        .expect("some line shows");
    let place = support::rect(&rt, &row(seen));
    for n in 0..3 {
        push(&mut rt, &format!("more {n}"));
    }
    assert!(helpers::same_place(support::rect(&rt, &row(seen)), place));
    let name = helpers::button(&mut rt, &messages().log_new, &["3"]);
    press_named(&mut rt, &name);
    assert!(rt.state.log.is_following());
    assert!(in_view(&rt, 103));
    let number = push(&mut rt, "one more");
    assert!(in_view(&rt, number));
}

/// `LOG-030`: a selected line that is not at the end stops the following.
#[test]
fn log030_a_selected_line_stops_following() {
    let mut rt = many(60);
    support::click(&mut rt, &row(57));
    assert!(!rt.state.log.is_following());
    for n in 0..30 {
        push(&mut rt, &format!("more {n}"));
    }
    assert!(!in_view(&rt, 90));
    assert!(in_view(&rt, 57));
}

/// `LOG-040`, J4.2: every text comes from the messages or from a line, and new lines are not
/// announced.
#[test]
fn log040_every_text_comes_from_the_messages_or_a_line() {
    let mut rt = doors();
    let long = "door opens\nsecond\nthird";
    rt.state.log.push(&entry(LogLevel::Error, long));
    rt.state.messages = marked!(
        messages(),
        level_debug,
        level_error,
        level_info,
        level_trace,
        level_warning,
        log,
        log_all_sources,
        log_close,
        log_copied,
        log_copy,
        log_count,
        log_cut,
        log_empty,
        log_from_all,
        log_from_error,
        log_from_info,
        log_from_warning,
        log_level,
        log_line,
        log_matches,
        log_more,
        log_more_lines,
        log_new,
        log_newest,
        log_next,
        log_nothing,
        log_only_matches,
        log_only_source,
        log_previous,
        log_reset,
        log_search,
    );
    support::settle(&mut rt);
    let own = [
        "door one",
        "window",
        "door two",
        "roof",
        "door three",
        long,
        "house",
        "12:30",
    ];
    let foreign = helpers::foreign(&mut rt, &own);
    assert!(foreign.is_empty(), "{foreign:?}");
    support::click(&mut rt, &row(6));
    search(&mut rt, "opens");
    let mut foreign = helpers::foreign(&mut rt, &own);
    foreign.retain(|text| text != "opens");
    assert!(foreign.is_empty(), "{foreign:?}");
    let _ = said(&mut rt);
    push(&mut rt, "one more");
    assert!(said(&mut rt).is_empty());
    assert!(name_of(&mut rt, &row(1)).contains(helpers::MARK));
}

/// `LOG-041`, J4.3: of 20,000 lines with a search fewer than 100 rows are built.
#[test]
fn log041_only_the_rows_in_view_are_built() {
    let mut rt = many(20_000);
    rt.state.log.set_filter(LogFilter {
        query: "line".to_owned(),
        ..LogFilter::default()
    });
    support::settle(&mut rt);
    let rows = rt.elements().iter().filter(|e| e.role == "option").count();
    assert!((1..100).contains(&rows), "{rows} rows");
    assert!(in_view(&rt, 20_000));
}

/// `LOG-013`, J4.3: a hostile text within the limits opens in the details.
#[test]
fn log013_a_hostile_text_can_be_opened() {
    let hostile = format!("a{}", "\u{0301}".repeat(30)).repeat(200);
    let mut rt = with(&[entry(LogLevel::Info, &hostile)]);
    support::click(&mut rt, &row(1));
    assert!(there(&rt, "log/details"));
    support::press(&mut rt, Key::Escape);
}

/// `LOG-042`, J4.1: at 390 points nothing is cut off, controls are high enough, and lines show
/// beside the details.
#[test]
fn log042_everything_fits_into_390_points() {
    let mut rt = many(60);
    rt.state.compact = true;
    helpers::resize(&mut rt, (390.0, 800.0));
    helpers::all_within(&rt, 390.0);
    helpers::all_high_enough(&rt);
    support::click(&mut rt, &row(60));
    assert!(there(&rt, "log/details"));
    helpers::all_within(&rt, 390.0);
    helpers::all_high_enough(&rt);
    assert!((1..=60).any(|n| in_view(&rt, n)), "no line shows");
}

/// Quality of `LOG-022` and `LOG-024`: the search, the matches, the lines and the details are
/// reached without a pointer.
#[test]
fn log022_every_action_works_without_a_pointer() {
    let mut rt = doors();
    support::tab_to(&mut rt, "log/query");
    support::type_text(&mut rt, "door");
    support::press(&mut rt, Key::Enter);
    let first = selected(&rt);
    for name in [messages().log_next, messages().log_copy] {
        let at = helpers::role_rect(&rt, "button", &name);
        helpers::tab_into(&mut rt, at);
        support::press(&mut rt, Key::Enter);
        assert_ne!(selected(&rt), first, "{name}");
    }
    assert!(rt.take_copy_request().is_some());
    let at = helpers::role_rect(&rt, "button", &messages().log_close);
    helpers::tab_into(&mut rt, at);
    support::press(&mut rt, Key::Text(" ".to_owned()));
    assert_eq!(rt.state.log.selected(), None);
}
