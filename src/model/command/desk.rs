//! The desk: who may send what, what runs and what waits for a person.

use std::collections::VecDeque;
use std::fmt;

use super::protocol::{self, Message, Name};
use super::record::{CommandOutcome, CommandRecord, Program, ProgramId, short};
use super::{
    CALLS, CommandAnswer, CommandEffect, CommandReach, Offer, PROGRAMS, RECORDS, RemoteCommand,
};
use crate::model::base::{Id, ModelError};
use crate::model::form::{ActionList, CheckedAction};

/// Names a command from its start to its answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ticket(u64);

/// A checked command to run. The host answers it with [`CommandDesk::finish`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandCall {
    /// For the answer.
    pub ticket: Ticket,
    /// The program that sent it.
    pub program: ProgramId,
    /// The command with its values, as the host declared them.
    pub action: CheckedAction,
}

/// What the host has to do. The debug output leaves out what programs sent and get.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DeskOutput {
    /// Sends this line to the program. It holds no line break.
    Send(ProgramId, String),
    /// Runs the command and calls [`CommandDesk::finish`].
    Run(CommandCall),
    /// Shows the list to a person, such as with `ActionApproval`, with the name of the program that asks, and
    /// calls [`CommandDesk::approve`] or [`CommandDesk::reject`]. It comes only from
    /// [`CommandDesk::show_next`].
    Ask(ProgramId, ActionList),
    /// Takes the list back that a person has before them.
    Withdraw,
    /// Ends the connection, after the lines before it are sent.
    Close(ProgramId),
}

impl fmt::Debug for DeskOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeskOutput::Send(to, _) => write!(f, "Send({to:?}, hidden)"),
            DeskOutput::Run(call) => f.debug_tuple("Run").field(call).finish(),
            DeskOutput::Ask(from, list) => f.debug_tuple("Ask").field(from).field(list).finish(),
            DeskOutput::Withdraw => f.write_str("Withdraw"),
            DeskOutput::Close(of) => f.debug_tuple("Close").field(of).finish(),
        }
    }
}

struct Call {
    ticket: Ticket,
    program: ProgramId,
    name: Name,
    /// The checked action while it waits for a person; `None` while it runs.
    waits: Option<ActionList>,
    /// The program does not want the answer any more.
    dropped: bool,
}

/// The access for scripts and agents. The host keeps it and carries out what it gives back.
pub struct CommandDesk {
    title: String,
    version: String,
    offer: Offer,
    reach: CommandReach,
    programs: Vec<Program>,
    calls: Vec<Call>,
    /// Whether a person has the first waiting call before them.
    asking: bool,
    tickets: u64,
    records: VecDeque<CommandRecord>,
}

/// Leaves out what programs sent.
impl fmt::Debug for CommandDesk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CommandDesk")
            .field("reach", &self.reach)
            .field("programs", &self.programs.len())
            .field("calls", &self.calls.len())
            .finish_non_exhaustive()
    }
}

impl CommandDesk {
    /// A desk that is off. `title` and `version` tell programs which application it is.
    ///
    /// # Errors
    ///
    /// `unknown_id` if the name of a command is empty, longer than 64 characters or has others than
    /// letters of ASCII, digits, `_` and `-`. Those of
    /// [`ActionCatalog::new`](crate::model::form::ActionCatalog::new) for two commands with one name or title.
    pub fn new(
        title: impl Into<String>,
        version: impl Into<String>,
        commands: Vec<RemoteCommand>,
    ) -> Result<CommandDesk, ModelError> {
        Ok(CommandDesk {
            title: title.into(),
            version: version.into(),
            offer: Offer::new(commands)?,
            reach: CommandReach::Off,
            programs: Vec::new(),
            calls: Vec::new(),
            asking: false,
            tickets: 0,
            records: VecDeque::new(),
        })
    }

    /// The declared commands.
    pub fn commands(&self) -> &[RemoteCommand] {
        &self.offer.commands
    }

    /// How many commands wait for a person who has not read them yet.
    pub fn waiting(&self) -> usize {
        let all = self.calls.iter().filter(|c| c.waits.is_some()).count();
        all - usize::from(self.asking)
    }

    /// The program whose command a person has before them.
    pub fn asking(&self) -> Option<&Program> {
        let call = self.calls.iter().find(|c| c.waits.is_some());
        let program = call.filter(|_| self.asking)?.program;
        self.programs.iter().find(|p| p.id == program)
    }

    /// A person wants to read the next command that waits. Nothing else puts one before them, so that a press
    /// meant for one command never reaches another. While they have one, nothing changes.
    #[must_use = "the host carries the outputs out"]
    pub fn show_next(&mut self) -> Vec<DeskOutput> {
        if self.asking {
            return Vec::new();
        }
        let waits = |c: &Call| Some(DeskOutput::Ask(c.program, c.waits.clone()?));
        let next = self.calls.iter().find_map(waits);
        self.asking = next.is_some();
        next.into_iter().collect()
    }

    /// Whether programs may use this command now.
    pub fn is_open(&self, command: &RemoteCommand) -> bool {
        self.reach.allows(command.effect)
    }

    /// How far programs may go.
    pub fn reach(&self) -> CommandReach {
        self.reach
    }

    /// The programs that are connected, in the order in which they came.
    pub fn programs(&self) -> &[Program] {
        &self.programs
    }

    /// The last commands, the newest first.
    pub fn records(&self) -> impl Iterator<Item = &CommandRecord> {
        self.records.iter().rev()
    }

    /// Sets how far programs may go. Only a person may decide that. What is not allowed any more and did not
    /// begin is taken back. Off ends every connection.
    #[must_use = "the host carries the outputs out"]
    pub fn set_reach(&mut self, reach: CommandReach) -> Vec<DeskOutput> {
        if reach == self.reach {
            return Vec::new();
        }
        self.reach = reach;
        let mut out = Vec::new();
        if !reach.allows(CommandEffect::Asks) {
            self.withdraw(|_| true, true, &mut out);
        }
        if reach == CommandReach::Off {
            for call in &mut self.calls {
                call.dropped = true;
            }
            out.extend(self.programs.drain(..).map(|p| DeskOutput::Close(p.id)));
        } else {
            let all = self.programs.iter();
            out.extend(all.map(|p| DeskOutput::Send(p.id, protocol::changed())));
        }
        out
    }

    /// A program wants to connect. The desk ends the connection if it is off or has too many.
    #[must_use = "the host carries the outputs out"]
    pub fn join(&mut self, program: ProgramId) -> Vec<DeskOutput> {
        if self.programs.iter().any(|p| p.id == program) {
            return Vec::new();
        }
        let closed = self.reach == CommandReach::Off;
        if closed || self.programs.len() >= PROGRAMS {
            let words = if closed {
                "the access is off"
            } else {
                "too many programs are connected"
            };
            let line = protocol::closed(&Name::Null, words);
            return vec![DeskOutput::Send(program, line), DeskOutput::Close(program)];
        }
        self.programs.push(Program {
            id: program,
            name: String::new(),
            settled: false,
        });
        Vec::new()
    }

    /// A program is gone, or a person ends its connection. What waits for a person is taken back; what
    /// runs is finished without an answer.
    #[must_use = "the host carries the outputs out"]
    pub fn leave(&mut self, program: ProgramId) -> Vec<DeskOutput> {
        let mut out = Vec::new();
        if !self.programs.iter().any(|p| p.id == program) {
            return out;
        }
        self.programs.retain(|p| p.id != program);
        self.withdraw(|call| call.program == program, false, &mut out);
        for call in self.calls.iter_mut().filter(|c| c.program == program) {
            call.dropped = true;
        }
        out.push(DeskOutput::Close(program));
        out
    }

    /// A program sent a line.
    #[must_use = "the host carries the outputs out"]
    pub fn receive(&mut self, program: ProgramId, line: &str) -> Vec<DeskOutput> {
        // After the access was turned off, lines can still be on their way.
        if line.trim().is_empty() || !self.programs.iter().any(|p| p.id == program) {
            return Vec::new();
        }
        let (name, method, values) = match protocol::read(line) {
            Message::Wrong(answer) => return vec![DeskOutput::Send(program, answer)],
            Message::Note(method, values) => {
                let mut out = Vec::new();
                if method == "notifications/cancelled" {
                    self.cancel(program, &values["requestId"], &mut out);
                }
                return out;
            }
            Message::Request(name, method, values) => (name, method, values),
        };
        let answer = match method.as_str() {
            "initialize" => {
                // The first name stays, so that a program is no other one while a person decides.
                let mut all = self.programs.iter_mut();
                if let Some(known) = all.find(|p| p.id == program && !p.settled) {
                    known.name = short(protocol::introduced(&values));
                    known.settled = true;
                }
                protocol::welcome(&name, &values, [&self.title, &self.version])
            }
            "ping" => protocol::pong(&name),
            "tools/list" => protocol::list(&name, &self.offer, self.reach),
            "tools/call" => return self.call(program, name, &values),
            _ => protocol::unknown(&name),
        };
        vec![DeskOutput::Send(program, answer)]
    }

    fn call(
        &mut self,
        program: ProgramId,
        name: Name,
        values: &serde_json::Value,
    ) -> Vec<DeskOutput> {
        let send = |line| vec![DeskOutput::Send(program, line)];
        for known in self.programs.iter_mut().filter(|p| p.id == program) {
            known.settled = true;
        }
        let own = self.calls.iter().filter(|c| c.program == program);
        if own.clone().any(|c| !c.dropped && c.name == name) {
            return send(protocol::repeated(&name));
        }
        // What a program left behind still runs, so a new connection gives it no more room.
        if own.count() >= CALLS || self.calls.len() >= PROGRAMS * CALLS {
            return send(protocol::closed(
                &name,
                "too many commands are not answered yet",
            ));
        }
        let ticket = Ticket(self.tickets + 1);
        let action = match protocol::call(&name, values, ticket.0.to_string()) {
            Ok(action) => action,
            Err(line) => return send(line),
        };
        self.tickets += 1;
        let command = self.offer.find(&action.kind);
        let known = command.map(|c| (c.spec.title().to_owned(), c.effect));
        let title = known.as_ref().map(|(title, _)| title.clone());
        let checked = self.offer.catalog.check(&[action]);
        let (list, effect) = match (checked, known) {
            (_, Some((_, effect))) if !self.reach.allows(effect) => {
                self.note(ticket, program, title, CommandOutcome::Refused, None);
                return send(protocol::not_open(&name));
            }
            (Ok(list), Some((_, effect))) => (list, effect),
            (Err(refusal), _) => {
                self.note(ticket, program, title, CommandOutcome::Refused, None);
                return send(protocol::refused(&name, &refusal));
            }
            // The catalog has the same commands, so it refuses what is unknown.
            (Ok(_), None) => return send(protocol::not_open(&name)),
        };
        let mut out = Vec::new();
        let asks = effect == CommandEffect::Asks;
        let outcome = if asks {
            CommandOutcome::Waiting
        } else {
            CommandOutcome::Running
        };
        self.note(ticket, program, title, outcome, Some(effect));
        if !asks {
            out.extend(list.actions().iter().map(|action| {
                let action = action.clone();
                DeskOutput::Run(CommandCall {
                    ticket,
                    program,
                    action,
                })
            }));
        }
        self.calls.push(Call {
            ticket,
            program,
            name,
            waits: asks.then_some(list),
            dropped: false,
        });
        out
    }

    /// The application has done a command, or says why not. A ticket that is not open changes nothing.
    #[must_use = "the host carries the outputs out"]
    pub fn finish(
        &mut self,
        ticket: Ticket,
        answer: Result<CommandAnswer, String>,
    ) -> Vec<DeskOutput> {
        let runs = |c: &Call| c.ticket == ticket && c.waits.is_none();
        let Some(at) = self.calls.iter().position(runs) else {
            return Vec::new();
        };
        let call = self.calls.remove(at);
        let outcome = if answer.is_ok() {
            CommandOutcome::Done
        } else {
            CommandOutcome::Failed
        };
        self.mark(ticket, outcome);
        if call.dropped {
            return Vec::new();
        }
        let line = protocol::answer(&call.name, &answer);
        vec![DeskOutput::Send(call.program, line)]
    }

    /// A person approved this action. It has to be the one that the desk asked for, unchanged; any other
    /// changes nothing.
    #[must_use = "the host carries the outputs out"]
    pub fn approve(&mut self, action: &CheckedAction) -> Vec<DeskOutput> {
        let asked = |c: &Call| {
            c.waits
                .as_ref()
                .is_some_and(|l| l.actions().contains(action))
        };
        let Some(call) = self.asked().filter(|c| asked(c)) else {
            return Vec::new();
        };
        call.waits = None;
        let (ticket, program) = (call.ticket, call.program);
        self.asking = false;
        // From now on it is a change, which others cannot push out, and it is the newest one.
        let title = Some(action.title().to_owned());
        self.records.retain(|r| r.number != ticket.0);
        let (running, effect) = (CommandOutcome::Running, CommandEffect::Changes);
        self.note(ticket, program, title, running, Some(effect));
        vec![DeskOutput::Run(CommandCall {
            ticket,
            program,
            action: action.clone(),
        })]
    }

    /// A person said no to the action with this identity.
    #[must_use = "the host carries the outputs out"]
    pub fn reject(&mut self, action: &Id) -> Vec<DeskOutput> {
        let asked = |c: &Call| {
            let mut all = c.waits.iter().flat_map(|l| l.actions());
            all.any(|a| a.id() == action)
        };
        let Some(ticket) = self.asked().filter(|c| asked(c)).map(|c| c.ticket) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        self.asking = false;
        self.end(
            ticket,
            CommandOutcome::Rejected,
            protocol::rejected,
            &mut out,
        );
        out
    }

    /// The call that a person has before them.
    fn asked(&mut self) -> Option<&mut Call> {
        if !self.asking {
            return None;
        }
        self.calls.iter_mut().find(|c| c.waits.is_some())
    }

    /// Takes back what waits for a person.
    fn withdraw(
        &mut self,
        which: impl Fn(&Call) -> bool,
        answers: bool,
        out: &mut Vec<DeskOutput>,
    ) {
        if self.asked().is_some_and(|c| which(c)) {
            self.asking = false;
            out.push(DeskOutput::Withdraw);
        }
        let waiting = self.calls.iter().filter(|c| c.waits.is_some() && which(c));
        let tickets: Vec<Ticket> = waiting.map(|c| c.ticket).collect();
        for ticket in tickets {
            let mut answer = Vec::new();
            self.end(
                ticket,
                CommandOutcome::Withdrawn,
                protocol::withdrawn,
                &mut answer,
            );
            if answers {
                out.append(&mut answer);
            }
        }
    }

    fn cancel(&mut self, program: ProgramId, name: &Name, out: &mut Vec<DeskOutput>) {
        self.withdraw(|c| c.program == program && c.name == *name, false, out);
        let mut own = self.calls.iter_mut();
        // What runs already cannot be stopped; only its answer is not wanted.
        if let Some(call) = own.find(|c| c.program == program && c.name == *name) {
            call.dropped = true;
        }
    }

    fn end(
        &mut self,
        ticket: Ticket,
        outcome: CommandOutcome,
        line: fn(&Name) -> String,
        out: &mut Vec<DeskOutput>,
    ) {
        let Some(at) = self.calls.iter().position(|c| c.ticket == ticket) else {
            return;
        };
        let call = self.calls.remove(at);
        self.mark(ticket, outcome);
        out.push(DeskOutput::Send(call.program, line(&call.name)));
    }

    fn note(
        &mut self,
        ticket: Ticket,
        program: ProgramId,
        title: Option<String>,
        outcome: CommandOutcome,
        effect: Option<CommandEffect>,
    ) {
        let known = self.programs.iter().find(|p| p.id == program);
        let acts = outcome != CommandOutcome::Refused && effect == Some(CommandEffect::Changes);
        self.records.push_back(CommandRecord {
            number: ticket.0,
            program: known.map(|p| p.name.clone()).unwrap_or_default(),
            title,
            outcome,
            acts,
        });
        // What changed nothing has a part of its own, so that it cannot push out a change.
        let same = self.records.iter().filter(|r| r.acts == acts).count();
        if same > RECORDS / 2 {
            let oldest = self.records.iter().position(|r| r.acts == acts);
            oldest.and_then(|at| self.records.remove(at));
        }
    }

    fn mark(&mut self, ticket: Ticket, outcome: CommandOutcome) {
        if let Some(record) = self.records.iter_mut().find(|r| r.number == ticket.0) {
            record.outcome = outcome;
        }
    }
}
