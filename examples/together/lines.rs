//! Lines over TCP, the same for the server and the windows. Both sides send an empty line when they have
//! nothing to say, so that each notices when the other one is gone.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

/// The most bytes of a line that a window takes: everything, with pictures, when it joins.
pub const TO_WINDOW: u64 = 192 * 1024 * 1024;
/// The most bytes of a line that the server takes: one message, which may hold a picture.
pub const TO_SERVER: u64 = 16 * 1024 * 1024;
/// How long a side is silent at the most.
const BEAT: Duration = Duration::from_secs(2);
/// After this time without a line the other side counts as gone.
const QUIET: Duration = Duration::from_secs(6);

/// Prepares a new connection.
pub fn prepare(stream: &TcpStream) -> io::Result<()> {
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(QUIET))?;
    stream.set_write_timeout(Some(QUIET))
}

/// Gives each line to `take` until the connection ends, a line has more than `most` bytes or `take` says
/// `false`.
pub fn read(stream: &TcpStream, most: u64, mut take: impl FnMut(String) -> bool) {
    let mut reader = BufReader::new(stream);
    loop {
        let mut line = Vec::new();
        let read = reader.by_ref().take(most).read_until(b'\n', &mut line);
        if read.is_err() || line.pop() != Some(b'\n') {
            break;
        }
        let Ok(line) = String::from_utf8(line) else {
            break;
        };
        if !line.is_empty() && !take(line) {
            break;
        }
    }
    let _ = stream.shutdown(Shutdown::Both);
}

/// Sends what comes on a thread of its own, until nobody can send any more or the connection ends.
#[allow(
    clippy::disallowed_methods,
    reason = "a program of its own, not the library"
)]
pub fn write(
    stream: &TcpStream,
    lines: Receiver<impl AsRef<str> + Send + 'static>,
) -> io::Result<()> {
    let stream = stream.try_clone()?;
    std::thread::spawn(move || write_all(&stream, &lines));
    Ok(())
}

fn write_all(mut stream: &TcpStream, lines: &Receiver<impl AsRef<str>>) {
    loop {
        let sent = match lines.recv_timeout(BEAT) {
            Ok(line) => stream.write_all(format!("{}\n", line.as_ref()).as_bytes()),
            Err(RecvTimeoutError::Timeout) => stream.write_all(b"\n"),
            Err(RecvTimeoutError::Disconnected) => break,
        };
        if sent.is_err() {
            break;
        }
    }
    let _ = stream.shutdown(Shutdown::Both);
}
