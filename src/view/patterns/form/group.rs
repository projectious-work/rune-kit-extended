//! The groups of a form that repeat (`form-groups`): a panel for each row with its fields and the
//! buttons that move and remove it, and a button that adds one.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, LiveRegion, Tx, TxHandler, col, row, text};
use rune_kit::{Button, ControlSize, IconButton, IconButtonVariant, Kit, glyphs};

use super::{Form, Host};
use crate::model::base::Id;
use crate::model::form::{FieldSpec, FormEvent, GroupState};
use crate::view::messages::{InputMessages, Messages, fill};
use crate::view::tokens::{caption, measures, text_roles};

/// How many fields of the least width stand beside each other in the width of reading text.
const FIELDS_ACROSS: f32 = 4.0;

/// What a button of a group does.
pub(super) struct Act {
    event: FormEvent,
    /// What has the focus afterwards.
    focus: String,
    /// What a screen reader says afterwards.
    said: Option<String>,
}

impl<S: 'static> Host<S> {
    pub(super) fn act_on(&self, act: Act) -> TxHandler {
        let handler = Rc::clone(&self.handler);
        TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            handler(s, act.event.clone(), tx);
            tx.focus(act.focus.clone(), true);
            tx.scroll_into_view(act.focus.clone());
            if let Some(said) = &act.said {
                tx.announce(said.clone(), LiveRegion::Polite);
            }
        })
    }
}

/// What all rows of a group share while they are drawn.
struct Parts<'a> {
    messages: &'a Messages,
    texts: &'a InputMessages,
    group: &'a GroupState,
    /// The key of the group.
    key: String,
    /// The field that the submit button moves the focus to.
    focus: Option<String>,
}

impl Parts<'_> {
    fn name(&self, place: usize) -> String {
        let place = (place + 1).to_string();
        let item = &self.group.spec().item;
        fill(&self.texts.group_row, &[("item", item), ("place", &place)])
    }

    fn button(&self, row: u64, what: &str) -> String {
        format!("{}/row/{row}/{what}", self.key)
    }

    fn add(&self) -> String {
        format!("{}/add", self.key)
    }
}

impl Form<'_> {
    pub(super) fn group(
        &self,
        kit: &Kit,
        messages: &Messages,
        group: &GroupState,
        focus: Option<String>,
        layer: &mut Vec<El>,
    ) -> El {
        let spec = group.spec();
        let layout = measures(kit);
        let texts = kit.ext::<InputMessages>();
        let parts = Parts {
            messages,
            texts: &texts,
            group,
            key: format!("{}/group/{}", self.key, spec.id.key_part()),
            focus,
        };
        let roles = text_roles(kit);
        let mut out = col()
            .key(parts.key.clone())
            .role("group")
            .label(spec.label.clone())
            .w_full()
            .gap(layout.space.related)
            .items_start()
            .child(
                text(spec.label.clone())
                    .readable(kit)
                    .key("heading")
                    .role("heading")
                    .font(roles.style(roles.h4))
                    .color(kit.c.text_base),
            );
        for place in 0..group.rows().len() {
            out = out.child(self.row(kit, &parts, place, layer));
        }
        let note = |key: &str, said: String| {
            let note = text(said)
                .readable(kit)
                .key(key.to_owned())
                .font(caption(kit));
            note.color(kit.c.text_muted).wrap()
        };
        if group.rows().is_empty() {
            out = out.child(note("empty", texts.group_empty.clone()));
        }
        if group.rows().len() >= spec.max {
            let max = spec.max.to_string();
            out = out.child(note("full", fill(&texts.group_full, &[("max", &max)])));
        }
        let add =
            Button::new(fill(&texts.group_add, &[("item", &spec.item)])).press_on_return(true);
        let add = match &self.wire {
            Some(wire) if group.can_add() => add.on_press(wire.act(Act {
                event: FormEvent::RowAdded(spec.id.clone()),
                focus: self.first_field(group, group.next_row()),
                said: None,
            })),
            _ => add.disabled(true),
        };
        out.child(add.build(kit).key(parts.add()))
    }

    /// The key of the first field of a row that shows without an answer.
    fn first_field(&self, group: &GroupState, row: u64) -> String {
        let shown = |f: &&FieldSpec| f.condition.is_none();
        let fields = &group.spec().fields;
        let field = fields.iter().find(shown).or(fields.first());
        let field = field.map_or_else(|| Id::new(""), |f| f.id.clone());
        let id = Id::new(format!("{}/{row}/{field}", group.spec().id));
        format!("{}/field/{}", self.key, id.key_part())
    }

    /// One row: its name and buttons, and its fields beside each other where there is room.
    fn row(&self, kit: &Kit, parts: &Parts, place: usize, layer: &mut Vec<El>) -> El {
        let layout = measures(kit);
        let number = parts.group.rows()[place];
        let name = parts.name(place);
        let head = row()
            .w_full()
            .items_center()
            .gap(layout.space.related)
            .child(
                text(name.clone())
                    .readable(kit)
                    .font(kit.ty.ui_medium)
                    .color(kit.c.text_base)
                    .grow(1.0)
                    .a11y_hidden(),
            )
            .child(self.shift(kit, parts, place, -1))
            .child(self.shift(kit, parts, place, 1))
            .child(self.remove(kit, parts, place));
        let least = layout.size.reading / FIELDS_ACROSS;
        let mut fields = row()
            .w_full()
            .flex_wrap()
            .items_start()
            .gap(layout.space.related);
        let id = parts.group.spec().id.as_str();
        for field in self.form.row_fields(id, number) {
            if field.visible() {
                let field = self.field(kit, parts.messages, field, parts.focus.clone(), layer);
                fields = fields.child(col().w(least).min_w(least).grow(1.0).child(field));
            }
        }
        col()
            .key(format!("{}/row/{number}", parts.key))
            .role("group")
            .label(name)
            .w_full()
            .gap(layout.space.related)
            .padding(layout.space.panel)
            .radius(layout.shape.panel)
            .fill(kit.c.bg_base)
            .border(layout.shape.line, kit.c.border_base)
            .child(head)
            .child(fields)
    }

    /// The button that moves a row one place toward the start (`by` -1) or the end (1).
    fn shift(&self, kit: &Kit, parts: &Parts, place: usize, by: isize) -> El {
        let group = parts.group;
        let number = group.rows()[place];
        let last = group.rows().len() - 1;
        let to = place.saturating_add_signed(by).min(last);
        let (glyph, text, own, other) = if by < 0 {
            (&glyphs::CHEVRON_UP, &parts.texts.group_up, "up", "down")
        } else {
            (&glyphs::CHEVRON_DOWN, &parts.texts.group_down, "down", "up")
        };
        // At the end the button is disabled, so the one for the way back gets the focus.
        let stays = if to == 0 || to == last { other } else { own };
        let count = group.rows().len().to_string();
        let moved = [
            ("item", group.spec().item.as_str()),
            ("place", &(to + 1).to_string()),
            ("count", &count),
        ];
        let act = (to != place).then(|| Act {
            event: FormEvent::RowMoved {
                group: group.spec().id.clone(),
                row: number,
                by,
            },
            focus: parts.button(number, stays),
            said: Some(fill(&parts.texts.group_moved, &moved)),
        });
        let button = IconButton::new(glyph).help(fill(text, &[("row", &parts.name(place))]));
        self.header_button(kit, button, act, parts.button(number, own))
    }

    fn remove(&self, kit: &Kit, parts: &Parts, place: usize) -> El {
        let group = parts.group;
        let rows = group.rows();
        let name = parts.name(place);
        let next = rows
            .get(place + 1)
            .or_else(|| rows.get(place.checked_sub(1)?));
        // One more must be left to remove, or the button of the next row is disabled then.
        let next = next.filter(|_| rows.len() - 1 > group.spec().min);
        let act = group.can_remove().then(|| Act {
            event: FormEvent::RowRemoved {
                group: group.spec().id.clone(),
                row: rows[place],
            },
            focus: next.map_or_else(|| parts.add(), |row| parts.button(*row, "remove")),
            said: Some(fill(&parts.texts.group_removed, &[("row", &name)])),
        });
        let help = fill(&parts.texts.group_remove, &[("row", &name)]);
        let button = IconButton::new(kit.glyph.close).help(help);
        self.header_button(kit, button, act, parts.button(rows[place], "remove"))
    }

    fn header_button(&self, kit: &Kit, button: IconButton, act: Option<Act>, key: String) -> El {
        let button = button
            .variant(IconButtonVariant::Ghost)
            .control_size(ControlSize::Small)
            .press_on_return(true);
        let button = match (&self.wire, act) {
            (Some(wire), Some(act)) => button.on_press(wire.act(act)),
            _ => button.disabled(true),
        };
        button.build(kit).key(key)
    }
}
