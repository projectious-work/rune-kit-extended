//! `ChessMoves`: the moves of a game with side lines and comments, as a book sets them.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{
    El, GrowthSpec, InlineAlign, InlineBox, Link as TextLink, ScrollSpec, Span, TextStyle, col,
    rich,
};
use rune_kit::Kit;

use super::link::Link;
use super::pieces::piece;
use super::spoken;
use super::state::{ChessEvent, ChessState};
use crate::model::base::effort::Room;
use crate::model::chess::{
    ChessGame, ChessKind, ChessLine, ChessPiece, ChessResult, ChessSide, ChessWord, Ply,
};
use crate::view::messages::ChessMessages;
use crate::view::tokens::{ChessTokens, measures, text_roles};

/// The size of a figure in the text, in sizes of its letters.
const FIGURE: f32 = 1.25;
/// The height of a line of text that a finger presses on, in points.
const FINGER: f32 = 32.0;
/// The side lines that indent; deeper ones stand at the last of them.
const INDENTS: usize = 4;
/// The weight of the game itself, and of a figure's neighbours.
pub(super) const STRONG: f32 = 600.0;
/// Keeps a number and its move on one line.
const TIGHT: char = '\u{a0}';
/// A hyphen that ends no line, for `O-O` and `1-0`.
const JOINED: char = '\u{2011}';

/// The signs of PGN that have a short form.
fn sign(number: u8) -> String {
    let known = match number {
        1 => "!",
        2 => "?",
        3 => "!!",
        4 => "??",
        5 => "!?",
        6 => "?!",
        10 => "=",
        13 => "∞",
        14 => "+/=",
        15 => "=/+",
        16 => "±",
        17 => "∓",
        18 => "+−",
        19 => "−+",
        _ => return format!("${number}"),
    };
    known.to_owned()
}

/// The moves of the host's [`ChessState`] as text to press on. Left and Right go through the game, Up and
/// Down to the side lines beside a move. Only the lines in view are built.
#[must_use = "build gives the element"]
pub struct ChessMoves<S> {
    pub(super) link: Link<S>,
    letters: bool,
}

impl<S: 'static> ChessMoves<S> {
    /// The moves of the host's state.
    pub fn new(
        get: fn(&S) -> &ChessState,
        get_mut: fn(&mut S) -> &mut ChessState,
    ) -> ChessMoves<S> {
        ChessMoves {
            link: Link {
                get,
                get_mut,
                emit: None,
            },
            letters: false,
        }
    }

    /// Names the pieces by the letters of the language instead of small figures.
    pub fn letters(mut self, on: bool) -> Self {
        self.letters = on;
        self
    }

    /// Reports what the user did, after the state has it.
    pub fn on_event(mut self, f: impl Fn(&mut S, ChessEvent, &mut rune::Tx) + 'static) -> Self {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// The element, which takes the room that its parent gives it and scrolls in it.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let state = (self.link.get)(s);
        let messages = kit.ext::<ChessMessages>().into_owned();
        let layout = measures(kit);
        let lines = state.lines();
        let (keys, words) = (self.link.clone(), messages.clone());
        let (name, count) = (state.key.clone(), lines.len());
        let (link, of_rows, letters) = (self.link.clone(), kit.clone(), self.letters);
        let room = Room::new();
        let said = messages.clone();
        let rows = col().w_full().growth(GrowthSpec::default()).virtual_rows(
            count,
            layout.size.row,
            move |_: &S, at| format!("{name}/line/{at}").into(),
            move |s: &S, at| {
                let state = (link.get)(s);
                let Some(line) = lines.get(at) else {
                    return col();
                };
                let writer = Writer::new(state.game(), state.at(), &of_rows, letters, &said);
                let key = format!("{}/line/{at}", state.key);
                writer.line(line, &room, Some(&link)).key(key)
            },
        );
        col()
            .key(format!("{}/moves", state.key))
            .role("group")
            .label(messages.moves.clone())
            .description(spoken::said(&messages, state.game(), state.at()))
            .grow(1.0)
            .min_h(0.0)
            .min_w(0.0)
            .self_stretch()
            .radius(layout.shape.panel)
            .fill(kit.c.bg_base)
            .border(layout.shape.line, kit.c.border_base)
            .py(layout.space.related)
            .focusable(true)
            .focus_ring(layout.focus_width, 0.0, kit.c.border_focus)
            .scroll(ScrollSpec::default())
            .on_key(move |s: &mut S, event, tx| keys.moves_key(s, event, &words, tx))
            .child(rows)
    }
}

/// Puts the text of one line together.
pub(super) struct Writer<'a> {
    game: &'a ChessGame,
    at: Ply,
    kit: &'a Kit,
    letters: bool,
    messages: &'a ChessMessages,
    font: TextStyle,
    text: String,
    spans: Vec<Span>,
    /// The places of the moves in the text.
    moves: Vec<(std::ops::Range<usize>, Ply)>,
    /// The figures, each with its place in the text.
    figures: Vec<(usize, ChessKind, Ply)>,
    /// The places right after the number of a move.
    numbered: Vec<usize>,
}

impl<'a> Writer<'a> {
    pub(super) fn new(
        game: &'a ChessGame,
        at: Ply,
        kit: &'a Kit,
        letters: bool,
        messages: &'a ChessMessages,
    ) -> Writer<'a> {
        let roles = text_roles(kit);
        let mut font = roles.style(roles.body);
        if kit.touch_controls() {
            font.line_height = font.line_height.max(FINGER);
        }
        Writer {
            game,
            at,
            kit,
            letters,
            messages,
            font,
            text: String::new(),
            spans: Vec::new(),
            moves: Vec::new(),
            figures: Vec::new(),
            numbered: Vec::new(),
        }
    }

    fn space(&mut self) {
        if !self.text.is_empty() && !self.text.ends_with(TIGHT) {
            self.text.push(' ');
        }
    }

    /// Adds words with a style.
    fn put(&mut self, words: &str, style: impl Fn(Span) -> Span) {
        let start = self.text.len();
        self.text.push_str(words);
        if start < self.text.len() {
            self.spans.push(style(Span::new(start, self.text.len())));
        }
    }

    fn quiet(&mut self, words: &str) {
        let muted = self.kit.c.text_muted;
        self.put(words, |span| span.color(muted));
    }

    fn a_move(&mut self, at: Ply, main: bool) {
        self.space();
        let start = self.text.len();
        let mut said = String::new();
        for (place, sign) in self.game.san(at).char_indices() {
            let kind = ChessKind::ALL.into_iter().find(|k| k.letter() == sign);
            match kind {
                Some(kind) if self.letters => said.push(spoken::letter(self.messages, kind)),
                // What a pawn becomes stands after the square, and its box after this sign.
                Some(kind) => self.figures.push((start + place.min(said.len()), kind, at)),
                None if sign == '-' => said.push(JOINED),
                None => said.push(sign),
            }
        }
        let signs = self.game.signs(at).iter();
        for (place, number) in signs.enumerate() {
            // The signs for the move itself stand close, those for the position apart.
            if place > 0 || *number > 6 {
                said.push(TIGHT);
            }
            said.push_str(&sign(*number));
        }
        let shown = (at == self.at).then(|| self.kit.ext::<ChessTokens>().shown);
        let ink = self.kit.c.text_base;
        self.put(&said, |span| {
            let span = span.color(ink);
            let span = if main { span.weight(STRONG) } else { span };
            match shown {
                // The line tells it without the color.
                Some(ground) => span.bg(ground, 2.0).underline(ink),
                None => span,
            }
        });
        self.moves.push((start..self.text.len(), at));
    }

    /// One line. Its moves can be pressed where there is a `link`.
    pub(super) fn line<S: 'static>(
        mut self,
        line: &ChessLine,
        room: &Room,
        link: Option<&Link<S>>,
    ) -> El {
        for word in &line.words {
            match word {
                ChessWord::Number(number, black) => {
                    self.space();
                    let after = if *black { "…" } else { "." };
                    self.quiet(&format!("{number}{after}"));
                    self.text.push(TIGHT);
                    self.numbered.push(self.text.len());
                }
                ChessWord::Move(at) => self.a_move(*at, line.depth == 0),
                ChessWord::Comment(at) => {
                    self.space();
                    let said = room.text(self.game.comment(*at).to_owned());
                    self.quiet(&said);
                }
                ChessWord::Lead(at) => {
                    self.space();
                    let said = room.text(self.game.lead(*at).to_owned());
                    self.quiet(&said);
                }
                ChessWord::Result(ChessResult::Open) if !self.text.is_empty() => {}
                ChessWord::Result(ChessResult::Open) => {
                    let none = &self.messages.no_moves;
                    self.quiet(none);
                }
                ChessWord::Result(result) => {
                    self.space();
                    let said = result.text().replace('-', &JOINED.to_string());
                    self.put(&said, |span| span.weight(STRONG));
                }
            }
        }
        self.finish(line.depth, link)
    }

    /// What a copy holds: the figures as their letters in PGN, and plain spaces and hyphens.
    fn copied(&self) -> impl Fn(&rune::TextSelection) -> Option<String> + 'static {
        let begins = |place: usize| self.moves.iter().any(|(range, _)| range.start == place);
        let figures = self.figures.iter();
        let figures: Vec<(usize, char, bool)> = figures
            .map(|(place, kind, _)| (*place, kind.letter(), begins(*place)))
            .collect();
        move |chosen| {
            let piece = chosen.texts().first()?;
            let range = piece.range();
            let mut out = String::new();
            let figure = |out: &mut String, at: usize, before: bool| {
                let here = figures.iter().filter(|f| f.0 == at && f.2 == before);
                out.extend(here.map(|f| f.1));
            };
            for (at, sign) in piece.text().char_indices() {
                let place = range.start + at;
                if at > 0 {
                    figure(&mut out, place, false);
                }
                figure(&mut out, place, true);
                out.push(match sign {
                    TIGHT => ' ',
                    JOINED => '-',
                    sign => sign,
                });
            }
            figure(&mut out, range.end, false);
            Some(out)
        }
    }

    fn finish<S: 'static>(self, depth: usize, link: Option<&Link<S>>) -> El {
        let layout = measures(self.kit);
        let tokens = self.kit.ext::<ChessTokens>();
        let size = (self.font.size * FIGURE).round();
        let copied = self.copied();
        let mut text = rich(self.text, self.spans)
            .readable(self.kit)
            .selection_copy(copied)
            .font(self.font)
            .color(self.kit.c.text_base)
            .w_full();
        if let Some(link) = link {
            for (range, at) in &self.moves {
                text = text.link(TextLink::new(range.clone(), at.name()));
            }
            let (link, words) = (link.clone(), self.messages.clone());
            text = text
                .on_link(move |s: &mut S, id, tx| {
                    if let Some(at) = Ply::named(id) {
                        link.go(s, at, &words, tx);
                    }
                })
                // The list is one stop of the Tab key; the arrow keys go through the moves.
                .focusable(false);
        }
        // The boxes count as children, so they come in the order of the text.
        for (place, kind, at) in self.figures {
            let side = ChessSide::White;
            let mut figure = col()
                .size(size, size)
                .child(piece(ChessPiece { side, kind }, &tokens));
            if at == self.at {
                figure = figure.fill(tokens.shown);
            }
            if let Some(link) = link {
                let (link, words) = (link.clone(), self.messages.clone());
                figure = figure
                    .focusable(false)
                    .a11y_hidden()
                    .on_press(move |s: &mut S, tx: &mut rune::Tx| link.go(s, at, &words, tx));
            }
            let slot = InlineBox::new(size, size).align(InlineAlign::TextCenter);
            // What a pawn becomes belongs to the square before it, any other figure to that after it.
            let before = self.moves.iter().any(|(range, _)| range.start == place);
            let slot = if before {
                // A number stays with the figure after it.
                let numbered = self.numbered.contains(&place);
                slot.keep_with_next(true).keep_with_prev(numbered)
            } else {
                slot.keep_with_prev(true)
            };
            text = text.inline(place, slot, figure);
        }
        col()
            .w_full()
            .px(layout.space.group)
            .py(layout.space.control)
            .child(
                col()
                    .w_full()
                    .pl(depth.min(INDENTS) as f32 * layout.space.group)
                    .child(text),
            )
    }
}
