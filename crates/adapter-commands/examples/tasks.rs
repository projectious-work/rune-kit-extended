//! A list of tasks without a window that scripts and agents can use. The person decides in the terminal.
//!
//! `cargo run -p rune-kit-extended-adapter-commands --example tasks` turns the access on and says how to connect.

// An example is a program of its own: it waits for lines and prints.
#![allow(clippy::disallowed_methods)]

use std::io::{BufRead, Write};
use std::sync::mpsc::{Sender, channel};
use std::{io, thread};

use rune_kit_extended::model::command::{
    CommandAnswer, CommandCall, CommandDesk, CommandEffect, CommandReach, DeskOutput, RemoteCommand,
};
use rune_kit_extended::model::form::{ActionField, ActionFieldKind, ActionList, ActionSpec};
use rune_kit_extended_adapter_commands::{Door, DoorEvent, default_path};

const NAME: &str = "tasks-example";

/// Why the loop goes on.
enum Wake {
    Door,
    Typed(String),
    End,
}

fn commands() -> Vec<RemoteCommand> {
    let title = || ActionField::new("title", "Title", ActionFieldKind::Text { max: 80 });
    vec![
        RemoteCommand::new(
            ActionSpec::new("list_tasks", "List all tasks"),
            CommandEffect::Reads,
            "One task on each line.",
        ),
        RemoteCommand::new(
            ActionSpec::new("add_task", "Add a task").field(title()),
            CommandEffect::Changes,
            "",
        ),
        RemoteCommand::new(
            ActionSpec::new("delete_task", "Delete a task").field(title()),
            CommandEffect::Asks,
            "The title has to be exact.",
        ),
    ]
}

fn say(words: &str) {
    let _ = writeln!(io::stdout(), "{words}");
}

fn run(tasks: &mut Vec<String>, call: &CommandCall) -> Result<CommandAnswer, String> {
    let title = call.action.text("title").unwrap_or_default();
    say(&format!("Done for a program: {}", call.action.title()));
    match call.action.kind().as_str() {
        "add_task" => {
            tasks.push(title.to_owned());
            Ok(CommandAnswer::new("Added."))
        }
        "delete_task" => {
            let at = tasks.iter().position(|task| task == title);
            tasks.remove(at.ok_or("There is no such task.")?);
            Ok(CommandAnswer::new("Deleted."))
        }
        _ => Ok(CommandAnswer::new(tasks.join("\n"))),
    }
}

fn read_answers(wake: Sender<Wake>) {
    thread::spawn(move || {
        for line in io::stdin().lock().lines().map_while(Result::ok) {
            if wake.send(Wake::Typed(line)).is_err() {
                return;
            }
        }
        let _ = wake.send(Wake::End);
    });
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut desk = CommandDesk::new("Tasks", "1.0", commands())?;
    // An application with a window does this when the person chooses it in the `CommandPanel`.
    let _ = desk.set_reach(CommandReach::Change);
    let (wake, woken) = channel();
    let knock = std::sync::Mutex::new(wake.clone());
    let door = Door::open(&default_path(NAME)?, move || {
        if let Ok(wake) = knock.lock() {
            let _ = wake.send(Wake::Door);
        }
    })?;
    read_answers(wake);
    say("Programs on this device can use the tasks now. Try in another terminal:");
    say("  cargo run -p rune-kit-extended-adapter-commands -- tasks-example list");
    say(
        "  cargo run -p rune-kit-extended-adapter-commands -- tasks-example call add_task '{\"title\":\"Milk\"}'",
    );
    say("End it with Ctrl+D.");
    let mut tasks = vec!["Bread".to_owned()];
    let mut question: Option<ActionList> = None;
    // What the person was told last: how many wait, and whether one is before them.
    let mut told = (0, false);
    for reason in woken {
        let mut outputs = match reason {
            Wake::End => break,
            Wake::Door => Vec::new(),
            Wake::Typed(line) if line.trim() == "next" => desk.show_next(),
            Wake::Typed(line) => {
                let asked = question.take();
                let actions = asked.iter().flat_map(|list| list.actions());
                let yes = line.trim() == "yes";
                let decided = actions.flat_map(|action| {
                    if yes {
                        desk.approve(action)
                    } else {
                        desk.reject(action.id())
                    }
                });
                decided.collect()
            }
        };
        while let Some(event) = door.next() {
            outputs.extend(match event {
                DoorEvent::Joined(program) => desk.join(program),
                DoorEvent::Line(program, line) => desk.receive(program, &line),
                DoorEvent::Left(program) => desk.leave(program),
                _ => Vec::new(),
            });
        }
        while !outputs.is_empty() {
            let mut more = Vec::new();
            for output in door.deliver(outputs) {
                match output {
                    DeskOutput::Run(call) => {
                        let answer = run(&mut tasks, &call);
                        more.extend(desk.finish(call.ticket, answer));
                    }
                    DeskOutput::Ask(_, list) => {
                        for action in list.actions() {
                            let title = action.text("title").unwrap_or_default();
                            let who = desk.asking().map(|program| program.name());
                            let who = who.filter(|name| !name.is_empty()).unwrap_or("A program");
                            say(&format!(
                                "{who}: {} {title:?}? Type yes or no:",
                                action.title()
                            ));
                        }
                        question = Some(list);
                    }
                    DeskOutput::Withdraw => {
                        say("The program took it back.");
                        question = None;
                    }
                    _ => {}
                }
            }
            outputs = more;
        }
        // A command never comes by itself, or a "yes" could meet one that nobody has read.
        let count = desk.waiting();
        if count > 0 && question.is_none() && (count, false) != told {
            say(&format!(
                "Commands that wait for you: {count}. Type next to read one."
            ));
        }
        told = (count, question.is_some());
    }
    Ok(())
}
