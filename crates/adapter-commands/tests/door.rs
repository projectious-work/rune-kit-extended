//! The door with real connections (`host-commands@v1`).

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(unix)]

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use rune_kit_extended::model::command::{
    CommandAnswer, CommandDesk, CommandEffect, CommandReach, DeskOutput, MESSAGE_BYTES, ProgramId,
    RemoteCommand,
};
use rune_kit_extended::model::form::{ActionField, ActionFieldKind, ActionSpec};
use rune_kit_extended_adapter_commands::{Door, DoorError, DoorEvent};

const PROGRAM: &str = env!("CARGO_BIN_EXE_rune-kit-extended-commands");

/// A folder of its own, gone after the test. Short, because the path of a socket has to be.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let path = std::env::temp_dir().join(format!("rkec-{}-{name}", std::process::id()));
        fs::create_dir(&path).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
        Folder(path)
    }

    fn socket(&self) -> PathBuf {
        self.0.join("app.sock")
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn open(folder: &Folder) -> (Door, Receiver<()>) {
    let (wake, woken) = channel();
    let wake = std::sync::Mutex::new(wake);
    let door = Door::open(&folder.socket(), move || {
        let _ = wake.lock().unwrap().send(());
    });
    (door.unwrap(), woken)
}

fn next(door: &Door, woken: &Receiver<()>) -> DoorEvent {
    loop {
        if let Some(event) = door.next() {
            return event;
        }
        woken.recv_timeout(Duration::from_secs(10)).unwrap();
    }
}

fn desk() -> CommandDesk {
    let title = ActionField::new("title", "Title", ActionFieldKind::Text { max: 40 });
    let commands = vec![
        RemoteCommand::new(
            ActionSpec::new("list", "List tasks"),
            CommandEffect::Reads,
            "",
        ),
        RemoteCommand::new(
            ActionSpec::new("add", "Add a task").field(title.clone()),
            CommandEffect::Changes,
            "",
        ),
        RemoteCommand::new(
            ActionSpec::new("delete", "Delete a task").field(title),
            CommandEffect::Asks,
            "",
        ),
    ];
    let mut desk = CommandDesk::new("Tasks", "1.0", commands).unwrap();
    let _ = desk.set_reach(CommandReach::Change);
    desk
}

/// An application that answers until `programs` programs have left. It approves what asks.
fn serve(door: &Door, woken: &Receiver<()>, mut programs: usize) -> Vec<String> {
    let (mut desk, mut tasks) = (desk(), vec!["Bread".to_owned()]);
    while programs > 0 {
        let out = match next(door, woken) {
            DoorEvent::Joined(program) => desk.join(program),
            DoorEvent::Line(program, line) => desk.receive(program, &line),
            DoorEvent::Left(program) => {
                programs -= 1;
                desk.leave(program)
            }
            _ => Vec::new(),
        };
        let mut left = door.deliver(out);
        left.extend(desk.show_next());
        while let Some(output) = left.pop() {
            let more = match output {
                DeskOutput::Run(call) => {
                    let title = call.action.text("title").unwrap_or_default().to_owned();
                    let answer = match call.action.kind().as_str() {
                        "list" => Ok(CommandAnswer::new(tasks.join(", "))),
                        "add" => {
                            tasks.push(title);
                            Ok(CommandAnswer::new("Added."))
                        }
                        _ if tasks.contains(&title) => {
                            tasks.retain(|t| *t != title);
                            Ok(CommandAnswer::new("Deleted."))
                        }
                        _ => Err("There is no such task.".to_owned()),
                    };
                    desk.finish(call.ticket, answer)
                }
                DeskOutput::Ask(_, list) => desk.approve(&list.actions()[0]),
                _ => Vec::new(),
            };
            left.extend(door.deliver(more));
            left.extend(desk.show_next());
        }
    }
    tasks
}

fn said(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

#[test]
fn hcm_050_only_the_user_can_enter() {
    let folder = Folder::new("enter");
    let (door, _) = open(&folder);
    let mode = fs::metadata(folder.socket()).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    drop(door);
    assert!(!folder.socket().exists());
    fs::set_permissions(&folder.0, fs::Permissions::from_mode(0o750)).unwrap();
    let refused = Door::open(&folder.socket(), || {});
    assert!(matches!(refused, Err(DoorError::OpenFolder)));
}

#[test]
fn hcm_051_it_takes_nobody_elses_place() {
    let folder = Folder::new("place");
    let (door, _woken) = open(&folder);
    let second = Door::open(&folder.socket(), || {});
    assert!(matches!(second, Err(DoorError::InUse)));
    drop(door);
    // What a crash left behind is replaced, but never a file of the user.
    drop(UnixListener::bind(folder.socket()).unwrap());
    let (door, _woken) = open(&folder);
    drop(door);
    fs::write(folder.socket(), "mine").unwrap();
    let refused = Door::open(&folder.socket(), || {});
    assert!(matches!(refused, Err(DoorError::NotASocket)));
    assert_eq!(fs::read(folder.socket()).unwrap(), b"mine");
}

#[test]
fn hcm_052_lines_go_both_ways_until_the_end() {
    let folder = Folder::new("lines");
    let (door, woken) = open(&folder);
    let mut program = UnixStream::connect(folder.socket()).unwrap();
    let DoorEvent::Joined(id) = next(&door, &woken) else {
        panic!("nobody came")
    };
    program.write_all(b"one\ntwo\n").unwrap();
    assert_eq!(next(&door, &woken), DoorEvent::Line(id, "one".into()));
    assert_eq!(next(&door, &woken), DoorEvent::Line(id, "two".into()));
    door.send(id, "three".into());
    door.close(id);
    let lines: Vec<_> = BufReader::new(&program)
        .lines()
        .map(Result::unwrap)
        .collect();
    assert_eq!(lines, ["three"]);
    assert_eq!(next(&door, &woken), DoorEvent::Left(id));
}

#[test]
fn hcm_053_a_line_that_is_too_long_ends_the_connection() {
    let folder = Folder::new("long");
    let (door, woken) = open(&folder);
    let mut program = UnixStream::connect(folder.socket()).unwrap();
    assert!(matches!(next(&door, &woken), DoorEvent::Joined(_)));
    let writer = std::thread::spawn(move || {
        let _ = program.write_all(&vec![b'x'; MESSAGE_BYTES * 2]);
        program
    });
    let DoorEvent::Line(_, line) = next(&door, &woken) else {
        panic!("no line")
    };
    assert_eq!(line.len(), MESSAGE_BYTES + 1);
    assert!(matches!(next(&door, &woken), DoorEvent::Left(_)));
    let _ = writer.join();
}

#[test]
fn hcm_054_a_program_that_reads_nothing_is_left_behind() {
    let folder = Folder::new("deaf");
    let (door, woken) = open(&folder);
    let deaf = UnixStream::connect(folder.socket()).unwrap();
    let DoorEvent::Joined(id) = next(&door, &woken) else {
        panic!("nobody came")
    };
    // Far more than the system and the door keep. The host never waits for it.
    let begun = std::time::Instant::now();
    for _ in 0..200 {
        door.send(id, "x".repeat(100_000));
    }
    assert!(begun.elapsed() < Duration::from_secs(5));
    drop(deaf);
    assert_eq!(next(&door, &woken), DoorEvent::Left(id));
    door.send(ProgramId(99), "nobody".into());
}

#[test]
fn hcm_056_a_program_that_never_stops_leaves_room_for_the_person() {
    let folder = Folder::new("flood");
    let (door, woken) = open(&folder);
    let mut program = UnixStream::connect(folder.socket()).unwrap();
    let flood =
        std::thread::spawn(move || while program.write_all(&b"x\n".repeat(1_000)).is_ok() {});
    for _ in 0..50 {
        woken.recv_timeout(Duration::from_secs(10)).unwrap();
        let mut taken = 0;
        while door.next().is_some() {
            // Slower than the program sends.
            std::thread::sleep(Duration::from_micros(200));
            taken += 1;
            assert!(taken <= 32, "the application cannot do anything else");
        }
    }
    // Calls do not pile up, or what the person does would wait behind them.
    assert!(woken.try_iter().count() <= 1);
    drop(door);
    flood.join().unwrap();
}

/// A new door gives no number again.
#[test]
fn hcm_057_each_program_has_a_number_of_its_own() {
    let folder = Folder::new("number");
    let mut known = Vec::new();
    for _ in 0..3 {
        let (door, woken) = open(&folder);
        let _program = UnixStream::connect(folder.socket()).unwrap();
        let DoorEvent::Joined(id) = next(&door, &woken) else {
            panic!("nobody came")
        };
        assert!(!known.contains(&id));
        known.push(id);
    }
}

#[test]
fn hcm_060_a_script_uses_the_application() {
    let folder = Folder::new("script");
    let (door, woken) = open(&folder);
    let at = folder.socket().to_str().unwrap().to_owned();
    let script = std::thread::spawn(move || {
        let run = |words: &[&str]| Command::new(PROGRAM).arg(&at).args(words).output().unwrap();
        let listed = said(&run(&["list"]));
        assert!(listed.contains("add: Add a task"), "{listed}");
        assert!(listed.contains("  title: string"), "{listed}");
        let added = run(&["call", "add", r#"{"title":"Milk"}"#]);
        assert_eq!(
            (said(&added).trim(), added.status.code()),
            ("Added.", Some(0))
        );
        let gone = run(&["call", "delete", r#"{"title":"Bread"}"#]);
        assert_eq!(
            (said(&gone).trim(), gone.status.code()),
            ("Deleted.", Some(0))
        );
        let none = run(&["call", "delete", r#"{"title":"Bread"}"#]);
        assert_eq!(none.status.code(), Some(1));
        let wrong = run(&["call", "add", r#"{"name":"Milk"}"#]);
        assert_eq!(wrong.status.code(), Some(1));
    });
    let tasks = serve(&door, &woken, 5);
    script.join().unwrap();
    assert_eq!(tasks, ["Milk"]);
}

#[test]
fn hcm_061_an_agent_uses_it_as_an_mcp_server() {
    let folder = Folder::new("agent");
    let (door, woken) = open(&folder);
    let mut agent = Command::new(PROGRAM)
        .arg(folder.socket())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut to = agent.stdin.take().unwrap();
    let from = BufReader::new(agent.stdout.take().unwrap());
    let talk = std::thread::spawn(move || {
        let mut lines = from.lines();
        let mut ask = |line: &str| {
            writeln!(to, "{line}").unwrap();
            lines.next().unwrap().unwrap()
        };
        let hello = ask(
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"Agent","version":"1"}}}"#,
        );
        assert!(hello.contains(r#""name":"Tasks""#), "{hello}");
        let tools = ask(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#);
        assert!(tools.contains(r#""name":"delete""#), "{tools}");
        let told =
            ask(r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"list"}}"#);
        assert!(told.contains("Bread"), "{told}");
    });
    serve(&door, &woken, 1);
    talk.join().unwrap();
    assert!(agent.wait().unwrap().success());
}

#[test]
fn hcm_062_without_the_application_it_says_so() {
    let output = Command::new(PROGRAM)
        .args(["/nowhere/app.sock", "list"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("access for programs is off"));
}
