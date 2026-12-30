//! The buttons that order, align, group, copy and delete what is chosen.

use std::rc::Rc;

use rune::{El, Icon, Tx, col, row};
use rune_kit::{IconButton, IconButtonVariant};

use super::{Act, Draw, signs};
use crate::model::canvas::{BoardAct, Edge, Order, Shared};
use crate::view::canvas::{CanvasCommand, Reorder};
use crate::view::messages::CanvasLookMessages;

impl From<BoardAct> for CanvasCommand {
    fn from(act: BoardAct) -> CanvasCommand {
        match act {
            BoardAct::Order(Order::Front) => CanvasCommand::Order(Reorder::Front),
            BoardAct::Order(Order::Forward) => CanvasCommand::Order(Reorder::Forward),
            BoardAct::Order(Order::Backward) => CanvasCommand::Order(Reorder::Backward),
            BoardAct::Order(Order::Back) => CanvasCommand::Order(Reorder::Back),
            BoardAct::Align(edge) => CanvasCommand::Align(edge),
            BoardAct::Distribute { down: false } => CanvasCommand::SpreadAcross,
            BoardAct::Distribute { down: true } => CanvasCommand::SpreadDown,
            BoardAct::Flip { down: false } => CanvasCommand::FlipAcross,
            BoardAct::Flip { down: true } => CanvasCommand::FlipDown,
            BoardAct::Group => CanvasCommand::Group,
            BoardAct::Ungroup => CanvasCommand::Ungroup,
            BoardAct::Duplicate => CanvasCommand::Duplicate,
            // The command unlocks if all that is chosen is locked, which is when the panel offers it.
            BoardAct::Lock | BoardAct::Unlock => CanvasCommand::Lock,
            BoardAct::Delete => CanvasCommand::Remove,
        }
    }
}

/// One button: the end of its key, what it does, its name and its sign.
type Entry<'a> = (&'static str, BoardAct, &'a String, &'static Icon);

/// The lines of buttons. Those that need more elements than are chosen are left out.
pub(super) fn section<S: 'static>(draw: &Draw<'_>, act: &Act<S>, shared: &Shared) -> Vec<El> {
    if shared.count == 0 {
        return Vec::new();
    }
    let words = draw.words;
    let order = [
        (
            "to-back",
            BoardAct::Order(Order::Back),
            &words.to_back,
            &signs::TO_BACK,
        ),
        (
            "backward",
            BoardAct::Order(Order::Backward),
            &words.backward,
            &signs::BACKWARD,
        ),
        (
            "forward",
            BoardAct::Order(Order::Forward),
            &words.forward,
            &signs::FORWARD,
        ),
        (
            "to-front",
            BoardAct::Order(Order::Front),
            &words.to_front,
            &signs::TO_FRONT,
        ),
    ];
    let actions = [
        ("group", BoardAct::Group, &words.group, &signs::GROUP),
        (
            "ungroup",
            BoardAct::Ungroup,
            &words.ungroup,
            &signs::UNGROUP,
        ),
        (
            "duplicate",
            BoardAct::Duplicate,
            &words.duplicate,
            draw.kit.glyph.copy,
        ),
        ("lock", BoardAct::Lock, &words.lock, draw.kit.glyph.lock),
        ("unlock", BoardAct::Unlock, &words.unlock, &signs::UNLOCK),
        ("delete", BoardAct::Delete, &words.delete, &signs::DELETE),
    ];
    let lines = [
        line(draw, act, shared, ("order", &words.order), &order),
        line(
            draw,
            act,
            shared,
            ("arrange", &words.arrange),
            &arranging(words),
        ),
        line(draw, act, shared, ("actions", &words.actions), &actions),
    ];
    lines.into_iter().flatten().collect()
}

fn arranging(words: &CanvasLookMessages) -> [Entry<'_>; 10] {
    [
        (
            "left",
            BoardAct::Align(Edge::Left),
            &words.at_left,
            &signs::AT_LEFT,
        ),
        (
            "center",
            BoardAct::Align(Edge::Center),
            &words.at_center,
            &signs::AT_CENTER,
        ),
        (
            "right",
            BoardAct::Align(Edge::Right),
            &words.at_right,
            &signs::AT_RIGHT,
        ),
        (
            "top",
            BoardAct::Align(Edge::Top),
            &words.at_top,
            &signs::AT_TOP,
        ),
        (
            "middle",
            BoardAct::Align(Edge::Middle),
            &words.at_middle,
            &signs::AT_MIDDLE,
        ),
        (
            "bottom",
            BoardAct::Align(Edge::Bottom),
            &words.at_bottom,
            &signs::AT_BOTTOM,
        ),
        (
            "across",
            BoardAct::Distribute { down: false },
            &words.spread_across,
            &signs::SPREAD_ACROSS,
        ),
        (
            "down",
            BoardAct::Distribute { down: true },
            &words.spread_down,
            &signs::SPREAD_DOWN,
        ),
        (
            "flip-across",
            BoardAct::Flip { down: false },
            &words.flip_across,
            &signs::FLIP_ACROSS,
        ),
        (
            "flip-down",
            BoardAct::Flip { down: true },
            &words.flip_down,
            &signs::FLIP_DOWN,
        ),
    ]
}

fn line<S: 'static>(
    draw: &Draw<'_>,
    act: &Act<S>,
    shared: &Shared,
    (part, name): (&str, &String),
    entries: &[Entry<'_>],
) -> Option<El> {
    let shown = entries.iter().filter(|entry| shared.allows(entry.1));
    let buttons = shown.map(|(key, what, name, sign)| {
        let (act, what) = (Rc::clone(act), *what);
        let variant = if what == BoardAct::Delete {
            IconButtonVariant::GhostDanger
        } else {
            IconButtonVariant::Ghost
        };
        IconButton::new(sign)
            .variant(variant)
            .side(draw.side())
            .help((*name).clone())
            .press_on_return(true)
            .on_press(move |s: &mut S, tx: &mut Tx| act(s, what, tx))
            .build(draw.kit)
            .key(draw.key(&format!("act/{key}")))
            .label((*name).clone())
    });
    let buttons: Vec<El> = buttons.collect();
    if buttons.is_empty() {
        return None;
    }
    // The first sign stands under the name, not the room around it.
    let before = (draw.layout.icon.regular - draw.side()) / 2.0;
    let bar = row()
        .key(draw.key(part))
        .role("toolbar")
        .label(name.clone())
        .self_stretch()
        .ml(before)
        .flex_wrap()
        .gap(draw.layout.space.related)
        .children(buttons);
    let gap = draw.layout.space.control;
    Some(
        col()
            .key(draw.key(&format!("{part}/line")))
            .w_full()
            .gap(gap)
            .child(draw.name(name, None))
            .child(bar),
    )
}
