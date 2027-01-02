//! What a Markdown editor remembers.

use std::fmt;
use std::sync::Arc;

use rune::{TextEdit, Tx};
use rune_kit::markdown::parse_with;

use super::foot::Saving;
use super::places::{Marks, key as place_key};
use crate::model::base::effort::slow_code;
use crate::model::base::{Applied, Id, ModelError, Presence, RequestId, Shared};
use crate::model::editor::{
    ActiveFormats, JointText, TextChange, TextCounts, TextPlace, active_formats, count_text,
    insert_image,
};
use crate::view::document::{DocumentLimits, DocumentState, dialect, line_breaks};
use crate::view::patterns::people::with_presence;

/// What of the editor shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum EditorLayout {
    /// Only the source.
    Write,
    /// The source beside the preview. In a narrow place it is as [`EditorLayout::Write`].
    #[default]
    Split,
    /// Only the preview.
    Read,
}

/// The largest document that an editor takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EditorLimits {
    /// Bytes of the source.
    pub document_bytes: usize,
}

impl Default for EditorLimits {
    fn default() -> EditorLimits {
        EditorLimits {
            document_bytes: 1_048_576,
        }
    }
}

/// Up to this many bytes the preview is read again for each key, which takes a few milliseconds.
/// Above it, it follows when the caret leaves the line.
const LIVE: usize = 100_000;

/// Bytes that one key may add above the limit.
const SMALL: usize = 64;

/// The state of a [`MarkdownEditor`](super::MarkdownEditor). The host keeps it. Its debug output
/// does not contain the text.
pub struct MarkdownEditorState {
    pub(super) key: String,
    pub(super) edit: TextEdit,
    pub(super) preview: DocumentState,
    /// Whether the preview shows the text as it is.
    pub(super) shown: bool,
    /// Whether the preview is behind the text.
    behind: bool,
    pub(super) layout: EditorLayout,
    limits: EditorLimits,
    saved: Arc<str>,
    pub(super) changed: bool,
    pub(super) saving: Saving<Arc<str>>,
    pub(super) active: ActiveFormats,
    pub(super) counts: TextCounts,
    /// The picture that the host was asked for.
    pub(super) image: Option<RequestId>,
    next: u64,
    pub(super) menu: bool,
    /// The address that is being typed for a link, and whether it was refused.
    pub(super) link: Option<(TextEdit, bool)>,
    /// The formula that is being written.
    #[cfg(feature = "formulas")]
    pub(super) formula: Option<super::formula::Writing>,
    /// Whether the last change was refused.
    pub(super) refused: bool,
    /// Bytes of the text at the last change.
    size: usize,
    /// Bytes of the longest text that was taken. Undo may lead back to it.
    longest: usize,
    /// The start of the line that the preview shows.
    line: Option<usize>,
    pub(super) marks: Marks<String>,
    pub(super) presence: Presence,
    /// The text that others write in too.
    pub(super) shared: Option<Shared<JointText>>,
    /// The end of what was written last, for the steps of undo in a shared text.
    pub(super) run: Option<usize>,
}

with_presence!(MarkdownEditorState);

impl fmt::Debug for MarkdownEditorState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MarkdownEditorState")
            .field("key", &self.key)
            .field("changed", &self.changed)
            .finish_non_exhaustive()
    }
}

/// Why a text cannot be edited.
fn refuse(text: &str, limits: EditorLimits) -> Result<(), ModelError> {
    let limit = if text.len() > limits.document_bytes {
        "document_bytes"
    } else if slow_code(text) {
        "paragraph_effort"
    } else {
        return Ok(());
    };
    Err(ModelError::LimitExceeded { limit })
}

impl MarkdownEditorState {
    /// An empty document with the element key `key`.
    pub fn new(key: impl Into<String>) -> MarkdownEditorState {
        let key = key.into();
        MarkdownEditorState {
            preview: DocumentState::new(format!("{key}/preview")),
            key,
            edit: TextEdit::new(""),
            shown: true,
            behind: false,
            layout: EditorLayout::default(),
            limits: EditorLimits::default(),
            saved: Arc::from(""),
            changed: false,
            saving: Saving::No,
            active: ActiveFormats::default(),
            counts: TextCounts::default(),
            image: None,
            next: 0,
            menu: false,
            link: None,
            #[cfg(feature = "formulas")]
            formula: None,
            refused: false,
            size: 0,
            longest: 0,
            line: None,
            marks: Marks::default(),
            presence: Presence::default(),
            shared: None,
            run: None,
        }
    }

    /// Other limits for texts that come from now on.
    pub fn set_limits(&mut self, limits: EditorLimits) {
        self.limits = limits;
    }

    /// Opens a text that the host has saved. The steps of undo and open requests go. Above a limit
    /// nothing changes: `document_bytes`, or the fixed one `paragraph_effort` for a line of tens of
    /// thousands of invisible or joining characters, which would stop the application.
    pub fn open(&mut self, text: impl Into<String>) -> Result<(), ModelError> {
        // One kind of line break, so that no action has to know two.
        let text = text.into().replace("\r\n", "\n").replace('\r', "\n");
        refuse(&text, self.limits)?;
        self.shared = None;
        self.run = None;
        self.saved = Arc::from(text.as_str());
        self.edit.replace_text(text);
        self.edit.clear_history();
        self.saving = Saving::No;
        self.image = None;
        self.link = None;
        #[cfg(feature = "formulas")]
        {
            self.formula = None;
        }
        self.menu = false;
        self.refused = false;
        self.line = None;
        self.longest = 0;
        if !self.marks.places.is_empty() {
            self.marks.places.seek(&self.edit.text);
            self.marks.known = Some(self.edit.text.to_string());
        }
        self.refresh();
        self.catch_up();
        Ok(())
    }

    /// The text as it is now.
    pub fn text(&self) -> &str {
        &self.edit.text
    }

    /// The selected bytes of the text.
    pub fn selection(&self) -> std::ops::Range<usize> {
        let (from, to) = self.edit.range();
        from..to
    }

    /// Selects these bytes of the text; an empty range is the caret. `false` if a character would
    /// be cut or the range is outside.
    pub fn select(&mut self, range: std::ops::Range<usize>) -> bool {
        if self.edit.text.get(range.clone()).is_none() {
            return false;
        }
        self.edit.clear_extra_carets();
        self.edit.set_selection(range.start, range.end);
        self.active = active_formats(&self.edit.text, range);
        true
    }

    /// Whether the text differs from the one that the host has saved.
    pub fn is_changed(&self) -> bool {
        self.changed
    }

    /// What of the editor shows.
    pub fn layout(&self) -> EditorLayout {
        self.layout
    }

    /// Whether the preview shows an earlier text, as it may in a long one until the caret leaves
    /// the line.
    pub fn behind(&self) -> bool {
        self.behind
    }

    /// Shows the source, the preview or both.
    pub fn set_layout(&mut self, layout: EditorLayout) {
        self.layout = layout;
        self.catch_up();
    }

    /// Applies one change, such as one of [`crate::model::editor`], as one step of undo. `false`
    /// if the text would exceed a limit; then nothing changes.
    pub fn apply(&mut self, change: &TextChange) -> bool {
        let after = change.apply(&self.edit.text);
        if refuse(&after, self.limits).is_err() {
            self.refused = true;
            return false;
        }
        self.run = None;
        self.edit.clear_extra_carets();
        self.edit.undo_group(|edit| {
            edit.set_selection(change.range.start, change.range.end);
            edit.insert(&change.insert);
            edit.set_selection(change.select.start, change.select.end);
        });
        self.refresh();
        self.catch_up();
        true
    }

    /// Takes the last change back.
    pub fn undo(&mut self) {
        if !self.shared_step(true) {
            self.edit.undo();
        }
        self.typed();
    }

    /// Does again what was taken back.
    pub fn redo(&mut self) {
        if !self.shared_step(false) {
            self.edit.redo();
        }
        self.typed();
    }

    /// The host has saved the text of this request. What was typed since then is still not saved.
    pub fn saved(&mut self, request: RequestId) -> Applied {
        match std::mem::replace(&mut self.saving, Saving::No) {
            Saving::Waiting(open, text) if open == request => {
                self.saved = text;
                self.changed = *self.saved != *self.edit.text;
                Applied::Accepted
            }
            other => {
                self.saving = other;
                Applied::Stale
            }
        }
    }

    /// The host could not save the text of this request; the reason is for the user.
    pub fn save_failed(&mut self, request: RequestId, reason: impl Into<String>) -> Applied {
        match self.saving {
            Saving::Waiting(open, _) if open == request => {
                self.saving = Saving::Failed(reason.into());
                Applied::Accepted
            }
            _ => Applied::Stale,
        }
    }

    /// Puts the picture that the host was asked for at the caret. `address` is written into the
    /// text as it is; the preview asks the host for it.
    pub fn insert_image(
        &mut self,
        request: RequestId,
        description: &str,
        address: &str,
    ) -> Applied {
        if self.image != Some(request) {
            return Applied::Stale;
        }
        self.image = None;
        if let Some(change) = insert_image(self.text(), self.selection(), description, address) {
            self.apply(&change);
        }
        Applied::Accepted
    }

    /// The user chose no picture after all.
    pub fn no_image(&mut self, request: RequestId) -> Applied {
        if self.image != Some(request) {
            return Applied::Stale;
        }
        self.image = None;
        Applied::Accepted
    }

    /// The selected words as a place for a comment; `None` without words.
    pub fn selected_place(&self) -> Option<TextPlace> {
        TextPlace::new(self.text(), self.selection())
    }

    /// Marks the words of a place, for the comment `id`. The place moves along with the text. Where
    /// the words are not there any more, it is looked for by its quote.
    pub fn add_place(&mut self, id: Id, mut place: TextPlace) {
        place.seek(&self.edit.text);
        self.marks.places.put(id, place);
        self.marks.known = Some(self.edit.text.to_string());
    }

    /// Takes the mark of a comment away.
    pub fn remove_place(&mut self, id: &Id) {
        self.marks.places.remove(id);
        if self.marks.places.is_empty() {
            self.marks.known = None;
        }
    }

    /// The places as they are now, such as to store them.
    pub fn places(&self) -> Vec<(Id, TextPlace)> {
        self.marks.places.fresh(&self.edit.text)
    }

    /// Lets the words of a place stand out and scrolls to them; the focus and the caret stay where
    /// they are. `false` if the words are gone.
    pub fn show_place(&mut self, id: &Id, tx: &mut Tx) -> bool {
        if self.marks.places.get(id).is_none_or(TextPlace::is_lost) {
            return false;
        }
        if self.layout == EditorLayout::Read {
            self.set_layout(EditorLayout::Split);
        }
        self.marks.active = Some(id.clone());
        let source = format!("{}/source", self.key);
        let scroll = format!("{}/source-scroll", self.key);
        tx.scroll_center_highlight_in(scroll, source, place_key(&self.key, id));
        true
    }

    /// The caret moved; gives the place that it came to.
    pub(super) fn reached(&mut self) -> Option<Id> {
        let at = self.marks.places.at(None, self.edit.focus).cloned();
        self.marks.reach(at)
    }

    pub(super) fn request(&mut self) -> RequestId {
        self.next += 1;
        RequestId(self.next)
    }

    /// Begins to save; gives the text and the request that it replaces.
    pub(super) fn save(&mut self) -> (RequestId, Arc<str>, Option<RequestId>) {
        self.catch_up();
        let request = self.request();
        let text: Arc<str> = Arc::from(self.edit.text.as_str());
        let before = std::mem::replace(
            &mut self.saving,
            Saving::Waiting(request, Arc::clone(&text)),
        );
        let replaced = match before {
            Saving::Waiting(open, _) => Some(open),
            _ => None,
        };
        (request, text, replaced)
    }

    /// Reads what the user typed, pasted or dropped. What would exceed a limit is taken back.
    pub(super) fn typed(&mut self) -> bool {
        let text = &self.edit.text;
        // A few letters above the length do no harm, and taking them back would take more with them.
        let grown = text.len().saturating_sub(self.size) > SMALL;
        if (grown && text.len() > self.limits.document_bytes.max(self.longest)) || slow_code(text) {
            self.edit.undo();
            self.take_shared();
            self.refresh();
            self.refused = true;
            return false;
        }
        self.refresh();
        true
    }

    /// Reads the text again after a change.
    pub(super) fn refresh(&mut self) {
        self.refused = false;
        self.written();
        let text = &self.edit.text;
        self.changed = *self.saved != **text;
        if matches!(self.saving, Saving::Failed(_)) && !self.changed {
            self.saving = Saving::No;
        }
        self.size = text.len();
        self.longest = self.longest.max(self.size);
        self.counts = count_text(text);
        if let Some(known) = &mut self.marks.known
            && **known != **text
        {
            self.marks.places.follow(known, text);
            *known = text.to_string();
        }
        self.active = active_formats(text, self.selection());
        self.behind = true;
        if self.size <= LIVE {
            self.catch_up();
        }
    }

    /// Reads the preview again if it is behind the text.
    pub(super) fn catch_up(&mut self) {
        if std::mem::take(&mut self.behind) {
            let limits = DocumentLimits::default();
            let text = self.edit.text.as_str();
            self.shown = self.preview.set_source(text, &limits).is_ok();
        }
    }

    /// The selection moved: the toolbar shows its formats, and the preview the same place.
    pub(super) fn moved(&mut self, tx: &mut Tx) {
        self.active = active_formats(&self.edit.text, self.selection());
        let start = self.line_start();
        if self.line != Some(start) {
            self.show_line(tx);
        }
    }

    /// Where the line of the caret begins.
    fn line_start(&self) -> usize {
        let text = &self.edit.text;
        let caret = self.edit.focus.min(text.len());
        text[..caret].rfind('\n').map_or(0, |i| i + 1)
    }

    /// Scrolls the preview beside the source to the line of the caret.
    pub(super) fn show_line(&mut self, tx: &mut Tx) {
        self.catch_up();
        let start = self.line_start();
        self.line = Some(start);
        if !self.shown || self.layout != EditorLayout::Split {
            return;
        }
        let text = &self.edit.text;
        let end = text[start..].find('\n').map_or(text.len(), |i| start + i);
        // The last block of the text up to here is the one of this line.
        let blocks = parse_with(&line_breaks(&text[..end]), dialect().autolink(false)).len();
        if let Some(block) = blocks.checked_sub(1) {
            tx.scroll_into_view_in(self.preview_key(), format!("b{block}"));
        }
    }

    /// The key of the preview.
    fn preview_key(&self) -> String {
        format!("{}/preview", self.key)
    }
}
