//! `ConflictList`: changes of the user that meet other changes.

use rune::{El, Tx, col, icon, row, text};
use rune_kit::{Button, Kit, glyphs};

use super::Emit;
use crate::model::base::Id;
use crate::view::messages::{Messages, fill};
use crate::view::tokens::{caption, measures, text_roles};

/// One side of a conflict.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConflictVersion {
    /// The value, as the host writes it.
    pub value: String,
    /// Such as who changed it and when, in the words of the host.
    pub detail: Option<String>,
}

impl ConflictVersion {
    /// A version without a detail.
    pub fn new(value: impl Into<String>) -> ConflictVersion {
        ConflictVersion {
            value: value.into(),
            detail: None,
        }
    }
}

/// A change that cannot be applied without a decision of the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conflict {
    /// Unique in the list.
    pub id: Id,
    /// What was changed.
    pub title: String,
    /// The user's value.
    pub mine: ConflictVersion,
    /// The other value.
    pub theirs: ConflictVersion,
}

impl Conflict {
    /// A conflict between two versions.
    pub fn new(
        id: Id,
        title: impl Into<String>,
        mine: ConflictVersion,
        theirs: ConflictVersion,
    ) -> Conflict {
        Conflict {
            id,
            title: title.into(),
            mine,
            theirs,
        }
    }
}

/// Which value the user wants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConflictChoice {
    /// The user's own.
    KeepMine,
    /// The other one.
    TakeTheirs,
}

/// A decision of the user. The host applies it and removes the conflict, or does not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConflictEvent {
    /// The conflict.
    pub id: Id,
    /// What the user chose.
    pub choice: ConflictChoice,
}

/// The conflicts, each with both values side by side. The view decides none of them.
#[must_use = "build gives the element"]
pub struct ConflictList<'a> {
    key: String,
    conflicts: &'a [Conflict],
    emit: Option<Emit<ConflictEvent>>,
}

impl<'a> ConflictList<'a> {
    /// The list of these conflicts.
    pub fn new(key: impl Into<String>, conflicts: &'a [Conflict]) -> ConflictList<'a> {
        ConflictList {
            key: key.into(),
            conflicts,
            emit: None,
        }
    }

    /// Reports each decision. Without a handler the buttons are disabled.
    pub fn on_decide<S: 'static>(
        mut self,
        f: impl Fn(&mut S, ConflictEvent, &mut Tx) + 'static,
    ) -> ConflictList<'a> {
        self.emit = Some(Emit::new(f));
        self
    }

    /// Enabled buttons that report nothing, for the stories.
    #[cfg(feature = "stories")]
    pub(in crate::view) fn idle(mut self) -> ConflictList<'a> {
        self.emit = Some(Emit::idle());
        self
    }

    /// The element.
    pub fn build(self, kit: &Kit) -> El {
        let layout = measures(kit);
        let list = col()
            .key(self.key.clone())
            .self_stretch()
            .gap(layout.space.group);
        if self.conflicts.is_empty() {
            return list;
        }
        let messages = kit.ext::<Messages>();
        let count = self.conflicts.len().to_string();
        let title = fill(&messages.conflicts, &[("count", &count)]);
        // Only the count is announced; the cards would be far too much to read out.
        let heading = row()
            .key(format!("{}/count", self.key))
            .role("status")
            .label(title.clone())
            .gap(layout.space.related)
            .items_center()
            .child(icon(&glyphs::WARNING, layout.icon.regular).color(kit.c.warning.icon))
            .child(
                text(title)
                    .font(kit.ty.body)
                    .color(kit.c.text_base)
                    .selectable(true)
                    .selection_color(kit.selection()),
            );
        let cards = self.conflicts.iter().map(|c| self.card(kit, c));
        list.child(heading).children(cards)
    }

    fn card(&self, kit: &Kit, conflict: &Conflict) -> El {
        let messages = kit.ext::<Messages>();
        let mine = self.side(kit, conflict, ConflictChoice::KeepMine);
        let theirs = self.side(kit, conflict, ConflictChoice::TakeTheirs);
        let space = measures(kit).space;
        let roles = text_roles(kit);
        col()
            .key(format!("{}/conflict/{}", self.key, conflict.id.key_part()))
            .role("group")
            .label(conflict.title.clone())
            .self_stretch()
            .gap(space.related)
            .padding(space.panel)
            .radius(measures(kit).shape.panel)
            .fill(kit.c.bg_base)
            .border(measures(kit).shape.line, kit.c.border_base)
            .child(
                text(conflict.title.clone())
                    .font(roles.style(roles.h5))
                    .color(kit.c.text_base)
                    .selectable(true)
                    .selection_color(kit.selection()),
            )
            .child(
                row()
                    .self_stretch()
                    .gap(space.group)
                    .child(mine.label(messages.conflict_mine.clone()))
                    .child(theirs.label(messages.conflict_theirs.clone())),
            )
    }

    /// The column of one value, with the button that chooses it.
    fn side(&self, kit: &Kit, conflict: &Conflict, choice: ConflictChoice) -> El {
        let messages = kit.ext::<Messages>();
        let (slug, heading, decision, version) = match choice {
            ConflictChoice::KeepMine => (
                "mine",
                &messages.conflict_mine,
                &messages.conflict_keep_mine,
                &conflict.mine,
            ),
            ConflictChoice::TakeTheirs => (
                "theirs",
                &messages.conflict_theirs,
                &messages.conflict_take_theirs,
                &conflict.theirs,
            ),
        };
        // Stretched, so that a long value wraps inside its column.
        let line = |s: String| {
            text(s)
                .wrap()
                .self_stretch()
                .selectable(true)
                .selection_color(kit.selection())
        };
        let small = |s: String| line(s).font(caption(kit)).color(kit.c.text_muted);
        let space = measures(kit).space;
        let value = line(version.value.clone())
            .font(kit.ty.body)
            .color(kit.c.text_base);
        let lines = col()
            .selection_group(true)
            .self_stretch()
            .gap(space.hairline)
            .child(small(heading.clone()))
            .child(value)
            .children(version.detail.clone().map(small));
        let name = fill(
            &messages.conflict_decision,
            &[("decision", decision), ("title", &conflict.title)],
        );
        let button = Button::new(decision.clone()).press_on_return(true);
        let button = match &self.emit {
            Some(emit) => button.on_press(emit.handler(Some(ConflictEvent {
                id: conflict.id.clone(),
                choice,
            }))),
            None => button.disabled(true),
        };
        let button = button
            .build(kit)
            .key(format!(
                "{}/conflict/{}/{slug}",
                self.key,
                conflict.id.key_part()
            ))
            .label(name);
        col()
            .role("group")
            // From no width, both columns grow alike, however long the values are.
            .w(0.0)
            .grow(1.0)
            .min_w(0.0)
            .gap(space.related)
            .items_start()
            .child(lines)
            .child(button)
    }
}
