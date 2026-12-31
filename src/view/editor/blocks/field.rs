//! The fields of a document: which text one holds, and how Rune's text and the model's meet.

use rune::TextEdit;
use rune::edit::{Block, Mark, MarkRange};

use crate::model::base::Id;
use crate::model::editor::{BlockId, BlockPlace, RichText, StyledRange, TextStyle};

/// The text of a block, or of a cell of its table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Field {
    pub(super) block: BlockId,
    pub(super) cell: Option<(usize, usize)>,
}

impl Field {
    pub(super) fn of(place: BlockPlace) -> Field {
        Field {
            block: place.block,
            cell: place.cell,
        }
    }

    pub(super) fn at(self, at: usize) -> BlockPlace {
        BlockPlace {
            block: self.block,
            cell: self.cell,
            at,
        }
    }

    /// The element key of the field.
    pub(super) fn key(self, editor: &str) -> String {
        let id = self.block.0;
        match self.cell {
            None => format!("{editor}/text/{id}"),
            Some((row, column)) => format!("{editor}/cell/{id}/{row}/{column}"),
        }
    }
}

fn mark(style: &TextStyle) -> Option<Mark> {
    Some(match style {
        TextStyle::Bold => Mark::Bold,
        TextStyle::Italic => Mark::Italic,
        TextStyle::Strikethrough => Mark::Strike,
        TextStyle::Code => Mark::Code,
        TextStyle::Link(address) => Mark::Link(address.clone()),
        TextStyle::Mention(id) => Mark::Pill(id.as_str().to_owned()),
        #[allow(unreachable_patterns, reason = "more styles may come")]
        _ => return None,
    })
}

/// The styles of a text as Rune has them.
pub(super) fn marks_of(text: &RichText) -> Vec<MarkRange> {
    let marks = text.styles().iter().filter_map(|s| {
        let mark = mark(&s.style)?;
        Some(MarkRange::new(s.range.clone(), mark))
    });
    marks.collect()
}

/// A field that holds a text; without styles if it is code.
pub(super) fn field_of(text: &RichText, code: bool) -> TextEdit {
    if code {
        return TextEdit::new(text.text());
    }
    TextEdit::from_parts(text.text(), marks_of(text), Vec::new())
        .rich()
        .allow_marks([
            Mark::Bold,
            Mark::Italic,
            Mark::Strike,
            Mark::Code,
            Mark::Link(String::new()),
        ])
        .allow_blocks([Block::Paragraph])
}

/// The text that a field holds.
pub(super) fn text_of(edit: &TextEdit) -> RichText {
    let styles = edit.marks().iter().filter_map(|m| {
        let style = match &m.mark {
            Mark::Bold => TextStyle::Bold,
            Mark::Italic => TextStyle::Italic,
            Mark::Strike => TextStyle::Strikethrough,
            Mark::Code => TextStyle::Code,
            Mark::Link(address) => TextStyle::Link(address.clone()),
            Mark::Pill(id) => TextStyle::Mention(Id::new(id.as_str())),
            _ => return None,
        };
        Some(StyledRange {
            range: m.start..m.end,
            style,
        })
    });
    RichText::with_styles(edit.text.as_str(), styles.collect())
}
