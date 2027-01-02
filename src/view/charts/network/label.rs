//! The names on the parts of both charts.

use std::borrow::Cow;

use rune::{Color, El, col, row, text};
use rune_kit::Kit;

use crate::model::base::effort;
use crate::view::render::{measure, measure_name};
use crate::view::tokens::{Readable, caption, edged, measures, overline};

/// A name and perhaps a value, as they stand on a part.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Label {
    pub(super) name: String,
    pub(super) value: Option<String>,
    /// Whether the value stands beside the name, not below it.
    pub(super) beside: bool,
}

impl Label {
    pub(super) fn new(name: String, value: Option<String>, beside: bool) -> Label {
        let name = match effort::name(&name) {
            Cow::Owned(short) => short,
            Cow::Borrowed(_) => name,
        };
        Label {
            name,
            value,
            beside,
        }
    }

    /// The height of one line.
    pub(super) fn line(kit: &Kit) -> f32 {
        measure(kit, "0").1.ceil()
    }

    /// The width and height that it takes.
    pub(super) fn size(&self, kit: &Kit) -> [f32; 2] {
        let line = Label::line(kit);
        let name = measure_name(kit, &self.name).0.ceil();
        let Some(value) = &self.value else {
            return [name, line];
        };
        let value = measure(kit, value).0.ceil();
        if self.beside {
            [name + measures(kit).space.related + value, line]
        } else {
            [name.max(value), 2.0 * line]
        }
    }

    /// The element at a place, its letters edged with the ground where one is given.
    pub(super) fn build(self, key: String, at: [f32; 2], ground: Option<Color>, kit: &Kit) -> El {
        let [wide, _] = self.size(kit);
        let space = measures(kit).space;
        let line = Label::line(kit);
        let words = |said: String, font| {
            let write = |ink| {
                text(said.clone())
                    .readable_by(ink)
                    .font(font)
                    .color(ink)
                    .single_line()
            };
            match ground {
                Some(ground) => edged(kit.c.text_base, ground, write).h(line),
                None => write(kit.c.text_base).h(line),
            }
        };
        let frame = if self.beside {
            row().gap(space.related)
        } else {
            col()
        };
        frame
            .key(key)
            .absolute(at[0], at[1])
            // Room for what rounding adds, so that no text is cut.
            .w(wide + space.hairline)
            .a11y_hidden()
            .child(words(self.name, overline(kit)))
            .children(self.value.map(|value| words(value, caption(kit))))
    }
}
