//! Who is there, and what was done.

use crate::model::base::unseen::is_unseen;

/// The most characters of the name that a program gives itself.
const NAME: usize = 60;

/// A program that the host let in. The host chooses the number and never uses it twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProgramId(pub u64);

/// A program that is connected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    pub(super) id: ProgramId,
    pub(super) name: String,
    /// Whether the name is settled: it said one, or it sent a command without one.
    pub(super) settled: bool,
}

impl Program {
    /// Its number.
    pub fn id(&self) -> ProgramId {
        self.id
    }

    /// The name that it gives itself, cut off after 60 characters and without hidden signs; empty before it
    /// said one. It never changes after the first command. Any program can use any name.
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// The name of a program as people may read it.
pub(super) fn short(name: &str) -> String {
    let seen = name.chars().filter(|c| !is_unseen(*c) && !c.is_control());
    let cut: String = seen.take(NAME).collect();
    cut.trim().to_owned()
}

/// What became of a command.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CommandOutcome {
    /// The application is at it.
    Running,
    /// It waits for a person.
    Waiting,
    /// It was done.
    Done,
    /// The application could not do it.
    Failed,
    /// A person said no.
    Rejected,
    /// The program took it back, left, or the access was turned off before it began.
    Withdrawn,
    /// The application does not offer it in this way: an unknown name, a wrong value or too little reach.
    Refused,
}

/// A command that a program sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandRecord {
    pub(super) number: u64,
    pub(super) program: String,
    pub(super) title: Option<String>,
    pub(super) outcome: CommandOutcome,
    /// Whether it changes something, also with the yes of a person.
    pub(super) acts: bool,
}

impl CommandRecord {
    /// Counts up by one with each command.
    pub fn number(&self) -> u64 {
        self.number
    }

    /// The name of the program, as [`Program::name`] gives it.
    pub fn program(&self) -> &str {
        &self.program
    }

    /// The title of the command; `None` if the application does not know it.
    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    /// What became of it.
    pub fn outcome(&self) -> CommandOutcome {
        self.outcome
    }
}
