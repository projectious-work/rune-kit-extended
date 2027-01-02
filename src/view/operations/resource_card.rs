//! One resource of the catalog.

use crate::view::tokens::Readable;
use rune::{El, col, row, text};
use rune_kit::{Kit, Progress};

use super::parts::{brief, quiet, status_name, status_sign, usage_color};
use super::resource::{Resource, Usage, UsageLevel};
use crate::model::base::effort::RowTexts;
use crate::view::messages::{OperationsMessages, fill};
use crate::view::tokens::{caption, measures};

/// The most figures of a card.
pub(super) const FIGURES: usize = 3;

/// The width of a card, in rows.
const WIDTH: f32 = 8.0;

/// The words of a use: its value, and how close it is to its limit.
fn usage_words(messages: &OperationsMessages, usage: &Usage) -> String {
    let value = match usage.level() {
        None => messages.usage_unknown.clone(),
        Some(UsageLevel::Usual) => usage.value.clone(),
        Some(UsageLevel::High) => format!("{}, {}", usage.value, messages.usage_high),
        Some(UsageLevel::Critical) => format!("{}, {}", usage.value, messages.usage_critical),
    };
    brief(value)
}

/// What a screen reader says for a resource.
pub(super) fn resource_name(messages: &OperationsMessages, resource: &Resource) -> String {
    let status = status_name(messages, resource.status);
    let parts = [
        &resource.name,
        &resource.kind,
        &resource.place,
        status,
        &resource.note,
    ];
    let mut parts: Vec<_> = parts
        .into_iter()
        .filter(|part| !part.is_empty())
        .map(|part| brief(part.to_owned()))
        .collect();
    parts.extend(resource.usage.iter().take(FIGURES).map(|usage| {
        let words = usage_words(messages, usage);
        fill(
            &messages.usage,
            &[("label", &brief(usage.label.clone())), ("value", &words)],
        )
    }));
    parts.join(", ")
}

/// The width and the height of every card, with room for so many figures. They are alike, so that a
/// long catalog scrolls evenly.
pub(super) fn card_size(kit: &Kit, figures: usize) -> (f32, f32) {
    let layout = measures(kit);
    let small = caption(kit).line_height;
    let title = kit.ty.ui_medium.line_height.max(layout.icon.regular);
    let figure = small + layout.space.hairline + layout.space.control + layout.space.related;
    // The name, the kind, the state with its reason, and the figures.
    let state = small.max(layout.icon.regular);
    let words = title + 2.0 * small + state + 3.0 * layout.space.control;
    // The first figure stands further away from the words than the others from each other.
    let far = layout.space.group - layout.space.related;
    let figures = (0..figures.min(FIGURES)).fold(0.0, |sum, at| {
        sum + figure + if at == 0 { far } else { 0.0 }
    });
    let edge = 2.0 * (layout.space.group + layout.shape.line);
    (layout.size.row * WIDTH, (words + figures + edge).ceil())
}

fn figure(kit: &Kit, messages: &OperationsMessages, usage: &Usage, texts: &mut RowTexts) -> El {
    let layout = measures(kit);
    let level = usage.level();
    let ink = match level {
        Some(UsageLevel::High | UsageLevel::Critical) => kit.c.text_base,
        _ => kit.c.text_muted,
    };
    let line = row()
        .self_stretch()
        .justify_between()
        .gap(layout.space.related)
        .child(quiet(kit, texts.next(&usage.label)).single_line())
        .child(
            quiet(kit, texts.next(&usage_words(messages, usage)))
                .color(ink)
                .single_line()
                .min_w(0.0)
                .shrink(),
        );
    // A use that is not known has an empty track, not one that moves.
    #[allow(clippy::cast_possible_truncation, reason = "a share of a bar")]
    let share = usage.drawn().unwrap_or(0.0) as f32;
    let bar = Progress::new(Some(share))
        .height(layout.space.control)
        .color(usage_color(kit, level.unwrap_or(UsageLevel::Usual)))
        .build(kit)
        .self_stretch();
    col()
        .self_stretch()
        .gap(layout.space.hairline)
        .child(line)
        .child(bar)
}

/// The card without what makes it react.
pub(super) fn card(
    kit: &Kit,
    messages: &OperationsMessages,
    resource: &Resource,
    (height, chosen): (f32, bool),
) -> El {
    let layout = measures(kit);
    let mut texts = RowTexts::new();
    let title = texts.next(&resource.name).into_owned();
    let mut line = |words: &str| {
        quiet(kit, texts.next(words))
            .single_line()
            .self_stretch()
            .min_w(0.0)
    };
    let of = [resource.kind.as_str(), resource.place.as_str()];
    let of: Vec<_> = of.into_iter().filter(|part| !part.is_empty()).collect();
    let title = text(title)
        .readable(kit)
        .font(kit.ty.ui_medium)
        .color(kit.c.text_base)
        .single_line()
        .self_stretch();
    let status = row()
        .self_stretch()
        .items_center()
        .gap(layout.space.related)
        .child(status_sign(kit, resource.status))
        .child(
            quiet(kit, status_name(messages, resource.status))
                .color(kit.c.text_base)
                .single_line(),
        );
    let head = col()
        .self_stretch()
        .gap(layout.space.control)
        .child(title)
        .child(line(&of.join(" · ")))
        .child(status)
        .child(line(&resource.note));
    let figures = resource.usage.iter().take(FIGURES);
    let figures = figures.map(|usage| figure(kit, messages, usage, &mut texts));
    let figures = figures.collect::<Vec<_>>();
    let figures = (!figures.is_empty()).then(|| {
        col()
            .self_stretch()
            .gap(layout.space.related)
            .children(figures)
    });
    let mut card = col()
        .w_full()
        .h(height)
        .gap(layout.space.group)
        .padding(layout.space.group)
        .radius(layout.shape.panel)
        .fill(kit.c.bg_base)
        .border(layout.shape.line, kit.c.border_base)
        .child(head)
        .children(figures);
    if chosen {
        card = card
            .fill(kit.c.hover)
            .border(layout.shape.line, kit.c.icon_accent);
    }
    card.role("option")
        .label(resource_name(messages, resource))
        .focus_selected(chosen)
}
