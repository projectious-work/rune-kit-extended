//! Commands from other programs on the page `approvals`: a small calendar, the switch for its access
//! and buttons that send what a program would send. The gallery opens no door for programs.

use rune::{El, col};
use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::command::{
    CommandAnswer, CommandCall, CommandDesk, CommandEffect, CommandReach, DeskOutput, ProgramId,
    RemoteCommand,
};
use rune_kit_extended::model::form::{
    ActionField, ActionFieldKind, ActionSpec, ActionValue, ProposedValue,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::commands::{CommandEvent, CommandPanel, CommandSign};
use rune_kit_extended::view::patterns::{ActionApproval, ApprovalState};

use super::patterns::{button, buttons, note, section, words};
use super::{Gallery, space};

const PROGRAM: ProgramId = ProgramId(1);
const HELLO: &str = r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-06-18","clientInfo":{"name":"Travel planner"}}}"#;
/// What the buttons send: the key, the label, the command and its values.
const MESSAGES: [(&str, &str, &str, &str); 4] = [
    ("list", "Ask for the list", "list_appointments", "{}"),
    (
        "move",
        "Move Lunch to 14",
        "move_appointment",
        r#"{"title":"Lunch","hour":14}"#,
    ),
    (
        "delete",
        "Delete Lunch",
        "delete_appointment",
        r#"{"title":"Lunch"}"#,
    ),
    (
        "wrong",
        "Move Lunch to 99",
        "move_appointment",
        r#"{"title":"Lunch","hour":99}"#,
    ),
];

/// The state of the example.
pub struct Programs {
    desk: Option<CommandDesk>,
    approval: ApprovalState,
    /// The appointments: the title and the hour.
    day: Vec<(String, i64)>,
    sent: u64,
    said: String,
}

fn commands() -> Result<CommandDesk, ModelError> {
    let title = || ActionField::new("title", "Appointment", ActionFieldKind::Text { max: 60 });
    let hour = ActionFieldKind::Whole { min: 0, max: 23 };
    let commands = vec![
        RemoteCommand::new(
            ActionSpec::new("list_appointments", "List appointments"),
            CommandEffect::Reads,
            "",
        ),
        RemoteCommand::new(
            ActionSpec::new("move_appointment", "Move an appointment")
                .field(title())
                .field(ActionField::new("hour", "Hour", hour)),
            CommandEffect::Changes,
            "The day stays the same.",
        ),
        RemoteCommand::new(
            ActionSpec::new("delete_appointment", "Delete an appointment").field(title()),
            CommandEffect::Asks,
            "",
        ),
    ];
    CommandDesk::new("Gallery", "1.0", commands)
}

impl Programs {
    pub fn new() -> Programs {
        let day = [("Review", 9), ("Lunch", 12), ("Call with Ada", 15)];
        Programs {
            desk: commands().ok(),
            approval: ApprovalState::new("programs/approval"),
            day: day.map(|(title, hour)| (title.to_owned(), hour)).into(),
            sent: 0,
            said: "No answer yet".into(),
        }
    }

    /// Carries out what the desk wants.
    fn carry_out(&mut self, mut outputs: Vec<DeskOutput>) {
        outputs.reverse();
        while let Some(output) = outputs.pop() {
            let more = match output {
                DeskOutput::Send(_, line) => {
                    self.said = line;
                    Vec::new()
                }
                DeskOutput::Run(call) => {
                    let answer = self.run(&call);
                    let desk = self.desk.as_mut();
                    desk.map_or_else(Vec::new, |desk| desk.finish(call.ticket, answer))
                }
                DeskOutput::Ask(_, list) => {
                    let _ = self.approval.open(list);
                    Vec::new()
                }
                DeskOutput::Withdraw => {
                    self.approval.withdraw();
                    Vec::new()
                }
                // There is no connection to end.
                _ => Vec::new(),
            };
            outputs.extend(more.into_iter().rev());
        }
    }

    fn run(&mut self, call: &CommandCall) -> Result<CommandAnswer, String> {
        let title = call.action.text("title").unwrap_or_default();
        let found = self.day.iter().position(|(known, _)| known == title);
        let missing = || "There is no such appointment.".to_owned();
        match call.action.kind().as_str() {
            "move_appointment" => {
                let at = found.ok_or_else(missing)?;
                if let Some(ActionValue::Whole(hour)) = call.action.value("hour") {
                    self.day[at].1 = *hour;
                    self.day.sort_by_key(|(_, hour)| *hour);
                }
                Ok(CommandAnswer::new("Moved."))
            }
            "delete_appointment" => {
                self.day.remove(found.ok_or_else(missing)?);
                Ok(CommandAnswer::new("Deleted."))
            }
            _ => {
                let count = i64::try_from(self.day.len()).unwrap_or(i64::MAX);
                let answer = CommandAnswer::new(self.list());
                Ok(answer.value("count", ProposedValue::Whole(count)))
            }
        }
    }

    fn list(&self) -> String {
        let lines = self.day.iter();
        let lines: Vec<_> = lines
            .map(|(title, hour)| format!("{hour}:00 {title}"))
            .collect();
        lines.join("\n")
    }

    /// What a program would send.
    fn send(&mut self, at: usize) {
        let (Some(&(_, _, command, values)), Some(desk)) = (MESSAGES.get(at), &mut self.desk)
        else {
            return;
        };
        if desk.reach() == CommandReach::Off {
            self.said = "The access is off, so no program can connect".into();
            return;
        }
        self.sent += 1;
        let line = format!(
            r#"{{"jsonrpc":"2.0","id":{},"method":"tools/call","params":{{"name":"{command}","arguments":{values}}}}}"#,
            self.sent
        );
        let mut outputs = Vec::new();
        if desk.programs().is_empty() {
            outputs.extend(desk.join(PROGRAM));
            outputs.extend(desk.receive(PROGRAM, HELLO));
        }
        outputs.extend(desk.receive(PROGRAM, &line));
        if desk.waiting() > 0 {
            self.said = "The program waits until you have read its command".into();
        }
        self.carry_out(outputs);
    }

    fn event(&mut self, event: CommandEvent) {
        let Some(desk) = &mut self.desk else { return };
        let outputs = match event {
            CommandEvent::Reach(reach) => desk.set_reach(reach),
            CommandEvent::ShowNext => desk.show_next(),
            CommandEvent::End(program) => desk.leave(program),
            _ => Vec::new(),
        };
        self.carry_out(outputs);
    }
}

/// The example `programs`.
pub(super) fn view(state: &Gallery, k: &Kit) -> El {
    let programs = &state.patterns.programs;
    let Some(desk) = &programs.desk else {
        return note(k, "programs/none", "The commands are not valid");
    };
    let panel = CommandPanel::new("programs/panel", desk)
        .on_event(|s: &mut Gallery, event, _| s.patterns.programs.event(event));
    let send = MESSAGES.iter().enumerate().map(|(at, (id, label, _, _))| {
        button(k, &format!("programs/send/{id}"), label, move |s| {
            s.patterns.programs.send(at);
        })
    });
    let mut children = vec![
        words(
            k,
            "Scripts and agents on your device can use an application, if you let them. Turn the access on and send a command.",
        ),
        CommandSign::new("programs/sign", desk).build(k),
        section(
            k,
            vec![
                words(k, "What a program would send:"),
                buttons(k, send),
                note(k, "programs/said", &programs.said),
            ],
        ),
    ];
    // Below the panel, so that a second press after a decision meets no button.
    children.push(panel.build(k));
    if programs.approval.waiting().is_some() {
        let list = ActionApproval::new(&programs.approval).on_decide(
            |s: &mut Gallery| &mut s.patterns.programs.approval,
            |s, decision, _| {
                let programs = &mut s.patterns.programs;
                let Some(desk) = &mut programs.desk else {
                    return;
                };
                let mut outputs = Vec::new();
                for action in &decision.approved {
                    outputs.extend(desk.approve(action));
                }
                for id in &decision.rejected {
                    outputs.extend(desk.reject(id));
                }
                programs.carry_out(outputs);
            },
        );
        let who = desk.asking().map(|program| program.name());
        let who = who.filter(|name| !name.is_empty()).unwrap_or("A program");
        let who = format!("{who} asks for this:");
        children.push(section(
            k,
            vec![note(k, "programs/who", &who), list.build(k)],
        ));
    }
    children.push(section(
        k,
        vec![
            words(k, "The calendar of the application:"),
            note(k, "programs/day", &programs.list()),
        ],
    ));
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .items_start()
        .children(children)
}
