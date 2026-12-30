//! The menu of a canvas at the pointer, and the list of its keys.

use rune::{El, PointerPress, Tx, col, row, text};
use rune_kit::{Dialog, Kit, Menu, MenuItem, context_menu};

use super::command::{CanvasCommand, Reorder};
use super::state::CanvasState;
use super::tool::CanvasTool;
use super::view::Link;
use crate::view::messages::{
    CanvasCreateMessages, CanvasLookMessages, CanvasMessages, CanvasSlidesMessages,
};
use crate::view::tokens::{caption, measures, text_roles};

impl CanvasState {
    /// Opens the menu, for what is there.
    pub(super) fn open_menu(&mut self, press: PointerPress) {
        self.finish_writing();
        self.cancel();
        let camera = self.look_at();
        let at = camera.point([press.x - self.origin[0], press.y - self.origin[1]]);
        let reach = 8.0 / camera.scale;
        let found = self.found(at, reach, false);
        let found = found.or_else(|| self.found(at, reach, true)).cloned();
        match found {
            Some(found) if !self.chosen.contains(&found.id) => {
                self.leave();
                self.chosen = if found.locked {
                    vec![found.id]
                } else {
                    self.together(&found)
                };
            }
            None => self.chosen.clear(),
            Some(_) => {}
        }
        self.menu = Some(press);
    }
}

/// An entry of the menu: a part of its key, its text, the keys that do the same, and what it does.
type Entry<'a> = (&'static str, &'a str, &'static str, CanvasCommand);

fn groups(messages: &CanvasMessages, locked: bool) -> [Vec<Entry<'_>>; 5] {
    use CanvasCommand as C;
    let lock = if locked {
        &messages.unlock
    } else {
        &messages.lock
    };
    [
        vec![
            ("write", &messages.edit, "Enter", C::Write),
            ("duplicate", &messages.duplicate, "Ctrl+D", C::Duplicate),
            ("group", &messages.group, "Ctrl+G", C::Group),
            ("ungroup", &messages.ungroup, "Ctrl+Shift+G", C::Ungroup),
        ],
        vec![
            (
                "front",
                &messages.to_front,
                "Ctrl+Shift+]",
                C::Order(Reorder::Front),
            ),
            (
                "forward",
                &messages.forward,
                "Ctrl+]",
                C::Order(Reorder::Forward),
            ),
            (
                "backward",
                &messages.backward,
                "Ctrl+[",
                C::Order(Reorder::Backward),
            ),
            (
                "back",
                &messages.to_back,
                "Ctrl+Shift+[",
                C::Order(Reorder::Back),
            ),
        ],
        vec![
            (
                "flip-across",
                &messages.flip_across,
                "Shift+H",
                C::FlipAcross,
            ),
            ("flip-down", &messages.flip_down, "Shift+V", C::FlipDown),
        ],
        vec![
            ("lock", lock, "Ctrl+Shift+L", C::Lock),
            ("remove", &messages.remove, "Del", C::Remove),
        ],
        vec![
            ("choose-all", &messages.choose_all, "Ctrl+A", C::ChooseAll),
            ("show-all", &messages.show_all, "Shift+1", C::ShowAll),
            ("unlock-all", &messages.unlock_all, "", C::UnlockAll),
        ],
    ]
}

/// The stage with its menu.
pub(super) fn around<S: 'static>(
    stage: El,
    link: &Link<S>,
    state: &CanvasState,
    kit: &Kit,
    layer: &mut Vec<El>,
) -> El {
    use CanvasCommand as C;
    let messages = &link.messages;
    let get_mut = link.get_mut;
    let mut menu: Menu = context_menu(format!("{}/menu", link.key), stage, state.menu)
        .label(messages.toolbar.clone())
        .on_close(move |s: &mut S| get_mut(s).menu = None);
    if state.menu.is_none() {
        return menu.build(kit, layer);
    }
    let item = |part: &str, name: &str, keys: &str| {
        let item = MenuItem::new(name.to_owned()).key(format!("{}/menu/{part}", link.key));
        if keys.is_empty() {
            item
        } else {
            item.shortcut(keys.to_owned())
        }
    };
    let does = |item: MenuItem, f: fn(&Link<S>, &mut S, &mut Tx)| {
        let link = link.clone();
        item.on_select_tx(move |s: &mut S, tx| {
            (link.get_mut)(s).menu = None;
            f(&link, s, tx);
        })
    };
    let any = !state.chosen.is_empty();
    let locked = any && state.picked().iter().all(|e| e.locked);
    let edits = !state.reads;
    if any && !locked && edits {
        menu = menu.item(does(item("cut", &messages.cut, "Ctrl+X"), |link, s, tx| {
            if link.copy(s, tx) {
                link.run(s, C::Remove, tx);
            }
        }));
    }
    if any {
        menu = menu.item(does(
            item("copy", &messages.copy, "Ctrl+C"),
            |link, s, tx| {
                link.copy(s, tx);
            },
        ));
    }
    if edits {
        menu = menu.item(does(
            item("paste", &messages.paste, "Ctrl+V"),
            |link, s, tx| {
                link.paste(s, tx);
            },
        ));
    }
    if state.talks() {
        let at = state.menu.map(|press| {
            let [x, y] = state.origin;
            state.look_at().point([press.x - x, press.y - y])
        });
        let link = link.clone();
        let entry = item("comment", &messages.tool_comment, "C");
        menu = menu
            .separator()
            .item(entry.on_select_tx(move |s: &mut S, tx| {
                link.act(s, tx, |state| {
                    state.menu = None;
                    at.is_some_and(|at| state.remark_at(at, 8.0 / state.scale()))
                });
            }));
    }
    let groups = groups(messages, locked);
    for (at, group) in groups.into_iter().enumerate() {
        // The last ones are for the ground, the others for what is chosen.
        let ground = at == 4;
        let mut first = true;
        for (part, name, keys, command) in group {
            if ground == any || !state.can(command) {
                continue;
            }
            if std::mem::take(&mut first) {
                menu = menu.separator();
            }
            let (link, command) = (link.clone(), command);
            let entry = item(part, name, keys).danger(command == C::Remove);
            menu = menu.item(entry.on_select_tx(move |s: &mut S, tx| {
                (link.get_mut)(s).menu = None;
                link.run(s, command, tx);
            }));
        }
    }
    menu.build(kit, layer)
}

/// All keys, in a list over the canvas.
pub(super) fn keys<S: 'static>(link: &Link<S>, kit: &Kit, layer: &mut Vec<El>) {
    let messages = &link.messages;
    let layout = measures(kit);
    let mut all: Vec<(String, String)> = CanvasTool::ALL
        .into_iter()
        .map(|tool| {
            let (letter, digit) = tool.keys();
            let letter = letter.to_ascii_uppercase().to_string();
            let keys = digit.map_or(letter.clone(), |digit| format!("{letter}, {digit}"));
            (tool.name(messages).clone(), keys)
        })
        .collect();
    let more = [
        (&messages.edit, "Enter"),
        (&messages.walk, "PageUp, PageDown"),
        (&messages.nudge, "← ↑ → ↓"),
        (&messages.grow, "Ctrl+← ↑ → ↓"),
        (&messages.follow, "Alt+← ↑ → ↓"),
        (&messages.undo, "Ctrl+Z"),
        (&messages.redo, "Ctrl+Shift+Z"),
        (&messages.duplicate, "Ctrl+D"),
        (&messages.group, "Ctrl+G"),
        (&messages.ungroup, "Ctrl+Shift+G"),
        (&messages.lock, "Ctrl+Shift+L"),
        (&messages.remove, "Del"),
        (&messages.show_all, "Shift+1"),
        (&messages.show_chosen, "Shift+2"),
        (&messages.zoom_reset, "Ctrl+0"),
        (&messages.grid, "Ctrl+'"),
        (&messages.snap, "Alt+S"),
        (&messages.keep_tool, "Q"),
    ];
    all.extend(more.map(|(name, keys)| (name.clone(), keys.to_owned())));
    let panels = [
        (kit.ext::<CanvasCreateMessages>().title.clone(), "+"),
        (kit.ext::<CanvasLookMessages>().look.clone(), "S"),
        (kit.ext::<CanvasSlidesMessages>().overview.clone(), "M"),
    ];
    all.extend(panels.map(|(name, keys)| (name, keys.to_owned())));
    let roles = text_roles(kit);
    let body = roles.style(roles.body);
    let lines = all.into_iter().map(|(name, keys)| {
        row()
            .w_full()
            .gap(layout.space.group)
            .justify_between()
            .items_center()
            .child(text(name).font(body).color(kit.c.text_base))
            .child(text(keys).font(caption(kit)).color(kit.c.text_muted))
    });
    let get_mut = link.get_mut;
    let list = col().w_full().gap(layout.space.related).children(lines);
    let on_close = move |s: &mut S| get_mut(s).help = false;
    Dialog::new(format!("{}/keys", link.key), messages.keys.clone())
        .open(true)
        .close_label(messages.close.clone())
        .on_close(on_close)
        .body_padded(true)
        .body_scrollable(true)
        .child(list)
        .build(kit, layer);
}
