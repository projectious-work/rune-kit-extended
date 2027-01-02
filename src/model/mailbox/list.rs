//! The messages by day, the newest first, with those of a thread together.

use std::collections::{BTreeSet, HashMap, HashSet};

use std::sync::atomic::{AtomicU64, Ordering};

use super::mail::MailSummary;
use crate::model::base::{Id, ModelError};
use crate::model::time::{Instant, Zone};

/// The last number that a change of any list got.
static CHANGES: AtomicU64 = AtomicU64::new(0);

const DAY: i64 = 24 * 60 * 60_000;

/// A line of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MailRow {
    /// A day, counted from 1970-01-01, above its messages.
    Day(i64),
    /// A thread of several messages. It stands on the day of its newest one, which is the message
    /// with this number.
    Thread(usize),
    /// The message with this number.
    Mail {
        /// Its place in [`MailList::mails`].
        number: usize,
        /// Whether it stands below its open thread.
        inner: bool,
    },
}

/// A line that the user can be at. Unlike the number of a row it stays the same when messages come
/// and go.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum MailPlace {
    /// A thread of several messages.
    Thread(Id),
    /// A message.
    Mail(Id),
}

/// What is known of a thread as a whole.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct MailThread {
    /// The places of its messages in [`MailList::mails`], the newest first.
    pub members: Vec<usize>,
    /// How many of them the user has not read.
    pub unread: usize,
    /// How many of them the user wants to come back to.
    pub flagged: usize,
    /// How many of them have files.
    pub attachments: usize,
}

impl MailThread {
    fn join(&mut self, mail: &MailSummary) {
        self.unread += usize::from(mail.unread);
        self.flagged += usize::from(mail.flagged);
        self.attachments += usize::from(mail.attachments);
    }

    fn leave(&mut self, mail: &MailSummary) {
        self.unread -= usize::from(mail.unread);
        self.flagged -= usize::from(mail.flagged);
        self.attachments -= usize::from(mail.attachments);
    }
}

/// The messages of a mailbox and the lines in which they stand.
///
/// ```
/// # use rune_kit_extended::model::mailbox::{MailAddress, MailList, MailRow, MailSummary};
/// # use rune_kit_extended::model::time::{Instant, Zone};
/// let at = Instant::parse("2027-01-02T09:30:00Z").unwrap();
/// let mira = MailAddress::new("mira@bakery.example").named("Mira Vale");
/// let mut list = MailList::new(Zone::utc());
/// list.set(vec![
///     MailSummary::new("2", mira.clone(), "Re: Rye bread", at).thread("bread"),
///     MailSummary::new("1", mira, "Rye bread", at).thread("bread"),
/// ])?;
/// // The day and the closed thread.
/// assert!(matches!(list.rows(), [MailRow::Day(_), MailRow::Thread(0)]));
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[derive(Clone, Debug)]
pub struct MailList {
    zone: Zone,
    mails: Vec<MailSummary>,
    numbers: HashMap<Id, usize>,
    threads: HashMap<Id, MailThread>,
    open: BTreeSet<Id>,
    rows: Vec<MailRow>,
    unread: usize,
    revision: u64,
}

impl MailList {
    /// An empty list. The zone says which messages came on the same day.
    pub fn new(zone: Zone) -> MailList {
        MailList {
            zone,
            mails: Vec::new(),
            numbers: HashMap::new(),
            threads: HashMap::new(),
            open: BTreeSet::new(),
            rows: Vec::new(),
            unread: 0,
            revision: 0,
        }
    }

    /// Shows these messages instead, in any order. Two with one identity change nothing. Open threads
    /// stay open.
    pub fn set(&mut self, mails: Vec<MailSummary>) -> Result<(), ModelError> {
        let mut ids = HashSet::with_capacity(mails.len());
        if let Some(twice) = mails.iter().find(|mail| !ids.insert(&mail.id)) {
            return Err(ModelError::DuplicateId {
                id: twice.id.clone(),
            });
        }
        drop(ids);
        self.mails = mails;
        self.arrange();
        Ok(())
    }

    /// Adds messages, or replaces those with the same identity, such as one that was read now.
    pub fn put(&mut self, mails: impl IntoIterator<Item = MailSummary>) {
        let mut moved = false;
        for mail in mails {
            match self.numbers.get(&mail.id) {
                Some(&number) => {
                    let old = &self.mails[number];
                    moved |= old.at != mail.at || old.thread != mail.thread;
                    // All are counted again after one moved.
                    if !moved {
                        let all = mail.thread.as_ref().and_then(|t| self.threads.get_mut(t));
                        if let Some(all) = all {
                            all.leave(old);
                            all.join(&mail);
                        }
                        self.unread -= usize::from(old.unread);
                        self.unread += usize::from(mail.unread);
                    }
                    self.mails[number] = mail;
                }
                None => {
                    moved = true;
                    self.numbers.insert(mail.id.clone(), self.mails.len());
                    self.mails.push(mail);
                }
            }
        }
        if moved {
            self.arrange();
        } else {
            self.revise();
        }
    }

    /// Takes messages away. Unknown ones are left out.
    pub fn remove<'i>(&mut self, ids: impl IntoIterator<Item = &'i Id>) {
        let gone: HashSet<&Id> = ids.into_iter().collect();
        let before = self.mails.len();
        self.mails.retain(|mail| !gone.contains(&mail.id));
        if self.mails.len() != before {
            self.arrange();
        }
    }

    /// The messages, the newest first.
    pub fn mails(&self) -> &[MailSummary] {
        &self.mails
    }

    /// A message by its identity.
    pub fn get(&self, id: &Id) -> Option<&MailSummary> {
        self.numbers.get(id).map(|&number| &self.mails[number])
    }

    /// The lines from the top.
    pub fn rows(&self) -> &[MailRow] {
        &self.rows
    }

    /// Goes up with every change, so that a view knows when to draw again. Two lists that were changed
    /// never have the same one, unless one is an unchanged copy of the other.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// How many messages the user has not read.
    pub fn unread(&self) -> usize {
        self.unread
    }

    /// A thread of several messages. One with a single message is none.
    pub fn thread(&self, thread: &Id) -> Option<&MailThread> {
        self.threads.get(thread).filter(|t| t.members.len() > 1)
    }

    /// Whether the messages of a thread show.
    pub fn is_open(&self, thread: &Id) -> bool {
        self.open.contains(thread)
    }

    /// Shows the messages of a thread, or only the thread.
    pub fn set_open(&mut self, thread: &Id, open: bool) {
        let changed = if open {
            self.open.insert(thread.clone())
        } else {
            self.open.remove(thread)
        };
        if changed {
            self.line_up();
        }
    }

    /// The day of an instant in the zone of the list, counted from 1970-01-01.
    pub fn day(&self, at: Instant) -> i64 {
        self.zone.wall_millis(at).div_euclid(DAY)
    }

    /// The minutes since midnight in the zone of the list.
    pub(crate) fn minutes(&self, at: Instant) -> i64 {
        self.zone.wall_millis(at).rem_euclid(DAY) / 60_000
    }

    /// Where a row stands; `None` for a day.
    pub fn place(&self, row: usize) -> Option<MailPlace> {
        match *self.rows.get(row)? {
            MailRow::Day(_) => None,
            MailRow::Thread(number) => self.mails[number].thread.clone().map(MailPlace::Thread),
            MailRow::Mail { number, .. } => Some(MailPlace::Mail(self.mails[number].id.clone())),
        }
    }

    /// The row of a place. That of a message in a closed thread is the row of the thread.
    pub fn row(&self, place: &MailPlace) -> Option<usize> {
        let (thread, number) = match place {
            MailPlace::Thread(thread) => {
                let first = *self.thread(thread)?.members.first()?;
                (true, first)
            }
            MailPlace::Mail(id) => {
                let number = *self.numbers.get(id)?;
                let own = self.mails[number].thread.as_ref();
                match own.and_then(|own| Some((own, self.thread(own)?))) {
                    Some((own, all)) if !self.is_open(own) => (true, *all.members.first()?),
                    _ => (false, number),
                }
            }
        };
        self.rows.iter().position(|row| match *row {
            MailRow::Thread(own) => thread && own == number,
            MailRow::Mail { number: own, .. } => !thread && own == number,
            MailRow::Day(_) => false,
        })
    }

    /// The messages of a place: one, or all of a thread.
    pub fn members(&self, place: &MailPlace) -> Vec<Id> {
        match place {
            MailPlace::Mail(id) => self.get(id).map(|m| m.id.clone()).into_iter().collect(),
            MailPlace::Thread(thread) => {
                let all = self.thread(thread).map_or(&[][..], |all| &all.members);
                all.iter().map(|&at| self.mails[at].id.clone()).collect()
            }
        }
    }

    /// Sorts the messages and finds their threads and lines again.
    fn arrange(&mut self) {
        self.mails.sort_by_key(|mail| std::cmp::Reverse(mail.at));
        self.numbers.clear();
        let all = self.mails.iter().enumerate();
        self.numbers.extend(all.map(|(at, m)| (m.id.clone(), at)));
        self.count_threads();
        let threads = &self.threads;
        self.open.retain(|thread| threads.contains_key(thread));
        self.line_up();
    }

    fn count_threads(&mut self) {
        self.threads.clear();
        self.unread = self.mails.iter().filter(|mail| mail.unread).count();
        for (number, mail) in self.mails.iter().enumerate() {
            let Some(thread) = &mail.thread else { continue };
            let all = self.threads.entry(thread.clone()).or_default();
            all.members.push(number);
            all.join(mail);
        }
    }

    fn revise(&mut self) {
        self.revision = CHANGES.fetch_add(1, Ordering::Relaxed) + 1;
    }

    fn line_up(&mut self) {
        let mut rows = Vec::with_capacity(self.mails.len() + 64);
        let mut last = None;
        for (number, mail) in self.mails.iter().enumerate() {
            let own = mail.thread.as_ref();
            let all = own.and_then(|own| Some((own, self.thread(own)?)));
            // The older messages of a thread stand with its newest one.
            if all.is_some_and(|(_, all)| all.members.first() != Some(&number)) {
                continue;
            }
            let day = self.day(mail.at);
            if last.replace(day) != Some(day) {
                rows.push(MailRow::Day(day));
            }
            let Some((thread, all)) = all else {
                rows.push(MailRow::Mail {
                    number,
                    inner: false,
                });
                continue;
            };
            rows.push(MailRow::Thread(number));
            if self.is_open(thread) {
                let inner = all.members.iter();
                rows.extend(inner.map(|&number| MailRow::Mail {
                    number,
                    inner: true,
                }));
            }
        }
        self.rows = rows;
        self.revise();
    }
}
