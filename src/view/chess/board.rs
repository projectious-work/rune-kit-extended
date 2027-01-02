//! The board: which squares show where, their drawing, and `ChessBoard`, which is played on.

use crate::view::tokens::Readable;
use rune::{El, col, row, text};
use rune_kit::Kit;

use super::link::Link;
use super::pieces::{circle, drawn, piece};
use super::spoken;
use super::state::{Becoming, ChessState};
use crate::model::chess::{
    ChessKind, ChessMark, ChessMove, ChessPiece, ChessPosition, ChessTint, Square,
};
use crate::view::messages::ChessMessages;
use crate::view::render::{ChessInk, chess_drawing, chess_input};
use crate::view::tokens::{ChessTokens, caption, measures};

/// The room of the names of files and ranks beside the board, in squares.
const MARGIN: f32 = 0.5;
/// What lines and dots on the board measure, in squares.
const ARROW: f32 = 0.14;
const HEAD: f32 = 0.42;
const FRAME: f32 = 0.08;
const DOT: f32 = 0.15;
const RING: f32 = 0.42;
/// The line around a printed board, in points.
const EDGE: f32 = 1.5;
/// How much of a mark covers what is below it.
const COVERS: f32 = 0.75;
const TINTS: f32 = 0.5;
/// The lines that fill a dark square of a printed board.
const HATCHES: u8 = 6;

/// The part of the board that shows, and which side is at the bottom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Field {
    pub(super) files: [u8; 2],
    pub(super) ranks: [u8; 2],
    pub(super) flipped: bool,
}

impl Field {
    pub(super) const WHOLE: Field = Field {
        files: [0, 7],
        ranks: [0, 7],
        flipped: false,
    };

    /// The squares between two corners.
    pub(super) fn between(a: Square, b: Square) -> Field {
        let sorted = |a: u8, b: u8| [a.min(b), a.max(b)];
        Field {
            files: sorted(a.file(), b.file()),
            ranks: sorted(a.rank(), b.rank()),
            flipped: false,
        }
    }

    pub(super) fn columns(&self) -> u8 {
        self.files[1] - self.files[0] + 1
    }

    pub(super) fn rows(&self) -> u8 {
        self.ranks[1] - self.ranks[0] + 1
    }

    /// The square in a column from the left and a row from the top.
    pub(super) fn square(&self, column: u8, line: u8) -> Option<Square> {
        if column >= self.columns() || line >= self.rows() {
            return None;
        }
        if self.flipped {
            Square::new(self.files[1] - column, self.ranks[0] + line)
        } else {
            Square::new(self.files[0] + column, self.ranks[1] - line)
        }
    }

    /// The column and row of a square, also of one that does not show.
    fn place(&self, square: Square) -> [f32; 2] {
        let [x, y] = [f32::from(square.file()), f32::from(square.rank())];
        if self.flipped {
            [f32::from(self.files[1]) - x, y - f32::from(self.ranks[0])]
        } else {
            [x - f32::from(self.files[0]), f32::from(self.ranks[1]) - y]
        }
    }

    fn shows(&self, square: Square) -> bool {
        (self.files[0]..=self.files[1]).contains(&square.file())
            && (self.ranks[0]..=self.ranks[1]).contains(&square.rank())
    }

    /// The square at a point of a board of this size.
    pub(super) fn at(&self, [x, y]: [f32; 2], [width, height]: [f32; 2]) -> Option<Square> {
        let (across, down) = (
            x / width * f32::from(self.columns()),
            y / height * f32::from(self.rows()),
        );
        // Also false for a board that has no size yet.
        if across >= 0.0 && down >= 0.0 {
            self.square(across as u8, down as u8)
        } else {
            None
        }
    }
}

/// All that one drawing of a board shows.
#[derive(Clone, Debug, Default)]
pub(super) struct Shown {
    pub(super) position: ChessPosition,
    pub(super) marks: Vec<ChessMark>,
    pub(super) last: Option<ChessMove>,
    pub(super) print: bool,
    pub(super) chosen: Option<Square>,
    pub(super) targets: Vec<Square>,
    /// The square of the keyboard while the board has the focus.
    pub(super) cursor: Option<Square>,
    /// A piece that hangs at the pointer and is not drawn on its square.
    pub(super) lifted: Option<Square>,
}

/// A drawing on its way.
struct Pen<'a> {
    field: Field,
    tokens: &'a ChessTokens,
    /// The edges of the columns and rows, on whole pixels.
    x: Vec<f32>,
    y: Vec<f32>,
    side: f32,
    out: Vec<ChessInk>,
}

impl Pen<'_> {
    /// Left, top, width and height of a square.
    fn cell(&self, square: Square) -> Option<[f32; 4]> {
        if !self.field.shows(square) {
            return None;
        }
        let [column, line] = self.field.place(square).map(|v| v as usize);
        let (x, y) = (self.x.get(column)?, self.y.get(line)?);
        let (right, below) = (self.x.get(column + 1)?, self.y.get(line + 1)?);
        Some([*x, *y, right - x, below - y])
    }

    fn middle(&self, square: Square) -> [f32; 2] {
        self.field.place(square).map(|v| (v + 0.5) * self.side)
    }

    fn fill(&mut self, square: Square, color: rune::Color) {
        self.out
            .extend(self.cell(square).map(|at| ChessInk::Box(at, color)));
    }

    /// A line along the inside of a square.
    fn frame(&mut self, square: Square, width: f32, inset: f32, color: rune::Color) {
        if let Some([x, y, w, h]) = self.cell(square) {
            let by = inset + width / 2.0;
            let (left, top, right, below) = (x + by, y + by, x + w - by, y + h - by);
            let corners = vec![[left, top], [right, top], [right, below], [left, below]];
            self.out.push(ChessInk::Line(corners, true, width, color));
        }
    }

    fn squares(&mut self, print: bool) {
        for square in Square::all() {
            let Some([x, y, w, h]) = self.cell(square) else {
                continue;
            };
            if !print {
                let color = if square.is_light() {
                    self.tokens.light
                } else {
                    self.tokens.dark
                };
                self.fill(square, color);
                continue;
            }
            let [ground, lines] = self.tokens.print;
            self.fill(square, ground);
            if square.is_light() {
                continue;
            }
            let step = w / f32::from(HATCHES);
            for at in 1..2 * HATCHES {
                let along = f32::from(at) * step;
                let (first, second) = if along <= w {
                    ([x, y + along], [x + along, y])
                } else {
                    ([x + along - w, y + h], [x + w, y + along - w])
                };
                let width = (w * 0.02).max(0.75);
                self.out
                    .push(ChessInk::Line(vec![first, second], false, width, lines));
            }
        }
    }

    fn arrow(&mut self, from: Square, to: Square, color: rune::Color) {
        if from == to || !self.field.shows(from) || !self.field.shows(to) {
            return;
        }
        let ([ax, ay], [bx, by]) = (self.middle(from), self.middle(to));
        let long = (bx - ax).hypot(by - ay);
        let [dx, dy] = [(bx - ax) / long, (by - ay) / long];
        let (half, head) = (ARROW * self.side / 2.0, HEAD * self.side);
        let at = |along: f32, beside: f32| {
            [ax + dx * along - dy * beside, ay + dy * along + dx * beside]
        };
        let (start, neck) = (0.3 * self.side, long - head);
        let corners = vec![
            at(start, -half),
            at(neck, -half),
            at(neck, -head * 0.55),
            at(long, 0.0),
            at(neck, head * 0.55),
            at(neck, half),
            at(start, half),
        ];
        self.out.push(ChessInk::Fill(corners, color));
    }

    fn all(&mut self, shown: &Shown) {
        let tokens = self.tokens;
        self.squares(shown.print);
        let edge = self.x.last().zip(self.y.last());
        if let Some((right, below)) = edge.filter(|_| shown.print) {
            // On paper only a line tells where the light squares end.
            let by = EDGE / 2.0;
            let (right, below) = (right - by, below - by);
            let corners = vec![[by, by], [right, by], [right, below], [by, below]];
            self.out
                .push(ChessInk::Line(corners, true, EDGE, tokens.ink));
        }
        if let Some(mv) = shown.last {
            self.fill(mv.from, tokens.last);
            self.fill(mv.to, tokens.last);
        }
        for mark in &shown.marks {
            if let ChessMark::Square(at, tint) = mark {
                self.fill(*at, color(tokens, *tint).alpha(TINTS));
            }
        }
        if let Some(king) = shown.position.check() {
            self.frame(king, FRAME * self.side, 0.0, tokens.check);
        }
        if let Some(chosen) = shown.chosen {
            self.fill(chosen, tokens.chosen.alpha(TINTS));
            self.frame(chosen, FRAME * self.side, 0.0, tokens.chosen);
        }
        for target in &shown.targets {
            let middle = self.middle(*target);
            // What can be taken gets a ring around the piece, an empty square a dot.
            if shown.position.piece(*target).is_some() {
                let ring = circle(middle, RING * self.side);
                self.out
                    .push(ChessInk::Line(ring, true, FRAME * self.side, tokens.chosen));
            } else {
                let dot = circle(middle, DOT * self.side);
                self.out.push(ChessInk::Fill(dot, tokens.chosen));
            }
        }
        for (square, piece) in shown.position.pieces() {
            if let Some([x, y, ..]) = self.cell(square).filter(|_| shown.lifted != Some(square)) {
                drawn(piece, [x, y], self.side, tokens, &mut self.out);
            }
        }
        for mark in &shown.marks {
            if let ChessMark::Arrow(from, to, tint) = mark {
                self.arrow(*from, *to, color(tokens, *tint).alpha(COVERS));
            }
        }
        if let Some(cursor) = shown.cursor {
            // Dark beside light is seen on every square.
            self.frame(cursor, 2.0, 0.0, tokens.ink);
            self.frame(cursor, 2.0, 2.0, tokens.paper);
        }
    }
}

fn color(tokens: &ChessTokens, tint: ChessTint) -> rune::Color {
    tokens.marks[tint as usize]
}

/// The drawing of a board, which fills its parent.
pub(super) fn picture(field: Field, shown: Shown, kit: &Kit) -> El {
    let tokens = kit.ext::<ChessTokens>().into_owned();
    chess_drawing(move |[width, height], scale| {
        let edges = |count: u8, long: f32| {
            let edge = |at: u8| f32::from(at) * long / f32::from(count);
            let snap = |v: f32| (v * scale).round() / scale;
            (0..=count).map(|at| snap(edge(at))).collect()
        };
        let mut pen = Pen {
            field,
            tokens: &tokens,
            x: edges(field.columns(), width),
            y: edges(field.rows(), height),
            side: width / f32::from(field.columns()),
            out: Vec::new(),
        };
        pen.all(&shown);
        pen.out
    })
}

/// A board and, unless they are left out, the names of ranks and files beside it. It is as
/// large as its room allows, up to `most` points wide.
pub(super) fn framed(board: El, field: Field, names: bool, most: f32, kit: &Kit) -> El {
    let (columns, rows) = (f32::from(field.columns()), f32::from(field.rows()));
    let board = col().self_stretch().grow(columns).w(0.0).child(board);
    let margin = if names { MARGIN } else { 0.0 };
    let ratio = (columns + margin) / (rows + margin);
    let mut around = col().w_full().aspect_fit(ratio);
    if most.is_finite() {
        // In a column of any height the width alone would not bound the board.
        around = around.max_w(most).max_h(most / ratio);
    }
    if !names {
        return around.child(row().self_stretch().grow(1.0).h(0.0).child(board));
    }
    let name = |said: String| {
        row().grow(1.0).items_center().justify_center().child(
            text(said)
                .readable(kit)
                .font(caption(kit))
                .color(kit.c.text_muted)
                .a11y_hidden(),
        )
    };
    let files = (0..field.columns()).filter_map(|at| field.square(at, 0));
    let files = files.map(|s| {
        name(char::from(b'a' + s.file()).to_string())
            .w(0.0)
            .self_stretch()
    });
    let ranks = (0..field.rows()).filter_map(|at| field.square(0, at));
    let ranks = ranks.map(|s| name((s.rank() + 1).to_string()).h(0.0).self_stretch());
    let ranks = col().self_stretch().w(0.0).grow(MARGIN).children(ranks);
    let above = row().self_stretch().h(0.0).grow(rows);
    let below = row().self_stretch().h(0.0).grow(MARGIN);
    let files = row().self_stretch().w(0.0).grow(columns).children(files);
    around
        .child(above.child(ranks).child(board))
        .child(below.child(row().w(0.0).grow(MARGIN)).child(files))
}

/// The board of the shown position. A player drags a piece, or presses it and then its square, or goes with
/// the arrow keys and Enter. Only moves that the rules allow are made.
///
/// ```
/// # use rune_kit_extended::model::chess::{ChessGame, ChessSide};
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::chess::{ChessBoard, ChessState};
/// struct App {
///     game: ChessState,
/// }
/// let state = ChessState::new("game", ChessGame::default()).plays(&[ChessSide::White]);
/// let app = App { game: state };
/// let board = ChessBoard::new(|a: &App| &a.game, |a: &mut App| &mut a.game);
/// let element = board.build(&app, &Kit::neutral(false));
/// ```
#[must_use = "build gives the element"]
pub struct ChessBoard<S> {
    pub(super) link: Link<S>,
    names: bool,
    print: bool,
    /// Infinite where the height of its place bounds the board too.
    pub(super) width: f32,
}

/// The width of a board unless the host sets another.
const WIDTH: f32 = 480.0;

impl<S: 'static> ChessBoard<S> {
    /// The board of the host's state.
    pub fn new(
        get: fn(&S) -> &ChessState,
        get_mut: fn(&mut S) -> &mut ChessState,
    ) -> ChessBoard<S> {
        ChessBoard {
            link: Link {
                get,
                get_mut,
                emit: None,
            },
            names: true,
            print: false,
            width: WIDTH,
        }
    }

    /// Whether the names of files and ranks stand beside the board; on unless turned off.
    pub fn coordinates(mut self, on: bool) -> Self {
        self.names = on;
        self
    }

    /// Draws the board as in a printed book: dark squares are filled with lines.
    pub fn print(mut self, on: bool) -> Self {
        self.print = on;
        self
    }

    /// The most points that the board is wide, 480 unless said otherwise.
    pub fn width(mut self, points: f32) -> Self {
        if points.is_finite() {
            self.width = points.max(64.0);
        }
        self
    }

    /// Reports what the user did, after the state has it.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, super::ChessEvent, &mut rune::Tx) + 'static,
    ) -> Self {
        self.link.emit = Some(std::rc::Rc::new(f));
        self
    }

    /// The element. It is as wide as its room allows.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let state = (self.link.get)(s);
        self.element(state, kit, true)
    }

    pub(super) fn element(&self, state: &ChessState, kit: &Kit, live: bool) -> El {
        let messages = kit.ext::<ChessMessages>();
        let layout = measures(kit);
        let field = state.field();
        let position = state.game().position(state.at());
        let targets: Vec<Square> = state.targets().iter().map(|mv| mv.to).collect();
        let shown = Shown {
            position: position.clone(),
            marks: state.game().marks(state.at()).to_vec(),
            last: state.game().move_at(state.at()),
            print: self.print,
            chosen: state.chosen,
            targets: targets.clone(),
            cursor: (state.focused && state.becoming.is_none()).then_some(state.cursor),
            lifted: state.chosen.filter(|_| state.held.is_some()),
        };
        let key = |square: Square| format!("{}/square/{square}", state.key);
        let line = |line: u8| {
            let squares = (0..8).filter_map(|column| field.square(column, line));
            let squares = squares.map(|at| {
                let target = targets.contains(&at);
                col()
                    .key(key(at))
                    .w(0.0)
                    .grow(1.0)
                    .self_stretch()
                    .role("gridcell")
                    .label(spoken::square(&messages, at, position.piece(at), target))
                    .a11y_selected(state.chosen == Some(at))
            });
            row()
                .role("row")
                .self_stretch()
                .h(0.0)
                .grow(1.0)
                .children(squares)
        };
        let current = match &state.becoming {
            Some(becoming) => format!("{}/becomes/{}", state.key, becoming.at),
            None => key(state.cursor),
        };
        let mut board = col()
            .key(format!("{}/board", state.key))
            .role("grid")
            .label(messages.board.clone())
            .description(spoken::state(&messages, position))
            .w_full()
            .h(0.0)
            .grow(1.0)
            .child(picture(field, shown, kit).absolute(0.0, 0.0))
            .children((0..8).map(line));
        if live {
            let (touch, keys, focus) = (self.link.clone(), self.link.clone(), self.link.get_mut);
            let sized = self.link.get_mut;
            let said = messages.clone().into_owned();
            let words = said.clone();
            board = chess_input(
                board
                    .focusable(true)
                    .active_descendant(current)
                    .focus_ring(layout.focus_width, layout.focus_width, kit.c.border_focus)
                    .on_key(move |s: &mut S, event, tx| keys.board_key(s, event, &words, tx))
                    .on_focus_change(move |s: &mut S, on, _| focus(s).focused = on),
                move |s: &mut S, touched, tx| touch.touched(s, touched, &said, tx),
                move |s: &mut S, size| sized(s).size = size,
            );
        }
        let side = state.size[0] / 8.0;
        let held = state
            .held
            .zip(state.chosen.and_then(|at| position.piece(at)));
        if let Some(([x, y], held)) = held {
            let tokens = kit.ext::<ChessTokens>();
            let hangs = col().size(side, side).child(piece(held, &tokens));
            board = board.child(hangs.absolute(x - side / 2.0, y - side / 2.0).inert());
        }
        if let Some(becoming) = &state.becoming {
            board = board.child(self.choice(state, becoming, kit, &messages));
        }
        framed(board, field, self.names, self.width, kit)
    }

    /// What a pawn can become, on the squares below that on which it arrives.
    fn choice(
        &self,
        state: &ChessState,
        becoming: &Becoming,
        kit: &Kit,
        messages: &ChessMessages,
    ) -> El {
        let layout = measures(kit);
        let tokens = kit.ext::<ChessTokens>();
        let side = state.size[0] / 8.0;
        let [x, y] = state.field().place(becoming.mv.to);
        let top = if y > 0.0 {
            state.size[1] - 4.0 * side
        } else {
            0.0
        };
        let owner = state.game().position(state.at()).turn();
        let choices = ChessKind::PROMOTIONS.into_iter().enumerate();
        let choices = choices.map(|(at, kind)| {
            let link = self.link.clone();
            let mut choice = col()
                .key(format!("{}/becomes/{at}", state.key))
                .size(side, side)
                .role("option")
                .label(spoken::kind(messages, kind).to_owned())
                .a11y_selected(at == becoming.at)
                .focusable(false)
                .preserve_focus_on_press(true)
                .radius(layout.shape.control)
                .child(piece(ChessPiece { side: owner, kind }, &tokens));
            if at == becoming.at {
                choice = choice
                    .fill(tokens.light)
                    .border(layout.shape.line_strong, kit.c.border_focus);
            }
            let said = messages.clone();
            choice.on_press(move |s: &mut S, tx: &mut rune::Tx| link.become_kind(s, at, &said, tx))
        });
        col()
            .key(format!("{}/becomes", state.key))
            .role("listbox")
            .label(messages.promotion.clone())
            .absolute(x * side, top)
            .fill(tokens.paper)
            .radius(layout.shape.control)
            .border(layout.shape.line, tokens.ink)
            .children(choices)
    }
}
