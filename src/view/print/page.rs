//! Draws a page.

use crate::view::tokens::Readable;
use rune::{El, col, el, row, text};
use rune_kit::Kit;

use super::document::PrintDocument;
use super::layout::{Face, Layout, Piece, style};
use crate::model::export::PageSetup;
use crate::view::messages::{PrintMessages, fill};
#[cfg(feature = "planning-base")]
use crate::view::render::plan_picture;
use crate::view::tokens::measures;

/// A line of text in its box.
fn line(kit: &Kit, words: &str, width: f32, face: Face, muted: bool, right: bool) -> El {
    let color = if muted {
        kit.c.text_muted
    } else {
        kit.c.text_base
    };
    let mut words = text(words.to_owned())
        .readable(kit)
        .font(style(kit, face))
        .color(color)
        .single_line();
    if matches!(face, Face::Heading(_)) {
        words = words.role("heading");
    }
    let line = row().w(width).child(words);
    if right { line.justify_end() } else { line }
}

fn piece(kit: &Kit, key: &str, at: usize, piece: &Piece) -> El {
    match piece {
        Piece::Line {
            at: [x, y],
            width,
            text,
            face,
            muted,
            right,
        } => line(kit, text, *width, *face, *muted, *right).absolute(*x, *y),
        Piece::Rule {
            at: [x, y],
            width,
            strong,
        } => {
            let color = if *strong {
                kit.c.border_strong
            } else {
                kit.c.border_muted
            };
            el().absolute(*x, *y)
                .size(*width, measures(kit).shape.line)
                .fill(color)
                .a11y_hidden()
        }
        Piece::Figure {
            rect: [x, y, width, height],
            figure,
        } => {
            let picture = el()
                .key(format!("{key}/{at}"))
                .absolute(*x, *y)
                .size(*width, *height)
                .pixels(&figure.pixels);
            if figure.label.is_empty() {
                picture.a11y_hidden()
            } else {
                picture.role("img").label(figure.label.clone())
            }
        }
        #[cfg(feature = "formulas")]
        Piece::Set {
            at: [x, y],
            line,
            face,
        } => {
            let words = line.draw(kit, *face, kit.c.text_base).absolute(*x, *y);
            if matches!(face, Face::Heading(_)) {
                words.role("heading")
            } else {
                words
            }
        }
        #[cfg(feature = "planning-base")]
        Piece::Shapes {
            rect: [x, y, width, height],
            shapes,
        } => col()
            .absolute(*x, *y)
            .size(*width, *height)
            .child(plan_picture(format!("{key}/{at}"), kit, shapes)),
    }
}

/// The page with this number, counted from 0, on its paper.
pub(super) fn page(
    kit: &Kit,
    key: &str,
    document: &PrintDocument,
    setup: &PageSetup,
    layout: &Layout,
    number: usize,
) -> El {
    let [width, height] = setup.points();
    let margin = setup.margin_points();
    let room = [width - 2.0 * margin, height - 2.0 * margin];
    let messages = kit.ext::<PrintMessages>();
    let count = fill(
        &messages.page,
        &[
            ("number", &(number + 1).to_string()),
            ("count", &layout.pages.len().to_string()),
        ],
    );
    let foot = style(kit, Face::Small).line_px();
    let half = room[0] / 2.0;
    let pieces = layout.pages.get(number).into_iter().flatten().enumerate();
    let inside = col()
        .absolute(margin, margin)
        .size(room[0], room[1])
        .children(
            pieces
                .map(|(at, p)| piece(kit, key, at, p))
                .collect::<Vec<_>>(),
        )
        .child(
            line(kit, document.title(), half * 1.5, Face::Small, true, false)
                .absolute(0.0, room[1] - foot),
        )
        .child(
            line(kit, &count, half / 2.0, Face::Small, true, true)
                .absolute(half * 1.5, room[1] - foot),
        );
    col()
        .key(key.to_owned())
        .size(width, height)
        .shrink_by(0.0)
        .fill(kit.c.bg_base)
        .role("group")
        .label(count)
        .child(inside)
}
