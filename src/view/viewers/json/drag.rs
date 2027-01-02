//! Dragging an entry of a tree of structured data to another place with the mouse.

use crate::view::tokens::Readable;
use std::sync::Arc;

use rune::{
    DragPayload, El, PayloadDragOutcome, PayloadHover, PayloadHoverPhase, PointerEvent,
    PointerKind, Tx, el, row, text,
};
use rune_kit::Kit;

use super::Link;
use super::act::is_branch;
use super::state::{JsonTreeState, Side};
use crate::model::viewers::{JsonDocument, JsonRow};
use crate::view::tokens::{Design, measures};

/// The part of a row at its upper and lower edge that means before and after it.
const EDGE: f32 = 0.25;

/// What a drag carries: a value of this document in this view.
struct Dragged {
    view: Arc<str>,
    value: usize,
    document: Arc<JsonDocument>,
}

/// Where at a row a point at this share of its height is, and what gets an entry that is dropped there.
fn aim(document: &JsonDocument, row: JsonRow, share: f32) -> Option<(Side, (usize, usize))> {
    let (value, branch) = (row.value, is_branch(document, row.value));
    let edge = if branch { EDGE } else { 0.5 };
    let side = if share < edge {
        Side::Before
    } else if share >= 1.0 - edge {
        Side::After
    } else {
        Side::Inside
    };
    let end = (value, document.count(value));
    match (side, document.holder(value), document.place(value)) {
        (Side::After, ..) if row.open == Some(true) => Some((side, (value, 0))),
        (_, None, _) => branch.then_some((Side::Inside, end)),
        (Side::Inside, ..) => Some((side, end)),
        (Side::Before, Some(holder), Some(place)) => Some((side, (holder, place))),
        (Side::After, Some(holder), Some(place)) => Some((side, (holder, place + 1))),
        _ => None,
    }
}

impl<S: 'static> Link<S> {
    /// Where an entry goes that is dropped at a point of a row, if that is possible.
    fn goal(
        &self,
        state: &JsonTreeState,
        payload: &DragPayload,
        at: usize,
        point: PointerEvent,
    ) -> Option<(usize, Side, (usize, usize))> {
        let dragged = payload.downcast_ref::<Dragged>()?;
        let document = state.tree.document();
        if *dragged.view != *self.key || !std::ptr::eq(&*dragged.document, document) {
            return None;
        }
        let share = point.y / point.h.max(1.0);
        let (side, to) = aim(document, state.tree.row(at)?, share)?;
        let name = self.name_in(document, dragged.value, to.0);
        let can = document.can_move(dragged.value, to, &name, &state.limits);
        can.then_some((dragged.value, side, to))
    }
}

/// The card at the pointer.
fn card(kit: &Kit, key: &str, name: String) -> El {
    let layout = measures(kit);
    let card = row()
        .key(format!("{key}/drag"))
        .items_center()
        .h(layout.size.row)
        .px(layout.space.group)
        .fill(kit.c.bg_base)
        .radius(layout.shape.control)
        .border(layout.shape.line_strong, kit.c.info.icon)
        .child(
            text(name)
                .readable(kit)
                .font(kit.ty.mono)
                .color(kit.c.text_strong)
                .single_line(),
        );
    kit.elevate(card, &kit.ext::<Design>().level[2].shadow)
}

/// Lets a row be dragged, and take what is dragged over it. `at` is its place among the rows.
pub(super) fn drags<S: 'static>(
    line: El,
    link: &Link<S>,
    kit: &Kit,
    (at, value): (usize, usize),
    name: &str,
) -> El {
    let (takes, over, drops, ends) = (link.clone(), link.clone(), link.clone(), link.clone());
    let mut line = line
        .accepts_payload(move |_: &S, payload: &DragPayload| {
            let dragged = payload.downcast_ref::<Dragged>();
            dragged.is_some_and(|dragged| *dragged.view == *takes.key)
        })
        .on_payload_hover(move |s: &mut S, hover: &PayloadHover, tx: &mut Tx| {
            let point = hover.point();
            let point = point.filter(|_| hover.phase() != PayloadHoverPhase::Leave);
            let state = (over.get)(s);
            let goal = point.and_then(|point| over.goal(state, hover.payload(), at, point));
            let now = goal.map(|(_, side, _)| (value, side));
            // Another row may have taken over by now.
            let other = state.aim.is_some_and(|(row, _)| row != value);
            if now == state.aim || (point.is_none() && other) {
                tx.live_only();
                return;
            }
            (over.get_mut)(s).aim = now;
        })
        .on_payload_drop(
            move |s: &mut S, payload: &DragPayload, point: PointerEvent, tx: &mut Tx| {
                let goal = drops.goal((drops.get)(s), payload, at, point);
                (drops.get_mut)(s).aim = None;
                if let Some((value, _, to)) = goal {
                    drops.drop_to(s, value, to, tx);
                }
            },
        );
    if value > 0 {
        let (from, look) = (
            link.clone(),
            (kit.clone(), link.key.clone(), name.to_owned()),
        );
        line = line
            .on_drag_payload(move |s: &S| {
                Some(DragPayload::new(Dragged {
                    view: Arc::from(&*from.key),
                    value,
                    document: (from.get)(s).tree.shared(),
                }))
            })
            .drag_preview(move |_: &S| card(&look.0, &look.1, look.2.clone()))
            .drag_preview_opacity(1.0)
            .on_payload_drag_end(move |s: &mut S, _: PayloadDragOutcome, _: &mut Tx| {
                (ends.get_mut)(s).aim = None;
            });
    }
    // A finger that holds opens the menu, and never lifts the row.
    let menu = link.clone();
    line.on_long_press(move |s: &mut S, point: PointerEvent, tx: &mut Tx| {
        menu.open_menu(s, value, point.window(), tx);
    })
    .long_press_pointer_kinds([PointerKind::Touch])
}

/// The line or the frame that shows where a dragged entry goes.
pub(super) fn mark(key: &str, kit: &Kit, (value, side): (usize, Side), inset: f32) -> El {
    let layout = measures(kit);
    let (thick, color) = (layout.shape.line_strong, kit.c.info.icon);
    let part = match side {
        Side::Before => "before",
        Side::After => "after",
        Side::Inside => "inside",
    };
    let mark = el().key(format!("{key}/drop/{part}/{value}")).a11y_hidden();
    let top = match side {
        Side::Inside => {
            return mark
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .radius(layout.shape.control)
                .border(thick, color);
        }
        Side::Before => 0.0,
        Side::After => layout.size.row - thick,
    };
    // It begins as far in as the entry that would stand there.
    row()
        .absolute(0.0, top)
        .w_full()
        .child(el().w(inset))
        .child(mark.grow(1.0).h(thick).fill(color))
}
