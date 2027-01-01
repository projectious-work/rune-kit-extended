//! The connection of a window. Threads wait for the network, and the window asks for what came. It comes
//! back by itself when the network was gone.

use std::net::{Shutdown, SocketAddr, TcpStream};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use super::lines;

/// How long a try to connect takes at the most.
const TRY: Duration = Duration::from_secs(3);
/// How long it waits before the first new try, and before later ones.
const FIRST: Duration = Duration::from_millis(250);
const LATER: Duration = Duration::from_secs(4);

/// What the connection tells.
pub enum News {
    /// It is there; the window sends its lines here. The one before is over.
    Open(Sender<String>),
    Line(String),
    Closed,
}

#[derive(Default)]
struct Wish {
    /// Whether the user took the window off the network.
    off: bool,
    end: bool,
    stream: Option<TcpStream>,
}

#[derive(Default)]
struct Shared {
    wish: Mutex<Wish>,
    changed: Condvar,
}

impl Shared {
    fn wish(&self) -> MutexGuard<'_, Wish> {
        self.wish.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Wakes the window.
pub type Wake = Arc<dyn Fn() + Send + Sync>;

/// A connection that stays until this goes.
pub struct Link {
    news: Receiver<News>,
    shared: Arc<Shared>,
}

impl Link {
    /// Connects to a server, now and whenever the connection ends.
    #[allow(
        clippy::disallowed_methods,
        reason = "a program of its own, not the library"
    )]
    pub fn open(server: SocketAddr, wake: Wake) -> Link {
        let (send, news) = channel();
        let shared = Arc::new(Shared::default());
        let own = Arc::clone(&shared);
        std::thread::spawn(move || keep(server, &own, &send, &wake));
        Link { news, shared }
    }

    /// The next thing that came.
    pub fn next(&self) -> Option<News> {
        self.news.try_recv().ok()
    }

    /// Ends the connection as a bad network does, until it is switched on again.
    pub fn set_off(&self, off: bool) {
        let mut wish = self.shared.wish();
        wish.off = off;
        cut(&mut wish);
        self.shared.changed.notify_all();
    }

    /// Ends the connection once; it comes back by itself.
    #[allow(dead_code, reason = "the tests do it")]
    pub fn cut(&self) {
        cut(&mut self.shared.wish());
    }
}

fn cut(wish: &mut Wish) {
    if let Some(stream) = wish.stream.take() {
        let _ = stream.shutdown(Shutdown::Both);
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        let mut wish = self.shared.wish();
        wish.end = true;
        cut(&mut wish);
        self.shared.changed.notify_all();
    }
}

/// Waits as long as the user wants no network, and then `pause`. `false` at the end of the window.
fn rest(shared: &Shared, pause: Duration) -> bool {
    let wish = shared.wish();
    let waits = |wish: &mut Wish| !wish.end && !wish.off;
    let wish = shared.changed.wait_timeout_while(wish, pause, waits);
    let (wish, _) = wish.unwrap_or_else(PoisonError::into_inner);
    let wish = shared
        .changed
        .wait_while(wish, |wish| wish.off && !wish.end);
    !wish.unwrap_or_else(PoisonError::into_inner).end
}

#[allow(
    clippy::disallowed_methods,
    reason = "a program of its own, not the library"
)]
fn keep(server: SocketAddr, shared: &Shared, send: &Sender<News>, wake: &Wake) {
    let mut pause = Duration::ZERO;
    while rest(shared, pause) {
        pause = (pause * 2).clamp(FIRST, LATER);
        let stream = TcpStream::connect_timeout(&server, TRY);
        let Ok(stream) = stream.and_then(|stream| lines::prepare(&stream).map(|()| stream)) else {
            continue;
        };
        {
            let mut wish = shared.wish();
            if wish.off || wish.end {
                continue;
            }
            wish.stream = stream.try_clone().ok();
        }
        let (write, lines) = channel();
        let tell = |news| {
            let told = send.send(news).is_ok();
            wake();
            told
        };
        // The thread that writes ends when the window lets go of its sender.
        if lines::write(&stream, lines).is_ok() && tell(News::Open(write)) {
            let since = Instant::now();
            lines::read(&stream, lines::TO_WINDOW, |line| tell(News::Line(line)));
            // One that ends at once again and again gets rarer, whatever the reason.
            if since.elapsed() > LATER {
                pause = Duration::ZERO;
            }
            tell(News::Closed);
        }
    }
}
