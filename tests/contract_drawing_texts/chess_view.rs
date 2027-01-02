//! `chess-diagrams@v1`: the diagram, the board, the moves and the whole view.

use rune_kit::Kit;
use rune_kit_extended::model::chess::{
    ChessEnd, ChessKind, ChessMark, ChessMove, ChessPosition, ChessSide, ChessTint, Ply, Square,
};
use rune_kit_extended::model::time::Zone;
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime, col};
use rune_kit_extended::view::chess::{
    ChessBoard, ChessDiagram, ChessEvent, ChessMoves, ChessState, ChessView,
};
use rune_kit_extended::view::export::{
    ExportFailure, ExportFile, ExportFormat, ExportState, Exportable, Exporter,
};
use rune_kit_extended::view::messages::ChessMessages;
use rune_kit_extended::view::tokens::{ChessTokens, Design};
use serde_json::Value;

use crate::chess::{SAMPLE, at, game, main_sans, position};
use crate::support;
use crate::window::*;

const SIZE: (f32, f32) = (1_000.0, 800.0);

/// What of the component stands in the window.
#[derive(Clone, Copy, PartialEq)]
enum Show {
    Whole,
    Board,
    Moves,
}

struct Page {
    kit: Kit,
    chess: ChessState,
    show: Show,
    events: Vec<ChessEvent>,
    export: ExportState,
    files: Vec<Result<ExportFile, ExportFailure>>,
}

fn get(page: &Page) -> &ChessState {
    &page.chess
}

fn get_mut(page: &mut Page) -> &mut ChessState {
    &mut page.chess
}

fn view(page: &Page, _: &mut Cx<Page>) -> El {
    let mut layer = Vec::new();
    let exporter = Exporter::new(
        |page: &Page| &page.export,
        |page: &mut Page| &mut page.export,
    )
    .on_file(|page: &mut Page, file, _| page.files.push(file));
    let shown = match page.show {
        Show::Whole => {
            let view = ChessView::new(get, get_mut)
                .on_event(|page: &mut Page, event, _| page.events.push(event));
            exporter.attach(
                page,
                &page.kit,
                "export",
                get,
                view.build_in(page, &page.kit, &mut layer),
            )
        }
        Show::Board => ChessBoard::new(get, get_mut)
            .coordinates(false)
            .width(400.0)
            .build(page, &page.kit),
        Show::Moves => {
            let moves = ChessMoves::new(get, get_mut)
                .on_event(|page: &mut Page, event, _| page.events.push(event));
            moves.build(page, &page.kit)
        }
    };
    col()
        .w_full()
        .h_full()
        .child(shown)
        .children(layer)
        .children(exporter.layer(page))
}

fn open_with(kit: Kit, chess: ChessState, show: Show, size: (f32, f32)) -> Runtime<Page> {
    let page = Page {
        kit,
        chess,
        show,
        events: Vec::new(),
        export: ExportState::new("file"),
        files: Vec::new(),
    };
    let mut rt = Runtime::new(page, view, size, Env::new(false, 1.0));
    support::settle(&mut rt);
    rt
}

fn open(text: &str) -> Runtime<Page> {
    open_with(
        Kit::neutral(false),
        ChessState::new("c", game(text)),
        Show::Whole,
        SIZE,
    )
}

fn playing(text: &str) -> Runtime<Page> {
    let chess = ChessState::new("c", game(text)).plays(&[ChessSide::White, ChessSide::Black]);
    open_with(Kit::neutral(false), chess, Show::Whole, SIZE)
}

const BOTH: &str = "1. e4 e5 (1... c5 2. Nf3 d6) 2. Bc4 Nc6 *";

/// The cell of a square. Its name says the square (`CHD-051`).
#[track_caller]
fn cell(rt: &mut Runtime<Page>, square: &str) -> Value {
    let all = with_role(rt, "grid-cell");
    let words = |n: &&Value| {
        n["name"]
            .as_str()
            .unwrap_or("")
            .split(|c: char| !c.is_alphanumeric())
            .any(|w| w == square)
    };
    let found = all.iter().find(words);
    found
        .unwrap_or_else(|| panic!("no square {square} in {} cells", all.len()))
        .clone()
}

fn square_at(rt: &mut Runtime<Page>, square: &str) -> [f32; 4] {
    bounds(&cell(rt, square))
}

fn press_square(rt: &mut Runtime<Page>, square: &str) {
    let node = cell(rt, square);
    press_on(rt, &node);
}

fn here(rt: &Runtime<Page>) -> &ChessPosition {
    rt.state.chess.game().position(rt.state.chess.at())
}

fn piece(rt: &Runtime<Page>, square: &str) -> Option<(ChessSide, ChessKind)> {
    here(rt)
        .piece(at(square))
        .map(|piece| (piece.side, piece.kind))
}

fn says_any_case(text: &Value, words: &str) -> bool {
    text.as_str()
        .is_some_and(|text| text.to_lowercase().contains(&words.to_lowercase()))
}

/// Goes with the Tab key to the board or to the moves, whichever takes this key.
fn focus_part(rt: &mut Runtime<Page>, is_it: impl Fn(&Value) -> bool) {
    for _ in 0..60 {
        support::press(rt, Key::Tab);
        if focus_node(rt).is_some_and(|node| is_it(&node)) {
            return;
        }
    }
    panic!("the Tab key does not reach it");
}

fn is_board(node: &Value) -> bool {
    node["role"] == "grid" || node["role"] == "grid-cell"
}

/// Goes to a square with the arrow keys: to the corner first, as where the keys begin is open.
fn go_to_square(rt: &mut Runtime<Page>, square: &str) {
    let place = at(square);
    for (key, times) in [
        (Key::Left, 7),
        (Key::Down, 7),
        (Key::Right, place.file()),
        (Key::Up, place.rank()),
    ] {
        for _ in 0..times {
            support::press(rt, key.clone());
        }
    }
}

// --- The view as a whole ---

/// `CHD-020`, `CHD-033`, CJ1.1: the buttons go through the game.
#[test]
fn chd033_buttons_go_through_the_game() {
    let words = ChessMessages::default();
    let mut rt = open(BOTH);
    assert_eq!(rt.state.chess.at(), Ply::START);
    let line: Vec<Ply> = rt
        .state
        .chess
        .game()
        .main_line()
        .into_iter()
        .filter(|p| *p != Ply::START)
        .collect();
    for (name, place) in [
        (&words.next, line[0]),
        (&words.next, line[1]),
        (&words.previous, line[0]),
        (&words.last, line[3]),
        (&words.first, Ply::START),
    ] {
        let node = button(&mut rt, name);
        press_on(&mut rt, &node);
        assert_eq!(rt.state.chess.at(), place, "{name}");
        assert_eq!(rt.state.events.last(), Some(&ChessEvent::Shown(place)));
    }
}

/// `CHD-033`, `CHD-051`, CJ1.1: the arrow keys go through the game and into its side line, and each move is said.
#[test]
fn chd033_keys_go_through_the_moves() {
    let mut rt = open(BOTH);
    let first = rt
        .state
        .chess
        .game()
        .main_line()
        .into_iter()
        .find(|p| *p != Ply::START)
        .unwrap();
    let ways = rt.state.chess.game().after(first).to_vec();
    let last = rt.state.chess.game().last(Ply::START);
    // Of the two stops, the moves are the one that Right takes forward.
    for stop in stops(&mut rt) {
        rt.state.chess.go_to(Ply::START);
        support::settle(&mut rt);
        support::tab_to(&mut rt, &stop);
        support::press(&mut rt, Key::Right);
        if rt.state.chess.at() == first {
            break;
        }
    }
    assert_eq!(
        rt.state.chess.at(),
        first,
        "no stop takes the arrow keys through the game"
    );
    announced(&mut rt);
    support::press(&mut rt, Key::Right);
    assert_eq!(rt.state.chess.at(), ways[0]);
    assert!(announced(&mut rt).contains("e5"), "the shown move is said");
    support::press(&mut rt, Key::Down);
    assert_eq!(rt.state.chess.at(), ways[1], "Down goes to the side line");
    support::press(&mut rt, Key::Right);
    let knight = rt.state.chess.at();
    assert_eq!(rt.state.chess.game().san(knight), "Nf3");
    support::press(&mut rt, Key::Left);
    support::press(&mut rt, Key::Up);
    assert_eq!(rt.state.chess.at(), ways[0], "Up goes back");
    support::press(&mut rt, Key::End);
    assert_eq!(rt.state.chess.at(), last);
    support::press(&mut rt, Key::Home);
    assert_eq!(rt.state.chess.at(), Ply::START);
}

/// `CHD-033`: the board is one stop of the Tab key, and so are the moves.
#[test]
fn chd033_board_and_moves_are_one_stop_each() {
    let mut rt = playing(BOTH);
    let board = with_role(&mut rt, "grid");
    assert_eq!(board.len(), 1);
    let inside = |rt: &mut Runtime<Page>, area: [f32; 4]| {
        let all = stops(rt);
        let within = |key: &&String| {
            let (x, y) = center(support::rect(rt, key));
            x >= area[0] && x <= area[0] + area[2] && y >= area[1] && y <= area[1] + area[3]
        };
        all.iter().filter(within).count()
    };
    assert_eq!(inside(&mut rt, bounds(&board[0])), 1);
    let chess = ChessState::new("c", game(BOTH));
    let mut moves = open_with(Kit::neutral(false), chess, Show::Moves, SIZE);
    assert_eq!(stops(&mut moves).len(), 1);
}

/// The place in the window at which a press shows a move, somewhere on the line that holds it.
fn find_move(rt: &mut Runtime<Page>, san: &str) -> Option<(f32, f32)> {
    let all = support::nodes(rt);
    let holds = |n: &&Value| {
        ["name", "value"]
            .iter()
            .any(|f| n[*f].as_str().is_some_and(|s| s.contains(san)))
    };
    let lines: Vec<[f32; 4]> = all
        .iter()
        .filter(holds)
        .filter(|n| !is_board(n))
        .map(bounds)
        .collect();
    for [x, y, w, h] in lines.into_iter().rev() {
        for step in 0..(w / 8.0) as u16 + 1 {
            let place = (
                (x + 3.0 + f32::from(step) * 8.0).min(x + w - 1.0),
                y + h / 2.0,
            );
            drag(rt, place, (0.0, 0.0));
            if rt.state.chess.game().san(rt.state.chess.at()) == san {
                return Some(place);
            }
        }
    }
    None
}

/// `CHD-040`, CJ1.2: a press on a move shows its position, and the shown move has a ground and a line below it.
#[test]
fn chd040_a_press_on_a_move_shows_its_position() {
    let chess = ChessState::new("c", game("1. e4 e5 (1... c6) 2. Nf3 (2. a3) *"));
    let mut rt = open_with(Kit::neutral(false), chess, Show::Moves, SIZE);
    for san in ["c6", "a3"] {
        rt.update(|page, _| page.chess.go_to(Ply::START));
        support::settle(&mut rt);
        let before = pixels(&mut rt, (1_000, 800));
        let (x, y) = find_move(&mut rt, san).unwrap_or_else(|| panic!("no press shows {san}"));
        let shown = rt.state.chess.at();
        assert!(matches!(rt.state.events.last(), Some(ChessEvent::Shown(at)) if *at == shown));
        rt.pointer_move(990.0, 790.0);
        support::settle(&mut rt);
        let area = [x - 4.0, y - 10.0, 12.0, 20.0];
        assert!(
            differing(&before, &pixels(&mut rt, (1_000, 800)), 1_000, area) > 20,
            "{san} looks as before"
        );
    }
}

/// `CHD-040`: side lines stand below the move that they replace, and each level up to the fourth is set in further.
#[test]
fn chd040_side_lines_are_set_in() {
    let text = "1. e4 (1. a3 a6 (1... b6 2. b3 (2. c3 c6 (2... d6 3. g3 (3. h3)))))  1... e5 *";
    let chess = ChessState::new("c", game(text));
    let mut rt = open_with(Kit::neutral(false), chess, Show::Moves, SIZE);
    let mut left = Vec::new();
    for san in ["e4", "a3", "b6", "c3", "d6", "h3"] {
        let (x, y) = find_move(&mut rt, san).unwrap_or_else(|| panic!("no press shows {san}"));
        left.push((x, y));
    }
    assert!(
        left.windows(2).all(|two| two[1].1 > two[0].1 + 5.0),
        "each below: {left:?}"
    );
    assert!(
        left[..5].windows(2).all(|two| two[1].0 > two[0].0 - 8.0),
        "{left:?}"
    );
    assert!(
        left[4].0 > left[0].0 + 15.0,
        "the fourth level is set in: {left:?}"
    );
    assert!(
        (left[5].0 - left[4].0).abs() <= 24.0,
        "the fifth no further: {left:?}"
    );
}

// --- Playing on the board ---

/// `CHD-031`, CJ2.1: a press on a piece shows where it can go, and a press there plays the move.
#[test]
fn chd031_a_piece_goes_by_two_presses() {
    let mut rt = playing("*");
    let look = |rt: &mut Runtime<Page>| {
        ["e3", "e4", "e5", "d3"].map(|square| {
            let mut node = cell(rt, square);
            node["bounds"] = Value::Null;
            node
        })
    };
    let before = look(&mut rt);
    let first = pixels(&mut rt, (1_000, 800));
    press_square(&mut rt, "e2");
    let chosen = look(&mut rt);
    let changed: Vec<bool> = before.iter().zip(&chosen).map(|(a, b)| a != b).collect();
    assert_eq!(changed, [true, true, false, false], "{chosen:?}");
    let target = square_at(&mut rt, "e4");
    assert!(
        differing(&first, &pixels(&mut rt, (1_000, 800)), 1_000, target) > 10,
        "the target is seen"
    );
    press_square(&mut rt, "e4");
    assert_eq!(piece(&rt, "e4"), Some((ChessSide::White, ChessKind::Pawn)));
    assert_eq!(
        rt.state.events.last(),
        Some(&ChessEvent::Played(rt.state.chess.at()))
    );
    assert_eq!(main_sans(rt.state.chess.game()), ["e4"]);
}

/// `CHD-031`, CJ2.2: a piece is dragged; a move that the rules do not allow changes nothing, and that is said.
#[test]
fn chd031_a_piece_is_dragged() {
    let mut rt = playing("*");
    let words = ChessMessages::default();
    let from = center(square_at(&mut rt, "g1"));
    let to = |rt: &mut Runtime<Page>, square: &str| {
        let (x, y) = center(square_at(rt, square));
        (x - from.0, y - from.1)
    };
    announced(&mut rt);
    let wrong = to(&mut rt, "g4");
    drag(&mut rt, from, wrong);
    assert!(
        rt.state
            .chess
            .game()
            .main_line()
            .iter()
            .all(|p| *p == Ply::START)
    );
    assert_eq!(rt.state.chess.at(), Ply::START);
    let said = announced(&mut rt);
    assert!(said.contains(&fixed_words(&words.said_refused)), "{said}");
    support::press(&mut rt, Key::Escape);
    let good = to(&mut rt, "f3");
    drag(&mut rt, from, good);
    assert_eq!(
        piece(&rt, "f3"),
        Some((ChessSide::White, ChessKind::Knight))
    );
}

/// `CHD-031`: only the sides that the host names can be moved.
#[test]
fn chd031_only_the_sides_of_the_user_move() {
    for (sides, moves) in [(&[][..], 0), (&[ChessSide::White][..], 1)] {
        let mut rt = playing("*");
        rt.update(|page, _| page.chess.set_plays(sides));
        support::settle(&mut rt);
        for (from, to) in [("e2", "e4"), ("e7", "e5")] {
            press_square(&mut rt, from);
            press_square(&mut rt, to);
        }
        assert_eq!(main_sans(rt.state.chess.game()).len(), moves, "{sides:?}");
    }
}

/// `CHD-031`, `CHD-033`: on the board the arrow keys move, Enter and Space take and put down, Escape lets go.
#[test]
fn chd033_the_board_is_used_with_keys() {
    let mut rt = playing("*");
    focus_part(&mut rt, is_board);
    go_to_square(&mut rt, "e2");
    support::press(&mut rt, Key::Enter);
    support::press(&mut rt, Key::Escape);
    support::press(&mut rt, Key::Up);
    support::press(&mut rt, Key::Up);
    support::press(&mut rt, Key::Enter);
    assert!(
        rt.state
            .chess
            .game()
            .main_line()
            .iter()
            .all(|p| *p == Ply::START),
        "Escape has let go"
    );
    support::press(&mut rt, Key::Escape);
    support::press(&mut rt, Key::Down);
    support::press(&mut rt, Key::Down);
    support::press(&mut rt, Key::Enter);
    support::press(&mut rt, Key::Up);
    support::press(&mut rt, Key::Up);
    support::press(&mut rt, Key::Enter);
    assert_eq!(main_sans(rt.state.chess.game()), ["e4"]);
    go_to_square(&mut rt, "g8");
    support::press(&mut rt, Key::Text(" ".into()));
    go_to_square(&mut rt, "f6");
    support::press(&mut rt, Key::Text(" ".into()));
    assert_eq!(main_sans(rt.state.chess.game()), ["e4", "Nf6"]);
}

/// `CHD-032`: the board turns, so that the other side is at the bottom.
#[test]
fn chd032_the_board_turns() {
    let words = ChessMessages::default();
    let mut rt = playing("*");
    let corners =
        |rt: &mut Runtime<Page>| (center(square_at(rt, "a1")), center(square_at(rt, "h8")));
    let (white, black) = corners(&mut rt);
    assert!(
        white.0 < black.0 && white.1 > black.1,
        "White is at the bottom at first"
    );
    let node = button(&mut rt, &words.flip);
    press_on(&mut rt, &node);
    assert!(rt.state.chess.is_flipped());
    let (white, black) = corners(&mut rt);
    assert!(white.0 > black.0 && white.1 < black.1);
    // The turned board is played as the other.
    press_square(&mut rt, "e2");
    press_square(&mut rt, "e4");
    assert_eq!(main_sans(rt.state.chess.game()), ["e4"]);
}

const LAST_ROW: &str = "[FEN \"8/1P5k/8/8/8/8/8/K7 w - - 0 1\"]\n[SetUp \"1\"]\n\n*";

/// `CHD-034`, CJ3: with the keys a pawn goes to the last row and becomes a rook.
#[test]
fn chd034_a_pawn_becomes_a_rook_by_keys() {
    let words = ChessMessages::default();
    let mut rt = playing(LAST_ROW);
    focus_part(&mut rt, is_board);
    go_to_square(&mut rt, "b7");
    support::press(&mut rt, Key::Enter);
    support::press(&mut rt, Key::Up);
    support::press(&mut rt, Key::Enter);
    assert!(
        main_sans(rt.state.chess.game()).is_empty(),
        "the view asks first"
    );
    let is_rook = |rt: &mut Runtime<Page>| {
        focus_node(rt).is_some_and(|n| says_any_case(&n["name"], &words.rook) && !is_board(&n))
    };
    for step in 0..24 {
        if is_rook(&mut rt) {
            break;
        }
        support::press(&mut rt, [Key::Tab, Key::Right, Key::Down][step / 8].clone());
    }
    assert!(
        is_rook(&mut rt),
        "no key reaches the rook; the focus is on {:?}",
        focus_node(&mut rt)
    );
    support::press(&mut rt, Key::Enter);
    assert_eq!(piece(&rt, "b8"), Some((ChessSide::White, ChessKind::Rook)));
}

/// `CHD-034`: with the pointer a pawn becomes each of the four pieces.
#[test]
fn chd034_a_pawn_becomes_what_is_pressed() {
    let words = ChessMessages::default();
    for (name, kind) in [
        (&words.queen, ChessKind::Queen),
        (&words.rook, ChessKind::Rook),
        (&words.bishop, ChessKind::Bishop),
        (&words.knight, ChessKind::Knight),
    ] {
        let mut rt = playing(LAST_ROW);
        press_square(&mut rt, "b7");
        press_square(&mut rt, "b8");
        assert!(
            main_sans(rt.state.chess.game()).is_empty(),
            "the view asks first"
        );
        let all = support::nodes(&mut rt);
        let asked = all
            .iter()
            .rfind(|n| says_any_case(&n["name"], name) && !is_board(n) && n["role"] != "image");
        let node = asked
            .unwrap_or_else(|| panic!("{name} is not offered"))
            .clone();
        press_on(&mut rt, &node);
        assert_eq!(piece(&rt, "b8"), Some((ChessSide::White, kind)));
    }
}

/// `CHD-030`, CJ4: another move becomes the game, is removed, and that is taken back; the game is copied.
#[test]
fn chd030_side_lines_are_changed_with_buttons() {
    let words = ChessMessages::default();
    let mut rt = playing("1. e4 e5 *");
    let first = rt
        .state
        .chess
        .game()
        .main_line()
        .into_iter()
        .find(|p| *p != Ply::START)
        .unwrap();
    rt.update(|page, _| page.chess.go_to(first));
    support::settle(&mut rt);
    press_square(&mut rt, "c7");
    press_square(&mut rt, "c5");
    let other = rt.state.chess.at();
    assert!(!rt.state.chess.game().is_main(other));
    let press = |rt: &mut Runtime<Page>, name: &str| {
        let node = button(rt, name);
        press_on(rt, &node);
    };
    press(&mut rt, &words.promote);
    assert_eq!(main_sans(rt.state.chess.game()), ["e4", "c5"]);
    assert!(rt.state.events.contains(&ChessEvent::Changed));
    press(&mut rt, &words.remove);
    assert_eq!(main_sans(rt.state.chess.game()), ["e4", "e5"]);
    assert_eq!(rt.state.chess.game().after(first).len(), 1);
    press(&mut rt, &words.undo);
    assert_eq!(main_sans(rt.state.chess.game()), ["e4", "c5"]);
    assert_eq!(rt.state.chess.game().after(first).len(), 2);
    press(&mut rt, &words.copy_game);
    let copied = rt.take_copy_request().expect("nothing was copied");
    assert_eq!(*copied, *rt.state.chess.game().pgn());
    press(&mut rt, &words.copy_position);
    assert_eq!(
        rt.take_copy_request().as_deref(),
        Some(here(&rt).fen().as_str())
    );
}

// --- Size ---

/// `CHD-041`, quality (capacity): a game of 4,000 moves builds fewer than 2,000 elements, wherever it is shown.
#[test]
fn chd041_only_the_lines_in_view_are_built() {
    use std::fmt::Write as _;
    let mut text = String::new();
    for number in 1..=4_000 {
        let pair = if number % 2 == 1 {
            "Nf3 Nf6"
        } else {
            "Ng1 Ng8"
        };
        write!(text, "{number}. {pair} ").unwrap();
    }
    let mut rt = open(&format!("{text}*"));
    assert_eq!(main_sans(rt.state.chess.game()).len(), 8_000);
    assert!(
        rt.elements().len() < 2_000,
        "{} elements",
        rt.elements().len()
    );
    let last = rt.state.chess.game().last(Ply::START);
    rt.update(|page, _| page.chess.go_to(last));
    support::settle(&mut rt);
    assert!(
        rt.elements().len() < 2_000,
        "{} elements at the end",
        rt.elements().len()
    );
}

/// `CHD-042`: a comment of any length is shown in part and does not stop the view.
#[test]
fn chd042_a_long_comment_is_shown_in_part() {
    for long in [
        "word ".repeat(200_000),
        "x".repeat(1_000_000),
        "e\u{301}\u{302}\u{303}".repeat(100_000),
    ] {
        let mut chess = ChessState::new("c", game("1. e4 *"));
        chess.edit(|game| game.set_comment(game.last(Ply::START), &format!("Begin {long} finish")));
        let mut rt = open_with(Kit::neutral(false), chess, Show::Whole, SIZE);
        assert!(says(&mut rt, "Begin"));
        assert!(rt.elements().len() < 2_000);
        let comment = rt
            .state
            .chess
            .game()
            .comment(rt.state.chess.game().last(Ply::START));
        assert!(comment.ends_with("finish"), "the game keeps all of it");
    }
}

// --- Drawing ---

/// `CHD-050`: each piece is drawn, in both ways, and no point of it lies outside of its square.
#[test]
fn chd050_each_piece_stays_in_its_square() {
    let picture = |fen: &str, print: bool| {
        let here = position(fen);
        let mut rt = look_at(Kit::neutral(false), (440.0, 440.0), move |kit| {
            ChessDiagram::new("Diagram", &here)
                .coordinates(false)
                .print(print)
                .width(400.0)
                .build(kit)
        });
        pixels(&mut rt, (440, 440))
    };
    for print in [false, true] {
        let empty = picture("8/8/8/8/8/8/8/8", print);
        for letter in "KQRBNPkqrbnp".chars() {
            // The piece on e5 and on d4: what it covers fits into an eighth of the board each way.
            for fen in [
                format!("8/8/8/4{letter}3/8/8/8/8"),
                format!("8/8/8/8/3{letter}4/8/8/8"),
            ] {
                let one = picture(&fen, print);
                let drawn: Vec<(usize, usize)> = (0..one.len())
                    .filter(|n| one[*n] != empty[*n])
                    .map(|n| (n % 440, n / 440))
                    .collect();
                assert!(drawn.len() > 100, "{letter} is not seen, print: {print}");
                let wide = drawn.iter().map(|p| p.0).max().unwrap()
                    - drawn.iter().map(|p| p.0).min().unwrap();
                let high = drawn.iter().map(|p| p.1).max().unwrap()
                    - drawn.iter().map(|p| p.1).min().unwrap();
                assert!(
                    wide <= 51 && high <= 51,
                    "{letter}: {wide} by {high}, print: {print}"
                );
            }
        }
    }
    // The square itself, where the board says it.
    let on_board = |fen: &str| {
        let text = format!("[FEN \"{fen} w - - 0 1\"]\n[SetUp \"1\"]\n\n*");
        open_with(
            Kit::neutral(false),
            ChessState::new("c", game(&text)),
            Show::Board,
            (440.0, 440.0),
        )
    };
    let mut without = on_board("8/8/8/8/8/8/8/8");
    let empty = pixels(&mut without, (440, 440));
    for letter in "KQRBNPkqrbnp".chars() {
        let mut rt = on_board(&format!("8/8/8/4{letter}3/8/8/8/8"));
        let [x, y, w, h] = square_at(&mut rt, "e5");
        let one = pixels(&mut rt, (440, 440));
        let all = differing(&empty, &one, 440, [0.0, 0.0, 440.0, 440.0]);
        let inside = differing(&empty, &one, 440, [x - 1.0, y - 1.0, w + 2.0, h + 2.0]);
        assert!(
            all > 100 && all == inside,
            "{letter}: {inside} of {all} points are in the square"
        );
    }
}

/// `CHD-051`: the description of a diagram names every piece with its square; the board is a grid with a name for each.
#[test]
fn chd051_pieces_and_squares_are_named() {
    let words = ChessMessages::default();
    let pieces = [
        ("g1", &words.king, &words.white),
        ("f2", &words.pawn, &words.white),
        ("h8", &words.king, &words.black),
        ("c6", &words.queen, &words.black),
    ];
    let here = position("7k/8/2q5/8/8/8/5P2/6K1 w - - 0 1");
    let fen = here.fen();
    let mut rt = look_at(Kit::neutral(false), (600.0, 600.0), move |kit| {
        ChessDiagram::new("An ending", &here).build(kit)
    });
    let all = support::nodes(&mut rt);
    let figure = all
        .iter()
        .find(|n| says_any_case(&n["name"], "An ending"))
        .expect("the diagram has its name");
    let said = Value::from(format!(
        "{} {}",
        figure["name"].as_str().unwrap_or(""),
        figure["description"].as_str().unwrap_or("")
    ));
    for (square, kind, _) in pieces {
        assert!(
            says_any_case(&said, square) && says_any_case(&said, kind),
            "{square} in {said}"
        );
    }
    let mut board = open(&format!("[FEN \"{fen}\"]\n[SetUp \"1\"]\n\n*"));
    assert_eq!(
        (
            with_role(&mut board, "grid").len(),
            with_role(&mut board, "grid-cell").len()
        ),
        (1, 64)
    );
    for square in Square::all() {
        let node = cell(&mut board, &format!("{square}"));
        let held = pieces.iter().find(|(name, _, _)| at(name) == square);
        if let Some((_, kind, side)) = held {
            assert!(
                says_any_case(&node["name"], kind) && says_any_case(&node["name"], side),
                "{node}"
            );
        } else {
            assert!(
                !says_any_case(&node["name"], &words.pawn)
                    && !says_any_case(&node["name"], &words.king),
                "{node}"
            );
        }
    }
}

/// A diagram drawn into a window of 500 points.
fn diagram(
    build: impl Fn(ChessDiagram) -> ChessDiagram + 'static,
    fen: &str,
) -> (Runtime<Sheet>, Vec<[u8; 4]>) {
    let here = position(fen);
    let mut rt = look_at(Kit::neutral(false), (500.0, 500.0), move |kit| {
        build(
            ChessDiagram::new("Diagram", &here)
                .coordinates(false)
                .width(400.0),
        )
        .build(kit)
    });
    let seen = pixels(&mut rt, (500, 500));
    (rt, seen)
}

/// `CHD-052`: a diagram shows all or a part, from both sides, in both looks, with names, marks, caption and number.
#[test]
fn chd052_a_diagram_has_many_looks() {
    let fen = "4k3/8/8/3q4/8/8/PPP5/4K3 w - - 0 1";
    let (_, plain) = diagram(|d| d, fen);
    let differs = |build: fn(ChessDiagram) -> ChessDiagram, what: &str| {
        assert!(diagram(build, fen).1 != plain, "{what} is not seen");
    };
    differs(|d| d.flipped(true), "the other side");
    differs(|d| d.print(true), "the look of print");
    differs(|d| d.coordinates(true), "the names of files and ranks");
    differs(|d| d.area(at("a1"), at("d5")), "a part");
    differs(
        |d| d.marks([ChessMark::Square(at("e4"), ChessTint::Red)]),
        "a colored square",
    );
    differs(
        |d| d.marks([ChessMark::Arrow(at("e4"), at("g6"), ChessTint::Green)]),
        "an arrow",
    );
    differs(
        |d| d.last_move(Some(ChessMove::new(at("e2"), at("e4")))),
        "the last move",
    );
    let marked = |tint| diagram(move |d| d.marks([ChessMark::Square(at("e4"), tint)]), fen).1;
    assert!(marked(ChessTint::Red) != marked(ChessTint::Blue));
    // A part shows nothing of what stands outside of it.
    let part = |fen: &str| diagram(|d| d.area(at("a1"), at("d4")), fen).1;
    assert!(
        part(fen) == part("7k/8/8/8/8/8/PPP5/4K3 w - - 0 1")
            && part(fen) != part("4k3/8/8/3q4/8/8/PP6/4K3 w - - 0 1")
    );
    let (mut rt, _) = diagram(|d| d.caption("White wins").counts(true), fen);
    assert!(says(&mut rt, "White wins"));
    let words = fixed_words(&ChessMessages::default().counts);
    let all = support::nodes(&mut rt);
    let text = |n: &Value| format!("{} {} {}", n["name"], n["value"], n["description"]);
    // White has four pieces and Black two.
    let counted = all
        .iter()
        .map(text)
        .any(|t| t.contains(&words) && t.contains('4') && t.contains('2'));
    assert!(counted, "the number of pieces is not said");
}

/// `CHD-053`, `chart-export@v1`: the moves are rows, and the view goes into a file as a table and as a picture.
#[test]
fn chd053_moves_and_picture_are_exported() {
    let chess = ChessState::new("c", game(SAMPLE));
    let sheet = chess
        .export_sheet(&Zone::utc(), &Kit::neutral(false))
        .expect("the moves are rows");
    let rows: Vec<String> = sheet
        .rows
        .iter()
        .map(|row| row.iter().map(|c| c.words()).collect::<Vec<_>>().join("|"))
        .collect();
    for san in ["e4", "e5", "Nf3", "Nc6", "Bb5", "a6"] {
        assert!(
            rows.iter().any(|row| row.contains(san)),
            "{san} in {rows:?}"
        );
    }
    assert!(rows.iter().any(|row| row.contains("A good start")));
    assert!(!chess.export_name(&Kit::neutral(false)).is_empty());

    let mut rt = open(SAMPLE);
    for format in [ExportFormat::Csv, ExportFormat::Svg] {
        support::click(&mut rt, "export/export-trigger");
        let end = format!("/{}", format.extension());
        let item = rt
            .elements()
            .iter()
            .filter_map(|e| e.key.clone())
            .find(|key| key.ends_with(&end));
        support::click(
            &mut rt,
            &item.unwrap_or_else(|| panic!("no {end} in the menu")),
        );
        let file = rt.state.files.pop().expect("no file was made").unwrap();
        assert!(file.format == format && !file.bytes.is_empty());
        let text = String::from_utf8_lossy(&file.bytes).into_owned();
        assert!(if format == ExportFormat::Csv {
            text.contains("Nf3")
        } else {
            text.contains("<svg")
        });
    }
}

// --- Look and use ---

/// `CHD-060`: controls stand apart by `space.related`, and for touch each is at least 44 points high and wide.
#[test]
fn chd060_controls_have_their_room() {
    let words = ChessMessages::default();
    let names = [
        &words.first,
        &words.previous,
        &words.next,
        &words.last,
        &words.flip,
    ]
    .map(String::as_str);
    for touch in [false, true] {
        let kit = Kit::neutral(false).with_touch_controls(touch);
        let gap = kit.ext::<Design>().space.related;
        for width in [1_000.0, 360.0] {
            let chess = ChessState::new("c", game(BOTH)).plays(&[ChessSide::White]);
            let mut rt = open_with(kit.clone(), chess, Show::Whole, (width, 900.0));
            assert_buttons_apart(&mut rt, &names, gap, if touch { 44.0 } else { 0.0 });
            let all = with_role(&mut rt, "button");
            let small = all
                .iter()
                .find(|n| touch && (bounds(n)[2] < 43.5 || bounds(n)[3] < 43.5));
            assert!(small.is_none(), "{small:?}");
        }
    }
}

/// `CHD-060`: for touch the lines of the moves are at least 32 points high.
#[test]
fn chd060_lines_of_moves_are_high_enough_for_touch() {
    let chess = ChessState::new("c", game("1. e4 (1. a3) (1. b3) (1. c3) 1... e5 *"));
    let mut rt = open_with(
        Kit::neutral(false).with_touch_controls(true),
        chess,
        Show::Moves,
        (360.0, 800.0),
    );
    let places = ["a3", "b3", "c3"].map(|san| {
        find_move(&mut rt, san)
            .unwrap_or_else(|| panic!("no press shows {san}"))
            .1
    });
    assert!(
        places[1] - places[0] >= 31.5 && places[2] - places[1] >= 31.5,
        "{places:?}"
    );
}

/// `CHD-060`: all texts come from `ChessMessages` in both languages.
#[test]
fn chd060_texts_come_from_the_messages() {
    let german = ChessMessages::german();
    assert_both_languages(&ChessMessages::default(), &german);
    let kit = Kit::neutral(false).with_ext(ChessMessages::german());
    let mut rt = open_with(kit, ChessState::new("c", game(BOTH)), Show::Whole, SIZE);
    for name in [
        &german.next,
        &german.previous,
        &german.first,
        &german.last,
        &german.flip,
    ] {
        button(&mut rt, name);
    }
    assert!(says_any_case(&cell(&mut rt, "e1")["name"], &german.king));
}

/// `CHD-061`: from 640 points on the moves stand beside the board, below that under it, and all fits into 360.
#[test]
fn chd061_moves_stand_beside_or_under_the_board() {
    for (width, beside) in [
        (1_000.0, true),
        (640.0, true),
        (639.0, false),
        (360.0, false),
    ] {
        let chess = ChessState::new("c", game("1. a3 h6 *"));
        let mut rt = open_with(Kit::neutral(false), chess, Show::Whole, (width, 1_000.0));
        let [x, y, w, h] = bounds(&with_role(&mut rt, "grid")[0]);
        let place =
            find_move(&mut rt, "h6").unwrap_or_else(|| panic!("no move is seen at {width}"));
        assert_eq!(
            place.0 > x + w && place.1 < y + h,
            beside,
            "at {width}: {place:?} and {:?}",
            [x, y, w, h]
        );
        assert_eq!(place.1 > y + h, !beside);
        assert_fits(&rt, width);
    }
}

fn color([b, g, r, _]: [u8; 4]) -> rune_kit_extended::rune::Color {
    rune_kit_extended::rune::Color::srgb_u8(r, g, b)
}

/// The color that a part of a picture shows most, other than `ground`.
fn most(picture: &[[u8; 4]], [x, y, w, h]: [f32; 4], ground: Option<[u8; 4]>) -> [u8; 4] {
    let mut count = std::collections::HashMap::new();
    for row in (y + 2.0) as usize..(y + h - 2.0) as usize {
        for column in (x + 2.0) as usize..(x + w - 2.0) as usize {
            let point = picture[row * 440 + column];
            if Some(point) != ground {
                *count.entry(point).or_insert(0) += 1;
            }
        }
    }
    count
        .into_iter()
        .max_by_key(|(point, times)| (*times, *point))
        .expect("nothing is drawn")
        .0
}

/// `CHD-062`: in every theme black pieces stand out from every square, also from those of the last move, and marks from light ones.
#[test]
fn chd062_pieces_and_marks_stand_out_in_every_theme() {
    for (name, kit) in all_kits() {
        // A rook went from a8 to c8, which are light, and in the other game from a7 to c7, which are dark.
        for (fen, mv, squares) in [
            (
                "r7/8/8/3kq3/8/8/8/8 b - - 0 1",
                "Rc8",
                [("d5", "d3"), ("e5", "e3"), ("c8", "a8")],
            ),
            (
                "8/r7/8/3kq3/8/8/8/8 b - - 0 1",
                "Rc7",
                [("d5", "d3"), ("e5", "e3"), ("c7", "a7")],
            ),
        ] {
            let mut chess = ChessState::new(
                "c",
                game(&format!("[FEN \"{fen}\"]\n[SetUp \"1\"]\n\n1... {mv} *")),
            );
            chess.go_to(chess.game().last(Ply::START));
            let mut rt = open_with(kit.clone(), chess, Show::Board, (440.0, 440.0));
            let seen = pixels(&mut rt, (440, 440));
            for (square, empty) in squares {
                let ground = most(&seen, square_at(&mut rt, empty), None);
                let piece = most(&seen, square_at(&mut rt, square), Some(ground));
                let value = contrast(color(piece), color(ground));
                assert!(value >= 4.5, "{name}: {value} on {square}");
            }
        }
        let tokens = kit.ext::<ChessTokens>();
        for (at, mark) in tokens.marks.iter().enumerate() {
            let value = contrast(*mark, tokens.light);
            assert!(value >= 3.0, "{name}: {value} for mark {at}");
        }
    }
}

/// `CHD-010`, `CHD-051`: the view says when the game has ended.
#[test]
fn chd010_the_view_says_mate() {
    let mut rt = playing("1. f3 e5 2. g4 *");
    let last = rt.state.chess.game().last(Ply::START);
    rt.update(|page, _| page.chess.go_to(last));
    support::settle(&mut rt);
    announced(&mut rt);
    press_square(&mut rt, "d8");
    press_square(&mut rt, "h4");
    assert_eq!(
        rt.state.chess.game().end(),
        Some(ChessEnd::Checkmate(ChessSide::Black))
    );
    let said = announced(&mut rt);
    assert!(said.contains("h4"), "the move is said: {said}");
}
