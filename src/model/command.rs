//! Module `model.command`: what scripts and agents on the same device may tell an application to do
//! (`host-commands`).
//!
//! The host declares [`RemoteCommand`]s and keeps a [`CommandDesk`]. It brings the lines that programs send
//! to [`CommandDesk::receive`] and carries out the [`DeskOutput`]s: it sends answers, runs a checked
//! command, or asks a person. The desk speaks the tools of the Model Context Protocol (MCP), one JSON
//! message on each line. It opens no connection and reads no clock.
//!
//! The desk is off until a person turns it on. No message can turn it on, widen it or approve something.

mod desk;
mod protocol;
mod record;
#[cfg(test)]
mod tests;

use crate::model::base::ModelError;
use crate::model::form::{ActionCatalog, ActionSpec, ProposedValue};

pub use desk::{CommandCall, CommandDesk, DeskOutput, Ticket};
pub use record::{CommandOutcome, CommandRecord, Program, ProgramId};

/// The most bytes of one message.
pub const MESSAGE_BYTES: usize = 262_144;
/// The most bytes of the text and the values of an answer.
pub const ANSWER_BYTES: usize = 1_048_576;
/// The most programs at the same time.
pub const PROGRAMS: usize = 8;
/// The most commands of one program that are not answered yet.
pub const CALLS: usize = 16;
/// How many of the last commands the desk remembers: one half for those that change something, the
/// other for those that read, wait or came to nothing.
pub const RECORDS: usize = 50;

/// What a command does to the data of the application.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CommandEffect {
    /// It only reads.
    Reads,
    /// It changes something that the user can change back.
    Changes,
    /// A person has to approve it each time.
    Asks,
}

/// How far programs may go.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CommandReach {
    /// Nothing is open.
    #[default]
    Off,
    /// Commands that only read.
    Read,
    /// All declared commands; those that ask still need a person.
    Change,
}

impl CommandReach {
    fn allows(self, effect: CommandEffect) -> bool {
        match self {
            CommandReach::Off => false,
            CommandReach::Read => effect == CommandEffect::Reads,
            CommandReach::Change => true,
        }
    }
}

/// A command that the application offers, such as "Move an appointment".
///
/// ```
/// # use rune_kit_extended::model::command::{CommandEffect, RemoteCommand};
/// # use rune_kit_extended::model::form::{ActionField, ActionFieldKind, ActionSpec};
/// let spec = ActionSpec::new("move_appointment", "Move an appointment")
///     .field(ActionField::new("day", "Day", ActionFieldKind::Text { max: 10 }));
/// let command = RemoteCommand::new(spec, CommandEffect::Changes, "The day is written as 2027-01-31.");
/// assert_eq!(command.effect(), CommandEffect::Changes);
/// ```
#[derive(Clone, Debug)]
pub struct RemoteCommand {
    spec: ActionSpec,
    effect: CommandEffect,
    about: String,
}

impl RemoteCommand {
    /// A command. The identity of `spec` is its name for programs: letters of ASCII, digits, `_` and `-`,
    /// at most 64. `about` tells a program what the title leaves open.
    pub fn new(spec: ActionSpec, effect: CommandEffect, about: impl Into<String>) -> RemoteCommand {
        RemoteCommand {
            spec,
            effect,
            about: about.into(),
        }
    }

    /// What it is called and which values it takes.
    pub fn spec(&self) -> &ActionSpec {
        &self.spec
    }

    /// What it does.
    pub fn effect(&self) -> CommandEffect {
        self.effect
    }

    /// What a program should know about it.
    pub fn about(&self) -> &str {
        &self.about
    }
}

/// What a command answers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommandAnswer {
    text: String,
    values: Vec<(String, ProposedValue)>,
}

impl CommandAnswer {
    /// An answer in words.
    pub fn new(text: impl Into<String>) -> CommandAnswer {
        CommandAnswer {
            text: text.into(),
            values: Vec::new(),
        }
    }

    /// Adds a value that a script can read without reading the words. `ProposedValue::Other` is left out.
    pub fn value(mut self, name: impl Into<String>, value: ProposedValue) -> CommandAnswer {
        self.values.push((name.into(), value));
        self
    }
}

/// The declared commands with their checks.
#[derive(Clone, Debug)]
struct Offer {
    commands: Vec<RemoteCommand>,
    catalog: ActionCatalog,
}

impl Offer {
    fn new(commands: Vec<RemoteCommand>) -> Result<Offer, ModelError> {
        for command in &commands {
            let id = command.spec.id();
            let plain = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
            let name = id.as_str();
            if name.is_empty() || name.len() > 64 || !name.chars().all(plain) {
                return Err(ModelError::UnknownId { id: id.clone() });
            }
        }
        let catalog = ActionCatalog::new(commands.iter().map(|c| c.spec.clone()).collect())?;
        Ok(Offer { commands, catalog })
    }

    fn find(&self, name: &str) -> Option<&RemoteCommand> {
        self.commands.iter().find(|c| c.spec.id().as_str() == name)
    }
}
