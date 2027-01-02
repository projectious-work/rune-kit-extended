//! `ChessDiagram`: a position as a book prints it.

use crate::view::tokens::Readable;
use rune::{El, col, text};
use rune_kit::Kit;

use super::board::{Field, Shown, framed, picture};
use super::spoken;
use crate::model::base::effort::Room;
use crate::model::chess::{ChessMark, ChessMove, ChessPosition, ChessSide, Square};
use crate::view::messages::{ChessMessages, fill};
use crate::view::tokens::{measures, text_roles};

/// The width of a diagram unless the host sets another.
const WIDTH: f32 = 320.0;

/// A diagram: a position with marks, the names of files and ranks, and a line below it. It takes no input.
///
/// ```
/// # use rune_kit_extended::model::chess::ChessPosition;
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::chess::ChessDiagram;
/// let position = ChessPosition::parse("8/8/8/8/8/5k2/5p2/5K2 w - - 0 1")?;
/// let element = ChessDiagram::new("White has no move", &position)
///     .caption("A draw by stalemate")
///     .build(&Kit::neutral(false));
/// # Ok::<(), rune_kit_extended::model::chess::ChessError>(())
/// ```
#[must_use = "build gives the element"]
pub struct ChessDiagram {
    label: String,
    field: Field,
    shown: Shown,
    names: bool,
    counts: bool,
    caption: Option<String>,
    width: f32,
}

impl ChessDiagram {
    /// A diagram of a position. `label` says what it is good for; its pieces are described by themselves.
    pub fn new(label: impl Into<String>, position: &ChessPosition) -> ChessDiagram {
        ChessDiagram {
            label: label.into(),
            field: Field::WHOLE,
            shown: Shown {
                position: position.clone(),
                ..Shown::default()
            },
            names: true,
            counts: false,
            caption: None,
            width: WIDTH,
        }
    }

    /// Colored squares and arrows.
    pub fn marks(mut self, marks: impl Into<Vec<ChessMark>>) -> Self {
        self.shown.marks = marks.into();
        self
    }

    /// Shows where the last move began and ended.
    pub fn last_move(mut self, mv: Option<ChessMove>) -> Self {
        self.shown.last = mv;
        self
    }

    /// Whether Black is at the bottom.
    pub fn flipped(mut self, on: bool) -> Self {
        self.field.flipped = on;
        self
    }

    /// Shows only the squares between two corners.
    pub fn area(mut self, from: Square, to: Square) -> Self {
        let flipped = self.field.flipped;
        self.field = Field {
            flipped,
            ..Field::between(from, to)
        };
        self
    }

    /// Whether the names of files and ranks stand beside the board; on unless turned off.
    pub fn coordinates(mut self, on: bool) -> Self {
        self.names = on;
        self
    }

    /// Draws the board as in a printed book: dark squares are filled with lines.
    pub fn print(mut self, on: bool) -> Self {
        self.shown.print = on;
        self
    }

    /// A line below the board, such as what a problem asks for.
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Whether the numbers of White's and Black's pieces stand below the board, as problems have them.
    pub fn counts(mut self, on: bool) -> Self {
        self.counts = on;
        self
    }

    /// The most points that the diagram is wide, 320 unless said otherwise.
    pub fn width(mut self, points: f32) -> Self {
        if points.is_finite() {
            self.width = points.max(64.0);
        }
        self
    }

    /// The element. It is as wide as its room allows.
    pub fn build(self, kit: &Kit) -> El {
        let messages = kit.ext::<ChessMessages>();
        let (layout, roles) = (measures(kit), text_roles(kit));
        let room = Room::new();
        let position = &self.shown.position;
        let count = |side| position.count(side).to_string();
        let counts = self.counts.then(|| {
            let (white, black) = (count(ChessSide::White), count(ChessSide::Black));
            fill(&messages.counts, &[("white", &white), ("black", &black)])
        });
        let caption = self.caption.map(|c| room.text(c));
        let below: Vec<String> = caption.into_iter().chain(counts).collect();
        let described = spoken::pieces(&messages, position);
        let board = picture(self.field, self.shown, kit);
        let board = framed(board, self.field, self.names, self.width, kit);
        let mut out = col()
            .role("figure")
            .label(room.text(self.label))
            .description(described)
            .w_full()
            .max_w(self.width)
            .gap(layout.space.control)
            .child(board);
        if !below.is_empty() {
            out = out.child(
                text(below.join("   "))
                    .readable(kit)
                    .font(roles.style(roles.body))
                    .color(kit.c.text_base)
                    .w_full()
                    .align(rune::Align::Center)
                    .wrap(),
            );
        }
        out
    }
}
