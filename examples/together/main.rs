//! Working together over a network: a small server and windows that change the same document, notes,
//! board and canvas (`co-editing`). `README.md` beside this file says how to start them.

mod lines;
mod link;
mod server;
mod window;
mod wire;

use std::io::Write;
use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::process::ExitCode;
use std::sync::{Arc, Mutex};

use rune::AppSpec;
use window::Desk;

const USAGE: &str = "usage: together serve [--port <n>]
       together open <name> [--port <n>] [--dark]
  serve   keep what the windows share, until you press Ctrl-C; only this computer reaches it
  open    a window for someone with this name; start as many as you like";

/// The port without `--port`.
const PORT: u16 = 7878;
const SIZE: (f32, f32) = (900.0, 680.0);

enum Command {
    Help,
    Serve(u16),
    Open { name: String, port: u16, dark: bool },
}

fn parse(mut arguments: impl Iterator<Item = String>) -> Result<Command, String> {
    let (mut port, mut dark, mut plain) = (PORT, false, Vec::new());
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "-h" | "--help" => return Ok(Command::Help),
            "--dark" => dark = true,
            "--port" => {
                let value = arguments.next().and_then(|value| value.parse().ok());
                port = value.ok_or("--port needs a number up to 65535")?;
            }
            other if other.starts_with('-') => return Err(format!("unknown option {other}")),
            _ => plain.push(argument),
        }
    }
    match &plain[..] {
        [serve] if serve == "serve" && !dark => Ok(Command::Serve(port)),
        [open, name] if open == "open" => {
            let name = name.clone();
            Ok(Command::Open { name, port, dark })
        }
        _ => Err("say serve, or open with a name".into()),
    }
}

fn serve(port: u16) -> Result<(), String> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port));
    let listener = listener.map_err(|error| format!("cannot listen to port {port}: {error}"))?;
    let server = server::Server::start(listener).map_err(|error| error.to_string())?;
    let _ = writeln!(std::io::stdout(), "serving on {}", server.address());
    server.wait();
    Ok(())
}

fn open(name: String, port: u16, dark: bool) -> Result<(), String> {
    /// How the connection wakes the window, which is there later than the connection.
    static WAKE: Mutex<Option<rune::Waker>> = Mutex::new(None);
    let title = format!("{name}, working together");
    let wake = Arc::new(|| {
        if let Ok(wake) = WAKE.lock()
            && let Some(wake) = &*wake
        {
            wake();
        }
    });
    let server = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let desk = Desk::new(name, server, dark, wake);
    let mut spec = AppSpec::without_init(title, SIZE, window::view);
    spec.poll = Some(window::poll);
    spec.setup = Some(|_, waker| {
        if let Ok(mut wake) = WAKE.lock() {
            *wake = Some(waker);
        }
    });
    // Rune reads options of its own from the arguments.
    spec.with_state(desk).args([]).try_run()
}

fn main() -> ExitCode {
    let done = match parse(std::env::args().skip(1)) {
        Ok(Command::Help) => {
            let _ = writeln!(std::io::stdout(), "{USAGE}");
            Ok(())
        }
        Ok(Command::Serve(port)) => serve(port),
        Ok(Command::Open { name, port, dark }) => open(name, port, dark),
        Err(error) => Err(format!("{error}\n{USAGE}")),
    };
    if let Err(error) = done {
        let _ = writeln!(std::io::stderr(), "together: {error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
