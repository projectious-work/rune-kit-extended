//! `ChessView`: a game with its board, its players, its moves and the buttons to go through it.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, Icon, LiveRegion, TextStyle, Tx, col, row, text};
use rune_kit::{Kit, glyphs};

use super::board::ChessBoard;
use super::link::{Emit, Link, Step};
use super::moves::{ChessMoves, STRONG};
use super::spoken;
use super::state::{ChessEvent, ChessState};
use crate::model::base::Id;
use crate::model::base::effort::Room;
use crate::model::chess::{ChessSide, Ply};
use crate::view::messages::ChessMessages;
use crate::view::patterns::{Act, FoldedLine, ToolItem};
use crate::view::tokens::{ChessTokens, caption, measures, text_roles};

/// From this width on the moves stand beside the board.
const BESIDE: f32 = 640.0;
/// The least height of the moves below the board, and the most that the board takes of the whole.
const LEAST: f32 = 120.0;
const PART: f32 = 0.6;
/// The size of the disc that tells a side.
const DISC: f32 = 12.0;

/// Two arrows around a board.
static TURN: Icon = Icon {
    name: "chess-turn",
    view: 16.0,
    body: r#"<path d="M5 13V3.2M2.6 5.6L5 3.2L7.4 5.6M11 3V12.8M8.6 10.4L11 12.8L13.4 10.4" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// A game to go through and to play on: the board, whose move it is, the players, and the moves beside the
/// board or, where there is no room, below it. It takes the size its parent gives it, so that parent needs
/// a height.
///
/// ```
/// # use rune_kit_extended::model::chess::{ChessGame, ChessLimits};
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::chess::{ChessState, ChessView};
/// struct App {
///     game: ChessState,
/// }
/// let mut games = ChessGame::parse("1. e4 e5 2. Nf3 Nc6 *", &ChessLimits::default())?;
/// let app = App { game: ChessState::new("game", games.remove(0)) };
/// let element = ChessView::new(|a: &App| &a.game, |a: &mut App| &mut a.game)
///     .build(&app, &Kit::neutral(false));
/// # Ok::<(), rune_kit_extended::model::chess::ChessError>(())
/// ```
#[must_use = "build gives the element"]
pub struct ChessView<S> {
    board: ChessBoard<S>,
    moves: ChessMoves<S>,
}

impl<S: 'static> ChessView<S> {
    /// The view of the host's state.
    pub fn new(get: fn(&S) -> &ChessState, get_mut: fn(&mut S) -> &mut ChessState) -> ChessView<S> {
        ChessView {
            board: ChessBoard::new(get, get_mut),
            moves: ChessMoves::new(get, get_mut),
        }
    }

    /// Whether the names of files and ranks stand beside the board; on unless turned off.
    pub fn coordinates(mut self, on: bool) -> Self {
        self.board = self.board.coordinates(on);
        self
    }

    /// Draws the board as in a printed book: dark squares are filled with lines.
    pub fn print(mut self, on: bool) -> Self {
        self.board = self.board.print(on);
        self
    }

    /// Names the pieces in the moves by the letters of the language instead of small figures.
    pub fn letters(mut self, on: bool) -> Self {
        self.moves = self.moves.letters(on);
        self
    }

    /// Reports what the user did, after the state has it.
    pub fn on_event(mut self, f: impl Fn(&mut S, ChessEvent, &mut Tx) + 'static) -> Self {
        let emit: Emit<S> = Rc::new(f);
        self.board.link.emit = Some(Rc::clone(&emit));
        self.moves.link.emit = Some(emit);
        self
    }

    /// The element. An open menu of its buttons is part of it, which a page that scrolls may cut off;
    /// [`Self::build_in`] puts it above all.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let mut layer = Vec::new();
        let view = self.build_in(s, kit, &mut layer);
        view.children(layer)
    }

    /// Like [`Self::build`], with an open menu in `layer`, which the host draws last.
    pub fn build_in(mut self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let link = self.board.link.clone();
        let state = (link.get)(s);
        let layout = measures(kit);
        let messages = kit.ext::<ChessMessages>().into_owned();
        let room = Room::new();
        let [wide, high] = state.whole;
        let beside = wide >= BESIDE;
        self.board.width = if beside {
            f32::INFINITY
        } else {
            wide.min(high * PART).max(64.0)
        };
        let player = |side| player(state, side, &room, kit, &messages);
        let (above, below) = if state.is_flipped() {
            (ChessSide::White, ChessSide::Black)
        } else {
            (ChessSide::Black, ChessSide::White)
        };
        let told = text(spoken::state(&messages, state.game().position(state.at())))
            .readable(kit)
            .role("status")
            .font(caption(kit))
            .color(kit.c.text_muted)
            .single_line();
        let board = col()
            .self_stretch()
            .w_full()
            .min_h(0.0)
            .gap(layout.space.control)
            .child(player(above))
            .child(self.board.element(state, kit, true))
            .child(
                row()
                    .w_full()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(layout.space.related)
                    .child(player(below))
                    .child(told),
            );
        let event = spoken::event(&room, state.game()).map(|event| {
            text(event)
                .readable(kit)
                .font(caption(kit))
                .color(kit.c.text_muted)
                .w_full()
                .wrap()
                .max_lines(2)
        });
        let moves = col()
            .self_stretch()
            .min_w(0.0)
            .gap(layout.space.related)
            .children(event)
            .child(self.moves.build(s, kit))
            .child(tools(&link, state, kit, layer, &messages));
        let sized = link.get_mut;
        let mut root = if beside {
            row()
                .gap(layout.space.section)
                .child(board.w(0.0).grow(3.0))
                .child(moves.w(0.0).grow(2.0))
        } else {
            // The board leaves the moves their room.
            col()
                .gap(layout.space.group)
                .child(board)
                .child(moves.w_full().grow(1.0).min_h(LEAST))
        };
        root = root
            .key(state.key.clone())
            .role("group")
            .label(room.text(spoken::title(kit, state.game())))
            .w_full()
            .min_w(0.0)
            .min_h(0.0)
            .grow(1.0)
            .self_stretch();
        root.on_layout_tx(move |s: &mut S, [_, _, width, height], tx| {
            let whole = &mut sized(s).whole;
            if *whole == [width, height] {
                tx.live_only();
            } else {
                *whole = [width, height];
            }
        })
    }
}

/// The name of a player with the sign of the side and the rating, or the name of the side.
fn player(
    state: &ChessState,
    side: ChessSide,
    room: &Room,
    kit: &Kit,
    messages: &ChessMessages,
) -> El {
    let (layout, roles) = (measures(kit), text_roles(kit));
    let tokens = kit.ext::<ChessTokens>();
    let (tag, elo, ground) = match side {
        ChessSide::White => ("White", "WhiteElo", tokens.paper),
        ChessSide::Black => ("Black", "BlackElo", tokens.ink),
    };
    let name = state
        .game()
        .tag(tag)
        .unwrap_or(spoken::side(messages, side));
    let rating = state.game().tag(elo).map(|elo| {
        text(room.text(elo.to_owned()))
            .readable(kit)
            .font(caption(kit))
            .color(kit.c.text_muted)
            .single_line()
    });
    row()
        .min_w(0.0)
        .items_center()
        .gap(layout.space.control)
        .child(
            col()
                .size(DISC, DISC)
                .radius(layout.shape.full)
                .fill(ground)
                .border(layout.shape.line_strong, kit.c.icon_muted)
                .a11y_hidden(),
        )
        .child(
            text(room.text(name.to_owned()))
                .readable(kit)
                .font(TextStyle {
                    weight: STRONG,
                    ..roles.style(roles.body)
                })
                .color(kit.c.text_base)
                .min_w(0.0)
                .truncate(),
        )
        .children(rating)
}

/// The buttons that go through the game, and those that copy and change it.
fn tools<S: 'static>(
    link: &Link<S>,
    state: &ChessState,
    kit: &Kit,
    layer: &mut Vec<El>,
    messages: &ChessMessages,
) -> El {
    let (game, at) = (state.game(), state.at());
    let get_mut = link.get_mut;
    let mut line = FoldedLine::actions(&state.key, kit, move |s: &mut S| &mut get_mut(s).tools);
    let step = |step: Step| -> Act<S> {
        let (link, words) = (link.clone(), messages.clone());
        Rc::new(move |s, tx| link.step(s, step, &words, tx))
    };
    let (starts, ends) = (at == Ply::START, game.after(at).is_empty());
    for (part, name, icon, ended, way) in [
        (
            "first",
            &messages.first,
            &glyphs::CHEVRONS_LEFT,
            starts,
            Step::First,
        ),
        (
            "previous",
            &messages.previous,
            &glyphs::CHEVRON_LEFT,
            starts,
            Step::Previous,
        ),
        (
            "next",
            &messages.next,
            &glyphs::CHEVRON_RIGHT,
            ends,
            Step::Next,
        ),
        (
            "last",
            &messages.last,
            &glyphs::CHEVRONS_RIGHT,
            ends,
            Step::Last,
        ),
    ] {
        let item = ToolItem::action(Id::new(part), name.clone());
        line = line.tool(item.icon_only(icon).keep(4).ended(ended), step(way));
    }
    let flip = ToolItem::switch(Id::new("flip"), messages.flip.clone(), state.is_flipped());
    line = line.tool(
        flip.icon_only(&TURN).keep(3),
        Rc::new(move |s, _| {
            let state = get_mut(s);
            state.set_flipped(!state.is_flipped());
        }),
    );
    if state.can_undo() {
        let undo = ToolItem::action(Id::new("undo"), messages.undo.clone()).keep(2);
        line = line.tool(undo, change(link, ChessState::undo));
    }
    let menu = |part: &str, name: &String| ToolItem::action(Id::new(part), name.clone()).in_menu();
    let copy = |make: fn(&ChessState) -> String| -> Act<S> {
        let (get, said) = (link.get, messages.copied.clone());
        Rc::new(move |s: &mut S, tx: &mut Tx| {
            tx.copy(make(get(s)));
            tx.announce(said.clone(), LiveRegion::Polite);
        })
    };
    line = line
        .tool(
            menu("copy-position", &messages.copy_position),
            copy(|state| state.game().position(state.at()).fen()),
        )
        .tool(
            menu("copy-game", &messages.copy_game),
            copy(|state| state.game().pgn()),
        );
    if state.plays_any() {
        let promote = menu("promote", &messages.promote).disabled(game.is_main(at));
        let remove = menu("remove", &messages.remove).disabled(starts);
        line = line
            .tool(
                promote,
                change(link, |state| {
                    state.change(|game, at| {
                        game.promote(at);
                        at
                    });
                }),
            )
            .tool(
                remove,
                change(link, |state| {
                    state.change(|game, at| game.remove(at).unwrap_or(at));
                }),
            );
    }
    line.build(&state.tools, kit, layer)
}

fn change<S: 'static>(link: &Link<S>, change: fn(&mut ChessState)) -> Act<S> {
    let link = link.clone();
    Rc::new(move |s, tx| {
        change((link.get_mut)(s));
        link.follow(s, tx);
        if let Some(emit) = link.emit.clone() {
            emit(s, ChessEvent::Changed, tx);
        }
    })
}
