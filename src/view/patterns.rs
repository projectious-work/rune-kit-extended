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

mod access;
mod action_approval;
mod attachments;
mod banner;
mod breadcrumbs;
#[cfg(any(
    feature = "charts-core",
    feature = "data-grid",
    feature = "editors",
    feature = "planning",
    feature = "viewers"
))]
pub(in crate::view) mod columns;
mod command_palette;
#[cfg(feature = "conditions")]
pub(in crate::view) mod conditions;
mod conflict;
mod connection;
#[cfg(feature = "form-designer")]
mod designer;
mod field_frame;
mod file_drop;
mod folded_toolbar;
mod form;
mod history;
mod inputs;
mod inspector;
#[cfg(any(feature = "conditions", feature = "data-grid"))]
pub(in crate::view) mod joined;
mod kanban;
mod motion;
mod number_input;
mod pagination;
pub(in crate::view) mod people;
mod permission;
mod save;
mod session;
pub(super) mod signs;
mod source;
mod state_panel;
mod stepper;
mod tag_input;
mod transfer_list;
mod tree_picker;

pub use access::{Access, AccessList, AccessState, AccessSummary};
#[cfg(feature = "stories")]
pub(super) use action_approval::story_approval;
pub use action_approval::{ActionApproval, ActionDecision, ApprovalState};
#[cfg(feature = "stories")]
pub(super) use attachments::story_attachments;
pub use attachments::{AttachmentEvent, AttachmentStrip};
pub use breadcrumbs::{BreadcrumbEvent, Breadcrumbs, Crumb};
pub use command_palette::{
    Command, CommandPalette, CommandPaletteEvent, CommandPaletteState, rank,
};
#[cfg(feature = "stories")]
pub(in crate::view) use command_palette::{command_row, panel as command_panel};
#[cfg(feature = "conditions")]
pub use conditions::{ConditionEditor, ConditionEditorState, ConditionEvent, condition_words};
pub use conflict::{Conflict, ConflictChoice, ConflictEvent, ConflictList, ConflictVersion};
pub use connection::{ConnectionState, ConnectionStatus};
#[cfg(all(feature = "form-designer", feature = "stories"))]
pub(super) use designer::story_designer;
#[cfg(feature = "form-designer")]
pub use designer::{FormDesigner, FormDesignerEvent, FormDesignerState};
#[cfg(feature = "stories")]
pub(super) use file_drop::story_files;
pub use file_drop::{FileDrop, FileDropEvent, FileDropState};
#[cfg(feature = "charts-core")]
pub(in crate::view) use folded_toolbar::MORE;
#[cfg(feature = "stories")]
pub(super) use folded_toolbar::story_toolbar;
#[cfg_attr(
    not(all(feature = "diagrams", feature = "planning", feature = "viewers")),
    allow(unused_imports)
)]
pub(super) use folded_toolbar::{Act, Fold, FoldedLine};
pub use folded_toolbar::{FoldedToolbar, FoldedToolbarState, ToolChoice, ToolItem};
pub use form::{Form, FormEdits};
#[cfg(feature = "stories")]
pub(super) use form::{story_fields, story_form, story_groups};
#[cfg(feature = "stories")]
pub(super) use history::story_history;
pub use history::{
    VersionComparison, VersionHistory, VersionHistoryEvent, VersionHistoryState, VersionLimits,
};
#[cfg(feature = "stories")]
pub(super) use inputs::story_records;
#[cfg(feature = "special-inputs")]
pub use inputs::{
    Barcode, CodeDraft, CodeEvent, CodeInput, MaskDraft, MaskEvent, MaskedInput, Rating,
    RatingValue, SignatureDraft, SignaturePad, SignatureValue,
};
pub use inputs::{RecordDraft, RecordEvent, RecordPicker};
#[cfg(all(feature = "special-inputs", feature = "stories"))]
pub(super) use inputs::{story_barcodes, story_codes, story_rating, story_signature};
#[cfg(feature = "stories")]
pub(super) use inspector::story_inspector;
pub use inspector::{PropertyInspector, PropertyInspectorEvent, PropertyInspectorState};
#[cfg(feature = "stories")]
pub(super) use kanban::story_board;
pub use kanban::{
    Board, BoardCard, BoardColumn, BoardEvent, BoardLane, BoardProposal, BoardState, CardMove,
    KanbanBoard, Place,
};
pub use motion::Motion;
#[cfg(feature = "stories")]
pub(super) use number_input::story_number;
pub use number_input::{NumberDraft, NumberEvent, NumberInput, NumberReading, number_format};
pub use pagination::Pagination;
pub use people::{PeopleBar, PeopleEvent, attended};
pub use permission::PermissionNotice;
pub use save::{SaveState, SaveStatus};
pub use session::SessionExpired;
#[cfg(feature = "latex")]
pub(super) use source::code as source_code;
#[cfg(feature = "data-grid")]
pub(super) use source::tools as source_tools;
pub use source::{SourceDraft, SourceEditor};
pub use state_panel::{StatePanel, loadable};
pub use stepper::{Step, StepState, Stepper};
#[cfg(feature = "stories")]
pub(super) use tag_input::story_tags;
pub use tag_input::{TagDraft, TagEvent, TagInput};
#[cfg(feature = "stories")]
pub(super) use transfer_list::story_transfer;
pub use transfer_list::{TransferEdits, TransferList};
#[cfg(feature = "stories")]
pub(super) use tree_picker::story_tree;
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
