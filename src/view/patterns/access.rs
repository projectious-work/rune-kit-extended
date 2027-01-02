//! `AccessList` and `AccessSummary`: what the application can reach, and the way to end it.

use crate::view::tokens::Readable;
use rune::{El, Tx, TxHandler, col, row, text};
use rune_kit::{Button, ButtonVariant, Kit, glyphs};

use super::Emit;
use super::banner::Sign;
use crate::model::base::Id;
use crate::view::messages::{Messages, fill};
use crate::view::tokens::{caption, measures, text_roles};

/// Whether the application can use an access, as the host knows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AccessState {
    /// The application can use it now.
    Active,
    /// The host is ending it. Until it says otherwise, the application can still use it.
    Ending,
    /// It was granted and is not in use; the application can take it up again without asking.
    Remembered,
    /// The application needs it and does not have it.
    Missing,
}

impl AccessState {
    /// Whether the application can use the access right now.
    #[must_use]
    pub fn is_active(self) -> bool {
        matches!(self, AccessState::Active | AccessState::Ending)
    }
}

/// Something that the application can reach, in the words of the host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Access {
    /// Unique in the list.
    pub id: Id,
    /// What it is, such as a folder, a service or an agent.
    pub kind: String,
    /// Which one.
    pub name: String,
    /// What the application may do with it.
    pub allows: String,
    /// Whether it is in use.
    pub state: AccessState,
    /// Such as since when, or why ending it failed.
    pub detail: Option<String>,
}

impl Access {
    /// An access without a detail.
    pub fn new(
        id: Id,
        kind: impl Into<String>,
        name: impl Into<String>,
        allows: impl Into<String>,
        state: AccessState,
    ) -> Access {
        Access {
            id,
            kind: kind.into(),
            name: name.into(),
            allows: allows.into(),
            state,
            detail: None,
        }
    }
}

/// The names of the accesses that are active, and their count as a sentence.
fn active(kit: &Kit, accesses: &[Access]) -> (String, Vec<String>) {
    let names: Vec<String> = accesses
        .iter()
        .filter(|access| access.state.is_active())
        .map(|access| access.name.clone())
        .collect();
    let count = names.len().to_string();
    let title = fill(&kit.ext::<Messages>().access_count, &[("count", &count)]);
    (title, names)
}

/// The accesses in the order of the host. An active one offers to end it: the host does that and
/// reports the new state.
#[must_use = "build gives the element"]
pub struct AccessList<'a> {
    key: String,
    accesses: &'a [Access],
    emit: Option<Emit<Id>>,
}

impl<'a> AccessList<'a> {
    /// The list of these accesses.
    pub fn new(key: impl Into<String>, accesses: &'a [Access]) -> AccessList<'a> {
        AccessList {
            key: key.into(),
            accesses,
            emit: None,
        }
    }

    /// Reports the access that the user wants to end. Without a handler the buttons are disabled.
    pub fn on_end<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Id, &mut Tx) + 'static,
    ) -> AccessList<'a> {
        self.emit = Some(Emit::new(f));
        self
    }

    /// Enabled buttons that report nothing, for the stories.
    #[cfg(feature = "stories")]
    pub(in crate::view) fn idle(mut self) -> AccessList<'a> {
        self.emit = Some(Emit::idle());
        self
    }

    /// The element.
    pub fn build(self, kit: &Kit) -> El {
        let layout = measures(kit);
        let messages = kit.ext::<Messages>();
        let (title, _) = active(kit, self.accesses);
        // Only the count is announced; the entries would be too much to read out.
        let heading = text(title.clone())
            .key(format!("{}/count", self.key))
            .role("status")
            .label(title)
            .font(kit.ty.body)
            .color(kit.c.text_base)
            .selectable(true)
            .selection_color(kit.selection());
        let all = col()
            .key(self.key.clone())
            .self_stretch()
            .gap(layout.space.related)
            .child(heading);
        if self.accesses.is_empty() {
            let none = text(messages.access_none.clone())
                .wrap()
                .self_stretch()
                .font(kit.ty.body)
                .color(kit.c.text_muted)
                .selectable(true)
                .selection_color(kit.selection());
            return all.child(none);
        }
        let mut rows = Vec::with_capacity(self.accesses.len() * 2);
        for access in self.accesses {
            if !rows.is_empty() {
                let line = col().self_stretch().h(layout.shape.line);
                rows.push(line.fill(kit.c.border_muted));
            }
            rows.push(self.entry(kit, access));
        }
        let list = col()
            .role("list")
            .label(messages.access_list.clone())
            .self_stretch()
            .radius(layout.shape.panel)
            .fill(kit.c.bg_base)
            .border(layout.shape.line, kit.c.border_base)
            .children(rows);
        all.child(list)
    }

    fn entry(&self, kit: &Kit, access: &Access) -> El {
        let messages = kit.ext::<Messages>();
        let space = measures(kit).space;
        let (sign, state) = match access.state {
            AccessState::Active => (
                Sign::Glyph(&glyphs::CIRCLE_CHECK, kit.c.success.icon),
                &messages.access_active,
            ),
            AccessState::Ending => (Sign::Busy, &messages.access_ending),
            AccessState::Remembered => (
                Sign::Glyph(&glyphs::CLOCK, kit.c.icon_muted),
                &messages.access_remembered,
            ),
            AccessState::Missing => (
                Sign::Glyph(&glyphs::CIRCLE_X, kit.c.warning.icon),
                &messages.access_missing,
            ),
        };
        let facts = fill(
            &messages.access_facts,
            &[("kind", &access.kind), ("state", state)],
        );
        let line = |s: String| {
            text(s)
                .wrap()
                .self_stretch()
                .selectable(true)
                .selection_color(kit.selection())
        };
        let small = |s: String, color| line(s).font(caption(kit)).color(color);
        let roles = text_roles(kit);
        let title = roles.style(roles.h5);
        let lines = col()
            .selection_group(true)
            .grow(1.0)
            .min_w(0.0)
            .gap(space.hairline)
            .child(line(access.name.clone()).font(title).color(kit.c.text_base))
            .child(small(access.allows.clone(), kit.c.text_base))
            .child(small(facts.clone(), kit.c.text_muted))
            .children(
                access
                    .detail
                    .clone()
                    .map(|detail| small(detail, kit.c.text_muted)),
            );
        // The sign stands beside the name, however many lines follow.
        let sign = col()
            .h(title.line_height)
            .justify_center()
            .child(sign.build(kit));
        let key = format!("{}/access/{}", self.key, access.id.key_part());
        let button = access.state.is_active().then(|| {
            // The button stays while the host ends the access, so that the row does not jump.
            let emit = self
                .emit
                .as_ref()
                .filter(|_| access.state == AccessState::Active);
            let button = Button::new(messages.access_end.clone()).press_on_return(true);
            let button = match emit {
                Some(emit) => button.on_press(emit.handler(Some(access.id.clone()))),
                None => button.disabled(true),
            };
            let name = fill(
                &messages.access_end_name,
                &[
                    ("end", &messages.access_end),
                    ("name", &access.name),
                    ("kind", &access.kind),
                ],
            );
            button.build(kit).key(format!("{key}/end")).label(name)
        });
        row()
            .key(key)
            .role("listitem")
            .label(format!("{}. {facts}", access.name))
            .self_stretch()
            .items_start()
            .gap(space.related)
            .padding(space.panel)
            .child(sign)
            .child(lines)
            .children(button)
    }
}

/// One line for a status bar: how many accesses are active, and which.
#[must_use = "build gives the element"]
pub struct AccessSummary<'a> {
    key: String,
    accesses: &'a [Access],
    open: Option<TxHandler>,
}

impl<'a> AccessSummary<'a> {
    /// The line for these accesses; only the active ones show.
    pub fn new(key: impl Into<String>, accesses: &'a [Access]) -> AccessSummary<'a> {
        AccessSummary {
            key: key.into(),
            accesses,
            open: None,
        }
    }

    /// Adds a button and reports that the user wants to see the list. Without it there is none.
    pub fn on_open<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &mut Tx) + 'static,
    ) -> AccessSummary<'a> {
        self.open = Some(TxHandler::new(f));
        self
    }

    /// A button that does nothing, for the stories.
    #[cfg(feature = "stories")]
    pub(in crate::view) fn idle(mut self) -> AccessSummary<'a> {
        self.open = Some(TxHandler::any(|_| {}));
        self
    }

    /// The element.
    pub fn build(self, kit: &Kit) -> El {
        let messages = kit.ext::<Messages>();
        let space = measures(kit).space;
        let (title, names) = active(kit, self.accesses);
        let names = names.join(", ");
        let sign = if names.is_empty() {
            Sign::Glyph(&glyphs::LOCK, kit.c.icon_muted)
        } else {
            Sign::Glyph(&glyphs::CIRCLE_CHECK, kit.c.success.icon)
        };
        // The names may be cut off on screen; the name of the line holds all of them.
        let name = if names.is_empty() {
            title.clone()
        } else {
            format!("{title}. {names}")
        };
        let line = row()
            .role("status")
            .label(name)
            .shrink()
            .min_w(0.0)
            .items_center()
            .gap(space.control)
            .child(sign.build(kit))
            .child(
                text(title)
                    .readable(kit)
                    .font(kit.ty.small)
                    .color(kit.c.text_base),
            )
            .children((!names.is_empty()).then(|| {
                text(names)
                    .readable(kit)
                    .truncate()
                    .shrink()
                    .min_w(0.0)
                    .font(kit.ty.small)
                    .color(kit.c.text_muted)
            }));
        let button = self.open.map(|open| {
            Button::new(messages.access_show.clone())
                .variant(ButtonVariant::Ghost)
                .press_on_return(true)
                .on_press(open)
                .build(kit)
                .key(format!("{}/show", self.key))
        });
        row()
            .key(self.key)
            .self_stretch()
            .min_w(0.0)
            .items_center()
            .gap(space.related)
            .child(line)
            .children(button)
    }
}
