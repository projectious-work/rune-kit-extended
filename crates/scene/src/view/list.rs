//! The list of the objects: the way to a scene without a pointer or without sight.

use std::rc::Rc;

use rune::{Color, El, GrowthSpec, Key, KeyEvent, ScrollSpec, Tx, TxHandler, col, el, row, text};
use rune_kit::Kit;
use rune_kit_extended::model::base::Id;

use super::base::{Base, Row, SceneEvent, messages};
use super::parts::measures;
use crate::tone::SceneTokens;

fn row_key(key: &str, at: usize) -> String {
    format!("{key}/object/{at}")
}

/// The place in a list with `count` entries to which a key goes from `at`.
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

impl<S: 'static, const N: usize> Base<S, N> {
    /// Which of the listed objects is the current one.
    fn place(&self, s: &S, listed: &[u32]) -> Option<usize> {
        let place = (self.place)(s, (self.shared)(s).current.as_ref()?)?;
        listed.binary_search(&u32::try_from(place).ok()?).ok()
    }

    fn list_key(
        &self,
        s: &mut S,
        listed: &[u32],
        event: &KeyEvent,
        kit: &Kit,
        tx: &mut Tx,
    ) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl || mods.alt {
            return false;
        }
        let at = self.place(s, listed);
        let row = |at: Option<usize>| {
            let own = listed.get(at?)?;
            (self.row)(s, *own as usize)
        };
        match &event.key {
            Key::Enter => {
                let Some(row) = row(at) else {
                    return false;
                };
                self.send(s, SceneEvent::Opened(row.id), tx);
            }
            Key::Escape if !(self.shared)(s).selection.is_empty() => {
                self.choose(s, None, false, &messages(kit), tx);
            }
            key => {
                let next = step(at, listed.len(), key);
                let (Some(next), Some(row)) = (next, row(next)) else {
                    return false;
                };
                let key = &(self.shared)(s).key;
                tx.scroll_into_view_in(format!("{key}/list"), row_key(key, next));
                self.choose(s, Some((row.id, row.name)), mods.shift, &messages(kit), tx);
            }
        }
        true
    }

    /// The list. `listed` names the objects that people can choose by their places in the scene, in
    /// growing order; `values` is what stands above
    /// the values of a chart.
    pub(super) fn list(&self, s: &S, kit: &Kit, listed: Vec<u32>, values: Option<String>) -> El {
        let texts = messages(kit);
        let layout = measures(kit);
        let shared = (self.shared)(s);
        let key = shared.key.clone();
        let count = listed.len();
        let listed = Rc::new(listed);
        let current = self.place(s, &listed);
        let height = layout.row.max(layout.target);
        let (base, of_rows, of_keys) = (self.clone(), Rc::clone(&listed), key.clone());
        let kit_of_rows = kit.clone();
        let rows = col().w_full().growth(GrowthSpec::default()).virtual_rows(
            count,
            height,
            move |_: &S, at| row_key(&of_keys, at).into(),
            move |s: &S, at| {
                let object = of_rows.get(at).copied();
                let Some(object) = object.and_then(|own| (base.row)(s, own as usize)) else {
                    return col();
                };
                let shared = (base.shared)(s);
                let chosen = shared.selection.contains(&object.id);
                let (own, kit) = (base.clone(), kit_of_rows.clone());
                let picked: (Id, String) = (object.id.clone(), object.name.clone());
                entry(&kit_of_rows, &object, chosen)
                    .h(height)
                    .key(row_key(&shared.key, at))
                    .position_in_set(at + 1, count)
                    .focusable(false)
                    .preserve_focus_on_press(true)
                    .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                        let mods = tx.mods();
                        let more = mods.shift || mods.cmd || mods.ctrl;
                        own.choose(s, Some(picked.clone()), more, &messages(&kit), tx);
                    }))
            },
        );
        let (keys, of_list) = (self.clone(), kit.clone());
        let mut list = col()
            .key(format!("{key}/list"))
            .role("listbox")
            .label(if values.is_some() {
                texts.values_list
            } else {
                texts.list
            })
            .focusable(true)
            .border(layout.line, kit.c.border_muted)
            .radius(layout.panel)
            .padding(layout.ring)
            .scroll(ScrollSpec::default())
            .on_key(move |s: &mut S, event, tx| keys.list_key(s, &listed, event, &of_list, tx));
        list = if count == 0 {
            let words = text(texts.empty)
                .font(layout.caption)
                .color(kit.c.text_muted)
                .wrap();
            list.child(el().padding(layout.space.panel).child(words))
        } else {
            list.child(rows)
        };
        if let Some(at) = current {
            list = list.active_descendant(row_key(&key, at));
        }
        let Some(values) = values else {
            return list;
        };
        let head = text(values)
            .font(layout.caption)
            .color(kit.c.text_muted)
            .wrap();
        col()
            .gap(layout.space.control)
            .child(head.a11y_hidden())
            .child(list.w_full().grow(1.0).min_h(0.0))
    }
}

/// One object: a sign in its color, its name and its state.
fn entry(kit: &Kit, object: &Row, chosen: bool) -> El {
    let layout = measures(kit);
    let [_, color] = kit.ext::<SceneTokens>().colors(object.tone);
    let sign = layout.caption.size * 0.8;
    let mut line = row()
        .w_full()
        .items_center()
        .gap(layout.space.related)
        .px(layout.space.related)
        .radius(layout.control)
        .border(layout.line, Color::TRANSPARENT)
        .child(
            el().size(sign, sign)
                .radius(sign / 2.0)
                .fill(color)
                .border(layout.line, kit.c.icon_faint)
                .a11y_hidden(),
        )
        .child(
            text(object.short.as_ref().unwrap_or(&object.name).clone())
                .font(kit.ty.ui)
                .color(kit.c.text_base)
                .truncate()
                .grow(1.0),
        );
    let mut name = object.name.clone();
    if !object.state.is_empty() {
        name = format!("{name}, {}", object.state);
        let state = text(object.state.clone())
            .font(layout.caption)
            .color(kit.c.text_muted)
            .single_line();
        line = line.child(state);
    }
    if chosen {
        line = line
            .fill(kit.c.hover)
            .border(layout.line, kit.c.icon_accent);
    }
    line.role("option").label(name).focus_selected(chosen)
}

#[cfg(test)]
mod tests {
    use rune::Key;

    use super::step;

    #[test]
    fn scv032_steps_stop_at_the_ends_and_start_without_a_choice() {
        assert_eq!(step(None, 3, &Key::Down), Some(0));
        assert_eq!(step(None, 3, &Key::Up), Some(2));
        assert_eq!(step(Some(2), 3, &Key::Down), Some(2));
        assert_eq!(step(Some(0), 3, &Key::Up), Some(0));
        assert_eq!(step(None, 0, &Key::Down), None);
        assert_eq!(step(Some(1), 3, &Key::Tab), None);
    }
}
