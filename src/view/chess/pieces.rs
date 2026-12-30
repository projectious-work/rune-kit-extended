//! The drawings of the pieces, made for this library, on a square of 100 by 100.

use std::rc::Rc;

use rune::El;

use crate::model::chess::{ChessKind, ChessPiece, ChessSide};
use crate::view::render::{ChessInk, chess_drawing};
use crate::view::tokens::ChessTokens;

/// How a part of a piece is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    /// An area in the color of the side with an outline.
    Body,
    /// A line in the other color.
    Line,
    /// The same on black pieces only, whose parts have no outline to be told apart by.
    Seam,
    /// A strong line in ink.
    Bar,
    /// A dot in the other color.
    Dot,
}

const FOOT: (Part, &str) = (
    Part::Body,
    "M 21 89 L 21 84 C 21 78 25 75 30 75 L 70 75 C 75 75 79 78 79 84 L 79 89 Z",
);
const FOOT_SEAM: (Part, &str) = (Part::Seam, "M 28 82 L 72 82");
const BAND_SEAM: (Part, &str) = (Part::Seam, "M 33 69 L 67 69");

const KING: &[(Part, &str)] = &[
    (Part::Bar, "M 50 5 L 50 25"),
    (Part::Bar, "M 42 12 L 58 12"),
    (
        Part::Body,
        "M 30 63 C 12 53 11 32 28 30 C 39 29 47 37 50 48 C 53 37 61 29 72 30 C 89 32 88 53 70 63 Z",
    ),
    (
        Part::Body,
        "M 50 48 C 41 38 41 28 50 22 C 59 28 59 38 50 48 Z",
    ),
    (
        Part::Seam,
        "M 44 30 C 42 36 45 43 50 48 C 55 43 58 36 56 30",
    ),
    (Part::Line, "M 50 49 L 50 62"),
    (Part::Body, "M 30 63 L 70 63 L 69 75 L 31 75 Z"),
    BAND_SEAM,
    FOOT,
    FOOT_SEAM,
];
const QUEEN: &[(Part, &str)] = &[
    (
        Part::Body,
        "M 14 34 L 28 63 L 72 63 L 86 34 L 71 48 L 69 24 L 58 45 L 50 19 L 42 45 L 31 24 L 29 48 Z",
    ),
    (Part::Body, "O 13 30 5"),
    (Part::Body, "O 31 19 5"),
    (Part::Body, "O 50 14 5"),
    (Part::Body, "O 69 19 5"),
    (Part::Body, "O 87 30 5"),
    (Part::Body, "M 28 63 L 72 63 L 70 75 L 30 75 Z"),
    BAND_SEAM,
    FOOT,
    FOOT_SEAM,
];
const ROOK: &[(Part, &str)] = &[
    (Part::Body, "M 36 43 L 32 75 L 68 75 L 64 43 Z"),
    (
        Part::Body,
        "M 26 17 L 37 17 L 37 24 L 45 24 L 45 17 L 55 17 L 55 24 L 63 24 L 63 17 L 74 17 L 74 35 L 65 43 L 35 43 L 26 35 Z",
    ),
    (Part::Line, "M 31 34 L 69 34"),
    (Part::Line, "M 40 66 L 60 66"),
    FOOT,
    FOOT_SEAM,
];
const BISHOP: &[(Part, &str)] = &[
    (
        Part::Body,
        "M 50 19 C 63 28 70 39 70 49 C 70 57 66 62 61 65 L 39 65 C 34 62 30 57 30 49 C 30 39 37 28 50 19 Z",
    ),
    (Part::Body, "O 50 14 5.5"),
    (Part::Line, "M 57 31 L 48 46"),
    (
        Part::Body,
        "M 38 65 L 62 65 C 66 65 67 67 67 70 C 67 73 66 75 62 75 L 38 75 C 34 75 33 73 33 70 C 33 67 34 65 38 65 Z",
    ),
    (Part::Seam, "M 40 65 L 60 65"),
    FOOT,
    FOOT_SEAM,
];
const KNIGHT: &[(Part, &str)] = &[
    (
        Part::Body,
        "M 71 75 C 77 56 75 38 65 28 C 60 23 55 21 50 20 L 43 10 L 39 22 C 32 27 28 34 25 42 C 22 48 18 51 18 57 C 18 62 22 66 27 65 C 31 64 33 61 37 60 C 41 59 45 58 49 54 C 48 63 33 65 31 75 Z",
    ),
    (Part::Dot, "O 38 35 3"),
    (Part::Dot, "O 25 56 1.9"),
    (Part::Line, "M 56 28 C 66 36 68 50 65 67"),
    FOOT,
    FOOT_SEAM,
];
const PAWN: &[(Part, &str)] = &[
    (
        Part::Body,
        "M 42 46 C 42 58 37 67 31 75 L 69 75 C 63 67 58 58 58 46 Z",
    ),
    (
        Part::Body,
        "M 35 46 C 35 42 38 41 41 41 L 59 41 C 62 41 65 42 65 46 C 65 49 62 50 59 50 L 41 50 C 38 50 35 49 35 46 Z",
    ),
    (Part::Body, "O 50 29 13"),
    (
        Part::Body,
        "M 25 89 L 25 84 C 25 78 29 75 34 75 L 66 75 C 71 75 75 78 75 84 L 75 89 Z",
    ),
    (Part::Seam, "M 32 82 L 68 82"),
];

/// The widths of an outline, of a line and of a bar, in the units of the drawings.
const OUTLINE: f32 = 4.0;
const LINE: f32 = 3.4;
const BAR: f32 = 6.0;
/// The pieces of a curve.
const STEPS: u8 = 10;
/// The most kinds, and so the most outlines that are kept.
type Outline = Rc<[(Part, bool, Vec<[f32; 2]>)]>;

thread_local! {
    static OUTLINES: [Outline; 6] = ChessKind::ALL.map(|kind| {
        parts(kind).iter().map(|(part, path)| {
            let (closed, points) = points(path);
            (*part, closed, points)
        }).collect()
    });
}

fn parts(kind: ChessKind) -> &'static [(Part, &'static str)] {
    match kind {
        ChessKind::King => KING,
        ChessKind::Queen => QUEEN,
        ChessKind::Rook => ROOK,
        ChessKind::Bishop => BISHOP,
        ChessKind::Knight => KNIGHT,
        ChessKind::Pawn => PAWN,
    }
}

/// The corners of a line of `M`, `L`, `C`, `Z` and `O`, which is a circle by its middle and radius. Curves
/// become straight pieces that are too short to be seen.
fn points(path: &str) -> (bool, Vec<[f32; 2]>) {
    let mut out: Vec<[f32; 2]> = Vec::new();
    let mut words = path.split(' ');
    let mut closed = false;
    while let Some(sign) = words.next() {
        let mut next = || {
            words
                .next()
                .and_then(|w| w.parse::<f32>().ok())
                .unwrap_or(0.0)
        };
        match sign {
            "C" => {
                let from = out.last().copied().unwrap_or_default();
                let [a, b, to] = [[next(), next()], [next(), next()], [next(), next()]];
                out.extend((1..=STEPS).map(|step| {
                    let t = f32::from(step) / f32::from(STEPS);
                    let u = 1.0 - t;
                    let at = |i: usize| {
                        u * u * u * from[i]
                            + 3.0 * u * u * t * a[i]
                            + 3.0 * u * t * t * b[i]
                            + t * t * t * to[i]
                    };
                    [at(0), at(1)]
                }));
            }
            "O" => {
                let [x, y, r] = [next(), next(), next()];
                out = circle([x, y], r);
                closed = true;
            }
            "Z" => closed = true,
            _ => out.push([next(), next()]),
        }
    }
    (closed, out)
}

/// The corners of a circle.
pub(super) fn circle([x, y]: [f32; 2], r: f32) -> Vec<[f32; 2]> {
    let corners = 4 * STEPS;
    let turn = |step: u8| f32::from(step) / f32::from(corners) * std::f32::consts::TAU;
    let at = |angle: f32| [x + r * angle.cos(), y + r * angle.sin()];
    (0..corners).map(|step| at(turn(step))).collect()
}

/// A piece on the square with this corner and side.
pub(super) fn drawn(
    piece: ChessPiece,
    [left, top]: [f32; 2],
    side: f32,
    tokens: &ChessTokens,
    out: &mut Vec<ChessInk>,
) {
    let scale = side / 100.0;
    let white = piece.side == ChessSide::White;
    let (body, line) = if white {
        (tokens.paper, tokens.ink)
    } else {
        (tokens.ink, tokens.paper)
    };
    let outline = OUTLINES.with(|all| Rc::clone(&all[piece.kind as usize]));
    for (part, closed, points) in outline.iter() {
        let points: Vec<[f32; 2]> = points
            .iter()
            .map(|[x, y]| [left + x * scale, top + y * scale])
            .collect();
        match part {
            Part::Body => {
                out.push(ChessInk::Fill(points.clone(), body));
                out.push(ChessInk::Line(points, true, OUTLINE * scale, tokens.ink));
            }
            Part::Dot => out.push(ChessInk::Fill(points, line)),
            Part::Seam if white => {}
            Part::Line | Part::Seam => {
                out.push(ChessInk::Line(points, *closed, LINE * scale, line));
            }
            Part::Bar => out.push(ChessInk::Line(points, *closed, BAR * scale, tokens.ink)),
        }
    }
}

/// A piece that fills its parent.
pub(super) fn piece(piece: ChessPiece, tokens: &ChessTokens) -> El {
    let tokens = tokens.clone();
    chess_drawing(move |[width, height], _| {
        let side = width.min(height);
        let corner = [(width - side) / 2.0, (height - side) / 2.0];
        let mut out = Vec::new();
        drawn(piece, corner, side, &tokens, &mut out);
        out
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chd050_every_piece_stays_inside_its_square() {
        for kind in ChessKind::ALL {
            let mut out = Vec::new();
            let tokens = <ChessTokens as rune_kit::KitExt>::derive(&rune_kit::Kit::neutral(false));
            for side in [ChessSide::White, ChessSide::Black] {
                drawn(
                    ChessPiece { side, kind },
                    [0.0; 2],
                    100.0,
                    &tokens,
                    &mut out,
                );
            }
            let corners = out.iter().flat_map(|ink| match ink {
                ChessInk::Fill(points, _) | ChessInk::Line(points, ..) => points.as_slice(),
                ChessInk::Box(..) => &[],
            });
            let inside = |v: &f32| (4.0..=96.0).contains(v);
            assert!(corners.flatten().all(inside), "{kind:?}");
        }
    }
}
