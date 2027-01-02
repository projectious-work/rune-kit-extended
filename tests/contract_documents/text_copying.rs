//! `text-copying@v3`, words of the application and of other people: `TXC-004`, `TXC-005`, `TXC-008`, `TXC-009`, `TXC-011`,
//! `TXC-013`, RJ3, RJ5.

use rune_kit_extended::model::base::{Applied, Id, Loadable};
use rune_kit_extended::model::form::{
    ActionCatalog, ActionField, ActionFieldKind, ActionSpec, ProposedAction, ProposedValue,
    RecordField, Version,
};
use rune_kit_extended::rune::{Cx, El, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::comments::{Comment, CommentThread, Comments, CommentsState};
use rune_kit_extended::view::patterns::{
    Access, AccessList, AccessState, ActionApproval, ApprovalState, Board, BoardCard, BoardColumn,
    BoardEvent, BoardState, KanbanBoard, VersionComparison, VersionHistory, VersionHistoryState,
};

use crate::common::{
    copied, copy_across, copy_all, copy_text, drag, drawing, light, page, press_at, rest, root,
    window, window_of,
};
use crate::support;

struct Host<T> {
    state: T,
    kit: Kit,
}

fn host<T>(state: T) -> Host<T> {
    Host {
        state,
        kit: light(),
    }
}

/// `TXC-004`, RJ3.1: the words of a comment, and only those of this one.
#[test]
fn txc004_the_words_of_a_comment_are_copied() {
    fn view(s: &Host<CommentsState>, _: &mut Cx<Host<CommentsState>>) -> El {
        let column = Comments::new(
            |s: &Host<CommentsState>| &s.state,
            |s: &mut Host<CommentsState>| &mut s.state,
        );
        let column = column.on_event(|_, _, _| ()).build(s, &s.kit);
        root(page(vec![rest(column)]), Vec::new())
    }
    let comment = |id: &str, text: &str| Comment::new(Id::new(id), "Ada", "Today", text);
    let comments = vec![
        comment("a", "The first words."),
        comment("b", "The second words."),
    ];
    let mut state = CommentsState::new("com");
    let thread = CommentThread::new(Id::new("one"), "About it", comments);
    state.set_threads(vec![thread]).unwrap();
    let mut rt = window(host(state), view);
    assert_eq!(copy_text(&mut rt, "first words"), "The first words.");
    assert_eq!(copy_all(&mut rt, "second words"), "The second words.");
}

fn approval(value: &str) -> Runtime<Host<ApprovalState>> {
    fn view(s: &Host<ApprovalState>, _: &mut Cx<Host<ApprovalState>>) -> El {
        let approval = ActionApproval::new(&s.state)
            .on_decide(|s: &mut Host<ApprovalState>| &mut s.state, |_, _, _| ())
            .build(&s.kit);
        page(vec![rest(approval)])
    }
    let text =
        |id: &str, label: &str| ActionField::new(id, label, ActionFieldKind::Text { max: 20_000 });
    let spec = ActionSpec::new("mail", "Send a mail")
        .field(text("to", "Recipient"))
        .field(text("about", "Subject"));
    let action = ProposedAction::new("one", "mail")
        .argument("to", ProposedValue::Text(value.into()))
        .argument("about", ProposedValue::Text("Lunch at noon".into()));
    let catalog = ActionCatalog::new(vec![spec]).unwrap();
    let list = catalog.check(&[action]);
    let mut state = ApprovalState::new("ask");
    let asked = state.open(list.unwrap_or_else(|_| panic!("the action is allowed")));
    assert!(asked.is_none(), "nothing waited before");
    window(host(state), view)
}

/// `TXC-008`, `TXC-011`, RJ5.1: the address in an approval.
#[test]
fn txc011_the_address_is_copied_as_it_is_read() {
    let mut rt = approval("ada@example.org");
    let copy = copy_text(&mut rt, "ada@example.org");
    // A label on the same line of text may come along; the address is a word of its own in any case.
    let words: Vec<&str> = copy.split_whitespace().collect();
    assert_eq!(words.last(), Some(&"ada@example.org"), "{copy}");
}

/// `TXC-011`: a sign that cannot be seen has its code in the copy, and never comes itself.
#[test]
fn txc011_a_hidden_sign_is_copied_as_its_code() {
    let mut rt = approval("ada\u{202E}gro.elpmaxe");
    let copy = copy_text(&mut rt, "ada");
    assert!(copy.contains("ada‹U+202E›gro.elpmaxe"), "{copy}");
    assert!(!copy.contains('\u{202E}'));
}

/// `TXC-011`: of a long value all comes; only a line break between two pieces may be added.
#[test]
fn txc011_a_long_value_is_copied_whole() {
    use std::fmt::Write as _;
    // 2,000 numbers of five signs are 10,000 bytes, so a piece that is missing or stands at another place shows.
    let mut value = String::new();
    for number in 10_000..12_000 {
        write!(value, "{number}").unwrap();
    }
    let mut rt = approval(&value);
    let copy = copy_all(&mut rt, "1000010001");
    let joined: String = copy.split(['\n', '\r']).collect();
    assert!(joined.contains(&value), "{} of 10,000 came", joined.len());
}

/// `TXC-009`, RJ5.2: a label of an approval with its value.
#[test]
fn txc009_a_label_goes_with_its_value() {
    let mut rt = approval("ada@example.org");
    let copy = copy_across(&mut rt, "Recipient", "ada@example.org");
    assert!(copy.contains("Recipient") && copy.contains("ada@example.org"));
    assert!(
        !copy.contains("Lunch at noon"),
        "only what was dragged over"
    );
}

struct Versions {
    history: VersionHistoryState,
    versions: Loadable<Vec<Version>>,
    kit: Kit,
}

/// `TXC-009`: the name of a field in the version history with its two values.
#[test]
fn txc009_a_field_goes_with_its_values() {
    fn view(s: &Versions, _: &mut Cx<Versions>) -> El {
        let mut layer = Vec::new();
        let history = VersionHistory::new(
            |s: &Versions| &s.history,
            |s: &mut Versions| &mut s.history,
            |s| &s.versions,
        );
        let history = history.on_event(|_, _, _| ()).build(s, &s.kit, &mut layer);
        root(page(vec![rest(history)]), layer)
    }
    let mut state = VersionHistoryState::new("ver");
    let versions = vec![
        Version::new("v2", "Today").present(),
        Version::new("v1", "Last week"),
    ];
    let request = state.choose(Id::new("v1"));
    let earlier = [RecordField::new("city", "Residence", "Rome")];
    let present = [RecordField::new("city", "Residence", "Oslo")];
    let comparison = VersionComparison::of_record(&earlier, &present).unwrap();
    assert_eq!(
        state.show(request, Loadable::Ready(comparison)),
        Applied::Accepted
    );
    let host = Versions {
        history: state,
        versions: Loadable::Ready(versions),
        kit: light(),
    };
    let mut rt = window(host, view);
    let copy = copy_across(&mut rt, "Residence", "Oslo");
    for part in ["Residence", "Rome", "Oslo"] {
        assert!(copy.contains(part), "{part} in {copy}");
    }
}

fn accesses(name: &str, width: f32) -> Runtime<Host<Vec<Access>>> {
    fn view(s: &Host<Vec<Access>>, _: &mut Cx<Host<Vec<Access>>>) -> El {
        let list = AccessList::new("list", &s.state)
            .on_end(|_: &mut Host<Vec<Access>>, _, _| ())
            .build(&s.kit);
        page(vec![rest(list)])
    }
    let access = |id: &str, name: &str, allows: &str| {
        Access::new(Id::new(id), "Agent", name, allows, AccessState::Active)
    };
    let list = vec![
        access("one", name, "May read the files"),
        access("two", "Courier", "May send mails"),
    ];
    window_of(host(list), view, (width, 700.0))
}

/// `TXC-008`, `TXC-009`: the lines of one access go together.
#[test]
fn txc009_the_lines_of_an_access_go_together() {
    let mut rt = accesses("Librarian", 900.0);
    let copy = copy_all(&mut rt, "Librarian");
    assert!(copy.contains("Librarian") && copy.contains("May read the files"));
}

/// `TXC-005`: a name that is too wide for its room is copied as a whole.
#[test]
fn txc005_a_cut_name_is_copied_whole() {
    let name = "Librarian of the very large library at the end of the long road ".repeat(4);
    let mut rt = accesses(name.trim(), 320.0);
    let copy = copy_text(&mut rt, "Librarian of the very");
    assert!(copy.contains(name.trim()), "{copy}");
}

struct Cards {
    board: BoardState,
    chosen: Vec<Id>,
    moves: usize,
    kit: Kit,
}

fn cards() -> Runtime<Cards> {
    fn view(s: &Cards, _: &mut Cx<Cards>) -> El {
        let board = KanbanBoard::new(|s: &Cards| &s.board, |s: &mut Cards| &mut s.board)
            .editable(true)
            .on_event(|s: &mut Cards, event, _| match event {
                BoardEvent::Proposed(_) => s.moves += 1,
                BoardEvent::CurrentChanged(id) => s.chosen.push(id),
                _ => (),
            });
        root(page(vec![rest(board.build(s, &s.kit))]), Vec::new())
    }
    let mut board = BoardState::new("board");
    let columns = vec![
        BoardColumn::new("one", "Open"),
        BoardColumn::new("two", "Ready"),
    ];
    let cards = vec![
        BoardCard::new("a", "one", "Paint the door"),
        BoardCard::new("b", "two", "Buy a lamp"),
    ];
    board.set_board(Board::new(columns, cards).unwrap());
    let state = Cards {
        board,
        chosen: Vec::new(),
        moves: 0,
        kit: light(),
    };
    window(state, view)
}

/// `TXC-013`: a press on the words of a card still makes it the current one.
#[test]
fn txc013_a_press_on_a_text_does_what_it_did() {
    let mut rt = cards();
    let place = drawing(&rt, "Buy a lamp")[0];
    press_at(&mut rt, place);
    assert_eq!(rt.state.chosen.last(), Some(&Id::new("b")));
    assert_eq!(copied(&mut rt), "", "a press selects no words");
}

/// `TXC-012`, `TXC-013`: a drag on the words of a card moves the card; three clicks select the words.
#[test]
fn txc013_a_drag_on_a_text_moves_what_it_moved() {
    let mut rt = cards();
    assert_eq!(copy_text(&mut rt, "Paint the door"), "Paint the door");
    let [left, top, width, height] = drawing(&rt, "Paint the door")[0];
    let [to_left, to_top, to_width, to_height] = drawing(&rt, "Buy a lamp")[0];
    drag(
        &mut rt,
        (left + width / 2.0, top + height / 2.0),
        (to_left + to_width / 2.0, to_top + to_height / 2.0),
    );
    support::settle(&mut rt);
    assert_eq!(rt.state.moves, 1, "the card is moved");
}

#[cfg(feature = "notices")]
mod notices {
    use rune_kit_extended::model::time::{Instant, Zone};
    use rune_kit_extended::rune::{Cx, El, Runtime};
    use rune_kit_extended::view::notices::{
        Activity, ActivityHistory, ActivityState, Notice, NoticeCenter, NoticeClock, QuickStart,
        QuickStartTask,
    };

    use super::{Host, copy_all, host, page, rest, root, window};

    fn now() -> Instant {
        Instant::parse("2030-01-02T09:00:00Z").expect("an instant")
    }

    fn clock() -> NoticeClock {
        NoticeClock::new(now(), Zone::utc())
    }

    /// `TXC-009`: the lines of one notice go together, and not those of the next one.
    #[test]
    fn txc009_the_lines_of_a_notice_go_together() {
        type State = (Vec<Notice>, NoticeClock);
        fn view(s: &Host<State>, _: &mut Cx<Host<State>>) -> El {
            let center = NoticeCenter::new("center", &s.state.0, &s.state.1);
            let center = center.on_event(|_: &mut Host<State>, _, _| ());
            page(vec![rest(center.build(&s.kit))])
        }
        let notices = vec![
            Notice::new("a", "Backup failed", now()).detail("The disk is full"),
            Notice::new("b", "Update ready", now()).detail("It takes a minute"),
        ];
        let mut rt: Runtime<Host<State>> = window(host((notices, clock())), view);
        let copy = copy_all(&mut rt, "Backup failed");
        assert!(copy.contains("Backup failed") && copy.contains("The disk is full"));
        assert!(!copy.contains("It takes a minute"), "one notice: {copy}");
    }

    /// `TXC-009`: who did what, in one activity.
    #[test]
    fn txc009_the_words_of_an_activity_go_together() {
        type State = (Vec<Activity>, NoticeClock, ActivityState);
        fn view(s: &Host<State>, _: &mut Cx<Host<State>>) -> El {
            let mut layer = Vec::new();
            let history =
                ActivityHistory::new("log", &s.state.0, &s.state.1, |s: &mut Host<State>| {
                    &mut s.state.2
                });
            let history = history.on_event(|_, _, _| ());
            let history = history.build(&s.state.2, &s.kit, &mut layer);
            root(page(vec![rest(history)]), layer)
        }
        let activities = vec![
            Activity::new("a", "Ada Lovelace", "wrote the first program", now()),
            Activity::new("b", "Grace Hopper", "found a moth", now()),
        ];
        let state = (activities, clock(), ActivityState::default());
        let mut rt: Runtime<Host<State>> = window(host(state), view);
        let copy = copy_all(&mut rt, "wrote the first program");
        assert!(copy.contains("Ada Lovelace") && copy.contains("wrote the first program"));
        assert!(!copy.contains("found a moth"), "one activity: {copy}");
    }

    /// `TXC-009`: title and words of one task of the first steps.
    #[test]
    fn txc009_the_lines_of_a_task_go_together() {
        type State = Vec<QuickStartTask>;
        fn view(s: &Host<State>, _: &mut Cx<Host<State>>) -> El {
            let tasks: QuickStart<'_, Host<State>> =
                QuickStart::new("first", "First steps", &s.state);
            page(vec![rest(tasks.build(&s.kit))])
        }
        let tasks = vec![
            QuickStartTask::new("a", "Invite people", "They get a mail", "Invite"),
            QuickStartTask::new("b", "Choose colors", "Dark or light", "Choose"),
        ];
        let mut rt: Runtime<Host<State>> = window(host(tasks), view);
        let copy = copy_all(&mut rt, "Invite people");
        assert!(copy.contains("Invite people") && copy.contains("They get a mail"));
        assert!(!copy.contains("Dark or light"), "one task: {copy}");
    }
}
