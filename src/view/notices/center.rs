//! `NoticeCenter`: the messages by day, the newest first.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, Icon, ScrollSpec, TextStyle, Tx, col, el, icon, row, text};
use rune_kit::{
    Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, SegmentedControl,
    glyphs,
};

use super::Report;
use super::clock::NoticeClock;
use super::notice::{MAX_SHOWN, Notice, NoticeLevel};
use crate::model::base::Id;
use crate::model::base::effort::{Room, name};
use crate::model::base::unseen::revealed_name;
use crate::model::time::Instant;
use crate::view::messages::{NoticeMessages, fill};
use crate::view::patterns::StatePanel;
use crate::view::tokens::{Measures, caption, measures, segments, text_roles, whole_copy};

/// Which messages show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum NoticeFilter {
    /// All of them.
    #[default]
    All,
    /// Those that the user has not seen.
    Unread,
}

/// What the user asks for. The host does it; the center changes nothing itself.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NoticeEvent {
    /// The action of a message.
    Action(Id),
    /// A message counts as read, or as unread again.
    Read(Id, bool),
    /// All messages count as read.
    AllRead,
    /// A message is no longer wanted.
    Removed(Id),
    /// No message is wanted any more.
    Cleared,
    /// Other messages are to show.
    FilterChanged(NoticeFilter),
}

/// The messages of an application, which the user can read later. It fills the room that its
/// parent gives it, and its list scrolls.
#[must_use = "build gives the element"]
pub struct NoticeCenter<'a, S> {
    key: String,
    notices: &'a [Notice],
    clock: &'a NoticeClock,
    filter: NoticeFilter,
    report: Report<S, NoticeEvent>,
}

impl<'a, S: 'static> NoticeCenter<'a, S> {
    /// The center with these messages in any order, at the time of `clock`.
    pub fn new(
        key: impl Into<String>,
        notices: &'a [Notice],
        clock: &'a NoticeClock,
    ) -> NoticeCenter<'a, S> {
        NoticeCenter {
            key: key.into(),
            notices,
            clock,
            filter: NoticeFilter::default(),
            report: Report(None),
        }
    }

    /// Which messages show, as the host keeps it.
    pub fn filter(mut self, filter: NoticeFilter) -> NoticeCenter<'a, S> {
        self.filter = filter;
        self
    }

    /// Reports what the user asks for.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, NoticeEvent, &mut Tx) + 'static,
    ) -> NoticeCenter<'a, S> {
        self.report = Report(Some(Rc::new(f)));
        self
    }

    /// The messages that show, the newest first, and how many there are with the filter.
    fn shown(&self) -> (Vec<&'a Notice>, usize) {
        let wanted = |n: &&Notice| self.filter == NoticeFilter::All || !n.read;
        let mut all: Vec<&Notice> = self.notices.iter().filter(wanted).collect();
        all.sort_by_key(|n| std::cmp::Reverse(n.at));
        let count = all.len();
        all.truncate(MAX_SHOWN);
        (all, count)
    }

    /// The element.
    pub fn build(self, kit: &Kit) -> El {
        let messages = kit.ext::<NoticeMessages>();
        let space = measures(kit).space;
        let (shown, count) = self.shown();
        let list = if shown.is_empty() {
            let words = if self.notices.is_empty() {
                &messages.empty
            } else {
                &messages.empty_unread
            };
            StatePanel::empty(format!("{}/empty", self.key))
                .title(words.clone())
                .build(kit)
        } else {
            self.list(kit, &shown, count)
        };
        col()
            .key(self.key.clone())
            .role("region")
            .label(messages.center.clone())
            // Only the program sets the focus here, when the last message is gone.
            .focusable(true)
            .tab_index(-1)
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .gap(space.group)
            .child(self.controls(kit))
            .child(list)
    }

    /// The choice of the filter and the buttons for all messages.
    fn controls(&self, kit: &Kit) -> El {
        let messages = kit.ext::<NoticeMessages>();
        let space = measures(kit).space;
        let unread = self.notices.iter().filter(|n| !n.read).count();
        let unread_words = fill(&messages.filter_unread, &[("count", &unread.to_string())]);
        let labels = [messages.filter_all.as_str(), unread_words.as_str()];
        let picked = usize::from(self.filter == NoticeFilter::Unread);
        let report = self.report.clone();
        let filter = SegmentedControl::new(&labels, Some(picked))
            .key(format!("{}/filter", self.key))
            .segment_key(0, format!("{}/filter/all", self.key))
            .segment_key(1, format!("{}/filter/unread", self.key))
            .label(messages.filter.clone())
            .fit();
        let filter = if report.is_heard() {
            filter.on_pick(move |s: &mut S, at, tx| {
                let filter = if at == 0 {
                    NoticeFilter::All
                } else {
                    NoticeFilter::Unread
                };
                report.send(s, NoticeEvent::FilterChanged(filter), tx);
            })
        } else {
            filter
        };
        let filter = filter.build(&segments(kit));
        let button = |id: &str, label: &str, live: bool, event: NoticeEvent| {
            let report = self.report.clone();
            let button = Button::new(label.to_owned())
                .variant(ButtonVariant::Ghost)
                .press_on_return(true)
                .disabled(!live);
            pressed(button, report, event)
                .build(kit)
                .key(format!("{}/{id}", self.key))
        };
        let clear = !self.notices.is_empty();
        let buttons = row()
            .flex_wrap()
            .items_center()
            .gap(space.related)
            .child(button(
                "read-all",
                &messages.read_all,
                unread > 0,
                NoticeEvent::AllRead,
            ))
            .child(button(
                "clear",
                &messages.clear,
                clear,
                NoticeEvent::Cleared,
            ));
        row()
            .w_full()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(space.related)
            .child(filter)
            .child(buttons)
    }

    fn list(&self, kit: &Kit, shown: &[&Notice], count: usize) -> El {
        let messages = kit.ext::<NoticeMessages>();
        let layout = measures(kit);
        let mut days = Days::default();
        let room = Room::new();
        for (at, notice) in shown.iter().enumerate() {
            // The focus goes on to the next message when this one is removed.
            let next = shown.get(at + 1).or(at.checked_sub(1).map(|b| &shown[b]));
            let entry = self.entry(kit, notice, next.map(|n| &n.id), &room);
            days.add(kit, self.clock, notice.at, entry);
        }
        let mut rows = days.build(kit);
        if count > shown.len() {
            let (most, count) = (shown.len().to_string(), count.to_string());
            let words = fill(&messages.limited, &[("shown", &most), ("count", &count)]);
            rows.push(
                quiet(kit, words)
                    .key(format!("{}/limited", self.key))
                    .pt(layout.space.group),
            );
        }
        let list = col()
            .key(format!("{}/list", self.key))
            .shrink()
            .min_h(0.0)
            .scroll(ScrollSpec::default())
            .children(rows);
        Measures::reach_out(list, edge(kit))
    }

    fn entry(&self, kit: &Kit, notice: &Notice, next: Option<&Id>, room: &Room) -> El {
        let messages = kit.ext::<NoticeMessages>();
        let layout = measures(kit);
        let space = layout.space;
        let roles = text_roles(kit);
        let body = roles.style(roles.body);
        let style = if notice.read { body } else { strong(kit, body) };
        let key = entry_key(&self.key, &notice.id);
        let (glyph, color) = notice.level.sign(kit);
        // The sign stands beside the title, however many lines follow.
        let sign = col()
            .h(style.line_height)
            .justify_center()
            .child(icon(glyph, layout.icon.regular).color(color));
        let time = self.clock.time(notice.at, kit);
        let facts = match &notice.source {
            Some(source) => format!("{} · {time}", name(&revealed_name(source))),
            None => time,
        };
        let title = whole_copy(notice.title.clone(), |words| room.text(words))
            .font(style)
            .color(kit.c.text_base)
            .selectable(true)
            .selection_color(kit.selection())
            .wrap()
            .self_stretch();
        let detail = notice.detail.clone().map(|words| {
            small(kit, whole_copy(words, |words| room.text(words))).color(kit.c.text_base)
        });
        let action = notice.action.clone().map(|label| {
            let (report, id) = (self.report.clone(), notice.id.clone());
            let button = Button::new(label)
                .variant(ButtonVariant::Neutral)
                .control_size(ControlSize::Small)
                .press_on_return(true);
            let button = pressed(button, report, NoticeEvent::Action(id))
                .build(kit)
                .key(format!("{key}/action"));
            row().pt(space.control).child(button)
        });
        let lines = col()
            .selection_group(true)
            .w(0.0)
            .grow(1.0)
            .min_w(0.0)
            .gap(space.hairline)
            .child(title)
            .children(detail)
            .child(quiet(kit, facts.clone()))
            .children(action);
        let level = match notice.level {
            NoticeLevel::Info => &messages.level_info,
            NoticeLevel::Success => &messages.level_success,
            NoticeLevel::Warning => &messages.level_warning,
            NoticeLevel::Error => &messages.level_error,
        };
        let name = if notice.read {
            notice.title.clone()
        } else {
            fill(&messages.unread, &[("title", &notice.title)])
        };
        row()
            .key(key)
            .role("listitem")
            .label(format!("{name}. {level}. {facts}"))
            .w_full()
            .items_start()
            .gap(space.related)
            .py(space.related)
            .child(sign)
            .child(lines)
            .child(self.buttons(kit, notice, next))
    }

    /// The sign that marks a message as read or unread, and the one that removes it.
    fn buttons(&self, kit: &Kit, notice: &Notice, next: Option<&Id>) -> El {
        let messages = kit.ext::<NoticeMessages>();
        let space = measures(kit).space;
        let key = entry_key(&self.key, &notice.id);
        let named = |words: &str| fill(words, &[("title", &notice.title)]);
        // Where the focus goes when this message leaves the list.
        let after = |part: &str| {
            next.map_or_else(
                || self.key.clone(),
                |next| format!("{}/{part}", entry_key(&self.key, next)),
            )
        };
        let leaves = (self.filter == NoticeFilter::Unread).then(|| after("read"));
        let (report, id, read) = (self.report.clone(), notice.id.clone(), !notice.read);
        let (dot, words) = if notice.read {
            (&RING, &messages.mark_unread)
        } else {
            (&DOT, &messages.mark_read)
        };
        let color = if notice.read {
            kit.c.icon_muted
        } else {
            kit.c.icon_accent
        };
        let mark = small_button(
            kit,
            dot,
            named(words),
            color,
            report.is_heard(),
            move |s: &mut S, tx| {
                report.send(s, NoticeEvent::Read(id.clone(), read), tx);
                if let Some(next) = &leaves {
                    tx.focus(next.clone(), tx.by_keys());
                }
            },
        );
        let (report, id) = (self.report.clone(), notice.id.clone());
        let next = after("remove");
        let muted = kit.c.icon_muted;
        let remove = small_button(
            kit,
            &glyphs::CLOSE,
            named(&messages.remove),
            muted,
            report.is_heard(),
            move |s: &mut S, tx| {
                report.send(s, NoticeEvent::Removed(id.clone()), tx);
                tx.focus(next.clone(), tx.by_keys());
            },
        );
        row()
            .gap(space.related)
            .child(mark.key(format!("{key}/read")))
            .child(remove.key(format!("{key}/remove")))
    }
}

/// An unread message.
static DOT: Icon = Icon {
    name: "notice-unread",
    view: 16.0,
    body: r#"<circle cx="8" cy="8" r="4" fill="currentColor"/>"#,
};

/// A message that is read.
pub(super) static RING: Icon = Icon {
    name: "notice-read",
    view: 16.0,
    body: r#"<circle cx="8" cy="8" r="3.5" stroke="currentColor" fill="none"/>"#,
};

fn entry_key(key: &str, id: &Id) -> String {
    format!("{key}/notice/{}", id.key_part())
}

/// The button that reports `event`, if anybody listens.
pub(super) fn pressed<S: 'static, E: Clone + 'static>(
    button: Button,
    report: Report<S, E>,
    event: E,
) -> Button {
    if report.is_heard() {
        button.on_press(move |s: &mut S, tx: &mut Tx| report.send(s, event.clone(), tx))
    } else {
        button
    }
}

fn small_button<S: 'static>(
    kit: &Kit,
    glyph: &'static Icon,
    label: String,
    color: rune::Color,
    heard: bool,
    press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let size = measures(kit);
    let button = IconButton::from_el(icon(glyph, size.icon.regular).color(color))
        .variant(IconButtonVariant::Ghost)
        .side(size.size.row)
        .help(label.clone())
        .press_on_return(true);
    let button = if heard {
        button.on_press(press)
    } else {
        button
    };
    button.build(kit).label(label)
}

/// `style` for what is new or next: the same letters with more weight, so that a list keeps one size.
pub(super) fn strong(kit: &Kit, style: TextStyle) -> TextStyle {
    let roles = text_roles(kit);
    TextStyle {
        weight: roles.style(roles.h5).weight,
        ..style
    }
}

/// Small text in the quiet color.
pub(super) fn quiet(kit: &Kit, words: String) -> El {
    small(kit, text(words))
}

/// The same for a text that is there already.
pub(super) fn small(kit: &Kit, words: El) -> El {
    words
        .font(caption(kit))
        .color(kit.c.text_muted)
        .selectable(true)
        .selection_color(kit.selection())
        .wrap()
        .self_stretch()
}

/// The room at both sides of a list that scrolls, so that it does not cut the edge of a button or
/// the frame of the focus.
pub(super) fn edge(kit: &Kit) -> f32 {
    measures(kit).space.control
}

/// Entries by day: a heading for each day, and below it a list of its entries.
#[derive(Default)]
pub(super) struct Days {
    days: Vec<(i64, String, Vec<El>)>,
}

impl Days {
    /// Adds an entry, which is not newer than the one before.
    pub(super) fn add(&mut self, kit: &Kit, clock: &NoticeClock, at: Instant, entry: El) {
        let own = clock.day(at);
        match self.days.last_mut() {
            Some((day, _, entries)) if *day == own => entries.extend([line(kit), entry]),
            _ => {
                let name = clock.day_name(own, kit);
                self.days.push((own, name, vec![entry]));
            }
        }
    }

    pub(super) fn build(self, kit: &Kit) -> Vec<El> {
        let mut rows = Vec::with_capacity(self.days.len() * 2);
        for (at, (_, name, entries)) in self.days.into_iter().enumerate() {
            rows.push(day_heading(kit, name.clone(), at == 0));
            rows.push(col().role("list").label(name).w_full().children(entries));
        }
        rows
    }
}

/// The line between two entries of a day.
pub(super) fn line(kit: &Kit) -> El {
    el().w_full()
        .a11y_hidden()
        .h(measures(kit).shape.line)
        .fill(kit.c.border_muted)
}

/// The day above its entries.
pub(super) fn day_heading(kit: &Kit, name: String, first: bool) -> El {
    let space = measures(kit).space;
    text(name)
        .readable(kit)
        .role("heading")
        .font(kit.ty.small_medium)
        .color(kit.c.text_muted)
        .pt(if first { 0.0 } else { space.group })
        .pb(space.control)
}
