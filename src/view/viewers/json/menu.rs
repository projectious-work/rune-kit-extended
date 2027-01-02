//! The menu of a row in a tree of structured data.

use rune::{El, Tx};
use rune_kit::{Kit, Menu, MenuEntry, MenuItem, context_menu};

use super::act::{Deed, possible};
use super::state::Opened;
use super::{Link, Step, words};
use crate::model::viewers::JsonKind;
use crate::view::messages::{JsonEditMessages, ViewerMessages, fill};

const KINDS: [(&str, JsonKind); 6] = [
    ("text", JsonKind::Text),
    ("number", JsonKind::Number),
    ("bool", JsonKind::Bool),
    ("null", JsonKind::Null),
    ("object", JsonKind::Object),
    ("list", JsonKind::List),
];

fn kind_text(own: &JsonEditMessages, kind: JsonKind) -> &String {
    match kind {
        JsonKind::Text => &own.kind_text,
        JsonKind::Number => &own.kind_number,
        JsonKind::Bool => &own.kind_bool,
        JsonKind::Null => &own.kind_null,
        JsonKind::Object => &own.kind_object,
        JsonKind::List => &own.kind_list,
    }
}

/// The tree with its menu. While that is closed, nothing goes into `layer`.
pub(super) fn around<S: 'static>(
    list: El,
    link: &Link<S>,
    s: &S,
    (kit, layer): (&Kit, &mut Vec<El>),
    messages: &ViewerMessages,
) -> El {
    let Some(hands) = &link.hands else {
        return list;
    };
    let state = (link.get)(s);
    let close = link.get_mut;
    let menu = context_menu(
        format!("{}/menu", link.key),
        list,
        state.menu.map(|menu| menu.at),
    )
    .focus_return(link.tree_key())
    .on_close(move |s: &mut S| close(s).menu = None);
    // The box around the tree takes the room that the tree would have.
    let filled = |around: El| around.grow(1.0).self_stretch().min_w(0.0).min_h(0.0);
    let row = state.menu.and_then(|menu| {
        let tree = &state.tree;
        let row = tree
            .row(tree.cursor())
            .filter(|row| row.value == menu.value)?;
        Some((menu, row))
    });
    let Some((opened, row)) = row else {
        return filled(menu.build(kit, layer));
    };
    let (name, _) = words(messages, state.tree.document(), row);
    let menu = menu.label(fill(&hands.words.menu, &[("name", &name)]));
    filled(entries(menu, link, s, opened, kit, messages).build(kit, layer))
}

fn entries<S: 'static>(
    mut menu: Menu,
    link: &Link<S>,
    s: &S,
    Opened { value, kinds, .. }: Opened,
    kit: &Kit,
    messages: &ViewerMessages,
) -> Menu {
    let Some(hands) = &link.hands else {
        return menu;
    };
    let (own, document) = (&hands.words, (link.get)(s).tree.document());
    let item = |part: &str, name: &str, keys: &str| {
        let item = MenuItem::new(name.to_owned()).key(format!("{}/menu/{part}", link.key));
        // Who uses a finger has no keys at hand.
        if keys.is_empty() || kit.touch_controls() {
            item
        } else if cfg!(target_os = "macos") {
            item.shortcut(keys.replace("Ctrl+", "⌘").replace("Alt+", "⌥"))
        } else {
            item.shortcut(keys.to_owned())
        }
    };
    let does = |item: MenuItem, deed: Deed| {
        let link = link.clone();
        item.disabled(hands.locked || !possible(document, value, deed))
            .on_select_tx(move |s: &mut S, tx: &mut Tx| {
                (link.get_mut)(s).menu = None;
                link.act(s, value, deed, None, tx);
            })
    };
    let copies = |item: MenuItem, step: Step| {
        let (link, copied) = (link.clone(), messages.data_copied.clone());
        item.on_select_tx(move |s: &mut S, tx: &mut Tx| {
            (link.get_mut)(s).menu = None;
            link.step(s, step, &copied, tx);
        })
    };
    let now = document.kind(value);
    let choices = KINDS.map(|(part, kind)| {
        let entry = item(&format!("kind/{part}"), kind_text(own, kind), "");
        MenuEntry::item(does(entry, Deed::Kind(kind)).radio(now == Some(kind)))
    });
    let get_mut = link.get_mut;
    let kind = item("kind", &own.kind, "")
        .disabled(hands.locked)
        .submenu(choices.into(), kinds)
        .on_submenu(move |s: &mut S, open| {
            if let Some(menu) = &mut get_mut(s).menu {
                menu.kinds = open;
            }
        });
    let groups = [
        vec![
            does(item("edit-value", &own.edit_value, "Enter"), Deed::Value),
            does(item("edit-name", &own.edit_name, "F2"), Deed::Name),
            kind,
        ],
        vec![
            does(item("add-inside", &own.add_inside, ""), Deed::Inside),
            does(item("add-below", &own.add_below, ""), Deed::Below),
            does(item("duplicate", &own.duplicate, "Ctrl+D"), Deed::Duplicate),
        ],
        vec![
            does(item("move-up", &own.move_up, "Alt+↑"), Deed::Up),
            does(item("move-down", &own.move_down, "Alt+↓"), Deed::Down),
            does(item("move-out", &own.move_out, "Alt+←"), Deed::Out),
            does(item("move-in", &own.move_in, "Alt+→"), Deed::In),
        ],
        vec![
            copies(item("copy", &messages.data_copy, "Ctrl+C"), Step::Copy),
            copies(
                item("copy-path", &messages.data_copy_path, "Ctrl+Shift+C"),
                Step::CopyPath,
            ),
        ],
        vec![does(item("remove", &own.remove, "Del"), Deed::Remove).danger(true)],
    ];
    for (at, group) in groups.into_iter().enumerate() {
        if at > 0 {
            menu = menu.separator();
        }
        for entry in group {
            menu = menu.item(entry);
        }
    }
    menu
}
