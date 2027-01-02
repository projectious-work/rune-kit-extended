//! The door to a [`CommandDesk`](rune_kit_extended::model::command::CommandDesk) for programs on the same
//! device (`host-commands`).
//!
//! [`Door::open`] makes a socket in a folder that only the user can enter. The host takes the
//! [`DoorEvent`]s from it, hands them to its desk, and sends what the desk answers. The program
//! `rune-kit-extended-commands` connects a script or an agent with the socket.
//!
//! The host opens the door when a person turns the access on, and drops it when they turn it off.
//!
//! ```no_run
//! use rune_kit_extended::model::command::{CommandDesk, DeskOutput};
//! use rune_kit_extended_adapter_commands::{Door, DoorEvent};
//!
//! /// Called on the thread of the window whenever the door wakes it.
//! fn poll(door: &Door, desk: &mut CommandDesk) -> Vec<DeskOutput> {
//!     let mut left = Vec::new();
//!     while let Some(event) = door.next() {
//!         let out = match event {
//!             DoorEvent::Joined(program) => desk.join(program),
//!             DoorEvent::Line(program, line) => desk.receive(program, &line),
//!             DoorEvent::Left(program) => desk.leave(program),
//!             _ => Vec::new(),
//!         };
//!         left.extend(door.deliver(out)); // what the application has to run or to ask
//!     }
//!     left
//! }
//! # let _ = poll;
//! ```
#![forbid(unsafe_code)]

mod error;
#[cfg(unix)]
mod unix;
#[cfg(not(unix))]
mod unsupported;

use rune_kit_extended::model::command::{DeskOutput, ProgramId};

pub use error::DoorError;
#[cfg(unix)]
pub use unix::{Door, connect, default_path};
#[cfg(not(unix))]
pub use unsupported::{Door, connect, default_path};

/// What happened at the door.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DoorEvent {
    /// A program connected.
    Joined(ProgramId),
    /// A program sent a line.
    Line(ProgramId, String),
    /// A program is gone.
    Left(ProgramId),
}

/// Leaves out what programs sent.
impl std::fmt::Debug for DoorEvent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DoorEvent::Joined(program) => write!(f, "Joined({program:?})"),
            DoorEvent::Line(program, _) => write!(f, "Line({program:?}, hidden)"),
            DoorEvent::Left(program) => write!(f, "Left({program:?})"),
        }
    }
}

impl Door {
    /// Sends the lines and ends the connections among these outputs, and gives the others back.
    pub fn deliver(&self, outputs: Vec<DeskOutput>) -> Vec<DeskOutput> {
        let mut left = Vec::new();
        for output in outputs {
            match output {
                DeskOutput::Send(program, line) => self.send(program, line),
                DeskOutput::Close(program) => self.close(program),
                other => left.push(other),
            }
        }
        left
    }
}
