//! `Pagination`: the pages of a long list.

use crate::view::tokens::Readable;
use rune::{Current, El, Tx, row, text};
use rune_kit::{Button, ButtonVariant, IconButton, Kit, glyphs};

use super::Emit;
use crate::view::messages::{Messages, fill};
use crate::view::tokens::measures;

/// Buttons for the pages of a list. The host owns the page; the handler gets the page that the user
/// chose.
#[must_use = "build gives the element"]
pub struct Pagination {
    key: String,
    page: usize,
    pages: usize,
    emit: Option<Emit<usize>>,
}

/// The page numbers to show, in order; `None` is a gap (`NAV-010`). It looks at five numbers
/// whatever `pages` is.
fn shown(page: usize, pages: usize) -> Vec<Option<usize>> {
    let mut out = Vec::new();
    let mut last = 0;
    let near = [
        1,
        page.saturating_sub(1),
        page,
        page.saturating_add(1),
        pages,
    ];
    for number in near {
        if number <= last || number > pages {
            continue;
        }
        match number - last {
            1 => {}
            2 => out.push(Some(number - 1)),
            _ => out.push(None),
        }
        out.push(Some(number));
        last = number;
    }
    out
}

impl Pagination {
    /// The pages 1 to `pages`, with `page` shown. A page outside them counts as the nearest one.
    pub fn new(key: impl Into<String>, page: usize, pages: usize) -> Pagination {
        Pagination {
            key: key.into(),
            page: page.clamp(1, pages.max(1)),
            pages,
            emit: None,
        }
    }

    /// Reports the page that the user chooses. Without a handler every button is disabled.
    pub fn on_select<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, &mut Tx) + 'static,
    ) -> Pagination {
        self.emit = Some(Emit::new(f));
        self
    }

    /// Enabled controls that report nothing, for the stories.
    #[cfg(feature = "stories")]
    pub(in crate::view) fn idle(mut self) -> Pagination {
        self.emit = Some(Emit::idle());
        self
    }

    /// The element.
    pub fn build(self, kit: &Kit) -> El {
        let messages = kit.ext::<Messages>();
        let back = (self.page > 1).then(|| self.page - 1);
        let on = (self.page < self.pages).then(|| self.page + 1);
        let mut items = vec![self.arrow(kit, "previous", &messages.previous_page, back)];
        items.extend(shown(self.page, self.pages).into_iter().map(|n| {
            match n {
                Some(number) => self.number(kit, &messages.page, number),
                None => text("…")
                    .readable(kit)
                    .font(kit.ty.body)
                    .color(kit.c.text_muted),
            }
        }));
        items.push(self.arrow(kit, "next", &messages.next_page, on));
        row()
            .key(self.key)
            .role("navigation")
            .label(messages.pagination.clone())
            .gap(measures(kit).space.related)
            .items_center()
            .children(items)
    }

    fn arrow(&self, kit: &Kit, side: &str, name: &str, target: Option<usize>) -> El {
        let glyph = if side == "previous" {
            &glyphs::CHEVRON_LEFT
        } else {
            &glyphs::CHEVRON_RIGHT
        };
        let button = IconButton::new(glyph).help(name).press_on_return(true);
        let button = match (&self.emit, target) {
            (Some(emit), Some(page)) => button.on_press(emit.handler(Some(page))),
            _ => button.disabled(true),
        };
        button
            .build(kit)
            .key(format!("{}/{side}", self.key))
            .label(name.to_owned())
    }

    fn number(&self, kit: &Kit, template: &str, number: usize) -> El {
        let here = number == self.page;
        let label = number.to_string();
        let name = fill(
            template,
            &[("page", &label), ("pages", &self.pages.to_string())],
        );
        let button = Button::new(label)
            .variant(ButtonVariant::Ghost)
            .press_on_return(true);
        let button = match &self.emit {
            Some(emit) => button.on_press(emit.handler((!here).then_some(number))),
            None => button.disabled(true),
        };
        let button = button
            .build(kit)
            .key(format!("{}/page-{number}", self.key))
            .label(name);
        if here {
            // The ring marks the page without color; the kit's own outlines are too faint for that.
            let width = measures(kit).shape.line_strong;
            button
                .border(width, kit.c.icon_accent)
                .current(Current::Page)
        } else {
            button
        }
    }
}

#[cfg(test)]
mod tests {
    use super::shown;

    fn text(page: usize, pages: usize) -> String {
        let all = shown(page, pages).into_iter();
        let all: Vec<_> = all
            .map(|n| n.map_or("…".into(), |n| n.to_string()))
            .collect();
        all.join(" ")
    }

    #[test]
    fn nav010_first_last_and_neighbors_are_shown() {
        assert_eq!(text(5, 10), "1 … 4 5 6 … 10");
        assert_eq!(text(3, 5), "1 2 3 4 5");
        assert_eq!(text(4, 10), "1 2 3 4 5 … 10");
        assert_eq!(text(1, 1), "1");
        assert_eq!(text(1, 3), "1 2 3");
        assert_eq!(text(10, 10), "1 … 9 10");
        assert_eq!(text(1, 0), "");
        assert_eq!(shown(usize::MAX, usize::MAX).len(), 4);
    }
}
