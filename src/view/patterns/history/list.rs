//! The list of the versions.

use crate::view::tokens::Readable;
use rune::{El, GrowthSpec, Key, KeyEvent, ScrollSpec, Tx, TxHandler, col, row, text};
use rune_kit::Kit;

use super::super::StatePanel;
use super::view::Link;
use crate::model::base::effort::Room;
use crate::model::base::{Id, Loadable};
use crate::model::form::Version;
use crate::view::messages::Messages;
use crate::view::tokens::{caption, measures};

pub(super) fn version_key(history: &str, version: &Id) -> String {
    format!("{history}/version/{}", version.key_part())
}

/// The place after a key, for `count` versions; `None` for a key that moves nothing.
fn step(at: Option<usize>, count: usize, key: &Key) -> Option<usize> {
    let last = count.checked_sub(1)?;
    match (key, at) {
        (Key::Home, _) | (Key::Down, None) => Some(0),
        (Key::End, _) | (Key::Up, None) => Some(last),
        (Key::Down, Some(at)) => Some(last.min(at + 1)),
        (Key::Up, Some(at)) => Some(at.min(last).saturating_sub(1)),
        _ => None,
    }
}

impl<S: 'static> Link<S> {
    fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl || mods.alt || mods.shift {
            return false;
        }
        let Loadable::Ready(versions) = (self.versions)(s) else {
            return false;
        };
        let chosen = (self.state)(s).chosen.as_ref();
        let at = versions.iter().position(|v| Some(&v.id) == chosen);
        let Some(next) = step(at, versions.len(), &event.key) else {
            return false;
        };
        let version = versions[next].id.clone();
        let key = &(self.state)(s).key;
        tx.scroll_into_view_in(format!("{key}/list"), version_key(key, &version));
        self.choose(s, version, tx);
        true
    }
}

/// One version of the list, without its handler.
pub(super) fn version_row(
    kit: &Kit,
    messages: &Messages,
    room: &Room,
    version: &Version,
    chosen: bool,
) -> El {
    let layout = measures(kit);
    let quiet = |words: &str| {
        text(room.text(words.to_owned()))
            .readable(kit)
            .font(caption(kit))
            .color(kit.c.text_muted)
    };
    let mut lines = col().w_full().min_w(0.0).gap(layout.space.hairline).child(
        text(room.text(version.time.clone()))
            .readable(kit)
            .font(kit.ty.ui_medium)
            .color(kit.c.text_base)
            .single_line(),
    );
    let mut names = vec![version.time.as_str()];
    if version.present {
        names.push(&messages.history_present);
        lines = lines.child(quiet(&messages.history_present));
    }
    if let Some(author) = &version.author {
        names.push(author);
        lines = lines.child(quiet(author).single_line());
    }
    if let Some(note) = &version.note {
        names.push(note);
        lines = lines.child(quiet(note).wrap().max_lines(NOTE_LINES).w_full());
    }
    let mut line = row()
        .w_full()
        .min_h(layout.target)
        .px(layout.space.panel)
        .py(layout.space.control)
        .radius(layout.shape.control)
        .border(layout.shape.line, kit.c.icon_accent.alpha(0.0))
        .child(lines);
    if chosen {
        // The fill alone is too faint in a dark kit to show which version is chosen.
        line = line
            .fill(kit.c.hover)
            .border(layout.shape.line, kit.c.icon_accent);
    }
    line.role("option")
        .label(names.join(", "))
        .focus_selected(chosen)
}

/// The lines of a note in the list; its whole text is in the name of the row and above the
/// comparison.
const NOTE_LINES: usize = 2;

/// The list, of which only the rows in view are built.
pub(super) fn list<S: 'static>(link: &Link<S>, s: &S, kit: &Kit, messages: &Messages) -> El {
    let state = (link.state)(s);
    let key = state.key.clone();
    let versions = (link.versions)(s);
    let count = match versions {
        Loadable::Ready(versions) if versions.is_empty() => {
            return StatePanel::empty(format!("{key}/state")).build(kit);
        }
        Loadable::Ready(versions) => versions.len(),
        other => {
            return super::super::loadable(format!("{key}/state"), other, kit, |_| col());
        }
    };
    let layout = measures(kit);
    // A time, an author and one line of a note.
    let height = kit.ty.ui_medium.line_height
        + 2.0 * (caption(kit).line_height + layout.space.hairline)
        + 2.0 * layout.space.control;
    let ready = |versions: &Loadable<Vec<Version>>, at: usize| match versions {
        Loadable::Ready(versions) => versions.get(at).cloned(),
        _ => None,
    };
    let (rows_of, keys_of, of_keys) = (link.clone(), link.clone(), key.clone());
    let (of_rows, kit_of_rows, texts) = (key.clone(), kit.clone(), messages.clone());
    let chosen = state.chosen.clone();
    let room = Room::new();
    let rows = col().w_full().growth(GrowthSpec::default()).virtual_rows(
        count,
        height,
        move |s: &S, at| match ready((keys_of.versions)(s), at) {
            Some(version) => version_key(&of_keys, &version.id).into(),
            None => format!("{of_keys}/gone/{at}").into(),
        },
        move |s: &S, at| {
            let Some(version) = ready((rows_of.versions)(s), at) else {
                return col();
            };
            let is_chosen = chosen.as_ref() == Some(&version.id);
            let (link, id) = (rows_of.clone(), version.id.clone());
            version_row(&kit_of_rows, &texts, &room, &version, is_chosen)
                .key(version_key(&of_rows, &version.id))
                .position_in_set(at + 1, count)
                .focusable(false)
                .preserve_focus_on_press(true)
                .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                    link.choose(s, id.clone(), tx);
                }))
        },
    );
    let keys = link.clone();
    let mut list = col()
        .key(format!("{key}/list"))
        .role("listbox")
        .label(messages.history_list.clone())
        .focusable(true)
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .scroll(ScrollSpec::default())
        .on_key(move |s: &mut S, event, tx| keys.key(s, event, tx))
        .child(rows);
    if let Some(chosen) = link.chosen(s) {
        list = list.active_descendant(version_key(&key, &chosen.id));
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vhi034_steps_stop_at_the_ends_and_start_without_a_choice() {
        assert_eq!(step(None, 3, &Key::Down), Some(0));
        assert_eq!(step(None, 3, &Key::Up), Some(2));
        assert_eq!(step(Some(2), 3, &Key::Down), Some(2));
        assert_eq!(step(Some(0), 3, &Key::Up), Some(0));
        assert_eq!(step(Some(1), 3, &Key::End), Some(2));
        assert_eq!(step(Some(1), 3, &Key::Home), Some(0));
        assert_eq!(step(None, 0, &Key::Down), None);
        assert_eq!(step(Some(1), 3, &Key::Tab), None);
    }
}
