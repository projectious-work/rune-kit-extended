//! `kanban-board@v2`: a board with lanes.

use rune_kit_extended::rune::Key;
use rune_kit_extended::view::patterns::{Board, BoardEvent, BoardLane, CardMove};

use crate::common::{
    announced, built, drag, focus, ground, hush, id, keys, middle, numbers, picture, says, seen,
    there, title, words_of,
};
use crate::kanban_host::{
    FOCUS, WIDE, Window, at_board, board, card, card_key, choose, columns, host, laned, open,
    order, place, proposed, the_move,
};
use crate::support::{click, press, rect, settle};

/// All words that belong to the heading of a lane.
fn heading(rt: &Window, lane: &str) -> String {
    let area = rect(rt, &format!("kan/lane/{lane}"));
    let texts = crate::common::texts_in(rt, area).into_iter();
    let all = seen(rt).into_iter().filter(|node| {
        node.key == format!("kan/lane/{lane}") || node.key == format!("kan/fold/{lane}")
    });
    let names = all.map(|node| node.name);
    texts
        .map(|(text, _)| text)
        .chain(names)
        .collect::<Vec<String>>()
        .join(" ")
}

/// `KAN-050`, `KAN-003`, J5.1: each card names a lane that there is, no lane comes twice; a place
/// names the lane, and a board without lanes ignores those of the cards.
#[test]
fn kan050_cards_of_a_board_with_lanes_name_one() {
    let all = laned();
    assert_eq!(all.lanes().len(), 3);
    assert_eq!(all.lane_of(&id("c")).unwrap().title, "Blue team");
    let lanes = || vec![BoardLane::new("red", "Red team")];
    let code = |lanes, one| {
        Board::with_lanes(columns(), lanes, vec![one])
            .unwrap_err()
            .code()
    };
    assert_eq!(code(lanes(), card("a", "todo")), "unknown_id");
    assert_eq!(code(lanes(), card("a", "todo").lane("no")), "unknown_id");
    let mut twice = lanes();
    twice.extend(lanes());
    assert_eq!(code(twice, card("a", "todo").lane("red")), "duplicate_id");
    let plain = Board::new(columns(), vec![card("a", "todo").lane("no")]).unwrap();
    assert!(plain.lanes().is_empty());
    assert!(plain.lane_of(&id("a")).is_none());

    let change = CardMove {
        card: id("a"),
        from: place("todo", Some("red"), Some("b")),
        to: place("todo", Some("blue"), Some("c")),
    };
    let next = all.applied(&change).unwrap();
    assert_eq!(next.lane_of(&id("a")).unwrap().id, id("blue"));
    assert_eq!(order(&next, "todo"), ["b", "a", "c"]);
    let back = next.applied(&change.inverse()).unwrap();
    assert_eq!(back.lane_of(&id("a")).unwrap().id, id("red"));
    assert_eq!(order(&back, "todo"), ["a", "b", "c"]);
    let wrong = CardMove {
        to: place("todo", Some("no"), None),
        ..change
    };
    assert_eq!(all.applied(&wrong).unwrap_err().code(), "unknown_id");
}

/// `KAN-051`, J5.1: each heading says title and count; the columns count the cards of all lanes,
/// also of folded ones; an empty lane stays as high as one card. Another lane follows the empty one.
#[test]
fn kan051_headings_and_columns_count() {
    let mut lanes = laned().lanes().to_vec();
    lanes.push(BoardLane::new("green", "Green team"));
    let all = Board::with_lanes(columns(), lanes, laned().cards().to_vec()).unwrap();
    let mut rt = open(host(all), WIDE);
    for (lane, name, count) in [
        ("red", "Red team", 3),
        ("blue", "Blue team", 2),
        ("gray", "Gray team", 0),
    ] {
        let words = heading(&rt, lane);
        assert!(words.contains(name), "{words}");
        assert!(numbers(&words).contains(&count), "{count} in {words}");
    }
    let counts = |rt: &Window| {
        ["todo", "doing"].map(|column| {
            let area = rect(rt, &format!("kan/column/{column}"));
            let texts = crate::common::texts_in(rt, [area[0], area[1], area[2], 60.0]);
            let own = words_of(rt, &format!("kan/column/{column}"));
            texts
                .into_iter()
                .fold(own, |all, (text, _)| all + " " + &text)
        })
    };
    let all = counts(&rt);
    assert!(numbers(&all[0]).contains(&3), "{all:?}");
    assert!(numbers(&all[1]).contains(&2), "{all:?}");
    let (gray, green) = (rect(&rt, "kan/lane/gray"), rect(&rt, "kan/lane/green"));
    let high = rect(&rt, &card_key("c"))[3];
    assert!(green[1] - gray[1] >= high, "{gray:?} {green:?}");
    assert!(rt.state.kan.set_lane_folded(&id("red"), true));
    settle(&mut rt);
    settle(&mut rt);
    let all = counts(&rt);
    assert!(numbers(&all[0]).contains(&3), "folded ones count: {all:?}");
}

/// `KAN-052`, J5.2: Down goes on from the end of a cell to the next lane with cards in the column,
/// Up comes back; the page keys go to it directly. Left and Right stay in the lane.
#[test]
fn kan052_the_keys_go_from_lane_to_lane() {
    let mut rt = at_board(host(laned()), "b");
    for (key, want) in [
        (Key::Down, "c"),
        (Key::Up, "b"),
        (Key::Home, "a"),
        (Key::PageDown, "c"),
        (Key::Right, "e"),
        (Key::Left, "c"),
    ] {
        rt.state.events.clear();
        press(&mut rt, key.clone());
        assert_eq!(rt.state.kan.selected(), Some(&id(want)), "{key:?}");
        assert_eq!(rt.state.events, [BoardEvent::CurrentChanged(id(want))]);
    }
    press(&mut rt, Key::PageUp);
    let now = rt.state.kan.selected().unwrap().to_string();
    assert!(now == "a" || now == "b", "a card of the red lane: {now}");
    choose(&mut rt, "e");
    rt.state.events.clear();
    keys(&mut rt, &[Key::PageDown, Key::Down]);
    assert_eq!(rt.state.kan.selected(), Some(&id("e")), "no cards follow");
}

/// `KAN-053`, `KAN-024`, J5.3: a held card goes to another lane by the page keys and by two
/// buttons, also into an empty cell; the lane is said, and the change of the lane alone is a move.
#[test]
fn kan053_a_card_moves_to_another_lane() {
    let mut rt = at_board(host(laned()), "c");
    press(&mut rt, Key::Enter);
    hush(&mut rt);
    press(&mut rt, Key::PageUp);
    let heard = announced(&mut rt);
    assert!(heard.contains("Red team"), "{heard}");
    press(&mut rt, Key::Enter);
    let change = the_move(&rt);
    assert_eq!(change.from, place("todo", Some("blue"), None));
    assert_eq!(change.to.lane, Some(id("red")));
    assert_eq!(change.to.column, id("todo"));

    let mut rt = at_board(host(laned()), "c");
    press(&mut rt, Key::Enter);
    keys(&mut rt, &[Key::PageDown, Key::Enter]);
    assert_eq!(the_move(&rt).to, place("todo", Some("gray"), None));

    for (button, lane) in [("lane-up", "red"), ("lane-down", "gray")] {
        let mut rt = at_board(host(laned()), "c");
        for button in ["move", button, "drop"] {
            click(&mut rt, &format!("kan/toolbar/{button}"));
        }
        assert_eq!(the_move(&rt).to.lane, Some(id(lane)), "{button}");
    }
}

/// `KAN-052`, `KAN-053`: a held card goes on with Down from the end of a cell into the next lane,
/// also an empty one.
#[test]
fn kan053_down_goes_on_into_the_next_lane() {
    let mut rt = at_board(host(laned()), "c");
    press(&mut rt, Key::Enter);
    keys(&mut rt, &[Key::Down, Key::Enter]);
    assert_eq!(the_move(&rt).to, place("todo", Some("gray"), None));
}

/// `KAN-053`, J5.3: a drag into an empty cell. The cell lies below the heading of its lane, in the
/// column of `d`.
#[test]
fn kan053_a_drag_into_an_empty_cell() {
    let mut rt = open(host(laned()), WIDE);
    let card = rect(&rt, &card_key("a"));
    let target = rect(&rt, &card_key("d"));
    let lane = rect(&rt, "kan/lane/gray");
    let to = (
        target[0] + target[2] / 2.0,
        lane[1] + lane[3].min(40.0) + card[3] / 2.0,
    );
    drag(&mut rt, middle(card), to);
    assert_eq!(the_move(&rt).to, place("doing", Some("gray"), None));
}

/// `KAN-055`, J5.4: the heading folds and opens its lane, each time reported; the cards go, the
/// count stays, the keys pass the lane by, and a new board keeps the choice. The host can do the
/// same without an event.
#[test]
fn kan055_a_heading_folds_its_lane() {
    let mut rt = open(host(laned()), WIDE);
    let folded = |folded| BoardEvent::LaneFolded {
        lane: id("blue"),
        folded,
    };
    click(&mut rt, "kan/fold/blue");
    settle(&mut rt);
    assert_eq!(rt.state.events, [folded(true)]);
    assert!(rt.state.kan.is_lane_folded(&id("blue")));
    assert!(!there(&rt, &card_key("c")) && there(&rt, &card_key("a")));
    let words = heading(&rt, "blue");
    assert!(words.contains("Blue team") && numbers(&words).contains(&2));
    choose(&mut rt, "b");
    focus(&mut rt, FOCUS);
    press(&mut rt, Key::Down);
    assert_eq!(rt.state.kan.selected(), Some(&id("b")), "passed by");
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::PageDown);
    let target = rt.state.kan.holding().unwrap().to;
    assert_eq!(target.lane, Some(id("gray")), "only open lanes take it");
    press(&mut rt, Key::Escape);
    rt.state.kan.set_board(laned());
    settle(&mut rt);
    assert!(rt.state.kan.is_lane_folded(&id("blue")), "it stays");
    rt.state.events.clear();
    click(&mut rt, "kan/fold/blue");
    assert_eq!(rt.state.events, [folded(false)]);
    rt.state.events.clear();
    assert!(rt.state.kan.set_lane_folded(&id("red"), true));
    assert!(!rt.state.kan.set_lane_folded(&id("nobody"), true));
    settle(&mut rt);
    settle(&mut rt);
    assert!(!there(&rt, &card_key("a")));
    assert!(rt.state.events.is_empty());
}

/// `KAN-055`: a card in a folded lane is not picked up.
#[test]
fn kan055_a_card_in_a_folded_lane_is_not_picked_up() {
    let mut rt = at_board(host(laned()), "c");
    assert!(rt.state.kan.set_lane_folded(&id("blue"), true));
    settle(&mut rt);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.kan.holding(), None);
    assert!(proposed(&rt).is_empty());
}

/// Twenty lanes with the same number of cards each, spread over the columns.
fn many(each: usize) -> Board {
    let lanes = (0..20).map(|n| BoardLane::new(format!("l{n}"), format!("Lane {n}")));
    let cards = (0..20).flat_map(|lane| {
        (0..each).map(move |n| {
            let column = ["todo", "doing", "done"][n % 3];
            card(&format!("{lane}-{n}"), column).lane(format!("l{lane}"))
        })
    });
    Board::with_lanes(columns(), lanes.collect(), cards.collect()).unwrap()
}

/// `KAN-054`, J5.5: of 5,000 cards in 20 lanes only the lines in view are built, as many as of 600;
/// the board scrolls up and down as one.
#[test]
fn kan054_only_the_lines_in_view_are_built() {
    let small = open(host(many(30)), WIDE);
    let mut large = open(host(many(250)), WIDE);
    let count = built(&large, "kan/card/");
    assert!(count > 0 && count <= built(&small, "kan/card/"), "{count}");
    let places = ["0-0", "0-1", "0-2"].map(card_key);
    let before = places.clone().map(|key| rect(&large, &key)[1]);
    let (x, y) = middle(rect(&large, &places[1]));
    large.pointer_move(x, y);
    for way in [-30.0, 60.0] {
        large.wheel(x, y, way);
        settle(&mut large);
    }
    let after = places.map(|key| rect(&large, &key)[1]);
    let moved: Vec<f32> = (0..3).map(|n| after[n] - before[n]).collect();
    assert!(moved[0].abs() > 5.0, "it scrolls: {moved:?}");
    assert!(moved.iter().all(|by| (by - moved[0]).abs() < 1.0));
}

/// `KAN-056`, J5.5: at 390 points the columns scroll sideways and the titles of the lanes stay at
/// the left.
#[test]
fn kan056_headings_stay_while_the_board_scrolls_sideways() {
    let mut rt = open(host(laned()), (390.0, 700.0));
    let title_at = |rt: &Window| {
        let all = rt.elements();
        let found = all.iter().find(|one| {
            !one.exiting
                && one
                    .text
                    .as_deref()
                    .is_some_and(|text| text.contains("Red team"))
        });
        found.unwrap().rect[0]
    };
    let (before, card) = (title_at(&rt), rect(&rt, &card_key("a"))[0]);
    choose(&mut rt, "a");
    focus(&mut rt, FOCUS);
    press(&mut rt, Key::Right);
    settle(&mut rt);
    assert_eq!(rt.state.kan.selected(), Some(&id("d")));
    let moved = !there(&rt, &card_key("a")) || rect(&rt, &card_key("a"))[0] < card - 20.0;
    assert!(moved, "the columns moved");
    let after = title_at(&rt);
    assert!((after - before).abs() < 2.0, "{before} and {after}");
    assert!(after >= 0.0);
}

/// `KAN-032`: on a board with lanes a move ends, too, when its card is in another lane or the
/// target lane is gone.
#[test]
fn kan032_lanes_that_change_end_a_move() {
    let all = laned().cards().to_vec();
    let other_lane = all.iter().map(|one| {
        if one.id == id("a") {
            card("a", "todo").lane("gray")
        } else {
            one.clone()
        }
    });
    let elsewhere =
        Board::with_lanes(columns(), laned().lanes().to_vec(), other_lane.collect()).unwrap();
    let left = laned().lanes()[..1].to_vec();
    let cards = all
        .iter()
        .filter(|one| one.lane == Some(id("red")))
        .cloned();
    let no_lane = Board::with_lanes(columns(), left, cards.collect()).unwrap();
    for next in [elsewhere, no_lane] {
        let mut rt = at_board(host(laned()), "a");
        keys(&mut rt, &[Key::Enter, Key::PageDown]);
        assert_eq!(rt.state.kan.holding().unwrap().to.lane, Some(id("blue")));
        rt.state.kan.set_board(next);
        settle(&mut rt);
        assert_eq!(rt.state.kan.holding(), None);
        assert!(says(&mut rt, "[[changed]]"));
        press(&mut rt, Key::Enter);
        assert!(proposed(&rt).is_empty());
    }
}

/// `KAN-040`, `KAN-050`: on a board with lanes the names of the lists say the lane; a board without
/// lanes names none in its places.
#[test]
fn kan040_lists_of_a_board_with_lanes_say_the_lane() {
    let rt = open(host(laned()), WIDE);
    let all = seen(&rt);
    let lists = all.iter().filter(|node| node.role.contains("List"));
    let named = lists.filter(|node| node.name.contains("Red team"));
    assert!(named.count() >= 1);
    assert!(words_of(&rt, &card_key("a")).contains(&title("a")));
    let mut rt = at_board(host(board()), "a");
    keys(&mut rt, &[Key::Enter, Key::Right, Key::Enter]);
    let change = the_move(&rt);
    assert_eq!((change.from.lane, change.to.lane), (None, None));
}

/// `KAN-061`: on a board with lanes the target cell and the heading of its column get another
/// ground. The cell of `d` is as high as the two cards `a` and `b` beside it, so below `d` its
/// ground is seen.
#[test]
fn kan061_the_target_cell_and_the_heading_look_different() {
    let mut rt = at_board(host(laned()), "a");
    rt.pointer_move(2.0, 2.0);
    press(&mut rt, Key::Enter);
    let (beside, below) = (rect(&rt, &card_key("d")), rect(&rt, &card_key("b")));
    let cell = [
        beside[0],
        below[1] + below[3] / 2.0,
        beside[2],
        below[3] / 2.0,
    ];
    let column = rect(&rt, "kan/column/doing");
    let heading = [column[0] + 6.0, column[1] + 2.0, column[2] - 12.0, 28.0];
    let grounds = |rt: &mut Window| {
        let image = picture(rt);
        [cell, heading].map(|area| ground(&image.part(area)))
    };
    let calm = grounds(&mut rt);
    press(&mut rt, Key::Right);
    let target = rt.state.kan.holding().unwrap().to;
    assert_eq!((target.column, target.lane), (id("doing"), Some(id("red"))));
    let now = grounds(&mut rt);
    assert_ne!(now[0], calm[0], "the cell");
    assert_ne!(now[1], calm[1], "the heading of the column");
}
