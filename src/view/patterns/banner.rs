//! The layout that the connection, save, permission and session notices share.

use crate::view::tokens::{caption, measures};
use rune::{El, TxHandler, col, icon, row, text};
use rune_kit::{Button, Kit, Spinner};

/// The sign of a state. Its shape tells the state, so that the color only supports it (`CNS-003`).
#[derive(Clone, Copy)]
pub(super) enum Sign {
    /// A still drawing in this color.
    Glyph(&'static rune::Icon, rune::Color),
    /// Something is going on.
    Busy,
}

impl Sign {
    pub(super) fn build(self, kit: &Kit) -> El {
        let size = measures(kit).icon.regular;
        match self {
            Sign::Glyph(glyph, color) => icon(glyph, size).color(color),
            // The text beside it says what happens; the English label of the spinner would say it again.
            Sign::Busy => Spinner::new()
                .size(size)
                .color(kit.c.icon_accent)
                .build(kit)
                .role("none")
                .label(""),
        }
    }
}

/// The one action of a banner.
pub(super) struct Action<'a> {
    /// The last part of the element key.
    pub(super) id: &'static str,
    pub(super) label: &'a str,
    /// Without one, the button is disabled.
    pub(super) handler: Option<TxHandler>,
}

/// A line that tells a state, with its reason and action.
pub(super) struct Banner<'a> {
    pub(super) key: String,
    pub(super) sign: Sign,
    pub(super) title: String,
    pub(super) detail: Option<String>,
    /// Errors interrupt the user; everything else waits (`CNS-004`).
    pub(super) alert: bool,
    pub(super) action: Option<Action<'a>>,
}

impl Banner<'_> {
    pub(super) fn build(self, kit: &Kit) -> El {
        let layout = measures(kit);
        let space = layout.space;
        let sign = self.sign.build(kit);
        // The name holds the reason too, so that one announcement tells all of it.
        let name = match &self.detail {
            Some(detail) => format!("{}. {detail}", self.title),
            None => self.title.clone(),
        };
        let line = |s: String| {
            text(s)
                .wrap()
                .self_stretch()
                .selectable(true)
                .selection_color(kit.selection())
        };
        let mut lines = vec![line(self.title).font(kit.ty.body).color(kit.c.text_base)];
        lines.extend(
            self.detail
                .map(|detail| line(detail).font(caption(kit)).color(kit.c.text_muted)),
        );
        let mut children = vec![
            sign,
            col()
                .selection_group(true)
                .grow(1.0)
                .min_w(0.0)
                .gap(space.hairline)
                .children(lines),
        ];
        children.extend(self.action.map(|action| {
            let button = Button::new(action.label.to_owned()).press_on_return(true);
            let button = match action.handler {
                Some(handler) => button.on_press(handler),
                None => button.disabled(true),
            };
            button.build(kit).key(format!("{}/{}", self.key, action.id))
        }));
        row()
            .key(self.key)
            .role(if self.alert { "alert" } else { "status" })
            .label(name)
            .self_stretch()
            .items_center()
            .gap(space.related)
            .padding(space.panel)
            .children(children)
    }
}
