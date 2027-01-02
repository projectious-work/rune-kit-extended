//! An application with one board. It keeps each event.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{Cx, El, Env, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::messages::{Messages, SwimlaneMessages};
use rune_kit_extended::view::patterns::{
    Board, BoardCard, BoardColumn, BoardEvent, BoardLane, BoardProposal, BoardState, CardMove,
    KanbanBoard, Place,
};

use crate::common::{focus, hush, id, title};
use crate::support::settle;

pub struct Host {
    pub kan: BoardState,
    pub events: Vec<BoardEvent>,
    pub kit: Kit,
    pub editable: bool,
    pub locked: Vec<Id>,
    pub closed: Vec<Id>,
}

pub type Window = Runtime<Host>;

pub const WIDE: (f32, f32) = (1200.0, 700.0);
pub const FOCUS: &str = "kan/board";

fn view(host: &Host, cx: &mut Cx<Host>) -> El {
    let [_, _, width, height] = cx.visible_viewport();
    let view = KanbanBoard::new(|s: &Host| &s.kan, |s: &mut Host| &mut s.kan)
        .editable(host.editable)
        .locked(host.locked.iter().cloned())
        .closed(host.closed.iter().cloned())
        .on_event(|s: &mut Host, event, _| s.events.push(event));
    col().size(width, height).child(view.build(host, &host.kit))
}

/// An application whose users may move cards. What only the presence of is asked for is a mark
/// with the name of its field, so no test has to guess the wording.
pub fn host(board: Board) -> Host {
    let why = |name: &str| format!("[[{name}]]");
    let words = Messages {
        kanban_changed: why("changed"),
        kanban_full: why("full"),
        kanban_is_locked: why("is_locked"),
        kanban_is_waiting: why("is_waiting"),
        kanban_locked: why("locked"),
        kanban_no_cards: why("no_cards"),
        kanban_no_columns: why("no_columns"),
        kanban_over: why("over"),
        kanban_waiting: why("waiting"),
        ..Messages::default()
    };
    let lanes = SwimlaneMessages {
        closed: why("closed"),
        is_closed: why("is_closed"),
        ..SwimlaneMessages::default()
    };
    let mut kan = BoardState::new("kan");
    kan.set_board(board);
    Host {
        kan,
        events: Vec::new(),
        kit: Kit::neutral(false).with_ext(words).with_ext(lanes),
        editable: true,
        locked: Vec::new(),
        closed: Vec::new(),
    }
}

pub fn open(host: Host, size: (f32, f32)) -> Window {
    let mut rt = Runtime::new(host, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    settle(&mut rt);
    rt.state.events.clear();
    rt
}

/// Opens an application with one card selected and the focus on the board.
pub fn at_board(host: Host, card: &str) -> Window {
    let mut rt = open(host, WIDE);
    choose(&mut rt, card);
    focus(&mut rt, FOCUS);
    rt.state.events.clear();
    hush(&mut rt);
    rt
}

pub fn choose(rt: &mut Window, card: &str) {
    assert!(rt.state.kan.select(&id(card)), "{card} is not there");
    settle(rt);
}

pub fn card(name: &str, column: &str) -> BoardCard {
    BoardCard::new(name, column, title(name))
}

pub fn columns() -> Vec<BoardColumn> {
    vec![
        BoardColumn::new("todo", "To do"),
        BoardColumn::new("doing", "Doing").limit(2),
        BoardColumn::new("done", "Done"),
    ]
}

/// Three cards to do, two in the column with the limit of two, none done.
pub fn board() -> Board {
    let cards = vec![
        card("a", "todo"),
        card("d", "doing"),
        card("b", "todo"),
        card("e", "doing"),
        card("c", "todo"),
    ];
    Board::new(columns(), cards).unwrap()
}

/// Three lanes, the last one without cards.
pub fn laned() -> Board {
    let lanes = vec![
        BoardLane::new("red", "Red team"),
        BoardLane::new("blue", "Blue team"),
        BoardLane::new("gray", "Gray team"),
    ];
    let cards = vec![
        card("a", "todo").lane("red"),
        card("b", "todo").lane("red"),
        card("d", "doing").lane("red"),
        card("c", "todo").lane("blue"),
        card("e", "doing").lane("blue"),
    ];
    Board::with_lanes(columns(), lanes, cards).unwrap()
}

pub fn place(column: &str, lane: Option<&str>, before: Option<&str>) -> Place {
    let mut place = Place::new(id(column));
    place.lane = lane.map(id);
    place.before = before.map(id);
    place
}

pub fn card_key(card: &str) -> String {
    format!("kan/card/{card}")
}

pub fn proposed(rt: &Window) -> Vec<BoardProposal> {
    let all = rt.state.events.iter();
    all.filter_map(|event| match event {
        BoardEvent::Proposed(proposal) => Some(proposal.clone()),
        _ => None,
    })
    .collect()
}

pub fn the_move(rt: &Window) -> CardMove {
    let mut all = proposed(rt);
    assert_eq!(all.len(), 1, "exactly one proposal: {all:?}");
    all.remove(0).change
}

pub fn order(board: &Board, column: &str) -> Vec<String> {
    let all = board.cards_in(&id(column));
    all.into_iter().map(|one| one.id.to_string()).collect()
}
