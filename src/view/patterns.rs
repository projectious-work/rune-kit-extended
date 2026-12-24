//! Module `view.patterns`: navigation, the presets for loading, empty and failed data
//! (`navigation-and-states`), forms (`forms-and-validation`), the command palette
//! (`command-palette`), the property inspector (`property-inspector`) and the Kanban board
//! (`kanban-board`).
//!
//! The components hold no state: the host passes the page, the path, the steps or the form and
//! applies or ignores what the handler reports.

use std::rc::Rc;

use rune::{Tx, TxHandler};

mod banner;
mod breadcrumbs;
mod command_palette;
mod conflict;
mod connection;
mod form;
mod inspector;
mod kanban;
mod pagination;
mod permission;
mod save;
mod session;
mod state_panel;
mod stepper;

pub use breadcrumbs::{BreadcrumbEvent, Breadcrumbs, Crumb};
pub use command_palette::{
    Command, CommandPalette, CommandPaletteEvent, CommandPaletteState, rank,
};
#[cfg(feature = "stories")]
pub(in crate::view) use command_palette::{command_row, panel as command_panel};
pub use conflict::{Conflict, ConflictChoice, ConflictEvent, ConflictList, ConflictVersion};
pub use connection::{ConnectionState, ConnectionStatus};
#[cfg(feature = "stories")]
pub(super) use form::story_form;
pub use form::{Form, FormEdits};
#[cfg(feature = "stories")]
pub(super) use inspector::story_inspector;
pub use inspector::{PropertyInspector, PropertyInspectorEvent, PropertyInspectorState};
#[cfg(feature = "stories")]
pub(super) use kanban::story_board;
pub use kanban::{
    Board, BoardCard, BoardColumn, BoardEvent, BoardProposal, BoardState, CardMove, KanbanBoard,
    Place,
};
pub use pagination::Pagination;
pub use permission::PermissionNotice;
pub use save::{SaveState, SaveStatus};
pub use session::SessionExpired;
pub use state_panel::{StatePanel, loadable};
pub use stepper::{Step, StepState, Stepper};

/// Turns an event into the press handler that reports it; `None` gives a handler that does nothing,
/// which keeps the control focusable.
struct Emit<T>(Rc<dyn Fn(Option<T>) -> TxHandler>);

impl<T: Clone + 'static> Emit<T> {
    fn new<S: 'static>(f: impl Fn(&mut S, T, &mut Tx) + 'static) -> Emit<T> {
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

    fn handler(&self, event: Option<T>) -> TxHandler {
        (self.0)(event)
    }
}
