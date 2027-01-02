//! What the user writes and has not sent: words, mentions and files.

use std::fmt;
use std::ops::Range;

use rune::TextEdit;

use crate::model::base::effort::slow_field;
use crate::model::base::{Id, Person};
use crate::model::form::Attachment;
use crate::model::talk::{PIECES, TalkMention, TalkText, meets};
use crate::view::patterns::AttachmentEvent;
use crate::view::talk::parts::named;

/// The most bytes that the field takes at all.
const BYTES: usize = 262_144;
/// The most letters behind a sign for which names are suggested.
const TYPED: usize = 40;
/// The most suggestions in the list.
const SUGGESTED: usize = 20;

/// Someone or something that a message can name. The host suggests them.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct TalkTarget {
    /// Whom or what it means, as the host knows it.
    pub id: Id,
    /// What stands in the message, without the sign before it.
    pub label: String,
    /// What tells it from others with the same name; empty if nothing does.
    pub detail: String,
    /// The person, whose sign stands before the name.
    pub person: Option<Person>,
}

impl TalkTarget {
    /// A thing with this name.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> TalkTarget {
        TalkTarget {
            id: Id::new(id),
            label: label.into(),
            detail: String::new(),
            person: None,
        }
    }

    /// What tells it from others with the same name.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> TalkTarget {
        self.detail = detail.into();
        self
    }
}

impl From<Person> for TalkTarget {
    fn from(person: Person) -> TalkTarget {
        TalkTarget {
            id: person.id().clone(),
            label: person.name().to_owned(),
            detail: String::new(),
            person: Some(person),
        }
    }
}

/// What the user does in the field for a message. Its debug output does not contain what they wrote.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DraftEvent {
    /// The words changed. A host that tells the others who is typing does so from time to time.
    Typed,
    /// The user typed a sign such as `@` and these letters behind it. The host answers with
    /// [`TalkDraft::suggest`].
    Suggest {
        /// The sign.
        sign: char,
        /// The letters behind it; empty at first.
        typed: String,
    },
    /// Let the user choose a file, then call [`TalkDraft::attach`].
    Attach,
    /// What the user wants with a file of the draft. One that they took away is gone from the draft
    /// already.
    File(AttachmentEvent),
}

impl fmt::Debug for DraftEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DraftEvent::Typed => f.write_str("Typed"),
            DraftEvent::Suggest { sign, typed } => f
                .debug_struct("Suggest")
                .field("sign", sign)
                .field("bytes", &typed.len())
                .finish(),
            DraftEvent::Attach => f.write_str("Attach"),
            DraftEvent::File(event) => f.debug_tuple("File").field(event).finish(),
        }
    }
}

/// The open list of suggestions.
pub(super) struct Choice {
    /// Where the sign stands, and the end of the letters behind it.
    range: Range<usize>,
    sign: char,
    pub(super) active: usize,
    found: Vec<TalkTarget>,
}

/// A message that the user writes. The state of a conversation and of a question holds one.
pub struct TalkDraft {
    pub(super) edit: TextEdit,
    /// The words when they were read last.
    before: String,
    mentions: Vec<TalkMention>,
    /// What the user chose from the suggestions, so that a mention that they took back and brought
    /// again still means the same.
    known: Vec<(String, Id)>,
    files: Vec<Attachment>,
    /// Whether the words are those of a message that was sent. The files wait for the next message then.
    changes: bool,
    /// The most characters of a message.
    pub(super) letters: usize,
    /// Whether the last paste into the field was taken back.
    pub(super) refused: bool,
    pub(super) choice: Option<Choice>,
}

impl TalkDraft {
    pub(super) fn new(letters: usize) -> TalkDraft {
        TalkDraft {
            edit: TextEdit::new(""),
            before: String::new(),
            mentions: Vec::new(),
            known: Vec::new(),
            files: Vec::new(),
            changes: false,
            letters,
            refused: false,
            choice: None,
        }
    }

    /// The words with their mentions, as they stand in the field.
    pub fn text(&self) -> TalkText {
        let mut text = TalkText::new(self.edit.text.clone());
        text.mentions.clone_from(&self.mentions);
        text
    }

    /// Puts words into the field, such as a draft that the host kept. A text that no field can show
    /// changes nothing, and the view says so.
    pub fn set(&mut self, text: impl Into<TalkText>) {
        let text = text.into();
        self.refused = text.text.len() > BYTES || slow_field(&text.text);
        if self.refused {
            return;
        }
        let there = |m: &TalkMention| {
            text.text
                .get(m.range.clone())
                .is_some_and(|t| !t.is_empty())
        };
        let named = text.mentions.iter().filter(|m| there(m)).take(PIECES);
        self.mentions = named.cloned().collect();
        let known = self.mentions.iter().filter_map(|mention| {
            let label = text.text.get(mention.range.clone())?;
            Some((label.to_owned(), mention.target.clone()))
        });
        self.known = known.collect();
        self.before.clone_from(&text.text);
        let end = text.text.len();
        self.edit = TextEdit::new(text.text);
        self.edit.set_caret(end);
        self.choice = None;
    }

    /// A field with the words of a message to change them. The files of `self` stay, so that what the
    /// host says of them while the user changes a message reaches them. Without a field for such a
    /// text nothing changes, and the view says so.
    pub(super) fn change(&mut self, text: TalkText) -> Option<TalkDraft> {
        let mut draft = TalkDraft::new(self.letters);
        draft.set(text);
        self.refused = draft.refused;
        if self.refused {
            return None;
        }
        draft.changes = true;
        draft.files = std::mem::take(&mut self.files);
        Some(std::mem::replace(self, draft))
    }

    /// Brings back what stood in the field before the change.
    pub(super) fn restore(&mut self, mut before: TalkDraft) {
        before.files = std::mem::take(&mut self.files);
        *self = before;
    }

    /// The files that the view shows.
    pub(super) fn shown_files(&self) -> &[Attachment] {
        if self.changes { &[] } else { &self.files }
    }

    /// The files that go with the next new message.
    pub fn files(&self) -> &[Attachment] {
        &self.files
    }

    /// Adds a file, or replaces the one with the same identity. The message waits until every file
    /// is there.
    pub fn attach(&mut self, file: Attachment) {
        match self.files.iter_mut().find(|known| known.id == file.id) {
            Some(known) => *known = file,
            None => self.files.push(file),
        }
    }

    /// Takes a file away.
    pub fn detach(&mut self, id: &Id) {
        self.files.retain(|file| file.id != *id);
    }

    /// Answers [`DraftEvent::Suggest`]. An answer that comes too late, because the user typed on, is
    /// passed over. Of many suggestions the first 20 are shown.
    pub fn suggest(&mut self, sign: char, typed: &str, mut found: Vec<TalkTarget>) {
        let Some(choice) = &mut self.choice else {
            return;
        };
        let now = self.edit.text.get(choice.range.clone());
        let now = now.and_then(|now| now.strip_prefix(sign));
        if choice.sign == sign && now == Some(typed) {
            found.truncate(SUGGESTED);
            choice.found = found;
            choice.active = 0;
        }
    }

    /// The suggestions to show: those of the host that still fit what was typed since.
    pub(super) fn suggested(&self) -> Vec<&TalkTarget> {
        let Some(choice) = &self.choice else {
            return Vec::new();
        };
        let typed = self.edit.text.get(choice.range.clone()).unwrap_or_default();
        let typed = typed.trim_start_matches(choice.sign).to_lowercase();
        let fits = |target: &&TalkTarget| {
            target.label.to_lowercase().contains(&typed)
                || target.detail.to_lowercase().contains(&typed)
        };
        choice.found.iter().filter(fits).collect()
    }

    /// Moves the mark in the open list. Whether there is one.
    pub(super) fn step(&mut self, by: isize) -> bool {
        let count = self.suggested().len();
        let Some(choice) = self.choice.as_mut().filter(|_| count > 0) else {
            return false;
        };
        let at = isize::try_from(choice.active.min(count - 1)).unwrap_or(0) + by;
        let count = isize::try_from(count).unwrap_or(1);
        choice.active = usize::try_from(at.rem_euclid(count)).unwrap_or(0);
        true
    }

    /// Puts a suggestion into the text, if the field can show it. Whether there is one at this place of
    /// the list.
    pub(super) fn choose(&mut self, at: usize) -> bool {
        let Some(target) = self.suggested().get(at).map(|target| (*target).clone()) else {
            return false;
        };
        let Some(Choice { range, sign, .. }) = self.choice.take() else {
            return false;
        };
        let name = named(&target.label, false).replace(['\n', '\t'], " ");
        let label = format!("{sign}{name}");
        self.edit.set_selection(range.start, range.end);
        self.edit.insert(&format!("{label} "));
        self.check();
        self.follow();
        if self.refused {
            return true;
        }
        let place = range.start..range.start + label.len();
        if self.edit.text.get(place.clone()) == Some(label.as_str()) {
            self.mentions.retain(|m| !meets(&m.range, &place));
            self.mentions
                .push(TalkMention::new(place, target.id.clone()));
            self.mentions.sort_by_key(|mention| mention.range.start);
        }
        self.known.retain(|(_, id)| *id != target.id);
        self.known.push((label, target.id));
        true
    }

    /// Reads what the user typed, pasted or dropped, and takes it back if it is too much. `signs` are
    /// those behind which names are suggested. It says what the host is to suggest now.
    pub(super) fn typed(&mut self, signs: &[char]) -> Option<DraftEvent> {
        self.check();
        self.follow();
        self.look(signs)
    }

    /// Takes back what the field cannot show.
    fn check(&mut self) {
        self.refused = self.edit.text.len() > BYTES || slow_field(&self.edit.text);
        if self.refused {
            self.edit.undo();
        }
    }

    /// Moves the mentions with the words. One whose own words changed is none any more.
    fn follow(&mut self) {
        let (old, new) = (&self.before, &self.edit.text);
        if old == new {
            return;
        }
        let same = |(a, b): &(char, char)| a == b;
        // What was typed or taken out ends at the caret. Only the letters could not tell which of two
        // equal names went.
        let caret = self.edit.focus;
        let tail = new.get(caret..).filter(|tail| old.ends_with(tail));
        let tail = tail.filter(|_| self.edit.anchor == caret).map(str::len);
        let (old_head, new_head) = (
            &old[..old.len() - tail.unwrap_or(0)],
            &new[..new.len() - tail.unwrap_or(0)],
        );
        let front = old_head.chars().zip(new_head.chars()).take_while(same);
        let front: usize = front.map(|(c, _)| c.len_utf8()).sum();
        let back = tail.unwrap_or_else(|| {
            let back = old[front..].chars().rev().zip(new[front..].chars().rev());
            back.take_while(same).map(|(c, _)| c.len_utf8()).sum()
        });
        let (old_end, new_end) = (old.len() - back, new.len() - back);
        self.mentions.retain_mut(|mention| {
            let Range { start, end } = mention.range;
            if end <= front {
                return true;
            }
            if start < old_end {
                return false;
            }
            mention.range = start - old_end + new_end..end - old_end + new_end;
            true
        });
        // What was taken back and brought again. Two people with one name could be mixed up.
        for (label, id) in &self.known {
            if self
                .known
                .iter()
                .filter(|(other, _)| other == label)
                .count()
                > 1
            {
                continue;
            }
            for (at, _) in new.match_indices(label.as_str()) {
                // No view shows more of them.
                if self.mentions.len() >= PIECES {
                    break;
                }
                let range = at..at + label.len();
                let more = new[range.end..].chars().next();
                let whole = !more.is_some_and(char::is_alphanumeric);
                if whole && self.mentions.iter().all(|m| !meets(&m.range, &range)) {
                    self.mentions.push(TalkMention::new(range, id.clone()));
                }
            }
        }
        self.mentions.sort_by_key(|mention| mention.range.start);
        self.before.clone_from(new);
    }

    /// Opens, moves or closes the list of suggestions.
    fn look(&mut self, signs: &[char]) -> Option<DraftEvent> {
        let found = self.before_caret(signs);
        let Some((range, sign)) = found else {
            self.choice = None;
            return None;
        };
        let typed = self.edit.text[range.start + sign.len_utf8()..range.end].to_owned();
        let same = self.choice.take();
        let same = same.filter(|known| known.sign == sign && known.range.start == range.start);
        self.choice = Some(Choice {
            range,
            sign,
            active: 0,
            found: same.map(|known| known.found).unwrap_or_default(),
        });
        Some(DraftEvent::Suggest { sign, typed })
    }

    /// The sign before the caret that begins a name, with the letters behind it.
    fn before_caret(&self, signs: &[char]) -> Option<(Range<usize>, char)> {
        let end = self.edit.focus;
        if self.edit.anchor != end {
            return None;
        }
        let text = self.edit.text.get(..end)?;
        let back = text.char_indices().rev().take(TYPED + 1);
        let word = back.take_while(|(_, c)| !c.is_whitespace());
        let (at, sign) = word.last()?;
        if !signs.contains(&sign) {
            return None;
        }
        let inside = |m: &TalkMention| m.range.start == at;
        (!self.mentions.iter().any(inside)).then_some((at..end, sign))
    }

    /// How many characters it is above the limit.
    pub(super) fn over(&self) -> usize {
        let letters = self.edit.text.chars().count();
        letters.saturating_sub(self.letters)
    }

    /// Whether files are still on their way or failed.
    pub(super) fn waits(&self) -> bool {
        self.shown_files().iter().any(|file| !file.is_ready())
    }

    /// Whether nothing is written and no file waits.
    pub fn is_empty(&self) -> bool {
        self.edit.text.trim().is_empty() && self.shown_files().is_empty()
    }

    /// Whether it can be sent now.
    pub(super) fn can_send(&self) -> bool {
        !self.is_empty() && self.over() == 0 && !self.waits()
    }

    /// Takes the words and the files out of the field, without white space around the words.
    pub(super) fn take(&mut self) -> Option<(TalkText, Vec<Attachment>)> {
        if !self.can_send() {
            return None;
        }
        let mut all = std::mem::replace(self, TalkDraft::new(self.letters));
        if all.changes {
            self.files = std::mem::take(&mut all.files);
        }
        let inner = all.edit.text.trim_start();
        let start = all.edit.text.len() - inner.len();
        let mut text = TalkText::new(inner.trim_end());
        // The white space may belong to a mention.
        let end = text.text.len();
        let moved = all.mentions.into_iter().filter_map(|mut mention| {
            let Range {
                start: from,
                end: to,
            } = mention.range;
            mention.range = from.saturating_sub(start)..to.saturating_sub(start).min(end);
            (!mention.range.is_empty()).then_some(mention)
        });
        text.mentions = moved.collect();
        Some((text, all.files))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIGNS: [char; 2] = ['@', '#'];

    fn draft(text: &str) -> TalkDraft {
        let mut draft = TalkDraft::new(100);
        draft.edit.insert(text);
        let _ = draft.typed(&SIGNS);
        draft
    }

    fn ann() -> TalkTarget {
        Person::new(Id::new("ann"), "Ann Lee").into()
    }

    fn type_at(draft: &mut TalkDraft, range: Range<usize>, text: &str) {
        draft.edit.set_selection(range.start, range.end);
        draft.edit.insert(text);
        let _ = draft.typed(&SIGNS);
    }

    fn named(draft: &TalkDraft) -> Vec<(String, String)> {
        let text = draft.text();
        let all = text.mentions.iter();
        all.map(|m| (text.text[m.range.clone()].to_owned(), m.target.to_string()))
            .collect()
    }

    #[test]
    fn tlk031_a_name_is_asked_for_behind_its_sign() {
        let suggest = |sign, typed: &str| {
            Some(DraftEvent::Suggest {
                sign,
                typed: typed.into(),
            })
        };
        for (text, asked) in [
            ("Hi @an", suggest('@', "an")),
            ("#", suggest('#', "")),
            ("Hi @an there", None),
            ("mail@an", None),
        ] {
            let mut draft = TalkDraft::new(100);
            draft.edit.insert(text);
            assert_eq!(draft.typed(&SIGNS), asked, "{text}");
        }
    }

    #[test]
    fn tlk031_late_suggestions_are_passed_over() {
        let mut draft = draft("Hi @a");
        draft.suggest('@', "", vec![ann()]);
        assert!(draft.suggested().is_empty());
        draft.suggest('@', "a", vec![ann(), TalkTarget::new("b", "Bea")]);
        assert_eq!(draft.suggested().len(), 2);
        // Until the host answers again, those that no longer fit are gone.
        type_at(&mut draft, 5..5, "nn");
        assert_eq!(draft.suggested().len(), 1);
        assert!(draft.step(1) && draft.choose(0));
        assert_eq!(draft.edit.text, "Hi @Ann Lee ");
        assert_eq!(named(&draft), [("@Ann Lee".into(), "ann".into())]);
        assert!(draft.choice.is_none());
    }

    #[test]
    fn tlk032_a_mention_follows_its_words_and_ends_with_them() {
        let mut draft = draft("Hi @");
        draft.suggest('@', "", vec![ann()]);
        assert!(draft.choose(0));
        type_at(&mut draft, 0..2, "Größe");
        assert_eq!(draft.edit.text, "Größe @Ann Lee ");
        assert_eq!(named(&draft), [("@Ann Lee".into(), "ann".into())]);
        type_at(&mut draft, 10..11, "i");
        assert!(named(&draft).is_empty(), "{}", draft.edit.text);
        draft.edit.undo();
        let _ = draft.typed(&SIGNS);
        assert_eq!(named(&draft), [("@Ann Lee".into(), "ann".into())]);
        let sent = draft.take();
        assert!(sent.is_some_and(|(text, _)| text.mentions.len() == 1));
    }

    #[test]
    fn tlk032_two_people_with_one_name_are_not_mixed_up() {
        let mut draft = draft("@");
        draft.suggest('@', "", vec![ann()]);
        assert!(draft.choose(0));
        type_at(&mut draft, 9..9, "@");
        let other = TalkTarget::new("other", "Ann Lee");
        draft.suggest('@', "", vec![other]);
        assert!(draft.choose(0));
        let ids = |draft: &TalkDraft| -> Vec<String> {
            named(draft).into_iter().map(|(_, id)| id).collect()
        };
        assert_eq!(ids(&draft), ["ann", "other"]);
        type_at(&mut draft, 0..9, "");
        assert_eq!(ids(&draft), ["other"]);
        type_at(&mut draft, 2..3, "m");
        assert!(ids(&draft).is_empty());
    }

    #[test]
    fn tlk032_white_space_around_a_mention_goes_with_it() {
        for (words, range, named) in [("  @Ann hi", 0..6, 0..4), ("hi @Ann  ", 3..9, 3..7)] {
            let mut text = TalkText::new(words);
            text.mentions.push(TalkMention::new(range, Id::new("ann")));
            let mut draft = TalkDraft::new(100);
            draft.set(text);
            let sent = draft.take().map(|(text, _)| text.mentions);
            assert_eq!(sent, Some(vec![TalkMention::new(named, Id::new("ann"))]));
        }
    }

    #[test]
    fn tlk053_a_chosen_name_is_as_long_as_one_line() {
        let mut draft = draft("@");
        let long = TalkTarget::new("long", "క్ష్మ్యై".repeat(2_000));
        draft.suggest('@', "", vec![long]);
        assert!(draft.choose(0));
        assert!(draft.edit.text.len() < 4_000 && !slow_field(&draft.edit.text));
        assert_eq!(named(&draft).len(), 1);
        // What is there already counts with it.
        let mut full = super::tests::draft(&"a".repeat(BYTES - 2));
        type_at(&mut full, BYTES - 2..BYTES - 2, " @");
        full.suggest('@', "", vec![ann()]);
        assert!(full.choose(0) && full.refused);
        assert!(full.edit.text.ends_with("a @") && named(&full).is_empty());
    }

    #[test]
    fn tlk032_so_many_mentions_are_followed_as_are_shown() {
        let mut draft = TalkDraft::new(100);
        draft.set(TalkText::new("@Ann ").mention("@Ann", "ann"));
        type_at(&mut draft, 5..5, &"@Ann ".repeat(PIECES + 50));
        assert_eq!(named(&draft).len(), PIECES);
    }

    #[test]
    fn tlk051_a_message_waits_for_its_files() {
        use crate::model::form::AttachmentState;
        let mut draft = draft("  Here \n");
        let file = Attachment::new("f", "offer.pdf");
        draft.attach(file.clone().state(AttachmentState::Running(None)));
        assert!(draft.take().is_none());
        draft.attach(file);
        let sent = draft.take();
        assert!(sent.is_some_and(|(text, files)| text.text == "Here" && files.len() == 1));
        assert!(draft.is_empty() && draft.take().is_none());
    }

    #[test]
    fn tlk052_a_long_message_stays_and_tlk053_a_slow_one_is_taken_back() {
        let mut draft = draft(&"a".repeat(103));
        assert_eq!(draft.over(), 3);
        assert!(draft.take().is_none());
        let before = draft.edit.text.len();
        draft.edit.insert(&"<-".repeat(60_000));
        let _ = draft.typed(&SIGNS);
        assert!(draft.refused && draft.edit.text.len() == before);
    }
}
