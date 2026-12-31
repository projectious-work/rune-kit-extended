//! The page `chess`: a game of 1858 with comments, a board to play on, and diagrams (`chess-diagrams@v1`).

use rune::{El, Tx, col, row};
use rune_kit_extended::model::chess::{
    ChessGame, ChessLimits, ChessMark, ChessPosition, ChessSide, ChessTint, Square,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::chess::{ChessDiagram, ChessEvent, ChessState, ChessView};

use super::patterns::{note, words};
use super::{Gallery, export, phone, space};

/// The height of a game, and on a phone, where the moves stand below the board.
const HEIGHT: f32 = 560.0;
const HIGH: f32 = 680.0;
/// The width of a diagram.
const DIAGRAM: f32 = 272.0;

/// The game that Paul Morphy won in an opera house. Its comments are written for this page.
const OPERA: &str = r#"[Event "Opera house"]
[Site "Paris"]
[Date "1858.??.??"]
[White "Paul Morphy"]
[Black "Duke Karl and Count Isouard"]
[Result "1-0"]
[ECO "C41"]

1. e4 e5 2. Nf3 d6 3. d4 Bg4?! {Black pins the knight, but has to give the bishop for it.}
(3... exd4 4. Nxd4 Nf6 5. Nc3 {is calmer.}) 4. dxe5 Bxf3 5. Qxf3 dxe5 6. Bc4 Nf6
7. Qb3 {[%csl Rb7,Rf7][%cal Gb3b7,Gc4f7] Two threats with one move.} 7... Qe7 8. Nc3
{White could take the pawn on b7 and brings a piece into play instead.} (8. Qxb7 Qb4+ {and the
queens go.}) 8... c6 9. Bg5 b5? 10. Nxb5! cxb5 11. Bxb5+ Nbd7 12. O-O-O Rd8 13. Rxd7! Rxd7
14. Rd1 Qe6 15. Bxd7+ Nxd7 16. Qb8+!! {[%cal Yb3b8] White gives the queen.} 16... Nxb8 17. Rd8#
{[%csl Re8]} 1-0
"#;

/// The games of the page.
pub struct Chess {
    games: [ChessState; 2],
    /// What the user did last with each.
    said: [String; 2],
}

impl Chess {
    /// The games as the page first shows them. `None` would be a mistake in this file.
    pub fn new() -> Option<Chess> {
        let mut read = ChessGame::parse(OPERA, &ChessLimits::default()).ok()?;
        let mut opera = ChessState::new("chess-game", read.pop()?);
        let seventh = opera.game().main_line().get(12).copied()?;
        opera.go_to(seventh);
        let both = [ChessSide::White, ChessSide::Black];
        Some(Chess {
            games: [
                opera,
                ChessState::new("chess-board", ChessGame::default()).plays(&both),
            ],
            said: [
                "Press a move, or go through the game with the arrow keys.".into(),
                "Drag a piece, or press it and then its square.".into(),
            ],
        })
    }
}

/// The state of the page. The page asks only while the games are there.
fn own(g: &Gallery) -> &Chess {
    g.chess.as_ref().unwrap_or_else(|| unreachable!())
}

fn own_mut(g: &mut Gallery) -> &mut Chess {
    g.chess.as_mut().unwrap_or_else(|| unreachable!())
}

fn told<const N: usize>(g: &mut Gallery, event: ChessEvent, _: &mut Tx) {
    let own = own_mut(g);
    let san = |at| own.games[N].game().san(at);
    own.said[N] = match event {
        ChessEvent::Played(at) => format!("Played: {}", san(at)),
        ChessEvent::Shown(at) if san(at).is_empty() => "Shown: the first position".into(),
        ChessEvent::Shown(at) => format!("Shown: {}", san(at)),
        ChessEvent::Changed => "The game was changed.".into(),
        // Also what a later version adds.
        _ => return,
    };
}

fn part<const N: usize>(state: &Gallery, k: &Kit, lead: &str) -> El {
    let Some(chess) = &state.chess else {
        return col();
    };
    let key = ["chess-game", "chess-board"][N];
    let view = ChessView::new(|g| &own(g).games[N], |g| &mut own_mut(g).games[N])
        .on_event(told::<N>)
        .build(state, k);
    let view = export::on(state, k, key, |g| &own(g).games[N], view);
    let high = if phone::compact(k).on { HIGH } else { HEIGHT };
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(words(k, lead))
        .child(col().h(high).self_stretch().child(view))
        .child(note(k, &format!("{key}/said"), &chess.said[N]))
}

/// The game with its comments and side lines.
pub fn game(state: &Gallery, k: &Kit) -> El {
    let lead = "Read from a PGN text. Side lines stand below the move that they replace.";
    part::<0>(state, k, lead)
}

/// A board on which both sides are the user's.
pub fn board(state: &Gallery, k: &Kit) -> El {
    let lead = "Both sides are yours. Go back and play another move, and it becomes a side line.";
    part::<1>(state, k, lead)
}

/// Four ways to print a position.
pub fn diagrams(_: &Gallery, k: &Kit) -> El {
    // Nothing shows only if a square or position in this file were wrong.
    printed(k).unwrap_or_else(col)
}

fn printed(k: &Kit) -> Option<El> {
    let read = |fen| ChessPosition::parse(fen).ok();
    let at = Square::named;
    let italian = read("r1bqk1nr/pppp1ppp/2n5/2b1p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4")?;
    let mate = read("kbK5/pp6/1P6/8/8/8/8/R7 w - - 0 1")?;
    let ending = read("8/2k5/8/2KP4/8/8/8/8 b - - 0 1")?;
    let smothered = read("6rk/5Npp/8/8/8/8/6PP/6K1 b - - 0 1")?;
    let shown = [
        ChessDiagram::new("The Italian Game", &italian)
            .marks([
                ChessMark::Square(at("f7")?, ChessTint::Red),
                ChessMark::Square(at("f2")?, ChessTint::Red),
                ChessMark::Arrow(at("c4")?, at("f7")?, ChessTint::Green),
                ChessMark::Arrow(at("c5")?, at("f2")?, ChessTint::Blue),
            ])
            .caption("Both bishops look at a weak pawn"),
        ChessDiagram::new("A problem by Paul Morphy", &mate)
            .print(true)
            .counts(true)
            .caption("Mate in two moves"),
        ChessDiagram::new("An ending of pawns, seen by Black", &ending)
            .flipped(true)
            .caption("Seen by Black, who holds the draw"),
        ChessDiagram::new("A smothered mate in the corner", &smothered)
            .area(at("e5")?, at("h8")?)
            .caption("Only the corner that matters"),
    ];
    let shown = shown.map(|one| col().w(DIAGRAM).child(one.width(DIAGRAM).build(k)));
    let page = col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(words(
            k,
            "In color with marks, as in a printed book, turned, and a part of the board.",
        ))
        .child(row().flex_wrap().gap(space::of(k).section).children(shown));
    Some(page)
}
