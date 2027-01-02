//! `block-editor@v1`, links, pictures, names and tables: `BLE-020` to `BLE-023`.

use rune_kit_extended::model::base::{Applied, Id, Loadable, RequestId};
use rune_kit_extended::model::editor::{BlockKind, CellAlign, TextStyle};
use rune_kit_extended::rune::{Key, Runtime};
use rune_kit_extended::view::document::LinkTarget;
use rune_kit_extended::view::editor::{BlockEditorEvent, MentionChoice};

use crate::block_host::{
    Host, blank, caret, caret_in, cell_key, mark, menu, open, pick, rows, words,
};
use crate::common::{built, command, drawn_in, focus_in, says};
use crate::support;

fn styles(rt: &Runtime<Host>, n: usize) -> Vec<(std::ops::Range<usize>, TextStyle)> {
    let text = &rt.state.ed.document().blocks()[n].text;
    let all = text.styles().iter();
    all.map(|s| (s.range.clone(), s.style.clone())).collect()
}

fn is_link(rt: &Runtime<Host>, address: &str) -> bool {
    styles(rt, 0)
        .iter()
        .any(|(_, style)| *style == TextStyle::Link(address.into()))
}

fn wanted_image(rt: &Runtime<Host>) -> RequestId {
    let found = rt.state.heard.iter().rev().find_map(|event| match event {
        BlockEditorEvent::ImageWanted(request) => Some(*request),
        _ => None,
    });
    found.expect("the editor asked for a picture")
}

/// Every question for names: its request and the letters.
fn asked(rt: &Runtime<Host>) -> Vec<(RequestId, String)> {
    let all = rt.state.heard.iter();
    all.filter_map(|event| match event {
        BlockEditorEvent::MentionsWanted { request, query } => Some((*request, query.clone())),
        _ => None,
    })
    .collect()
}

/// `BLE-015`, `BLE-020`, BJ2.2: a refused address leaves the text and is refused with words; an allowed one makes the
/// link in one step of undo.
#[test]
fn ble020_a_refused_address_leaves_the_text() {
    let m = words();
    let mut rt = open("see page now");
    mark(&mut rt, 0, 4..8);
    support::click(&mut rt, "ed/tools/link");
    assert!(!says(&mut rt, &m.link_refused));
    support::click(&mut rt, "ed/link-box/address");
    support::type_text(&mut rt, "javascript:alert(1)");
    support::click(&mut rt, "ed/link-box/insert");
    assert!(says(&mut rt, &m.link_refused));
    assert!(rows(&rt) == ["p see page now"] && styles(&rt, 0).is_empty());
    support::press(&mut rt, Key::Escape);
    assert!(!built(&rt, "ed/link-box/address"));
    mark(&mut rt, 0, 4..8);
    command(&mut rt, 'k');
    support::click(&mut rt, "ed/link-box/address");
    support::type_text(&mut rt, "https://x.org/");
    support::press(&mut rt, Key::Enter);
    assert_eq!(rows(&rt), ["p see page now"]);
    assert!(styles(&rt, 0) == [(4..8, TextStyle::Link("https://x.org/".into()))]);
    rt.state.ed.undo();
    assert!(styles(&rt, 0).is_empty());
}

/// `BLE-020`, BJ2.2: an opened link is only reported, and the user can take it away.
#[test]
fn ble020_a_link_is_reported_and_removed() {
    let mut rt = open("see [page](https://x.org/) now");
    caret(&mut rt, 0, 6);
    support::click(&mut rt, "ed/tools/link");
    support::click(&mut rt, "ed/link-box/open");
    let links: Vec<&LinkTarget> = rt
        .state
        .heard
        .iter()
        .filter_map(|event| match event {
            BlockEditorEvent::Link(target) => Some(target),
            _ => None,
        })
        .collect();
    assert_eq!(links, [&LinkTarget::Address("https://x.org/".into())]);
    assert!(rt.take_url_requests().is_empty());
    assert!(is_link(&rt, "https://x.org/"));
    if !built(&rt, "ed/link-box/remove") {
        caret(&mut rt, 0, 6);
        support::click(&mut rt, "ed/tools/link");
    }
    support::click(&mut rt, "ed/link-box/remove");
    assert!(styles(&rt, 0).is_empty());
    assert_eq!(rows(&rt), ["p see page now"]);
}

/// `BLE-021`, BJ2.3: the answer with a picture counts once and only for the open request.
#[test]
fn ble021_the_answer_with_a_picture_counts_once() {
    let mut rt = blank();
    support::click(&mut rt, "ed/tools/image");
    let first = wanted_image(&rt);
    let other = RequestId(first.0.wrapping_add(1_000));
    let ed = &mut rt.state.ed;
    assert_eq!(ed.insert_image(other, "A barn", "barn.png"), Applied::Stale);
    assert_eq!(
        ed.insert_image(first, "A barn", "barn.png"),
        Applied::Accepted
    );
    assert!(rows(&rt).contains(&"image barn.png A barn".to_owned()));
    let before = rows(&rt);
    let ed = &mut rt.state.ed;
    assert_eq!(ed.insert_image(first, "A cow", "cow.png"), Applied::Stale);
    assert_eq!(ed.no_image(first), Applied::Stale);
    assert_eq!(rows(&rt), before);
    support::settle(&mut rt);
    caret(&mut rt, 0, 0);
    support::click(&mut rt, "ed/tools/image");
    let second = wanted_image(&rt);
    assert_ne!(first, second);
    assert_eq!(rt.state.ed.no_image(second), Applied::Accepted);
    let answer = rt.state.ed.insert_image(second, "A cow", "cow.png");
    assert_eq!(answer, Applied::Stale);
}

/// `BLE-021`: words typed in the meantime stay as the description.
#[test]
fn ble021_typed_words_stay_as_the_description() {
    let mut rt = blank();
    support::click(&mut rt, "ed/tools/image");
    let request = wanted_image(&rt);
    support::type_text(&mut rt, "My words");
    let answer = rt.state.ed.insert_image(request, "A barn", "barn.png");
    assert_eq!(answer, Applied::Accepted);
    assert!(
        rows(&rt).contains(&"image barn.png My words".to_owned()),
        "{:?}",
        rows(&rt)
    );
}

/// `BLE-021`: a picture with an address is never replaced by another block, by no sign, key or action.
#[test]
fn ble021_a_picture_is_never_replaced() {
    let mut rt = open("above\n\n![words](a.png)");
    let held = |rt: &Runtime<Host>| {
        let all = rt.state.ed.document().blocks();
        all.iter()
            .any(|b| matches!(&b.kind, BlockKind::Image { address } if address == "a.png"))
    };
    caret(&mut rt, 1, 0);
    support::press(&mut rt, Key::Backspace);
    assert!(held(&rt));
    let last = rows(&rt).len() - 1;
    caret(&mut rt, last, 0);
    support::type_text(&mut rt, "# ");
    assert!(held(&rt));
    for name in ["bold", "table", "rule"] {
        support::click(&mut rt, &format!("ed/tools/{name}"));
        assert!(held(&rt), "{name}");
    }
    let picture = rt.state.ed.document().blocks().iter();
    let picture = picture
        .rev()
        .find(|b| matches!(b.kind, BlockKind::Image { .. }));
    let picture = picture.expect("the picture").id;
    for kind in [BlockKind::Paragraph, BlockKind::Quote, BlockKind::Divider] {
        rt.state
            .ed
            .change(|document| document.set_kind(picture, kind));
        assert!(held(&rt));
    }
}

/// `BLE-022`, BJ2.3: each letter behind `@` asks anew and cancels the older question; only the answer to the newest
/// one counts, and the chosen name stands in the text with its identity.
#[test]
fn ble022_a_chosen_name_keeps_its_identity() {
    let mut rt = blank();
    support::type_text(&mut rt, "ask @");
    support::type_text(&mut rt, "a");
    support::type_text(&mut rt, "d");
    let all = asked(&rt);
    let (old, _) = all[all.len() - 2].clone();
    let (new, query) = all[all.len() - 1].clone();
    assert_eq!(query, "ad");
    assert_ne!(old, new);
    assert!(
        rt.state
            .heard
            .iter()
            .any(|e| matches!(e, BlockEditorEvent::Cancelled(id) if *id == old))
    );
    let names = |name: &str| Loadable::Ready(vec![MentionChoice::new(Id::new("id-1"), name)]);
    assert_eq!(rt.state.ed.mentions(old, names("Old Ada")), Applied::Stale);
    assert_eq!(
        rt.state.ed.mentions(new, names("Ada L.")),
        Applied::Accepted
    );
    support::settle(&mut rt);
    let list = drawn_in(&rt, "ed/choice").concat();
    assert!(list.contains("Ada L.") && !list.contains("Old Ada"));
    support::press(&mut rt, Key::Enter);
    let text = rt.state.ed.document().blocks()[0].text.clone();
    assert!(text.text().starts_with("ask ") && text.text().contains("Ada L."));
    assert!(!text.text().contains("@ad"), "the letters are replaced");
    let found = styles(&rt, 0);
    assert!(found.len() == 1 && found[0].1 == TextStyle::Mention(Id::new("id-1")));
    assert!(text.text()[found[0].0.clone()].contains("Ada L."));
}

/// `BLE-022`: of an answer at most 50 names show. From the 50th one Down never comes to the 51st.
#[test]
fn ble022_at_most_fifty_names_show() {
    for (downs, last) in [(49, true), (50, false)] {
        let mut rt = blank();
        support::type_text(&mut rt, "@n");
        let (request, _) = asked(&rt).pop().expect("a question");
        let names =
            (1..=60).map(|n| MentionChoice::new(Id::new(format!("{n}")), format!("Name {n}.")));
        let answer = rt
            .state
            .ed
            .mentions(request, Loadable::Ready(names.collect()));
        assert_eq!(answer, Applied::Accepted);
        support::settle(&mut rt);
        assert!(drawn_in(&rt, "ed/choice").concat().contains("Name 1."));
        for _ in 0..downs {
            support::press(&mut rt, Key::Down);
        }
        for more in 51..=60 {
            assert!(
                !drawn_in(&rt, "ed/choice")
                    .concat()
                    .contains(&format!("Name {more}."))
            );
        }
        support::press(&mut rt, Key::Enter);
        let text = rows(&rt).concat();
        assert!(text.contains("Name "));
        assert!(!last || text.contains("Name 50."));
        assert!(!text.contains("Name 51."));
    }
}

/// `BLE-022`: an answer without names is said, the letters stay, and within a word `@` asks nothing.
#[test]
fn ble022_no_names_are_said_and_the_letters_stay() {
    let mut rt = blank();
    support::type_text(&mut rt, "@zz");
    let (request, _) = asked(&rt).pop().expect("a question");
    let answer = rt.state.ed.mentions(request, Loadable::Ready(Vec::new()));
    assert_eq!(answer, Applied::Accepted);
    support::settle(&mut rt);
    assert!(says(&mut rt, &words().no_mention));
    support::press(&mut rt, Key::Escape);
    assert!(!built(&rt, "ed/choice"));
    assert_eq!(rows(&rt), ["p @zz"]);
    let mut rt = blank();
    support::type_text(&mut rt, "me@home");
    assert!(asked(&rt).is_empty() && !built(&rt, "ed/choice"));
}

/// `BLE-023`, BJ2.1: the user writes in the cells of a new table, and each word is one of its texts.
#[test]
fn ble023_the_user_writes_in_cells() {
    let mut rt = blank();
    support::click(&mut rt, "ed/tools/table");
    let all = rt.state.ed.document().blocks();
    let n = all
        .iter()
        .position(|b| matches!(b.kind, BlockKind::Table(_)));
    let n = n.expect("there is a table");
    for (row, column, letters) in [(0, 0, "head"), (1, 0, "cell")] {
        let key = cell_key(&rt, n, row, column);
        support::click(&mut rt, &key);
        assert!(focus_in(&rt, &key));
        support::type_text(&mut rt, letters);
    }
    let BlockKind::Table(table) = &rt.state.ed.document().blocks()[n].kind else {
        panic!("the table is gone");
    };
    assert_eq!(table.cell(0, 0).map(|t| t.text()), Some("head"));
    assert_eq!(table.cell(1, 0).map(|t| t.text()), Some("cell"));
}

/// `BLE-023`, `BLE-017`, BJ2.1: rows and columns are inserted and deleted from the menu, a column gets its side, each in
/// one step of undo. Which side a new row or column comes to is not said, so only the texts count.
#[test]
fn ble023_rows_and_columns_come_and_go() {
    let m = words();
    for (entry, row, column, after) in [
        (&m.row_insert, 1, 0, None),
        (&m.column_insert, 1, 0, None),
        (&m.row_delete, 1, 0, Some("table a|b/e|f")),
        (&m.column_delete, 1, 0, Some("table b/d/f")),
    ] {
        let mut rt = open("| a | b |\n|---|---|\n| c | d |\n| e | f |");
        let cell = cell_key(&rt, 0, row, column);
        caret_in(&mut rt, &cell, 0);
        menu(&mut rt, entry);
        let now = rows(&rt);
        if let Some(after) = after {
            assert_eq!(now, [after]);
        } else {
            let BlockKind::Table(table) = &rt.state.ed.document().blocks()[0].kind else {
                panic!("the table is gone");
            };
            assert_eq!(
                table.rows() * table.columns(),
                if entry == &m.row_insert { 8 } else { 9 }
            );
            for letter in ["a", "b", "c", "d", "e", "f"] {
                assert!(now[0].contains(letter));
            }
        }
        rt.state.ed.undo();
        assert_eq!(rows(&rt), ["table a|b/c|d/e|f"], "{entry}");
    }
}

/// `BLE-023`: the menu sets the side of a column, and the last row and the last column stay.
#[test]
fn ble023_a_column_has_a_side_and_the_last_ones_stay() {
    let m = words();
    let mut rt = open("| a | b |\n|---|---|\n| c | d |");
    let cell = cell_key(&rt, 0, 1, 1);
    caret_in(&mut rt, &cell, 0);
    for (entry, side) in [
        (&m.align_end, CellAlign::End),
        (&m.align_center, CellAlign::Center),
        (&m.align_start, CellAlign::Start),
    ] {
        menu(&mut rt, entry);
        let BlockKind::Table(table) = &rt.state.ed.document().blocks()[0].kind else {
            panic!("the table is gone");
        };
        assert!(
            table.align(1) == side && table.align(0) == CellAlign::Start,
            "{entry}"
        );
        let cell = cell_key(&rt, 0, 1, 1);
        caret_in(&mut rt, &cell, 0);
    }
    let mut rt = open("| a |\n|---|");
    let cell = cell_key(&rt, 0, 0, 0);
    for entry in [&m.row_delete, &m.column_delete] {
        caret_in(&mut rt, &cell, 0);
        support::click(&mut rt, "ed/tools/block");
        let there = rt.elements().into_iter().any(|e| {
            e.accessible_name.as_deref() == Some(entry.as_str()) && !e.disabled && !e.exiting
        });
        if there {
            pick(&mut rt, entry);
        } else {
            support::press(&mut rt, Key::Escape);
        }
        assert_eq!(rows(&rt), ["table a"], "{entry}");
    }
}
