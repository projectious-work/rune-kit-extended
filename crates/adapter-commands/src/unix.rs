//! The door as a Unix socket, for macOS and Linux.

use std::collections::BTreeMap;
use std::env;
use std::fs::{self, DirBuilder, Permissions};
use std::io::{self, BufRead, BufReader, ErrorKind, Read, Write};
use std::net::Shutdown;
use std::os::unix::fs::{DirBuilderExt, FileTypeExt, MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, TrySendError, sync_channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use rune_kit_extended::model::command::{MESSAGE_BYTES, PROGRAMS, ProgramId};

use crate::{DoorError, DoorEvent};

/// Events that wait for the host. A program that sends more waits until the host is ready.
const EVENTS: usize = 64;
/// Events that the host takes before it does its other work, such as drawing and hearing the person.
const TURN: usize = 32;
/// Lines that wait for a program. One that reads nothing loses its connection.
const LINES: usize = 64;
/// Connections at once: a few more than the desk takes, so that it can say why it refuses.
const CONNECTIONS: usize = PROGRAMS + 2;
/// How long a line may wait to be taken by a program that reads too slowly.
const PATIENCE: Duration = Duration::from_secs(10);

/// The number of the next program, over all doors: none is used twice.
static NUMBER: AtomicU64 = AtomicU64::new(1);

/// Wakes the host once until it has taken everything, so that no row of calls stands before the person.
#[derive(Clone)]
struct Bell {
    wake: Arc<dyn Fn() + Send + Sync>,
    rung: Arc<AtomicBool>,
}

impl Bell {
    fn ring(&self) {
        if !self.rung.swap(true, Ordering::SeqCst) {
            (self.wake)();
        }
    }
}

enum Out {
    Line(String),
    End,
}

type Writers = Arc<Mutex<BTreeMap<ProgramId, SyncSender<Out>>>>;

fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

/// An open door. Programs can connect until it is dropped.
pub struct Door {
    path: PathBuf,
    /// The device and number of the socket, so that another one with the same name stays.
    made: (u64, u64),
    /// The events, and how many the host took since it last went back to its other work.
    events: Mutex<(Receiver<DoorEvent>, usize)>,
    bell: Bell,
    writers: Writers,
    closed: Arc<AtomicBool>,
}

/// The folder has to belong to the one who owns what this program makes, and to nobody else.
fn check_folder(folder: &Path) -> Result<(), DoorError> {
    let about = fs::symlink_metadata(folder)?;
    if !about.is_dir() || about.mode() & 0o077 != 0 {
        return Err(DoorError::OpenFolder);
    }
    Ok(())
}

/// The place of the socket of an application: in the folder that the system gives the user for the time of
/// their session, or else in their home. Makes the folder.
///
/// # Errors
///
/// If there is no such folder, or others can enter it.
pub fn default_path(application: &str) -> Result<PathBuf, DoorError> {
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.';
    if application.is_empty() || application.starts_with('.') || !application.chars().all(plain) {
        return Err(DoorError::NoFolder);
    }
    let of = |name| {
        env::var_os(name)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    let base = of("XDG_RUNTIME_DIR")
        .or_else(|| of("HOME").map(|home| home.join(".rune-kit-extended")))
        .ok_or(DoorError::NoFolder)?;
    let folder = base.join("commands");
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&folder)?;
    check_folder(&folder)?;
    Ok(folder.join(format!("{application}.sock")))
}

/// Connects with the door of an application: what it says, and what goes to it.
///
/// # Errors
///
/// If no application listens there.
pub fn connect(path: &Path) -> io::Result<(UnixStream, UnixStream)> {
    let stream = UnixStream::connect(path)?;
    Ok((stream.try_clone()?, stream))
}

impl Door {
    /// Opens the door at this path, such as that of [`default_path`]. Only the owner of its folder may enter
    /// the folder. `wake` is called when [`Door::next`] has something, from other threads and
    /// from `next` itself, and then not again before `next` gave `None`. So the host calls `next` until then.
    ///
    /// # Errors
    ///
    /// If others can enter the folder, another application uses the socket, or the system refuses.
    pub fn open(path: &Path, wake: impl Fn() + Send + Sync + 'static) -> Result<Door, DoorError> {
        check_folder(path.parent().ok_or(DoorError::NoFolder)?)?;
        match fs::symlink_metadata(path) {
            Ok(about) if !about.file_type().is_socket() => return Err(DoorError::NotASocket),
            // A socket that nobody listens on stayed behind after a crash.
            Ok(_) => match UnixStream::connect(path) {
                Ok(_) => return Err(DoorError::InUse),
                Err(error) if error.kind() == ErrorKind::ConnectionRefused => {
                    fs::remove_file(path)?
                }
                Err(error) => return Err(error.into()),
            },
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
        let listener = UnixListener::bind(path)?;
        fs::set_permissions(path, Permissions::from_mode(0o600))?;
        let about = fs::symlink_metadata(path)?;
        // The user of this process owns the new socket; the folder must be theirs too.
        if fs::metadata(path.parent().ok_or(DoorError::NoFolder)?)?.uid() != about.uid() {
            let _ = fs::remove_file(path);
            return Err(DoorError::OpenFolder);
        }
        let bell = Bell {
            wake: Arc::new(wake),
            rung: Arc::default(),
        };
        let (send, events) = sync_channel(EVENTS);
        let writers = Writers::default();
        let closed = Arc::new(AtomicBool::new(false));
        let hall = Hall {
            send,
            bell: bell.clone(),
            writers: Arc::clone(&writers),
            closed: Arc::clone(&closed),
        };
        thread::Builder::new()
            .name("commands".into())
            .spawn(move || hall.welcome(&listener))?;
        Ok(Door {
            path: path.to_owned(),
            made: (about.dev(), about.ino()),
            events: Mutex::new((events, 0)),
            bell,
            writers,
            closed,
        })
    }

    /// What happened next. It never waits. `None` if there is nothing now, and also after some events in a
    /// row: then it calls `wake` for the rest, so that a program that sends without end cannot keep the
    /// application from hearing the person.
    pub fn next(&self) -> Option<DoorEvent> {
        let mut events = held(&self.events);
        if events.1 < TURN {
            let next = events.0.try_recv().ok().or_else(|| {
                self.bell.rung.store(false, Ordering::SeqCst);
                // One that came just before did not ring.
                events.0.try_recv().ok()
            });
            events.1 = if next.is_some() { events.1 + 1 } else { 0 };
            return next;
        }
        events.1 = 0;
        drop(events);
        self.bell.rung.store(true, Ordering::SeqCst);
        (self.bell.wake)();
        None
    }

    /// Sends a line. A program that does not read loses its connection.
    pub fn send(&self, program: ProgramId, line: String) {
        let mut writers = held(&self.writers);
        let full = writers
            .get(&program)
            .is_some_and(|w| matches!(w.try_send(Out::Line(line)), Err(TrySendError::Full(_))));
        if full {
            writers.remove(&program);
        }
    }

    /// Ends the connection after the lines before.
    pub fn close(&self, program: ProgramId) {
        if let Some(writer) = held(&self.writers).remove(&program) {
            let _ = writer.try_send(Out::End);
        }
    }
}

impl Drop for Door {
    fn drop(&mut self) {
        self.closed.store(true, Ordering::SeqCst);
        // Wakes the thread that waits for the next program, so that it ends.
        let _ = UnixStream::connect(&self.path);
        held(&self.writers).clear();
        let own = fs::symlink_metadata(&self.path);
        if own.is_ok_and(|about| (about.dev(), about.ino()) == self.made) {
            let _ = fs::remove_file(&self.path);
        }
    }
}

/// What the threads of a door share.
#[derive(Clone)]
struct Hall {
    send: SyncSender<DoorEvent>,
    bell: Bell,
    writers: Writers,
    closed: Arc<AtomicBool>,
}

impl Hall {
    fn tell(&self, event: DoorEvent) -> bool {
        let told = self.send.send(event).is_ok();
        self.bell.ring();
        told
    }

    fn welcome(&self, listener: &UnixListener) {
        for stream in listener.incoming() {
            if self.closed.load(Ordering::SeqCst) {
                return;
            }
            let Ok(stream) = stream else {
                // Such as too many open files: try again a little later.
                thread::sleep(Duration::from_millis(100));
                continue;
            };
            if held(&self.writers).len() >= CONNECTIONS {
                continue;
            }
            let number = NUMBER.fetch_add(1, Ordering::Relaxed);
            // A program that gets no thread loses its connection.
            let _ = self.attend(ProgramId(number), stream);
        }
    }

    fn attend(&self, program: ProgramId, stream: UnixStream) -> io::Result<()> {
        stream.set_write_timeout(Some(PATIENCE))?;
        let reads = stream.try_clone()?;
        let (writer, lines) = sync_channel(LINES);
        held(&self.writers).insert(program, writer);
        thread::Builder::new()
            .name("commands-out".into())
            .spawn(move || write(stream, &lines))?;
        let hall = self.clone();
        thread::Builder::new()
            .name("commands-in".into())
            .spawn(move || {
                if hall.tell(DoorEvent::Joined(program)) {
                    hall.listen(program, reads);
                }
                held(&hall.writers).remove(&program);
                hall.tell(DoorEvent::Left(program));
            })?;
        Ok(())
    }

    fn listen(&self, program: ProgramId, stream: UnixStream) {
        let mut reader = BufReader::new(stream);
        loop {
            let mut line = Vec::new();
            // One byte more than allowed, so that the desk sees that it is too long.
            let most = MESSAGE_BYTES as u64 + 1;
            let read = (&mut reader).take(most).read_until(b'\n', &mut line);
            if !matches!(read, Ok(1..)) {
                return;
            }
            let whole = line.pop_if(|b| *b == b'\n').is_some();
            let text = String::from_utf8_lossy(&line).into_owned();
            // What follows a line that is too long cannot be read as lines any more.
            if !self.tell(DoorEvent::Line(program, text)) || !whole {
                return;
            }
        }
    }
}

fn write(mut stream: UnixStream, lines: &Receiver<Out>) {
    while let Ok(Out::Line(mut line)) = lines.recv() {
        line.push('\n');
        if stream.write_all(line.as_bytes()).is_err() {
            break;
        }
    }
    let _ = stream.shutdown(Shutdown::Both);
}
