//! What the stories show.

use rune::{El, col};
use rune_kit::Kit;

use super::{CommandPanel, CommandSign};
use crate::model::command::{
    CommandAnswer, CommandDesk, CommandEffect, CommandReach, DeskOutput, ProgramId, RemoteCommand,
};
use crate::model::form::{ActionField, ActionFieldKind, ActionSpec};

const WIDTH: f32 = 520.0;

fn desk(reach: CommandReach) -> Option<CommandDesk> {
    let words =
        |id: &str, label: &str| ActionField::new(id, label, ActionFieldKind::Text { max: 40 });
    let commands = vec![
        RemoteCommand::new(
            ActionSpec::new("list", "List appointments"),
            CommandEffect::Reads,
            "All appointments of a day.",
        ),
        RemoteCommand::new(
            ActionSpec::new("move", "Move an appointment").field(words("day", "Day")),
            CommandEffect::Changes,
            "",
        ),
        RemoteCommand::new(
            ActionSpec::new("delete", "Delete an appointment").field(words("title", "Title")),
            CommandEffect::Asks,
            "",
        ),
    ];
    let mut desk = CommandDesk::new("Calendar", "1.0", commands).ok()?;
    let _ = desk.set_reach(reach);
    if reach == CommandReach::Off {
        return Some(desk);
    }
    let program = ProgramId(1);
    let _ = desk.join(program);
    for line in [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"clientInfo":{"name":"Planner"}}}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"list"}}"#,
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"delete","arguments":{"title":"Lunch"}}}"#,
    ] {
        for output in desk.receive(program, line) {
            if let DeskOutput::Run(call) = output {
                let _ = desk.finish(call.ticket, Ok(CommandAnswer::new("None")));
            }
        }
    }
    Some(desk)
}

fn panel(kit: &Kit, reach: CommandReach) -> El {
    let desk = desk(reach);
    let panel = desk
        .as_ref()
        .map(|desk| CommandPanel::<()>::new("commands", desk).build(kit));
    col().w(WIDTH).children(panel)
}

/// The access is on, one program is connected and has sent two commands.
pub(in crate::view) fn story_open(kit: &Kit) -> El {
    panel(kit, CommandReach::Change)
}

/// The access is off.
pub(in crate::view) fn story_shut(kit: &Kit) -> El {
    panel(kit, CommandReach::Off)
}

/// The line of a window.
pub(in crate::view) fn story_sign(kit: &Kit) -> El {
    let desk = desk(CommandReach::Change);
    let sign = desk
        .as_ref()
        .map(|desk| CommandSign::new("sign", desk).idle().build(kit));
    col().w(WIDTH).children(sign)
}
