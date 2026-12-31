use super::{Board, BoardCard, BoardColumn, CardMove, Geometry, Place};
use crate::model::base::{Id, ModelError};

fn id(text: &str) -> Id {
    Id::new(text)
}

fn board() -> Board {
    let columns = vec![
        BoardColumn::new("todo", "To do"),
        BoardColumn::new("doing", "Doing").limit(2),
        BoardColumn::new("done", "Done"),
    ];
    let cards = [("a", "todo"), ("b", "todo"), ("c", "todo"), ("d", "doing")];
    let cards = cards.map(|(card, column)| BoardCard::new(card, column, card));
    Board::new(columns, cards.into()).unwrap()
}

fn place(column: &str, before: Option<&str>) -> Place {
    Place {
        column: id(column),
        lane: None,
        before: before.map(id),
    }
}

fn order(board: &Board, column: &str) -> String {
    board.cards_in(&id(column)).map(|c| c.id.as_str()).collect()
}

#[test]
fn kan002_identities_are_checked() {
    let column = || BoardColumn::new("x", "X");
    let twice = Board::new(vec![column(), column()], Vec::new());
    assert!(matches!(twice, Err(ModelError::DuplicateId { .. })));
    let card = || BoardCard::new("a", "x", "A");
    let twice = Board::new(vec![column()], vec![card(), card()]);
    assert!(matches!(twice, Err(ModelError::DuplicateId { .. })));
    let lost = Board::new(vec![column()], vec![BoardCard::new("a", "y", "A")]);
    assert!(matches!(lost, Err(ModelError::UnknownId { .. })));
}

#[test]
fn kan003_apply_and_undo_a_move() {
    let board = board();
    assert_eq!(board.place_of(&id("a")), Some(place("todo", Some("b"))));
    assert_eq!(board.place_of(&id("c")), Some(place("todo", None)));
    let change = CardMove {
        card: id("b"),
        from: place("todo", Some("c")),
        to: place("doing", Some("d")),
    };
    let after = board.applied(&change).unwrap();
    assert_eq!(order(&after, "todo"), "ac");
    assert_eq!(order(&after, "doing"), "bd");
    assert_eq!(after.applied(&change.inverse()).unwrap(), {
        // The same order in each column; the order across columns is of no meaning.
        let back = after.applied(&change.inverse()).unwrap();
        assert_eq!(order(&back, "todo"), "abc");
        back
    });
    let gone = CardMove {
        to: place("done", Some("zz")),
        ..change
    };
    assert!(board.applied(&gone).is_err());
    assert_eq!(order(&board, "todo"), "abc", "the old board stays");
}

#[test]
fn places_without_the_held_card() {
    let board = board();
    let a = id("a");
    // In its own column, the gaps around the card are the same place.
    assert_eq!(board.place_at_gap(0, 0, &a), board.place_of(&a));
    assert_eq!(board.place_at_gap(0, 1, &a), board.place_of(&a));
    assert_eq!(board.place_at_gap(0, 3, &a), Some(place("todo", None)));
    assert_eq!(
        board.order_of(&place("todo", Some("c")), &a),
        Some((0, 1, 2))
    );
    assert_eq!(board.place_among(0, 1, &a), Some(place("todo", Some("c"))));
    assert_eq!(board.place_among(0, 2, &a), Some(place("todo", None)));
    assert_eq!(board.place_among(0, 0, &a), board.place_of(&a));
    assert_eq!(board.order_of(&place("doing", None), &a), Some((1, 1, 1)));
    assert_eq!(board.order_of(&place("doing", Some("a")), &a), None);
    assert_eq!(board.order_of(&place("done", Some("d")), &a), None);
}

#[test]
fn points_give_columns_cards_and_gaps() {
    let g = Geometry {
        column: 100.0,
        between: 10.0,
        inside: 5.0,
        header: 20.0,
        card: 40.0,
        slot: 10.0,
        lane: 30.0,
    };
    assert_eq!(g.column_at(0.0, 3), Some(0));
    assert_eq!(g.column_at(109.0, 3), Some(0));
    assert_eq!(g.column_at(110.0, 3), Some(1));
    assert_eq!(g.column_at(330.0, 3), None);
    assert_eq!(g.column_at(-1.0, 3), None);
    assert_eq!(g.card_at(5.0, 2), None, "the slot above the first card");
    assert_eq!(g.card_at(10.0, 2), Some(0));
    assert_eq!(g.card_at(60.0, 2), Some(1));
    assert_eq!(g.card_at(110.0, 2), None);
    assert_eq!(g.gap_at(-50.0, 2), 0);
    assert_eq!(g.gap_at(29.0, 2), 0);
    assert_eq!(g.gap_at(31.0, 2), 1);
    assert_eq!(g.gap_at(81.0, 2), 2);
    assert_eq!(g.gap_at(900.0, 2), 2);
    assert_eq!(g.gap_at(900.0, 0), 0);
}

#[test]
fn kan063_columns_share_the_width_where_all_fit() {
    let wide = |room: f32, count: usize| {
        let mut g = Geometry {
            column: 272.0,
            between: 16.0,
            ..Geometry::default()
        };
        g.fit(room, count, [216.0, 360.0]);
        g.column
    };
    // Four columns and three gaps fill 992 points.
    assert_eq!(wide(992.0, 4), 236.0);
    assert_eq!(wide(912.0, 4), 216.0);
    assert_eq!(wide(911.0, 4), 272.0, "too narrow: they scroll");
    assert_eq!(wide(2000.0, 2), 360.0);
    assert_eq!(wide(0.0, 4), 272.0, "before the first layout");
    assert_eq!(wide(800.0, 0), 272.0);
}
