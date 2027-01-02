//! The server: it keeps a copy of each thing, gives every message a place in one order, and passes it on
//! to all windows, the sender too. It keeps everything in memory and knows no sign-in, so it listens to
//! this computer only.

use std::collections::{BTreeMap, VecDeque};
use std::hash::{BuildHasher, RandomState};
use std::io;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::thread::JoinHandle;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::editor::{BlockDocument, BlockKind};
use rune_kit_extended::view::patterns::{Board, BoardCard, BoardColumn};
use serde_json::{Value, json};

use super::lines;
use super::wire::{At, Message, Read, Room, Taken, VERSION, id, number, words, wrong};

/// The most connections.
const WINDOWS: usize = 50;
/// The most lines that wait for a window. One that reads too slowly has to come again.
const WAITING: usize = 1_000;
/// The last messages, for a window whose network was gone. Older ones are not needed: whoever missed more
/// gets everything anew.
const KEPT: usize = 5_000;
/// The most bytes of them.
pub const KEPT_BYTES: usize = 64 * 1024 * 1024;
/// The lines that wait for the server. Whoever sends faster than it works has to wait too.
const COMING: usize = 16;
/// The most characters of a name.
const NAME: usize = 60;

enum Event {
    Came(usize, SyncSender<Arc<str>>),
    Line(usize, String),
    Left(usize),
    Stop,
}

/// A running server. It stops when this goes.
pub struct Server {
    address: SocketAddr,
    stop: Arc<AtomicBool>,
    events: SyncSender<Event>,
    threads: Vec<JoinHandle<()>>,
}

impl Server {
    /// Starts to serve.
    ///
    /// # Errors
    ///
    /// An address that other computers reach, because anyone could read and change everything.
    #[allow(
        clippy::disallowed_methods,
        reason = "a program of its own, not the library"
    )]
    pub fn start(listener: TcpListener) -> io::Result<Server> {
        let address = listener.local_addr()?;
        if !address.ip().is_loopback() {
            let why = "this server has no sign-in and serves this computer only";
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, why));
        }
        let stop = Arc::new(AtomicBool::new(false));
        let (events, come) = sync_channel(COMING);
        let (ended, to_all) = (Arc::clone(&stop), events.clone());
        let hub = std::thread::spawn(move || Hub::new().run(&come));
        let doors = std::thread::spawn(move || {
            let open = Arc::new(AtomicUsize::new(0));
            for (number, stream) in listener.incoming().enumerate() {
                if ended.load(Ordering::SeqCst) {
                    break;
                }
                if let Ok(stream) = stream
                    && open.load(Ordering::SeqCst) < WINDOWS
                {
                    open.fetch_add(1, Ordering::SeqCst);
                    let (open, events) = (Arc::clone(&open), to_all.clone());
                    std::thread::spawn(move || {
                        let _ = serve(number, &stream, &events);
                        open.fetch_sub(1, Ordering::SeqCst);
                    });
                }
            }
        });
        Ok(Server {
            address,
            stop,
            events,
            threads: vec![hub, doors],
        })
    }

    /// Where it listens.
    pub fn address(&self) -> SocketAddr {
        self.address
    }

    /// Serves until the program ends.
    pub fn wait(mut self) {
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

impl Drop for Server {
    #[allow(
        clippy::disallowed_methods,
        reason = "a program of its own, not the library"
    )]
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = self.events.send(Event::Stop);
        // The thread at the door waits for someone.
        let _ = TcpStream::connect(self.address);
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

/// Reads and writes for one window.
fn serve(number: usize, stream: &TcpStream, events: &SyncSender<Event>) -> io::Result<()> {
    lines::prepare(stream)?;
    let (send, lines) = sync_channel(WAITING);
    let _ = events.send(Event::Came(number, send));
    lines::write(stream, lines)?;
    lines::read(stream, lines::TO_SERVER, |line| {
        events.send(Event::Line(number, line)).is_ok()
    });
    let _ = events.send(Event::Left(number));
    Ok(())
}

/// A number that nobody guesses, as long as nobody tries hard. A real server knows who is signed in.
fn secret() -> String {
    let part = || RandomState::new().hash_one(0_u8);
    format!("{:016x}{:016x}", part(), part())
}

/// What is open on the other side of a connection.
struct Window {
    send: SyncSender<Arc<str>>,
    /// Its name and that of its user, once it has said hello.
    who: Option<(Id, String)>,
    /// Where its user is.
    at: Option<At>,
}

/// The last messages in their order.
#[derive(Default)]
pub struct Order {
    pub lines: VecDeque<Arc<str>>,
    /// How many went before the first of them.
    pub gone: u64,
    bytes: usize,
}

impl Order {
    /// Adds a message, and lets the oldest go above a limit.
    pub fn push(&mut self, line: Arc<str>) {
        self.bytes += line.len();
        self.lines.push_back(line);
        while (self.lines.len() > KEPT || self.bytes > KEPT_BYTES)
            && let Some(old) = self.lines.pop_front()
        {
            self.bytes -= old.len();
            self.gone += 1;
        }
    }
}

/// The one thread that knows everything. So there is one order without a lock.
struct Hub {
    room: Room,
    windows: BTreeMap<usize, Window>,
    order: Order,
    /// The name of this run, because a new one begins anew.
    run: String,
    /// The secret of each window that was ever open.
    keys: BTreeMap<Id, String>,
}

/// What everyone begins with.
pub fn start(site: &Id) -> Room {
    let block = |kind, text: &str| (kind, 0, text.into());
    let document = BlockDocument::new([
        block(BlockKind::Heading(1), "Move to the new office"),
        block(
            BlockKind::Paragraph,
            "The movers come on Friday at eight. Everyone packs their own desk.",
        ),
        block(BlockKind::Task(false), "Order forty boxes"),
        block(BlockKind::Task(false), "Print a plan of the rooms"),
    ]);
    let notes = "# Notes\n\nThe old keys go back to the **landlord** on Monday.\n";
    let columns = [("todo", "To do"), ("doing", "Doing"), ("done", "Done")];
    let columns = columns.map(|(id, title)| BoardColumn::new(id, title));
    let cards = vec![
        BoardCard::new("boxes", "todo", "Order forty boxes"),
        BoardCard::new("plan", "todo", "Print the plan of the rooms"),
        BoardCard::new("movers", "doing", "Book the movers"),
        BoardCard::new("lease", "done", "Sign the lease"),
    ];
    // The columns and cards are fixed; an error would be one of this file.
    let board = Board::new(columns.to_vec(), cards).unwrap_or_default();
    Room::new(site, document, notes, board)
}

impl Hub {
    fn new() -> Hub {
        Hub {
            room: start(&Id::new("server")),
            windows: BTreeMap::new(),
            order: Order::default(),
            run: secret(),
            keys: BTreeMap::new(),
        }
    }

    fn run(mut self, events: &Receiver<Event>) {
        while let Ok(event) = events.recv() {
            match event {
                Event::Came(number, send) => {
                    let (who, at) = (None, None);
                    self.windows.insert(number, Window { send, who, at });
                }
                Event::Line(number, line) => {
                    // A window that was sent away may have lines on their way.
                    if self.windows.contains_key(&number)
                        && let Err(reason) = self.take(number, &line)
                    {
                        let line = json!({ "type": "refused", "reason": reason });
                        self.send(number, &line.to_string().into());
                        self.leave(number);
                    }
                }
                Event::Left(number) => self.leave(number),
                Event::Stop => break,
            }
        }
    }

    fn take(&mut self, number: usize, line: &str) -> Read<()> {
        let line: Value = serde_json::from_str(line).map_err(|_| wrong("line"))?;
        let who = self.windows.get(&number).and_then(|w| w.who.as_ref());
        let who = who.map(|(window, _)| window.clone());
        match (line["type"].as_str(), who) {
            (Some("hello"), None) => self.hello(number, &line),
            (Some("change"), Some(who)) => self.change(&who, &line),
            (Some("at"), Some(who)) => {
                let at = At::read(&line)?;
                self.pass(&at.line(Some(&who)).into(), Some(number));
                if let Some(window) = self.windows.get_mut(&number) {
                    window.at = Some(at);
                }
                Ok(())
            }
            _ => Err(wrong("line")),
        }
    }

    /// Someone begins, or comes again after the network was gone.
    fn hello(&mut self, number: usize, line: &Value) -> Read<()> {
        if line["version"] != VERSION {
            return Err("the server and the window have different versions".into());
        }
        let name = words(&line["name"])?;
        if name.trim().is_empty() || name.chars().count() > NAME {
            return Err(wrong("name"));
        }
        let (window, first) = match self.known(&line["again"]) {
            Some((window, missed)) => {
                // The old connection may not know yet that it is dead.
                let old = self.windows.iter().find_map(|(number, other)| {
                    let (own, _) = other.who.as_ref()?;
                    (*own == window).then_some(*number)
                });
                if let Some(old) = old {
                    self.windows.remove(&old);
                }
                let first = json!({ "type": "again" }).to_string();
                let missed = self.order.lines.iter().skip(missed);
                let all = missed.fold(first, |all, line| all + "\n" + line);
                (window, all)
            }
            None => self.begin(),
        };
        if let Some(own) = self.windows.get_mut(&number) {
            own.who = Some((window, name));
        }
        self.send(number, &first.into());
        self.people();
        let spots = self.windows.values().filter_map(|other| {
            let (who, _) = other.who.as_ref()?;
            Some(other.at.as_ref()?.line(Some(who)))
        });
        for spot in spots.collect::<Vec<_>>() {
            self.send(number, &spot.into());
        }
        Ok(())
    }

    /// The window that comes again, and how many of the messages that are still there it has.
    fn known(&self, again: &Value) -> Option<(Id, usize)> {
        let window = id(&again["window"]).ok()?;
        let fits = again["run"] == *self.run && again["key"] == **self.keys.get(&window)?;
        let read = number_of(&again["read"])?.checked_sub(self.order.gone)?;
        let read = usize::try_from(read).ok()?;
        (fits && read <= self.order.lines.len()).then_some((window, read))
    }

    /// A new window with everything as it is now.
    fn begin(&mut self) -> (Id, String) {
        let window = Id::new(format!("w{}", self.keys.len() + 1));
        let key = secret();
        let line = json!({
            "type": "welcome",
            "window": window.as_str(),
            "key": key,
            "run": self.run,
            "read": self.order.gone + self.order.lines.len() as u64,
            "room": self.room.write(),
        });
        self.keys.insert(window.clone(), key);
        (window, line.to_string())
    }

    /// The server's own copy decides whether a message fits.
    fn change(&mut self, who: &Id, line: &Value) -> Read<()> {
        let message = Message::read(line)?;
        if message.site() != who {
            return Err("a message in the name of another window".into());
        }
        let line: Arc<str> = message.line().into();
        match self.room.receive(message) {
            Taken::Passes => {
                self.order.push(Arc::clone(&line));
                self.pass(&line, None);
                Ok(())
            }
            Taken::Known => Ok(()),
            Taken::Gap => Err("a message before this one never came".into()),
        }
    }

    /// Gives a line to everyone who has said hello, but to `not`.
    fn pass(&mut self, line: &Arc<str>, not: Option<usize>) {
        let to = self
            .windows
            .iter()
            .filter(|(_, window)| window.who.is_some());
        let to: Vec<usize> = to.map(|(number, _)| *number).collect();
        for number in to.into_iter().filter(|number| Some(*number) != not) {
            self.send(number, line);
        }
    }

    fn send(&mut self, number: usize, line: &Arc<str>) {
        let window = self.windows.get(&number);
        if window.is_some_and(|window| window.send.try_send(Arc::clone(line)).is_err()) {
            self.leave(number);
        }
    }

    /// Its connection closes once the lines that wait are written.
    fn leave(&mut self, number: usize) {
        let left = self.windows.remove(&number);
        if left.is_some_and(|window| window.who.is_some()) {
            self.people();
        }
    }

    fn people(&mut self) {
        let who = self
            .windows
            .values()
            .filter_map(|window| window.who.as_ref());
        let who = who.map(|(window, name)| json!([window.as_str(), name]));
        let line = json!({ "type": "people", "people": who.collect::<Value>() });
        self.pass(&line.to_string().into(), None);
    }
}

fn number_of(value: &Value) -> Option<u64> {
    number(value).ok()
}
