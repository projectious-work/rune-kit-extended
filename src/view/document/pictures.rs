//! The matches of a search in the descriptions of images.
//!
//! Rune finds a text in the description of an image, but marks nothing there. So while a search finds
//! something in a description that stands in place of its image, this module draws it with the marks.

use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use rune::text::TextHighlight;
use rune::{El, Image, ImageCache, row, text};
use rune_kit::markdown::{Block, parse_cached_with};
use rune_kit::search::Fold;
use rune_kit::{ImageFrame, Kit, Markdown, MarkdownStyle};

use super::state::{DocumentState, dialect};
use crate::view::tokens::{DocumentTokens, measures};

/// The descriptions of the images in the order of the document.
fn descriptions<'a>(blocks: &'a [Block], out: &mut Vec<(&'a str, &'a str)>) {
    for block in blocks {
        match block {
            Block::Image { src, alt, .. } => out.push((src, alt)),
            Block::List { items, .. } => items.iter().for_each(|item| descriptions(item, out)),
            Block::Quote(inner) => descriptions(inner, out),
            _ => {}
        }
    }
}

/// A match in a description, and whether it is the current one.
struct Mark {
    range: Range<usize>,
    /// Its number among the marks of the document.
    number: usize,
    current: bool,
}

/// The descriptions in which the search found something.
pub(super) struct Described {
    /// The parsed document. It keeps the addresses in `marks` in use.
    _blocks: Rc<Vec<Block>>,
    /// The marks by source and by where the description lies in memory, which tells images with the same
    /// words apart.
    marks: HashMap<String, Vec<(usize, Vec<Mark>)>>,
    /// Stands for the image, because Rune lets only an image that it has be drawn in another way.
    stand_in: Image,
}

impl Described {
    /// The matches in descriptions, if there are any.
    pub(super) fn new(state: &DocumentState) -> Option<Described> {
        let (first, marked) = state.marked();
        let shown = first..first + marked.len();
        if !state.described.iter().any(|d| shown.contains(d)) {
            return None;
        }
        let blocks = parse_cached_with(&state.shared_source(), dialect());
        let mut all = Vec::new();
        descriptions(&blocks, &mut all);
        let mut marks = HashMap::<_, Vec<_>>::new();
        for ((src, alt), &from) in all.iter().zip(&state.described) {
            let found = Fold::default().find(alt, &state.query.text);
            let found = found.into_iter().zip(from..);
            let found = found.filter(|(_, at)| shown.contains(at));
            let found: Vec<_> = found
                .map(|(range, at)| Mark {
                    range,
                    number: at - first,
                    current: Some(at) == state.current(),
                })
                .collect();
            if !found.is_empty() {
                let of_source = marks.entry((*src).to_owned()).or_default();
                of_source.push((alt.as_ptr().addr(), found));
            }
        }
        Some(Described {
            _blocks: blocks,
            marks,
            stand_in: ImageCache::new(Arc::new(|| {})).rgba(1, 1, [0_u8; 4]),
        })
    }

    /// What Rune gets for an image that has no picture.
    pub(super) fn stand_in(&self, source: &str) -> Option<Image> {
        let known = self.marks.contains_key(source);
        known.then(|| self.stand_in.clone())
    }

    /// Draws the description as Rune does, with its marks; a picture of the host stays as it is.
    pub(super) fn draw(
        &self,
        picture: El,
        frame: &ImageFrame<'_>,
        style: &MarkdownStyle,
        kit: &Kit,
    ) -> El {
        if frame.image.id() != self.stand_in.id() {
            return picture;
        }
        if frame.alt.is_empty() {
            return rune::el().w_full().h(0.0);
        }
        let tokens = kit.ext::<DocumentTokens>();
        let ring = measures(kit).shape.line_strong;
        let address = frame.alt.as_ptr().addr();
        let same = self.marks.get(frame.src).into_iter().flatten();
        let marks = same.filter(|(at, _)| *at == address).flat_map(|(_, m)| m);
        let marks = marks.map(|mark| {
            let paint = TextHighlight::new(mark.range.clone(), tokens.search_match)
                .key(Markdown::highlight_key(mark.number));
            if mark.current {
                paint.ring(tokens.search_current, ring)
            } else {
                paint
            }
        });
        let words = text(frame.alt.to_owned())
            .font(style.body_text_style())
            .color(style.base_text_color())
            .text_highlights(marks)
            .selectable(true)
            .selection_color(kit.selection());
        row()
            .role("image")
            .label(frame.alt)
            .w_full()
            .child(words.shrink())
    }
}
