//! Changes that several people make at the same time in the same thing, brought together so that
//! everyone ends up with the same.
//!
//! The host has one task: every change reaches everyone, the sender too, and all in the same order.
//! A database, a queue or one room of a server that passes messages on does that; it does not have
//! to understand them. Each [`Shared`] then moves a change that others overtook to where it belongs
//! now.

use std::collections::{BTreeMap, VecDeque};

use super::Id;

/// The most steps of others that a change may be behind. Everyone keeps so many.
const BEHIND: usize = 1_000;
/// The most steps of the user that can be taken back.
const STEPS: usize = 1_000;
/// The most weight of one message, as [`Joint::weight`] counts it.
const WEIGHT: usize = 50_000;
/// The most changes of one message. What is more goes in further ones.
pub(crate) const CHANGES: usize = 200;
/// The most pairs of a change of a message and one that it did not know.
const PAIRS: usize = 60_000;
/// The most work of all these pairs, by the weight of their changes.
const WORK: usize = 6_000_000;
/// The most work of making the changes of one message, as [`Joint::cost`] counts it.
const COST: usize = 25_000_000;
/// The most pairs of a change of others and one that takes a step of the user back.
const BACK: usize = 250_000;

/// Something that several people can change at the same time.
///
/// Whatever it does, it must depend on nothing but its arguments: then everyone gets the same.
pub trait Joint: Clone {
    /// One change.
    type Change: Clone + PartialEq;

    /// Makes a change. `false`, and nothing is different, if it does not fit: it comes from others
    /// and may be wrong or too late.
    fn apply(&mut self, change: &Self::Change) -> bool;

    /// The change that takes `change` back, asked before it is made. `None` if nothing does.
    fn inverse(&self, change: &Self::Change) -> Option<Self::Change>;

    /// `change` as it is after `other`, where both were made for the same state. `later` says that
    /// `change` comes behind `other` in the common order, which decides where both want the same
    /// place. Nothing if nothing is left of it, and several if `other` parted what it changes; each is
    /// for the state that the one before it leaves. A change that names what it changes, such as a card,
    /// stays as it is.
    fn after(change: &Self::Change, other: &Self::Change, later: bool) -> Vec<Self::Change> {
        let _ = (other, later);
        vec![change.clone()]
    }

    /// Whether two changes set the same value, such as the column of one card. The user cannot take
    /// back what they set once someone else has set it anew: that would undo the work of the other.
    /// So it is where `change` takes something away in which `other` changed something.
    fn same(change: &Self::Change, other: &Self::Change) -> bool {
        let _ = (change, other);
        false
    }

    /// How large a change is, about in the number of its records. Large ones go in messages of their own.
    /// It must depend on the change alone, because everyone decides by it whether to take a message.
    fn weight(_change: &Self::Change) -> usize {
        1
    }

    /// How much work it is to make all of these changes here, about in units of 20 nanoseconds. A message that is
    /// too much waits until less of it is sent at once. Without a rule of its own, only their number and
    /// weight count.
    fn cost(&self, changes: &[Self::Change]) -> usize {
        let _ = changes;
        0
    }

    /// What is left of a `change` that takes a step of the user back, after someone else made
    /// `other`. A change that sets several values loses those that the other one set anew. Without
    /// a rule of its own, all of it goes where [`Joint::same`] says so.
    fn kept(change: &Self::Change, other: &Self::Change) -> Option<Self::Change> {
        (!Self::same(change, other)).then(|| change.clone())
    }
}

/// A change of something that holds records of the host, such as the cards of a board: what its
/// view proposes, and what the host does with whole records.
#[derive(Clone, Debug, PartialEq)]
pub enum Edit<C, R> {
    /// What the view proposed.
    Change(C),
    /// A new record, or new contents of one that is there. Give each new one an identity of its own
    /// that no other window could give, such as the name of the window with a number.
    Put {
        /// The record.
        record: R,
        /// For a new one, the record that it stands before; at the end without one.
        before: Option<Id>,
    },
    /// A record goes.
    Take(Id),
}

/// Changes on their way to the others.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sent<C> {
    /// Which window they come from.
    pub site: Id,
    /// The number of the message among those of the window.
    pub number: u64,
    /// How many steps the window knew when it made them.
    pub base: u64,
    /// The changes, each for the state that the one before it leaves.
    pub changes: Vec<C>,
}

/// What became of a message.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Received<C> {
    /// Others changed this. The changes fit what the user sees, with their own newer changes in it.
    Others(Vec<C>),
    /// The user's own changes have a place in the common order now. If they came out a little
    /// different from what the user saw, it is [`Received::Others`] instead.
    Own,
    /// It was there before; nothing happened.
    Known,
    /// It was made too long ago, or it is too much work together with what it did not know. Nobody takes
    /// it; its sender sends it again.
    Late,
    /// A message before this one never came. The host opens the thing anew.
    Gap,
}

/// The state that someone who joins begins with.
#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot<T: Joint> {
    /// The thing itself.
    pub data: T,
    /// How many steps led to it.
    pub version: u64,
    /// The last of these steps, which changes that are still on their way may not know. The oldest ones may
    /// be missing; who joins then opens the thing anew if a change comes that is older.
    pub recent: Vec<Vec<T::Change>>,
    /// The number of the last message of each window.
    pub numbers: BTreeMap<Id, u64>,
}

/// The message that is on its way.
#[derive(Clone, Debug)]
struct OnItsWay<C> {
    number: u64,
    base: u64,
    /// The changes as they were sent.
    original: Vec<C>,
    /// The same as they are now, and whether each one fits. One that does not, such as above a limit, is
    /// for a state without it. It may fit again, because the others may make room before the message has
    /// its place.
    changes: Vec<(C, bool)>,
    /// Whether one of them did not fit at some time.
    odd: bool,
}

impl<C: Clone> OnItsWay<C> {
    /// Moves changes of others past those that fit, and all of them past the others.
    fn pass<T: Joint<Change = C>>(&mut self, mut others: Vec<C>) -> Vec<C> {
        let mut left = Vec::with_capacity(self.changes.len());
        for (change, fits) in std::mem::take(&mut self.changes) {
            let (own, rest) = cross::<T>(&[change], &others);
            left.extend(own.into_iter().map(|change| (change, fits)));
            if fits {
                others = rest;
            }
        }
        self.changes = left;
        others
    }
}

/// Something that several people change, as one of them sees it.
///
/// Their own changes show at once. [`Shared::outgoing`] gives what the host sends, and
/// [`Shared::receive`] takes what comes, the own messages too.
///
/// ```
/// # use rune_kit_extended::model::base::{Id, Joint, Received, Shared};
/// /// The votes for a dish.
/// #[derive(Clone, Debug, PartialEq)]
/// struct Votes(i64);
/// impl Joint for Votes {
///     type Change = i64;
///     fn apply(&mut self, change: &i64) -> bool {
///         self.0 += change;
///         true
///     }
///     fn inverse(&self, change: &i64) -> Option<i64> {
///         Some(-change)
///     }
/// }
/// let mut ann = Shared::new(Id::new("ann"), Votes(0));
/// let mut ben = Shared::new(Id::new("ben"), Votes(0));
/// ann.change(2, false);
/// ben.change(5, false);
/// // The server decides that Ben's message comes first, and gives both to both.
/// let order = [ben.outgoing().unwrap(), ann.outgoing().unwrap()];
/// for message in order {
///     ann.receive(message.clone());
///     ben.receive(message);
/// }
/// assert_eq!((ann.data(), ben.data()), (&Votes(7), &Votes(7)));
/// // Undo takes back only what Ann did.
/// ann.undo();
/// assert_eq!(ann.data(), &Votes(5));
/// ```
#[derive(Clone, Debug)]
pub struct Shared<T: Joint> {
    site: Id,
    /// What everyone has.
    common: T,
    /// The same with the user's changes that nobody else has.
    now: T,
    version: u64,
    recent: VecDeque<Vec<T::Change>>,
    numbers: BTreeMap<Id, u64>,
    sent: Option<OnItsWay<T::Change>>,
    waiting: Vec<T::Change>,
    /// What takes the user's steps back, the last one first.
    undo: VecDeque<Vec<T::Change>>,
    redo: VecDeque<Vec<T::Change>>,
    /// Whether a change of the user that nobody has yet lost its effect.
    lost: bool,
}

/// Moves two rows of changes for the same state past each other: `later` as it is after `earlier`,
/// and the other way round.
fn cross<T: Joint>(later: &[T::Change], earlier: &[T::Change]) -> (Vec<T::Change>, Vec<T::Change>) {
    match (later, earlier) {
        ([], _) | (_, []) => (later.to_vec(), earlier.to_vec()),
        ([own], [other]) => (T::after(own, other, true), T::after(other, own, false)),
        ([own], _) => {
            let (first, second) = earlier.split_at(earlier.len() / 2);
            let (own, mut out) = cross::<T>(std::slice::from_ref(own), first);
            let (own, mut rest) = cross::<T>(&own, second);
            out.append(&mut rest);
            (own, out)
        }
        _ => {
            let (first, second) = later.split_at(later.len() / 2);
            let (mut out, earlier) = cross::<T>(first, earlier);
            let (mut rest, earlier) = cross::<T>(second, &earlier);
            out.append(&mut rest);
            (out, earlier)
        }
    }
}

/// Whether a message is more than one that [`Shared::outgoing`] gives.
fn too_much<T: Joint>(changes: &[T::Change]) -> bool {
    changes.len() > CHANGES || changes.len() > 1 && weight::<T>(changes) > WEIGHT
}

fn weight<T: Joint>(changes: &[T::Change]) -> usize {
    let weights = changes.iter().map(T::weight);
    weights.fold(0, usize::saturating_add)
}

/// Whether moving changes past these steps takes long. It depends only on what everyone has.
fn too_far<'a, T: Joint>(
    changes: &[T::Change],
    steps: impl Iterator<Item = &'a Vec<T::Change>>,
) -> bool
where
    T::Change: 'a,
{
    let (count, own) = (changes.len(), weight::<T>(changes));
    let (mut pairs, mut work) = (0_usize, 0_usize);
    for step in steps {
        pairs = pairs.saturating_add(count.saturating_mul(step.len()));
        let one = count.saturating_mul(weight::<T>(step));
        let other = own.saturating_mul(step.len());
        work = work.saturating_add(one).saturating_add(other);
        if pairs > PAIRS || work > WORK {
            return true;
        }
    }
    false
}

/// What leads from a state with the changes `had` to one with `has`.
fn difference<T: Joint>(mut state: T, had: Vec<T::Change>, has: Vec<T::Change>) -> Vec<T::Change> {
    let same = had.iter().zip(&has).take_while(|(a, b)| a == b).count();
    for change in &had[..same] {
        state.apply(change);
    }
    let mut out = VecDeque::new();
    for change in &had[same..] {
        let back = state.inverse(change);
        if state.apply(change)
            && let Some(back) = back
        {
            out.push_front(back);
        }
    }
    out.extend(has.into_iter().skip(same));
    out.into()
}

/// Makes changes and gives those that fit, whether some did not, and what takes these back from a
/// state with all of them. Those after such a one were made for a state with it, so they are moved
/// to one without it.
fn make<T: Joint>(
    state: &mut T,
    changes: Vec<T::Change>,
) -> (Vec<T::Change>, bool, Vec<T::Change>) {
    let mut out = Vec::with_capacity(changes.len());
    let mut left: VecDeque<_> = changes.into();
    let (mut lost, mut gone) = (false, Vec::new());
    while let Some(change) = left.pop_front() {
        if state.apply(&change) {
            out.push(change);
            continue;
        }
        lost = true;
        if let Some(back) = state.inverse(&change) {
            let (rest, mut back) = cross::<T>(left.make_contiguous(), &[back]);
            left = rest.into();
            gone.append(&mut back);
        }
    }
    (out, lost, gone)
}

/// Drops the oldest steps of the user where moving so many changes of others past all of them takes long.
fn forget<C>(steps: &mut VecDeque<Vec<C>>, others: usize) {
    let mut left = BACK / others.max(1);
    let near = steps.iter().take_while(|step| {
        let fits = step.len() <= left;
        left = left.saturating_sub(step.len());
        fits
    });
    let count = near.count();
    steps.truncate(count);
}

impl<T: Joint> Shared<T> {
    /// Something that everyone begins with alike. `site` names this window among all that are open;
    /// the same person in two windows has two.
    pub fn new(site: Id, data: T) -> Shared<T> {
        let start = Snapshot {
            data,
            version: 0,
            recent: Vec::new(),
            numbers: BTreeMap::new(),
        };
        Shared::join(site, start)
    }

    /// Joins others at the state that one of them, or the server, has. The host then gives every
    /// message that came after it to [`Shared::receive`].
    pub fn join(site: Id, mut start: Snapshot<T>) -> Shared<T> {
        let past = start.recent.len().saturating_sub(BEHIND);
        start.recent.drain(..past);
        Shared {
            site,
            now: start.data.clone(),
            common: start.data,
            version: start.version,
            recent: start.recent.into(),
            numbers: start.numbers,
            sent: None,
            waiting: Vec::new(),
            undo: VecDeque::new(),
            redo: VecDeque::new(),
            lost: false,
        }
    }

    /// What everyone has, for someone who joins and to store it.
    pub fn snapshot(&self) -> Snapshot<T> {
        Snapshot {
            data: self.common.clone(),
            version: self.version,
            recent: self.recent.iter().cloned().collect(),
            numbers: self.numbers.clone(),
        }
    }

    /// The window that this is.
    pub fn site(&self) -> &Id {
        &self.site
    }

    /// The thing as the user sees it, with their own changes that are still on their way.
    pub fn data(&self) -> &T {
        &self.now
    }

    /// Whether everyone has all changes of the user.
    pub fn is_settled(&self) -> bool {
        self.sent.is_none() && self.waiting.is_empty()
    }

    /// The user changes something. `joined` makes it one step of undo with the change before, such
    /// as for the next letter of a word. `false` if it does not fit; then nothing changes.
    pub fn change(&mut self, change: T::Change, joined: bool) -> bool {
        let inverse = self.now.inverse(&change);
        if !self.now.apply(&change) {
            return false;
        }
        self.waiting.push(change);
        self.redo.clear();
        if let Some(inverse) = inverse {
            match self.undo.front_mut().filter(|_| joined) {
                Some(step) => step.insert(0, inverse),
                None => self.undo.push_front(vec![inverse]),
            }
            self.undo.truncate(STEPS);
        }
        true
    }

    /// The component changes something by itself after a change of the user, such as the room that a text
    /// needs. It belongs to the user's last step and is none of its own. `false` if it does not fit.
    pub fn settle(&mut self, change: T::Change) -> bool {
        let inverse = self.now.inverse(&change);
        if !self.now.apply(&change) {
            return false;
        }
        self.waiting.push(change);
        if let (Some(inverse), Some(step)) = (inverse, self.undo.front_mut()) {
            step.insert(0, inverse);
        }
        true
    }

    /// Takes the user's last step back, and nothing of the others. Gives the changes that it made.
    pub fn undo(&mut self) -> Vec<T::Change> {
        self.step(true)
    }

    /// Does the user's step again.
    pub fn redo(&mut self) -> Vec<T::Change> {
        self.step(false)
    }

    /// Whether there are steps to take back and to do again.
    pub fn steps(&self) -> (bool, bool) {
        (!self.undo.is_empty(), !self.redo.is_empty())
    }

    /// Whether changes of the user went since the last call, because they do not fit any more what
    /// others did: a limit is reached, or what they change is gone. A view then says so.
    pub fn lost(&mut self) -> bool {
        std::mem::take(&mut self.lost)
    }

    fn step(&mut self, back: bool) -> Vec<T::Change> {
        // A step of which others left nothing would seem to do nothing.
        loop {
            let from = if back { &mut self.undo } else { &mut self.redo };
            let Some(step) = from.pop_front() else {
                return Vec::new();
            };
            let mut made = Vec::with_capacity(step.len());
            let mut other = Vec::with_capacity(step.len());
            for change in step {
                let inverse = self.now.inverse(&change);
                if self.now.apply(&change) {
                    other.splice(0..0, inverse);
                    made.push(change);
                }
            }
            if made.is_empty() {
                continue;
            }
            let to = if back { &mut self.redo } else { &mut self.undo };
            if !other.is_empty() {
                to.push_front(other);
            }
            self.waiting.extend(made.iter().cloned());
            return made;
        }
    }

    /// The message that the host sends now. `None` while the last one is on its way, so that there
    /// is only one at a time, and if there is nothing to tell.
    pub fn outgoing(&mut self) -> Option<Sent<T::Change>> {
        if self.sent.is_some() || self.waiting.is_empty() {
            return None;
        }
        let number = self.numbers.get(&self.site).copied().unwrap_or(0) + 1;
        // What was made without a network can be much. The rest follows once this has its place.
        let mut weight = 0_usize;
        let fits = self.waiting.iter().take(CHANGES).take_while(|change| {
            weight = weight.saturating_add(T::weight(change));
            weight <= WEIGHT
        });
        let mut count = fits.count().max(1);
        // Others may make the thing larger before the message comes to them.
        while count > 1 && self.now.cost(&self.waiting[..count]) > COST / 2 {
            count /= 2;
        }
        let rest = self.waiting.split_off(count);
        let changes = std::mem::replace(&mut self.waiting, rest);
        self.sent = Some(OnItsWay {
            number,
            base: self.version,
            original: changes.clone(),
            changes: changes.into_iter().map(|change| (change, true)).collect(),
            odd: false,
        });
        self.again()
    }

    /// The message that is on its way, to send it once more after the network was gone. One that
    /// comes twice counts once.
    pub fn again(&self) -> Option<Sent<T::Change>> {
        let sent = self.sent.as_ref()?;
        Some(Sent {
            site: self.site.clone(),
            number: sent.number,
            base: sent.base,
            changes: sent.original.clone(),
        })
    }

    /// Takes a message in the common order, the own ones too.
    ///
    /// A server that keeps the thing gives each message to its own copy first, checks that `site` is the
    /// window that sent it, and passes on only what is [`Received::Others`] or [`Received::Late`]. Then a
    /// message that claims to know steps that nobody made does not send everyone back to the beginning, and
    /// who sent one too late still learns of it.
    ///
    /// No message takes long: one with more changes than [`Shared::outgoing`] ever gives, or with too many
    /// for those that it did not know, is [`Received::Late`] for everyone.
    pub fn receive(&mut self, message: Sent<T::Change>) -> Received<T::Change> {
        let known = self.numbers.get(&message.site).copied().unwrap_or(0);
        if message.number <= known {
            return Received::Known;
        }
        if message.base > self.version || message.number > known + 1 {
            return Received::Gap;
        }
        if too_much::<T>(&message.changes) {
            return Received::Late;
        }
        let own = message.site == self.site;
        let behind = usize::try_from(self.version - message.base).unwrap_or(usize::MAX);
        if behind > self.recent.len() {
            // Who joined with a shorter past cannot know what the others make of it.
            if self.recent.len() < BEHIND {
                return Received::Gap;
            }
            return self.late(&message);
        }
        let unknown = self.recent.iter().skip(self.recent.len() - behind);
        let costly = message.changes.len() > 1 && self.common.cost(&message.changes) > COST;
        if costly || too_far::<T>(&message.changes, unknown.clone()) {
            return self.late(&message);
        }
        let mut changes = message.changes;
        for step in unknown {
            changes = cross::<T>(&changes, step).0;
        }
        let odd = self.sent.as_ref().is_some_and(|sent| own && sent.odd);
        let before = odd.then(|| self.common.clone());
        let mut changes = make(&mut self.common, changes).0;
        self.version += 1;
        self.numbers.insert(message.site, message.number);
        self.recent.push_back(changes.clone());
        if self.recent.len() > BEHIND {
            self.recent.pop_front();
        }
        if own {
            let sent = self.sent.take();
            // With changes that did not fit for a while, everyone may have them a little different.
            let shift = before.zip(sent).map(|(state, sent)| {
                let had = sent.changes.into_iter().filter(|(_, fits)| *fits);
                difference(state, had.map(|(change, _)| change).collect(), changes)
            });
            let shift = self.replay(shift.unwrap_or_default());
            return if shift.is_empty() {
                Received::Own
            } else {
                Received::Others(shift)
            };
        }
        if let Some(sent) = &mut self.sent {
            changes = sent.pass::<T>(changes);
        }
        (self.waiting, changes) = cross::<T>(&self.waiting, &changes);
        for steps in [&mut self.undo, &mut self.redo] {
            forget(steps, changes.len());
            let mut others = changes.clone();
            for step in steps.iter_mut() {
                step.retain_mut(|change| {
                    let kept = |change: T::Change, other| T::kept(&change, other);
                    let rest = others.iter().try_fold(change.clone(), kept);
                    rest.map(|rest| *change = rest).is_some()
                });
                (*step, others) = cross::<T>(step, &others);
            }
            steps.retain(|step| !step.is_empty());
        }
        changes.append(&mut self.replay(Vec::new()));
        Received::Others(changes)
    }

    /// Nobody takes this message. If it is the one of this window that is on its way, its changes wait
    /// again. A copy of an earlier one that comes twice changes nothing.
    fn late(&mut self, message: &Sent<T::Change>) -> Received<T::Change> {
        let own = message.site == self.site;
        if let Some(sent) = self.sent.take_if(|sent| own && sent.base == message.base) {
            let fit = sent.changes.into_iter().filter(|(_, fits)| *fits);
            self.waiting.splice(0..0, fit.map(|(change, _)| change));
        }
        Received::Late
    }

    /// The user's changes that nobody has, on what everyone has. Gives what is different for the user
    /// because some do not fit any more, or fit again. `shift` is what is different already, for a state
    /// with all that fitted in the message on its way.
    fn replay(&mut self, mut shift: Vec<T::Change>) -> Vec<T::Change> {
        self.now = self.common.clone();
        if let Some(sent) = &mut self.sent {
            let mut left = Vec::with_capacity(sent.changes.len());
            for (change, fitted) in std::mem::take(&mut sent.changes) {
                let (own, rest) = cross::<T>(&[change], &shift);
                if fitted {
                    shift = rest;
                }
                let mut own: VecDeque<_> = own.into();
                while let Some(change) = own.pop_front() {
                    let back = self.now.inverse(&change);
                    let fits = self.now.apply(&change);
                    left.push((change.clone(), fits));
                    // The parts behind it are for a state with it.
                    if !fits && let Some(back) = back {
                        let (parts, mut back) = cross::<T>(own.make_contiguous(), &[back]);
                        own = parts.into();
                        if fitted {
                            shift.append(&mut back);
                        }
                    }
                    if fits && !fitted {
                        shift.push(change);
                    }
                    self.lost |= fitted && !fits;
                    sent.odd |= !fits;
                }
            }
            sent.changes = left;
        }
        (self.waiting, shift) = cross::<T>(&self.waiting, &shift);
        let (made, lost, mut gone) = make(&mut self.now, std::mem::take(&mut self.waiting));
        self.waiting = made;
        self.lost |= lost;
        shift.append(&mut gone);
        if !shift.is_empty() {
            for steps in [&mut self.undo, &mut self.redo] {
                forget(steps, shift.len());
                let mut shift = shift.clone();
                for step in steps.iter_mut() {
                    (*step, shift) = cross::<T>(step, &shift);
                }
                steps.retain(|step| !step.is_empty());
            }
        }
        shift
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A place for one word, for which the last one counts.
    #[derive(Clone, Debug, Default, PartialEq)]
    struct Label(BTreeMap<u8, String>);

    impl Joint for Label {
        type Change = (u8, String);

        fn apply(&mut self, change: &Self::Change) -> bool {
            change.1 != "bad" && {
                self.0.insert(change.0, change.1.clone());
                true
            }
        }

        fn inverse(&self, change: &Self::Change) -> Option<Self::Change> {
            let before = self.0.get(&change.0).cloned().unwrap_or_default();
            Some((change.0, before))
        }

        fn same(change: &Self::Change, other: &Self::Change) -> bool {
            change.0 == other.0
        }
    }

    fn two() -> [Shared<Label>; 2] {
        ["a", "b"].map(|site| Shared::new(Id::new(site), Label::default()))
    }

    fn set(at: u8, word: &str) -> (u8, String) {
        (at, word.to_owned())
    }

    #[test]
    fn coe010_the_last_change_in_the_common_order_counts_for_everyone() {
        let [mut a, mut b] = two();
        assert!(a.change(set(0, "from a"), false) && b.change(set(0, "from b"), false));
        let (first, second) = (b.outgoing().unwrap(), a.outgoing().unwrap());
        assert!(a.outgoing().is_none());
        // Until the own message comes back, each sees their own change on top.
        assert_eq!(
            a.receive(first.clone()),
            Received::Others(first.changes.clone())
        );
        assert_eq!(a.data().0[&0], "from a");
        assert_eq!(b.receive(first.clone()), Received::Own);
        for side in [&mut a, &mut b] {
            side.receive(second.clone());
            assert_eq!(side.data().0[&0], "from a");
            assert!(side.is_settled());
            assert_eq!(side.receive(first.clone()), Received::Known);
        }
    }

    #[test]
    fn coe011_undo_takes_back_only_the_own_steps() {
        let [mut a, mut b] = two();
        a.change(set(0, "x"), false);
        a.change(set(1, "y"), true);
        b.change(set(2, "z"), false);
        for message in [a.outgoing().unwrap(), b.outgoing().unwrap()] {
            a.receive(message.clone());
            b.receive(message);
        }
        assert_eq!(a.undo().len(), 2);
        assert_eq!(a.steps(), (false, true));
        assert_eq!((&*a.data().0[&0], &*a.data().0[&2]), ("", "z"));
        assert_eq!(a.redo().len(), 2);
        assert_eq!(a.data().0[&1], "y");
        // What the other one has set anew stays as they set it.
        b.change(set(0, "theirs"), false);
        for message in [a.outgoing().unwrap(), b.outgoing().unwrap()] {
            a.receive(message.clone());
            b.receive(message);
        }
        assert_eq!(a.undo(), [set(1, "")]);
        assert_eq!(a.data().0[&0], "theirs");
    }

    #[test]
    fn coe012_who_joins_and_what_goes_wrong() {
        let [mut a, mut b] = two();
        b.change(set(3, "slow"), false);
        let slow = b.outgoing().unwrap();
        for n in 0..3 {
            a.change(set(0, &n.to_string()), false);
            let message = a.outgoing().unwrap();
            // The network lost it and the host sends it again: once is enough.
            assert_eq!(a.again().as_ref(), Some(&message));
            assert_eq!(a.receive(message), Received::Own);
        }
        // Who joins knows what a message that is under way did not know.
        let mut c = Shared::join(Id::new("c"), a.snapshot());
        assert!(matches!(c.receive(slow.clone()), Received::Others(_)));
        a.receive(slow);
        assert_eq!(a.data(), c.data());
        // A message before it is missing.
        let odd = |number, base| Sent {
            site: Id::new("d"),
            number,
            base,
            changes: vec![set(0, "odd")],
        };
        assert_eq!(a.receive(odd(2, 0)), Received::Gap);
        assert_eq!(a.receive(odd(1, 99)), Received::Gap);
        // What does not fit is left out by everyone.
        assert!(!a.change(set(0, "bad"), false) && a.is_settled());
        let bad = Sent {
            changes: vec![set(0, "bad")],
            ..odd(1, 0)
        };
        assert_eq!(a.receive(bad), Received::Others(Vec::new()));
    }

    #[test]
    fn sec006_no_message_takes_long() {
        let many = |site: &str, number, base, count| Sent {
            site: Id::new(site),
            number,
            base,
            changes: vec![set(0, "x"); count],
        };
        let [mut a, mut b] = two();
        // More than any window sends.
        for side in [&mut a, &mut b] {
            assert_eq!(side.receive(many("c", 1, 0, CHANGES + 1)), Received::Late);
        }
        b.change(set(1, "late"), false);
        for _ in 1..CHANGES {
            b.change(set(2, "late"), false);
        }
        let late = b.outgoing().unwrap();
        for number in 1..=4 {
            for side in [&mut a, &mut b] {
                let message = many("c", number, number - 1, CHANGES);
                assert!(matches!(side.receive(message), Received::Others(_)));
            }
        }
        // Each is small enough, but not both together. It goes again, and a second copy does no harm.
        assert_eq!(a.receive(late.clone()), Received::Late);
        assert_eq!(b.receive(late.clone()), Received::Late);
        let again = b.outgoing().unwrap();
        b.change(set(3, "more"), false);
        assert_eq!(b.receive(late.clone()), Received::Late);
        assert_eq!(a.receive(late), Received::Late);
        a.receive(again.clone());
        assert_eq!(b.receive(again), Received::Own);
        let more = b.outgoing().unwrap();
        a.receive(more.clone());
        b.receive(more);
        assert_eq!(a.data(), b.data());
        assert_eq!((&*a.data().0[&1], &*a.data().0[&3]), ("late", "more"));
    }

    #[test]
    fn sec006_what_was_made_without_a_network_goes_in_parts() {
        let [mut a, mut b] = two();
        for n in 0..500 {
            a.change(set(0, &n.to_string()), n % 2 == 1);
        }
        let mut sizes = Vec::new();
        while let Some(message) = a.outgoing() {
            sizes.push(message.changes.len());
            assert_eq!(a.receive(message.clone()), Received::Own);
            b.receive(message);
        }
        assert_eq!(sizes, [200, 200, 100]);
        assert_eq!(a.data(), b.data());
        // Many changes of others leave the newest steps to take back.
        forget(&mut a.undo, 1);
        assert_eq!(a.undo.len(), 250);
        forget(&mut a.undo, 5_000);
        assert_eq!(a.undo.len(), 25);
    }

    #[test]
    fn coe013_a_message_from_long_ago_is_sent_again() {
        let [mut a, mut b] = two();
        b.change(set(1, "late"), false);
        let late = b.outgoing().unwrap();
        for n in 0..=BEHIND {
            a.change(set(0, &n.to_string()), false);
            let message = a.outgoing().unwrap();
            a.receive(message.clone());
            b.receive(message);
        }
        assert_eq!(a.receive(late.clone()), Received::Late);
        assert_eq!(b.receive(late), Received::Late);
        let again = b.outgoing().unwrap();
        a.receive(again.clone());
        assert_eq!(b.receive(again), Received::Own);
        assert_eq!((a.data(), &*a.data().0[&1]), (b.data(), "late"));
    }
}
