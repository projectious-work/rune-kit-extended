//! What an agent did on the way to its answer.

use crate::view::tokens::Readable;
use rune::{Color, El, Icon, Tx, TxHandler, col, icon, row, text};
use rune_kit::{Kit, glyphs};

use super::conversation::Link;
use super::message::{Message, Step, StepState};
use super::parts::{named, part, quiet};
use crate::model::base::effort::Room;
use crate::view::messages::{AssistantMessages, fill};
use crate::view::tokens::measures;

/// The sign of a state. The word stands beside it, so that neither is alone.
fn look(kit: &Kit, state: StepState) -> (&'static Icon, Color) {
    let c = &kit.c;
    match state {
        StepState::Running => (&glyphs::CLOCK, c.icon_accent),
        StepState::Done => (&glyphs::CIRCLE_CHECK, c.success.icon),
        StepState::Failed => (&glyphs::CIRCLE_X, c.danger.icon),
        StepState::Rejected => (&glyphs::LOCK, c.icon_muted),
        StepState::Skipped => (&glyphs::MINUS, c.icon_muted),
    }
}

fn name(messages: &AssistantMessages, state: StepState) -> &str {
    match state {
        StepState::Running => &messages.step_running,
        StepState::Done => &messages.step_done,
        StepState::Failed => &messages.step_failed,
        StepState::Rejected => &messages.step_rejected,
        StepState::Skipped => &messages.step_skipped,
    }
}

fn line(
    (kit, room): (&Kit, &Room),
    messages: &AssistantMessages,
    message: &Message,
    step: &Step,
) -> El {
    let layout = measures(kit);
    let (glyph, color) = look(kit, step.state);
    let state = name(messages, step.state);
    let title = named(message, &step.title);
    let head = row()
        .self_stretch()
        .min_w(0.0)
        .items_baseline()
        .gap(layout.space.related)
        .child(
            text(title.clone())
                .readable(kit)
                .font(kit.ty.ui)
                .color(kit.c.text_base)
                .wrap()
                .min_w(0.0)
                .shrink(),
        )
        .child(quiet(kit, state));
    let mut words = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(layout.space.hairline)
        .child(head);
    if !step.detail.is_empty() {
        let detail = part(kit, room, message, &step.detail).into_iter();
        words = words.children(detail.map(|part| part.color(kit.c.text_muted)));
    }
    row()
        .role("listitem")
        .label(format!("{title}, {state}"))
        .self_stretch()
        .items_start()
        .gap(layout.space.related)
        .child(icon(glyph, layout.icon.regular).color(color))
        .child(words)
}

/// The steps: a line that says how many, and all of them after a press. While one runs, the line
/// names it. A failed step is counted in the line, so that it is not missed.
pub(super) fn steps<S: 'static>(
    link: &Link<S>,
    message: &Message,
    (kit, room): (&Kit, &Room),
    messages: &AssistantMessages,
) -> Option<El> {
    if message.steps.is_empty() {
        return None;
    }
    let layout = measures(kit);
    let key = format!("{}/steps", message.text_key());
    let open = message.steps_open;
    let running = message
        .steps
        .iter()
        .rfind(|step| step.state == StepState::Running);
    let failed = message.steps.iter();
    let failed = failed
        .filter(|step| step.state == StepState::Failed)
        .count();
    let count = message.steps.len().to_string();
    let mut said = fill(&messages.steps, &[("count", &count)]);
    if failed > 0 {
        let failed = failed.to_string();
        let failed = fill(&messages.steps_failed, &[("count", &failed)]);
        said = format!("{said}, {failed}");
    }
    if let Some(step) = running {
        said = format!("{said}, {}", named(message, &step.title));
    }
    let turn: &'static Icon = if open {
        &glyphs::CHEVRON_DOWN
    } else {
        &glyphs::CHEVRON_RIGHT
    };
    let (link, id) = (link.clone(), message.id.clone());
    let head = row()
        .key(key.clone())
        .role("button")
        .label(said.clone())
        .expanded(open)
        .focusable(true)
        .items_center()
        .self_start()
        .max_w_full()
        .min_h(layout.target.max(layout.size.row))
        .gap(layout.space.control)
        .pr(layout.space.related)
        .radius(layout.shape.control)
        .hover(kit.c.hover)
        .on_press(TxHandler::new(move |s: &mut S, _: &mut Tx| {
            if let Some(message) = (link.get_mut)(s).find_mut(&id) {
                message.steps_open = !message.steps_open;
            }
        }))
        .press_on_return()
        .child(icon(turn, layout.icon.regular).color(kit.c.icon_muted))
        .child(quiet(kit, said).single_line().min_w(0.0).shrink());
    let list = open.then(|| {
        let lines = message
            .steps
            .iter()
            .map(|step| line((kit, room), messages, message, step));
        col()
            .key(format!("{key}/list"))
            .role("list")
            .self_stretch()
            .gap(layout.space.group)
            .padding(layout.space.group)
            .radius(layout.shape.panel)
            .fill(kit.c.bg_base)
            .border(layout.shape.line, kit.c.border_base)
            .children(lines.collect::<Vec<_>>())
    });
    Some(
        col()
            .self_stretch()
            .gap(layout.space.related)
            .child(head)
            .children(list),
    )
}
