//! The desk as programs and the host use it (`host-commands@v1`).

#![allow(clippy::unwrap_used)]

use serde_json::{Value, json};

use super::*;
use crate::model::base::Id;
use crate::model::form::{
    ActionField, ActionFieldKind, ActionList, ActionValue, CheckedAction, ChoiceOption,
};

const ONE: ProgramId = ProgramId(1);
const TWO: ProgramId = ProgramId(2);

fn option(id: &str, label: &str) -> ChoiceOption {
    ChoiceOption {
        id: Id::new(id),
        label: label.into(),
    }
}

fn commands() -> Vec<RemoteCommand> {
    let text =
        |id: &str, label: &str| ActionField::new(id, label, ActionFieldKind::Text { max: 20 });
    let rooms = vec![option("blue", "Blue room"), option("red", "Red room")];
    let hour = ActionFieldKind::Whole { min: 0, max: 23 };
    vec![
        RemoteCommand::new(
            ActionSpec::new("list", "List appointments"),
            CommandEffect::Reads,
            "",
        ),
        RemoteCommand::new(
            ActionSpec::new("move", "Move an appointment")
                .field(text("id", "Appointment"))
                .field(ActionField::new("hour", "Hour", hour))
                .field(ActionField::new("room", "Room", ActionFieldKind::Choice(rooms)).optional())
                .field(ActionField::new("tell", "Tell others", ActionFieldKind::Flag).optional()),
            CommandEffect::Changes,
            "Keeps its length.",
        ),
        RemoteCommand::new(
            ActionSpec::new("delete", "Delete an appointment").field(text("id", "Appointment")),
            CommandEffect::Asks,
            "",
        ),
    ]
}

fn desk(reach: CommandReach) -> CommandDesk {
    let mut desk = CommandDesk::new("Diary", "1.0", commands()).unwrap();
    assert!(desk.set_reach(reach).is_empty());
    if reach != CommandReach::Off {
        assert!(desk.join(ONE).is_empty());
    }
    desk
}

fn ask(method: &str, id: u64, params: &Value) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }).to_string()
}

fn call(id: u64, name: &str, arguments: &Value) -> String {
    ask(
        "tools/call",
        id,
        &json!({ "name": name, "arguments": arguments }),
    )
}

/// The only answer.
fn answer(out: &[DeskOutput]) -> Value {
    match out {
        [DeskOutput::Send(_, line)] => {
            assert!(!line.contains('\n'));
            serde_json::from_str(line).unwrap()
        }
        other => panic!("{other:?}"),
    }
}

fn run(out: &[DeskOutput]) -> CommandCall {
    match out {
        [DeskOutput::Run(call)] => call.clone(),
        other => panic!("{other:?}"),
    }
}

fn asked(out: &[DeskOutput]) -> ActionList {
    match out {
        [DeskOutput::Ask(_, list)] => list.clone(),
        other => panic!("{other:?}"),
    }
}

fn only(list: &ActionList) -> CheckedAction {
    assert_eq!(list.actions().len(), 1);
    list.actions()[0].clone()
}

/// A command that waits, as a person reads it after they asked for it.
fn read(desk: &mut CommandDesk, out: &[DeskOutput]) -> ActionList {
    assert!(out.is_empty(), "nothing comes unasked: {out:?}");
    asked(&desk.show_next())
}

fn outcomes(desk: &CommandDesk) -> Vec<CommandOutcome> {
    desk.records().map(CommandRecord::outcome).collect()
}

#[test]
fn hcm_001_the_desk_is_off_until_a_person_turns_it_on() {
    let mut desk = CommandDesk::new("Diary", "1.0", commands()).unwrap();
    assert_eq!(desk.reach(), CommandReach::Off);
    let out = desk.join(ONE);
    assert!(matches!(
        &out[..],
        [DeskOutput::Send(ONE, _), DeskOutput::Close(ONE)]
    ));
    assert!(desk.receive(ONE, &call(1, "list", &json!({}))).is_empty());
    assert!(desk.programs().is_empty() && desk.records().next().is_none());
}

#[test]
fn hcm_002_a_reach_opens_only_its_commands() {
    let mut desk = desk(CommandReach::Read);
    let list = answer(&desk.receive(ONE, &ask("tools/list", 1, &json!({}))));
    let tools = list["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 1);
    assert_eq!(tools[0]["name"], "list");
    let moved = json!({ "id": "a", "hour": 3 });
    let refused = answer(&desk.receive(ONE, &call(2, "move", &moved)));
    assert_eq!(refused["result"]["isError"], true);
    assert_eq!(refused["result"]["structuredContent"]["code"], "not_open");
    let told = desk.set_reach(CommandReach::Change);
    assert_eq!(answer(&told)["method"], "notifications/tools/list_changed");
    run(&desk.receive(ONE, &call(3, "move", &moved)));
}

#[test]
fn hcm_010_the_list_describes_each_value() {
    let mut desk = desk(CommandReach::Change);
    let list = answer(&desk.receive(ONE, &ask("tools/list", 1, &json!({}))));
    let tools = list["result"]["tools"].as_array().unwrap();
    let moves = &tools[1];
    assert_eq!(moves["title"], "Move an appointment");
    assert_eq!(moves["description"], "Keeps its length.");
    let schema = &moves["inputSchema"];
    assert_eq!(schema["required"], json!(["id", "hour"]));
    assert_eq!(schema["additionalProperties"], false);
    assert_eq!(schema["properties"]["id"]["maxLength"], 20);
    assert_eq!(schema["properties"]["hour"]["maximum"], 23);
    assert_eq!(schema["properties"]["room"]["oneOf"][1]["const"], "red");
    assert_eq!(tools[0]["annotations"]["readOnlyHint"], true);
    assert_eq!(tools[2]["annotations"]["destructiveHint"], true);
}

#[test]
fn hcm_011_a_program_introduces_itself() {
    let mut desk = desk(CommandReach::Read);
    let hello = json!({
        "protocolVersion": "2025-03-26",
        "clientInfo": { "name": format!("  Plan\u{202e}ner\n{}", "x".repeat(100)) },
    });
    let said = answer(&desk.receive(ONE, &ask("initialize", 1, &hello)));
    assert_eq!(said["result"]["protocolVersion"], "2025-03-26");
    assert_eq!(said["result"]["serverInfo"]["name"], "Diary");
    let name = desk.programs()[0].name();
    assert!(
        name.starts_with("Plannerx") && name.chars().count() <= 60,
        "{name}"
    );
    let old = answer(&desk.receive(
        ONE,
        &ask("initialize", 2, &json!({ "protocolVersion": "1" })),
    ));
    assert_eq!(old["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(
        answer(&desk.receive(ONE, &ask("ping", 3, &json!({}))))["result"],
        json!({})
    );
}

#[test]
fn hcm_012_what_is_no_message_gets_an_error() {
    let mut desk = desk(CommandReach::Change);
    let code = |desk: &mut CommandDesk, line: &str| {
        answer(&desk.receive(ONE, line))["error"]["code"]
            .as_i64()
            .unwrap()
    };
    assert_eq!(code(&mut desk, "no json"), -32_700);
    assert_eq!(code(&mut desk, &"[".repeat(100_000)), -32_700);
    assert_eq!(code(&mut desk, "[]"), -32_600);
    assert_eq!(code(&mut desk, r#"{"id":1,"method":"ping"}"#), -32_600);
    assert_eq!(
        code(&mut desk, r#"{"jsonrpc":"2.0","id":{},"method":"ping"}"#),
        -32_600
    );
    assert_eq!(code(&mut desk, &ask("tools/open", 1, &json!({}))), -32_601);
    assert_eq!(code(&mut desk, &ask("tools/call", 1, &json!([]))), -32_602);
    assert_eq!(
        code(
            &mut desk,
            &ask("tools/call", 1, &json!({"name": "list", "arguments": 3}))
        ),
        -32_602
    );
    assert_eq!(
        code(&mut desk, &" ".repeat(MESSAGE_BYTES).replacen(' ', "x", 1)),
        -32_700
    );
    assert_eq!(code(&mut desk, &"1".repeat(MESSAGE_BYTES + 1)), -32_600);
    assert!(
        desk.receive(
            ONE,
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#
        )
        .is_empty()
    );
    assert!(desk.receive(ONE, "  ").is_empty());
}

#[test]
fn hcm_020_the_host_gets_checked_values_and_its_answer_goes_back() {
    let mut desk = desk(CommandReach::Change);
    let values = json!({ "id": "a", "hour": 9, "room": "red", "tell": true });
    let call_ = run(&desk.receive(ONE, &call(7, "move", &values)));
    assert_eq!(call_.action.text("id"), Some("a"));
    assert_eq!(call_.action.value("hour"), Some(&ActionValue::Whole(9)));
    assert_eq!(call_.action.value("tell"), Some(&ActionValue::Flag(true)));
    assert_eq!(outcomes(&desk), [CommandOutcome::Running]);
    let done = CommandAnswer::new("Moved to 9.")
        .value("hour", ProposedValue::Whole(9))
        .value("other", ProposedValue::Other);
    let said = answer(&desk.finish(call_.ticket, Ok(done)));
    assert_eq!(said["id"], 7);
    assert_eq!(said["result"]["content"][0]["text"], "Moved to 9.");
    assert_eq!(said["result"]["structuredContent"], json!({ "hour": 9 }));
    assert_eq!(outcomes(&desk), [CommandOutcome::Done]);
    assert!(desk.finish(call_.ticket, Err("twice".into())).is_empty());
}

#[test]
fn hcm_021_a_wrong_value_never_reaches_the_host() {
    let mut desk = desk(CommandReach::Change);
    for (name, values, field) in [
        ("format_disk", json!({}), None),
        ("move", json!({ "id": "a" }), Some("hour")),
        ("move", json!({ "id": "a", "hour": 24 }), Some("hour")),
        ("move", json!({ "id": "a", "hour": 1.5 }), Some("hour")),
        (
            "move",
            json!({ "id": "a", "hour": 1, "room": "green" }),
            Some("room"),
        ),
        ("move", json!({ "id": "a", "hour": 1, "more": [1] }), None),
        (
            "move",
            json!({ "id": "x".repeat(21), "hour": 1 }),
            Some("id"),
        ),
    ] {
        let said = answer(&desk.receive(ONE, &call(1, name, &values)));
        assert_eq!(said["result"]["isError"], true, "{name} {values}");
        let told = &said["result"]["structuredContent"];
        assert!(told["code"].is_string());
        assert_eq!(told["field"].as_str(), field, "{name} {values}");
    }
    assert!(
        outcomes(&desk)
            .iter()
            .all(|o| *o == CommandOutcome::Refused)
    );
}

#[test]
fn hcm_022_a_failure_and_a_long_answer_are_told() {
    let mut desk = desk(CommandReach::Read);
    let first = run(&desk.receive(ONE, &call(1, "list", &json!({}))));
    let said = answer(&desk.finish(first.ticket, Err("The diary is locked.".into())));
    assert_eq!(said["result"]["structuredContent"]["code"], "failed");
    let second = run(&desk.receive(ONE, &call(2, "list", &json!({}))));
    let long = CommandAnswer::new("x".repeat(ANSWER_BYTES + 1));
    let said = answer(&desk.finish(second.ticket, Ok(long)));
    assert_eq!(
        said["result"]["structuredContent"]["code"],
        "answer_too_long"
    );
}

#[test]
fn hcm_030_only_a_person_lets_such_a_command_run() {
    let mut desk = desk(CommandReach::Change);
    let out = desk.receive(ONE, &call(1, "delete", &json!({ "id": "a" })));
    assert_eq!(desk.waiting(), 1);
    let list = read(&mut desk, &out);
    assert_eq!(desk.asking().map(Program::id), Some(ONE));
    assert_eq!(outcomes(&desk), [CommandOutcome::Waiting]);
    // Nothing that a program can send approves it, and the host cannot finish it before.
    for method in ["approve", "tools/approve", "notifications/approved"] {
        let out = desk.receive(
            ONE,
            &ask(method, 2, &json!({ "id": only(&list).id().as_str() })),
        );
        assert_eq!(answer(&out)["error"]["code"], -32_601);
    }
    let other = desk_action("b");
    assert!(desk.approve(&other).is_empty(), "another action");
    let call_ = run(&desk.approve(&only(&list)));
    assert_eq!(call_.action, only(&list));
    assert!(desk.approve(&only(&list)).is_empty(), "twice");
    assert_eq!(
        answer(&desk.finish(call_.ticket, Ok(CommandAnswer::new("Gone."))))["id"],
        1
    );
}

/// The same command with another value, under the same identity.
fn desk_action(id: &str) -> CheckedAction {
    let mut other = desk(CommandReach::Change);
    let out = other.receive(ONE, &call(1, "delete", &json!({ "id": id })));
    only(&read(&mut other, &out))
}

#[test]
fn hcm_031_questions_come_one_after_the_other() {
    let mut desk = desk(CommandReach::Change);
    assert!(desk.join(TWO).is_empty());
    let out = desk.receive(ONE, &call(1, "delete", &json!({ "id": "a" })));
    let first = read(&mut desk, &out);
    assert!(
        desk.receive(TWO, &call(1, "delete", &json!({ "id": "b" })))
            .is_empty()
    );
    assert!(desk.show_next().is_empty(), "one at a time");
    let out = desk.reject(only(&first).id());
    assert_eq!(
        answer(&out)["result"]["structuredContent"]["code"],
        "rejected"
    );
    // The second one waits until the person wants it: a second press reaches nothing.
    assert_eq!((desk.waiting(), desk.asking()), (1, None));
    assert!(desk.approve(&only(&first)).is_empty());
    assert!(desk.reject(only(&first).id()).is_empty());
    let second = asked(&desk.show_next());
    assert_eq!(only(&second).text("id"), Some("b"));
    assert!(desk.reject(&Id::new("99")).is_empty());
    assert_eq!(
        outcomes(&desk),
        [CommandOutcome::Waiting, CommandOutcome::Rejected]
    );
}

#[test]
fn hcm_032_a_question_is_taken_back() {
    let mut desk = desk(CommandReach::Change);
    assert!(desk.join(TWO).is_empty());
    let _ = desk.receive(ONE, &call(1, "delete", &json!({ "id": "a" })));
    let _ = desk.receive(TWO, &call(1, "delete", &json!({ "id": "b" })));
    let note = json!({ "jsonrpc": "2.0", "method": "notifications/cancelled",
        "params": { "requestId": 1 } });
    assert_eq!(only(&asked(&desk.show_next())).text("id"), Some("a"));
    // The program takes its own back, not that of the other, which does not take its place.
    let out = desk.receive(ONE, &note.to_string());
    assert_eq!(out, [DeskOutput::Withdraw]);
    assert_eq!(only(&asked(&desk.show_next())).text("id"), Some("b"));
    // Less reach takes the rest back and says so.
    let out = desk.set_reach(CommandReach::Read);
    assert_eq!(out[0], DeskOutput::Withdraw);
    let DeskOutput::Send(TWO, line) = &out[1] else {
        panic!("{out:?}")
    };
    assert!(line.contains("withdrawn"));
    assert_eq!(outcomes(&desk), [CommandOutcome::Withdrawn; 2]);
}

#[test]
fn hcm_033_off_ends_everything() {
    let mut desk = desk(CommandReach::Change);
    let running = run(&desk.receive(ONE, &call(1, "list", &json!({}))));
    let _ = desk.receive(ONE, &call(2, "delete", &json!({ "id": "a" })));
    let _ = desk.show_next();
    let out = desk.set_reach(CommandReach::Off);
    assert_eq!(out.first(), Some(&DeskOutput::Withdraw));
    assert_eq!(out.last(), Some(&DeskOutput::Close(ONE)));
    assert!(desk.programs().is_empty());
    // What ran already is finished, but nobody gets its answer.
    assert!(
        desk.finish(running.ticket, Ok(CommandAnswer::default()))
            .is_empty()
    );
    assert_eq!(
        outcomes(&desk),
        [CommandOutcome::Withdrawn, CommandOutcome::Done]
    );
    assert!(desk.receive(ONE, &call(3, "list", &json!({}))).is_empty());
}

#[test]
fn hcm_034_a_program_leaves() {
    let mut desk = desk(CommandReach::Change);
    let _ = desk.receive(ONE, &call(1, "delete", &json!({ "id": "a" })));
    let _ = desk.show_next();
    assert_eq!(
        desk.leave(ONE),
        [DeskOutput::Withdraw, DeskOutput::Close(ONE)]
    );
    assert!(desk.leave(ONE).is_empty());
    assert_eq!(outcomes(&desk), [CommandOutcome::Withdrawn]);
}

#[test]
fn hcm_040_the_limits_hold() {
    let mut desk = desk(CommandReach::Read);
    for number in 0..CALLS as u64 {
        run(&desk.receive(ONE, &call(number, "list", &json!({}))));
    }
    let full = answer(&desk.receive(ONE, &call(99, "list", &json!({}))));
    assert_eq!(full["error"]["code"], -32_000);
    let twice = answer(&desk.receive(ONE, &call(0, "list", &json!({}))));
    assert_eq!(twice["error"]["code"], -32_600);
    for number in 2..=PROGRAMS as u64 {
        assert!(desk.join(ProgramId(number)).is_empty());
    }
    assert_eq!(
        desk.join(ProgramId(99)).last(),
        Some(&DeskOutput::Close(ProgramId(99)))
    );
    for number in 0..200 {
        let _ = desk.receive(TWO, &call(number, "unknown", &json!({})));
    }
    assert_eq!(desk.records().count(), RECORDS / 2);
}

#[test]
fn hcm_042_nothing_hides_what_a_program_changed() {
    let mut desk = desk(CommandReach::Change);
    let moved = json!({ "id": "a", "hour": 3 });
    let change = run(&desk.receive(ONE, &call(1, "move", &moved)));
    let _ = desk.finish(change.ticket, Ok(CommandAnswer::default()));
    for number in 2..200 {
        let name = if number % 2 == 0 { "unknown" } else { "list" };
        for output in desk.receive(ONE, &call(number, name, &json!({}))) {
            if let DeskOutput::Run(call) = output {
                let _ = desk.finish(call.ticket, Ok(CommandAnswer::default()));
            }
        }
    }
    let oldest = desk.records().last().unwrap();
    assert_eq!(oldest.title(), Some("Move an appointment"));
    assert_eq!(oldest.outcome(), CommandOutcome::Done);
}

#[test]
fn hcm_011_a_program_keeps_its_first_name() {
    let mut desk = desk(CommandReach::Change);
    for name in ["Planner", "System"] {
        let hello = json!({ "clientInfo": { "name": name } });
        let _ = desk.receive(ONE, &ask("initialize", 1, &hello));
        assert_eq!(desk.programs()[0].name(), "Planner");
    }
}

#[test]
fn hcm_040_a_program_that_comes_back_gets_no_more_room() {
    let mut desk = desk(CommandReach::Read);
    let mut runs = 0;
    for number in 10..100 {
        let program = ProgramId(number);
        let _ = desk.join(program);
        for id in 0..CALLS as u64 {
            let out = desk.receive(program, &call(id, "list", &json!({})));
            runs += usize::from(matches!(&out[..], [DeskOutput::Run(_)]));
        }
        let _ = desk.leave(program);
    }
    assert_eq!(runs, PROGRAMS * CALLS);
}

#[test]
fn hcm_041_the_debug_output_tells_no_secrets() {
    let mut desk = desk(CommandReach::Change);
    let out = desk.receive(ONE, &call(1, "delete", &json!({ "id": "secret" })));
    assert!(!format!("{out:?} {desk:?}").contains("secret"));
}

#[test]
fn hcm_004_a_wrong_name_of_a_command_is_refused() {
    for name in ["", "two words", "ä", "a/b", &"x".repeat(65)] {
        let spec = ActionSpec::new(name, "Some command");
        let command = RemoteCommand::new(spec, CommandEffect::Reads, "");
        assert!(
            CommandDesk::new("Diary", "1", vec![command]).is_err(),
            "{name}"
        );
    }
    let twice = [commands(), commands()].concat();
    assert!(CommandDesk::new("Diary", "1", twice).is_err());
}

#[test]
fn hcm_042_questions_taken_back_hide_nothing() {
    let mut desk = desk(CommandReach::Change);
    let _ = desk.receive(ONE, &call(1, "delete", &json!({ "id": "a" })));
    let list = asked(&desk.show_next());
    let call_ = run(&desk.approve(&only(&list)));
    let _ = desk.finish(call_.ticket, Ok(CommandAnswer::default()));
    for number in 2..100 {
        let _ = desk.receive(TWO, &call(number, "delete", &json!({ "id": "b" })));
        let _ = desk.receive(ONE, &call(number, "delete", &json!({ "id": "b" })));
        let note =
            json!({ "method": "notifications/cancelled", "params": { "requestId": number } });
        let _ = desk.receive(ONE, &note.to_string());
    }
    let oldest = desk.records().last().unwrap();
    assert_eq!(oldest.outcome(), CommandOutcome::Done);
    assert_eq!(oldest.title(), Some("Delete an appointment"));
}

#[test]
fn hcm_011_a_program_without_a_name_gets_none_later() {
    let mut desk = desk(CommandReach::Change);
    let _ = desk.receive(ONE, &call(1, "delete", &json!({ "id": "a" })));
    let hello = json!({ "clientInfo": { "name": "System" } });
    let _ = desk.receive(ONE, &ask("initialize", 2, &hello));
    let _ = desk.show_next();
    assert_eq!(desk.asking().map(Program::name), Some(""));
}
