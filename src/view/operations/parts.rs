//! Signs and controls that the views of this module share.

use rune::{Color, El, Icon, Tx, icon, text};
use rune_kit::{
    Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, TextInput, glyphs,
};

use super::resource::{ResourceStatus, UsageLevel};
use crate::model::base::effort::bounded;
use crate::model::log::{LETTERS, LogLevel};
use crate::view::messages::OperationsMessages;
use crate::view::tokens::{caption, measures};

/// The sign and the color of a level. The word stands beside it, so that neither is alone.
pub(super) fn level_look(kit: &Kit, level: LogLevel) -> (&'static Icon, Color, Color) {
    let c = &kit.c;
    match level {
        LogLevel::Trace | LogLevel::Debug => (&glyphs::DASH, c.icon_muted, c.text_muted),
        LogLevel::Info => (&glyphs::INFO, c.icon_muted, c.text_muted),
        LogLevel::Warning => (&glyphs::WARNING, c.warning.icon, c.text_base),
        LogLevel::Error => (&glyphs::CIRCLE_X, c.danger.icon, c.text_base),
    }
}

pub(super) fn level_name(messages: &OperationsMessages, level: LogLevel) -> &str {
    match level {
        LogLevel::Trace => &messages.level_trace,
        LogLevel::Debug => &messages.level_debug,
        LogLevel::Info => &messages.level_info,
        LogLevel::Warning => &messages.level_warning,
        LogLevel::Error => &messages.level_error,
    }
}

/// The sign of a state. Each state has another one, so that the color only supports it.
pub(super) fn status_sign(kit: &Kit, status: ResourceStatus) -> El {
    let c = &kit.c;
    let (glyph, color): (&'static Icon, Color) = match status {
        ResourceStatus::Healthy => (&glyphs::CIRCLE_CHECK, c.success.icon),
        ResourceStatus::Degraded => (&glyphs::WARNING, c.warning.icon),
        ResourceStatus::Failed => (&glyphs::CIRCLE_X, c.danger.icon),
        ResourceStatus::Changing => (&glyphs::CLOCK, c.icon_accent),
        ResourceStatus::Stopped => (&glyphs::MINUS, c.icon_muted),
        ResourceStatus::Unknown => (&glyphs::INFO, c.icon_muted),
    };
    icon(glyph, measures(kit).icon.regular).color(color)
}

pub(super) fn status_name(messages: &OperationsMessages, status: ResourceStatus) -> &str {
    match status {
        ResourceStatus::Healthy => &messages.state_healthy,
        ResourceStatus::Degraded => &messages.state_degraded,
        ResourceStatus::Failed => &messages.state_failed,
        ResourceStatus::Changing => &messages.state_changing,
        ResourceStatus::Stopped => &messages.state_stopped,
        ResourceStatus::Unknown => &messages.state_unknown,
    }
}

/// The color of the bar of a use. The usual one is quiet: an accent can be close to the red of what is
/// critical, and a color says that something needs a look.
pub(super) fn usage_color(kit: &Kit, level: UsageLevel) -> Color {
    match level {
        UsageLevel::Usual => kit.c.icon_muted,
        UsageLevel::High => kit.c.warning.icon,
        UsageLevel::Critical => kit.c.danger.icon,
    }
}

/// The most letters of a word or line on a card.
const BRIEF: usize = 200;

/// The start of a text for one line of a card, with a sign if it goes on.
pub(super) fn brief(mut words: String) -> String {
    if let Some((end, _)) = words.char_indices().nth(BRIEF) {
        words.truncate(end);
        words.push('…');
    }
    bounded(words)
}

/// Small quiet text.
pub(super) fn quiet(kit: &Kit, words: impl Into<String>) -> El {
    text(words.into())
        .font(caption(kit))
        .color(kit.c.text_muted)
}

/// A small button with words.
pub(super) fn word_button<S: 'static>(
    kit: &Kit,
    key: String,
    label: impl Into<String>,
    press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    Button::new(brief(label.into()))
        .variant(ButtonVariant::Neutral)
        .control_size(ControlSize::Small)
        .press_on_return(true)
        .on_press(press)
        .build(kit)
        .min_h(measures(kit).target)
        .key(key)
}

/// A small button with a sign. Its name shows when the pointer rests on it.
pub(super) fn sign_button<S: 'static>(
    kit: &Kit,
    key: String,
    glyph: &'static Icon,
    name: &str,
    enabled: bool,
    press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let target = measures(kit).target;
    IconButton::new(glyph)
        .variant(IconButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .help(name)
        .press_on_return(true)
        .disabled(!enabled)
        .on_press(press)
        .build(kit)
        .min_h(target)
        .min_w(target)
        .label(name.to_owned())
        .key(key)
}

/// The width of a search field, in rows.
const SEARCH: f32 = 8.0;

/// How wide a search field is: all of a compact view.
pub(super) fn search_width(kit: &Kit, compact: bool) -> Option<f32> {
    (!compact).then(|| measures(kit).size.row * SEARCH)
}

/// A search field that tells its change.
pub(super) fn search<S: 'static>(
    kit: &Kit,
    key: String,
    (query, compact): (&rune::TextEdit, bool),
    name: &str,
    edit: impl for<'a> Fn(&'a mut S) -> &'a mut rune::TextEdit + Copy + 'static,
    typed: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let field = TextInput::new(query)
        .label(name.to_owned())
        .placeholder(name.to_owned())
        .width(search_width(kit, compact))
        .on_edit(edit)
        .on_change(move |s: &mut S, tx: &mut Tx| {
            // More letters are not searched for, and a pasted book could stop the window.
            let field = edit(s);
            if let Some((end, _)) = field.text.char_indices().nth(LETTERS) {
                let start = field.text[..end].to_owned();
                field.replace_text(start);
                field.set_selection(end, end);
            }
            typed(s, tx);
        })
        .build(kit)
        .min_h(measures(kit).target)
        .key(key);
    if compact { field.w_full() } else { field }
}
