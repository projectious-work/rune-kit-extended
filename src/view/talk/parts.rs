//! Pieces that the messages, the lists and the questions share.

use rune::{El, Icon, Link as Place, Span, TxHandler, icon, rich, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit};

use super::act::{Picture, Press, Pressed};
use crate::model::base::effort::{Room, brief, name as short, thinned_name};
use crate::model::base::unseen::revealed_name;
use crate::model::base::{Id, Person};
use crate::model::talk::{Piece, TalkText, day};
use crate::model::time::{Date, Instant, Zone};
use crate::view::messages::{TalkMessages, Written, fill};
use crate::view::patterns::people::disc;
use crate::view::tokens::{Readable, caption, measures};

const DAY: i64 = 24 * 60 * 60_000;
const MINUTE: i64 = 60_000;

/// Small quiet text.
pub(super) fn quiet(kit: &Kit, words: impl Into<String>) -> El {
    text(words.into())
        .readable(kit)
        .font(caption(kit))
        .color(kit.c.text_muted)
}

/// A name or another short text of a stranger on one line.
pub(super) fn named(words: &str, thin: bool) -> String {
    let words = revealed_name(words.trim());
    let words = short(&words);
    if thin {
        thinned_name(&words)
    } else {
        words.into_owned()
    }
}

/// The beginning of a longer text of a stranger.
pub(super) fn start(words: &str, thin: bool) -> String {
    let words = brief(revealed_name(words.trim()).replace('\n', " "));
    if thin { thinned_name(&words) } else { words }
}

/// The picture of a person from the host, or their letters on their color.
pub(super) fn portrait(kit: &Kit, person: &Person, size: f32, picture: Option<&Picture>) -> El {
    let own = picture.and_then(|picture| picture(person, size));
    let own = own.map(|own| {
        row()
            .size(size, size)
            .radius(size / 2.0)
            .clip_rounded(size / 2.0)
            .a11y_hidden()
            .child(own)
    });
    own.unwrap_or_else(|| disc(kit, person, size))
}

/// How days and times are written.
pub(super) struct Clock<'a> {
    pub(super) zone: &'a Zone,
    pub(super) now: Instant,
    pub(super) messages: &'a TalkMessages,
    pub(super) written: Written,
}

impl Clock<'_> {
    /// The name of a day, counted from 1970-01-01.
    pub(super) fn day(&self, number: i64) -> String {
        match day(self.zone, self.now) - number {
            0 => return self.messages.today.clone(),
            1 => return self.messages.yesterday.clone(),
            _ => {}
        }
        let Some(date) = Date::from_day_number(number) else {
            return String::new();
        };
        let part = |part: i8| u8::try_from(part).unwrap_or(1);
        let (month, day) = (part(date.month()), part(date.day()));
        self.written.day(i32::from(date.year()), month, day)
    }

    /// The time of day.
    pub(super) fn time(&self, at: Instant) -> String {
        let minutes = self.zone.wall_millis(at).rem_euclid(DAY) / MINUTE;
        let (hour, minute) = ((minutes / 60).to_string(), format!("{:02}", minutes % 60));
        fill(&self.messages.time, &[("hour", &hour), ("minute", &minute)])
    }

    /// The time of today, or the day and the time.
    pub(super) fn when(&self, at: Instant) -> String {
        let (number, time) = (day(self.zone, at), self.time(at));
        if number == day(self.zone, self.now) {
            return time;
        }
        let parts = [("day", self.day(number)), ("time", time)];
        let parts = parts
            .each_ref()
            .map(|(name, value)| (*name, value.as_str()));
        fill(&self.messages.day_time, &parts)
    }

    /// The time of today, or only the day.
    pub(super) fn short(&self, at: Instant) -> String {
        let number = day(self.zone, at);
        if number == day(self.zone, self.now) {
            self.time(at)
        } else {
            self.day(number)
        }
    }
}

/// How the words of a message are drawn and what happens when a part of them is pressed.
pub(super) struct Words<'a, S> {
    pub(super) kit: &'a Kit,
    pub(super) room: &'a Room,
    /// The user, whose own mentions stand out.
    pub(super) me: &'a Id,
    pub(super) press: Option<Press<S>>,
}

impl<S: 'static> Words<'_, S> {
    fn line(&self, words: El) -> El {
        words
            .readable(self.kit)
            .font(self.kit.ty.ui)
            .color(self.kit.c.text_base)
            .wrap_anywhere()
            .self_stretch()
            .min_w(0.0)
    }

    /// All words of a message. One long paragraph could stop the window, so it comes in pieces then,
    /// and nothing in it can be pressed. `thin` are the words of a message that is too much with
    /// the others.
    pub(super) fn draw(&self, words: &TalkText, thin: Option<&str>) -> Vec<El> {
        if let Some(thin) = thin {
            let thin = revealed_name(thin);
            let pieces = self.room.whole(&thin).into_iter();
            return pieces.map(|p| self.line(text(p.to_owned()))).collect();
        }
        let (mut shown, mut spans, mut places) = (String::new(), Vec::new(), Vec::new());
        let mut targets = Vec::new();
        let c = &self.kit.c;
        for (range, piece) in words.pieces() {
            let part = words.text.get(range).unwrap_or_default();
            let start = shown.len();
            shown.push_str(&revealed_name(part));
            let end = shown.len();
            let span = Span::new(start, end).color(c.text_accent);
            let pressed = match piece {
                Piece::Words => continue,
                Piece::Address => {
                    spans.push(span.underline(c.text_accent));
                    Target::Address(part.to_owned())
                }
                Piece::Mention(id) => {
                    let own = id == *self.me;
                    let span = span.weight(self.kit.ty.ui_medium.weight);
                    spans.push(if own { span.bg(c.info.bg, 2.0) } else { span });
                    Target::Mention(id)
                }
            };
            places.push(Place::new(start..end, targets.len().to_string()));
            targets.push(pressed);
        }
        let pieces = self.room.whole(&shown);
        if pieces.len() > 1 {
            let pieces = pieces.into_iter();
            return pieces.map(|p| self.line(text(p.to_owned()))).collect();
        }
        let mut words = self.line(rich(shown, spans));
        if let Some(press) = self.press.clone().filter(|_| !targets.is_empty()) {
            for place in places {
                words = words.link(place);
            }
            // Nothing opens by itself: the host gets the address and shows or asks first.
            words = words.link_menu(false).on_link(move |s: &mut S, at, tx| {
                let target = at.parse().ok().and_then(|at: usize| targets.get(at));
                match target {
                    Some(Target::Address(address)) => {
                        press(s, Pressed::Address(address.clone()), tx);
                    }
                    Some(Target::Mention(id)) => press(s, Pressed::Mention(id.clone()), tx),
                    None => {}
                }
            });
        }
        vec![words]
    }
}

enum Target {
    Address(String),
    Mention(Id),
}

/// A small button with words.
pub(super) fn word_button(
    kit: &Kit,
    key: String,
    label: impl Into<String>,
    variant: ButtonVariant,
    press: TxHandler,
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

/// A small button with a sign. `press` is none for the trigger of a menu, which gets its own.
pub(super) fn sign_button(
    kit: &Kit,
    key: String,
    (sign, name): (&'static Icon, String),
    press: Option<TxHandler>,
) -> El {
    let target = measures(kit).target;
    let button = IconButton::new(sign)
        .variant(IconButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .press_on_return(true)
        .help(name.clone());
    let button = match press {
        Some(press) => button.on_press(press),
        None => button,
    };
    button
        .build(kit)
        .min_h(target)
        .min_w(target)
        .label(name)
        .key(key)
}

/// A sign with a word behind it, small and quiet.
pub(super) fn signed(kit: &Kit, sign: &'static Icon, words: &str) -> El {
    let layout = measures(kit);
    row()
        .items_center()
        .gap(layout.space.control)
        .child(icon(sign, layout.icon.small).color(kit.c.icon_muted))
        .child(quiet(kit, words))
}

/// Several names as one text, and how many more there are.
pub(super) fn joined_names<'a>(
    names: impl Iterator<Item = &'a str>,
    count: usize,
    messages: &TalkMessages,
) -> String {
    const SHOWN: usize = 8;
    let names: Vec<String> = names.take(SHOWN).map(|name| named(name, false)).collect();
    let more = count.saturating_sub(names.len());
    let names = names.join(", ");
    if more == 0 {
        return names;
    }
    fill(
        &messages.and_more,
        &[("names", &names), ("count", &more.to_string())],
    )
}
