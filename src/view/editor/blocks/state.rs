//! What a block editor remembers.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

use rune::{TextEdit, Tx};

use super::super::foot::Saving;
use super::super::places::{Marks, key as place_key};
use super::choice::{Choice, MentionChoice};
use super::field::{Field, field_of, text_of};
use super::read::read_blocks;
use crate::model::base::effort::slow_line;
use crate::model::base::{Applied, Id, Loadable, ModelError, Presence, RequestId, Shared};
use crate::model::editor::{
    BlockDocument, BlockHistory, BlockId, BlockKind, BlockLimits, BlockPlace, BlockReferences,
    JointBlocks, RichText, TextChange, TextCounts, TextPlace, count_text,
};
use crate::model::references::{ReferenceRules, References};
use crate::view::document::{line_breaks, slow_source};
use crate::view::patterns::columns::Widths;
use crate::view::patterns::people::with_presence;

/// The menu that is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OpenMenu {
    /// The kinds that the block can become.
    Kind,
    /// What can be done with the block.
    Block,
}

/// What a change of a text led to.
pub(super) enum Typed {
    /// Nothing.
    Same,
    /// The text of the field.
    Text,
    /// Other blocks too; the caret goes here.
    Blocks(BlockPlace),
}

/// The state of a [`BlockEditor`](super::BlockEditor). The host keeps it. Its debug output does not
/// contain the text.
pub struct BlockEditorState {
    pub(super) key: String,
    pub(super) document: BlockDocument,
    history: BlockHistory,
    pub(super) fields: HashMap<Field, TextEdit>,
    /// The widths of the columns of the tables. They belong to the view: Markdown has no place for
    /// them.
    pub(super) tables: HashMap<BlockId, Widths>,
    /// Where the caret is or was last.
    pub(super) active: Option<Field>,
    /// How wide the page was when it was last laid out; 0 before that.
    pub(super) width: Rc<Cell<f32>>,
    limits: BlockLimits,
    saved: BlockDocument,
    pub(super) changed: bool,
    pub(super) saving: Saving<BlockDocument>,
    pub(super) counts: TextCounts,
    pub(super) refused: bool,
    pub(super) simplified: bool,
    pub(super) menu: Option<OpenMenu>,
    pub(super) link: Option<(TextEdit, bool)>,
    /// The formula that is being written.
    #[cfg(feature = "formulas")]
    pub(super) formula: Option<super::super::formula::Writing>,
    pub(super) choice: Option<Choice>,
    pub(super) names: Loadable<Vec<MentionChoice>>,
    asked: Option<RequestId>,
    image: Option<(RequestId, BlockId)>,
    next: u64,
    /// Rises when blocks come, go or move.
    pub(super) version: u64,
    pub(super) marks: Marks<BlockDocument>,
    pub(super) presence: Presence,
    /// The document that others write in too.
    pub(super) shared: Option<Shared<JointBlocks>>,
    /// The end of what was written last, for the steps of undo in a shared document.
    pub(super) run: Option<BlockPlace>,
    pub(super) rules: Option<ReferenceRules>,
    /// The numbers of the document that they were counted for.
    counted: RefCell<Option<(BlockDocument, Rc<BlockReferences>)>>,
}

with_presence!(BlockEditorState);

impl fmt::Debug for BlockEditorState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BlockEditorState")
            .field("key", &self.key)
            .field("blocks", &self.document.blocks().len())
            .field("changed", &self.changed)
            .finish_non_exhaustive()
    }
}

/// Every text of a document must be one that can be drawn.
fn check(document: &BlockDocument, limits: &BlockLimits) -> Result<(), ModelError> {
    document.check(limits)?;
    if document.is_slow() {
        return Err(ModelError::LimitExceeded {
            limit: "paragraph_effort",
        });
    }
    Ok(())
}

/// A Markdown text must be one that can be read.
fn check_source(markdown: &str, limits: &BlockLimits) -> Result<(), ModelError> {
    let limit = if markdown.len() > limits.text_bytes {
        "text_bytes"
    // Rune's reader needs long for some texts of invisible characters too.
    } else if slow_source(markdown) || slow_line(markdown) {
        "paragraph_effort"
    } else {
        return Ok(());
    };
    Err(ModelError::LimitExceeded { limit })
}

/// The kind of block that a sign at the start of a text asks for.
fn sign_of(before: &str, now: &BlockKind) -> Option<BlockKind> {
    let sign = before.strip_suffix(' ')?;
    if *now == BlockKind::Bullet {
        return match sign {
            "[]" | "[ ]" => Some(BlockKind::Task(false)),
            "[x]" => Some(BlockKind::Task(true)),
            _ => None,
        };
    }
    if *now != BlockKind::Paragraph {
        return None;
    }
    let level = sign.len();
    Some(match sign {
        "-" | "*" | "+" => BlockKind::Bullet,
        "1." | "1)" => BlockKind::Numbered,
        "[]" | "[ ]" | "- [ ]" => BlockKind::Task(false),
        "[x]" => BlockKind::Task(true),
        ">" => BlockKind::Quote,
        _ if (1..=6).contains(&level) && sign.bytes().all(|b| b == b'#') => {
            BlockKind::Heading(u8::try_from(level).ok()?)
        }
        _ => return None,
    })
}

impl BlockEditorState {
    /// An empty document with the element key `key`.
    pub fn new(key: impl Into<String>) -> BlockEditorState {
        let mut state = BlockEditorState {
            key: key.into(),
            document: BlockDocument::default(),
            history: BlockHistory::default(),
            fields: HashMap::new(),
            tables: HashMap::new(),
            active: None,
            width: Rc::default(),
            limits: BlockLimits::default(),
            saved: BlockDocument::default(),
            changed: false,
            saving: Saving::No,
            counts: TextCounts::default(),
            refused: false,
            simplified: false,
            menu: None,
            link: None,
            #[cfg(feature = "formulas")]
            formula: None,
            choice: None,
            names: Loadable::Loading,
            asked: None,
            image: None,
            next: 0,
            version: 0,
            marks: Marks::default(),
            presence: Presence::default(),
            shared: None,
            run: None,
            rules: None,
            counted: RefCell::default(),
        };
        state.sync();
        state
    }

    /// Other limits for documents and changes that come from now on.
    pub fn set_limits(&mut self, limits: BlockLimits) {
        self.limits = limits;
    }

    /// Shows numbers and references as [`DocumentState::set_references`] does, in every text that
    /// nobody writes in (`cross-references`). They need the feature `math`.
    ///
    /// [`DocumentState::set_references`]: crate::view::document::DocumentState::set_references
    pub fn set_references(&mut self, rules: Option<ReferenceRules>) {
        self.rules = rules;
        self.counted = RefCell::default();
        self.version += 1;
    }

    /// What has a label, with its number, such as to offer it for a reference.
    pub fn references(&self) -> References {
        self.numbered()
            .map_or_else(References::default, |all| all.references.clone())
    }

    /// The numbers of the document as it is now; `None` without rules.
    pub(super) fn numbered(&self) -> Option<Rc<BlockReferences>> {
        let rules = self.rules.as_ref()?;
        let mut counted = self.counted.borrow_mut();
        if let Some((document, all)) = &*counted
            && *document == self.document
        {
            return Some(Rc::clone(all));
        }
        let all = Rc::new(BlockReferences::new(&self.document, rules));
        *counted = Some((self.document.clone(), Rc::clone(&all)));
        Some(all)
    }

    /// Opens a document that the host has saved. The steps of undo and open requests go. Above a
    /// limit nothing changes: one of [`BlockLimits`], or the fixed one `paragraph_effort` for a
    /// text of tens of thousands of invisible or joining characters, which would stop the
    /// application.
    pub fn open(&mut self, document: BlockDocument) -> Result<(), ModelError> {
        check(&document, &self.limits)?;
        self.shared = None;
        self.run = None;
        self.saved = document.clone();
        self.document = document;
        self.history = BlockHistory::default();
        self.fields.clear();
        self.tables.clear();
        self.active = None;
        self.saving = Saving::No;
        self.simplified = false;
        self.menu = None;
        self.link = None;
        #[cfg(feature = "formulas")]
        {
            self.formula = None;
        }
        self.choice = None;
        self.asked = None;
        self.image = None;
        self.version += 1;
        if !self.marks.places.is_empty() {
            self.marks.places.seek_blocks(&self.document);
            self.marks.known = Some(self.document.clone());
        }
        self.refresh();
        self.sync();
        Ok(())
    }

    /// Reads Markdown and opens it as [`BlockEditorState::open`]. What blocks cannot say is
    /// simplified, and the editor tells the user so.
    pub fn open_markdown(&mut self, markdown: &str) -> Result<(), ModelError> {
        let markdown = &*line_breaks(markdown);
        check_source(markdown, &self.limits)?;
        let read = read_blocks(markdown);
        self.open(read.document)?;
        self.simplified = read.simplified;
        Ok(())
    }

    /// The document as it is now. A copy shares its blocks and costs little;
    /// [`BlockDocument::to_markdown`] writes it.
    pub fn document(&self) -> &BlockDocument {
        &self.document
    }

    /// Whether the document differs from the one that the host has saved.
    pub fn is_changed(&self) -> bool {
        self.changed
    }

    /// Whether the Markdown that was opened held something that blocks cannot say.
    pub fn is_simplified(&self) -> bool {
        self.simplified
    }

    /// The block with the caret, or the one that had it last.
    pub fn active(&self) -> Option<BlockId> {
        self.active.map(|field| field.block)
    }

    /// Changes the document as one step of undo. `false` if `change` gives no place for the caret,
    /// or if the document would exceed a limit; then nothing changes.
    pub fn change(
        &mut self,
        change: impl FnOnce(&mut BlockDocument) -> Option<BlockPlace>,
    ) -> bool {
        self.act(change).is_some()
    }

    /// Takes the last change back.
    pub fn undo(&mut self) {
        self.close_choice();
        self.step(true);
    }

    /// Does again what was taken back.
    pub fn redo(&mut self) {
        self.close_choice();
        self.step(false);
    }

    /// The host has saved the document of this request. What was changed since then is still not
    /// saved.
    pub fn saved(&mut self, request: RequestId) -> Applied {
        match std::mem::replace(&mut self.saving, Saving::No) {
            Saving::Waiting(open, document) if open == request => {
                self.saved = document;
                self.changed = self.saved != self.document;
                Applied::Accepted
            }
            other => {
                self.saving = other;
                Applied::Stale
            }
        }
    }

    /// The host could not save the document of this request; the reason is for the user.
    pub fn save_failed(&mut self, request: RequestId, reason: impl Into<String>) -> Applied {
        match self.saving {
            Saving::Waiting(open, _) if open == request => {
                self.saving = Saving::Failed(reason.into());
                Applied::Accepted
            }
            _ => Applied::Stale,
        }
    }

    /// Puts the picture that the host was asked for in its block. The editor asks the host for the
    /// picture by `address`. A description that is there already stays.
    pub fn insert_image(
        &mut self,
        request: RequestId,
        description: &str,
        address: &str,
    ) -> Applied {
        let Some((_, block)) = self.image.filter(|(open, _)| *open == request) else {
            return Applied::Stale;
        };
        self.image = None;
        self.act(|document| document.set_image(block, address, description));
        Applied::Accepted
    }

    /// The user chose no picture after all.
    pub fn no_image(&mut self, request: RequestId) -> Applied {
        if self.image.is_none_or(|(open, _)| open != request) {
            return Applied::Stale;
        }
        self.image = None;
        Applied::Accepted
    }

    /// The names that the host found for a request; at most 50 of them show.
    pub fn mentions(&mut self, request: RequestId, found: Loadable<Vec<MentionChoice>>) -> Applied {
        if self.asked != Some(request) {
            return Applied::Stale;
        }
        if found != Loadable::Loading {
            self.asked = None;
        }
        self.names = found;
        if let Some(choice) = &mut self.choice {
            choice.active = 0;
        }
        Applied::Accepted
    }

    /// The selected words as a place for a comment; `None` without words.
    pub fn selected_place(&self) -> Option<TextPlace> {
        let field = self.active?;
        let edit = self.fields.get(&field)?;
        let (from, to) = edit.range();
        let place = TextPlace::new(&edit.text, from..to)?;
        Some(place.within(field.block, field.cell))
    }

    /// Marks the words of a place, for the comment `id`. The place moves along with its block.
    /// Where the words are not there any more, it is looked for by its quote.
    pub fn add_place(&mut self, id: Id, mut place: TextPlace) {
        place.seek_blocks(&self.document);
        self.marks.places.put(id, place);
        self.marks.known = Some(self.document.clone());
        self.version += 1;
    }

    /// Takes the mark of a comment away.
    pub fn remove_place(&mut self, id: &Id) {
        self.marks.places.remove(id);
        if self.marks.places.is_empty() {
            self.marks.known = None;
        }
        self.version += 1;
    }

    /// The places as they are now, such as to store them.
    pub fn places(&self) -> Vec<(Id, TextPlace)> {
        self.marks.places.fresh_blocks(&self.document)
    }

    /// Lets the words of a place stand out and scrolls to them; the focus and the caret stay where
    /// they are. `false` if the words are gone.
    pub fn show_place(&mut self, id: &Id, tx: &mut Tx) -> bool {
        let place = self.marks.places.get(id).filter(|place| !place.is_lost());
        let Some(block) = place.and_then(|place| place.block) else {
            return false;
        };
        self.marks.active = Some(id.clone());
        let mark = place_key(&self.key, id);
        tx.scroll_center_highlight_in(self.scroll_key(), self.row_key(block), mark);
        true
    }

    /// The caret moved; gives the place that it came to.
    pub(super) fn reached(&mut self) -> Option<Id> {
        let place = self.place()?;
        let field = Some((place.block, place.cell));
        let at = self.marks.places.at(field, place.at).cloned();
        self.marks.reach(at)
    }

    /// Asks for names; gives the request and the one that it replaces.
    pub(super) fn ask(&mut self) -> (RequestId, Option<RequestId>) {
        let request = self.request();
        if self.asked.is_none() {
            self.names = Loadable::Loading;
        }
        (request, self.asked.replace(request))
    }

    /// Closes the list behind a sign; gives the request that nobody waits for any more.
    pub(super) fn close_choice(&mut self) -> Option<RequestId> {
        self.choice = None;
        self.asked.take()
    }

    /// Asks for the picture of a block; gives the request and the one that it replaces.
    pub(super) fn want_image(&mut self, block: BlockId) -> (RequestId, Option<RequestId>) {
        let request = self.request();
        let replaced = self.image.replace((request, block));
        (request, replaced.map(|(open, _)| open))
    }

    fn request(&mut self) -> RequestId {
        self.next += 1;
        RequestId(self.next)
    }

    /// Begins to save; gives the request and the one that it replaces.
    pub(super) fn save(&mut self) -> (RequestId, Option<RequestId>) {
        let request = self.request();
        let waiting = Saving::Waiting(request, self.document.clone());
        let replaced = match std::mem::replace(&mut self.saving, waiting) {
            Saving::Waiting(open, _) => Some(open),
            _ => None,
        };
        (request, replaced)
    }

    /// Whether there is something that the host does not have yet.
    pub(super) fn can_save(&self) -> bool {
        match &self.saving {
            Saving::Waiting(_, sent) => *sent != self.document,
            _ => self.changed,
        }
    }

    /// Whether there are steps to take back and to do again.
    pub(super) fn steps(&self) -> (bool, bool) {
        let own = (self.history.can_undo(), self.history.can_redo());
        self.shared.as_ref().map_or(own, Shared::steps)
    }

    /// The text of a field as the document has it.
    pub(super) fn text(&self, field: Field) -> Option<&RichText> {
        let block = self.document.get(field.block)?;
        match (&block.kind, field.cell) {
            (BlockKind::Table(table), Some((row, column))) => table.cell(row, column),
            (BlockKind::Table(_), None) | (_, Some(_)) => None,
            _ => Some(&block.text),
        }
    }

    /// Where the caret is.
    pub(super) fn place(&self) -> Option<BlockPlace> {
        let field = self.active?;
        let at = self.fields.get(&field).map_or(0, |edit| edit.focus);
        Some(field.at(at))
    }

    /// Takes a step back or forth; gives the place of the caret.
    pub(super) fn step(&mut self, back: bool) -> Option<BlockPlace> {
        let place = self.place();
        let step = if self.shared.is_some() {
            self.shared_step(back)
        } else if back {
            self.history.undo(&mut self.document, place)
        } else {
            self.history.redo(&mut self.document, place)
        }?;
        self.version += 1;
        self.refresh();
        self.sync();
        // The block with the caret may have come or gone with the step.
        let there = |p: &BlockPlace| self.text(Field::of(*p)).is_some();
        let place = step.filter(there).or_else(|| place.filter(there));
        if let Some(place) = place {
            self.put(place);
        }
        place
    }

    /// Whether the document may become this one. One that others made too large may always get smaller.
    fn allows(&self, next: &BlockDocument) -> bool {
        check(next, &self.limits).is_ok()
            || (next.bytes() < self.document.bytes()
                && check(&self.document, &self.limits).is_err())
    }

    /// Changes the blocks as one step of undo; gives the place of the caret. Above a limit nothing
    /// changes, and the editor tells the user.
    pub(super) fn act(
        &mut self,
        change: impl FnOnce(&mut BlockDocument) -> Option<BlockPlace>,
    ) -> Option<BlockPlace> {
        let mut next = self.document.clone();
        let place = change(&mut next)?;
        if !self.allows(&next) {
            self.refused = true;
            return None;
        }
        self.history.before(&self.document, self.place());
        self.document = next;
        self.version += 1;
        self.refresh();
        self.sync();
        self.put(place);
        Some(place)
    }

    /// Puts the caret somewhere, without the focus.
    pub(super) fn put(&mut self, place: BlockPlace) {
        let field = Field::of(place);
        if let Some(edit) = self.fields.get_mut(&field) {
            let at = edit.text.floor_char_boundary(place.at);
            edit.clear_extra_carets();
            edit.set_selection(at, at);
        }
        self.active = Some(field);
    }

    /// Puts the caret and the focus somewhere and scrolls there.
    pub(super) fn go(&mut self, place: BlockPlace, tx: &mut Tx) {
        self.put(place);
        // A text that still says that it has the focus would take it back.
        for edit in self.fields.values_mut() {
            edit.focused = false;
        }
        tx.focus(Field::of(place).key(&self.key), false);
        tx.scroll_into_view_in(self.scroll_key(), self.row_key(place.block));
    }

    pub(super) fn scroll_key(&self) -> String {
        format!("{}/scroll", self.key)
    }

    pub(super) fn row_key(&self, block: BlockId) -> String {
        format!("{}/block/{}", self.key, block.0)
    }

    /// Reads what the user typed, pasted or dropped in a field. What would exceed a limit is taken
    /// back.
    pub(super) fn typed(&mut self, field: Field) -> Typed {
        self.typed_as(field, false)
    }

    /// As [`BlockEditorState::typed`]; `plain` letters never become blocks.
    pub(super) fn typed_as(&mut self, field: Field, plain: bool) -> Typed {
        let (Some(edit), Some(before)) = (self.fields.get(&field), self.text(field).cloned())
        else {
            return Typed::Same;
        };
        let after = text_of(edit);
        if after == before {
            return Typed::Same;
        }
        let Some(change) = TextChange::between(before.text(), after.text()) else {
            // Only a style changed.
            self.history.before(&self.document, self.place());
            self.write(field, after);
            return Typed::Text;
        };
        if !plain && change.insert.len() > 1 && change.insert.contains('\n') {
            return self.pasted(field, &after, &change);
        }
        let mut next = self.document.clone();
        set_text(&mut next, field, after);
        if !self.allows(&next) {
            return self.take_back(field, &before, change.range.end);
        }
        let place = field.at(change.range.end);
        self.history
            .before_writing(&self.document, place, before.text(), &change);
        self.document = next;
        self.refresh();
        Typed::Text
    }

    /// Several lines at once become blocks, if the field can be parted.
    fn pasted(&mut self, field: Field, after: &RichText, change: &TextChange) -> Typed {
        let start = change.range.start;
        let new = after.slice(start..start + change.insert.len());
        if check_source(new.text(), &self.limits).is_err() {
            let before = self.text(field).cloned().unwrap_or_default();
            return self.take_back(field, &before, change.range.end);
        }
        // Words with styles come from another document; others may be Markdown.
        let new = if new.styles().is_empty() {
            read_blocks(new.text()).document
        } else {
            let mut at = 0;
            let lines = new.text().split('\n').map(|line| {
                let part = new.slice(at..at + line.len());
                at += line.len() + 1;
                part
            });
            let lines = lines.filter(|line| !line.is_empty());
            BlockDocument::new(lines.map(|line| (BlockKind::Paragraph, 0, line)))
        };
        // An empty first line parts the block at the caret.
        let parts = after.text()[start..].starts_with('\n') && !change.insert.is_empty();
        let first = parts.then(|| (BlockKind::Paragraph, 0, RichText::default()));
        let blocks = new.blocks().iter();
        let blocks = blocks.map(|b| (b.kind.clone(), b.depth, b.text.clone()));
        let new = BlockDocument::new(first.into_iter().chain(blocks));
        // What was refused before says nothing about this paste.
        self.refused = false;
        let place = self.act(|document| {
            document
                .paste(field.block, start, change.range.end, &new)
                .filter(|_| field.cell.is_none())
        });
        if let Some(place) = place {
            return Typed::Blocks(place);
        }
        // A cell takes one line, and code takes lines as they are.
        let mut next = self.document.clone();
        set_text(&mut next, field, after.clone());
        let before = self.text(field).cloned().unwrap_or_default();
        if self.refused || !self.allows(&next) {
            return self.take_back(field, &before, change.range.end);
        }
        self.history.before(&self.document, self.place());
        self.document = next;
        self.refresh();
        self.sync();
        self.put(field.at(start + change.insert.len()));
        Typed::Text
    }

    /// Makes a block of a sign that was typed at the start of a paragraph, such as `# `. The sign
    /// comes back with one step of undo.
    pub(super) fn shortcut(&mut self, field: Field) -> Option<BlockPlace> {
        let edit = self.fields.get(&field)?;
        let (from, to) = edit.range();
        let block = self.document.get(field.block)?;
        if from != to || field.cell.is_some() {
            return None;
        }
        let kind = sign_of(edit.text.get(..to)?, &block.kind)?;
        self.act(|document| {
            let text = &document.get(field.block)?.text;
            let rest = text.slice(to..text.text().len());
            document.set_text(field.block, rest);
            let place = document.set_kind(field.block, kind)?;
            // The caret stays before the words that were there.
            let same = place.block == field.block;
            Some(if same { field.at(0) } else { place })
        })
    }

    /// Opens the list for a `/` or `@` that was just typed.
    pub(super) fn look_for_sign(&mut self, field: Field, spot: Option<[f32; 4]>, mentions: bool) {
        if self.choice.is_some() || self.is_code(field) {
            return;
        }
        let Some(edit) = self.fields.get(&field) else {
            return;
        };
        let (from, to) = edit.range();
        let before = edit.text.get(..to).unwrap_or_default();
        let mentions = match before.chars().next_back() {
            Some('@') if mentions => true,
            Some('/') if field.cell.is_none() => false,
            _ => return,
        };
        let start = to - 1;
        let within = |c: char| !c.is_whitespace() && !matches!(c, '(' | '[');
        if from != to || before[..start].chars().next_back().is_some_and(within) {
            return;
        }
        self.choice = Some(Choice {
            mentions,
            field,
            start,
            active: 0,
            spot,
        });
    }

    fn take_back(&mut self, field: Field, before: &RichText, caret: usize) -> Typed {
        self.refused = true;
        let mut edit = field_of(before, self.is_code(field));
        // The text itself knows that it has the focus.
        edit.focused = self.fields.get(&field).is_some_and(|old| old.focused);
        self.fields.insert(field, edit);
        self.put(field.at(caret));
        Typed::Same
    }

    /// Writes a text into the document that its field already has.
    fn write(&mut self, field: Field, text: RichText) {
        set_text(&mut self.document, field, text);
        self.refresh();
    }

    pub(super) fn is_code(&self, field: Field) -> bool {
        let block = self.document.get(field.block);
        block.is_some_and(|b| b.kind.is_plain())
    }

    /// Follows a change of the document.
    pub(super) fn refresh(&mut self) {
        self.refused = false;
        self.written();
        self.changed = self.saved != self.document;
        if let Some(known) = &mut self.marks.known
            && *known != self.document
        {
            self.marks.places.follow_blocks(known, &self.document);
            known.clone_from(&self.document);
        }
        if matches!(self.saving, Saving::Failed(_)) && !self.changed {
            self.saving = Saving::No;
        }
        let mut counts = TextCounts::default();
        let mut add = |text: &RichText| {
            let more = count_text(text.text());
            counts.words += more.words;
            counts.characters += more.characters;
        };
        for block in self.document.blocks() {
            add(&block.text);
            if let BlockKind::Table(table) = &block.kind {
                for row in 0..table.rows() {
                    (0..table.columns())
                        .filter_map(|c| table.cell(row, c))
                        .for_each(&mut add);
                }
            }
        }
        self.counts = counts;
    }

    /// Gives every text of the document a field with the same text, and takes the others away.
    pub(super) fn sync(&mut self) {
        let mut old = std::mem::take(&mut self.fields);
        let focused = old.iter().find(|(_, edit)| edit.focused);
        let focused = focused.map(|(field, _)| *field);
        let mut keep = |field: Field, text: &RichText, code: bool| {
            let same = old.remove(&field).filter(|edit| {
                edit.is_rich() != code && edit.text == text.text() && text_of(edit) == *text
            });
            let edit = same.unwrap_or_else(|| {
                let mut edit = field_of(text, code);
                edit.focused = focused == Some(field);
                edit
            });
            self.fields.insert(field, edit);
        };
        for block in self.document.blocks() {
            let field = |cell| Field {
                block: block.id,
                cell,
            };
            match &block.kind {
                BlockKind::Divider => {}
                BlockKind::Table(table) => {
                    for row in 0..table.rows() {
                        for column in 0..table.columns() {
                            if let Some(text) = table.cell(row, column) {
                                keep(field(Some((row, column))), text, false);
                            }
                        }
                    }
                }
                kind => {
                    keep(field(None), &block.text, kind.is_plain());
                }
            }
        }
    }
}

pub(super) fn set_text(document: &mut BlockDocument, field: Field, text: RichText) {
    match field.cell {
        Some((row, column)) => {
            document.edit_table(field.block, |table| table.set_cell(row, column, &text));
        }
        None => {
            document.set_text(field.block, text);
        }
    }
}
