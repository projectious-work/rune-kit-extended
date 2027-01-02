//! Messages of others that hold as much as one may (`co-editing`): taking them does not stop the
//! application, however large the thing is.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "editors", feature = "canvas", feature = "planning"))]

use std::fmt::Debug;
use std::time::Instant;

use rune_kit_extended::model::base::{Edit, Id, Joint, Received, Sent, Shared};
use rune_kit_extended::model::canvas::{Canvas, CanvasChange, Element, Form};
use rune_kit_extended::model::editor::{
    BlockChange, BlockDocument, BlockKind, BlockLimits, JointBlocks, JointText, TextChange,
    TextDelta,
};
use rune_kit_extended::model::graph::{
    Flow, FlowChange, FlowKind, FlowLink, FlowNode, FlowPort, PortRef,
};
use rune_kit_extended::model::plan::{Plan, Task};
use rune_kit_extended::model::time::Date;
use rune_kit_extended::view::patterns::{Board, BoardCard, BoardColumn};

/// The most changes of a message, and how many messages of that size another one may not know.
const MOST: usize = 200;
const UNKNOWN: u64 = 1;
/// Far more than it takes, because the tests of other programs run beside this one. Without
/// optimization everything takes about ten times as long.
const SECONDS: f32 = if cfg!(debug_assertions) { 15.0 } else { 1.5 };

/// `UNKNOWN` full messages of one window, then one of another that knows none of them, for a window
/// whose user has changed something too.
fn quick<T: Joint>(name: &str, start: T, change: impl Fn(usize) -> T::Change)
where
    T::Change: Debug,
{
    let mut window = Shared::new(Id::new("me"), start);
    for at in 0..MOST {
        window.change(change(at), at % 10 != 0);
    }
    while let Some(message) = window.outgoing() {
        assert_eq!(window.receive(message), Received::Own);
    }
    let base = window.snapshot().version;
    let mut longest = 0.0_f32;
    for number in 1..=UNKNOWN + 1 {
        let own = number <= UNKNOWN;
        let message = Sent {
            site: Id::new(if own { "ann" } else { "ben" }),
            number: if own { number } else { 1 },
            base: if own { base + number - 1 } else { base },
            changes: (0..MOST).map(&change).collect(),
        };
        let begun = Instant::now();
        // One that is too much for this state is refused as quickly, and its sender sends less.
        let received = window.receive(message);
        assert!(
            matches!(received, Received::Others(_) | Received::Late),
            "{name}"
        );
        longest = longest.max(begun.elapsed().as_secs_f32());
    }
    println!("{name}: {longest:.3} s");
    assert!(longest < SECONDS, "{name}: {longest} s");
}

#[test]
fn sec006_no_message_of_others_stops_the_application() {
    let line = "The parts arrive on Monday, and the crane comes with them.\n";
    let text = line.repeat(1_000_000 / line.len());
    let write = |at: usize| {
        let change = TextChange {
            range: at * 1_000..at * 1_000,
            insert: "x".into(),
            select: 0..0,
        };
        TextDelta::of(&change, &text)
    };
    // Each is for the text of the start, as only the first one of a message can be; so take it back.
    let there_and_back = |at: usize| {
        let change = write(at / 2);
        if at.is_multiple_of(2) {
            return change;
        }
        let place = at / 2 * 1_000;
        let back = TextChange {
            range: place..place + 1,
            insert: String::new(),
            select: 0..0,
        };
        TextDelta::of(&back, &change.apply(&text).unwrap())
    };
    let start = JointText::new(text.clone(), 2_000_000);
    quick("text", start, there_and_back);

    let blocks = (0..1_900).map(|_| (BlockKind::Paragraph, 0, line.trim_end().into()));
    let document = BlockDocument::new(blocks);
    let ids: Vec<_> = document.blocks().iter().map(|b| b.id).collect();
    let start = JointBlocks::new(document, BlockLimits::default());
    let depth = |at: usize| BlockChange::Kind {
        block: ids[at * 9],
        kind: if at.is_multiple_of(2) {
            BlockKind::Bullet
        } else {
            BlockKind::Quote
        },
    };
    quick("blocks", start, depth);

    let document = BlockDocument::new([(
        BlockKind::Paragraph,
        0,
        "word ".repeat(200_000).as_str().into(),
    )]);
    let only = document.blocks()[0].id;
    let start = JointBlocks::new(document, BlockLimits::default());
    quick("one large block", start, |at| BlockChange::Kind {
        block: only,
        kind: if at.is_multiple_of(2) {
            BlockKind::Bullet
        } else {
            BlockKind::Quote
        },
    });

    let ports = vec![
        FlowPort::input("i", "I").many(true),
        FlowPort::output("o", "O").many(true),
    ];
    let flow = Flow::new(vec![FlowKind::new("k", "K", ports)]).unwrap();
    quick("graph", flow, |at| {
        let id = |n: usize| format!("{at}-{n}");
        let port = |n: usize, name: &str| PortRef::new(id(n), name);
        FlowChange::Add {
            nodes: (0..100)
                .map(|n| FlowNode::new(id(n), "k", "N", [0.0, 0.0]))
                .collect(),
            links: (1..100)
                .map(|n| FlowLink::new(format!("l{}", id(n)), port(n - 1, "o"), port(n, "i")))
                .collect(),
        }
    });

    let shape = |at: usize, x: f32| {
        Element::new(Id::new(format!("e{at}")), Form::Ellipse, [x, 0.0, 9.0, 9.0])
    };
    let mut canvas = Canvas::new();
    canvas.add_all((0..5_000).map(|at| shape(at, 0.0))).unwrap();
    let moved = |at: usize| {
        let [mut old, mut new] = [Canvas::new(), Canvas::new()];
        old.add(shape(at, 0.0)).unwrap();
        new.add(shape(at, 5.0)).unwrap();
        CanvasChange::between(&old, &new).unwrap()
    };
    quick("canvas", canvas, moved);

    let columns = ["a", "b"].map(|id| BoardColumn::new(id, id));
    let card = |at: usize| BoardCard::new(format!("c{at}"), "a", "The parts arrive");
    let board = Board::new(columns.to_vec(), (0..5_000).map(card).collect()).unwrap();
    quick("board", board, |at| Edit::Put {
        record: card(at),
        before: None,
    });

    let day = Date::new(2026, 1, 5).unwrap();
    let next = Date::new(2026, 1, 6).unwrap();
    let task = |at: usize| Task::days(Id::new(format!("t{at}")), "The parts arrive", day, next);
    let plan = Plan::new((0..5_000).map(task).collect(), Vec::new()).unwrap();
    quick("plan", plan, |at| Edit::Put {
        record: task(at),
        before: None,
    });
}
