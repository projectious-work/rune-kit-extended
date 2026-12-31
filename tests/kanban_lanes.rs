//! The lanes of the Kanban board (`kanban-board@v2`), without a window, along journey J5.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "patterns")]

use std::path::Path;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::patterns::{
    Board, BoardCard, BoardColumn, BoardEvent, BoardLane, BoardProposal, BoardState, KanbanBoard,
    Place,
};
use serde_json::Value;

const SIZE: (f32, f32) = (900.0, 620.0);
const PIXELS: (u32, u32) = (900, 620);

struct App {
    board: BoardState,
    events: Vec<BoardEvent>,
    closed: Vec<Id>,
    dark: bool,
    width: f32,
}

fn page(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark);
    let board = KanbanBoard::new(|a: &App| &a.board, |a: &mut App| &mut a.board)
        .editable(true)
        .closed(app.closed.clone())
        .on_event(|a: &mut App, event, _| a.events.push(event))
        .build(app, &kit);
    col().size(SIZE.0, SIZE.1).fill(kit.c.page).child(
        col()
            .w(app.width)
            .grow(1.0)
            .min_h(0.0)
            .padding(16.0)
            .child(board),
    )
}

fn columns() -> Vec<BoardColumn> {
    vec![
        BoardColumn::new("todo", "To do"),
        BoardColumn::new("doing", "Doing").limit(2),
        BoardColumn::new("done", "Done"),
    ]
}

fn lanes() -> Vec<BoardLane> {
    vec![
        BoardLane::new("web", "Web"),
        BoardLane::new("app", "Mobile app"),
        BoardLane::new("ops", "Operations"),
    ]
}

/// The lane "Mobile app" has no card in "Doing".
fn cards() -> Vec<BoardCard> {
    let card = |id: &str, column: &str, lane: &str| {
        BoardCard::new(id, column, format!("Task {id}")).lane(lane)
    };
    vec![
        card("a", "todo", "web").assignee("Sam").due("Friday"),
        card("b", "todo", "web").labels(["docs"]),
        card("c", "doing", "web"),
        card("d", "todo", "app"),
        card("e", "done", "app"),
        card("f", "doing", "ops"),
        card("g", "doing", "ops").assignee("Alex"),
    ]
}

fn app() -> App {
    let mut board = BoardState::new("kb");
    board.set_board(Board::with_lanes(columns(), lanes(), cards()).unwrap());
    App {
        board,
        events: Vec::new(),
        closed: Vec::new(),
        dark: false,
        width: SIZE.0,
    }
}

fn run(app: App) -> Runtime<App> {
    let mut rt = Runtime::new(app, page, SIZE, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn start() -> Runtime<App> {
    run(app())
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

fn place(column: &str, lane: &str, before: Option<&str>) -> Place {
    Place {
        column: id(column),
        lane: Some(id(lane)),
        before: before.map(id),
    }
}

fn events(rt: &mut Runtime<App>) -> Vec<BoardEvent> {
    std::mem::take(&mut rt.state.events)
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

/// Presses keys and says which cards were selected.
fn path(rt: &mut Runtime<App>, keys: &[Key]) -> String {
    events(rt);
    for key in keys {
        press(rt, key.clone());
    }
    let selected = events(rt).into_iter().map(|event| match event {
        BoardEvent::CurrentChanged(card) => card.as_str().to_owned(),
        other => panic!("{other:?}"),
    });
    selected.collect()
}

fn on(card: &str) -> Runtime<App> {
    let mut rt = start();
    focus(&mut rt);
    rt.state.board.select(&id(card));
    settle(&mut rt);
    rt
}

#[test]
fn kan050_a_card_names_a_lane_of_the_board() {
    let lost = vec![BoardCard::new("a", "todo", "A").lane("nowhere")];
    assert!(Board::with_lanes(columns(), lanes(), lost).is_err());
    let none = vec![BoardCard::new("a", "todo", "A")];
    assert!(Board::with_lanes(columns(), lanes(), none.clone()).is_err());
    assert!(Board::with_lanes(columns(), Vec::new(), none).is_ok());
    let twice = vec![BoardLane::new("web", "Web"), BoardLane::new("web", "Web")];
    assert!(Board::with_lanes(columns(), twice, Vec::new()).is_err());
    // A board without lanes takes the same cards.
    let board = Board::new(columns(), cards()).unwrap();
    assert!(board.lanes().is_empty());
    assert!(board.lane_of(&id("a")).is_none());
}

#[test]
fn kan051_lanes_cards_and_limits_are_said() {
    let mut rt = start();
    let buttons = names(&mut rt, "button");
    for lane in ["Web, 3 cards", "Mobile app, 2 cards", "Operations, 2 cards"] {
        assert!(buttons.iter().any(|b| b == lane), "{lane} in {buttons:?}");
    }
    let options = names(&mut rt, "list-box-option");
    assert!(
        options.contains(&"Task a, To do in Web".to_owned()),
        "{options:?}"
    );
    let summary = rt.accessibility_json().to_string();
    assert!(
        summary.contains("Cards: 7, columns: 3, lanes: 3"),
        "{summary}"
    );
}

#[test]
fn kan052_arrows_go_through_the_lanes_of_a_column() {
    let mut rt = on("a");
    // Down through "To do": Web, Mobile app, and no card there in Operations.
    let down = [Key::Down, Key::Down, Key::Down];
    assert_eq!(path(&mut rt, &down), "bd");
    assert_eq!(path(&mut rt, &[Key::Up, Key::Up]), "ba");
    // Sideways it stays in the lane, and passes a column without cards.
    assert_eq!(path(&mut rt, &[Key::Right]), "c");
    assert_eq!(path(&mut rt, &[Key::PageDown, Key::PageUp]), "fc");
    let mut rt = on("d");
    assert_eq!(path(&mut rt, &[Key::Right, Key::Left]), "ed");
}

#[test]
fn kan053_a_held_card_moves_to_another_lane_by_keys() {
    let mut rt = on("a");
    space(&mut rt);
    press(&mut rt, Key::PageDown);
    assert!(said(&mut rt).contains("Task a: To do in Mobile app, position 1 of 2"));
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Down);
    space(&mut rt);
    let proposal = proposed(&events(&mut rt));
    // From an empty cell on down to the first place of the next lane.
    assert_eq!(proposal.change.to, place("doing", "ops", Some("f")));
    assert_eq!(proposal.change.from, place("todo", "web", Some("b")));
    // The host applies it, and its inverse brings the card back.
    let before = rt.state.board.board().clone();
    let after = before.applied(&proposal.change).unwrap();
    assert_eq!(after.lane_of(&id("a")).unwrap().id, id("ops"));
    let back = after.applied(&proposal.change.inverse()).unwrap();
    assert_eq!(back.lane_of(&id("a")).unwrap().id, id("web"));
    let first = back.cards_in(&id("todo")).next().unwrap();
    assert_eq!(first.id, id("a"));
}

#[test]
fn kan053_buttons_move_a_card_between_lanes() {
    let mut rt = on("c");
    for button in ["move", "lane-down", "lane-down", "lane-up", "drop"] {
        click(&mut rt, &format!("kb/toolbar/{button}"));
    }
    let proposal = proposed(&events(&mut rt));
    assert_eq!(proposal.change.to, place("doing", "app", None));
}

#[test]
fn kan053_a_drag_reaches_an_empty_cell_of_another_lane() {
    let mut rt = start();
    let from = center(&rt, "kb/card/c");
    // "Doing" of Mobile app lies beside its card in "To do".
    let to = [from[0], center(&rt, "kb/card/d")[1]];
    drag(&mut rt, from, to);
    let proposal = proposed(&events(&mut rt));
    assert_eq!(proposal.change.to, place("doing", "app", None));
}

#[test]
fn kan062_a_closed_column_takes_no_card_in_any_lane() {
    let mut rt = on("c");
    rt.state.closed = vec![id("doing")];
    settle(&mut rt);
    let from = center(&rt, "kb/card/c");
    let to = [from[0], center(&rt, "kb/card/d")[1]];
    // The column that the card is in stays open for it, so it changes the lane there.
    drag(&mut rt, from, to);
    let proposal = proposed(&events(&mut rt));
    assert_eq!(proposal.change.to, place("doing", "app", None));
    let from = center(&rt, "kb/card/a");
    let over = [center(&rt, "kb/card/c")[0], from[1]];
    pointer_to(&mut rt, from, over);
    let [x, y, w, h] = rect(&rt, "kb/held");
    assert!((x + w / 2.0 - over[0]).abs() < 1.0 && (y + h / 2.0 - over[1]).abs() < 1.0);
    rt.pointer_up(over[0], over[1]);
    settle(&mut rt);
    assert_eq!(events(&mut rt), []);
    let said = names(&mut rt, "alert");
    assert!(said[0].ends_with(": Doing takes no cards"), "{said:?}");
    // By keys the card goes past it.
    rt.state.board.select(&id("a"));
    space(&mut rt);
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.board.holding().unwrap().to.column, id("done"));
}

#[test]
fn kan055_a_folded_lane_hides_its_cards_and_is_passed_by() {
    let mut rt = start();
    click(&mut rt, "kb/fold/app");
    let folded = BoardEvent::LaneFolded {
        lane: id("app"),
        folded: true,
    };
    assert_eq!(events(&mut rt), [folded]);
    assert!(rt.find("kb/card/d").is_none());
    assert!(rt.find("kb/card/f").is_some());
    focus(&mut rt);
    rt.state.board.select(&id("b"));
    settle(&mut rt);
    assert_eq!(path(&mut rt, &[Key::Down]), "");
    // A held card passes it by too.
    space(&mut rt);
    press(&mut rt, Key::PageDown);
    assert!(!rt.state.board.set_lane_folded(&id("web"), true));
    space(&mut rt);
    let to = proposed(&events(&mut rt)).change.to;
    assert_eq!(to, place("todo", "ops", None));
    // A card that the host selects is shown.
    assert!(rt.state.board.select(&id("d")));
    settle(&mut rt);
    assert!(!rt.state.board.is_lane_folded(&id("app")));
    assert!(rt.find("kb/card/d").is_some());
}

#[test]
fn kan054_only_the_lines_in_view_are_built() {
    let many: Vec<BoardLane> = (0..200)
        .map(|n| BoardLane::new(format!("l{n}"), format!("Lane {n}")))
        .collect();
    let cards = (0..10_000).map(|n| {
        let card = BoardCard::new(format!("c{n}"), "todo", format!("Card {n}"));
        card.lane(format!("l{}", n / 50))
    });
    let mut app = app();
    let board = Board::with_lanes(columns(), many, cards.collect()).unwrap();
    app.board.set_board(board);
    let mut rt = run(app);
    let built = names(&mut rt, "list-box-option").len();
    assert!((1..60).contains(&built), "{built}");
    focus(&mut rt);
    rt.state.board.select(&id("c9999"));
    // A key brings the end of the last lane into view.
    press(&mut rt, Key::Up);
    rest(&mut rt);
    assert_eq!(rt.state.board.selected(), Some(&id("c9998")));
    let [_, y, _, h] = rect(&rt, "kb/card/c9998");
    assert!(y >= 0.0 && y + h <= SIZE.1, "{y} {h}");
}

#[test]
fn kan032_a_held_card_whose_lane_goes_is_dropped() {
    let mut rt = on("a");
    space(&mut rt);
    press(&mut rt, Key::PageDown);
    let rest = cards().into_iter().filter(|c| c.lane != Some(id("app")));
    let two = vec![
        BoardLane::new("web", "Web"),
        BoardLane::new("ops", "Operations"),
    ];
    let board = Board::with_lanes(columns(), two, rest.collect()).unwrap();
    rt.state.board.set_board(board);
    settle(&mut rt);
    assert!(rt.state.board.holding().is_none());
    assert_eq!(names(&mut rt, "alert").len(), 1);
}

#[test]
fn kan056_the_heading_of_a_lane_stays_when_a_narrow_board_scrolls() {
    let mut app = app();
    app.width = 390.0;
    let mut rt = run(app);
    focus(&mut rt);
    rt.state.board.select(&id("e"));
    press(&mut rt, Key::Left);
    press(&mut rt, Key::Right);
    rest(&mut rt);
    let [left, _, width, _] = rect(&rt, "kb/card/e");
    assert!(left >= 0.0 && left + width <= 390.0, "{left} {width}");
    let [left, _, _, _] = rect(&rt, "kb/fold/app");
    assert!((0.0..40.0).contains(&left), "{left}");
}

#[test]
fn pictures() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/kanban-lanes");
    for (name, dark, width) in [
        ("light", false, SIZE.0),
        ("dark", true, SIZE.0),
        ("narrow", false, 390.0),
    ] {
        let mut app = app();
        (app.dark, app.width) = (dark, width);
        let mut rt = run(app);
        focus(&mut rt);
        rt.state.board.select(&id("c"));
        settle(&mut rt);
        space(&mut rt);
        press(&mut rt, Key::PageDown);
        rest(&mut rt);
        save(&folder, &format!("{name}.png"), &picture(&mut rt));
        press(&mut rt, Key::Escape);
        rt.state.closed = vec![id("done")];
        settle(&mut rt);
        let from = center(&rt, "kb/card/a");
        pointer_to(&mut rt, from, [from[0] + 260.0, from[1] + 30.0]);
        rest(&mut rt);
        save(&folder, &format!("drag-{name}.png"), &picture(&mut rt));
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

#[test]
fn kan055_a_card_of_a_folded_lane_is_not_picked_up() {
    let mut rt = start();
    focus(&mut rt);
    rt.state.board.select(&id("a"));
    settle(&mut rt);
    assert!(rt.state.board.set_lane_folded(&id("web"), true));
    settle(&mut rt);
    said(&mut rt);
    space(&mut rt);
    assert!(rt.state.board.holding().is_none());
    assert!(!said(&mut rt).contains("Picked up"));
    press(&mut rt, Key::Down);
    assert!(rt.state.board.proposals().is_empty());
}
