//! Chess diagrams, the board to play on and the moves of a game (`chess-diagrams@v1`), without a window.

#![allow(clippy::unwrap_used)]
#![cfg(feature = "chess")]

#[path = "support/viewer.rs"]
mod viewer;

use rune_kit_extended::model::chess::{
    ChessGame, ChessKind, ChessLimits, ChessMark, ChessPosition, ChessSide, ChessTint, Ply, Square,
};
use rune_kit_extended::rune::{Cx, El, Key, Runtime, col, row};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::chess::{ChessDiagram, ChessEvent, ChessState, ChessView};
use viewer::{click, has, names, press, rect, run, settle, tab_to};

struct App {
    kit: Kit,
    size: (f32, f32),
    state: ChessState,
    told: Vec<ChessEvent>,
}

impl viewer::Host for App {
    fn kit(&mut self) -> &mut Kit {
        &mut self.kit
    }
    fn size(&mut self) -> &mut (f32, f32) {
        &mut self.size
    }
}

const OPERA: &str = r#"[Event "Opera"]
[Site "Paris"]
[Date "1858.11.02"]
[White "Paul Morphy"]
[Black "Duke Karl and Count Isouard"]
[Result "1-0"]

1. e4 e5 2. Nf3 d6 3. d4 Bg4?! {Black pins the knight and gives up a bishop for it.} (3... exd4 4. Nxd4
Nf6) 4. dxe5 Bxf3 5. Qxf3 dxe5 6. Bc4 Nf6 7. Qb3 {[%cal Rb3f7,Rb3b7] Two threats at once.} Qe7 8. Nc3
c6 9. Bg5 b5 10. Nxb5! cxb5 11. Bxb5+ Nbd7 12. O-O-O Rd8 13. Rxd7! Rxd7 14. Rd1 Qe6 15. Bxd7+ Nxd7
16. Qb8+!! Nxb8 17. Rd8# 1-0"#;

fn game(text: &str) -> ChessGame {
    let mut games = ChessGame::parse(text, &ChessLimits::default()).unwrap();
    games.remove(0)
}

fn app(game: ChessGame) -> App {
    App {
        kit: Kit::neutral(false),
        size: (1000.0, 640.0),
        state: ChessState::new("c", game).plays(&[ChessSide::White, ChessSide::Black]),
        told: Vec::new(),
    }
}

fn from_fen(fen: &str) -> App {
    app(ChessGame::new(ChessPosition::parse(fen).unwrap()))
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    let chess = ChessView::new(|a: &App| &a.state, |a: &mut App| &mut a.state)
        .on_event(|a: &mut App, event, _| a.told.push(event))
        .build_in(app, &app.kit, &mut layer);
    viewer::page(&app.kit, app.size, chess, layer)
}

fn middle(rt: &Runtime<App>, square: &str) -> (f32, f32) {
    let [x, y, w, h] = rect(rt, &format!("c/square/{square}"));
    (x + w / 2.0, y + h / 2.0)
}

/// Presses a square.
fn tap(rt: &mut Runtime<App>, square: &str) {
    let (x, y) = middle(rt, square);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

fn drag(rt: &mut Runtime<App>, from: &str, to: &str) {
    let ((x, y), (a, b)) = (middle(rt, from), middle(rt, to));
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_move((x + a) / 2.0, (y + b) / 2.0);
    settle(rt);
    rt.pointer_move(a, b);
    rt.pointer_up(a, b);
    settle(rt);
}

fn san(rt: &Runtime<App>) -> String {
    let state = &rt.state.state;
    state.game().san(state.at()).to_owned()
}

#[test]
fn cj1_a_reader_goes_through_a_game() {
    let mut rt = run(app(game(OPERA)), view);
    assert!(has(&mut rt, "Paul Morphy – Duke Karl and Count Isouard"));
    assert!(has(&mut rt, "White to move"));
    click(&mut rt, "c/next");
    click(&mut rt, "c/next");
    assert_eq!(san(&rt), "e5");
    assert!(has(&mut rt, "e5, Black pawn"));
    click(&mut rt, "c/last");
    assert!(has(&mut rt, "Checkmate, White wins"));
    click(&mut rt, "c/first");
    assert_eq!(rt.state.state.at(), Ply::START);
    assert_eq!(rt.state.told.len(), 4);
    tab_to(&mut rt, "Moves");
    for _ in 0..6 {
        press(&mut rt, Key::Right);
    }
    assert_eq!(san(&rt), "Bg4");
    press(&mut rt, Key::Down);
    assert_eq!(san(&rt), "exd4", "Down goes to the side line");
    press(&mut rt, Key::Up);
    press(&mut rt, Key::End);
    assert_eq!(san(&rt), "Rd8#");
    press(&mut rt, Key::Left);
    assert_eq!(san(&rt), "Nxb8");
    press(&mut rt, Key::Home);
    assert_eq!(rt.state.state.at(), Ply::START);
}

#[test]
fn cj1_a_press_on_a_move_shows_it() {
    let mut rt = run(app(game(OPERA)), view);
    let line = rt.state.state.game().main_line();
    // The link of a move has the name of its place.
    let (x, y) = rt.find(&line[8].name()).unwrap();
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(&mut rt);
    assert_eq!(rt.state.state.at(), line[8]);
    assert_eq!(rt.state.told, [ChessEvent::Shown(line[8])]);
}

#[test]
fn cj2_a_player_presses_and_drags_pieces() {
    let mut rt = run(app(ChessGame::default()), view);
    tap(&mut rt, "e2");
    assert!(has(&mut rt, "e4, possible move"));
    tap(&mut rt, "e4");
    assert_eq!(san(&rt), "e4");
    drag(&mut rt, "g8", "f6");
    assert_eq!(san(&rt), "Nf6");
    drag(&mut rt, "e4", "e6");
    assert_eq!(san(&rt), "Nf6", "the rules do not allow it");
    tap(&mut rt, "e4");
    tap(&mut rt, "e4");
    assert!(
        !has(&mut rt, "e5, possible move"),
        "a second press puts it down"
    );
    assert_eq!(rt.state.told.len(), 2);
    // Only the side of the user moves.
    rt.state.state.set_plays(&[ChessSide::Black]);
    settle(&mut rt);
    tap(&mut rt, "d2");
    assert!(!has(&mut rt, "d4, possible move"));
}

#[test]
fn cj3_the_keyboard_is_enough_to_play() {
    let mut rt = run(from_fen("7k/P7/8/8/8/8/8/K7 w - - 0 1"), view);
    tab_to(&mut rt, "Chess board");
    for _ in 0..4 {
        press(&mut rt, Key::Left);
    }
    for _ in 0..5 {
        press(&mut rt, Key::Up);
    }
    press(&mut rt, Key::Enter);
    assert!(has(&mut rt, "a8, possible move"));
    press(&mut rt, Key::Up);
    press(&mut rt, Key::Enter);
    assert_eq!(names(&mut rt, "list-box"), ["The pawn becomes"]);
    press(&mut rt, Key::Escape);
    assert!(names(&mut rt, "list-box").is_empty());
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Up);
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    assert_eq!(san(&rt), "a8=R+");
    let board = rt.state.state.game().position(rt.state.state.at()).clone();
    let rook = board.piece(Square::named("a8").unwrap()).unwrap();
    assert_eq!(rook.kind, ChessKind::Rook);
}

#[test]
fn cj4_a_side_line_becomes_the_game_and_goes_again() {
    let mut rt = run(app(game("1. e4 e5 2. Nf3 *")), view);
    click(&mut rt, "c/next");
    drag(&mut rt, "c7", "c5");
    let state = |rt: &Runtime<App>| {
        let game = rt.state.state.game();
        let line = game.main_line();
        let san: Vec<&str> = line.iter().map(|at| game.san(*at)).collect();
        san.join(" ")
    };
    assert_eq!(state(&rt), "e4 e5 Nf3");
    viewer::tool(&mut rt, "c", "promote");
    assert_eq!(state(&rt), "e4 c5");
    viewer::tool(&mut rt, "c", "remove");
    assert_eq!(state(&rt), "e4 e5 Nf3");
    viewer::tool(&mut rt, "c", "undo");
    assert_eq!(state(&rt), "e4 c5");
    assert_eq!(san(&rt), "c5");
    viewer::tool(&mut rt, "c", "copy-game");
    viewer::tool(&mut rt, "c", "copy-position");
}

#[test]
fn chd032_the_board_turns() {
    let mut rt = run(app(ChessGame::default()), view);
    let before = middle(&rt, "a1");
    click(&mut rt, "c/flip");
    let after = middle(&rt, "h8");
    assert!((before.0 - after.0).abs() < 1.0 && (before.1 - after.1).abs() < 1.0);
    drag(&mut rt, "e2", "e4");
    assert_eq!(san(&rt), "e4");
}

#[test]
fn chd041_a_long_game_builds_only_what_is_in_view() {
    // The knights go out and back.
    let round = ["Nf3", "Nf6", "Ng1", "Ng8"];
    let moves: Vec<&str> = (0..8_000).map(|at| round[at % 4]).collect();
    let mut rt = run(app(game(&format!("{} *", moves.join(" ")))), view);
    assert!(rt.elements().len() < 2_000, "{}", rt.elements().len());
    click(&mut rt, "c/last");
    assert_eq!(san(&rt), "Ng8");
    assert!(rt.elements().len() < 2_000, "{}", rt.elements().len());
}

#[test]
fn chd042_a_text_that_would_stop_the_text_engine_is_shown_in_part() {
    let slow = "<-".repeat(200_000);
    let text = format!("[White \"{slow}\"]\n[Event \"{slow}\"]\n1. e4 {{{slow}}} *");
    let mut rt = run(app(game(&text)), view);
    click(&mut rt, "c/next");
    let state = &rt.state.state;
    assert_eq!(state.game().comment(state.at()).len(), slow.len());
}

#[test]
fn chd060_controls_stand_apart_and_a_finger_is_enough() {
    let mut rt = run(app(game(OPERA)), view);
    viewer::no_control_is_too_close(&mut rt);
    viewer::a_finger_is_enough(app(ChessGame::default()), view);
}

/// Moves are links in running text. A finger gets lines of 32 points for them, and buttons of full size
/// that lead to every move of the game.
#[test]
fn chd060_lines_of_moves_are_high_enough_for_a_finger() {
    let mut app = app(game(OPERA));
    app.kit = app.kit.clone().with_touch_controls(true);
    app.size = (360.0, 720.0);
    let mut rt = run(app, view);
    let line = |rt: &Runtime<App>, at: usize| {
        let name = rt.state.state.game().main_line()[at].name();
        rt.find(&name).unwrap().1
    };
    let (above, below) = (line(&rt, 6), line(&rt, 12));
    assert!(below - above >= 32.0, "{above} {below}");
    assert_eq!(viewer::past_the_edge(&rt, 360.0), Vec::<String>::new());
    click(&mut rt, "c/next");
    assert_eq!(san(&rt), "e4");
}

fn page(app: &App, _: &mut Cx<App>) -> El {
    let k = &app.kit;
    let at = |name| Square::named(name).unwrap();
    let mate = ChessPosition::parse("8/8/8/8/8/2k5/1R6/K7 b - - 0 1").unwrap();
    let start = ChessPosition::start();
    let wide = |el: El| col().w(300.0).child(el);
    let first = row().flex_wrap().gap(24.0).children([
        wide(
            ChessDiagram::new("The start", &start)
                .marks([
                    ChessMark::Arrow(at("e2"), at("e4"), ChessTint::Green),
                    ChessMark::Arrow(at("g8"), at("f6"), ChessTint::Blue),
                    ChessMark::Square(at("d5"), ChessTint::Red),
                    ChessMark::Square(at("f4"), ChessTint::Yellow),
                ])
                .build(k),
        ),
        wide(
            ChessDiagram::new("As printed", &start)
                .print(true)
                .caption("Mate in two")
                .counts(true)
                .build(k),
        ),
        wide(ChessDiagram::new("Attack", &mate).flipped(true).build(k)),
        wide(
            ChessDiagram::new("A corner", &start)
                .area(at("e1"), at("h4"))
                .build(k),
        ),
    ]);
    let content = col().w_full().h_full().child(first);
    viewer::page(k, app.size, content, Vec::new())
}

#[test]
fn chd051_a_diagram_is_described_in_words() {
    let mut rt = run(app(ChessGame::default()), page);
    let all = viewer::nodes(&mut rt);
    let corner = all.iter().find(|n| n["name"] == "Attack").unwrap();
    let said = corner["description"].as_str().unwrap();
    assert_eq!(said, "White: king a1, rook b2. Black: king c3.");
}

#[test]
fn chd061_pictures() {
    let go = |to: usize| {
        move |rt: &mut Runtime<App>| {
            let line = rt.state.state.game().main_line();
            rt.state.state.go_to(line[to]);
        }
    };
    viewer::pictures("chess", "game", || app(game(OPERA)), view, go(12));
    let chosen = |rt: &mut Runtime<App>| tap(rt, "d1");
    let pinned = || from_fen("3r2k1/5ppp/8/8/8/8/3Q1PPP/3R2K1 w - - 0 1");
    viewer::pictures("chess", "chosen", pinned, view, chosen);
    let becomes = |rt: &mut Runtime<App>| {
        tap(rt, "c7");
        tap(rt, "d8");
    };
    let pawn = || from_fen("3r2k1/2P2ppp/8/8/8/8/5PPP/6K1 w - - 0 1");
    viewer::pictures("chess", "becomes", pawn, view, becomes);
    let wide = || App {
        size: (1000.0, 860.0),
        ..app(ChessGame::default())
    };
    viewer::pictures("chess", "diagrams", wide, page, |_| {});
}

#[test]
#[cfg(all(feature = "themes", feature = "theme-projectious"))]
fn chd062_black_pieces_are_seen_in_every_theme() {
    use rune_kit_extended::rune::Color;
    use rune_kit_extended::rune_kit::{KitEnv, KitExt as _};
    use rune_kit_extended::view::theme_projectious::{self, AppearanceChoice};
    use rune_kit_extended::view::themes::color_themes;
    use rune_kit_extended::view::tokens::ChessTokens;
    let light = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b + 0.05;
    let mut kits: Vec<Kit> = color_themes().iter().map(|t| t.kit()).collect();
    kits.extend([false, true].map(Kit::neutral));
    let own = [
        AppearanceChoice::Light,
        AppearanceChoice::NavyDark,
        AppearanceChoice::DeepDark,
    ];
    kits.extend(own.map(|look| theme_projectious::kit(look, &KitEnv::new(false))));
    for kit in kits {
        let tokens = ChessTokens::derive(&kit);
        for square in [tokens.light, tokens.dark] {
            let ratio = light(square) / light(tokens.ink);
            assert!(ratio >= 4.5, "{ratio}");
            // A theme without contrast to spare gets a faint ground; the move is underlined, too.
            assert!(tokens.shown != kit.c.bg_base, "{ratio}");
            assert_eq!(square.a, 1.0);
        }
        for mark in tokens
            .marks
            .into_iter()
            .chain([tokens.chosen, tokens.check])
        {
            let ratio = light(tokens.light) / light(mark);
            assert!(ratio >= 3.0, "{ratio}");
        }
        let (text, ground) = (light(kit.c.text_base), light(tokens.shown));
        let ratio = text.max(ground) / text.min(ground);
        assert!(ratio >= 4.5, "{ratio}");
        // A theme without contrast to spare gets a faint ground; the move is underlined, too.
        assert!(tokens.shown != kit.c.bg_base, "{ratio}");
    }
}
