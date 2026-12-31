//! The Kanban board (`kanban-board@v2`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "patterns")]

use std::path::Path;

use rune_kit_extended::model::base::{Applied, Id};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, TouchPhase, col, text};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::patterns::{
    Board, BoardCard, BoardColumn, BoardEvent, BoardProposal, BoardState, KanbanBoard, Place,
};
use serde_json::Value;

const SIZE: (f32, f32) = (900.0, 560.0);
const PIXELS: (u32, u32) = (900, 560);

/// The host: the board's state, what it locks and what it heard.
struct App {
    board: BoardState,
    events: Vec<BoardEvent>,
    locked: Vec<Id>,
    closed: Vec<Id>,
    editable: bool,
    dark: bool,
    width: f32,
}

/// The board as part of a page, below a heading.
fn page(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark);
    let board = KanbanBoard::new(|a: &App| &a.board, |a: &mut App| &mut a.board)
        .editable(app.editable)
        .locked(app.locked.clone())
        .closed(app.closed.clone())
        .on_event(|a: &mut App, event, _| a.events.push(event))
        .build(app, &kit);
    col()
        .size(SIZE.0, SIZE.1)
        .fill(kit.c.page)
        .padding(16.0)
        .gap(8.0)
        .child(text("Sprint 12").color(kit.c.text_base).key("heading"))
        .child(col().w(app.width).grow(1.0).min_h(0.0).child(board))
}

fn columns() -> Vec<BoardColumn> {
    vec![
        BoardColumn::new("todo", "To do"),
        BoardColumn::new("doing", "Doing").limit(2),
        BoardColumn::new("done", "Done"),
    ]
}

fn cards() -> Vec<BoardCard> {
    vec![
        BoardCard::new("a", "todo", "Write the guide")
            .assignee("Sam")
            .due("Friday")
            .labels(["docs", "v1"]),
        BoardCard::new(
            "b",
            "todo",
            "A very long title that goes on and on, far past the two lines that a card has for it, and then some",
        ),
        BoardCard::new("c", "todo", "Fix the login"),
        BoardCard::new("d", "doing", "Export as CSV").assignee("Alex"),
        BoardCard::new("e", "doing", "Search").labels(["search"]),
    ]
}

fn app_with(columns: Vec<BoardColumn>, cards: Vec<BoardCard>) -> App {
    let mut board = BoardState::new("kb");
    board.set_board(Board::new(columns, cards).unwrap());
    App {
        board,
        events: Vec::new(),
        locked: Vec::new(),
        closed: Vec::new(),
        editable: true,
        dark: false,
        width: SIZE.0 - 32.0,
    }
}

fn run(app: App) -> Runtime<App> {
    let mut rt = Runtime::new(app, page, SIZE, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn start() -> Runtime<App> {
    run(app_with(columns(), cards()))
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..4 {
        rt.frame(1.0 / 60.0);
    }
}

fn press(rt: &mut Runtime<App>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(rt);
}

fn space(rt: &mut Runtime<App>) {
    press(rt, Key::Text(" ".into()));
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

/// Gives the board the focus, by Tab as a user does.
fn focus(rt: &mut Runtime<App>) {
    for _ in 0..8 {
        press(rt, Key::Tab);
        let mut focused = rt.elements().into_iter().filter(|e| e.focused);
        if focused.any(|e| e.key.as_deref() == Some("kb/board")) {
            return;
        }
    }
    panic!("the board is no tab stop");
}

fn id(text: &str) -> Id {
    Id::new(text)
}

fn place(column: &str, before: Option<&str>) -> Place {
    Place {
        column: id(column),
        lane: None,
        before: before.map(id),
    }
}

fn events(rt: &mut Runtime<App>) -> Vec<BoardEvent> {
    std::mem::take(&mut rt.state.events)
}

fn current(card: &str) -> BoardEvent {
    BoardEvent::CurrentChanged(id(card))
}

fn proposed(events: &[BoardEvent]) -> BoardProposal {
    match events {
        [BoardEvent::Proposed(proposal)] => proposal.clone(),
        other => panic!("not one proposal: {other:?}"),
    }
}

fn said(rt: &mut Runtime<App>) -> String {
    let all = rt.take_announcements();
    format!("{all:?}")
}

fn walk<'a>(node: &'a Value, out: &mut Vec<&'a Value>) {
    out.push(node);
    for child in node["children"].as_array().into_iter().flatten() {
        walk(child, out);
    }
}

/// The names of the nodes of a role.
fn names(rt: &mut Runtime<App>, role: &str) -> Vec<String> {
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    let mut all = Vec::new();
    walk(&tree, &mut all);
    let of_role = all.into_iter().filter(|n| n["role"] == role);
    of_role
        .map(|n| n["name"].as_str().unwrap_or_default().to_owned())
        .collect()
}

fn order(rt: &Runtime<App>, column: &str) -> String {
    let board = rt.state.board.board();
    board.cards_in(&id(column)).map(|c| c.id.as_str()).collect()
}

fn rect(rt: &Runtime<App>, key: &str) -> [f32; 4] {
    rt.presented(key).unwrap_or_else(|| panic!("no {key}")).0
}

fn center(rt: &Runtime<App>, key: &str) -> [f32; 2] {
    let [x, y, w, h] = rect(rt, key);
    [x + w / 2.0, y + h / 2.0]
}

fn pointer_to(rt: &mut Runtime<App>, from: [f32; 2], to: [f32; 2]) {
    rt.pointer_down(from[0], from[1]);
    settle(rt);
    rt.pointer_move((from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0);
    settle(rt);
    rt.pointer_move(to[0], to[1]);
    settle(rt);
}

fn drag(rt: &mut Runtime<App>, from: [f32; 2], to: [f32; 2]) {
    pointer_to(rt, from, to);
    rt.pointer_up(to[0], to[1]);
    settle(rt);
}

// --- J1: reading ---

#[test]
fn kan010_the_tree_says_columns_counts_and_cards() {
    let mut rt = start();
    assert_eq!(
        names(&mut rt, "list-box"),
        [
            "To do, 3 cards",
            "Doing, 2 of 2, at the limit",
            "Done, 0 cards"
        ]
    );
    assert_eq!(names(&mut rt, "list-box-option").len(), 5);
    let tree = rt.accessibility_json().to_string();
    assert!(tree.contains("Sam · Due Friday, docs, v1"), "{tree}");
    assert!(tree.contains("Cards: 5, columns: 3"), "{tree}");
    assert!(tree.contains("No cards"), "{tree}");
    // The long title stays whole.
    assert!(tree.contains("and then some"));
}

#[test]
fn kan011_a_board_without_columns_says_so() {
    let mut rt = run(app_with(Vec::new(), Vec::new()));
    assert!(names(&mut rt, "status").contains(&"No columns".to_owned()));
}

#[test]
fn kan012_a_narrow_board_scrolls_sideways_to_the_selection() {
    let columns: Vec<_> = (0..6)
        .map(|n| BoardColumn::new(format!("c{n}"), format!("Column {n}")))
        .collect();
    let cards =
        (0..6).map(|n| BoardCard::new(format!("k{n}"), format!("c{n}"), format!("Card {n}")));
    let mut rt = run(app_with(columns, cards.collect()));
    focus(&mut rt);
    for _ in 0..6 {
        press(&mut rt, Key::Right);
    }
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
    assert_eq!(rt.state.board.selected(), Some(&id("k5")));
    let [x, _, w, _] = rect(&rt, "kb/card/k5");
    assert!(x >= 0.0 && x + w <= SIZE.0, "{x} {w}");
}

#[test]
fn kan013_built_cards_depend_on_what_is_visible() {
    let many = |per_column: usize| {
        let columns: Vec<_> = (0..6)
            .map(|n| BoardColumn::new(format!("c{n}"), format!("Column {n}")))
            .collect();
        let cards = (0..6 * per_column)
            .map(|n| BoardCard::new(format!("k{n}"), format!("c{}", n % 6), format!("Card {n}")));
        let mut rt = run(app_with(columns, cards.collect()));
        names(&mut rt, "list-box-option").len()
    };
    let (small, large) = (many(10), many(834));
    assert!(large > 0 && large <= small, "{small} {large}");
}

#[test]
fn kan013_the_end_of_a_long_column_is_reached_by_keys() {
    let cards = (0..2000).map(|n| BoardCard::new(format!("k{n}"), "todo", format!("Card {n}")));
    let mut rt = run(app_with(columns(), cards.collect()));
    focus(&mut rt);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::End);
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
    assert_eq!(rt.state.board.selected(), Some(&id("k1999")));
    let [_, y, _, h] = rect(&rt, "kb/card/k1999");
    assert!(y >= 0.0 && y + h <= SIZE.1, "{y} {h}");
}

#[test]
fn kan012_in_a_narrow_part_of_a_page_the_selection_comes_into_view() {
    let mut app = app_with(columns(), cards());
    app.width = 420.0;
    let mut rt = run(app);
    focus(&mut rt);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Right);
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
    let [x, _, w, _] = rect(&rt, "kb/card/d");
    let [left, _, width, _] = rect(&rt, "kb/board");
    assert!(
        x >= left && x + w <= left + width,
        "{x} {w} in {left} {width}"
    );
}

// --- J2: by keyboard ---

#[test]
fn kan020_arrows_select_by_identity() {
    let mut rt = start();
    focus(&mut rt);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Right);
    assert_eq!(events(&mut rt), [current("a"), current("b"), current("e")]);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Right);
    assert_eq!(
        events(&mut rt),
        [],
        "the end of the column and no card further right"
    );
    // The host inserts a card above: the selection stays with the card.
    let mut more = cards();
    more.insert(3, BoardCard::new("new", "doing", "New"));
    rt.state
        .board
        .set_board(Board::new(columns(), more).unwrap());
    settle(&mut rt);
    assert_eq!(rt.state.board.selected(), Some(&id("e")));
}

#[test]
fn kan024_a_move_by_keys_is_one_proposal() {
    let mut rt = start();
    focus(&mut rt);
    press(&mut rt, Key::Down);
    events(&mut rt);
    press(&mut rt, Key::Enter);
    assert!(said(&mut rt).contains("Picked up Write the guide: To do, position 1 of 3"));
    press(&mut rt, Key::Right);
    assert!(said(&mut rt).contains("Write the guide: Doing, position 1 of 3"));
    press(&mut rt, Key::Down);
    // The target column says that it would be over its limit.
    assert_eq!(
        names(&mut rt, "list-box")[1],
        "Doing, 3 of 2, over the limit"
    );
    press(&mut rt, Key::Enter);
    let proposal = proposed(&events(&mut rt));
    assert_eq!(proposal.change.card, id("a"));
    assert_eq!(proposal.change.from, place("todo", Some("b")));
    assert_eq!(proposal.change.to, place("doing", Some("e")));
    assert!(said(&mut rt).contains("Proposed, waiting"));
    // The view changes nothing; the card says that it waits.
    assert_eq!(order(&rt, "todo"), "abc");
    assert!(
        rt.accessibility_json()
            .to_string()
            .contains("Waiting: to Doing")
    );
    // It cannot be picked up again until the answer.
    press(&mut rt, Key::Enter);
    assert_eq!(
        names(&mut rt, "alert"),
        ["Write the guide waits for an answer"]
    );
    assert_eq!(rt.state.board.accept(proposal.number), Applied::Accepted);
    assert_eq!(rt.state.board.accept(proposal.number), Applied::Stale);
    let next = rt.state.board.board().applied(&proposal.change).unwrap();
    rt.state.board.set_board(next);
    settle(&mut rt);
    assert_eq!(order(&rt, "doing"), "dae");
    assert_eq!(rt.state.board.selected(), Some(&id("a")));
    assert_eq!(events(&mut rt), []);
}

#[test]
fn kan024_no_event_for_the_same_place_or_escape() {
    let mut rt = start();
    focus(&mut rt);
    press(&mut rt, Key::Down);
    events(&mut rt);
    space(&mut rt);
    space(&mut rt);
    assert_eq!(events(&mut rt), []);
    press(&mut rt, Key::Text("m".into()));
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Escape);
    assert!(said(&mut rt).contains("Cancelled"));
    assert_eq!(events(&mut rt), []);
    assert!(rt.state.board.holding().is_none());
    assert!(rt.state.board.proposals().is_empty());
    // An empty column takes a card.
    space(&mut rt);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::End);
    space(&mut rt);
    assert_eq!(proposed(&events(&mut rt)).change.to, place("done", None));
}

#[test]
fn kan031_a_refusal_shows_the_reason_until_dismissed() {
    let mut rt = start();
    focus(&mut rt);
    for key in [Key::Down, Key::Enter, Key::Right, Key::Enter] {
        press(&mut rt, key);
    }
    let number = rt.state.board.proposals()[0].number;
    assert_eq!(rt.state.board.reject(number, "no room"), Applied::Accepted);
    assert_eq!(rt.state.board.reject(number, "no room"), Applied::Stale);
    settle(&mut rt);
    assert_eq!(
        names(&mut rt, "alert"),
        ["Not moved, Write the guide: no room"]
    );
    click(&mut rt, "kb/notice/dismiss");
    assert!(names(&mut rt, "alert").is_empty());
}

#[test]
fn kan021_locked_cards_and_a_read_only_board() {
    let mut app = app_with(columns(), cards());
    app.locked = vec![id("a")];
    let mut rt = run(app);
    focus(&mut rt);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    assert_eq!(names(&mut rt, "alert"), ["Write the guide is locked"]);
    assert!(rt.state.board.holding().is_none());
    press(&mut rt, Key::Escape);
    assert!(names(&mut rt, "alert").is_empty());
    events(&mut rt);
    rt.state.editable = false;
    settle(&mut rt);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Text("m".into()));
    assert!(rt.state.board.holding().is_none());
    assert_eq!(events(&mut rt), [current("b")]);
    assert!(names(&mut rt, "toolbar").is_empty());
}

#[test]
fn kan021_a_card_locked_while_it_is_held_stays() {
    let mut rt = start();
    focus(&mut rt);
    for key in [Key::Down, Key::Enter, Key::Right] {
        press(&mut rt, key);
    }
    events(&mut rt);
    rt.state.locked = vec![id("a")];
    settle(&mut rt);
    press(&mut rt, Key::Enter);
    assert_eq!(events(&mut rt), []);
    assert!(rt.state.board.holding().is_none());
    assert_eq!(names(&mut rt, "alert"), ["Write the guide is locked"]);
}

#[test]
fn kan022_buttons_move_without_a_drag() {
    let mut rt = start();
    focus(&mut rt);
    press(&mut rt, Key::Down);
    events(&mut rt);
    for button in ["move", "right", "down", "down", "up", "drop"] {
        click(&mut rt, &format!("kb/toolbar/{button}"));
    }
    let proposal = proposed(&events(&mut rt));
    assert_eq!(proposal.change.to, place("doing", Some("e")));
    press(&mut rt, Key::Down);
    assert_eq!(
        rt.state.board.selected(),
        Some(&id("b")),
        "the board keeps the focus"
    );
    click(&mut rt, "kb/toolbar/move");
    click(&mut rt, "kb/toolbar/cancel");
    assert!(rt.state.board.holding().is_none());
}

// --- J3: by pointer ---

#[test]
fn kan020_a_click_selects_once() {
    let mut rt = start();
    let at = center(&rt, "kb/card/c");
    drag(&mut rt, at, at);
    assert_eq!(events(&mut rt), [current("c")]);
    drag(&mut rt, at, at);
    assert_eq!(events(&mut rt), []);
    press(&mut rt, Key::Up);
    assert_eq!(rt.state.board.selected(), Some(&id("b")));
}

#[test]
fn kan022_a_drag_proposes_the_place_between_two_cards() {
    let mut rt = start();
    let from = center(&rt, "kb/card/a");
    let [x, y, w, h] = rect(&rt, "kb/card/e");
    let to = [x + w / 2.0, y + h / 4.0];
    pointer_to(&mut rt, from, to);
    assert_eq!(
        rt.state.board.holding().unwrap().to,
        place("doing", Some("e"))
    );
    assert_eq!(
        names(&mut rt, "list-box")[1],
        "Doing, 3 of 2, over the limit"
    );
    assert_eq!(events(&mut rt), [], "nothing while the pointer moves");
    rt.pointer_up(to[0], to[1]);
    settle(&mut rt);
    let proposal = proposed(&events(&mut rt));
    assert_eq!(proposal.change.from, place("todo", Some("b")));
    assert_eq!(proposal.change.to, place("doing", Some("e")));
    assert_eq!(rt.state.board.selected(), Some(&id("a")));
}

#[test]
fn kan022_below_the_cards_is_the_end() {
    let mut rt = start();
    let from = center(&rt, "kb/card/b");
    let done = center(&rt, "kb/column/done");
    drag(&mut rt, from, done);
    assert_eq!(proposed(&events(&mut rt)).change.to, place("done", None));
}

#[test]
fn kan024_escape_and_a_drop_outside_report_nothing() {
    let mut rt = start();
    let from = center(&rt, "kb/card/a");
    let done = center(&rt, "kb/column/done");
    pointer_to(&mut rt, from, done);
    press(&mut rt, Key::Escape);
    rt.pointer_up(done[0], done[1]);
    settle(&mut rt);
    assert_eq!(events(&mut rt), []);
    assert!(rt.state.board.holding().is_none());
    drag(&mut rt, from, [from[0], 2.0]);
    assert_eq!(events(&mut rt), []);
    assert!(rt.state.board.holding().is_none());
    // A drop where the card is changes nothing.
    drag(&mut rt, from, [from[0] + 8.0, from[1]]);
    assert_eq!(events(&mut rt), []);
}

#[test]
fn kan022_the_pointer_finds_cards_in_scrolled_parts() {
    let cards = (0..200).map(|n| BoardCard::new(format!("k{n}"), "todo", format!("Card {n}")));
    let mut app = app_with(columns(), cards.collect());
    app.width = 420.0;
    let mut rt = run(app);
    focus(&mut rt);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::End);
    rest(&mut rt);
    events(&mut rt);
    let at = center(&rt, "kb/card/k197");
    drag(&mut rt, at, at);
    assert_eq!(events(&mut rt), [current("k197")]);
    // To the edge of the narrow board: it scrolls sideways, and the card lands where it shows.
    let [left, _, width, _] = rect(&rt, "kb/board");
    let edge = [left + width - 4.0, at[1]];
    pointer_to(&mut rt, at, edge);
    for n in 0..20 {
        rt.pointer_move(edge[0] - (n % 2) as f32, edge[1]);
        settle(&mut rt);
    }
    rest(&mut rt);
    let done = center(&rt, "kb/column/done");
    assert!(done[0] < left + width, "not scrolled: {done:?}");
    rt.pointer_move(done[0], done[1]);
    settle(&mut rt);
    rt.pointer_up(done[0], done[1]);
    settle(&mut rt);
    let proposal = proposed(&events(&mut rt));
    assert_eq!(proposal.change.card, id("k197"));
    assert_eq!(proposal.change.to, place("done", None));
}

/// A board whose last column takes no cards.
fn closed() -> Runtime<App> {
    let mut app = app_with(columns(), cards());
    app.closed = vec![id("done")];
    run(app)
}

#[test]
fn kan060_the_dragged_card_floats_where_the_pointer_took_it() {
    let mut rt = start();
    let [x, y, w, h] = rect(&rt, "kb/card/a");
    let from = [x + 20.0, y + 30.0];
    rt.pointer_down(from[0], from[1]);
    settle(&mut rt);
    assert!(rt.find("kb/held").is_none(), "a press alone lifts nothing");
    for to in [
        [from[0] + 40.0, from[1] + 90.0],
        center(&rt, "kb/column/done"),
    ] {
        rt.pointer_move(to[0], to[1]);
        rest(&mut rt);
        let at = center(&rt, "kb/held");
        let wanted = [to[0] - 20.0 + w / 2.0, to[1] - 30.0 + h / 2.0];
        for n in 0..2 {
            assert!((at[n] - wanted[n]).abs() < 1.0, "{at:?} {wanted:?}");
        }
    }
    let cards = names(&mut rt, "list-box-option");
    let same = cards.iter().filter(|n| *n == "Write the guide").count();
    assert_eq!(same, 1, "it is said once: {cards:?}");
    press(&mut rt, Key::Escape);
    assert!(rt.find("kb/held").is_none());
}

#[test]
fn kan060_a_finger_that_rests_on_a_card_drags_it() {
    let mut rt = start();
    rt.set_touch_controls(true);
    settle(&mut rt);
    let (from, to) = (center(&rt, "kb/card/a"), center(&rt, "kb/column/done"));
    rt.touch(1, TouchPhase::Started, from[0], from[1], 0.0);
    rest(&mut rt);
    for step in 1..=8 {
        let part = step as f32 / 8.0;
        let at = |n: usize| from[n] + part * (to[n] - from[n]);
        let time = 0.7 + 0.05 * f64::from(step);
        rt.touch(1, TouchPhase::Moved, at(0), at(1), time);
        settle(&mut rt);
    }
    assert!(rt.find("kb/held").is_some());
    rt.touch(1, TouchPhase::Ended, to[0], to[1], 1.3);
    settle(&mut rt);
    assert_eq!(proposed(&events(&mut rt)).change.to, place("done", None));
}

#[test]
fn kan061_the_cards_below_the_target_make_room() {
    let mut rt = start();
    let tops = |rt: &Runtime<App>| ["d", "e"].map(|c| rect(rt, &format!("kb/card/{c}"))[1]);
    let before = tops(&rt);
    let row = before[1] - before[0];
    let from = center(&rt, "kb/card/a");
    let [x, y, w, h] = rect(&rt, "kb/card/e");
    // Over the upper half of the second card: it moves down by a card.
    pointer_to(&mut rt, from, [x + w / 2.0, y + h / 4.0]);
    rest(&mut rt);
    assert_eq!(tops(&rt), [before[0], before[1] + row]);
    // Within the room and over the upper half of the card where it is now nothing changes.
    for at in [y + 0.9 * h, y + row + h / 4.0] {
        rt.pointer_move(x + w / 2.0, at);
        rest(&mut rt);
        let to = rt.state.board.holding().unwrap().to;
        assert_eq!(to, place("doing", Some("e")), "at {at}");
    }
    // Over its lower half the card goes behind it, and it is back at its place.
    rt.pointer_move(x + w / 2.0, y + row + 0.8 * h);
    rest(&mut rt);
    assert_eq!(rt.state.board.holding().unwrap().to, place("doing", None));
    assert_eq!(tops(&rt), before);
    press(&mut rt, Key::Escape);
    rest(&mut rt);
    assert_eq!(tops(&rt), before);
}

#[test]
fn kan060_a_card_of_a_read_only_board_does_not_float() {
    let mut app = app_with(columns(), cards());
    app.editable = false;
    let mut rt = run(app);
    let (from, to) = (center(&rt, "kb/card/a"), center(&rt, "kb/card/d"));
    pointer_to(&mut rt, from, to);
    assert!(rt.find("kb/held").is_none());
}

#[test]
fn kan062_a_drop_on_a_closed_column_proposes_nothing_and_says_why() {
    let mut rt = closed();
    assert!(names(&mut rt, "list-box")[2].ends_with(", Takes no cards"));
    let from = center(&rt, "kb/card/b");
    let done = center(&rt, "kb/column/done");
    pointer_to(&mut rt, from, done);
    // The card has no other target than its place.
    assert_eq!(
        rt.state.board.holding().unwrap().to,
        place("todo", Some("c"))
    );
    rt.pointer_up(done[0], done[1]);
    settle(&mut rt);
    assert_eq!(events(&mut rt), []);
    assert!(rt.state.board.holding().is_none());
    let said = names(&mut rt, "alert");
    assert!(
        said[0].starts_with("Not moved, A very long title"),
        "{said:?}"
    );
    assert!(said[0].ends_with(": Done takes no cards"), "{said:?}");
    // On the way over it to another column nothing is lost.
    let from = center(&rt, "kb/card/b");
    let doing = center(&rt, "kb/column/doing");
    pointer_to(&mut rt, from, done);
    rt.pointer_move(doing[0], doing[1]);
    settle(&mut rt);
    rt.pointer_up(doing[0], doing[1]);
    settle(&mut rt);
    assert_eq!(proposed(&events(&mut rt)).change.to.column, id("doing"));
}

#[test]
fn kan062_a_key_leaves_the_closed_column_under_the_pointer() {
    let mut rt = closed();
    let (from, done) = (center(&rt, "kb/card/a"), center(&rt, "kb/column/done"));
    pointer_to(&mut rt, from, done);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    assert_eq!(proposed(&events(&mut rt)).change.to.column, id("doing"));
}

#[test]
fn kan062_keys_and_buttons_pass_a_closed_column_by() {
    let mut rt = closed();
    rt.state.closed = vec![id("doing")];
    settle(&mut rt);
    click(&mut rt, "kb/card/a");
    click(&mut rt, "kb/toolbar/move");
    click(&mut rt, "kb/toolbar/right");
    assert_eq!(rt.state.board.holding().unwrap().to.column, id("done"));
    click(&mut rt, "kb/toolbar/left");
    assert_eq!(rt.state.board.holding().unwrap().to.column, id("todo"));
    rt.state.closed = vec![id("doing"), id("done")];
    settle(&mut rt);
    said(&mut rt);
    press(&mut rt, Key::Right);
    let heard = said(&mut rt);
    assert!(
        heard.contains("Not moved, Write the guide: Doing takes no cards"),
        "{heard}"
    );
    assert_eq!(rt.state.board.holding().unwrap().to.column, id("todo"));
}

#[test]
fn kan062_cards_leave_a_closed_column_and_change_their_order_in_it() {
    let mut rt = closed();
    rt.state.closed = vec![id("todo")];
    settle(&mut rt);
    let from = center(&rt, "kb/card/a");
    let below = center(&rt, "kb/card/c");
    drag(&mut rt, from, [below[0], below[1] + 20.0]);
    assert_eq!(proposed(&events(&mut rt)).change.to, place("todo", None));
    let from = center(&rt, "kb/card/b");
    let done = center(&rt, "kb/column/done");
    drag(&mut rt, from, done);
    assert_eq!(proposed(&events(&mut rt)).change.to, place("done", None));
}

#[test]
fn kan062_a_column_that_closes_while_a_card_is_held_takes_it_no_more() {
    let mut rt = start();
    click(&mut rt, "kb/card/a");
    click(&mut rt, "kb/toolbar/move");
    click(&mut rt, "kb/toolbar/right");
    events(&mut rt);
    rt.state.closed = vec![id("doing")];
    settle(&mut rt);
    click(&mut rt, "kb/toolbar/drop");
    assert_eq!(events(&mut rt), []);
    assert_eq!(
        names(&mut rt, "alert"),
        ["Not moved, Write the guide: Doing takes no cards"]
    );
}

// --- J4: late updates ---

fn during_a_drag(change: impl FnOnce(&mut Vec<BoardColumn>, &mut Vec<BoardCard>)) {
    let mut rt = start();
    let from = center(&rt, "kb/card/a");
    let [x, y, w, h] = rect(&rt, "kb/card/e");
    let to = [x + w / 2.0, y + h / 4.0];
    pointer_to(&mut rt, from, to);
    let (mut columns, mut cards) = (columns(), cards());
    change(&mut columns, &mut cards);
    rt.state
        .board
        .set_board(Board::new(columns, cards).unwrap());
    settle(&mut rt);
    rt.pointer_move(to[0], to[1] + 2.0);
    settle(&mut rt);
    rt.pointer_up(to[0], to[1] + 2.0);
    settle(&mut rt);
    assert_eq!(events(&mut rt), []);
    assert!(rt.state.board.holding().is_none());
    assert_eq!(
        names(&mut rt, "alert"),
        ["The board changed; the move was cancelled"]
    );
}

#[test]
fn kan032_the_held_card_is_deleted() {
    during_a_drag(|_, cards| cards.retain(|c| c.id != id("a")));
}

#[test]
fn kan032_the_held_card_is_moved_by_the_host() {
    during_a_drag(|_, cards| cards[0].column = id("done"));
}

#[test]
fn kan032_the_target_column_is_removed() {
    during_a_drag(|columns, cards| {
        columns.retain(|c| c.id != id("doing"));
        cards.retain(|c| c.column != id("doing"));
    });
}

#[test]
fn kan032_the_neighbor_of_the_target_leaves() {
    during_a_drag(|_, cards| cards.retain(|c| c.id != id("e")));
}

#[test]
fn kan032_a_proposal_of_a_deleted_card_is_dropped() {
    let mut rt = start();
    focus(&mut rt);
    for key in [Key::Down, Key::Enter, Key::Right, Key::Enter] {
        press(&mut rt, key);
    }
    let number = rt.state.board.proposals()[0].number;
    let rest = cards().split_off(1);
    rt.state
        .board
        .set_board(Board::new(columns(), rest).unwrap());
    settle(&mut rt);
    assert!(rt.state.board.proposals().is_empty());
    assert_eq!(rt.state.board.reject(number, "late"), Applied::Stale);
    assert_eq!(rt.state.board.selected(), None);
}

// --- Pictures ---

/// The board in light and dark, at rest, during a drag and narrow, into `target/gallery/kanban-board`.
#[test]
fn pictures() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/kanban-board");
    for (dark, mode) in [(false, "light"), (true, "dark")] {
        let mut app = app_with(columns(), cards());
        app.dark = dark;
        app.locked = vec![id("c")];
        app.closed = vec![id("done")];
        let mut rt = run(app);
        focus(&mut rt);
        press(&mut rt, Key::Down);
        rest(&mut rt);
        save(&folder, &format!("rest-{mode}.png"), &picture(&mut rt));
        let from = center(&rt, "kb/card/a");
        let [x, y, w, h] = rect(&rt, "kb/card/e");
        pointer_to(&mut rt, from, [x + w / 2.0, y + h / 4.0]);
        rest(&mut rt);
        save(&folder, &format!("drag-{mode}.png"), &picture(&mut rt));
        let done = center(&rt, "kb/column/done");
        rt.pointer_move(done[0], done[1]);
        rest(&mut rt);
        save(&folder, &format!("closed-{mode}.png"), &picture(&mut rt));
        rt.pointer_move(x + w / 2.0, y + h / 4.0);
        settle(&mut rt);
        rt.state.closed.clear();
        rt.pointer_up(x + w / 2.0, y + h / 4.0);
        settle(&mut rt);
        press(&mut rt, Key::Down);
        press(&mut rt, Key::Enter);
        press(&mut rt, Key::Right);
        press(&mut rt, Key::Right);
        rest(&mut rt);
        save(&folder, &format!("keys-{mode}.png"), &picture(&mut rt));
        press(&mut rt, Key::Enter);
        let number = rt.state.board.proposals()[0].number;
        let _ = rt.state.board.reject(number, "the sprint is closed");
        settle(&mut rt);
        rest(&mut rt);
        save(&folder, &format!("answers-{mode}.png"), &picture(&mut rt));
        rt.state.width = 420.0;
        settle(&mut rt);
        press(&mut rt, Key::Right);
        settle(&mut rt);
        rest(&mut rt);
        save(&folder, &format!("narrow-{mode}.png"), &picture(&mut rt));
    }
}

fn rest(rt: &mut Runtime<App>) {
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
}

fn picture(rt: &mut Runtime<App>) -> Vec<u8> {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        PIXELS,
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    // Without these nothing that scrolls is clipped.
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (PIXELS.0 * PIXELS.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, PIXELS.0, PIXELS.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    pixels
}

#[allow(clippy::disallowed_methods, reason = "a test writes its pictures")]
fn save(folder: &Path, name: &str, pixels: &[u8]) {
    let png = rune_kit_extended::rune::image::encode_png_rgba8(PIXELS.0, PIXELS.1, pixels);
    std::fs::create_dir_all(folder).unwrap();
    std::fs::write(folder.join(name), png.unwrap()).unwrap();
}
