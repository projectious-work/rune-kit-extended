//! A Markdown text that several people write at the same time.

use std::ops::Range;

use rune::{El, TextHighlight, TxHandler, row};
use rune_kit::Kit;

use super::state::MarkdownEditorState;
use crate::model::base::{Id, ModelError, Person, Presence, Received, Sent, Shared, Spot};
use crate::model::editor::{JointText, TextChange, TextDelta};
use crate::view::patterns::people;
use crate::view::tokens::{PeopleTokens, measures};

/// The name of the text of a Markdown editor in a [`Spot`]; it has only one.
const TEXT: &str = "text";
/// The most people whose names stand below the text.
const NAMED: usize = 6;

/// The key of the caret of someone.
pub(super) fn caret_key(editor: &str, person: &Id) -> String {
    format!("{editor}/person/{}", person.key_part())
}

/// Whether a change goes on with the word that was written before it, which ended at `run`.
pub(super) fn goes_on(run: Option<usize>, before: &str, change: &TextChange) -> bool {
    let space = |c: Option<char>| c.is_some_and(char::is_whitespace);
    run == Some(change.range.start)
        && change.range.is_empty()
        && !change.insert.contains('\n')
        && (space(change.insert.chars().next())
            || !space(before[..change.range.start].chars().next_back()))
}

/// The carets and the chosen words of the others in one text. `moved` gives the bytes on the screen
/// for those of the text.
pub(super) fn carets(
    presence: &Presence,
    item: &Id,
    part: Option<&Id>,
    editor: &str,
    kit: &Kit,
    moved: impl Fn(&Range<usize>) -> Range<usize>,
) -> Vec<TextHighlight> {
    let strength = kit.ext::<PeopleTokens>().selection;
    let mut out = Vec::new();
    let here = presence
        .at(item)
        .filter(|(_, spot)| spot.part.as_ref() == part);
    for (person, spot) in here {
        let (Some(range), Some([_, caret])) = (spot.selection(), spot.text) else {
            continue;
        };
        let color = people::color(kit, person);
        if !range.is_empty() {
            let wash = kit.alpha(color, strength);
            out.push(TextHighlight::new(moved(&range), wash).radius(measures(kit).shape.small));
        }
        out.push(
            TextHighlight::caret(moved(&(caret..caret)).end, color)
                .key(caret_key(editor, person.id())),
        );
    }
    out
}

impl MarkdownEditorState {
    /// Opens a text that others write in at the same time. The host sends what
    /// [`MarkdownEditorState::outgoing`] gives, and hands what comes to
    /// [`MarkdownEditorState::receive`]. Undo then takes back only the steps of this user.
    /// [`MarkdownEditorState::open`] ends it. Above a limit nothing changes.
    pub fn share(&mut self, shared: Shared<JointText>) -> Result<(), ModelError> {
        self.open(shared.data().text())?;
        self.shared = Some(shared);
        // The text may use other line breaks, or a longer text than this editor takes.
        self.written();
        Ok(())
    }

    /// The text as everyone has it, such as for someone who joins.
    pub fn shared(&self) -> Option<&Shared<JointText>> {
        self.shared.as_ref()
    }

    /// The message that the host sends now, as [`Shared::outgoing`]. Ask after every change and
    /// after every message that came.
    pub fn outgoing(&mut self) -> Option<Sent<TextDelta>> {
        self.shared.as_mut()?.outgoing()
    }

    /// Takes a message in the common order, the own ones too, as [`Shared::receive`]. `None` if the
    /// text is not shared. The caret stays at its words, and those of the others move along.
    pub fn receive(&mut self, message: Sent<TextDelta>) -> Option<Received<TextDelta>> {
        let shared = self.shared.as_mut()?;
        let received = shared.receive(message);
        let lost = shared.lost();
        if let Received::Others(changes) = &received {
            let [mut anchor, mut focus] = [self.edit.anchor, self.edit.focus];
            for change in changes {
                [anchor, focus] = [anchor, focus].map(|at| change.map(at, false));
                self.presence.follow(|spot| {
                    let text = spot.text.map(|ends| ends.map(|at| change.map(at, false)));
                    Some(Spot {
                        text,
                        ..spot.clone()
                    })
                });
                self.run = self.run.map(|at| change.map(at, false));
                #[cfg(feature = "math")]
                if let Some(writing) = &mut self.formula {
                    writing.follow(|at| Some(change.map(at, false)));
                }
            }
            self.take_shared();
            if self.edit.range() != (anchor.min(focus), anchor.max(focus)) {
                self.edit.set_selection(anchor, focus);
            }
            self.refresh();
        }
        self.refused |= lost;
        Some(received)
    }

    /// Where the user is, for the others: the host sends it when [`Presence::moved`] says so.
    pub fn spot(&self) -> Spot {
        Spot::at(Id::new(TEXT))
            .in_text(self.edit.anchor, self.edit.focus)
            .writing(self.edit.focused)
    }

    /// The field takes the text that is shared.
    pub(super) fn take_shared(&mut self) {
        if let Some(shared) = &self.shared {
            self.edit.amend_text(shared.data().text());
            self.edit.clear_history();
        }
    }

    /// Tells the shared text what the user wrote.
    pub(super) fn written(&mut self) {
        let Some(shared) = &mut self.shared else {
            return;
        };
        let before = shared.data().text();
        let Some(change) = TextChange::between(before, &self.edit.text) else {
            return;
        };
        let joined = goes_on(self.run, before, &change);
        let delta = TextDelta::of(&change, before);
        self.run = Some(change.range.start + change.insert.len());
        if !shared.change(delta, joined) {
            self.refused = true;
            self.take_shared();
        }
        // The steps of the field would take back what the others wrote.
        self.edit.clear_history();
    }

    /// A step of the shared text back or forth; `false` if it is not shared.
    pub(super) fn shared_step(&mut self, back: bool) -> bool {
        let Some(shared) = &mut self.shared else {
            return false;
        };
        let made = if back { shared.undo() } else { shared.redo() };
        self.run = None;
        let mut caret = None;
        for change in &made {
            caret = change
                .changes()
                .first()
                .map(|last| last.select.end)
                .or(caret);
        }
        self.take_shared();
        if let Some(caret) = caret {
            self.edit.clear_extra_carets();
            self.edit.set_selection(caret, caret);
        }
        true
    }

    /// Whether there are steps to take back and to do again.
    pub(super) fn steps(&self) -> (bool, bool) {
        let (back, forth) = self.edit.history_len();
        let own = (back > 0, forth > 0);
        self.shared.as_ref().map_or(own, Shared::steps)
    }

    /// The carets of the others.
    pub(super) fn carets(&self, kit: &Kit) -> Vec<TextHighlight> {
        carets(
            &self.presence,
            &Id::new(TEXT),
            None,
            &self.key,
            kit,
            Clone::clone,
        )
    }
}

/// The names of the others, each on the color of their caret. `go` gives what a press on one does.
pub(super) fn names(
    presence: &Presence,
    editor: &str,
    kit: &Kit,
    go: impl Fn(&Person, &Spot) -> TxHandler,
) -> Option<El> {
    let there = |person| presence.spot(person).filter(|_| !presence.is_hidden());
    let others = || {
        let others = presence.people().others();
        others.filter_map(|person| Some((person, there(person.id())?)))
    };
    let label = people::said(kit, others())?;
    let layout = measures(kit);
    let flags = others().take(NAMED).map(|(person, spot)| {
        let words = people::said(kit, std::iter::once((person, spot)));
        row()
            .key(format!("{editor}/name/{}", person.id().key_part()))
            .role("button")
            .selection_enabled(false)
            .label(words.unwrap_or_default())
            .min_h(layout.target.max(people::small(kit)))
            .items_center()
            .radius(layout.shape.small)
            .focusable(true)
            .press_on_return()
            .on_press(go(person, spot))
            .child(people::flag(kit, person, spot.writing))
    });
    let names = row()
        .key(format!("{editor}/people"))
        .role("group")
        .label(label)
        .flex_wrap()
        .items_center()
        .gap(layout.space.control)
        .children(flags.collect::<Vec<_>>());
    Some(names)
}
