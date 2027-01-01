//! The page `chess`: a game of 1858 with comments, a board to play on, and diagrams (`chess-diagrams@v1`).

use rune::{El, Tx, col, row};
use rune_kit_extended::model::chess::{
    ChessGame, ChessLimits, ChessMark, ChessPosition, ChessSide, Ply, Square,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::chess::{ChessDiagram, ChessEvent, ChessState, ChessView};

use super::patterns::{note, words};
use super::written::{self, COLUMN_ROWS, Kind, Several, Written};
use super::{Gallery, export, layout, phone, space};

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

/// Texts with games. The page shows the first one.
static GAME: Kind<Vec<ChessGame>> = Kind {
    label: "Game in PGN",
    read: |text| {
        let read = ChessGame::parse(text, &ChessLimits::default());
        let mut games = read.map_err(|error| error.mistake(text, &str::to_owned))?;
        if games.is_empty() {
            games.push(ChessGame::default());
        }
        Ok(games)
    },
    suggest: |text, caret| ChessGame::suggest(text, caret, &str::to_owned),
    hints: |_| ChessGame::hints(&str::to_owned),
};

/// Texts with a position and what is drawn on it.
type Printed = (ChessPosition, Vec<ChessMark>);
static POSITION: Kind<Printed> = Kind {
    label: "Position in FEN",
    read: |text| ChessPosition::read(text).map_err(|error| error.mistake(text, &str::to_owned)),
    suggest: |text, caret| ChessPosition::suggest(text, caret, &str::to_owned),
    hints: |_| ChessPosition::hints(&str::to_owned),
};

/// The names of the diagrams, what stands below them, and their texts.
const PRINTED: [(&str, &str, &str); 4] = [
    (
        "The Italian Game",
        "Both bishops look at a weak pawn",
        "r1bqk1nr/pppp1ppp/2n5/2b1p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4
[%csl Rf7,Rf2]
[%cal Gc4f7,Bc5f2]",
    ),
    (
        "A problem by Paul Morphy",
        "Mate in two moves",
        "kbK5/pp6/1P6/8/8/8/8/R7 w - - 0 1",
    ),
    (
        "An ending of pawns, seen by Black",
        "Seen by Black, who holds the draw",
        "8/2k5/8/2KP4/8/8/8/8 b - - 0 1",
    ),
    (
        "A smothered mate in the corner",
        "Only the corner that matters",
        "6rk/5Npp/8/8/8/8/6PP/6K1 b - - 0 1",
    ),
];

/// The games of the page.
pub struct Chess {
    games: [ChessState; 2],
    /// The text of each game. A move on the board is written into it.
    texts: [Written<Vec<ChessGame>>; 2],
    /// The games of each text when it was last without a mistake, and the place that was shown then.
    read: [(Vec<ChessGame>, Ply); 2],
    printed: Several<Printed>,
    /// What the user did last with each.
    said: [String; 2],
}

impl Chess {
    /// The games as the page first shows them. `None` would be a mistake in this file.
    pub fn new() -> Option<Chess> {
        let mut texts = [
            Written::new(&GAME, OPERA.trim_start()).with_help(),
            Written::new(&GAME, ChessGame::default().pgn()),
        ];
        let games = texts[0].read()?;
        let mut opera = ChessState::new("chess-game", games.first()?.clone());
        let seventh = opera.game().main_line().get(12).copied()?;
        opera.go_to(seventh);
        let both = [ChessSide::White, ChessSide::Black];
        Some(Chess {
            games: [
                opera,
                ChessState::new("chess-board", ChessGame::default()).plays(&both),
            ],
            texts,
            read: [(games, seventh), (vec![ChessGame::default()], Ply::START)],
            printed: Several::new(&POSITION, PRINTED.map(|(_, _, text)| text))?,
            said: [
                "Press a move, or go through the game with the arrow keys.".into(),
                "Drag a piece, or press it and then its square.".into(),
            ],
        })
    }

    /// Shows the text of a game after a change, at the move before the caret.
    fn typed(&mut self, at: usize) {
        let Some(games) = self.texts[at].read() else {
            return;
        };
        let Some(game) = games.first().cloned() else {
            return;
        };
        self.read[at].0 = games;
        let (text, caret) = (self.texts[at].text(), self.texts[at].draft.caret());
        let place = ChessGame::place_at(text, caret, &ChessLimits::default());
        self.games[at].edit(|own| *own = game);
        if let Some(place) = place {
            self.games[at].go_to(place);
        }
        self.read[at].1 = self.games[at].at();
        self.said[at] = "Shown: the move before the caret".into();
    }

    /// Writes what was done on the board into the text, in front of its further games. While the text has
    /// a mistake, the board goes back instead, and the answer is `false`.
    fn write(&mut self, at: usize) -> bool {
        let (games, place) = &mut self.read[at];
        if self.texts[at].draft.mistake().is_some() {
            let (first, place) = (games.first().cloned().unwrap_or_default(), *place);
            self.games[at].edit(|own| *own = first);
            self.games[at].go_to(place);
            return false;
        }
        games.splice(..1, [self.games[at].game().clone()]);
        *place = self.games[at].at();
        let all: Vec<String> = games.iter().map(ChessGame::pgn).collect();
        self.texts[at].rewrite(&all.join("\n"));
        true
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
    let changed = matches!(event, ChessEvent::Played(_) | ChessEvent::Changed);
    if changed && !own.write(N) {
        own.said[N] = "Correct the text first; the move was taken back.".into();
        return;
    }
    own.read[N].1 = own.games[N].at();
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
    let text = written::editor(
        state,
        k,
        (&format!("{key}/pgn"), COLUMN_ROWS),
        &chess.texts[N],
        |g| Some(&mut own_mut(g).texts[N]),
        |g| own_mut(g).typed(N),
    );
    let high = if phone::compact(k).on { HIGH } else { HEIGHT };
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(words(k, lead))
        .child(layout::with_values(
            k,
            col().h(high).self_stretch().child(view),
            text,
        ))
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
pub fn diagrams(state: &Gallery, k: &Kit) -> El {
    let Some(chess) = &state.chess else {
        return col();
    };
    let shown = (0..PRINTED.len()).map(|at| diagram(state, k, chess, at));
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(words(
            k,
            "In color with marks, as in a printed book, turned, and a part of the board.",
        ))
        .child(
            row()
                .flex_wrap()
                .items_start()
                .gap(space::of(k).section)
                .children(shown.collect::<Vec<_>>()),
        )
}

/// One of the diagrams, with its text below it if that is open.
fn diagram(state: &Gallery, k: &Kit, chess: &Chess, at: usize) -> El {
    let (name, caption, _) = PRINTED[at];
    let (position, marks) = chess.printed.value(at);
    let shown = ChessDiagram::new(name, position)
        .marks(marks.clone())
        .caption(caption);
    let shown = match (at, Square::named("e5"), Square::named("h8")) {
        (1, ..) => shown.print(true).counts(true),
        (2, ..) => shown.flipped(true),
        (3, Some(from), Some(to)) => shown.area(from, to),
        _ => shown,
    };
    let key = format!("chess-diagram-{at}");
    let text = chess.printed.parts(
        state,
        k,
        (&key, name),
        at,
        |g| &mut own_mut(g).printed,
        |_, _| {},
    );
    col()
        .w(DIAGRAM)
        .gap(space::of(k).related)
        .child(shown.width(DIAGRAM).build(k))
        .children(text)
}
