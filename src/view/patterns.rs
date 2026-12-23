//! Module `view.patterns`: navigation and the presets for loading, empty and failed data
//! (`navigation-and-states`).
//!
//! The components hold no state: the host passes the page, the path or the steps and applies or
//! ignores what the handler reports. Form layout, `PropertyInspector` and `CommandPalette` come with
//! their features.

use std::rc::Rc;

use rune::{Tx, TxHandler};

mod banner;
mod breadcrumbs;
mod conflict;
mod connection;
mod pagination;
mod permission;
mod save;
mod session;
mod state_panel;
mod stepper;

pub use breadcrumbs::{BreadcrumbEvent, Breadcrumbs, Crumb};
pub use conflict::{Conflict, ConflictChoice, ConflictEvent, ConflictList, ConflictVersion};
pub use connection::{ConnectionState, ConnectionStatus};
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
