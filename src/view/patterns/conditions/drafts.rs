//! What the user is typing and which list is open, by the key of the control (`rule-editor`,
//! RUL-022). It belongs to one user and is never stored.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;

use rune::TextEdit;
use rune_kit::{DateFieldState, SelectState};

use crate::view::patterns::form::kinds::show_date;

/// A text that the user edits, and the text of the host's data that it stands for. When the data say
/// something else, because the host refused a change or took one back, the data count.
struct Typed {
    told: String,
    edit: TextEdit,
}

/// Drafts of a condition or rule editor. Its debug output does not contain the texts.
#[derive(Default)]
pub(in crate::view) struct Drafts {
    texts: BTreeMap<String, Typed>,
    days: BTreeMap<String, (String, DateFieldState)>,
    lists: BTreeMap<String, SelectState>,
    /// The key of the open menu.
    pub(in crate::view) menu: Option<String>,
    /// The field that the last change came from, if it was typed.
    typing: Option<String>,
}

impl fmt::Debug for Drafts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Drafts")
            .field("menu", &self.menu)
            .finish_non_exhaustive()
    }
}

impl Drafts {
    /// The text of a field whose data say `shown`.
    pub(in crate::view) fn text(&self, key: &str, shown: &str) -> Cow<'_, TextEdit> {
        match self.texts.get(key) {
            Some(typed) if typed.told == shown => Cow::Borrowed(&typed.edit),
            _ => Cow::Owned(TextEdit::new(shown)),
        }
    }

    pub(in crate::view) fn text_mut(&mut self, key: &str, shown: &str) -> &mut TextEdit {
        let fresh = || Typed {
            told: shown.to_owned(),
            edit: TextEdit::new(shown),
        };
        let typed = self.texts.entry(key.to_owned()).or_insert_with(fresh);
        if typed.told != shown {
            shown.clone_into(&mut typed.told);
            typed.edit.replace_text(shown.to_owned());
        }
        &mut typed.edit
    }

    /// What the data say once the host takes the change over.
    pub(in crate::view) fn tell(&mut self, key: &str, told: String) {
        if let Some(typed) = self.texts.get_mut(key) {
            typed.told = told;
        }
    }

    pub(in crate::view) fn day(&self, key: &str, shown: &str) -> Cow<'_, DateFieldState> {
        match self.days.get(key) {
            Some((told, day)) if told == shown => Cow::Borrowed(day),
            _ => {
                let mut day = DateFieldState::empty();
                show_date(&mut day, shown);
                Cow::Owned(day)
            }
        }
    }

    pub(in crate::view) fn day_mut(&mut self, key: &str, shown: &str) -> &mut DateFieldState {
        let known = self.days.entry(key.to_owned());
        let (told, day) = known.or_insert_with(|| ("\0".into(), DateFieldState::empty()));
        if told != shown {
            shown.clone_into(told);
            show_date(day, shown);
        }
        day
    }

    pub(in crate::view) fn tell_day(&mut self, key: &str, text: String) {
        if let Some((told, _)) = self.days.get_mut(key) {
            *told = text;
        }
    }

    pub(in crate::view) fn list(&self, key: &str) -> SelectState {
        self.lists.get(key).cloned().unwrap_or_default()
    }

    pub(in crate::view) fn is_open(&self, key: &str) -> bool {
        self.lists.get(key).is_some_and(SelectState::is_open)
    }

    pub(in crate::view) fn list_mut(&mut self, key: &str) -> &mut SelectState {
        self.lists.entry(key.to_owned()).or_default()
    }

    /// Notes a change and says whether it goes on with the one before: more typing in one field.
    pub(in crate::view) fn goes_on(&mut self, typed: Option<&str>) -> bool {
        let same = typed.is_some() && self.typing.as_deref() == typed;
        self.typing = typed.map(str::to_owned);
        same
    }

    /// Ends typing, so that the next change is a step of its own.
    pub(in crate::view) fn rest(&mut self, key: &str) {
        if self.typing.as_deref() == Some(key) {
            self.typing = None;
        }
    }

    /// Forgets what is typed in one field, whose value now comes from elsewhere.
    pub(in crate::view) fn drop_entry(&mut self, key: &str) {
        self.texts.remove(key);
        self.days.remove(key);
    }

    /// Forgets what belongs to parts that are gone: every key that starts with `prefix`.
    pub(in crate::view) fn forget(&mut self, prefix: &str) {
        let stays = |key: &String| !key.starts_with(prefix);
        self.texts.retain(|key, _| stays(key));
        self.days.retain(|key, _| stays(key));
        self.lists.retain(|key, _| stays(key));
        if self.menu.as_deref().is_some_and(|m| m.starts_with(prefix)) {
            self.menu = None;
        }
    }
}
