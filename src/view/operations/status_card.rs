//! `StatusCard`: one figure with its state.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, Tx, TxHandler, col, row, text};
use rune_kit::Kit;

use super::parts::{brief, quiet, status_name, status_sign};
use super::resource::ResourceStatus;
use crate::view::messages::OperationsMessages;
use crate::view::tokens::{measures, text_roles};

/// The least width of a card, in rows.
const WIDTH: f32 = 5.0;
/// The same with the figure beside the label, so that two stand side by side on a phone.
const NARROW: f32 = 3.25;

/// A figure that says how something does, such as the number of failed services. With a handler the
/// card is a button, for example a filter.
///
/// ```
/// # use rune_kit_extended::view::operations::{ResourceStatus, StatusCard};
/// # use rune_kit_extended::rune_kit::Kit;
/// let element = StatusCard::new("queue", "Waiting jobs", "1,204", ResourceStatus::Degraded)
///     .note("Twice as many as an hour ago")
///     .build(&Kit::neutral(false));
/// ```
#[must_use = "build gives the element"]
pub struct StatusCard {
    key: String,
    label: String,
    value: String,
    status: ResourceStatus,
    note: Option<String>,
    chosen: Option<bool>,
    compact: bool,
    press: Option<TxHandler>,
}

impl StatusCard {
    /// A card with the element key `key`.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        value: impl Into<String>,
        status: ResourceStatus,
    ) -> StatusCard {
        StatusCard {
            key: key.into(),
            label: label.into(),
            value: value.into(),
            status,
            note: None,
            chosen: None,
            compact: false,
            press: None,
        }
    }

    /// A line below the figure, such as how it changed.
    pub fn note(mut self, note: impl Into<String>) -> StatusCard {
        self.note = Some(note.into());
        self
    }

    /// Whether the card is a switch that is on, such as a filter in use.
    pub fn chosen(mut self, chosen: bool) -> StatusCard {
        self.chosen = Some(chosen);
        self
    }

    /// Puts the figure beside the label instead of below it, for a narrow place.
    pub fn compact(mut self, on: bool) -> StatusCard {
        self.compact = on;
        self
    }

    /// Makes the card a button.
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> StatusCard {
        let f = Rc::new(f);
        self.press = Some(TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, tx)));
        self
    }

    /// The element. Cards in one line share its width.
    pub fn build(self, kit: &Kit) -> El {
        let layout = measures(kit);
        let messages = kit.ext::<OperationsMessages>();
        let status = status_name(&messages, self.status);
        let (label, value) = (brief(self.label), brief(self.value));
        let note = self.note.map(brief);
        let mut said = format!("{label}: {value}");
        // The label of a card can be the state itself.
        if label != status {
            said = format!("{said}, {status}");
        }
        if let Some(note) = &note {
            said = format!("{said}, {note}");
        }
        let roles = text_roles(kit);
        let mut head = row()
            .self_stretch()
            .items_center()
            .gap(layout.space.related)
            .child(status_sign(kit, self.status))
            .child(quiet(kit, label).wrap().min_w(0.0).shrink());
        let value = text(value)
            .readable(kit)
            .font(if self.compact {
                kit.ty.ui_medium
            } else {
                roles.style(roles.h3)
            })
            .color(kit.c.text_base)
            .single_line();
        let value = if self.compact {
            head = head.child(row().grow(1.0)).child(value);
            None
        } else {
            Some(value)
        };
        let note = note.map(|note| quiet(kit, note).wrap());
        let mut card = col()
            .key(self.key)
            .grow(1.0)
            .w(0.0)
            .min_w(layout.size.row * if self.compact { NARROW } else { WIDTH })
            .min_h(layout.target)
            .justify_center()
            .gap(layout.space.control)
            .px(layout.space.group)
            .py(layout.space.related)
            .radius(layout.shape.panel)
            .fill(kit.c.bg_base)
            .border(layout.shape.line, kit.c.border_base)
            .role("group")
            .label(said)
            .child(head)
            .children(value)
            .children(note);
        if self.chosen == Some(true) {
            card = card
                .fill(kit.c.hover)
                .border(layout.shape.line, kit.c.icon_accent);
        }
        if let Some(press) = self.press {
            card = card
                .role("button")
                .focusable(true)
                .hover(kit.c.hover)
                .on_press(press)
                .press_on_return();
            if let Some(chosen) = self.chosen {
                card = card.checked(chosen);
            }
        }
        card
    }
}
