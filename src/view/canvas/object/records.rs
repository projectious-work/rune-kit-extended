//! Draws a [`Records`] of a canvas: the same entries as a table, as cards in columns or as bars on a
//! time axis.

use std::rc::Rc;

use rune::{Drag, El, ScrollPos, col, el, row};

use super::{ObjectLink, Setting};
use crate::model::canvas::{Layout, Records};
use crate::view::messages::{CanvasRecordsMessages, Locale, fill};
use crate::view::tokens::Design;

mod act;
mod draw;
mod panel;
mod plan;
mod pointer;
#[cfg(test)]
mod tests;

pub(in crate::view) use act::RecordsState;

use draw::Face;
use panel::Panels;
use plan::{Layer, Part, Plan, Sizes};
use pointer::{Hold, Wire, view_of};

/// The object at its own size. Only what is `live` in the setting takes input.
pub(in crate::view) fn view<S: 'static>(
    object: &Records,
    setting: &Setting<'_>,
    link: &ObjectLink<S>,
) -> El {
    let kit = setting.kit;
    let state = &setting.state.records;
    let messages = Rc::new(kit.ext::<CanvasRecordsMessages>().into_owned());
    let sizes = Sizes::of(kit);
    let wire = Wire {
        link: link.clone(),
        // A list that the user goes into begins at its top.
        key: format!(
            "{}/{}",
            setting.key,
            if setting.live { "live" } else { "idle" }
        )
        .into(),
        messages: Rc::clone(&messages),
        decimal: kit.ext::<Locale>().decimal,
        sizes,
        size: setting.size,
        // The canvas does not say yet what day it is.
        today: None,
    };
    let grab = state.grab.as_ref();
    let list = grab
        .and_then(|grab| grab.preview.as_ref())
        .unwrap_or(object);
    let mut face = Face::new(kit, list, &messages, &wire.key);
    face.live = setting.live;
    face.today = wire.today;
    face.at = state.at.as_ref().filter(|_| setting.live);
    let held = grab
        .filter(|grab| grab.moved)
        .and_then(|grab| match &grab.hold {
            Hold::Card(record) | Hold::Line(record) => Some((record, grab)),
            _ => None,
        });
    face.held = held.map(|(record, _)| record);
    let plan = Plan::new(list, &view_of(state, sizes, setting.size, wire.today));
    let panels = Panels {
        face: &face,
        wire: &wire,
        state,
    };
    let body = match panels.missing() {
        Some(missing) => missing,
        None => surface(&wire, &face, &panels, &plan, held),
    };
    let [wide, high] = setting.size;
    let sheet = col()
        .size(wide, high)
        .radius(face.layout.shape.panel)
        .fill(face.ground())
        .border(face.layout.shape.line, kit.c.border_base)
        .clip_rounded(face.layout.shape.panel)
        .child(panels.head(wide))
        .child(body);
    let mut out = el().size(wide, high).child(sheet);
    if setting.live {
        let keys = wire.clone();
        // A press beside the parts is not one for the canvas.
        out = out
            .on_key(move |s: &mut S, event, tx| keys.escape(s, event, tx))
            .on_drag(|_: &mut S, _: &mut Drag, _| {})
            .children(panels.open(&plan));
    }
    out
}

/// The part below the title, which scrolls and takes the pointer and the keys.
fn surface<S: 'static>(
    wire: &Wire<S>,
    face: &Face<'_>,
    panels: &Panels<'_, S>,
    plan: &Plan<'_>,
    held: Option<(&crate::model::base::Id, &pointer::Grab)>,
) -> El {
    let of = |layer: Layer| -> Vec<El> {
        let parts = plan.items.iter().filter(|item| item.layer == layer);
        parts.map(|item| face.part(plan, item)).collect()
    };
    let inline = panels.inline(plan);
    let (field, beside) = match inline {
        Some((field, true)) => (None, Some(field)),
        Some((field, false)) => (Some(field), None),
        None => (None, None),
    };
    let [wide, high] = plan.size;
    let mut content = el()
        .size(wide, high)
        .children(face.rules(plan))
        .children(of(Layer::Base))
        .children(field);
    if plan.fixed[1] > 0.0 {
        let mut side = of(Layer::Side);
        side.extend(beside);
        content = content.child(face.strip(plan, Layer::Side, side));
    }
    content = content.child(face.strip(plan, Layer::Head, of(Layer::Head)));
    if plan.fixed[1] > 0.0 {
        // The corner stays at the top and at the left.
        let [head, side] = plan.fixed;
        content = content.child(
            el().absolute(0.0, 0.0)
                .size(side, head)
                .fill(face.ground())
                .sticky_top(0.0)
                .sticky_left(0.0),
        );
    }
    if let Some((record, grab)) = held.filter(|_| face.list.layout == Layout::Columns) {
        let size = plan
            .place(&Part::Card(record.clone()))
            .map(|item| item.area);
        if let (Some(area), Some(record)) = (size, face.list.record(record)) {
            let shadow = &face.kit.ext::<Design>().level[2].shadow;
            let card = face.card(record).size(area[2], area[3]).key("held");
            let floating = el()
                .absolute(grab.at[0] - grab.grip[0], grab.at[1] - grab.grip[1])
                .size(area[2], area[3])
                .a11y_hidden()
                .child(face.kit.elevate(card, shadow));
            content = content.child(floating);
        }
    }
    let scroll = row()
        .key(wire.scroll())
        .grow(1.0)
        .min_w(0.0)
        .min_h(0.0)
        .w_full()
        .scroll_xy();
    if !face.live {
        return scroll.child(content);
    }
    let [drags, rolls, keys, shown] = std::array::from_fn(|_| wire.clone());
    let count = face.list.shown().len().to_string();
    let mut content = content
        .key(wire.surface())
        .role("application")
        .label(face.list.title.clone())
        .description(fill(&face.messages.help, &[("count", &count)]))
        .focusable(true)
        .on_drag(move |s: &mut S, drag: &mut Drag, tx| drags.drag(s, drag, tx))
        .on_key(move |s: &mut S, event, tx| keys.key(s, event, tx))
        .on_layout_tx(move |s: &mut S, _, tx| {
            // Whoever goes into a list goes on with the keys there.
            let state = shown.state(s);
            if !std::mem::replace(&mut state.here, true) && state.draft.is_none() {
                tx.focus(shown.surface(), false);
            }
        });
    if let Some(at) = face.at {
        content = content.active_descendant(match face.list.layout {
            Layout::Table => face.cell_key(at),
            _ => face.record_key(&at.record),
        });
    }
    scroll
        .on_scroll_offset_state(move |s: &mut S, at: ScrollPos, _| {
            let to = [at.offset[0], at.offset[1], at.viewport[0], at.viewport[1]];
            rolls.state(s).scroll = to;
        })
        .child(content)
}
