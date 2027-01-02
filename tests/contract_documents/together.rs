//! Several windows that change the same thing, for the tests of `co-editing@v2`: a host without a network
//! that passes every message to every window in one order.

use rune_kit_extended::model::base::{Id, Joint, Received, Sent, Shared};

/// A window that hands out messages and takes those of all.
pub trait Window {
    type Change: Clone;
    fn out(&mut self) -> Option<Sent<Self::Change>>;
    /// The message under way once more. The editors have no such call: they hand it out again themselves.
    fn again(&mut self) -> Option<Sent<Self::Change>> {
        None
    }
    fn take(&mut self, message: Sent<Self::Change>) -> Received<Self::Change>;
    fn undo(&mut self);
    fn redo(&mut self);
}

impl<T: Joint> Window for Shared<T> {
    type Change = T::Change;

    fn out(&mut self) -> Option<Sent<T::Change>> {
        self.outgoing()
    }

    fn again(&mut self) -> Option<Sent<T::Change>> {
        Shared::again(self)
    }

    fn take(&mut self, message: Sent<T::Change>) -> Received<T::Change> {
        self.receive(message)
    }

    fn undo(&mut self) {
        let _ = Shared::undo(self);
    }

    fn redo(&mut self) {
        let _ = Shared::redo(self);
    }
}

pub struct Net<W: Window> {
    pub windows: Vec<W>,
    /// Each message with the window that sent it.
    log: Vec<(usize, Sent<W::Change>)>,
    seen: Vec<usize>,
    /// The windows whose own message was taken by nobody, so that they send it again (`COE-013`, `COE-038`).
    pub refused: Vec<bool>,
}

impl<W: Window> Net<W> {
    pub fn new(windows: Vec<W>) -> Self {
        Self {
            seen: vec![0; windows.len()],
            refused: vec![false; windows.len()],
            log: Vec::new(),
            windows,
        }
    }

    /// The host gets the next message of this window.
    pub fn send(&mut self, window: usize) {
        let mut message = self.windows[window].out();
        if message.is_none() && self.refused[window] {
            message = self.windows[window].again();
        }
        if let Some(message) = message {
            self.refused[window] = false;
            self.log.push((window, message));
        }
    }

    /// This window gets up to `most` messages that it has not seen.
    pub fn bring(&mut self, window: usize, most: usize) {
        for _ in 0..most {
            let Some((sender, message)) = self.log.get(self.seen[window]) else {
                return;
            };
            self.seen[window] += 1;
            let got = self.windows[window].take(message.clone());
            assert!(!matches!(got, Received::Gap | Received::Known));
            if matches!(got, Received::Late) && *sender == window {
                self.refused[window] = true;
            }
        }
    }

    /// Every message goes around, until no window has more to send. The windows send in this order.
    pub fn finish(&mut self, order: &[usize]) {
        loop {
            let before = self.log.len();
            for window in order {
                self.send(*window);
            }
            for window in 0..self.windows.len() {
                self.bring(window, usize::MAX);
            }
            if self.log.len() == before {
                return;
            }
        }
    }
}

/// `count` windows with the same start.
pub fn shared<T: Joint>(start: &T, count: usize) -> Net<Shared<T>> {
    let first = Shared::new(Id::new("window-0"), start.clone());
    let mut all: Vec<Shared<T>> = (1..count)
        .map(|n| Shared::join(Id::new(format!("window-{n}")), first.snapshot()))
        .collect();
    all.insert(0, first);
    Net::new(all)
}

/// Each window makes one of the changes before it knows the others; the messages arrive in the given order.
/// All windows hold the same then, which is the result.
pub fn merged<T: Joint>(
    start: &T,
    changes: &[T::Change],
    order: &[usize],
    show: impl Fn(&T) -> String,
) -> String {
    let mut net = shared(start, changes.len());
    for (window, change) in net.windows.iter_mut().zip(changes) {
        assert!(window.change(change.clone(), false), "the change fits");
    }
    net.finish(order);
    same(&net, show)
}

/// What all windows hold, which has to be the same.
pub fn same<T: Joint>(net: &Net<Shared<T>>, show: impl Fn(&T) -> String) -> String {
    let first = show(net.windows[0].data());
    for window in &net.windows {
        assert_eq!(show(window.data()), first, "{}", window.site().as_str());
        assert!(window.is_settled());
    }
    first
}

/// `COE-037`, `COE-038`: what is more than 200 changes goes in further messages in their order; of one message with
/// exactly 200 changes each counts for everyone, and with 201 none for anyone. `change` gives changes that all fit
/// one after the other.
pub fn has_messages_of_200<T: Joint>(
    start: &T,
    change: impl Fn(usize) -> T::Change,
    show: impl Fn(&T) -> String,
) {
    let mut net = shared(start, 2);
    for n in 0..450 {
        assert!(net.windows[0].change(change(n), false), "{n} fits");
    }
    let mut count = 0;
    while let Some(message) = net.windows[0].outgoing() {
        assert!((1..=200).contains(&message.changes.len()));
        count += message.changes.len();
        for window in &mut net.windows {
            let got = window.receive(message.clone());
            assert!(matches!(got, Received::Own | Received::Others(_)));
        }
    }
    assert!(count <= 450, "{count} changes went");
    same(&net, &show);
    for (count, taken) in [(200, true), (201, false)] {
        let mut net = shared(start, 2);
        let mut probe = Shared::new(Id::new("probe"), start.clone());
        assert!(probe.change(change(0), false));
        let message = Sent {
            site: Id::new("stranger"),
            changes: (0..count).map(&change).collect(),
            ..probe.outgoing().expect("a message")
        };
        for window in &mut net.windows {
            let got = window.receive(message.clone());
            assert_eq!(matches!(got, Received::Others(_)), taken, "{count} changes");
            assert!(taken || matches!(got, Received::Late));
        }
        let all = same(&net, &show);
        assert_eq!(all != show(start), taken, "{count} changes");
    }
}

/// Every change has a way back: applied and taken back gives the start, and a step of undo does the same.
pub fn has_a_way_back<T: Joint>(start: &T, change: &T::Change, show: impl Fn(&T) -> String) {
    let mut data = start.clone();
    let back = start.inverse(change).expect("the change has a way back");
    assert!(data.apply(change));
    assert_ne!(show(&data), show(start), "the change does something");
    let done = show(&data);
    assert!(data.apply(&back));
    assert_eq!(show(&data), show(start));
    let mut window = Shared::new(Id::new("window"), start.clone());
    assert!(window.change(change.clone(), false));
    assert!(!Shared::undo(&mut window).is_empty());
    assert_eq!(show(window.data()), show(start));
    assert!(!Shared::redo(&mut window).is_empty());
    assert_eq!(show(window.data()), done);
}
