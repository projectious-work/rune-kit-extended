//! Module `view.mobile`: the frame of an application for phones (`mobile-shell`).
//!
//! [`MobileShell`] draws the bar with the title, the content and the navigation: at the bottom in a
//! narrow width, at the side in a wide one. It keeps its parts free of the edges of the display and
//! gives the room of the navigation to the content while the software keyboard is open.
//!
//! The components of the other modules work on a phone without this frame.

mod bars;
mod pull;
mod shell;

pub use shell::{Destination, MobileEvent, MobileShell, MobileShellState};
