//! What changing a plan adds to its network: the line of buttons, the message, and what is drawn while
//! a dependency goes from box to box (`task-network`, `TNW-060` to `TNW-069`).

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, Key, KeyEvent, Tx, col, el, row, text, text_input};
use rune_kit::Kit;

use super::desk_line::{DASH, FADED};
use super::network::Ties;
use super::network_edit::NetworkDraft;
use super::network_state::{NetworkItem, NetworkState};
use super::parts::button;
use crate::model::base::Id;
use crate::view::patterns::{FoldedLine, ToolItem};
use crate::view::render::Arrow;
use crate::view::tokens::{ArrowTip, ChartTokens, PlanningTokens, caption, measures};

/// The width of the sign at the box that a pointer pulls.
const GRIP: f32 = 10.0;

type Act<S> = fn(&Ties<S>, &mut S, &mut Tx);

impl<S: 'static> Ties<S> {
    /// What can be done with the selection, or the steps of what is being done.
    pub(super) fn edit_line(&self, state: &NetworkState, kit: &Kit, layer: &mut Vec<El>) -> El {
        let layout = measures(kit);
        let line = row()
            .key(format!("{}/edit/line", state.key))
            .self_stretch()
            // The same with and without buttons, so that the picture does not move.
            .min_h(layout.size.row.max(layout.target))
            .items_center()
            .gap(layout.space.related);
        if state.edit.draft.is_some() {
            return self.draft_line(state, kit, line);
        }
        let mut actions: Vec<(&str, &str, Act<S>, u8)> = Vec::new();
        let task = matches!(state.selected(), Some(NetworkItem::Task(_)));
        if task {
            actions.push((
                "link",
                &self.messages.gantt_link,
                |l, s, tx| l.connect(s, tx),
                9,
            ));
        }
        if self.structured {
            actions.push((
                "new",
                &self.edit.new_task,
                |l, s, tx| l.name(s, true, tx),
                8,
            ));
        }
        if task && self.structured {
            let name: Act<S> = |l, s, tx| l.name(s, false, tx);
            actions.push(("rename", &self.edit.rename, name, 7));
        }
        let gone: Act<S> = |l, s, tx| l.delete(s, tx);
        if task && self.structured {
            actions.push(("delete", &self.edit.delete, gone, 6));
        } else if !task && state.selected().is_some() {
            actions.push(("delete", &self.messages.gantt_unlink, gone, 6));
        }
        let hint = state.selected().is_none().then(|| {
            text(self.net.choose.clone())
                .readable(kit)
                .key(format!("{}/edit/choose", state.key))
                .font(caption(kit))
                .color(kit.c.text_muted)
                .wrap()
                .min_w(0.0)
        });
        if actions.is_empty() {
            return line.children(hint);
        }
        let get_mut = self.get_mut;
        let key = format!("{}/edit", state.key);
        let name = self.messages.gantt_edit_bar.clone();
        let mut tools = FoldedLine::new(&key, name, move |s: &mut S| &mut get_mut(s).edit.tools);
        for (part, label, act, keep) in actions {
            let link = self.clone();
            let item = ToolItem::action(Id::new(part), label).keep(keep);
            tools.add(item, Rc::new(move |s, tx| act(&link, s, tx)));
        }
        // The hint first needs room; the only button beside it is short.
        let tools = if hint.is_some() {
            tools.build(&state.edit.tools, kit, layer)
        } else {
            tools.beside(&state.edit.tools, kit, layer)
        };
        line.child(tools).children(hint)
    }

    /// The preview in words with its buttons, or the field of a title.
    fn draft_line(&self, state: &NetworkState, kit: &Kit, line: El) -> El {
        let layout = measures(kit);
        let button = |name: &str, label: &str, strong: Option<bool>, live: bool, act: Act<S>| {
            let (link, key) = (self.clone(), format!("{}/edit/{name}", state.key));
            button(kit, label, key, strong, live, move |s: &mut S, tx| {
                act(&link, s, tx);
            })
        };
        let said = text(self.draft_said(state).unwrap_or_default())
            .readable(kit)
            .key(format!("{}/preview", state.key))
            .font(caption(kit))
            .color(kit.c.text_base)
            .wrap()
            .grow(1.0)
            .min_w(0.0);
        let (first, whole) = match &state.edit.draft {
            // A drag has no buttons: nobody can press them.
            Some(NetworkDraft::Connect { tip: Some(_), .. }) => return line.child(said),
            Some(NetworkDraft::Connect { to, .. }) => {
                let retype: Act<S> = |l, s, tx| l.retype(s, tx);
                let kind = button("type", &self.messages.gantt_type, None, true, retype);
                (vec![said], (Some(kind), to.is_some()))
            }
            Some(NetworkDraft::Name { .. }) => (vec![self.title_field(state, kit)], (None, true)),
            None => return line,
        };
        let (kind, live) = whole;
        let (apply, cancel) = (&self.messages.gantt_apply, &self.messages.gantt_cancel);
        let buttons = row()
            .key(format!("{}/edit", state.key))
            .role("toolbar")
            .label(self.messages.gantt_edit_bar.clone())
            .items_center()
            .gap(layout.space.related)
            .children(kind)
            .child(button("apply", apply, Some(true), live, |l, s, tx| {
                l.finish_draft(s, true, tx);
            }))
            .child(button("cancel", cancel, None, true, |l, s, tx| {
                l.finish_draft(s, false, tx);
            }));
        if super::common::is_narrow(state.size[0], kit) {
            let both = col().gap(layout.space.related).grow(1.0).min_w(0.0);
            let first = row().self_stretch().children(first);
            return line.child(both.child(first).child(buttons));
        }
        line.children(first).child(buttons)
    }

    fn title_field(&self, state: &NetworkState, kit: &Kit) -> El {
        let layout = measures(kit);
        let Some(NetworkDraft::Name { edit, .. }) = &state.edit.draft else {
            return el();
        };
        let (get_mut, keys) = (self.get_mut, self.clone());
        let title = self.draft_said(state).unwrap_or_default();
        let field = text_input(edit, caption(kit))
            .key(self.field(state))
            .label(title.clone())
            .placeholder(title, kit.c.text_muted)
            .color(kit.c.text_base)
            .grow(1.0)
            .min_w(0.0)
            .return_inserts_newline(false)
            .indent_with_tab(false)
            .on_edit_opt(move |s: &mut S| match &mut get_mut(s).edit.draft {
                Some(NetworkDraft::Name { edit, .. }) => Some(edit),
                _ => None,
            })
            .on_key_preview(move |s: &mut S, event: &KeyEvent, tx: &mut Tx| {
                match event.key {
                    Key::Enter => keys.finish_draft(s, true, tx),
                    Key::Escape => keys.finish_draft(s, false, tx),
                    _ => return false,
                }
                true
            });
        row()
            .grow(1.0)
            .min_w(0.0)
            .h(layout.size.row.max(layout.target))
            .items_center()
            .px(layout.space.related)
            .fill(kit.c.bg_base)
            .radius(layout.shape.control)
            .border(layout.shape.line_strong, kit.c.border_focus)
            .child(field)
    }

    /// The dependency that is being drawn: its line and the edge around the box that it goes to.
    pub(super) fn draft_marks(&self, state: &NetworkState, kit: &Kit) -> (Option<Arrow>, Vec<El>) {
        let layout = measures(kit);
        let ink = kit.ext::<PlanningTokens>().preview;
        let (net, frame) = (state.net(), state.frame());
        let place = |id: &Id| {
            let node = net.node_of(state.plan().position(id)?)?;
            let [x, y, w, h] = net.rect(node, &frame);
            Some([x - state.offset[0], y - state.offset[1], w, h])
        };
        let mut marks = Vec::new();
        let Some(NetworkDraft::Connect { from, to, tip, .. }) = &state.edit.draft else {
            // Where a pointer begins: at the end of the selected task.
            let own = state.current().and_then(place);
            if let Some([x, y, w, h]) = own.filter(|_| self.editable && self.live) {
                let corner = [x + w - GRIP / 2.0, y + (h - GRIP) / 2.0];
                let grip = el()
                    .key(format!("{}/grip", state.key))
                    .size(GRIP, GRIP)
                    .radius(layout.shape.full)
                    .fill(kit.c.bg_base)
                    .border(layout.shape.line_strong, ink)
                    .a11y_hidden();
                marks.push(grip.absolute(corner[0], corner[1]));
            }
            return (None, marks);
        };
        let Some([x, y, w, h]) = place(from) else {
            return (None, marks);
        };
        let target = to.as_ref().and_then(place);
        if let Some([x, y, w, h]) = target {
            let edge = layout.space.control;
            let mark = el()
                .key(format!("{}/goes", state.key))
                .size(w + 2.0 * edge, h + 2.0 * edge)
                .radius(layout.shape.control + edge)
                .border(layout.shape.line_strong, ink)
                .border_dash(DASH[0], DASH[1])
                .a11y_hidden();
            marks.push(mark.absolute(x - edge, y - edge));
        }
        let end = target.map(|[x, y, _, h]| [x, y + h / 2.0]).or(*tip);
        let arrow = end.map(|end| {
            let start = [x + w, y + h / 2.0];
            // Round the boxes where the line would go back through them.
            let turn = if end[0] > start[0] {
                f32::midpoint(start[0], end[0])
            } else {
                start[0] + frame.gap[0] / 2.0
            };
            let width = kit.ext::<ChartTokens>().strong_width;
            Arrow {
                points: vec![start, [turn, start[1]], [turn, end[1]], end],
                width,
                color: ink.alpha(ink.a * (1.0 - FADED / 4.0)),
                head: ArrowTip::of(width).scaled(state.zoom().clamp(0.5, 1.0)),
                bend: layout.shape.control,
            }
        });
        (arrow, marks)
    }

    /// Why a change was not made, until it is dismissed.
    pub(super) fn edit_notice(&self, state: &NetworkState, kit: &Kit) -> Option<El> {
        let said = self.notice_said(state.plan(), state.edit.desk.notice.as_ref()?);
        let get_mut = self.get_mut;
        let dismiss = move |s: &mut S, tx: &mut Tx| {
            let state = get_mut(s);
            state.edit.desk.notice = None;
            let part = if state.listed() { "list" } else { "graph" };
            tx.focus(format!("{}/{part}", state.key), false);
        };
        Some(self.notice_line(&state.key, said, kit, dismiss))
    }
}
