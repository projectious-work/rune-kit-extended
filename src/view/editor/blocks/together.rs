//! A document of blocks that several people write at the same time.

use std::ops::Range;

use rune::{El, TextHighlight, TxHandler};
use rune_kit::Kit;

use super::super::carets::{caret_key, carets, goes_on, names};
use super::field::{Field, marks_of, text_of};
use super::state::BlockEditorState;
use super::view::BlockEditor;
use crate::model::base::{Id, ModelError, Person, Received, Sent, Shared, Spot};
use crate::model::editor::{BlockChange, BlockId, BlockPlace, JointBlocks};

/// The name of a block in a [`Spot`].
pub(super) fn spot_of(block: BlockId) -> Id {
    Id::new(block.0.to_string())
}

/// The name of a cell in a [`Spot`].
fn part_of(cell: Option<(usize, usize)>) -> Option<Id> {
    cell.map(|(row, column)| Id::new(format!("{row}/{column}")))
}

/// Where a spot is in the document, once with where the selection began and once with the caret.
fn places(spot: &Spot) -> Option<[BlockPlace; 2]> {
    let block = BlockId(spot.item.as_str().parse().ok()?);
    let cell = match &spot.part {
        None => None,
        Some(part) => {
            let (row, column) = part.as_str().split_once('/')?;
            Some((row.parse().ok()?, column.parse().ok()?))
        }
    };
    Some(
        spot.text
            .unwrap_or_default()
            .map(|at| BlockPlace { block, cell, at }),
    )
}

/// Where the selection is after the changes of someone else; `None` if its text is gone.
fn follow(changes: &[BlockChange], ends: [BlockPlace; 2]) -> Option<[BlockPlace; 2]> {
    let step = |place, change: &BlockChange| change.follow(place);
    let [from, to] = ends.map(|place| changes.iter().try_fold(place, step));
    let to = to?;
    // A selection ends at the edge of a text.
    let from = from.filter(|from| Field::of(*from) == Field::of(to));
    Some([from.unwrap_or(to), to])
}

impl BlockEditorState {
    /// Opens a document that others change at the same time. The host sends what
    /// [`BlockEditorState::outgoing`] gives, and hands what comes to [`BlockEditorState::receive`].
    /// Undo then takes back only the steps of this user. [`BlockEditorState::open`] ends it. Above
    /// a limit nothing changes.
    pub fn share(&mut self, shared: Shared<JointBlocks>) -> Result<(), ModelError> {
        self.open(shared.data().document())?;
        self.document.number_for(shared.site());
        self.shared = Some(shared);
        Ok(())
    }

    /// The document as everyone has it, such as for someone who joins.
    pub fn shared(&self) -> Option<&Shared<JointBlocks>> {
        self.shared.as_ref()
    }

    /// The message that the host sends now, as [`Shared::outgoing`]. Ask after every change and
    /// after every message that came.
    pub fn outgoing(&mut self) -> Option<Sent<BlockChange>> {
        self.shared.as_mut()?.outgoing()
    }

    /// Takes a message in the common order, the own ones too, as [`Shared::receive`]. `None` if the
    /// document is not shared. The caret stays at its words, also if they come into another block,
    /// and those of the others move along.
    pub fn receive(&mut self, message: Sent<BlockChange>) -> Option<Received<BlockChange>> {
        let shared = self.shared.as_mut()?;
        let received = shared.receive(message);
        let lost = shared.lost();
        let Received::Others(changes) = &received else {
            self.refused |= lost;
            return Some(received);
        };
        self.document = self.document.with_blocks_of(shared.data());
        self.presence.follow(|spot| {
            let Some(ends) = places(spot) else {
                return Some(spot.clone());
            };
            let [from, to] = follow(changes, ends)?;
            Some(Spot {
                item: spot_of(to.block),
                part: part_of(to.cell),
                text: spot.text.map(|_| [from.at, to.at]),
                ..spot.clone()
            })
        });
        self.run = self.run.and_then(|run| Some(follow(changes, [run; 2])?[1]));
        let own = self.ends().map(|ends| follow(changes, ends));
        let active = self.active.and_then(|field| self.fields.get(&field));
        let focused = active.is_some_and(|edit| edit.focused);
        #[cfg(feature = "formulas")]
        if let (Some(writing), Some(field)) = (&mut self.formula, self.active) {
            writing.follow(|at| Some(follow(changes, [field.at(at); 2])?[1].at));
        }
        if let Some(choice) = self.choice {
            let start = choice.field.at(choice.start);
            match follow(changes, [start; 2]) {
                Some([_, to]) => {
                    if let Some(choice) = &mut self.choice {
                        (choice.field, choice.start) = (Field::of(to), to.at);
                    }
                }
                // The host may still answer; nobody waits for it then.
                None => drop(self.close_choice()),
            }
        }
        self.version += 1;
        self.refresh();
        self.take_texts();
        self.sync();
        if let Some(ends) = own {
            self.take_ends(ends, focused);
        }
        self.refused |= lost;
        Some(received)
    }

    /// Where the user is, for the others: the host sends it when
    /// [`Presence::moved`](crate::model::base::Presence::moved) says so.
    pub fn spot(&self) -> Option<Spot> {
        let [from, to] = self.ends()?;
        let writing = self.active.and_then(|field| self.fields.get(&field));
        Some(Spot {
            item: spot_of(to.block),
            part: part_of(to.cell),
            text: Some([from.at, to.at]),
            writing: writing.is_some_and(|edit| edit.focused),
        })
    }

    /// Both ends of the selection.
    fn ends(&self) -> Option<[BlockPlace; 2]> {
        let field = self.active?;
        let ends = self.fields.get(&field);
        let ends = ends.map_or([0, 0], |edit| [edit.anchor, edit.focus]);
        Some(ends.map(|at| field.at(at)))
    }

    /// Puts the selection and the focus where the words of the user are now.
    fn take_ends(&mut self, ends: Option<[BlockPlace; 2]>, focused: bool) {
        let old = self.active;
        let new = ends.map(|[_, to]| Field::of(to));
        self.active = new;
        let Some([from, to]) = ends else {
            return;
        };
        if old != new {
            // The field with the words is another one, and the focus goes along.
            for (field, edit) in &mut self.fields {
                edit.focused = focused && Some(*field) == new;
            }
        }
        if let Some(edit) = self.fields.get_mut(&Field::of(to)) {
            let [from, to] = [from.at, to.at].map(|at| edit.text.floor_char_boundary(at));
            if [edit.anchor, edit.focus] != [from, to] {
                edit.set_selection(from, to);
            }
        }
    }

    /// Writes the texts of others into the fields that are there, so that a word that the user is
    /// just composing in one of them stays.
    fn take_texts(&mut self) {
        let fields: Vec<Field> = self.fields.keys().copied().collect();
        for field in fields {
            let code = self.is_code(field);
            let Some(text) = self.text(field).cloned() else {
                continue;
            };
            if let Some(edit) = self.fields.get_mut(&field)
                && edit.is_rich() != code
                && text_of(edit) != text
            {
                edit.amend_text(text.text());
                if !code {
                    edit.set_marks(marks_of(&text));
                }
                edit.clear_history();
            }
        }
    }

    /// Tells the shared document what the user did.
    pub(super) fn written(&mut self) {
        let Some(shared) = &mut self.shared else {
            return;
        };
        let settled = self.document.with_blocks_of(shared.data());
        if settled.is(&self.document) {
            return;
        }
        let changes = shared.data().changes_to(&self.document);
        let mut joined = false;
        let mut run = None;
        if let [
            BlockChange::Write {
                block,
                cell,
                change,
            },
        ] = &changes[..]
            && let [words] = &change.words.changes()[..]
        {
            let place = |at| {
                Field {
                    block: *block,
                    cell: *cell,
                }
                .at(at)
            };
            let same = self
                .run
                .filter(|run| Field::of(*run) == Field::of(place(0)));
            let before = match self.fields.get(&Field::of(place(0))) {
                Some(edit) => &edit.text[..words.range.start.min(edit.text.len())],
                None => "",
            };
            joined = goes_on(same.map(|run| run.at), before, words);
            run = Some(place(words.range.start + words.insert.len()));
        }
        self.run = run;
        for change in changes {
            if !shared.change(change, joined) {
                self.refused = true;
            }
            joined = true;
        }
        self.document = self.document.with_blocks_of(shared.data());
        if self.refused {
            self.sync();
        }
    }

    /// A step of the shared document back or forth; gives the place of the caret, or nothing if
    /// there is no such step.
    #[allow(clippy::option_option, reason = "as the steps of the own history")]
    pub(super) fn shared_step(&mut self, back: bool) -> Option<Option<BlockPlace>> {
        let shared = self.shared.as_mut()?;
        let made = if back { shared.undo() } else { shared.redo() };
        if made.is_empty() {
            return None;
        }
        self.run = None;
        self.document = self.document.with_blocks_of(shared.data());
        let mut caret = None;
        for change in &made {
            caret = match change {
                BlockChange::Write {
                    block,
                    cell,
                    change,
                } => {
                    let end = change.words.changes().first().map(|last| last.select.end);
                    let field = Field {
                        block: *block,
                        cell: *cell,
                    };
                    end.map(|at| field.at(at)).or(caret)
                }
                BlockChange::Join { into, at, .. } => Some(BlockPlace::new(*into, *at)),
                BlockChange::Split { new, .. } => Some(BlockPlace::new(*new, 0)),
                BlockChange::Insert { block, .. } => Some(BlockPlace::new(block.id, 0)),
                other => caret.and_then(|place| other.follow(place)),
            };
        }
        Some(caret)
    }

    /// Whether others may come.
    pub(super) fn with_others(&self) -> bool {
        self.shared.is_some() || self.presence.people().others().next().is_some()
    }

    /// The carets of the others in a field.
    pub(super) fn carets(
        &self,
        field: Field,
        kit: &Kit,
        moved: impl Fn(&Range<usize>) -> Range<usize>,
    ) -> Vec<TextHighlight> {
        if self.presence.is_empty() {
            return Vec::new();
        }
        let (item, part) = (spot_of(field.block), part_of(field.cell));
        carets(&self.presence, &item, part.as_ref(), &self.key, kit, moved)
    }
}

impl<S: 'static> BlockEditor<S> {
    /// The names of the others. A press on one scrolls to their caret or block.
    pub(super) fn people(&self, state: &BlockEditorState, kit: &Kit) -> Option<El> {
        let go = |person: &Person, spot: &Spot| -> TxHandler {
            let scroll = state.scroll_key();
            let caret = caret_key(&state.key, person.id());
            let row = places(spot).map(|[_, to]| state.row_key(to.block));
            let words = spot.text.is_some();
            self.link.press(move |_, tx| {
                let (Some(row), scroll) = (row.clone(), scroll.clone()) else {
                    return;
                };
                if words {
                    tx.scroll_center_highlight_in(scroll, row, caret.clone());
                } else {
                    tx.scroll_into_view_in(scroll, row);
                }
            })
        };
        names(&state.presence, &state.key, kit, go)
    }
}
