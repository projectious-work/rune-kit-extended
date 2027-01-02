//! Module `view.messages`: the texts that the library supplies (`navigation-and-states`).
//!
//! `Locale` holds the conventions of the host's locale; more of them come with the features that
//! use them.

#[cfg(feature = "drawings")]
mod drawing;
#[cfg(feature = "node-editor")]
mod graph;

use rune_kit::{Kit, KitExt};

#[cfg(feature = "algorithms")]
mod algorithm;
#[cfg(feature = "algorithms")]
pub use algorithm::AlgorithmMessages;
#[cfg(feature = "assistant")]
mod assistant;
#[cfg(feature = "bibliography")]
mod bibliography;
#[cfg(feature = "biology")]
mod biology;
#[cfg(feature = "mailbox")]
mod mailbox;
#[cfg(feature = "talks")]
mod talks;
#[cfg(feature = "bibliography")]
pub use bibliography::BibliographyMessages;
#[cfg(feature = "chords")]
mod chords;
#[cfg(feature = "form-designer")]
mod form_designer;
#[cfg(feature = "operations")]
mod operations;
#[cfg(any(feature = "document-view", feature = "print"))]
mod references;
#[cfg(any(
    feature = "assistant",
    feature = "biology",
    feature = "canvas",
    feature = "charts-core",
    feature = "chords",
    feature = "document-view",
    feature = "form-designer",
    feature = "mailbox",
    feature = "operations",
    feature = "print",
    feature = "talks"
))]
mod set;
#[cfg(feature = "form-designer")]
pub use form_designer::FormDesignerMessages;

#[cfg(any(feature = "document-view", feature = "print"))]
pub use references::ReferenceMessages;

#[cfg(feature = "assistant")]
pub use assistant::AssistantMessages;
#[cfg(feature = "biology")]
pub use biology::BiologyMessages;
#[cfg(feature = "chords")]
pub use chords::ChordMessages;
#[cfg(feature = "mailbox")]
pub use mailbox::MailMessages;
#[cfg(feature = "operations")]
pub use operations::OperationsMessages;
#[cfg(feature = "talks")]
pub use talks::TalkMessages;
#[cfg(feature = "chess")]
mod chess;
#[cfg(feature = "chess")]
pub use chess::ChessMessages;
#[cfg(feature = "chemistry")]
mod chemistry;
#[cfg(feature = "chemistry")]
pub use chemistry::ChemistryMessages;
#[cfg(feature = "canvas")]
mod canvas_remarks;
#[cfg(feature = "canvas")]
pub use canvas_remarks::CanvasRemarkMessages;
#[cfg(feature = "canvas")]
mod canvas_mind;
#[cfg(feature = "canvas")]
pub use canvas_mind::CanvasMindMessages;
#[cfg(feature = "canvas")]
mod canvas_slides;
#[cfg(feature = "canvas")]
pub use canvas_slides::CanvasSlidesMessages;
#[cfg(feature = "canvas")]
mod canvas;
#[cfg(feature = "canvas")]
mod canvas_notes;
#[cfg(feature = "canvas")]
pub use canvas::CanvasMessages;
#[cfg(feature = "canvas")]
pub use canvas_notes::CanvasNoteMessages;
#[cfg(feature = "canvas")]
mod canvas_table;
#[cfg(feature = "canvas")]
pub use canvas_table::CanvasTableMessages;
#[cfg(feature = "canvas")]
mod canvas_poker;
#[cfg(feature = "canvas")]
pub use canvas_poker::CanvasPokerMessages;
#[cfg(feature = "canvas")]
mod canvas_votes;
#[cfg(feature = "canvas")]
pub use canvas_votes::CanvasVoteMessages;
#[cfg(feature = "canvas")]
mod canvas_create;
#[cfg(feature = "canvas")]
pub use canvas_create::CanvasCreateMessages;
#[cfg(feature = "canvas")]
mod canvas_library;
#[cfg(feature = "canvas")]
pub use canvas_library::CanvasLibraryMessages;
#[cfg(feature = "canvas")]
mod canvas_look;
#[cfg(feature = "canvas")]
pub use canvas_look::CanvasLookMessages;
#[cfg(feature = "canvas")]
mod canvas_presence;
#[cfg(feature = "canvas")]
pub use canvas_presence::CanvasPresenceMessages;
#[cfg(feature = "canvas")]
mod canvas_records;
#[cfg(feature = "canvas")]
pub use canvas_records::CanvasRecordsMessages;
#[cfg(feature = "conditions")]
mod conditions;
#[cfg(feature = "conditions")]
pub use conditions::ConditionMessages;
#[cfg(feature = "rule-editor")]
mod rules;
#[cfg(feature = "rule-editor")]
pub use rules::RuleMessages;
#[cfg(feature = "patterns")]
mod notation;
#[cfg(feature = "patterns")]
pub use notation::NotationMessages;
#[cfg(feature = "patterns")]
mod source;
#[cfg(feature = "patterns")]
pub use source::SourceMessages;
#[cfg(feature = "math")]
mod math_input;
#[cfg(feature = "math")]
pub use math_input::MathInputMessages;
#[cfg(feature = "maps")]
mod map;
#[cfg(feature = "maps")]
pub use map::MapMessages;
#[cfg(feature = "math")]
mod math;
#[cfg(feature = "math")]
pub use math::{MathMessages, SignNames};
#[cfg(any(feature = "canvas", feature = "editors", feature = "marks"))]
mod comments;
#[cfg(feature = "editors")]
mod editor;
#[cfg(any(feature = "canvas", feature = "editors", feature = "marks"))]
pub use comments::CommentMessages;
#[cfg(feature = "latex")]
mod latex;
#[cfg(feature = "latex")]
pub use latex::LatexMessages;
#[cfg(feature = "marks")]
mod marks;
#[cfg(feature = "editors")]
pub use editor::EditorMessages;
#[cfg(feature = "marks")]
pub use marks::MarkMessages;
#[cfg(feature = "patterns")]
mod mobile;
#[cfg(feature = "patterns")]
pub use mobile::MobileMessages;
#[cfg(feature = "data-grid")]
mod grid;
#[cfg(feature = "data-grid")]
pub use grid::GridTexts;
#[cfg(feature = "viewers")]
mod viewers;
#[cfg(feature = "viewers")]
pub use viewers::{FileManagerMessages, ViewerMessages};
#[cfg(feature = "charts-core")]
mod charts;
#[cfg(feature = "charts-core")]
mod moves;

#[cfg(feature = "charts-core")]
pub use charts::ChartMessages;
#[cfg(feature = "drawings")]
pub use drawing::DrawingMessages;
#[cfg(feature = "node-editor")]
pub use graph::GraphMessages;
#[cfg(feature = "charts-core")]
pub use moves::MoveMessages;

#[cfg(feature = "planning")]
use crate::model::time::Weekday;

#[cfg(feature = "charts-special")]
mod functions;
mod german;
#[cfg(feature = "patterns")]
mod inputs;
#[cfg(feature = "charts-special")]
mod special;
#[cfg(feature = "patterns")]
mod written;

#[cfg(feature = "charts-special")]
pub use functions::FunctionMessages;
#[cfg(feature = "charts-special")]
pub use special::SpecialMessages;
#[cfg(feature = "commands")]
mod commands;
#[cfg(feature = "commands")]
pub use commands::CommandMessages;
#[cfg(feature = "export")]
mod export;
#[cfg(feature = "export")]
pub use export::ExportMessages;
#[cfg(feature = "print")]
pub use export::PrintMessages;
#[cfg(feature = "scheduling")]
mod schedule;
#[cfg(feature = "scheduling")]
pub use schedule::ScheduleMessages;
#[cfg(feature = "patterns")]
mod attachments;
#[cfg(feature = "patterns")]
pub use attachments::AttachmentMessages;
#[cfg(feature = "patterns")]
mod board;
#[cfg(feature = "planning")]
mod network_edit;
#[cfg(feature = "patterns")]
mod people;
#[cfg(feature = "planning")]
mod plan_edit;
#[cfg(feature = "planning")]
mod plan_work;
#[cfg(feature = "planning")]
mod planning;
#[cfg(feature = "planning")]
mod portfolio;
#[cfg(feature = "planning")]
mod portfolio_edit;
#[cfg(feature = "patterns")]
mod texts;
#[cfg(feature = "patterns")]
pub use board::SwimlaneMessages;
#[cfg(feature = "planning")]
pub use network_edit::NetworkEditMessages;
#[cfg(feature = "patterns")]
pub use people::PeopleMessages;
#[cfg(feature = "planning")]
pub use plan_edit::PlanEditMessages;
#[cfg(feature = "planning")]
pub use plan_work::PlanWorkMessages;
#[cfg(feature = "planning")]
pub use planning::GanttDetailMessages;
#[cfg(feature = "planning")]
pub use portfolio::PortfolioMessages;
#[cfg(feature = "planning")]
pub use portfolio_edit::PortfolioEditMessages;
#[cfg(feature = "notices")]
mod notices;
#[cfg(feature = "notices")]
mod tour;
#[cfg(feature = "workbench")]
mod workbench;

pub use german::{german, german_label};
#[cfg(feature = "patterns")]
pub use inputs::{DateStyle, InputMessages};
#[cfg(feature = "notices")]
pub use notices::NoticeMessages;
#[cfg(feature = "notices")]
pub use tour::TourMessages;
#[cfg(feature = "workbench")]
pub use workbench::WorkbenchMessages;
#[cfg(feature = "patterns")]
#[allow(unused_imports)] // The views take it over one after the other.
pub(crate) use written::Written;

/// Makes [`Messages`] from a table: the description of each text, its field and its English
/// default stand together, so that none can be forgotten.
macro_rules! messages {
    ($($(#[$doc:meta])+ $field:ident: $text:literal,)+) => {
        /// Every text that the library supplies, in English by default. The `Kit` carries it, so a
        /// host replaces it once with `Kit::with_ext`.
        #[derive(Clone, Debug, PartialEq)]
        pub struct Messages {
            $($(#[$doc])+ pub $field: String,)+
        }

        impl Default for Messages {
            fn default() -> Messages {
                Messages {
                    $($field: $text.into(),)+
                }
            }
        }
    };
}

messages! {
    /// The name of a Kanban board.
    kanban_board: "Board",
    /// The summary of a board.
    kanban_summary: "Cards: {cards}, columns: {columns}",
    /// A board without columns.
    kanban_no_columns: "No columns",
    /// A column without cards.
    kanban_no_cards: "No cards",
    /// The number of cards of a column without a limit that has one card.
    kanban_one_card: "1 card",
    /// The number of cards of a column without a limit.
    kanban_count: "{count} cards",
    /// The number of cards of a column below its limit.
    kanban_of_limit: "{count} of {limit}",
    /// The number of cards of a column at its limit.
    kanban_full: "{count} of {limit}, at the limit",
    /// The number of cards of a column over its limit.
    kanban_over: "{count} of {limit}, over the limit",
    /// The due text of a card.
    kanban_due: "Due {date}",
    /// The name of the line of buttons that move a card.
    kanban_toolbar: "Moving cards",
    /// The button that picks up the selected card.
    kanban_move: "Move",
    /// The button that moves the held card to the column before.
    kanban_left: "Left",
    /// The button that moves the held card to the next column.
    kanban_right: "Right",
    /// The button that moves the held card up.
    kanban_up: "Up",
    /// The button that moves the held card down.
    kanban_down: "Down",
    /// The button that proposes the move.
    kanban_drop: "Drop",
    /// The button that puts the held card back.
    kanban_cancel: "Cancel",
    /// Where the held card would go.
    kanban_place: "{title}: {column}, position {at} of {count}",
    /// What is said when a card is picked up.
    kanban_picked: "Picked up {value}. Enter drops, Escape cancels",
    /// What is said when a move waits for the host.
    kanban_proposed: "Proposed, waiting for an answer: {value}",
    /// What is said when a move is cancelled.
    kanban_cancelled: "Cancelled",
    /// A card whose move waits for the host.
    kanban_waiting: "Waiting: to {column}",
    /// A card that cannot be moved.
    kanban_locked: "Locked",
    /// The message for a move that the host rejected.
    kanban_rejected: "Not moved, {title}: {reason}",
    /// Why a locked card stays.
    kanban_is_locked: "{title} is locked",
    /// Why a card with an open proposal stays.
    kanban_is_waiting: "{title} waits for an answer",
    /// The message when the host's board ends a move.
    kanban_changed: "The board changed; the move was cancelled",
    /// The button that closes a message of a board.
    kanban_dismiss: "Dismiss",
    /// The name of the page navigation.
    pagination: "Pages",
    /// The button for the page before.
    previous_page: "Previous page",
    /// The button for the page after.
    next_page: "Next page",
    /// A page button; knows `{page}` and `{pages}`.
    page: "Page {page} of {pages}",
    /// The name of the path.
    breadcrumbs: "Path",
    /// The button that shows the hidden part of the path.
    more_crumbs: "Show the whole path",
    /// The name of the list of steps.
    steps: "Steps",
    /// A step; knows `{step}`, `{steps}`, `{label}` and `{state}`.
    step: "Step {step} of {steps}: {label}, {state}",
    /// The state of a finished step.
    step_done: "done",
    /// The state of the current step.
    step_current: "current",
    /// The state of a step not reached yet.
    step_upcoming: "not started",
    /// The state of a step with an error.
    step_error: "has an error",
    /// The name of a form.
    form: "Form",
    /// The button that submits a form.
    form_submit: "Submit",
    /// The label of a required field; knows `{label}`.
    form_required_label: "{label} (required)",
    /// Shown when a required field is empty.
    form_required: "This field is required",
    /// Knows `{min}`.
    form_too_short: "Enter at least {min} characters",
    /// Knows `{max}`.
    form_too_long: "Enter at most {max} characters",
    /// Shown when a text is no email address.
    form_email: "Enter an email address",
    /// Shown when a repeated value differs; knows `{label}`.
    form_differs: "This does not match {label}",
    /// Shown when a text is no date.
    form_date: "Enter a date as YYYY-MM-DD",
    /// Shown when a date is too early; knows `{label}`.
    form_date_before: "This date is before {label}",
    /// Shown while the host checks a value.
    form_checking: "Checking…",
    /// Shown when a check could not be made; knows `{reason}`.
    form_check_failed: "The value could not be checked: {reason}",
    /// The name of a property inspector.
    property_inspector: "Properties",
    /// The name and hint of the search field of a property inspector.
    property_search: "Search settings",
    /// Said of a setting whose value differs between the selected objects.
    property_mixed: "Mixed values",
    /// Said of a setting that differs from its default.
    property_changed: "Changed from the default",
    /// Said of a setting that cannot be changed.
    property_read_only: "Read only",
    /// The button that takes a value back to its default.
    property_reset: "Reset",
    /// The name of that button; knows `{label}`.
    property_reset_of: "Reset {label}",
    /// The number of changed settings of a group; knows `{count}`.
    property_changed_count: "{count} changed",
    /// Shown for a value that does not fit its setting.
    property_invalid: "This value cannot be shown",
    /// Shown when no object is selected.
    property_no_selection: "Nothing is selected",
    /// The title while data is loading.
    loading: "Loading",
    /// The title when there is no data.
    empty: "Nothing here yet",
    /// The title when a search or filter finds nothing.
    no_results: "No results",
    /// The title when loading failed.
    failed: "This could not be loaded",
    /// The connection works.
    connection_online: "Online",
    /// The connection is being set up.
    connection_connecting: "Connecting",
    /// There is no connection.
    connection_offline: "You are offline",
    /// Nothing is left to save.
    save_saved: "All changes saved",
    /// Changes on their way; knows `{count}`.
    save_saving: "Saving changes: {count}",
    /// Changes not sent yet; knows `{count}`.
    save_waiting: "Changes waiting to be saved: {count}",
    /// Changes that could not be saved; knows `{count}`.
    save_failed: "Changes not saved: {count}",
    /// The button for another try.
    retry: "Try again",
    /// The count of conflicts; knows `{count}`.
    conflicts: "Changes in conflict: {count}",
    /// The heading of the user's value.
    conflict_mine: "Yours",
    /// The heading of the other value.
    conflict_theirs: "Theirs",
    /// The button that keeps the user's value.
    conflict_keep_mine: "Keep mine",
    /// The button that takes the other value.
    conflict_take_theirs: "Take theirs",
    /// The name of a decision button; knows `{decision}` and `{title}`.
    conflict_decision: "{decision}: {title}",
    /// A refused action; knows `{action}`.
    permission_denied: "{action} is not available",
    /// The title when the session is over.
    session_expired: "Your session has expired",
    /// The button that signs in again.
    sign_in: "Sign in",
    /// The name of the list of accesses.
    access_list: "Accesses",
    /// How many accesses are active; knows `{count}`.
    access_count: "Active accesses: {count}",
    /// Shown when the host names no access.
    access_none: "This application has asked for no access",
    /// An access in use.
    access_active: "active",
    /// An access that the host is ending.
    access_ending: "ending",
    /// An access that can be taken up again without asking.
    access_remembered: "remembered",
    /// An access that the application needs and does not have.
    access_missing: "missing",
    /// The line below the name of an access; knows `{kind}` and `{state}`.
    access_facts: "{kind}, {state}",
    /// The button that ends an access.
    access_end: "End access",
    /// The name of that button; knows `{end}`, `{name}` and `{kind}`.
    access_end_name: "{end}: {name}, {kind}",
    /// The button that opens the list.
    access_show: "Show accesses",
    /// The count of proposed actions; knows `{count}`.
    actions: "Actions to approve: {count}",
    /// The name of an action; knows `{place}`, `{count}` and `{title}`.
    action_name: "Action {place} of {count}: {title}",
    /// A field as it is read out; knows `{label}` and `{value}`.
    action_field: "{label}: {value}",
    /// A field without a value as it is read out; knows `{label}` and `{state}`, which is
    /// `action_not_given` or `action_empty`.
    action_no_value: "{label} has no value, {state}",
    /// Said for a line break in a value.
    action_line_break: " (new line) ",
    /// The value of a set flag.
    action_yes: "Yes",
    /// The value of a flag that is not set.
    action_no: "No",
    /// Shown for a field that the agent left out.
    action_not_given: "Not given",
    /// Shown for a text without characters.
    action_empty: "Empty text",
    /// Shown for an action that the user leaves out.
    action_left_out: "Not selected: this will not run",
    /// The button that approves the selected actions; knows `{count}` and `{total}`.
    action_approve: "Approve {count} of {total}",
    /// The button that rejects every action.
    action_reject: "Reject all",
    /// Announced after a decision; knows `{approved}` and `{rejected}`.
    action_decided: "Approved: {approved}, rejected: {rejected}",
    /// The name of the command palette.
    command_palette: "Command palette",
    /// The name and hint of its search field.
    command_search: "Search commands",
    /// The name of its list.
    command_list: "Commands",
    /// Said after a search; knows `{count}`.
    command_count: "Commands found: {count}",
    /// Shown when typed text is no value of its column.
    grid_invalid: "This is no valid value for the column",
    /// Shown when a paste does not fit.
    grid_paste_shape: "The copied cells do not fit here",
    /// Shown when a pasted text is no value of its column.
    grid_paste_invalid: "A copied cell is no valid value for its column. Nothing was changed.",
    /// Shown when a paste exceeds a limit.
    grid_paste_limit: "The copied text is too large",
    /// A group; knows `{label}` and `{count}`.
    grid_group: "{label} ({count})",
    /// The name of a group without a value.
    grid_missing: "No value",
    /// Rows of a provider that could not be loaded. `{first}`, `{last}` and `{reason}`.
    grid_rows_failed: "Rows {first} to {last} could not be loaded: {reason}",
    /// Rows of a provider whose answer was refused. `{first}` and `{last}`.
    grid_rows_refused: "Rows {first} to {last} could not be loaded: the data was not valid",
    /// The place of a row that could not be loaded.
    grid_row_failed: "Not loaded",
    /// The name of the sign of a pending row.
    grid_pending: "Waiting for confirmation",
    /// The name of the outline of a document.
    document_outline: "Contents",
    /// The name of the search field of a document.
    document_search: "Search in the document",
    /// A button of the search.
    document_previous: "Previous match",
    /// A button of the search.
    document_next: "Next match",
    /// The current match; knows `{place}` and `{count}`.
    document_matches: "{place} of {count}",
    /// The button that copies the Markdown text.
    document_copy: "Copy source",
    /// A block of a document that is not drawn.
    block_refused: "This block cannot be shown",
    /// Why: the text is no JSON.
    block_not_json: "The data is not valid JSON",
    /// Why: a field that the schema does not have.
    block_unknown_field: "The data has a field that is not expected",
    /// Why: a field twice.
    block_repeated_field: "The data has a field twice",
    /// Why: a field is not there.
    block_missing_field: "A field is missing",
    /// Why: a value of another kind.
    block_wrong_kind: "A value is of the wrong kind",
    /// Why: a value that does not fit.
    block_bad_value: "A value is not allowed",
    /// Why: another schema.
    block_other_schema: "The data is for another kind of block",
    /// Why: an unknown version.
    block_version: "The version of the data is not supported",
    /// Why: too large; knows `{limit}`.
    block_limit: "The data is larger than the limit {limit}",
    /// Where a block was refused; knows `{path}` and `{byte}`.
    block_place: "At {path}, byte {byte}",
    /// The place of a whole block.
    block_whole: "the block",
    /// Shown when only the start of a long source is drawn.
    block_shortened: "Only the start of the source is shown. Copy source gives all of it.",
    /// The button that exports the shown rows.
    grid_export: "Export",
    /// The name of the column manager.
    grid_columns: "Columns",
    /// The switch of a column; knows `{label}`.
    grid_show: "Show {label}",
    /// The switch that freezes a column; knows `{label}`.
    grid_freeze: "Keep {label} in view",
    /// Knows `{label}`.
    grid_move_earlier: "Move {label} earlier",
    /// Knows `{label}`.
    grid_move_later: "Move {label} later",
    /// The sort button of a column; knows `{label}` and `{state}`.
    grid_sort: "Sort by {label}: {state}",
    /// A sort state.
    grid_sort_none: "not sorted",
    /// A sort state; knows `{place}`.
    grid_sort_ascending: "ascending, place {place}",
    /// A sort state; knows `{place}`.
    grid_sort_descending: "descending, place {place}",
    /// The name of the search field.
    grid_search: "Search",
    /// The button that removes search and filters.
    grid_clear_filters: "Clear filters",
    /// A value to filter by; knows `{label}` and `{count}`.
    grid_filter_value: "{label} ({count})",
    /// The handle that moves a panel; knows `{title}`.
    dashboard_move: "Move {title}",
    /// What the move handle does, as its hint.
    dashboard_move_hint: "Drag to move the panel, or use the arrow keys; with Shift they split the neighbor",
    /// The button that closes a panel; knows `{title}`.
    dashboard_close: "Close {title}",
    /// The button that lets a panel fill the dashboard; knows `{title}`.
    dashboard_maximize: "Maximize {title}",
    /// Its hint, with the other ways to do it.
    dashboard_maximize_hint: "Fill the dashboard with this panel. A double click on the title or Alt+Enter does the same",
    /// Announced when a panel fills the dashboard; knows `{title}`.
    dashboard_maximized: "{title} fills the dashboard",
    /// The button in a maximized panel that shows all panels again.
    dashboard_show_all: "Show all panels",
    /// Its hint, with the key that does the same.
    dashboard_show_all_hint: "Show all panels again, as they were. Escape does the same",
    /// Announced when all panels are shown again.
    dashboard_all_shown: "All panels are shown",
    /// The button that brings a closed panel back; knows `{title}`.
    dashboard_restore: "Restore {title}",
    /// Shown when every panel is closed.
    dashboard_empty: "All panels are closed",
    /// The grip that resizes the sidebar of an application shell.
    shell_resize_sidebar: "Resize sidebar",
    /// The grip that resizes the inspector of an application shell.
    shell_resize_inspector: "Resize inspector",
    /// The name of the sidebar of an application shell.
    shell_sidebar: "Sidebar",
    /// The name of the inspector of an application shell.
    shell_inspector: "Inspector",
    /// Title of the group levels in the column manager.
    grid_group_by: "Group by",
    /// Adds `{label}` as a group level.
    grid_group_add: "Group by {label}",
    /// Takes `{label}` out of the groups.
    grid_group_remove: "Stop grouping by {label}",
    /// Moves the group level of `{label}` outward.
    grid_group_outer: "Move group {label} outward",
    /// Moves the group level of `{label}` inward.
    grid_group_inner: "Move group {label} inward",
    /// Name of the band of totals over `{count}` rows.
    grid_totals: "Totals of {count} rows",
    /// One total: `{label}` of the column, the `{aggregate}` and the `{value}`.
    grid_total: "{label}, {aggregate}: {value}",
    /// The aggregate that counts values.
    grid_count: "count",
    /// The aggregate that adds values up.
    grid_sum: "sum",
    /// The aggregate of the smallest value.
    grid_min: "smallest",
    /// The aggregate of the largest value.
    grid_max: "largest",
    /// The aggregate of the average.
    grid_mean: "average",
    /// The header of the grand totals of a pivot.
    pivot_total: "Total",
    /// The measure that counts different values.
    pivot_distinct: "different values",
    /// A measure; knows `{label}` and `{aggregate}`.
    pivot_measure: "{label}, {aggregate}",
    /// The name of a value of a pivot; knows `{rows}`, `{columns}`, `{measure}` and `{value}`.
    pivot_cell: "{rows}; {columns}; {measure}: {value}",
    /// The value of a combination without rows.
    pivot_empty_cell: "empty",
    /// The header of a member that is folded; knows `{label}`.
    pivot_folded: "{label}, folded",
    /// A pivot without a measure.
    pivot_no_measure: "Add a field to the values to see numbers",
    /// A change that would make a pivot too large.
    pivot_limit: "The pivot would be too large. Nothing was changed.",
    /// A sum that no number can hold.
    pivot_overflow: "A sum is too large to be exact. Nothing was changed.",
    /// The list of the fields on rows.
    pivot_rows: "Rows",
    /// The list of the fields on columns.
    pivot_columns: "Columns",
    /// The list of the measures.
    pivot_values: "Values",
    /// The list of the columns that stand nowhere.
    pivot_fields: "Fields",
    /// The list of the filters.
    pivot_filters: "Filters",
    /// Knows `{label}`.
    pivot_to_rows: "Move {label} to rows",
    /// Knows `{label}`.
    pivot_to_columns: "Move {label} to columns",
    /// Knows `{label}`.
    pivot_to_values: "Add {label} to values",
    /// Knows `{label}`.
    pivot_remove: "Remove {label}",
    /// The button that changes what a measure shows; knows `{label}` and `{aggregate}`.
    pivot_aggregate: "Change the summary of {label}, now {aggregate}",
    /// The button that changes the order of a field; knows `{label}` and `{order}`.
    pivot_order: "Change the order of {label}, now {order}",
    /// Members in ascending order of their values.
    pivot_ascending: "ascending",
    /// Members in descending order of their values.
    pivot_descending: "descending",
    /// Members ordered by a measure; knows `{measure}` and `{order}`.
    pivot_order_by: "by {measure}, {order}",
    /// Knows `{label}`.
    pivot_remove_filter: "Remove the filter of {label}",
    /// Said after the pivot was copied.
    pivot_copied: "Pivot copied",
    /// The name of the drawing of a hierarchy as rectangles.
    net_treemap: "Treemap",
    /// The button and the picture of rings.
    net_sunburst: "Sunburst",
    /// The button that leads one group up.
    net_up: "Up",
    /// The first place of the path: all data.
    net_all: "All",
    /// The merged small parts.
    net_other: "Other ({count})",
    /// What a group has of its own beyond its parts.
    net_rest: "Not assigned",
    /// Between the names of a path.
    net_path: "{parent} / {name}",
    /// The value in a readout and in a table.
    net_value: "Value",
    /// The share of what is shown.
    net_share: "Share",
    /// A share in percent.
    net_percent: "{value}%",
    /// The column of names.
    net_item: "Item",
    /// The column of remarks.
    net_note: "Note",
    /// The sum that enters a node.
    net_in: "In",
    /// The sum that leaves a node.
    net_out: "Out",
    /// A link from one node to another.
    net_link: "{from} to {to}",
    /// A value that is missing.
    net_missing: "missing",
    /// A value below zero.
    net_negative: "negative: {value}",
    /// A value that is not finite.
    net_not_finite: "not finite",
    /// A value of zero.
    net_zero: "zero, not drawn",
    /// A value that is not drawn as it is below zero or not there.
    net_not_drawn: "not drawn",
    /// A group whose own value differs from the sum of its parts.
    net_differs: "own value {value}, parts {parts}",
    /// A part that is drawn within "Other".
    net_in_other: "in Other on the chart",
    /// A link drawn wider than its value.
    net_widened: "drawn wider than its value",
    /// A node whose two sums differ.
    net_unbalanced: "in minus out: {value}",
    /// The note below a chart: values that are missing.
    net_count_missing: "Without a value: {count}.",
    /// The note: values below zero.
    net_count_negative: "Negative, not drawn: {count}.",
    /// The note: values that are not finite.
    net_count_not_finite: "Not a number: {count}.",
    /// The note: values of zero.
    net_count_zero: "Zero, not drawn: {count}.",
    /// The note: parts in "Other".
    net_count_other: "Small parts in Other: {count}.",
    /// The note: groups with another value of their own.
    net_count_differs: "Own values that differ from their parts: {count}.",
    /// The note: links drawn at the smallest width.
    net_count_widened: "Links drawn wider than their value: {count}.",
    /// The note: nodes whose sums differ.
    net_count_unbalanced: "Striped, in and out differ: {count}.",
    /// The note: nodes without a drawn link.
    net_count_alone: "Nodes without a drawn link: {count}.",
    /// The description of a treemap or sunburst.
    net_summary: "{name}: {count} parts, total {total}. Largest: {largest}, {value}.",
    /// The description of a chart with nothing to draw.
    net_empty: "Nothing to draw.",
    /// The description of a Sankey diagram.
    net_flow_summary: "{nodes} nodes and {links} links in {layers} columns.",
    /// What is said for a part or a node.
    net_point: "{name}: {values}",
    /// The toolbar button that narrows the range of x.
    chart_zoom_in: "Zoom in",
    /// The toolbar button that widens the range of x.
    chart_zoom_out: "Zoom out",
    /// The toolbar button that shows all data.
    chart_show_all: "Show all",
    /// The toolbar button that makes a drag select a range.
    chart_select: "Select range",
    /// The toolbar button that shows the values as a table.
    chart_table: "Show table",
    /// The name of the toolbar of a chart.
    chart_toolbar: "Chart tools",
    /// The name of the legend.
    chart_legend: "Series",
    /// The heading of the x column of a table whose axis has no title.
    chart_x: "x",
    /// Said of a sample without a value.
    chart_missing: "missing",
    /// The name of a table cell without a sample.
    chart_absent: "no sample",
    /// One series in the tooltip; knows `{series}` and `{value}`.
    chart_value: "{series}: {value}",
    /// The current value; knows `{series}`, `{x}` and `{value}`.
    chart_point: "{series}, {x}: {value}",
    /// The range of x in a summary; knows `{from}` and `{to}`.
    chart_range: "From {from} to {to}.",
    /// One series in a summary; knows `{series}` and `{facts}`.
    chart_series: "{series}: {facts}.",
    /// The facts of a series; knows `{count}`, `{missing}`, `{smallest}`, `{largest}`, `{first}`
    /// and `{last}`.
    chart_facts: "{count} values, {missing} missing, smallest {smallest}, largest {largest}, first {first}, last {last}",
    /// The facts of a series without a value; knows `{missing}`.
    chart_no_values: "no values, {missing} missing",
    /// The toggle of a live chart while it follows its data.
    live_follow: "Follow",
    /// The toggle while the chart is paused and nothing new has arrived.
    live_paused: "Paused",
    /// The toggle while paused; knows `{count}`.
    live_paused_new: "Paused, {count} new",
    /// Announced when a chart begins to follow.
    live_following_said: "Following the latest data",
    /// Announced when a chart pauses.
    live_paused_said: "Paused",
    /// The name of the legend of a statistical chart.
    stat_legend: "Legend",
    /// The column of bins.
    stat_bin: "Bin",
    /// The column of counts, and of the values of a group.
    stat_count: "Count",
    /// The column of groups.
    stat_group: "Group",
    /// The end of the lower whisker.
    stat_low: "Low",
    /// The lower quartile.
    stat_q1: "Q1",
    /// The median.
    stat_median: "Median",
    /// The upper quartile.
    stat_q3: "Q3",
    /// The end of the upper whisker.
    stat_high: "High",
    /// The values beyond the whiskers.
    stat_outliers: "Outliers",
    /// The column of missing values.
    stat_missing: "Missing",
    /// The column of values that are not finite.
    stat_not_finite: "Not finite",
    /// The column of a cell, where its axis has no title.
    stat_column: "Column",
    /// The row of a cell, where its axis has no title.
    stat_row: "Row",
    /// The column of values.
    stat_value: "Value",
    /// The column of steps.
    stat_step: "Step",
    /// The column that says what a step is.
    stat_kind: "Kind",
    /// The column of running totals.
    stat_total_after: "Total after",
    /// The column of categories.
    stat_category: "Category",
    /// The column of cumulative sums.
    stat_cumulative: "Cumulative",
    /// The column of cumulative shares.
    stat_share: "Cumulative share",
    /// A bin; knows `{from}` and `{to}`.
    stat_interval: "{from} to {to}",
    /// A cell; knows `{column}` and `{row}`.
    stat_cell: "{column}, {row}",
    /// A share; knows `{value}`.
    stat_percent: "{value}%",
    /// A label of the value axis of a Pareto chart; knows `{value}` and `{share}`.
    stat_share_tick: "{value} ({share})",
    /// Said of a missing value.
    stat_no_value: "no value",
    /// Said of a value that is not finite.
    stat_not_finite_value: "not finite",
    /// A list without entries.
    stat_none: "none",
    /// A shortened list; knows `{shown}` and `{count}`.
    stat_more: "{shown} and {count} more",
    /// A change above zero.
    stat_rise: "Rise",
    /// A change below zero.
    stat_fall: "Fall",
    /// A change of zero.
    stat_level: "No change",
    /// The first step.
    stat_start: "Start",
    /// A total on the way.
    stat_subtotal: "Subtotal",
    /// The last total.
    stat_end: "End",
    /// A change without a value.
    stat_change: "Change",
    /// The current item as announced; knows `{title}` and `{values}`.
    stat_point: "{title}: {values}",
    /// How the legend explains rises.
    stat_legend_rise: "Rise: hollow",
    /// How the legend explains falls.
    stat_legend_fall: "Fall: striped",
    /// How the legend explains totals.
    stat_legend_total: "Total: solid",
    /// How the legend explains boxes.
    stat_legend_box: "Box: Q1 to Q3",
    /// How the legend explains the median.
    stat_legend_median: "Line: median",
    /// How the legend explains whiskers.
    stat_legend_whisker: "Whiskers: within 1.5 IQR",
    /// How the legend explains outliers.
    stat_legend_outlier: "Ring: outlier",
    /// How the legend explains Pareto bars.
    stat_legend_bar: "Bar: value",
    /// How the legend explains the Pareto line.
    stat_legend_line: "Line: cumulative sum",
    /// The middle of a diverging scale; knows `{value}`.
    stat_legend_middle: "Middle: {value}",
    /// How the legend explains a missing value.
    stat_legend_missing: "Cross: no value",
    /// How the legend explains a value that is not finite.
    stat_legend_not_finite: "Slash: not finite",
    /// The summary of a chart without items.
    stat_empty: "No data.",
    /// Of a histogram; knows `{count}`, `{bins}` and `{rule}`.
    stat_histogram_summary: "{count} values in {bins} bins. {rule} Each bin includes its lower edge and not its upper; the last includes both.",
    /// The rule of bins by number; knows `{width}`, `{from}` and `{to}`.
    stat_rule_count: "Bins of equal width {width} from {from} to {to}.",
    /// The rule of bins by width; knows `{width}` and `{origin}`.
    stat_rule_width: "Bins of width {width} with an edge at {origin}.",
    /// The rule of bins by edges.
    stat_rule_edges: "Bins between given edges.",
    /// Said where the widths of bins differ.
    stat_uneven: "Bins differ in width; heights are counts.",
    /// The fullest bin; knows `{bin}` and `{count}`.
    stat_largest_bin: "Largest bin {bin}: {count}.",
    /// Values that no item holds; knows `{missing}` and `{not_finite}`.
    stat_left_out: "Left out: {missing} missing, {not_finite} not finite.",
    /// Knows `{below}` and `{above}`.
    stat_outside: "Outside the edges: {below} below, {above} above.",
    /// Of a box plot; knows `{count}`.
    stat_box_summary: "{count} groups. Quartiles by linear interpolation between ordered values. Whiskers reach the furthest value within 1.5 interquartile ranges of the box; values beyond are outliers.",
    /// One group; knows `{group}`, `{count}`, `{median}`, `{q1}`, `{q3}`, `{low}`, `{high}`, `{outliers}`, `{missing}` and `{not_finite}`.
    stat_box_group: "{group}: {count} values, median {median}, quartiles {q1} and {q3}, whiskers {low} to {high}, {outliers} outliers, {missing} missing, {not_finite} not finite.",
    /// A group without values; knows `{group}`, `{missing}` and `{not_finite}`.
    stat_box_empty: "{group}: no values, {missing} missing, {not_finite} not finite.",
    /// Of a heatmap; knows `{columns}`, `{rows}`, `{missing}` and `{not_finite}`.
    stat_heat_summary: "{columns} columns by {rows} rows. {missing} cells without a value, {not_finite} not finite.",
    /// Knows `{smallest}`, `{at_smallest}`, `{largest}` and `{at_largest}`.
    stat_heat_range: "Smallest {smallest} at {at_smallest}, largest {largest} at {at_largest}.",
    /// Knows `{from}` and `{to}`.
    stat_heat_sequential: "Color runs from {from} to {to}.",
    /// Knows `{from}`, `{middle}` and `{to}`.
    stat_heat_diverging: "Color runs from {from} through {middle} to {to}.",
    /// Knows `{missing}`, `{not_finite}` and `{outside}`.
    stat_heat_points: "Values are counts of points. Points left out: {missing} missing, {not_finite} not finite, {outside} outside the edges.",
    /// Of a waterfall; knows `{start}`, `{end}`, `{rises}`, `{risen}`, `{falls}` and `{fallen}`.
    stat_flow_summary: "Start {start}, end {end}. Rises: {rises}, {risen} in total. Falls: {falls}, {fallen} in total.",
    /// Knows `{missing}` and `{not_finite}`.
    stat_flow_gaps: "Changes without a value: {missing} missing, {not_finite} not finite. Totals count only the other changes.",
    /// A subtotal; knows `{title}` and `{value}`.
    stat_flow_subtotal: "{title}: {value}.",
    /// Of a Pareto chart; knows `{count}` and `{total}`.
    stat_pareto_summary: "{count} categories with a value, total {total}.",
    /// Knows `{category}`, `{value}` and `{share}`.
    stat_pareto_item: "{category}: {value}, cumulative share {share}.",
    /// Knows `{missing}` and `{not_finite}`.
    stat_pareto_left: "Not in the total: {missing} missing, {not_finite} not finite.",
    /// Knows `{count}`.
    stat_unlisted: "Items not listed here: {count}.",
    /// The name of the item that the host has chosen; knows `{item}`.
    stat_chosen: "{item}, chosen",
    /// Said before the summary while an item is chosen; knows `{item}`.
    stat_chosen_summary: "Chosen: {item}.",
    /// The x axis of burn-down and burn-up, and the column of days.
    delivery_date: "Day",
    /// The value axis when items are counted.
    delivery_items: "Items",
    /// The value axis when points are added up.
    delivery_points: "Points",
    /// The series of open work.
    delivery_remaining: "Remaining",
    /// The series of even progress.
    delivery_ideal: "Ideal",
    /// The series of the scope.
    delivery_scope: "Scope",
    /// The series of work that joined the scope.
    delivery_added: "Added",
    /// The series of work that left the scope, drawn below zero.
    delivery_removed: "Removed",
    /// Finished work: a series and a band.
    delivery_done: "Done",
    /// The band of started work.
    delivery_progress: "In progress",
    /// The band of work that has not started.
    delivery_waiting: "Waiting",
    /// The column of the sum of the bands.
    delivery_total: "Total",
    /// The series of finished items in the cycle time chart.
    delivery_cycle: "Cycle time",
    /// The value axis of the cycle time chart.
    delivery_cycle_days: "Days",
    /// The x axis of the cycle time chart.
    delivery_finished_on: "Finished on",
    /// A percentile line; knows `{percent}` and `{value}`.
    delivery_percentile: "{percent}% within {value} days",
    /// The x axis of throughput.
    delivery_period: "Period",
    /// The same where a week is marked as partial.
    delivery_period_partial: "Period (* part of a week)",
    /// The series of throughput.
    delivery_throughput: "Finished",
    /// An ISO week; knows `{year}` and `{week}`.
    delivery_week: "{year}-W{week}",
    /// A week that the range cuts; knows `{period}`.
    delivery_partial: "{period}*",
    /// Of a cumulative flow; knows `{from}`, `{to}`, `{waiting}`, `{progress}` and `{done}`.
    delivery_flow_summary: "From {from} to {to}. At the end: {waiting} waiting, {progress} in progress, {done} done. A day without changes repeats the day before.",
    /// The title of the cumulative flow unless the host gives one.
    delivery_flow_title: "Cumulative flow",
    /// Said of a cumulative flow without work.
    delivery_flow_empty: "No work items in this range.",
    /// One day as announced; knows `{day}`, `{waiting}`, `{progress}` and `{done}`.
    delivery_flow_day: "{day}: {waiting} waiting, {progress} in progress, {done} done",
    /// The legend of the done band.
    delivery_edge_done: "Done: solid edge",
    /// The legend of the band of started work.
    delivery_edge_progress: "In progress: dashed edge",
    /// The legend of the waiting band.
    delivery_edge_waiting: "Waiting: dotted edge",
    /// The name of the report of records.
    delivery_report: "Data report",
    /// Knows `{count}`.
    delivery_counted: "Records counted: {count}.",
    /// Knows `{count}`.
    delivery_later: "Created after the last known day: {count}.",
    /// Knows `{reason}` and `{items}`.
    delivery_left_out: "Left out, {reason}: {items}.",
    /// Knows `{items}`.
    delivery_reopened: "Reopened, shown as they stand now: {items}.",
    /// Knows `{items}`.
    delivery_without_start: "Finished without a start, so without a cycle time: {items}.",
    /// Knows `{items}`.
    delivery_without_points: "Without points, counted as 0: {items}.",
    /// A reason for leaving a record out.
    delivery_started_early: "started before it was created",
    /// A reason for leaving a record out.
    delivery_finished_early: "finished before it was created",
    /// A reason for leaving a record out.
    delivery_wrong_order: "finished before it was started",
    /// A reason for leaving a record out.
    delivery_removed_early: "removed before it was created",
    /// A reason for leaving a record out.
    delivery_worked_after: "worked on after it was removed",
    /// A reason for leaving a record out.
    delivery_bad_points: "points negative or not finite",
    /// The name of the pane of prices.
    financial_price: "Price",
    /// The name of the pane of volumes, and of a volume.
    financial_volume: "Volume",
    /// The first price of a period.
    financial_open: "Open",
    /// The highest price of a period.
    financial_high: "High",
    /// The lowest price of a period.
    financial_low: "Low",
    /// The last price of a period.
    financial_close: "Close",
    /// The column of periods.
    financial_period: "Period",
    /// The column that says whether a period rose or fell.
    financial_direction: "Direction",
    /// A close above the opening.
    financial_rising: "Rising",
    /// A close below the opening.
    financial_falling: "Falling",
    /// A close at the opening.
    financial_unchanged: "Unchanged",
    /// How the legend explains rising candles.
    financial_rising_candle: "Rising: hollow",
    /// How the legend explains falling candles.
    financial_falling_candle: "Falling: filled",
    /// How the legend explains rising OHLC bars.
    financial_rising_bar: "Rising: close tick higher",
    /// How the legend explains falling OHLC bars.
    financial_falling_bar: "Falling: close tick lower",
    /// The legend of a line from high to low without the opening.
    financial_close_bar: "Highest to lowest, tick at the close",
    /// Several periods in one mark; knows `{from}`, `{to}` and `{count}`.
    financial_span: "{from} to {to} ({count} periods)",
    /// That marks stand for several periods; knows `{count}`.
    financial_grouped: "1 mark = {count} periods",
    /// Periods of a mark without a volume; knows `{count}`.
    financial_without_volume: "{count} without volume",
    /// The readout as it is announced; knows `{time}` and `{values}`.
    financial_point: "{time}. {values}",
    /// The summary of prices; knows `{count}`, `{from}`, `{to}`, `{open}`, `{close}`, `{high}`,
    /// `{high_time}`, `{low}`, `{low_time}`, `{rising}`, `{falling}` and `{unchanged}`.
    financial_summary: "{count} periods from {from} to {to}. First open {open}, last close {close}. Highest {high} ({high_time}), lowest {low} ({low_time}). {rising} rising, {falling} falling, {unchanged} unchanged.",
    /// The summary of prices without openings; knows the same but `{open}`, `{rising}`,
    /// `{falling}` and `{unchanged}`, and `{first}`, the first close.
    financial_summary_closes: "{count} periods from {from} to {to}. First close {first}, last close {close}. Highest {high} ({high_time}), lowest {low} ({low_time}).",
    /// The volumes of a summary; knows `{total}` and `{missing}`.
    financial_summary_volume: "Total volume {total}. Periods without volume: {missing}.",
    /// An overlay of a summary; knows `{title}`, `{value}` and `{without}`.
    financial_summary_overlay: "{title}: last {value}; no value for the first {without} periods.",
    /// The summary of a chart without periods.
    financial_no_periods: "No periods.",
    /// The name of the toolbar of a Gantt view.
    gantt_toolbar: "Calendar",
    /// The name of the choice of the zoom level of a Gantt view.
    gantt_zoom: "Scale",
    /// A zoom level.
    gantt_day: "Day",
    /// A zoom level.
    gantt_week: "Week",
    /// A zoom level.
    gantt_month: "Month",
    /// A zoom level.
    gantt_quarter: "Quarter",
    /// The button that shows the current task.
    gantt_go_to: "Go to task",
    /// The button that shows today.
    gantt_today: "Today",
    /// The header of the column of titles.
    gantt_task_column: "Task",
    /// The header of the column of first days.
    gantt_start_column: "Start",
    /// The header of the column of last days.
    gantt_end_column: "End",
    /// The short names of the twelve months, separated by spaces.
    gantt_months: "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec",
    /// A quarter on the calendar axis; knows `{quarter}`.
    gantt_quarter_label: "Q{quarter}",
    /// The kind of a task.
    gantt_task: "task",
    /// The kind of a task with parts.
    gantt_summary: "summary task",
    /// The kind of a point in time.
    gantt_milestone: "milestone",
    /// Said of a task without a time.
    gantt_no_dates: "no dates",
    /// From one date to another; knows `{start}` and `{end}`.
    gantt_range: "{start} to {end}",
    /// The name of a row; knows `{title}`, `{kind}`, `{when}` and `{progress}`.
    gantt_row: "{title}, {kind}, {when}, {progress}% done",
    /// The tasks that a task depends on; knows `{list}`.
    gantt_depends: "depends on {list}",
    /// One of them; knows `{title}`, `{type}` and `{lag}`.
    gantt_after: "{title} ({type}{lag})",
    /// A type of dependency.
    gantt_finish_to_start: "finish to start",
    /// A type of dependency.
    gantt_start_to_start: "start to start",
    /// A type of dependency.
    gantt_finish_to_finish: "finish to finish",
    /// A type of dependency.
    gantt_start_to_finish: "start to finish",
    /// A lag behind the type; knows `{lag}`.
    gantt_lag: ", lag {lag}",
    /// A lag in days; knows `{count}`.
    gantt_days: "{count} days",
    /// A lag in hours; knows `{count}`.
    gantt_hours: "{count} h",
    /// A lag in minutes; knows `{count}`.
    gantt_minutes: "{count} min",
    /// Said of a task whose change the host has not decided yet.
    gantt_pending: "pending",
    /// The name of a plan without dates; knows `{count}`.
    gantt_count: "{count} tasks",
    /// The summary of a plan; knows `{count}`, `{start}` and `{end}`.
    gantt_plan: "{count} tasks from {start} to {end}",
    /// The name of the line of editing actions of a Gantt view.
    gantt_edit_bar: "Editing",
    /// The key that deletes a dependency, as it stands on keyboards.
    gantt_delete_key: "Del",
    /// What stands in that line while no task is chosen.
    gantt_choose: "Select a task to change it",
    /// The button that moves a task.
    gantt_move: "Move",
    /// The button that changes the start of a task.
    gantt_change_start: "Change start",
    /// The button that changes the end of a task.
    gantt_change_end: "Change end",
    /// The button that changes the progress of a task.
    gantt_change_progress: "Progress",
    /// The button that makes a dependency.
    gantt_link: "Link",
    /// The button that deletes a dependency.
    gantt_unlink: "Delete link",
    /// The button that moves a preview back in time.
    gantt_earlier: "Earlier",
    /// The button that moves a preview on in time.
    gantt_later: "Later",
    /// The button that lowers the progress of a preview.
    gantt_less: "Less",
    /// The button that raises the progress of a preview.
    gantt_more: "More",
    /// The button that chooses the task or dependency before.
    gantt_previous: "Previous",
    /// The button that chooses the task or dependency after.
    gantt_next: "Next",
    /// The button that changes the type of a new dependency.
    gantt_type: "Type",
    /// The button that proposes the previewed change.
    gantt_apply: "Apply",
    /// The button that drops the previewed change.
    gantt_cancel: "Cancel",
    /// The button that closes a message of a Gantt view.
    gantt_dismiss: "Dismiss",
    /// The keys of editing.
    gantt_edit_keys: "M move, S start, E end, P progress, L link, Delete deletes a link",
    /// What is said when an action by keys starts.
    gantt_mode: "{value}. Enter proposes, Escape cancels",
    /// The preview of new dates.
    gantt_preview_time: "{title}: {when}",
    /// The preview of a new progress.
    gantt_preview_progress: "{title}: {progress}% done",
    /// The preview of a new dependency.
    gantt_preview_link: "{to} depends on {from}, {type}",
    /// A new dependency before its other end is chosen.
    gantt_preview_choose: "Link from {from}: choose a task",
    /// The preview of a deletion of a dependency.
    gantt_preview_unlink: "Delete: {to} depends on {from}, {type}",
    /// What is said when a change was proposed.
    gantt_proposed: "Proposed, waiting for an answer: {value}",
    /// What is said when a preview was dropped.
    gantt_cancelled: "Cancelled",
    /// The message for a change that the host rejected.
    gantt_rejected: "Not changed, {title}: {reason}",
    /// Why a summary task keeps its values.
    gantt_no_summary: "{title} is a summary task and follows its parts",
    /// Why a milestone has no start, end or progress to change.
    gantt_no_milestone: "{title} is a milestone and can only be moved",
    /// Why a locked task keeps its values.
    gantt_no_locked: "{title} is locked",
    /// Why a pending task cannot be changed.
    gantt_no_waiting: "{title} waits for an answer",
    /// Why a task without dates cannot be moved.
    gantt_no_dates_to_change: "{title} has no dates",
    /// Why a dependency is refused.
    gantt_no_cycle: "Not linked, it would close a cycle: {tasks}",
    /// Why a dependency of a task on itself is refused.
    gantt_no_self: "A task cannot depend on itself",
    /// Why a dependency that exists is refused.
    gantt_no_twice: "{to} already depends on {from} in this way",
    /// Why there is nothing to delete.
    gantt_no_links: "{title} has no dependency to delete",
    /// A task that editing may not change, in the name of its row.
    gantt_locked: "locked",
    /// The button that shows and hides the baseline.
    gantt_baseline: "Baseline",
    /// The planned time of a task, by the name of the baseline.
    gantt_planned: "{name}: {when}",
    /// How many days the start and the end are after the planned ones.
    gantt_deviation: "deviation in days: start {start}, end {end}",
    /// The utilization of a period in a cell or table; knows `{percent}`.
    capacity_percent: "{percent} %",
    /// A cell with more load than capacity; knows `{percent}`.
    capacity_over_cell: "▲ {percent} %",
    /// A cell whose sum fits although days in it are over-allocated; knows `{percent}` and
    /// `{count}`.
    capacity_hidden_cell: "{percent} %, ▲ {count} d",
    /// A cell with load where nothing can be worked.
    capacity_no_capacity: "▲ no capacity",
    /// A cell with neither capacity nor load.
    capacity_off: "off",
    /// The name of a cell; knows `{name}`, `{when}`, `{use}`, `{load}` and `{capacity}`.
    capacity_cell: "{name}, {when}, utilization {use}, {load} of {capacity}",
    /// The utilization of a period without capacity.
    capacity_unknown: "none, without capacity",
    /// In the name of a cell: days over-allocated although the sum fits; knows `{count}`.
    capacity_hidden: "over-allocated days: {count}, although the sum fits",
    /// Under the name of a group; knows `{count}`.
    capacity_group: "members: {count}",
    /// Under the name of a resource; knows `{amount}`.
    capacity_up_to: "up to {amount} per day",
    /// The button that goes to the over-allocation before.
    capacity_previous_over: "Previous over-allocation",
    /// The button that goes to the next over-allocation.
    capacity_next_over: "Next over-allocation",
    /// Said where there is no further over-allocation.
    capacity_no_more: "No further over-allocation",
    /// The button that shows the table.
    capacity_table: "Table",
    /// The name of the table; knows `{name}`.
    capacity_table_of: "Capacity of {name}",
    /// The column of the periods.
    capacity_period: "Period",
    /// The column of the capacity.
    capacity_capacity: "Capacity",
    /// The column of the load.
    capacity_load: "Load",
    /// The column of the utilization.
    capacity_utilization: "Utilization",
    /// The column of the over-allocation.
    capacity_over: "Over-allocation",
    /// No over-allocation, in the table.
    capacity_none: "none",
    /// One over-allocated day; knows `{name}`, `{date}`, `{load}` and `{capacity}`.
    capacity_day: "{name}, {date}: {load} of {capacity}",
    /// The summary above the rows; knows `{count}`.
    capacity_summary: "Over-allocated days of resources: {count}",
    /// The rows of the view; knows `{count}`.
    capacity_rows: "Rows: {count}",
    /// What stands below the rows before a period is chosen.
    capacity_choose: "Choose a period to see what loads it",
    /// A task that loads an over-allocated day; knows `{title}` and `{amount}`.
    capacity_cause_over: "{title}: {amount}, on an over-allocated day",
    /// The names of the days of the week from Monday, separated by spaces.
    plan_weekdays: "Mon Tue Wed Thu Fri Sat Sun",
    /// The name of the toolbar of a resource, calendar or roadmap view.
    plan_toolbar: "View",
    /// The button that goes back in time.
    plan_previous: "Previous",
    /// The button that goes forward in time.
    plan_next: "Next",
    /// The zoom level of a roadmap in years.
    plan_year: "Year",
    /// The button that closes a list of tasks.
    plan_close: "Close",
    /// The button that shows the entries before those of a list.
    plan_list_previous: "Earlier entries",
    /// The button that shows the entries after those of a list.
    plan_list_next: "More entries",
    /// A number of hours.
    plan_hours: "{hours} h",
    /// A number of hours and minutes.
    plan_hours_minutes: "{hours} h {minutes} min",
    /// The load of a resource against what it can work.
    plan_load: "{load} / {capacity}",
    /// What a resource can work on a working day.
    plan_per_day: "{amount} per day",
    /// The assignments of a resource whose tasks have no days.
    plan_without_days: "without dates: {count}",
    /// The header of the column of the resources.
    plan_resource: "Resource",
    /// The summary of a resource view.
    plan_resources: "Resources: {count}",
    /// The name of a cell of a resource view.
    plan_cell: "{name}, {when}, {load} of {capacity}",
    /// The cell of a week, by its first day.
    plan_week_of: "week of {date}",
    /// How much more work than capacity a day has.
    plan_over: "over-allocated by {amount}",
    /// How many days of a week are over-allocated.
    plan_over_days: "over-allocated days: {count}",
    /// The tasks that load a cell.
    plan_from: "from {list}",
    /// The entries that a name leaves out.
    plan_and_more: "and {count} more",
    /// One entry of the list of the tasks of a cell.
    plan_cause: "{title}: {amount}",
    /// What a list says without entries.
    plan_no_tasks: "No tasks",
    /// How many tasks of a cell or day wait for an answer; knows `{count}`.
    plan_pending_count: "pending: {count}",
    /// A day without work, in the name of its cell.
    plan_non_working: "non-working day",
    /// The tasks of a day that have no bar.
    plan_more: "+{count} more",
    /// The number of tasks of a day.
    plan_count: "Tasks: {count}",
    /// The title of the list of the tasks of a day.
    plan_day_list: "Tasks on {date}",
    /// The lane of the tasks below no summary task.
    plan_other_lane: "Other",
    /// The name of a task or milestone of a roadmap.
    plan_mark: "{title}, {kind}, {when}, lane {lane}",
    /// The head of the column of lanes of a roadmap, where its width changes.
    plan_lane: "Lane",
    /// The summary of a roadmap.
    plan_lanes: "Lanes: {count}",
    /// Today, by its date, on a roadmap.
    plan_today_on: "Today, {date}",
    /// The name of the version history.
    history: "Version history",
    /// The name of the list of versions.
    history_list: "Versions",
    /// Said of the version in use now.
    history_present: "Present version",
    /// Shown before a version is chosen.
    history_choose: "Choose a version to compare it with the present one",
    /// Shown instead of a comparison for the version in use now.
    history_is_present: "This is the present version",
    /// The heading of the comparison; knows `{time}`.
    history_compared: "Version of {time} compared with the present one",
    /// Shown when the chosen version and the present one are alike.
    history_equal: "No difference from the present version",
    /// Said of what only the chosen version has.
    history_only_earlier: "Only in this version",
    /// Said of what only the present version has.
    history_only_present: "Only in the present version",
    /// Shown when two texts have the same lines, but other characters at their ends.
    history_line_breaks: "Only the characters at the ends of the lines differ",
    /// Explains the lines of a text that only the chosen version has.
    history_legend_earlier: "This version, number on the left",
    /// Explains the lines of a text that only the present version has.
    history_legend_present: "Present version, number on the right",
    /// The heading of the values of the chosen version.
    history_earlier_value: "This version",
    /// The heading of the values of the present version.
    history_present_value: "Present version",
    /// The heading of the names of the fields.
    history_field: "Field",
    /// Said of a field whose value differs.
    history_changed: "Changed",
    /// Said of a field with the same value in both.
    history_same: "Unchanged",
    /// Said of a field without a value.
    history_no_value: "No value",
    /// The name of a changed field; knows `{label}`, `{earlier}` and `{present}`.
    history_changed_field: "{label}: {earlier} in this version, {present} in the present one",
    /// The name of any other field; knows `{label}`, `{state}` and `{value}`.
    history_other_field: "{label}: {value}, {state}",
    /// The button that shows the fields without a difference; knows `{count}`.
    history_show_same: "Show unchanged fields ({count})",
    /// The button that hides them again; knows `{count}`.
    history_hide_same: "Hide unchanged fields ({count})",
    /// The button that shows the lines away from every difference; knows `{count}`.
    history_show_lines: "Show unchanged lines ({count})",
    /// The button that hides them again; knows `{count}`.
    history_hide_lines: "Hide unchanged lines ({count})",
    /// The name of the choice between the two ways to show a text.
    history_layout: "Layout",
    /// Both versions of a text in one column.
    history_one_column: "One column",
    /// The versions of a text beside each other.
    history_two_columns: "Side by side",
    /// The button that goes to the difference before.
    history_previous: "Previous difference",
    /// The button that goes to the difference after.
    history_next: "Next difference",
    /// The name of the compared text.
    history_text: "Compared text",
    /// A line of a compared text; knows `{state}`, `{line}` and `{text}`.
    history_line: "{state}, line {line}: {text}",
    /// A line that both versions have.
    history_same_line: "In both",
    /// A text whose last line has no line break.
    history_no_line_break: "No line break at the end",
    /// The lines between two differences; knows `{count}`.
    history_hidden: "Unchanged lines: {count}",
    /// The button that shows them; knows `{count}`.
    history_show_hidden: "Show unchanged lines: {count}",
    /// The button that shows some of them above; knows `{count}`.
    history_show_above: "Show more lines above: {count}",
    /// The button that shows some of them below; knows `{count}`.
    history_show_below: "Show more lines below: {count}",
    /// The button that restores the chosen version.
    history_restore: "Restore this version",
    /// The question before a version is restored; knows `{time}`.
    history_ask: "Restore the version of {time}?",
    /// What restoring does.
    history_ask_detail: "It replaces the present version. The present version stays in the list.",
    /// The button that answers yes.
    history_confirm: "Restore",
    /// The button that answers no.
    history_cancel: "Cancel",
    /// Shown while the host restores a version; knows `{time}`.
    history_restoring: "Restoring the version of {time}",
    /// Shown when it is done; knows `{time}`.
    history_restored: "The version of {time} is restored",
    /// Shown when it failed; knows `{time}` and `{reason}`.
    history_failed: "The version of {time} is not restored. {reason}",
    /// The name of a diagram that the host gives no title.
    diagram_label: "Diagram",
    /// Why a diagram of an unknown type is shown as text.
    diagram_unsupported: "This type of diagram cannot be drawn",
    /// Why a diagram with too many parts is shown as text.
    diagram_too_many: "The diagram has too many parts to draw",
    /// Why a diagram with too deep nesting is shown as text.
    diagram_too_deep: "The diagram is nested too deeply to draw",
    /// Why a diagram that cannot be laid out is shown as text.
    diagram_too_complex: "The diagram is too complex to lay out",
    /// Why a text without anything to draw is shown as text.
    diagram_nothing: "Nothing in this text can be drawn",
    /// Why a diagram is shown as text when the renderer is missing.
    diagram_unavailable: "The diagram renderer is not available",
    /// The name of the shown text of a diagram.
    diagram_source: "Diagram text",
    /// The name of the buttons that zoom.
    diagram_zoom: "Zoom",
    /// The button that zooms out.
    diagram_zoom_out: "Zoom out",
    /// The button that zooms in.
    diagram_zoom_in: "Zoom in",
    /// The button that fits everything into the pane.
    diagram_fit: "Fit",
    /// The button that shows the natural size.
    diagram_natural: "Actual size",
    /// The scale of a view; knows `{percent}`.
    diagram_scale: "{percent}%",
    /// A node or link with an error.
    graph_error: "error",
    /// The name of a link; knows `{from}` and `{to}`.
    graph_link: "Link from {from} to {to}",
    /// The nodes a node links to; knows `{names}`.
    graph_to: "links to {names}",
    /// The nodes that link to a node; knows `{names}`.
    graph_from: "linked from {names}",
    /// Names that a sentence leaves out; knows `{count}`.
    graph_and_more: "and {count} more",
    /// What a graph says without a selection.
    graph_nothing_selected: "Nothing selected",
    /// The name of the list of the nodes of a graph.
    graph_list: "Nodes",
    /// Which nodes a list shows; knows `{first}`, `{last}` and `{count}`.
    graph_range: "{first} to {last} of {count}",
    /// The button for the nodes before those of a list.
    graph_previous: "Previous nodes",
    /// The button for the nodes after those of a list.
    graph_next: "Next nodes",
    /// What a graph says when it does not draw all that is in the pane.
    graph_not_all: "Not all nodes and links are drawn; zoom in",
    /// Zooms into the network of tasks.
    network_zoom_in: "Zoom in",
    /// Zooms out of the network.
    network_zoom_out: "Zoom out",
    /// The button that shows the whole network.
    network_fit: "Fit",
    /// The switch that shows critical tasks and links only.
    network_only: "Critical only",
    /// The button that selects the critical task or link before.
    network_previous: "Previous critical",
    /// The button that selects the next critical task or link.
    network_next: "Next critical",
    /// The switch that shows the tasks as a list.
    network_list: "Show as list",
    /// The title of that list.
    network_list_title: "Tasks of the network",
    /// The heads of the columns of that list.
    network_column_task: "Task",
    /// When a task is.
    network_column_when: "When",
    /// How much of a task is done.
    network_column_done: "Done",
    /// What a task waits for.
    network_column_before: "Waits for",
    /// What waits for a task.
    network_column_after: "Followed by",
    /// How much of a task is done; knows `{progress}`.
    network_done: "{progress}%",
    /// The first and the last day of a task, short; knows `{start}` and `{end}`.
    network_range: "{start} – {end}",
    /// The name of a task of the network.
    network_task: "{title}, {kind}, {when}, {progress}% done",
    /// What the name of a critical task or link says.
    network_critical: "critical",
    /// The summary task that a task is part of.
    network_part_of: "part of {title}",
    /// The tasks that a task depends on.
    network_before: "predecessors: {list}",
    /// The tasks that depend on a task.
    network_after: "successors: {list}",
    /// The name of a link; knows `{type}` and `{lag}`.
    network_link: "Link from {from} to {to}, {type}{lag}",
    /// The summary of a network.
    network_summary: "Tasks: {tasks}, links: {links}, critical: {critical}",
    /// The signs on links for finish to start, start to start, finish to finish and start to finish,
    /// separated by spaces.
    network_signs: "FS SS FF SF",
    /// A lag of whole days on a link, short; `{count}` has its sign.
    network_lag_days: "{count} d",
    /// The same in hours.
    network_lag_hours: "{count} h",
    /// The same in minutes.
    network_lag_minutes: "{count} min",
    /// What the text of a task without slack says (`critical-path`).
    slack_critical: "critical, no slack",
    /// A task within the threshold of nearly critical; knows `{total}` and `{free}`.
    slack_near: "nearly critical, {total} of slack",
    /// A task with more slack; knows `{total}` and `{free}`.
    slack_total: "{total} of slack",
    /// The room before another task moves, added for a task with slack; knows `{free}`.
    slack_free: ", {free} without moving another task",
    /// A finished task.
    slack_finished: "finished, no slack to give",
    /// Shown when a text is no number; knows `{example}`.
    number_invalid: "Enter a number such as {example}",
    /// Shown when a number has more digits than one can have.
    number_too_long: "This number has too many digits",
    /// Knows `{places}`.
    number_places: "Use at most {places} decimal places",
    /// Shown when only whole numbers are allowed.
    number_whole: "Enter a whole number",
    /// Knows `{min}`.
    number_below: "Enter {min} or more",
    /// Knows `{max}`.
    number_above: "Enter {max} or less",
    /// The button that removes a tag; knows `{tag}`.
    tag_remove: "Remove {tag}",
    /// The name of the list of suggested tags.
    tag_suggestions: "Suggestions",
    /// Knows `{tag}`.
    tag_duplicate: "{tag} is already added",
    /// Knows `{tag}` and `{max}`.
    tag_too_long: "{tag} is longer than {max} characters",
    /// Knows `{tag}` and `{max}`.
    tag_too_many: "{tag} was not added: at most {max} tags",
    /// Shown when a pasted text is too large.
    tag_text_too_long: "The text is too large to add",
    /// Said after tags were added; knows `{tags}`.
    tag_added: "Added: {tags}",
    /// Said after a tag was removed; knows `{tag}`.
    tag_removed: "Removed: {tag}",
    /// The name of the list of items not chosen.
    transfer_source: "Available",
    /// The name of the list of chosen items.
    transfer_chosen: "Chosen",
    /// The heading of a list; knows `{list}` and `{count}`.
    transfer_heading: "{list} ({count})",
    /// The name and hint of the search of a list; knows `{list}`.
    transfer_search: "Search in {list}",
    /// The button that moves the marked items into the chosen list.
    transfer_add: "Add marked",
    /// The button that moves all shown items into the chosen list.
    transfer_add_all: "Add all",
    /// The button that moves the marked items out of the chosen list.
    transfer_remove: "Remove marked",
    /// The button that moves all shown items out of the chosen list.
    transfer_remove_all: "Remove all",
    /// Said after a move; knows `{count}`.
    transfer_moved: "Chosen items: {count}",
    /// The name and hint of the search of a tree.
    tree_search: "Search the tree",
    /// Shown while nodes are loaded.
    tree_loading: "Loading…",
    /// Knows `{reason}`.
    tree_failed: "Could not be loaded: {reason}",
    /// The number of chosen nodes; knows `{count}`.
    tree_selected: "Chosen: {count}",
    /// The text of a place to drop files.
    file_drop: "Drop files here",
    /// The same while files are over it.
    file_drop_over: "Release to add the files",
    /// The button that asks for a file dialog.
    file_browse: "Choose files…",
    /// The allowed endings; knows `{endings}`.
    file_endings: "Allowed: {endings}",
    /// Knows `{name}`.
    file_ending: "{name}: this kind of file is not allowed",
    /// Knows `{name}` and `{max}`.
    file_too_large: "{name}: larger than {max}",
    /// Knows `{name}`.
    file_size_unknown: "{name}: the size is unknown",
    /// Knows `{name}` and `{max}`.
    file_too_many: "{name}: at most {max} files",
    /// A size in bytes; knows `{count}`.
    file_bytes: "{count} B",
    /// A size in thousands of bytes; knows `{count}`.
    file_kilobytes: "{count} kB",
    /// A size in millions of bytes; knows `{count}`.
    file_megabytes: "{count} MB",
}

impl KitExt for Messages {
    fn derive(_: &Kit) -> Messages {
        Messages::default()
    }
}

/// The conventions of the host's locale (`RKA-082`). The `Kit` carries it, as it does
/// [`Messages`].
#[cfg(any(feature = "patterns", feature = "planning"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Locale {
    /// The day that weeks start on; Monday unless the host says otherwise.
    #[cfg(feature = "planning")]
    pub first_day_of_week: Weekday,
    /// Between the whole part of a number and its decimal places; `.` unless the host says
    /// otherwise.
    pub decimal: char,
    /// Between groups of three digits of a number, or `None` for no grouping; `,` unless the
    /// host says otherwise.
    pub group: Option<char>,
}

#[cfg(any(feature = "patterns", feature = "planning"))]
impl Default for Locale {
    fn default() -> Locale {
        Locale {
            #[cfg(feature = "planning")]
            first_day_of_week: Weekday::Monday,
            decimal: '.',
            group: Some(','),
        }
    }
}

#[cfg(any(feature = "patterns", feature = "planning"))]
impl Locale {
    /// The same conventions with weeks that start on `day`.
    #[cfg(feature = "planning")]
    #[must_use]
    pub fn first_day_of_week(mut self, day: Weekday) -> Locale {
        self.first_day_of_week = day;
        self
    }

    /// The same conventions with this decimal separator.
    #[must_use]
    pub fn decimal(mut self, separator: char) -> Locale {
        self.decimal = separator;
        self
    }

    /// The same conventions with this group separator.
    #[must_use]
    pub fn group(mut self, separator: Option<char>) -> Locale {
        self.group = separator;
        self
    }
}

#[cfg(any(feature = "patterns", feature = "planning"))]
impl KitExt for Locale {
    fn derive(_: &Kit) -> Locale {
        Locale::default()
    }
}

/// Replaces each `{name}` of `template` by its value. Unknown placeholders stay as written, and
/// inserted text is not searched again, so that a label may contain braces.
#[cfg(feature = "patterns")]
pub(crate) fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        rest = &rest[open..];
        let known = values.iter().find_map(|(name, value)| {
            let after = rest[1..].strip_prefix(name)?.strip_prefix('}')?;
            Some((*value, after))
        });
        if let Some((value, after)) = known {
            out.push_str(value);
            rest = after;
        } else {
            out.push('{');
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    out
}
