//! What a mailbox remembers.

use std::cell::Cell;
use std::collections::{BTreeMap, HashSet};

use rune_kit::SwipeState;

use super::letter::Shown;
use crate::model::base::{Id, ModelError};
use crate::model::mailbox::{MailColleague, MailLetter, MailList, MailPlace, MailRow, MailSummary};
use crate::model::time::{Instant, Zone};
use crate::view::patterns::Fold;

/// How the open message stands.
pub(super) enum Letter {
    Loading,
    Failed(String),
    Ready(Box<Shown>),
}

/// The messages that a button is for. A large selection is not copied for each button.
#[derive(Clone)]
pub(super) enum Meant {
    Selection,
    These(Vec<Id>),
}

/// The state of a [`MailboxView`](super::MailboxView). The host keeps it and passes on every change
/// of the messages.
pub struct MailboxState {
    pub(super) key: String,
    list: MailList,
    selected: HashSet<Id>,
    /// Where the keys stand.
    pub(super) cursor: Option<MailPlace>,
    /// Where a selection of several rows began.
    pub(super) anchor: Option<MailPlace>,
    open: Option<(Id, Letter)>,
    /// The open message was taken away while the user had it before them.
    pub(super) lost: bool,
    /// Whether the selected messages all have a flag, and whether one of them is unread, until
    /// something changes.
    told: Cell<Option<[bool; 2]>>,
    colleagues: BTreeMap<Id, Vec<MailColleague>>,
    pub(super) now: Option<Instant>,
    pub(super) swipe: SwipeState<MailPlace>,
    /// The tools above the list and above the message.
    pub(super) tools: Fold,
    pub(super) letter_tools: Fold,
}

impl MailboxState {
    /// An empty mailbox. `key` starts the keys of the elements; the zone says which messages came on
    /// the same day.
    pub fn new(key: impl Into<String>, zone: Zone) -> MailboxState {
        MailboxState {
            key: key.into(),
            list: MailList::new(zone),
            selected: HashSet::new(),
            cursor: None,
            anchor: None,
            open: None,
            lost: false,
            told: Cell::new(None),
            colleagues: BTreeMap::new(),
            now: None,
            swipe: SwipeState::new(),
            tools: Fold::default(),
            letter_tools: Fold::default(),
        }
    }

    /// The messages.
    pub fn list(&self) -> &MailList {
        &self.list
    }

    /// Shows these messages instead, such as those of another folder. What is open or selected stays
    /// so if it is among them. Two with one identity change nothing.
    pub fn set(&mut self, mails: Vec<MailSummary>) -> Result<(), ModelError> {
        let near = self.cursor_row();
        self.list.set(mails)?;
        self.settle(near);
        Ok(())
    }

    /// Adds messages, or replaces those with the same identity.
    pub fn put(&mut self, mails: impl IntoIterator<Item = MailSummary>) {
        let near = self.cursor_row();
        self.list.put(mails);
        self.settle(near);
    }

    /// Takes messages away. The keys go on from the one that follows, and an open one closes.
    pub fn remove<'i>(&mut self, ids: impl IntoIterator<Item = &'i Id>) {
        let near = self.cursor_row();
        self.list.remove(ids);
        self.settle(near);
    }

    /// Shows the messages of a thread, or only the thread.
    pub fn set_open(&mut self, thread: &Id, open: bool) {
        self.list.set_open(thread, open);
    }

    /// Says what time it is, for the words "today" and "yesterday". Without it days have dates only.
    pub fn set_now(&mut self, now: Instant) {
        self.now = Some(now);
    }

    /// The selected messages, the newest first.
    pub fn selected(&self) -> Vec<Id> {
        self.in_order(|id| self.selected.contains(id))
    }

    /// Selects these messages and no others. Unknown ones are left out.
    pub fn select(&mut self, ids: impl IntoIterator<Item = Id>) {
        let known = ids.into_iter().filter(|id| self.list.get(id).is_some());
        self.selected = known.collect();
        self.told.set(None);
    }

    /// The open message.
    pub fn opened(&self) -> Option<&Id> {
        self.open.as_ref().map(|(id, _)| id)
    }

    /// Opens a message, which shows as loading until [`Self::show`]. Returns whether it is known.
    pub fn open(&mut self, mail: &Id) -> bool {
        if self.list.get(mail).is_none() {
            return false;
        }
        let place = MailPlace::Mail(mail.clone());
        if self.cursor.as_ref().and_then(|c| self.list.row(c)) != self.list.row(&place) {
            self.cursor = Some(place);
        }
        self.open = Some((mail.clone(), Letter::Loading));
        self.lost = false;
        true
    }

    /// Closes the open message.
    pub fn close(&mut self) {
        self.open = None;
    }

    /// Shows the message that the user opened. One that is not open any more changes nothing.
    /// Returns whether it shows. A text that is too long shows its beginning.
    pub fn show(&mut self, letter: MailLetter) -> bool {
        let key = format!("{}/letter", self.key);
        let Some((_, place)) = self.open.as_mut().filter(|(id, _)| *id == letter.mail) else {
            return false;
        };
        let mut shown = Shown::new(key, letter);
        // What the user wanted for this message holds for it still.
        if let Letter::Ready(before) = place {
            shown.keep(before);
        }
        *place = Letter::Ready(Box::new(shown));
        true
    }

    /// Says why the open message could not be loaded.
    pub fn failed(&mut self, mail: &Id, reason: impl Into<String>) -> bool {
        let Some((_, place)) = self.open.as_mut().filter(|(id, _)| id == mail) else {
            return false;
        };
        *place = Letter::Failed(reason.into());
        true
    }

    /// The message that shows, once the host passed it on.
    pub fn letter(&self) -> Option<&MailLetter> {
        match &self.open {
            Some((_, Letter::Ready(shown))) => Some(&shown.letter),
            _ => None,
        }
    }

    /// Who else has a message open. An empty list means nobody.
    pub fn set_colleagues(&mut self, mail: &Id, colleagues: Vec<MailColleague>) {
        if colleagues.is_empty() {
            self.colleagues.remove(mail);
        } else {
            self.colleagues.insert(mail.clone(), colleagues);
        }
    }

    /// Who else has a message open.
    pub fn colleagues(&self, mail: &Id) -> &[MailColleague] {
        self.colleagues.get(mail).map_or(&[], Vec::as_slice)
    }

    pub(super) fn shown(&self) -> Option<&Letter> {
        self.open.as_ref().map(|(_, letter)| letter)
    }

    pub(super) fn shown_mut(&mut self) -> Option<&mut Shown> {
        match &mut self.open {
            Some((_, Letter::Ready(shown))) => Some(shown),
            _ => None,
        }
    }

    /// How many of these messages are selected.
    pub(super) fn selected_of(&self, mails: impl IntoIterator<Item = usize>) -> usize {
        let all = self.list.mails();
        let mails = mails.into_iter().filter_map(|number| all.get(number));
        mails.filter(|m| self.selected.contains(&m.id)).count()
    }

    /// Whether none of the messages is without a flag.
    pub(super) fn all_flagged(&self, meant: &Meant) -> bool {
        self.told(meant)[0]
    }

    pub(super) fn any_unread(&self, meant: &Meant) -> bool {
        self.told(meant)[1]
    }

    /// Whether all of them have a flag, and whether one is unread. For a selection of a whole mailbox
    /// the answer is kept.
    fn told(&self, meant: &Meant) -> [bool; 2] {
        let kept = self
            .told
            .get()
            .filter(|_| matches!(meant, Meant::Selection));
        kept.unwrap_or_else(|| {
            let flagged = self.mails_of(meant).all(|mail| mail.flagged);
            let told = [flagged, self.mails_of(meant).any(|mail| mail.unread)];
            if matches!(meant, Meant::Selection) {
                self.told.set(Some(told));
            }
            told
        })
    }

    fn mails_of<'s>(&'s self, meant: &'s Meant) -> Box<dyn Iterator<Item = &'s MailSummary> + 's> {
        match meant {
            Meant::Selection => Box::new(self.selected.iter().filter_map(|id| self.list.get(id))),
            Meant::These(ids) => Box::new(ids.iter().filter_map(|id| self.list.get(id))),
        }
    }

    pub(super) fn any_selected(&self) -> usize {
        self.selected.len()
    }

    fn in_order(&self, take: impl Fn(&Id) -> bool) -> Vec<Id> {
        let mails = self.list.mails().iter().map(|mail| &mail.id);
        mails.filter(|id| take(id)).cloned().collect()
    }

    pub(super) fn all(&self) -> Vec<Id> {
        self.in_order(|_| true)
    }

    pub(super) fn cursor_row(&self) -> Option<usize> {
        self.list.row(self.cursor.as_ref()?)
    }

    /// What an action of the keys is for: the selection, or where the keys stand.
    pub(super) fn meant(&self) -> Meant {
        if self.selected.is_empty() {
            let members = self.cursor.as_ref().map(|at| self.list.members(at));
            return Meant::These(members.unwrap_or_default());
        }
        Meant::Selection
    }

    pub(super) fn ids(&self, meant: &Meant) -> Vec<Id> {
        match meant {
            Meant::Selection => self.selected(),
            Meant::These(ids) => ids.clone(),
        }
    }

    /// Selects every message from one row to another.
    pub(super) fn select_rows(&mut self, from: usize, to: usize) {
        let (first, last) = (from.min(to), from.max(to));
        let mut chosen = HashSet::new();
        for row in first..=last {
            if let Some(place) = self.list.place(row) {
                chosen.extend(self.list.members(&place));
            }
        }
        self.selected = chosen;
        self.told.set(None);
    }

    /// Selects the messages of a place, or not any more if all of them are.
    pub(super) fn toggle(&mut self, place: &MailPlace) {
        self.told.set(None);
        let members = self.list.members(place);
        if members.iter().all(|id| self.selected.contains(id)) {
            for id in &members {
                self.selected.remove(id);
            }
        } else {
            self.selected.extend(members);
        }
    }

    /// What is gone is not open, selected or under the keys any more.
    fn settle(&mut self, near: Option<usize>) {
        self.told.set(None);
        let list = &self.list;
        self.selected.retain(|id| list.get(id).is_some());
        self.colleagues.retain(|id, _| list.get(id).is_some());
        if self.opened().is_some_and(|id| list.get(id).is_none()) {
            self.open = None;
            self.lost = true;
        }
        if self
            .anchor
            .as_ref()
            .is_some_and(|at| list.row(at).is_none())
        {
            self.anchor = None;
        }
        if self.cursor.is_some() && self.cursor_row().is_none() {
            self.cursor = near.and_then(|row| self.nearest(row));
        }
    }

    /// The place at a row, after it, or before it.
    fn nearest(&self, row: usize) -> Option<MailPlace> {
        let after = (row..self.list.rows().len()).find_map(|at| self.list.place(at));
        after.or_else(|| {
            let end = row.min(self.list.rows().len());
            (0..end).rev().find_map(|at| self.list.place(at))
        })
    }

    /// The next row that is no day, `by` rows away or as far as there are any.
    pub(super) fn step(&self, by: isize) -> Option<usize> {
        let rows = self.list.rows();
        let is_day = |at: usize| matches!(rows.get(at), Some(MailRow::Day(_)));
        let last = rows.len().checked_sub(1)?;
        let Some(at) = self.cursor_row() else {
            return (0..=last).find(|at| !is_day(*at));
        };
        let aim = at.saturating_add_signed(by).min(last);
        let down = (aim..=last).find(|at| !is_day(*at));
        let up = (0..=aim).rev().find(|at| !is_day(*at));
        if by < 0 { up.or(down) } else { down.or(up) }
    }
}

pub(super) fn scroll_key(key: &str) -> String {
    format!("{key}/list")
}

pub(super) fn place_key(key: &str, place: &MailPlace) -> String {
    match place {
        MailPlace::Thread(id) => format!("{key}/thread/{}", id.key_part()),
        MailPlace::Mail(id) => format!("{key}/mail/{}", id.key_part()),
    }
}
