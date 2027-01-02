//! Module `view.patterns`: navigation, the presets for loading, empty and failed data
//! (`navigation-and-states`), forms (`forms-and-validation`), the command palette
//! (`command-palette`), the property inspector (`property-inspector`), the version history
//! (`version-history`), the overview of accesses (`access-overview`), the Kanban board
//! (`kanban-board`), the inputs for numbers, tags, two lists, trees and files (`advanced-inputs`),
//! the approval of agent actions (`action-approval`), a source text with help to write it
//! (`edit-beside`) and the movements (`purposeful-motion`).
//!
//! The components hold no state: the host passes the page, the path, the steps or the form and
//! applies or ignores what the handler reports.

use std::rc::Rc;

use rune::{Tx, TxHandler};

#[cfg(feature = "access-list")]
mod access;
#[cfg(feature = "action-approval")]
mod action_approval;
mod banner;
#[cfg(feature = "breadcrumbs")]
mod breadcrumbs;
#[cfg(any(
    feature = "charts-base",
    feature = "data-grid-base",
    feature = "editors-base",
    feature = "planning-base",
    feature = "viewers-base"
))]
pub(in crate::view) mod columns;
#[cfg(feature = "command-palette")]
mod command_palette;
#[cfg(feature = "conflict-list")]
mod conflict;
#[cfg(feature = "connection-status")]
mod connection;
mod field_frame;
#[cfg(feature = "file-drop")]
mod file_drop;
mod folded_toolbar;
#[cfg(feature = "forms")]
mod form;
#[cfg(feature = "version-history")]
mod history;
mod inputs;
#[cfg(feature = "property-inspector")]
mod inspector;
#[cfg(feature = "kanban-board")]
mod kanban;
mod motion;
#[cfg(feature = "number-input")]
mod number_input;
#[cfg(feature = "pagination")]
mod pagination;
pub(in crate::view) mod people;
#[cfg(feature = "permission-notice")]
mod permission;
#[cfg(feature = "save-status")]
mod save;
#[cfg(feature = "session-expired")]
mod session;
pub(super) mod signs;
#[cfg(feature = "source-editor")]
mod source;
mod state_panel;
#[cfg(feature = "stepper")]
mod stepper;
#[cfg(feature = "tag-input")]
mod tag_input;
#[cfg(feature = "transfer-list")]
mod transfer_list;
#[cfg(feature = "tree-picker")]
mod tree_picker;

#[cfg(feature = "access-list")]
pub use access::{Access, AccessList, AccessState, AccessSummary};
#[cfg(all(feature = "action-approval", feature = "stories"))]
pub(super) use action_approval::story_approval;
#[cfg(feature = "action-approval")]
pub use action_approval::{ActionApproval, ActionDecision, ApprovalState};
#[cfg(feature = "breadcrumbs")]
pub use breadcrumbs::{BreadcrumbEvent, Breadcrumbs, Crumb};
#[cfg(feature = "command-palette")]
pub use command_palette::{
    Command, CommandPalette, CommandPaletteEvent, CommandPaletteState, rank,
};
#[cfg(all(feature = "command-palette", feature = "stories"))]
pub(in crate::view) use command_palette::{command_row, panel as command_panel};
#[cfg(feature = "conflict-list")]
pub use conflict::{Conflict, ConflictChoice, ConflictEvent, ConflictList, ConflictVersion};
#[cfg(feature = "connection-status")]
pub use connection::{ConnectionState, ConnectionStatus};
#[cfg(all(feature = "file-drop", feature = "stories"))]
pub(super) use file_drop::story_files;
#[cfg(feature = "file-drop")]
pub use file_drop::{FileDrop, FileDropEvent, FileDropState};
#[cfg(feature = "charts-base")]
pub(in crate::view) use folded_toolbar::MORE;
#[cfg(feature = "stories")]
pub(super) use folded_toolbar::story_toolbar;
#[cfg_attr(
    not(all(
        feature = "diagrams-base",
        feature = "planning-base",
        feature = "viewers-base"
    )),
    allow(unused_imports)
)]
pub(super) use folded_toolbar::{Act, Fold, FoldedLine};
pub use folded_toolbar::{FoldedToolbar, FoldedToolbarState, ToolChoice, ToolItem};
#[cfg(feature = "forms")]
pub use form::{Form, FormEdits};
#[cfg(all(feature = "forms", feature = "stories"))]
pub(super) use form::{story_fields, story_form, story_groups};
#[cfg(all(feature = "version-history", feature = "stories"))]
pub(super) use history::story_history;
#[cfg(feature = "version-history")]
pub use history::{
    VersionComparison, VersionHistory, VersionHistoryEvent, VersionHistoryState, VersionLimits,
};
#[cfg(feature = "barcodes")]
pub use inputs::Barcode;
#[cfg(all(feature = "record-picker", feature = "stories"))]
pub(super) use inputs::story_records;
#[cfg(feature = "masked-input")]
pub use inputs::{CodeDraft, CodeEvent, CodeInput, MaskDraft, MaskEvent, MaskedInput};
#[cfg(feature = "rating")]
pub use inputs::{Rating, RatingValue};
#[cfg(feature = "record-picker")]
pub use inputs::{RecordDraft, RecordEvent, RecordPicker};
#[cfg(feature = "signature-pad")]
pub use inputs::{SignatureDraft, SignaturePad, SignatureValue};
#[cfg(all(feature = "special-inputs", feature = "stories"))]
pub(super) use inputs::{story_barcodes, story_codes, story_rating, story_signature};
#[cfg(all(feature = "property-inspector", feature = "stories"))]
pub(super) use inspector::story_inspector;
#[cfg(feature = "property-inspector")]
pub use inspector::{PropertyInspector, PropertyInspectorEvent, PropertyInspectorState};
#[cfg(all(feature = "kanban-board", feature = "stories"))]
pub(super) use kanban::story_board;
#[cfg(feature = "kanban-board")]
pub use kanban::{
    Board, BoardCard, BoardColumn, BoardEvent, BoardLane, BoardProposal, BoardState, CardMove,
    KanbanBoard, Place,
};
pub use motion::Motion;
#[cfg(all(feature = "number-input", feature = "stories"))]
pub(super) use number_input::story_number;
#[cfg(feature = "number-input")]
pub use number_input::{NumberDraft, NumberEvent, NumberInput, NumberReading, number_format};
#[cfg(feature = "pagination")]
pub use pagination::Pagination;
pub use people::{PeopleBar, PeopleEvent, attended};
#[cfg(feature = "permission-notice")]
pub use permission::PermissionNotice;
#[cfg(feature = "save-status")]
pub use save::{SaveState, SaveStatus};
#[cfg(feature = "session-expired")]
pub use session::SessionExpired;
#[cfg(all(feature = "source-editor", feature = "data-grid-base"))]
pub(super) use source::tools as source_tools;
#[cfg(feature = "source-editor")]
pub use source::{SourceDraft, SourceEditor};
pub use state_panel::{StatePanel, loadable};
#[cfg(feature = "stepper")]
pub use stepper::{Step, StepState, Stepper};
#[cfg(all(feature = "tag-input", feature = "stories"))]
pub(super) use tag_input::story_tags;
#[cfg(feature = "tag-input")]
pub use tag_input::{TagDraft, TagEvent, TagInput};
#[cfg(all(feature = "transfer-list", feature = "stories"))]
pub(super) use transfer_list::story_transfer;
#[cfg(feature = "transfer-list")]
pub use transfer_list::{TransferEdits, TransferList};
#[cfg(all(feature = "tree-picker", feature = "stories"))]
pub(super) use tree_picker::story_tree;
#[cfg(feature = "tree-picker")]
pub use tree_picker::{TreeEdits, TreePicker};

/// Turns an event into the press handler that reports it; `None` gives a handler that does nothing,
/// which keeps the control focusable.
pub(in crate::view) struct Emit<T>(Rc<dyn Fn(Option<T>) -> TxHandler>);

impl<T: Clone + 'static> Emit<T> {
    pub(in crate::view) fn new<S: 'static>(f: impl Fn(&mut S, T, &mut Tx) + 'static) -> Emit<T> {
        let f = Rc::new(f);
        Emit(Rc::new(move |event: Option<T>| {
            let f = Rc::clone(&f);
            TxHandler::new(move |state: &mut S, tx: &mut Tx| {
                if let Some(event) = event.clone() {
                    f(state, event, tx);
                }
            })
        }))
    }

    /// Handlers that do nothing in any host, for the stories.
    #[cfg(feature = "stories")]
    fn idle() -> Emit<T> {
        Emit(Rc::new(|_| TxHandler::any(|_| {})))
    }

    pub(in crate::view) fn handler(&self, event: Option<T>) -> TxHandler {
        (self.0)(event)
    }
}
