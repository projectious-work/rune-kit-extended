//! What moving tasks adds to the roadmap and the calendar: the line of buttons, the message, the
//! box where a task would go and the grips at the ends of the current one.

use rune::{Cursor, El, Icon, Tx, col, el, row, text};
use rune_kit::{Kit, glyphs};

use super::common::{Link, is_narrow, sign_button};
use super::desk::Moves;
use super::parts::{button, words};
use crate::model::base::effort;
use crate::model::plan::Part;
use crate::view::tokens::{PlanningTokens, caption, measures};

/// The dashes of an outline and the room between them.
const DASH: [f32; 2] = [4.0, 3.0];
/// How much of its color a task keeps while its preview is shown.
pub(super) const FADED: f32 = 0.45;
/// The width of the sign of a grip, and that of its place.
const GRIP: f32 = 3.0;
pub(super) const GRIP_PLACE: f32 = 3.0 * GRIP;

/// Where a moved task would go, over what is there.
pub(super) fn ghost(kit: &Kit, title: &str) -> El {
    let layout = measures(kit);
    row()
        .items_center()
        .px(layout.space.control)
        .fill(kit.c.bg_base)
        .radius(layout.shape.small)
        .border(
            layout.shape.line_strong,
            kit.ext::<PlanningTokens>().preview,
        )
        .border_dash(DASH[0], DASH[1])
        .a11y_hidden()
        .child(words(kit, title).truncate().min_w(0.0))
}

/// The sign at an end of the current task, where a drag changes that end.
pub(super) fn grip(kit: &Kit, high: f32) -> El {
    let layout = measures(kit);
    let sign = el()
        .w(GRIP)
        .h(high)
        .radius(layout.shape.full)
        .fill(kit.ext::<PlanningTokens>().preview);
    // Wider than its sign, so that the shape of the pointer says it early.
    row()
        .w(3.0 * GRIP)
        .h(high)
        .justify_center()
        .cursor(Cursor::ResizeEw)
        .a11y_hidden()
        .child(sign)
}

impl<S: 'static, T: Moves> Link<S, T, T::Event> {
    /// The parts around the view, above and below it: on a phone the buttons are near the thumb.
    pub(super) fn around(&self, state: &T, kit: &Kit, wide: f32) -> (Vec<El>, Vec<El>) {
        if !self.editable {
            return (Vec::new(), Vec::new());
        }
        let narrow = is_narrow(wide, kit);
        let line = self.line(state, kit, narrow);
        let notice = self.notice(state, kit);
        if narrow {
            (notice.into_iter().collect(), vec![line])
        } else {
            (std::iter::once(line).chain(notice).collect(), Vec::new())
        }
    }

    /// What can be done with the current task, or the steps and the preview of what is being done.
    fn line(&self, state: &T, kit: &Kit, narrow: bool) -> El {
        let layout = measures(kit);
        let messages = &self.messages;
        let line = row()
            .key(format!("{}/edit/line", state.key()))
            .self_stretch()
            // The same with and without buttons, so that the view does not move.
            .min_h(layout.size.row.max(layout.target))
            .items_center()
            .gap(layout.space.related);
        let small = |value: String| text(value).font(caption(kit)).wrap();
        if state.current().is_none() {
            let choose = small(messages.gantt_choose.clone()).color(kit.c.text_muted);
            return line.child(choose.key(format!("{}/edit/choose", state.key())));
        }
        let buttons = |all: Vec<El>| {
            row()
                .key(format!("{}/edit", state.key()))
                .role("toolbar")
                .label(messages.gantt_edit_bar.clone())
                .items_center()
                .flex_wrap()
                .gap(layout.space.related)
                .children(all)
        };
        let Some(said) = self.preview(state) else {
            return line.child(buttons(vec![
                self.plain(
                    state,
                    kit,
                    "move",
                    &messages.gantt_move,
                    None,
                    |link, s, tx| {
                        link.begin(s, Part::Move, tx);
                    },
                ),
                self.plain(
                    state,
                    kit,
                    "start",
                    &messages.gantt_change_start,
                    None,
                    |link, s, tx| {
                        link.begin(s, Part::Start, tx);
                    },
                ),
                self.plain(
                    state,
                    kit,
                    "end",
                    &messages.gantt_change_end,
                    None,
                    |link, s, tx| {
                        link.begin(s, Part::End, tx);
                    },
                ),
            ]));
        };
        let said = small(said)
            .key(format!("{}/preview", state.key()))
            .color(kit.c.text_base)
            .min_w(0.0);
        if state.desk().grab.is_some() {
            // A drag has no buttons: nobody can press them.
            return line.child(said.grow(1.0));
        }
        let escape = self.clone();
        let all = buttons(self.steps_of(state, kit)).on_key(move |s: &mut S, event, tx| {
            event.key == rune::Key::Escape && escape.finish(s, false, tx)
        });
        if narrow {
            let both = col().gap(layout.space.related).grow(1.0).min_w(0.0);
            line.child(both.child(said).child(all))
        } else {
            line.child(all).child(said.grow(1.0))
        }
    }

    fn plain(
        &self,
        state: &T,
        kit: &Kit,
        name: &str,
        label: &str,
        strong: Option<bool>,
        press: Press<S, T>,
    ) -> El {
        let (link, key) = (self.clone(), format!("{}/edit/{name}", state.key()));
        let press = move |s: &mut S, tx: &mut Tx| press(&link, s, tx);
        button(kit, label, key, strong, true, press)
    }

    fn sign(
        &self,
        state: &T,
        kit: &Kit,
        name: &str,
        label: &str,
        icon: &'static Icon,
        press: Press<S, T>,
    ) -> El {
        let (link, key) = (self.clone(), format!("{}/edit/{name}", state.key()));
        let press = move |s: &mut S, tx: &mut Tx| press(&link, s, tx);
        sign_button(kit, icon, label, key, true, press)
    }

    /// The buttons of an action that is being done with keys or buttons.
    fn steps_of(&self, state: &T, kit: &Kit) -> Vec<El> {
        let messages = &self.messages;
        let mut all = vec![
            self.sign(
                state,
                kit,
                "less",
                &messages.gantt_earlier,
                &glyphs::CHEVRON_LEFT,
                |link, s, tx| {
                    let [step, _] = (link.get)(s).steps();
                    link.step(s, -step, tx);
                },
            ),
            self.sign(
                state,
                kit,
                "more",
                &messages.gantt_later,
                &glyphs::CHEVRON_RIGHT,
                |link, s, tx| {
                    let [step, _] = (link.get)(s).steps();
                    link.step(s, step, tx);
                },
            ),
        ];
        let moves = state.desk().shift.as_ref().map(|shift| shift.part) == Some(Part::Move);
        if moves && self.lanes(state) {
            all.push(self.sign(
                state,
                kit,
                "up",
                &self.edit.lane_before,
                &glyphs::CHEVRON_UP,
                |link, s, tx| link.change_lane(s, -1, tx),
            ));
            all.push(self.sign(
                state,
                kit,
                "down",
                &self.edit.lane_after,
                &glyphs::CHEVRON_DOWN,
                |link, s, tx| link.change_lane(s, 1, tx),
            ));
        }
        all.push(self.plain(
            state,
            kit,
            "apply",
            &messages.gantt_apply,
            Some(true),
            |link, s, tx| {
                link.finish(s, true, tx);
            },
        ));
        all.push(self.plain(
            state,
            kit,
            "cancel",
            &messages.gantt_cancel,
            None,
            |link, s, tx| {
                link.finish(s, false, tx);
            },
        ));
        all
    }

    /// Why a change was not made, until it is dismissed.
    fn notice(&self, state: &T, kit: &Kit) -> Option<El> {
        let said = effort::brief(self.told(state)?);
        let layout = measures(kit);
        let dismiss = self.clone();
        let dismiss = button(
            kit,
            &self.messages.gantt_dismiss,
            format!("{}/notice/dismiss", state.key()),
            None,
            true,
            move |s: &mut S, tx| {
                let state = (dismiss.get_mut)(s);
                state.desk_mut().notice = None;
                tx.focus(format!("{}/grid", state.key()), false);
            },
        );
        let line = text(said.clone())
            .font(caption(kit))
            .color(kit.c.danger.fg)
            .wrap()
            .grow(1.0)
            .min_w(0.0)
            .a11y_hidden();
        let message = row()
            .key(format!("{}/notice", state.key()))
            .role("alert")
            .label(said)
            .grow(1.0)
            .min_w(0.0)
            .child(line);
        let all = row().self_stretch().items_center();
        Some(all.gap(layout.space.related).child(message).child(dismiss))
    }
}

type Press<S, T> = fn(&Link<S, T, <T as Moves>::Event>, &mut S, &mut Tx);
