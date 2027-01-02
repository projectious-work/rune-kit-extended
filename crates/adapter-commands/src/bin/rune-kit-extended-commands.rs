//! Connects a script or an agent with an application: as an MCP server on its own input and output, or for
//! one command.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::{env, thread};

use rune_kit_extended_adapter_commands::{connect, default_path};
use serde_json::{Value, json};

const USAGE: &str =
    "usage: rune-kit-extended-commands <application or socket> [list | call <command> [<values>]]
  without more       an MCP server for an agent, on its standard input and output
  list               the commands that are open, with their values
  call <command>     runs a command; <values> is a JSON object such as '{\"day\":\"2027-01-31\"}'
Ends with 1 if the application refuses or cannot do the command, with 2 if it is not there.";

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let done = match words[..] {
        [at] if !at.starts_with('-') => pass(at),
        [at, "list"] => list(at),
        [at, "call", command] => call(at, command, "{}"),
        [at, "call", command, values] => call(at, command, values),
        ["-h" | "--help"] => say(USAGE).map(|()| true),
        _ => Err(USAGE.to_owned()),
    };
    match done {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            let _ = writeln!(io::stderr(), "{error}");
            ExitCode::from(2)
        }
    }
}

fn say(text: &str) -> Result<(), String> {
    writeln!(io::stdout(), "{text}").map_err(|e| e.to_string())
}

/// A name of an application, or the path of a socket.
fn place(at: &str) -> Result<PathBuf, String> {
    if at.contains('/') {
        return Ok(Path::new(at).to_owned());
    }
    default_path(at).map_err(|e| e.to_string())
}

fn reach(at: &str) -> Result<(impl Read + Send + use<>, impl Write + Send + use<>), String> {
    connect(&place(at)?).map_err(|_| {
        "The application is not running, or its access for programs is off.".to_owned()
    })
}

/// Hands on both directions until the application ends the connection.
// This is a program of its own: it waits for the agent and for the application at once.
#[allow(clippy::disallowed_methods)]
fn pass(at: &str) -> Result<bool, String> {
    let (mut from, mut to) = reach(at)?;
    thread::spawn(move || {
        let mut input = io::stdin().lock();
        let mut line = Vec::new();
        while matches!(input.read_until(b'\n', &mut line), Ok(1..)) {
            if to.write_all(&line).is_err() {
                return;
            }
            line.clear();
        }
        // The agent is gone, and with it what it still wanted.
        std::process::exit(0);
    });
    let mut output = io::stdout();
    let mut bytes = [0; 8192];
    while let Ok(count @ 1..) = from.read(&mut bytes) {
        let written = output.write_all(&bytes[..count]);
        if written.and_then(|()| output.flush()).is_err() {
            break;
        }
    }
    Ok(true)
}

/// Sends a request and waits for its answer.
fn request(at: &str, method: &str, values: &Value) -> Result<Value, String> {
    let (from, mut to) = reach(at)?;
    let hello = json!({ "jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {
        "protocolVersion": "2025-06-18",
        "capabilities": {},
        "clientInfo": { "name": "Command line", "version": env!("CARGO_PKG_VERSION") },
    } });
    let wish = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": values });
    write!(to, "{hello}\n{wish}\n").map_err(|e| e.to_string())?;
    for line in BufReader::new(from).lines() {
        let line = line.map_err(|e| e.to_string())?;
        let mut answer: Value = serde_json::from_str(&line).map_err(|e| e.to_string())?;
        if let Some(words) = answer["error"]["message"].as_str() {
            return Err(words.to_owned());
        }
        if answer["id"] == 1 {
            return Ok(answer["result"].take());
        }
    }
    Err("The application ended the connection.".to_owned())
}

fn list(at: &str) -> Result<bool, String> {
    let answer = request(at, "tools/list", &json!({}))?;
    for tool in answer["tools"].as_array().into_iter().flatten() {
        let of = |name: &str| tool[name].as_str().unwrap_or_default().to_owned();
        say(format!("{}: {}. {}", of("name"), of("title"), of("description")).trim())?;
        let fields = tool["inputSchema"]["properties"].as_object();
        for (name, field) in fields.into_iter().flatten() {
            let needed = tool["inputSchema"]["required"].as_array();
            let needed = needed.is_some_and(|all| all.iter().any(|n| n == name));
            let kind = match field["oneOf"].as_array() {
                Some(all) => {
                    let all = all.iter().filter_map(|o| o["const"].as_str());
                    format!("one of {}", all.collect::<Vec<_>>().join(", "))
                }
                None => field["type"].as_str().unwrap_or_default().to_owned(),
            };
            let free = if needed { "" } else { ", may be left out" };
            say(&format!("  {name}: {kind}{free}"))?;
        }
    }
    Ok(true)
}

fn call(at: &str, command: &str, values: &str) -> Result<bool, String> {
    let values: Value = serde_json::from_str(values).map_err(|_| "The values are no JSON.")?;
    let answer = request(
        at,
        "tools/call",
        &json!({ "name": command, "arguments": values }),
    )?;
    for part in answer["content"].as_array().into_iter().flatten() {
        say(part["text"].as_str().unwrap_or_default())?;
    }
    Ok(answer["isError"] != true)
}
