//! What the resource, calendar and roadmap views share: how handlers reach the state, texts of
//! amounts and dates, the toolbar and the list of tasks.

use std::collections::BTreeSet;
use std::rc::Rc;

use rune::{El, LiveRegion, Tx, col, row, text};
use rune_kit::Kit;

use super::parts::{button, month_name, words};
use super::text::Dates;
use crate::model::base::Id;
use crate::model::time::Date;
use crate::view::messages::{Locale, Messages, fill};
use crate::view::render::pending_outline;
use crate::view::tokens::{measures, overline};

/// How many entries a list of tasks shows at once.
pub(super) const PAGE: usize = 5;

/// The heights of the three views, from the rows and targets of the design layer.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Heights {
    /// A line of headers.
    pub(super) head: f32,
    /// A resource with its two lines.
    pub(super) resource: f32,
    /// A line of bars of a calendar, which a finger can press.
    pub(super) lane: f32,
    /// A row of a roadmap.
    pub(super) road: f32,
    /// A line of text within a mark or a day.
    pub(super) title: f32,
    /// A bar below a title.
    pub(super) strip: f32,
}

impl Heights {
    pub(super) fn of(kit: &Kit) -> Heights {
        let layout = measures(kit);
        let (space, row) = (layout.space, layout.size.row);
        Heights {
            head: row,
            resource: 2.0 * row,
            lane: (row - space.control).max(layout.target),
            road: (row + space.group).max(layout.target + space.control),
            title: layout.icon.regular + space.control,
            strip: space.related,
        }
    }
}

/// The outline of a cell, bar or mark with a task that waits for an answer.
pub(super) fn waiting_outline(kit: &Kit) -> El {
    pending_outline(kit, measures(kit).shape.line_strong)
}

/// The text of a list entry or mark, with the word for pending where its task waits.
pub(super) fn with_pending(text: String, pending: bool, messages: &Messages) -> String {
    if pending {
        format!("{text}, {}", messages.gantt_pending)
    } else {
        text
    }
}

/// The name of a cell or day, with how many of its tasks wait.
pub(super) fn with_pending_count(name: String, count: usize, messages: &Messages) -> String {
    if count == 0 {
        return name;
    }
    let count = count.to_string();
    let count = fill(&messages.plan_pending_count, &[("count", &count)]);
    format!("{name}, {count}")
}

/// The element with what `add` puts on it, where the view has handlers: a story has none.
pub(super) fn handled(live: bool, element: El, add: impl FnOnce(El) -> El) -> El {
    if live { add(element) } else { element }
}

pub(super) type Emit<S, E> = Rc<dyn Fn(&mut S, E, &mut Tx)>;

/// How the handlers of a view find its state `T` and its host.
pub(super) struct Link<S, T, E> {
    pub(super) get: fn(&S) -> &T,
    pub(super) get_mut: fn(&mut S) -> &mut T,
    pub(super) emit: Option<Emit<S, E>>,
    pub(super) today: Option<Date>,
    /// The tasks whose change the host has not decided yet.
    pub(super) pending: Rc<BTreeSet<Id>>,
    pub(super) dates: Dates,
    /// Texts and first day of the week of the `Kit` of the last build.
    pub(super) messages: Rc<Messages>,
    pub(super) first: u8,
    /// The heights of the `Kit` of the last build.
    pub(super) high: Heights,
    /// Whether the elements get handlers.
    pub(super) live: bool,
}

impl<S, T, E> Clone for Link<S, T, E> {
    fn clone(&self) -> Self {
        Link {
            get: self.get,
            get_mut: self.get_mut,
            emit: self.emit.clone(),
            today: self.today,
            pending: self.pending.clone(),
            dates: self.dates.clone(),
            messages: self.messages.clone(),
            first: self.first,
            high: self.high,
            live: self.live,
        }
    }
}

impl<S, T, E> Link<S, T, E> {
    pub(super) fn new(get: fn(&S) -> &T, get_mut: fn(&mut S) -> &mut T) -> Self {
        Link {
            get,
            get_mut,
            emit: None,
            today: None,
            pending: Rc::default(),
            dates: Rc::new(|date: Date| date.to_string()),
            messages: Rc::default(),
            first: 0,
            high: Heights::default(),
            live: true,
        }
    }

    /// Takes the texts and conventions of the `Kit`.
    pub(super) fn dressed(&mut self, kit: &Kit) {
        self.messages = Rc::new(kit.ext::<Messages>().into_owned());
        self.first = kit.ext::<Locale>().first_day_of_week as u8;
        self.high = Heights::of(kit);
    }

    pub(super) fn send(&self, s: &mut S, event: E, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    pub(super) fn date(&self, day: i64) -> String {
        Date::from_day_number(day).map_or_else(String::new, |d| (self.dates)(d))
    }
}

/// Says where the user is now.
pub(super) fn say(tx: &mut Tx, what: String) {
    tx.announce(what, LiveRegion::Polite);
}

/// Minutes as hours and minutes, from thousandths of a minute, rounded down.
pub(super) fn amount(fine: i64, messages: &Messages) -> String {
    let minutes = fine / 60_000 * 60 + fine % 60_000 / 1_000;
    let (hours, rest) = (minutes / 60, minutes % 60);
    let (hours_text, rest_text) = (hours.to_string(), rest.to_string());
    if rest == 0 {
        fill(&messages.plan_hours, &[("hours", &hours_text)])
    } else if hours == 0 {
        fill(&messages.gantt_minutes, &[("count", &rest_text)])
    } else {
        let values = [("hours", hours_text.as_str()), ("minutes", &rest_text)];
        fill(&messages.plan_hours_minutes, &values)
    }
}

/// Up to three titles, and how many more there are.
pub(super) fn some_titles<'a>(
    titles: impl ExactSizeIterator<Item = &'a str>,
    messages: &Messages,
) -> String {
    let count = titles.len();
    let mut list = titles.take(3).collect::<Vec<_>>().join(", ");
    if count > 3 {
        let more = (count - 3).to_string();
        let more = fill(&messages.plan_and_more, &[("count", &more)]);
        list = format!("{list} {more}");
    }
    list
}

/// The name of a month with its year.
pub(super) fn month_of(date: Date, messages: &Messages) -> String {
    format!("{} {}", month_name(messages, date.month()), date.year())
}

/// The name of a day of the week, 0 for Monday.
pub(super) fn weekday_name(day: u8, messages: &Messages) -> String {
    let mut names = messages.plan_weekdays.split_whitespace();
    names
        .nth(usize::from(day % 7))
        .unwrap_or_default()
        .to_owned()
}

/// A row of buttons under the key `<key>/toolbar`.
pub(super) fn toolbar(key: &str, kit: &Kit, buttons: Vec<El>) -> El {
    let messages = kit.ext::<Messages>();
    row()
        .key(format!("{key}/toolbar"))
        .role("toolbar")
        .label(messages.plan_toolbar.clone())
        .flex_wrap()
        .gap(measures(kit).space.related)
        .children(buttons)
}

/// The column that holds a view and takes the room its parent gives it.
pub(super) fn shell(key: &str, kit: &Kit) -> El {
    let layout = measures(kit);
    col()
        .key(key.to_owned())
        .grow(1.0)
        .self_stretch()
        .min_w(0.0)
        .min_h(0.0)
        .gap(layout.space.related)
        .fill(kit.c.bg_base)
        .px(layout.ring())
        .pb(layout.ring())
}

/// One task of a list.
pub(super) struct Entry {
    pub(super) task: Id,
    pub(super) text: String,
    pub(super) current: bool,
}

/// What a press in a list asks for.
#[derive(Clone, Debug)]
pub(super) enum ListAction {
    Task(Id),
    Page(usize),
    Close,
}

/// A titled list of the entries of one page, as buttons, with the way to the other pages.
pub(super) fn task_list<S: 'static>(
    key: &str,
    kit: &Kit,
    (title, page, total): (String, usize, usize),
    entries: Vec<Entry>,
    act: impl Fn(&mut S, ListAction, &mut Tx) + Clone + 'static,
) -> El {
    let messages = kit.ext::<Messages>();
    let space = measures(kit).space;
    let press = |label: &str, key: String, pressed: Option<bool>, action: ListAction| {
        let act = act.clone();
        button(kit, label, key, pressed, true, move |s: &mut S, tx| {
            act(s, action.clone(), tx);
        })
    };
    let mut buttons: Vec<El> = entries
        .into_iter()
        .enumerate()
        .map(|(i, e)| {
            let pressed = Some(e.current);
            press(
                &e.text,
                format!("{key}/item/{i}"),
                pressed,
                ListAction::Task(e.task),
            )
        })
        .collect();
    if total == 0 {
        buttons.push(words(kit, messages.plan_no_tasks.clone()));
    }
    let mut ways = Vec::new();
    if page > 0 {
        let to = ListAction::Page(page - 1);
        ways.push(press(
            &messages.plan_list_previous,
            format!("{key}/earlier"),
            None,
            to,
        ));
    }
    if (page + 1) * PAGE < total {
        let to = ListAction::Page(page + 1);
        ways.push(press(
            &messages.plan_list_next,
            format!("{key}/more"),
            None,
            to,
        ));
    }
    ways.push(press(
        &messages.plan_close,
        format!("{key}/close"),
        None,
        ListAction::Close,
    ));
    col()
        .key(key.to_owned())
        .role("group")
        .label(title.clone())
        .gap(space.control)
        .child(
            text(title)
                .font(overline(kit))
                .color(kit.c.text_base)
                .a11y_hidden(),
        )
        .child(
            col()
                .gap(space.related)
                .child(row().flex_wrap().gap(space.related).children(buttons))
                .child(row().flex_wrap().gap(space.related).children(ways)),
        )
}
