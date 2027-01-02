//! `kanban-board@v2`: the board, its selection and moving cards by keys, buttons and pointer.

use rune_kit_extended::model::base::Applied;
use rune_kit_extended::rune::{Key, TouchPhase};
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::patterns::{Board, BoardColumn, BoardEvent, CardMove};

use crate::common::{
    announced, apart, built, drag, get, ground, hold, hush, id, ids, keys, letter, middle,
    middle_of, numbers, picture, press_at, redrawn, release, rest_finger, says, seen, strength,
    texts_in, there, title, told, words_of,
};
use crate::kanban_host::{
    FOCUS, WIDE, Window, at_board, board, card, card_key, choose, columns, host, open, order,
    place, proposed, the_move,
};
use crate::support::{click, press, rect, settle};

/// The names of a column: of the column itself and of its list.
fn column_words(rt: &Window, column: &str) -> String {
    let all = seen(rt).into_iter().filter(|node| {
        node.key == format!("kan/column/{column}") || node.key == format!("kan/list/{column}")
    });
    all.map(|node| [node.name, node.about, node.value].join(" "))
        .collect::<Vec<String>>()
        .join(" ")
}

/// The texts on the screen within a column.
fn column_texts(rt: &Window, column: &str) -> String {
    let area = rect(rt, &format!("kan/column/{column}"));
    let all = crate::common::texts_in(rt, area).into_iter();
    all.map(|(text, _)| text).collect::<Vec<String>>().join(" ")
}

/// `KAN-001`, `KAN-002`, J1.1: cards keep the order of the host in their column; repeated
/// identities and unknown columns are refused.
#[test]
fn kan001_a_board_is_columns_and_cards() {
    let all = board();
    assert_eq!(order(&all, "todo"), ["a", "b", "c"]);
    assert_eq!(order(&all, "doing"), ["d", "e"]);
    assert!(order(&all, "done").is_empty());
    assert_eq!(all.len(), 5);
    assert_eq!(all.column_of(&id("e")).unwrap().id, id("doing"));
    let full = card("x", "todo")
        .assignee("Mira")
        .labels(["Fast", "Small"])
        .due("Friday");
    let one = Board::new(columns(), vec![full.clone()]).unwrap();
    assert_eq!(one.card(&id("x")), Some(&full));
    let code = |columns: Vec<BoardColumn>, cards| Board::new(columns, cards).unwrap_err().code();
    let mut twice = columns();
    twice.push(BoardColumn::new("todo", "Again"));
    assert_eq!(code(twice, vec![]), "duplicate_id");
    let cards = vec![card("a", "todo"), card("a", "doing")];
    assert_eq!(code(columns(), cards), "duplicate_id");
    assert_eq!(code(columns(), vec![card("a", "nowhere")]), "unknown_id");
    assert!(Board::new(vec![], vec![]).unwrap().is_empty());
}

/// `KAN-003`: applying a move gives a new board, its inverse the old one; a card or a place that is
/// not there gives `unknown_id`, and the old board stays.
#[test]
fn kan003_a_move_has_a_way_back() {
    let all = board();
    let change = CardMove {
        card: id("a"),
        from: place("todo", None, Some("b")),
        to: place("doing", None, Some("e")),
    };
    let next = all.applied(&change).unwrap();
    assert_eq!(order(&next, "doing"), ["d", "a", "e"]);
    assert_eq!(order(&next, "todo"), ["b", "c"]);
    assert_eq!(order(&all, "todo"), ["a", "b", "c"], "the old one stays");
    let inverse = change.inverse();
    assert_eq!((&inverse.from, &inverse.to), (&change.to, &change.from));
    let back = next.applied(&inverse).unwrap();
    assert_eq!(order(&back, "todo"), ["a", "b", "c"]);
    assert_eq!(order(&back, "doing"), ["d", "e"]);
    let end = CardMove {
        to: place("done", None, None),
        ..change.clone()
    };
    assert_eq!(order(&all.applied(&end).unwrap(), "done"), ["a"]);
    for wrong in [
        CardMove {
            card: id("nobody"),
            ..change.clone()
        },
        CardMove {
            to: place("nowhere", None, None),
            ..change.clone()
        },
        CardMove {
            to: place("doing", None, Some("nobody")),
            ..change
        },
    ] {
        assert_eq!(all.applied(&wrong).unwrap_err().code(), "unknown_id");
    }
}

/// `KAN-010`, `KAN-011`, `KAN-040`, J1.1: a list for each column with its title and count; the one
/// with a limit says count and limit, and in words that it is at or over it; the empty one says so.
#[test]
fn kan010_columns_say_their_count_and_limit() {
    let mut rt = open(host(board()), WIDE);
    for (column, name, count) in [("todo", "To do", 3), ("doing", "Doing", 2)] {
        let words = column_words(&rt, column);
        assert!(words.contains(name), "{words}");
        assert!(numbers(&words).contains(&count), "{words}");
        let shown = column_texts(&rt, column);
        assert!(shown.contains(name), "{shown}");
        assert!(numbers(&shown).contains(&count), "{shown}");
    }
    let places = ["todo", "doing", "done"].map(|name| rect(&rt, &format!("kan/column/{name}")));
    assert!(places[0][0] + places[0][2] <= places[1][0]);
    assert!(places[1][0] + places[1][2] <= places[2][0]);
    assert!(column_words(&rt, "doing").contains("[[full]]"));
    assert!(!column_words(&rt, "todo").contains("[[full]]"));
    assert!(says(&mut rt, "[[no_cards]]"));
    let with = |count: usize| {
        let cards = (0..count).map(|n| card(&format!("c{n}"), "doing"));
        let board = Board::new(columns(), cards.collect()).unwrap();
        let words = column_words(&open(host(board), WIDE), "doing");
        (words.contains("[[full]]"), words.contains("[[over]]"))
    };
    assert_eq!(with(1), (false, false), "one below the limit");
    assert_eq!(with(2), (true, false));
    assert!(with(3).1, "one above the limit");
    let mut rt = open(host(Board::new(vec![], vec![]).unwrap()), WIDE);
    assert!(says(&mut rt, "[[no_columns]]"));
}

/// `KAN-011`, `KAN-040`: a long title is cut off on screen and whole in the name of the card, with
/// its facts.
#[test]
fn kan011_long_titles_stay_whole_in_the_name() {
    let long = "A title that is much longer than any card of this board can show ".repeat(6);
    let mut one = card("a", "todo")
        .assignee("Mira")
        .labels(["Fast"])
        .due("Friday");
    one.title = long.trim().to_owned();
    let all = Board::new(columns(), vec![one.clone(), card("b", "todo")]).unwrap();
    let rt = open(host(all), WIDE);
    let words = words_of(&rt, &card_key("a"));
    for part in [one.title.as_str(), "Mira", "Fast", "Friday"] {
        assert!(words.contains(part), "{part} in {words}");
    }
    let (a, b) = (rect(&rt, &card_key("a")), rect(&rt, &card_key("b")));
    assert!(
        (a[3] - b[3]).abs() < 1.0,
        "the card stays as high as others"
    );
}

/// `KAN-040`: the board is one focusable element with a name and a summary, the cards are items of
/// lists, and the selected one is marked.
#[test]
fn kan040_the_board_is_one_element_with_lists() {
    let rt = at_board(host(board()), "b");
    let own = get(&rt, FOCUS);
    assert!(!own.name.is_empty());
    let words = words_of(&rt, FOCUS);
    assert!(numbers(&words).contains(&5), "a summary: {words}");
    let all = seen(&rt);
    let lists = all.iter().filter(|node| node.role.contains("List"));
    assert!(lists.count() >= 3, "a list for each column");
    let chosen: Vec<&str> = all
        .iter()
        .filter(|node| node.key.starts_with("kan/card/") && node.selected == Some(true))
        .map(|node| node.key.as_str())
        .collect();
    assert_eq!(chosen, ["kan/card/b"]);
    let focusable = rt.elements().into_iter().filter(|one| {
        one.focusable
            && one
                .key
                .as_deref()
                .is_some_and(|key| key.starts_with("kan/card/"))
    });
    assert_eq!(focusable.count(), 0, "cards are no tab stops");
}

/// Columns with cards `0-0`, `0-1` and so on.
fn many(columns: usize, each: usize) -> Board {
    let all = (0..columns).map(|n| BoardColumn::new(format!("{n}"), format!("Column {n}")));
    let cards = (0..columns).flat_map(|column| {
        (0..each).map(move |n| card(&format!("{column}-{n}"), &column.to_string()))
    });
    Board::new(all.collect(), cards.collect()).unwrap()
}

/// `KAN-013`, J1.2: about 5,000 cards in 6 columns build no more than 60 in the same window.
#[test]
fn kan013_only_the_visible_cards_are_built() {
    let small = open(host(many(6, 10)), WIDE);
    let large = open(host(many(6, 834)), WIDE);
    let count = built(&large, "kan/card/");
    assert!(count > 0 && count <= built(&small, "kan/card/"), "{count}");
}

/// `KAN-012`: the selected card comes into view sideways and up and down when keys change it, and
/// so does the target of a move.
#[test]
fn kan012_keys_bring_the_selected_card_into_view() {
    let mut rt = open(host(many(8, 40)), (900.0, 600.0));
    choose(&mut rt, "0-0");
    crate::common::focus(&mut rt, FOCUS);
    let inside = |rt: &Window, key: &str| {
        let [x, y, width, height] = rect(rt, key);
        x >= -1.0 && y >= 0.0 && x + width <= 901.0 && y + height <= 601.0
    };
    press(&mut rt, Key::End);
    settle(&mut rt);
    assert!(inside(&rt, &card_key("0-39")));
    press(&mut rt, Key::Home);
    for _ in 0..7 {
        press(&mut rt, Key::Right);
    }
    settle(&mut rt);
    let now = rt.state.kan.selected().unwrap().to_string();
    assert!(now.starts_with("7-"), "{now}");
    assert!(inside(&rt, &card_key(&now)));
    press(&mut rt, Key::Enter);
    for _ in 0..7 {
        press(&mut rt, Key::Left);
    }
    settle(&mut rt);
    let column = rect(&rt, "kan/column/0");
    assert!(column[0] >= -1.0 && column[0] + column[2] <= 901.0);
}

/// `KAN-020`, J2.1: the keys select a card, each change reported once and told; columns without
/// cards are passed by.
#[test]
fn kan020_keys_select_a_card() {
    let mut cards = board().cards().to_vec();
    cards.push(card("z", "last"));
    let mut all = columns();
    all.push(BoardColumn::new("last", "Last"));
    let mut rt = at_board(host(Board::new(all, cards).unwrap()), "a");
    for (key, want) in [
        (Key::Down, "b"),
        (Key::End, "c"),
        (Key::Up, "b"),
        (Key::Home, "a"),
        (Key::Right, "d"),
        (Key::Right, "z"),
        (Key::Left, "d"),
        (Key::Left, "a"),
    ] {
        rt.state.events.clear();
        hush(&mut rt);
        press(&mut rt, key.clone());
        assert_eq!(rt.state.kan.selected(), Some(&id(want)), "{key:?}");
        assert_eq!(rt.state.events, [BoardEvent::CurrentChanged(id(want))]);
        assert!(told(&mut rt, FOCUS, &card_key(want), &title(want)));
    }
}

/// `KAN-020`, J3.2: a click selects a card, once reported; a new board without it clears the
/// selection, one with it elsewhere keeps it.
#[test]
fn kan020_a_click_selects_and_new_boards_keep_it() {
    let mut rt = open(host(board()), WIDE);
    let middle = middle_of(&rt, &card_key("b"));
    press_at(&mut rt, middle);
    assert_eq!(rt.state.events, [BoardEvent::CurrentChanged(id("b"))]);
    let moved = Board::new(columns(), vec![card("b", "done"), card("a", "todo")]).unwrap();
    rt.state.kan.set_board(moved);
    settle(&mut rt);
    assert_eq!(rt.state.kan.selected(), Some(&id("b")));
    let gone = Board::new(columns(), vec![card("a", "todo")]).unwrap();
    rt.state.kan.set_board(gone);
    settle(&mut rt);
    assert_eq!(rt.state.kan.selected(), None);
    assert!(!rt.state.kan.select(&id("b")));
}

/// `KAN-022`, `KAN-023`, `KAN-024`, J2.2: picked up by Enter, Space or M, one column to
/// the right and one place down, then dropped: one proposal with both places. The card stays
/// until the host has the new board.
#[test]
fn kan024_moving_by_keys_gives_one_proposal() {
    for start in [
        Key::Enter,
        crate::common::text_key(" "),
        crate::common::text_key("m"),
    ] {
        let mut rt = at_board(host(board()), "a");
        press(&mut rt, start);
        assert!(!announced(&mut rt).is_empty(), "picking up is announced");
        assert_eq!(rt.state.kan.holding().unwrap().card, id("a"));
        press(&mut rt, Key::Right);
        let heard = announced(&mut rt);
        assert!(heard.contains("Doing"), "the column is announced: {heard}");
        press(&mut rt, Key::Home);
        hush(&mut rt);
        press(&mut rt, Key::Down);
        let heard = announced(&mut rt);
        assert!(numbers(&heard).contains(&2), "the position: {heard}");
        assert!(proposed(&rt).is_empty());
        press(&mut rt, Key::Enter);
        let want = CardMove {
            card: id("a"),
            from: place("todo", None, Some("b")),
            to: place("doing", None, Some("e")),
        };
        assert_eq!(the_move(&rt), want);
        assert!(!announced(&mut rt).is_empty(), "proposing is announced");
        assert_eq!(rt.state.kan.holding(), None);
        assert_eq!(order(rt.state.kan.board(), "todo"), ["a", "b", "c"]);
        let (number, open) = {
            let all = rt.state.kan.proposals();
            (all[0].number, all.len())
        };
        assert_eq!(open, 1);
        assert_eq!(rt.state.kan.accept(number), Applied::Accepted);
        let next = rt.state.kan.board().applied(&want).unwrap();
        rt.state.kan.set_board(next);
        settle(&mut rt);
        assert_eq!(order(rt.state.kan.board(), "doing"), ["d", "a", "e"]);
        assert!(rt.state.kan.proposals().is_empty());
        let (a, d) = (rect(&rt, &card_key("a")), rect(&rt, &card_key("d")));
        assert!((a[0] - d[0]).abs() < 1.0 && a[1] > d[1]);
        assert_eq!(rt.state.kan.accept(number), Applied::Stale);
    }
}

/// `KAN-024`, J2.2: dropped where it was, and Escape: nothing is reported.
#[test]
fn kan024_no_change_and_escape_report_nothing() {
    for steps in [
        vec![Key::Enter],
        vec![Key::Right, Key::Left, Key::Home, Key::Enter],
        vec![Key::Right, Key::Escape],
    ] {
        let mut rt = at_board(host(board()), "a");
        press(&mut rt, Key::Enter);
        keys(&mut rt, &steps);
        assert_eq!(rt.state.kan.holding(), None, "{steps:?}");
        assert!(proposed(&rt).is_empty(), "{steps:?}");
    }
    let mut rt = at_board(host(board()), "a");
    press(&mut rt, Key::Enter);
    hush(&mut rt);
    press(&mut rt, Key::Escape);
    assert!(!announced(&mut rt).is_empty(), "cancelling is announced");
}

/// `KAN-023`, `KAN-025`, J2.3: over the column at its limit the held card makes it say that it
/// would be exceeded; the move is proposed all the same.
#[test]
fn kan025_a_limit_informs_and_does_not_prevent() {
    let mut rt = at_board(host(board()), "a");
    press(&mut rt, Key::Enter);
    assert!(!says(&mut rt, "[[over]]"));
    press(&mut rt, Key::Right);
    assert!(says(&mut rt, "[[over]]"));
    press(&mut rt, Key::Enter);
    assert_eq!(the_move(&rt).to.column, id("doing"));
}

/// `KAN-021`, `KAN-041`: where moving is off its keys and buttons do nothing, the others select.
#[test]
fn kan021_moving_is_off_at_first() {
    let mut given = host(board());
    given.editable = false;
    let mut rt = at_board(given, "a");
    for key in [
        Key::Enter,
        crate::common::text_key(" "),
        crate::common::text_key("m"),
    ] {
        press(&mut rt, key);
        assert_eq!(rt.state.kan.holding(), None);
    }
    assert!(!there(&rt, "kan/toolbar/move"));
    let (from, to) = (
        middle_of(&rt, &card_key("a")),
        middle_of(&rt, "kan/list/done"),
    );
    drag(&mut rt, from, to);
    assert!(proposed(&rt).is_empty());
    crate::common::focus(&mut rt, FOCUS);
    press(&mut rt, Key::Down);
    assert_eq!(rt.state.kan.selected(), Some(&id("b")));
}

/// `KAN-021`, J2.3: a locked card and one that waits for an answer are not moved and say why, by
/// keys and by dragging.
#[test]
fn kan021_locked_and_waiting_cards_stay() {
    for waits in [false, true] {
        let mut given = host(board());
        if !waits {
            given.locked = ids(&["a"]);
        }
        let mut rt = at_board(given, "a");
        if waits {
            keys(&mut rt, &[Key::Enter, Key::Right, Key::Enter]);
            assert_eq!(proposed(&rt).len(), 1);
            rt.state.events.clear();
        }
        let why = if waits { "[[waiting]]" } else { "[[locked]]" };
        press(&mut rt, Key::Enter);
        assert_eq!(rt.state.kan.holding(), None);
        assert!(says(&mut rt, why), "{why}");
        let (from, to) = (
            middle_of(&rt, &card_key("a")),
            middle_of(&rt, "kan/list/done"),
        );
        drag(&mut rt, from, to);
        assert!(proposed(&rt).is_empty());
        assert!(says(&mut rt, why), "{why}");
    }
}

/// `KAN-022`, J3.2: the buttons pick up, move, drop and cancel without a drag.
#[test]
fn kan022_buttons_move_a_card() {
    let mut rt = at_board(host(board()), "a");
    for button in ["move", "right", "up", "up", "down", "drop"] {
        click(&mut rt, &format!("kan/toolbar/{button}"));
    }
    assert_eq!(the_move(&rt).to, place("doing", None, Some("e")));
    let mut rt = at_board(host(board()), "a");
    for button in ["move", "right", "left", "right", "cancel"] {
        click(&mut rt, &format!("kan/toolbar/{button}"));
    }
    assert!(proposed(&rt).is_empty());
    assert_eq!(rt.state.kan.holding(), None);
}

/// Between the cards `d` and `e`.
fn between(rt: &Window) -> (f32, f32) {
    let (d, e) = (rect(rt, &card_key("d")), rect(rt, &card_key("e")));
    (d[0] + d[2] / 2.0, f32::midpoint(d[1] + d[3], e[1]))
}

/// `KAN-022`, `KAN-024`, J3.1: dragged between two cards of another column: one proposal before the
/// lower one. A drag back or Escape reports nothing.
#[test]
fn kan022_a_drag_moves_a_card_between_two_others() {
    let mut rt = open(host(board()), WIDE);
    let (from, to) = (middle_of(&rt, &card_key("a")), between(&rt));
    drag(&mut rt, from, to);
    assert_eq!(
        the_move(&rt),
        CardMove {
            card: id("a"),
            from: place("todo", None, Some("b")),
            to: place("doing", None, Some("e")),
        }
    );
    for way in ["home", "escape", "cancel"] {
        let mut rt = open(host(board()), WIDE);
        hold(&mut rt, from, to);
        match way {
            "home" => {
                rt.pointer_move(from.0, from.1);
                release(&mut rt, from);
            }
            "escape" => {
                press(&mut rt, Key::Escape);
                release(&mut rt, to);
            }
            _ => rt.cancel_pointer(),
        }
        settle(&mut rt);
        assert!(proposed(&rt).is_empty(), "{way}");
        assert_eq!(rt.state.kan.holding(), None, "{way}");
    }
}

/// `KAN-060`, `KAN-061`, J3.3: the dragged card floats at the point where it was taken, its old
/// place stays; it is said once. The cards below the target make room, which does not make the
/// target jump.
#[test]
fn kan060_the_dragged_card_floats_at_the_pointer() {
    let mut rt = open(host(board()), WIDE);
    let own = rect(&rt, &card_key("a"));
    let from = (own[0] + 30.0, own[1] + 12.0);
    let to = between(&rt);
    let lower = rect(&rt, &card_key("e"))[1];
    let said = |rt: &Window| {
        let all = seen(rt).into_iter();
        all.filter(|node| node.name.contains(&title("a")) && node.role.contains("Item"))
            .count()
    };
    let before = said(&rt);
    hold(&mut rt, from, to);
    settle(&mut rt);
    let held = rect(&rt, "kan/held");
    assert!((held[0] + 30.0 - to.0).abs() < 4.0, "{held:?} at {to:?}");
    assert!((held[1] + 12.0 - to.1).abs() < 4.0, "{held:?} at {to:?}");
    assert!(there(&rt, &card_key("a")), "the old place stays");
    assert_eq!(said(&rt), before, "it is said once");
    let room = rect(&rt, &card_key("e"))[1] - lower;
    assert!(room > own[3] / 2.0, "the card below makes room: {room}");
    let target = rt.state.kan.holding().unwrap().to;
    assert_eq!(target, place("doing", None, Some("e")));
    for _ in 0..30 {
        rt.pointer_move(to.0, to.1);
        rt.frame(1.0 / 60.0);
    }
    assert_eq!(rt.state.kan.holding().unwrap().to, target, "no jump");
    release(&mut rt, to);
    assert_eq!(the_move(&rt).to, target);
}

/// `KAN-060`, J3.3: a finger that rests on a card picks it up, too.
#[test]
fn kan060_a_resting_finger_picks_a_card_up() {
    let mut rt = open(host(board()), WIDE);
    rt.set_touch_controls(true);
    settle(&mut rt);
    let (from, to) = (middle_of(&rt, &card_key("a")), between(&rt));
    rest_finger(&mut rt, from, 1.0);
    for step in 1..=10_u8 {
        let part = f32::from(step) / 10.0;
        let x = from.0 + (to.0 - from.0) * part;
        let y = from.1 + (to.1 - from.1) * part;
        rt.touch(1, TouchPhase::Moved, x, y, 2.0 + f64::from(step) / 60.0);
        rt.frame(1.0 / 60.0);
    }
    settle(&mut rt);
    assert!(there(&rt, "kan/held"));
    rt.touch(1, TouchPhase::Ended, to.0, to.1, 4.0);
    settle(&mut rt);
    assert_eq!(the_move(&rt).to, place("doing", None, Some("e")));
}

/// `KAN-061`: the target column of a held card is drawn with another ground.
#[test]
fn kan061_the_target_column_looks_different() {
    let mut rt = at_board(host(board()), "a");
    rt.pointer_move(2.0, 2.0);
    press(&mut rt, Key::Enter);
    let column = rect(&rt, "kan/column/done");
    let ground = [
        column[0] + 4.0,
        column[1] + column[3] - 20.0,
        column[2] - 8.0,
        8.0,
    ];
    let calm = picture(&mut rt).part(ground);
    keys(&mut rt, &[Key::Right, Key::Right]);
    assert_eq!(rt.state.kan.holding().unwrap().to.column, id("done"));
    assert_ne!(picture(&mut rt).part(ground), calm);
}

/// `KAN-062`, J3.4: a closed column says so in its name; while a card is held on screen too. A drop
/// there reports nothing and says why; keys pass it by and say so at the end.
#[test]
fn kan062_a_closed_column_takes_no_cards() {
    let given = |closed: &[&str]| {
        let mut given = host(board());
        given.closed = ids(closed);
        given
    };
    let rt = open(given(&["doing"]), WIDE);
    assert!(column_words(&rt, "doing").contains("[[is_closed]]"));
    assert!(!column_words(&rt, "todo").contains("[[is_closed]]"));
    let mut rt = at_board(given(&["doing"]), "a");
    press(&mut rt, Key::Enter);
    let texts = column_texts(&rt, "doing");
    assert!(
        texts.contains("[[closed]]") || texts.contains("[[is_closed]]"),
        "on screen: {texts}"
    );
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.kan.holding().unwrap().to.column, id("done"));
    press(&mut rt, Key::Escape);
    let mut rt = open(given(&["doing"]), WIDE);
    let (from, to) = (middle_of(&rt, &card_key("a")), between(&rt));
    drag(&mut rt, from, to);
    assert!(proposed(&rt).is_empty());
    assert!(says(&mut rt, "[[closed]]"), "it says why");

    let mut rt = at_board(given(&["doing", "done"]), "a");
    press(&mut rt, Key::Enter);
    hush(&mut rt);
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.kan.holding().unwrap().to.column, id("todo"));
    assert!(says(&mut rt, "[[closed]]"), "no open column follows");
}

/// `KAN-062`, J3.4: cards leave a closed column and change their order in it.
#[test]
fn kan062_cards_leave_a_closed_column() {
    for (steps, want) in [
        (
            vec![Key::Left, Key::Home, Key::Enter],
            place("todo", None, Some("a")),
        ),
        (vec![Key::Down, Key::Enter], place("doing", None, None)),
    ] {
        let mut given = host(board());
        given.closed = ids(&["doing"]);
        let mut rt = at_board(given, "d");
        press(&mut rt, Key::Enter);
        keys(&mut rt, &steps);
        assert_eq!(the_move(&rt).to, want);
    }
}

/// `KAN-063`, `KAN-012`: three columns share 1,000 points, each between 216 and 360; three in 1,600
/// stop at 360; eight do not fit, are 272 wide and can be scrolled sideways.
#[test]
fn kan063_columns_share_the_width() {
    let wide = |rt: &Window, column: &str| rect(rt, &format!("kan/column/{column}"))[2];
    let rt = open(host(many(3, 3)), (1_000.0, 600.0));
    let all = ["0", "1", "2"].map(|name| wide(&rt, name));
    assert!((216.0..=360.0).contains(&all[0]), "{all:?}");
    assert!((all[0] - all[1]).abs() < 1.0 && (all[1] - all[2]).abs() < 1.0);
    let last = rect(&rt, "kan/column/2");
    assert!(last[0] + last[2] <= 1_000.5, "none is cut");
    assert!(all[0] > 280.0, "they share the width: {all:?}");
    let rt = open(host(many(3, 3)), (1_600.0, 600.0));
    assert!((wide(&rt, "0") - 360.0).abs() < 1.0);
    let mut rt = open(host(many(8, 3)), (1_000.0, 600.0));
    assert!((wide(&rt, "0") - 272.0).abs() < 1.0);
    let before = rect(&rt, "kan/column/1")[0];
    let (x, y) = middle(rect(&rt, "kan/column/1"));
    rt.pointer_move(x, y);
    rt.wheel_xy(x, y, 120.0, 0.0);
    settle(&mut rt);
    let mut after = rect(&rt, "kan/column/1")[0];
    if (after - before).abs() < 1.0 {
        rt.wheel_xy(x, y, -120.0, 0.0);
        settle(&mut rt);
        after = rect(&rt, "kan/column/1")[0];
    }
    assert!((after - before).abs() > 10.0, "it scrolls sideways");
}

/// Proposes to move `a` to the column of the limit.
fn with_open_proposal() -> (Window, u64) {
    let mut rt = at_board(host(board()), "a");
    keys(&mut rt, &[Key::Enter, Key::Right, Key::Enter]);
    let number = proposed(&rt)[0].number;
    (rt, number)
}

/// `KAN-030`, `KAN-031`, J2.3: the reason of a refusal stands until it is dismissed or the next
/// move starts; the card is where it was, and another answer is stale.
#[test]
fn kan031_a_refusal_shows_the_reason() {
    for end in ["dismiss", "escape", "next"] {
        let (mut rt, number) = with_open_proposal();
        assert_eq!(rt.state.kan.accept(number + 7), Applied::Stale);
        let answer = rt.state.kan.reject(number, "Tests are missing");
        assert_eq!(answer, Applied::Accepted);
        settle(&mut rt);
        assert!(there(&rt, "kan/notice"));
        assert!(says(&mut rt, "Tests are missing"));
        assert!(!words_of(&rt, &card_key("a")).contains("[[is_waiting]]"));
        assert_eq!(order(rt.state.kan.board(), "todo"), ["a", "b", "c"]);
        assert_eq!(rt.state.kan.reject(number, "Twice"), Applied::Stale);
        match end {
            "dismiss" => click(&mut rt, "kan/notice/dismiss"),
            "escape" => press(&mut rt, Key::Escape),
            _ => letter(&mut rt, "m"),
        }
        assert!(!says(&mut rt, "Tests are missing"), "{end}");
    }
}

/// `KAN-032`, J4.1: a new board in which the held card is gone or elsewhere, the target column is
/// gone or the neighbor left it ends the move with a message and without an event.
#[test]
fn kan032_late_updates_end_a_move() {
    let all = || board().cards().to_vec();
    let without = |name: &str| {
        let cards = all().into_iter().filter(|one| one.id != id(name));
        Board::new(columns(), cards.collect()).unwrap()
    };
    let moved = |name: &str, to: &str| {
        let cards = all().into_iter().map(|one| {
            if one.id == id(name) {
                card(name, to)
            } else {
                one
            }
        });
        Board::new(columns(), cards.collect()).unwrap()
    };
    let no_column = {
        let left = columns().into_iter().filter(|one| one.id != id("doing"));
        let cards = all().into_iter().filter(|one| one.column != id("doing"));
        Board::new(left.collect(), cards.collect()).unwrap()
    };
    let cases = [
        ("the card is gone", without("a")),
        ("the card is elsewhere", moved("a", "done")),
        ("the column is gone", no_column),
        ("the neighbor is gone", without("e")),
        ("the neighbor is elsewhere", moved("e", "done")),
    ];
    for by_pointer in [true, false] {
        for (what, next) in cases.clone() {
            let mut rt = at_board(host(board()), "a");
            let (from, to) = (middle_of(&rt, &card_key("a")), between(&rt));
            if by_pointer {
                hold(&mut rt, from, to);
            } else {
                keys(&mut rt, &[Key::Enter, Key::Right, Key::Home, Key::Down]);
            }
            assert_eq!(
                rt.state.kan.holding().unwrap().to,
                place("doing", None, Some("e"))
            );
            rt.state.events.clear();
            hush(&mut rt);
            rt.state.kan.set_board(next);
            settle(&mut rt);
            assert_eq!(rt.state.kan.holding(), None, "{what}");
            assert!(says(&mut rt, "[[changed]]"), "{what}");
            if by_pointer {
                release(&mut rt, to);
            }
            assert!(proposed(&rt).is_empty(), "{what}");
        }
    }
}

/// `KAN-032`, J4.1: a proposal goes with its card.
#[test]
fn kan032_a_proposal_of_a_deleted_card_is_gone() {
    let (mut rt, number) = with_open_proposal();
    let left = Board::new(columns(), vec![card("b", "todo")]).unwrap();
    rt.state.kan.set_board(left);
    settle(&mut rt);
    assert!(rt.state.kan.proposals().is_empty());
    assert_eq!(rt.state.kan.accept(number), Applied::Stale);
}

/// `KAN-030`, J2.3: a waiting card stays where the host has it and shows, in its name or on it, the
/// column it is proposed to go to. The texts are those of the library.
#[test]
fn kan030_a_waiting_card_shows_its_target_column() {
    let mut given = host(board());
    given.kit = given.kit.with_ext(Messages::default());
    let mut rt = at_board(given, "a");
    let words = |rt: &Window| {
        let texts = texts_in(rt, rect(rt, &card_key("a"))).into_iter();
        texts.fold(words_of(rt, &card_key("a")), |all, (text, _)| {
            all + " " + &text
        })
    };
    assert!(!words(&rt).contains("Doing"));
    let before = rect(&rt, &card_key("a"));
    keys(&mut rt, &[Key::Enter, Key::Right, Key::Enter]);
    assert_eq!(the_move(&rt).to.column, id("doing"));
    assert!((rect(&rt, &card_key("a"))[0] - before[0]).abs() < 1.0);
    assert!(words(&rt).contains("Doing"), "{}", words(&rt));
}

fn inner([x, y, width, height]: [f32; 4]) -> [f32; 4] {
    [x + 6.0, y + 6.0, width - 12.0, height - 12.0]
}

/// How much what stands on a card differs from its ground.
fn clear(rt: &mut Window, place: [f32; 4]) -> f64 {
    let pixels = picture(rt).part(inner(place));
    strength(&pixels, ground(&pixels))
}

/// `KAN-060`, J3.3: the floating card has a shadow, and the card at the old place is pale. The card
/// is held in the middle of the empty column, where the ground is even: right below it almost every
/// point is darker or lighter than 50 points further down.
#[test]
fn kan060_the_floating_card_has_a_shadow_and_its_place_is_pale() {
    let mut rt = open(host(board()), WIDE);
    rt.pointer_move(2.0, 2.0);
    settle(&mut rt);
    let own = rect(&rt, &card_key("a"));
    let strong = clear(&mut rt, own);
    let to = middle_of(&rt, "kan/column/done");
    hold(&mut rt, middle(own), to);
    let pale = clear(&mut rt, own);
    assert!(pale > 0.0 && pale < strong, "{pale} instead of {strong}");
    let held = rect(&rt, "kan/held");
    let image = picture(&mut rt);
    let (left, right) = (held[0] + 12.0, held[0] + held[2] - 12.0);
    let low = held[1] + held[3];
    let (near, far) = (
        image.across(low + 2.0, left, right),
        image.across(low + 50.0, left, right),
    );
    let other = near.iter().zip(&far).filter(|(a, b)| a != b).count();
    assert!(other * 10 > near.len() * 8, "{other} of {}", near.len());
}

/// `KAN-061`: the target column has an edge. Across one of its sides, from outside to inside, stands
/// a color that is no mixture of the two grounds.
#[test]
fn kan061_the_target_column_has_an_edge() {
    let mut rt = at_board(host(board()), "a");
    rt.pointer_move(2.0, 2.0);
    press(&mut rt, Key::Enter);
    keys(&mut rt, &[Key::Right, Key::Right]);
    assert_eq!(rt.state.kan.holding().unwrap().to.column, id("done"));
    let [x, y, width, height] = rect(&rt, "kan/column/done");
    let image = picture(&mut rt);
    let line = y + height - 24.0;
    let sides = [
        image.across(line, x - 4.0, x + 10.0),
        image.across(line, x + width - 10.0, x + width + 4.0),
    ];
    let edged = sides.iter().any(|side| {
        let (first, last) = (side[0], side[side.len() - 1]);
        let between = apart(first, last);
        // A mixture of two colors is as far from both together as they are from each other.
        let more = side
            .iter()
            .map(|one| apart(*one, first) + apart(*one, last));
        more.max().unwrap() > between + 12
    });
    assert!(edged, "{sides:?}");
}

/// `KAN-062`, J3.4: a closed column has a lock in its heading, and while a card of another column is
/// held its cards step back.
#[test]
fn kan062_a_closed_column_has_a_lock_and_steps_back() {
    let [open_one, closed] = [&[][..], &["doing"][..]].map(|closed| {
        let mut given = host(board());
        given.closed = ids(closed);
        let mut rt = at_board(given, "a");
        rt.pointer_move(2.0, 2.0);
        settle(&mut rt);
        let (column, card) = (rect(&rt, "kan/column/doing"), rect(&rt, &card_key("d")));
        let heading = [column[0], column[1], column[2], card[1] - column[1] - 2.0];
        let heading = picture(&mut rt).part(heading);
        let calm = clear(&mut rt, card);
        press(&mut rt, Key::Enter);
        assert!(rt.state.kan.holding().is_some());
        let place = rect(&rt, &card_key("d"));
        (heading, calm, clear(&mut rt, place))
    });
    assert!(redrawn(&open_one.0, &closed.0) >= 8, "a lock");
    assert!(closed.2 < closed.1, "{} and {}", closed.2, closed.1);
}
