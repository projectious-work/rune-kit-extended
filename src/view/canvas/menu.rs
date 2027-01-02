//! The menu of a canvas at the pointer, and the list of its keys.

use crate::view::tokens::Readable;
use rune::{El, PointerPress, Tx, col, row, text};
use rune_kit::{Dialog, Kit, Menu, MenuEntry, MenuItem, context_menu};

use super::command::{CanvasCommand, Reorder};
use super::state::CanvasState;
use super::tool::CanvasTool;
use super::view::Link;
use crate::model::canvas::{Arrangement, ClusterBy, Kind, Paper};
use crate::view::messages::{
    CanvasCreateMessages, CanvasLookMessages, CanvasMessages, CanvasPresenceMessages,
    CanvasSlidesMessages,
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
            ("frame", &messages.frame_around, "", C::FrameAround),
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
            ("land", &messages.land, "Alt+Enter", C::Land),
            ("lock", lock, "Ctrl+Shift+L", C::Lock),
            ("remove", &messages.remove, "Del", C::Remove),
        ],
        vec![
            ("choose-all", &messages.choose_all, "Ctrl+A", C::ChooseAll),
            ("find", &messages.find, "Ctrl+F", C::Find),
            ("show-all", &messages.show_all, "Shift+1", C::ShowAll),
            ("unlock-all", &messages.unlock_all, "", C::UnlockAll),
        ],
    ]
}

/// A part of the menu that opens beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Submenu {
    /// The kinds that something can become.
    Turn,
    /// The ways to put elements in order.
    Arrange,
}

impl Submenu {
    const ALL: [Submenu; 2] = [Submenu::Turn, Submenu::Arrange];

    fn part(self) -> &'static str {
        match self {
            Submenu::Turn => "turn",
            Submenu::Arrange => "arrange",
        }
    }

    fn name(self, messages: &CanvasMessages) -> &str {
        match self {
            Submenu::Turn => &messages.turn,
            Submenu::Arrange => &messages.arrange,
        }
    }

    fn entries(self, messages: &CanvasMessages) -> Vec<Entry<'_>> {
        use CanvasCommand as C;
        match self {
            Submenu::Turn => vec![
                (
                    "note",
                    &messages.note,
                    "",
                    C::Turn(Kind::Note(Paper::Square)),
                ),
                ("card", &messages.card, "", C::Turn(Kind::Card)),
                ("text", &messages.text, "", C::Turn(Kind::Text)),
                (
                    "rectangle",
                    &messages.rectangle,
                    "",
                    C::Turn(Kind::Rectangle),
                ),
                ("diamond", &messages.diamond, "", C::Turn(Kind::Diamond)),
                ("ellipse", &messages.ellipse, "", C::Turn(Kind::Ellipse)),
                ("table", &messages.to_table, "", C::ToTable),
                ("notes", &messages.to_notes, "", C::ToNotes),
            ],
            Submenu::Arrange => vec![
                ("row", &messages.in_row, "", C::Arrange(Arrangement::Row)),
                (
                    "column",
                    &messages.in_column,
                    "",
                    C::Arrange(Arrangement::Column),
                ),
                ("grid", &messages.in_grid, "", C::Arrange(Arrangement::Grid)),
                ("pile", &messages.in_pile, "", C::Arrange(Arrangement::Pile)),
                ("color", &messages.by_color, "", C::Sort(ClusterBy::Color)),
                ("tag", &messages.by_tag, "", C::Sort(ClusterBy::Tag)),
                (
                    "author",
                    &messages.by_author,
                    "",
                    C::Sort(ClusterBy::Author),
                ),
            ],
        }
    }
}

/// The parts that open beside the menu, with what can be done now.
fn submenus<S: 'static>(
    link: &Link<S>,
    state: &CanvasState,
    item: &dyn Fn(&str, &str, &str) -> MenuItem,
) -> Vec<MenuItem> {
    let mut all = Vec::new();
    for part in Submenu::ALL {
        let entries = part.entries(&link.messages).into_iter();
        let entries = entries.filter(|(.., command)| state.can(*command));
        let entries = entries.map(|(name, words, keys, command)| {
            let link = link.clone();
            let key = format!("{}/{name}", part.part());
            MenuEntry::item(item(&key, words, keys).on_select_tx(move |s: &mut S, tx| {
                let state = (link.get_mut)(s);
                (state.menu, state.submenu) = (None, None);
                link.run(s, command, tx);
            }))
        });
        let entries: Vec<MenuEntry> = entries.collect();
        if entries.is_empty() {
            continue;
        }
        let get_mut = link.get_mut;
        all.push(
            item(part.part(), part.name(&link.messages), "")
                .submenu(entries, state.submenu == Some(part))
                .on_submenu(move |s: &mut S, open| {
                    let state = get_mut(s);
                    if open {
                        state.submenu = Some(part);
                    } else if state.submenu == Some(part) {
                        state.submenu = None;
                    }
                }),
        );
    }
    all
}

/// The entry that asks for a comment about the place of the menu.
fn comments<S: 'static>(entry: MenuItem, link: &Link<S>, state: &CanvasState) -> MenuItem {
    let at = state.menu.map(|press| {
        let [x, y] = state.origin;
        state.look_at().point([press.x - x, press.y - y])
    });
    let link = link.clone();
    entry.on_select_tx(move |s: &mut S, tx| {
        link.act(s, tx, |state| {
            state.menu = None;
            at.is_some_and(|at| state.remark_at(at, 8.0 / state.scale()))
        });
    })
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
        .on_close(move |s: &mut S| {
            let state = get_mut(s);
            (state.menu, state.submenu) = (None, None);
        });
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
    if edits && !any {
        menu = menu.item(does(
            item("paste-notes", &messages.paste_notes, ""),
            |link, s, tx| link.paste_lines(s, false, tx),
        ));
        menu = menu.item(does(
            item("paste-mind", &messages.paste_mind, ""),
            |link, s, tx| link.paste_lines(s, true, tx),
        ));
    }
    for (at, part) in submenus(link, state, &item).into_iter().enumerate() {
        if at == 0 {
            menu = menu.separator();
        }
        menu = menu.item(part);
    }
    if state.talks() {
        let entry = item("comment", &messages.tool_comment, "C");
        menu = menu.separator().item(comments(entry, link, state));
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
        (&messages.land, "Alt+Enter"),
        (&messages.group, "Ctrl+G"),
        (&messages.ungroup, "Ctrl+Shift+G"),
        (&messages.lock, "Ctrl+Shift+L"),
        (&messages.remove, "Del"),
        (&messages.find, "Ctrl+F"),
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
        (kit.ext::<CanvasPresenceMessages>().show.clone(), "U"),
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
            .child(text(name).readable(kit).font(body).color(kit.c.text_base))
            .child(
                text(keys)
                    .readable(kit)
                    .font(caption(kit))
                    .color(kit.c.text_muted),
            )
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
