//! Commands from other programs (`host-commands@v1`): what the person sees and decides, without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "commands")]

use std::path::Path;

use rune_kit_extended::model::command::{
    CommandAnswer, CommandDesk, CommandEffect, CommandReach, DeskOutput, ProgramId, RemoteCommand,
};
use rune_kit_extended::model::form::{ActionField, ActionFieldKind, ActionSpec};
use rune_kit_extended::rune::image::encode_png_rgba8;
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::commands::{CommandEvent, CommandPanel, CommandSign};
use rune_kit_extended::view::messages::german;
use rune_kit_extended::view::patterns::{ActionApproval, ApprovalState};
use serde_json::Value;

const PROGRAM: ProgramId = ProgramId(7);

struct App {
    kit: Kit,
    desk: CommandDesk,
    approval: ApprovalState,
    sent: Vec<String>,
    closed: Vec<ProgramId>,
    deleted: Vec<String>,
    shown: usize,
}

impl App {
    fn carry_out(&mut self, outputs: Vec<DeskOutput>) {
        for output in outputs {
            match output {
                DeskOutput::Send(_, line) => self.sent.push(line),
                DeskOutput::Close(program) => self.closed.push(program),
                DeskOutput::Ask(_, list) => assert!(self.approval.open(list).is_some()),
                DeskOutput::Withdraw => assert!(self.approval.withdraw().is_some()),
                DeskOutput::Run(call) => {
                    let title = call.action.text("title").map(str::to_owned);
                    self.deleted.extend(title);
                    let more = self
                        .desk
                        .finish(call.ticket, Ok(CommandAnswer::new("Done")));
                    self.carry_out(more);
                }
                other => panic!("{other:?}"),
            }
        }
    }

    fn receive(&mut self, line: &str) {
        let outputs = self.desk.receive(PROGRAM, line);
        self.carry_out(outputs);
    }
}

fn app() -> App {
    let title = ActionField::new("title", "Title", ActionFieldKind::Text { max: 40 });
    let commands = vec![
        RemoteCommand::new(
            ActionSpec::new("list", "List tasks"),
            CommandEffect::Reads,
            "",
        ),
        RemoteCommand::new(
            ActionSpec::new("delete", "Delete a task").field(title),
            CommandEffect::Asks,
            "",
        ),
    ];
    App {
        kit: Kit::neutral(false),
        desk: CommandDesk::new("Tasks", "1.0", commands).unwrap(),
        approval: ApprovalState::new("approval"),
        sent: Vec::new(),
        closed: Vec::new(),
        deleted: Vec::new(),
        shown: 0,
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let panel = CommandPanel::new("panel", &app.desk).on_event(|a: &mut App, event, _| {
        let outputs = match event {
            CommandEvent::Reach(reach) => a.desk.set_reach(reach),
            CommandEvent::ShowNext => a.desk.show_next(),
            CommandEvent::End(program) => a.desk.leave(program),
            other => panic!("{other:?}"),
        };
        a.carry_out(outputs);
    });
    let approval = ActionApproval::new(&app.approval).on_decide(
        |a: &mut App| &mut a.approval,
        |a, decision, _| {
            for action in &decision.approved {
                let outputs = a.desk.approve(action);
                a.carry_out(outputs);
            }
            for id in &decision.rejected {
                let outputs = a.desk.reject(id);
                a.carry_out(outputs);
            }
        },
    );
    let sign = CommandSign::new("sign", &app.desk).on_open(|a: &mut App, _| a.shown += 1);
    col().fill(app.kit.c.bg_base).children([
        sign.build(&app.kit),
        panel.build(&app.kit),
        approval.build(&app.kit),
    ])
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..3 {
        rt.frame(1.0 / 60.0);
    }
}

fn run(app: App) -> Runtime<App> {
    let mut rt = Runtime::new(app, view, (560.0, 1_400.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

/// The names in the accessibility tree, with their roles.
fn names(rt: &mut Runtime<App>) -> Vec<String> {
    fn walk(value: &Value, out: &mut Vec<String>) {
        match value {
            Value::Object(map) => {
                if let (Some(role), Some(name)) = (map.get("role"), map.get("name")) {
                    let words = [role, name].map(|v| v.as_str().unwrap_or_default());
                    out.push(words.join(" "));
                }
                map.values().for_each(|v| walk(v, out));
            }
            Value::Array(all) => all.iter().for_each(|v| walk(v, out)),
            _ => {}
        }
    }
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    let mut out = Vec::new();
    walk(&tree, &mut out);
    out
}

fn says(rt: &mut Runtime<App>, name: &str) -> bool {
    let all = names(rt);
    let found = all.iter().any(|n| n == name);
    if !found {
        println!("{all:#?}");
    }
    found
}

const HELLO: &str =
    r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"clientInfo":{"name":"Planner"}}}"#;
const LIST: &str = r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"list"}}"#;
const DELETE: &str = r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"delete","arguments":{"title":"Bread"}}}"#;

/// The access is on, a program is there and has said its name.
fn connected() -> Runtime<App> {
    let mut app = app();
    let _ = app.desk.set_reach(CommandReach::Change);
    assert!(app.desk.join(PROGRAM).is_empty());
    app.receive(HELLO);
    run(app)
}

#[test]
fn hcm_070_the_switch_opens_the_access_in_steps() {
    let mut rt = run(app());
    assert!(says(&mut rt, "region Commands from other programs"));
    assert!(says(&mut rt, "list-item List tasks. Reads, closed"));
    assert!(says(&mut rt, "label No program can connect."));
    click(&mut rt, "panel/reach/read");
    assert_eq!(rt.state.desk.reach(), CommandReach::Read);
    assert!(says(&mut rt, "list-item List tasks. Reads, open"));
    assert!(says(
        &mut rt,
        "list-item Delete a task. Asks you each time, closed"
    ));
    assert!(says(&mut rt, "label No program is connected"));
    click(&mut rt, "panel/reach/change");
    assert!(says(
        &mut rt,
        "list-item Delete a task. Asks you each time, open"
    ));
    click(&mut rt, "panel/reach/off");
    assert_eq!(rt.state.desk.reach(), CommandReach::Off);
}

#[test]
fn hcm_070_the_person_ends_a_program() {
    let mut rt = connected();
    rt.state.receive(LIST);
    settle(&mut rt);
    assert!(says(&mut rt, "list-item List tasks. Planner: done"));
    click(&mut rt, "panel/programs/access/7/end");
    assert!(rt.state.desk.programs().is_empty());
    assert_eq!(rt.state.closed, [PROGRAM]);
}

#[test]
fn hcm_030_a_command_runs_after_the_yes_of_the_person() {
    let mut rt = connected();
    rt.state.receive(DELETE);
    settle(&mut rt);
    assert!(rt.state.deleted.is_empty());
    assert!(says(
        &mut rt,
        "list-item Delete a task. Planner: waits for you"
    ));
    assert!(
        rt.state.approval.waiting().is_none(),
        "nothing comes unasked"
    );
    click(&mut rt, "panel/next");
    click(&mut rt, "approval/1/approve");
    assert_eq!(rt.state.deleted, ["Bread"]);
    assert!(says(&mut rt, "list-item Delete a task. Planner: done"));
    rt.state.receive(&DELETE.replace(r#""id":2"#, r#""id":3"#));
    settle(&mut rt);
    click(&mut rt, "panel/next");
    click(&mut rt, "approval/2/reject");
    assert_eq!(rt.state.deleted, ["Bread"], "not again");
    assert!(rt.state.sent.last().unwrap().contains("rejected"));
}

/// A press approves nothing that the person has not opened.
#[test]
fn hcm_031_a_press_never_reaches_another_command() {
    let mut rt = connected();
    rt.state.receive(DELETE);
    let other = DELETE
        .replace(r#""id":2"#, r#""id":3"#)
        .replace("Bread", "Milk");
    rt.state.receive(&other);
    settle(&mut rt);
    assert!(says(&mut rt, "status Commands that wait for you: 2"));
    click(&mut rt, "panel/next");
    let (x, y) = rt.find("approval/1/approve").unwrap();
    for _ in 0..5 {
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(&mut rt);
    }
    assert_eq!(rt.state.deleted, ["Bread"]);
    assert_eq!(rt.state.desk.waiting(), 1);
}

#[test]
fn hcm_033_off_takes_the_question_away() {
    let mut rt = connected();
    rt.state.receive(DELETE);
    settle(&mut rt);
    click(&mut rt, "panel/next");
    assert!(rt.state.approval.waiting().is_some());
    click(&mut rt, "panel/reach/off");
    assert_eq!(rt.state.approval.waiting(), None);
    assert_eq!(rt.state.closed, [PROGRAM]);
    assert!(rt.state.deleted.is_empty());
}

#[test]
fn hcm_071_the_window_says_that_programs_are_there() {
    let mut rt = connected();
    assert!(says(
        &mut rt,
        "status Programs can read and change. Connected: Planner"
    ));
    click(&mut rt, "sign/show");
    assert_eq!(rt.state.shown, 1);
    click(&mut rt, "panel/reach/off");
    assert!(rt.find("sign/show").is_none());
    assert!(
        !names(&mut rt)
            .iter()
            .any(|n| n.starts_with("status Programs"))
    );
}

#[test]
fn hcm_072_it_works_with_the_keyboard_and_in_german() {
    let mut app = app();
    app.kit = german(Kit::neutral(true));
    let mut rt = run(app);
    assert!(says(&mut rt, "region Befehle anderer Programme"));
    for key in [Key::Tab, Key::Right] {
        rt.key(KeyEvent {
            key,
            mods: Mods::default(),
        });
        settle(&mut rt);
    }
    assert_eq!(rt.state.desk.reach(), CommandReach::Read);
    assert!(says(&mut rt, "list-item List tasks. Liest, offen"));
}

const SIZE: (u32, u32) = (1120, 1400);

fn picture(rt: &mut Runtime<App>) -> Vec<u8> {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let ground = rt.clear_color();
    let scene = Scene::new(&rt.instances, &rt.text.atlas, &rt.images, SIZE, ground)
        .srgb_blend(true)
        .fade_stops(rt.fade_stops())
        .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (SIZE.0 * SIZE.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, SIZE.0, SIZE.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    pixels
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(name: &str, bytes: &[u8]) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/host-commands");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(name), bytes).unwrap();
}

#[test]
fn the_settings_are_drawn_light_and_dark() {
    for (mode, dark) in [("light", false), ("dark", true)] {
        for on in [true, false] {
            let mut host = app();
            host.kit = Kit::neutral(dark);
            if on {
                let _ = host.desk.set_reach(CommandReach::Change);
                let _ = host.desk.join(PROGRAM);
                host.receive(HELLO);
                host.receive(LIST);
                host.receive(DELETE);
            }
            let page = |app: &App, cx: &mut Cx<App>| {
                let ground = app.kit.c.bg_base;
                col()
                    .w_full()
                    .h_full()
                    .padding(20.0)
                    .fill(ground)
                    .child(view(app, cx))
            };
            let mut rt = Runtime::new(host, page, (560.0, 700.0), Env::new(dark, 2.0));
            for _ in 0..40 {
                rt.frame(1.0 / 60.0);
            }
            let pixels = picture(&mut rt);
            let png = encode_png_rgba8(SIZE.0, SIZE.1, &pixels).unwrap();
            let what = if on { "panel" } else { "off" };
            save(&format!("{what}-{mode}.png"), &png);
        }
    }
}
