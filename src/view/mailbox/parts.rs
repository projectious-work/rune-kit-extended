//! Signs, texts and times that the parts of a mailbox share.

use std::borrow::Cow;

use rune::{El, Icon, Tx, icon, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};

use crate::model::base::unseen::{is_unseen, revealed_name};
use crate::model::base::{effort, effort::brief};
use crate::model::mailbox::{
    MAX_ADDRESS, MailAddress, MailColleague, MailLabel, MailLabelTone, MailList,
};
use crate::model::time::{Date, Instant};
use crate::view::messages::{MailMessages, Written, fill};
use crate::view::tokens::{Readable, caption, measures};

/// A paper clip: files go with the message.
pub(super) static CLIP: Icon = Icon {
    name: "mail-clip",
    view: 16.0,
    body: r#"<path d="M12.6 7.4L7.7 12.3A3 3 0 0 1 3.5 8.1L8.6 3A2 2 0 0 1 11.4 5.8L6.6 10.6A0.9 0.9 0 0 1 5.3 9.3L9.6 5" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// A flag, and the same filled.
pub(super) static FLAG: Icon = Icon {
    name: "mail-flag",
    view: 16.0,
    body: r#"<path d="M4 14V2.8H12.5L10.6 5.9L12.5 9H4" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};
pub(super) static FLAGGED: Icon = Icon {
    name: "mail-flagged",
    view: 16.0,
    body: r#"<path d="M4 14V2.8H12.5L10.6 5.9L12.5 9H4Z" fill="currentColor" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

/// A bin: throw it away.
pub(super) static TRASH: Icon = Icon {
    name: "mail-trash",
    view: 16.0,
    body: r#"<path d="M2.8 4.3H13.2M6 4.3V2.6H10V4.3M4.2 4.3L4.8 13.4H11.2L11.8 4.3M6.8 6.8V11M9.2 6.8V11" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// A pen: someone writes.
pub(super) static PEN: Icon = Icon {
    name: "mail-pen",
    view: 16.0,
    body: r#"<path d="M3 13L3.6 10.2L10.8 3L13 5.2L5.8 12.4ZM9.4 4.4L11.6 6.6" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round" fill="none"/>"#,
};

/// An envelope, closed and open.
pub(super) static UNREAD: Icon = Icon {
    name: "mail-unread",
    view: 16.0,
    body: r#"<path d="M2 4H14V12.5H2ZM2.3 4.4L8 9L13.7 4.4" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" fill="none"/>"#,
};
pub(super) static READ: Icon = Icon {
    name: "mail-read",
    view: 16.0,
    body: r#"<path d="M2 6.5L8 2.5L14 6.5V13.5H2ZM2.3 6.9L8 10.7L13.7 6.9" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" fill="none"/>"#,
};

/// The most letters of one line of a stranger that are looked at. No line shows more of them.
const LETTERS: usize = 300;

/// The start of a text, without reading all of it.
fn start(words: &str) -> &str {
    let words = words.trim_start();
    words
        .char_indices()
        .nth(LETTERS)
        .map_or(words, |(end, _)| &words[..end])
}

/// A name or subject of a stranger on one line, with a sign for each character that hides something.
pub(super) fn named(words: &str) -> String {
    let first = start(words);
    let mut shown = revealed_name(&first.replace(['\n', '\r', '\t'], " ")).into_owned();
    if first.len() < words.trim().len() {
        shown.push('…');
    }
    effort::name(shown.trim()).into_owned()
}

/// The most letters of an address on one line.
const ADDRESS: usize = 100;

/// An address of a stranger on one line. A long one loses its middle, never its end, where the name
/// stands that only its owner can have.
pub(super) fn address(words: &str) -> String {
    let words = revealed_name(words.trim()).replace(['\n', '\r', '\t'], " ");
    let letters = words.chars().count();
    let whole = |part: &str| matches!(effort::name(part), Cow::Borrowed(_));
    if letters <= ADDRESS && whole(&words) {
        return words;
    }
    let half = ADDRESS.min(letters) / 2;
    let front: String = words.chars().take(half).collect();
    let end = |count: usize| words.chars().skip(letters - count).collect::<String>();
    // Marks that take long to draw leave room for fewer letters.
    let ends = [half, half / 2, half / 4].into_iter().map(end);
    let back = ends.into_iter().find(|part| whole(part));
    let back = back.unwrap_or_else(|| end((half / 8).max(1)));
    format!(
        "{}…{}",
        effort::name(&front).trim_end_matches('…'),
        effort::name(&back)
    )
}

/// The same with every letter, for the place where the user learns who it is. Only one that is longer
/// than an address can be, or takes long to draw, loses its middle.
pub(super) fn address_whole(words: &str) -> String {
    let words = words.trim();
    // These letters take no time to draw.
    if words.len() <= MAX_ADDRESS && words.bytes().all(|b| b.is_ascii_graphic()) {
        return words.to_owned();
    }
    let whole = named(words);
    if words.len() > MAX_ADDRESS || whole.ends_with('…') {
        address(words)
    } else {
        whole
    }
}

/// A line that ends early where it has no room. One with an address loses its middle instead.
pub(super) fn with_end(words: &str, style: impl Fn(String) -> El) -> El {
    let line = style(words.to_owned()).single_line().min_w(0.0).shrink();
    if words.contains('@') {
        line.truncate_middle()
    } else {
        line.truncate()
    }
}

/// How a text begins. Senders fill up what a list shows with characters that nobody sees; they are
/// left out.
pub(super) fn preview(words: &str) -> String {
    let words = start(words);
    let mut out = String::with_capacity(words.len());
    for c in words.chars() {
        if c.is_whitespace() {
            if !out.ends_with(' ') && !out.is_empty() {
                out.push(' ');
            }
        } else if !is_unseen(c) {
            out.push(c);
        }
    }
    out
}

/// A reason of the host on one line.
pub(super) fn said(words: &str) -> String {
    brief(named(words))
}

/// How a message names someone: by the address where the name pretends to be another one.
pub(super) fn who(messages: &MailMessages, who: &MailAddress) -> String {
    let name = if who.is_misleading() || who.name().trim().is_empty() {
        address(who.address())
    } else {
        named(who.name())
    };
    if name.is_empty() {
        messages.no_sender.clone()
    } else {
        name
    }
}

pub(super) fn subject(messages: &MailMessages, subject: &str) -> String {
    let shown = named(subject);
    if shown.is_empty() {
        messages.no_subject.clone()
    } else {
        shown
    }
}

/// The days and times of a mailbox.
#[derive(Clone)]
pub(super) struct Times {
    written: Written,
    today: Option<i64>,
}

impl Times {
    pub(super) fn of(kit: &Kit, list: &MailList, now: Option<Instant>) -> Times {
        Times {
            written: Written::of(kit),
            today: now.map(|now| list.day(now)),
        }
    }

    pub(super) fn day(&self, messages: &MailMessages, day: i64) -> String {
        match self.today {
            Some(today) if today == day => return messages.today.clone(),
            Some(today) if today - 1 == day => return messages.yesterday.clone(),
            _ => {}
        }
        let Some(date) = Date::from_day_number(day) else {
            return String::new();
        };
        let part = |n: i8| u8::try_from(n).unwrap_or(1);
        let (month, number) = (part(date.month()), part(date.day()));
        self.written.day(date.year().into(), month, number)
    }

    pub(super) fn time(messages: &MailMessages, list: &MailList, at: Instant) -> String {
        let minutes = list.minutes(at);
        let (hour, minute) = (minutes / 60, format!("{:02}", minutes % 60));
        let parts = [("hour", &*hour.to_string()), ("minute", &*minute)];
        fill(&messages.time, &parts)
    }

    pub(super) fn whole(&self, messages: &MailMessages, list: &MailList, at: Instant) -> String {
        let (day, time) = (
            self.day(messages, list.day(at)),
            Times::time(messages, list, at),
        );
        format!("{day}, {time}")
    }
}

/// Small quiet text.
pub(super) fn quiet(kit: &Kit, words: impl Into<String>) -> El {
    text(words.into())
        .readable(kit)
        .font(caption(kit))
        .color(kit.c.text_muted)
}

pub(super) fn sign(kit: &Kit, glyph: &'static Icon) -> El {
    icon(glyph, measures(kit).icon.small)
        .color(kit.c.icon_muted)
        .a11y_hidden()
}

/// A small button with words.
pub(super) fn word_button<S: 'static>(
    kit: &Kit,
    key: String,
    label: impl Into<String>,
    variant: ButtonVariant,
    press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    Button::new(label)
        .variant(variant)
        .control_size(ControlSize::Small)
        .press_on_return(true)
        .on_press(press)
        .build(kit)
        .min_h(measures(kit).target)
        .key(key)
}

/// A label with its color. The words alone say what it means.
pub(super) fn label(kit: &Kit, label: &MailLabel, name: String) -> El {
    let (layout, c) = (measures(kit), &kit.c);
    let (ground, ink) = match label.tone {
        MailLabelTone::Neutral => (c.layer_02, c.text_base),
        MailLabelTone::Info => (c.info.bg, c.info.fg),
        MailLabelTone::Success => (c.success.bg, c.success.fg),
        MailLabelTone::Warning => (c.warning.bg, c.warning.fg),
        MailLabelTone::Danger => (c.danger.bg, c.danger.fg),
    };
    let style = caption(kit);
    row()
        .h(style.line_height + layout.space.hairline)
        .max_w(layout.size.row * LABEL)
        .items_center()
        .px(layout.space.control)
        .radius(layout.shape.small)
        .fill(ground)
        .child(
            text(name)
                .readable(kit)
                .font(style)
                .color(ink)
                .single_line()
                .truncate()
                .min_w(0.0)
                .shrink(),
        )
}

/// The widest label, in rows.
const LABEL: f32 = 3.5;

/// What someone else does with a message, in words.
pub(super) fn doing(messages: &MailMessages, who: &MailColleague) -> String {
    let words = if who.answers {
        &messages.answering
    } else {
        &messages.reading
    };
    fill(words, &[("name", &named(&who.name))])
}
