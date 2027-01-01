//! `ActivityHistory`: who did what, by day.

use std::ops::Range;
use std::rc::Rc;

use rune::{El, GrowthSpec, ScrollSpec, Tx, col, row, text};
use rune_kit::{
    Button, ButtonVariant, ControlSize, Kit, Select, SelectAppearance, SelectOption, SelectState,
    Spinner,
};

use super::Report;
use super::center::{day_heading, edge, pressed, quiet, small};
use super::clock::NoticeClock;
use crate::model::base::Id;
use crate::model::base::effort::{Room, brief, name};
use crate::model::base::unseen::revealed_name;
use crate::model::time::Instant;
use crate::view::messages::{NoticeMessages, fill};
use crate::view::patterns::StatePanel;
use crate::view::tokens::{Measures, caption, measures, shortened, text_roles};

/// The width of the choice of a person, in points.
const CHOICE: f32 = 220.0;

/// Something that somebody did, in the words of the host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Activity {
    /// Unique among the activities.
    pub id: Id,
    /// Who did it: a person, a team or a program.
    pub actor: String,
    /// The whole sentence, such as "Mira Vale changed the price of the rye bread".
    pub what: String,
    /// More about it, such as the former and the new value.
    pub detail: Option<String>,
    /// When it was done.
    pub at: Instant,
    /// The name of the thing that it is about, if the host can open it.
    pub target: Option<String>,
}

impl Activity {
    /// An activity without detail, about nothing that can be opened.
    pub fn new(
        id: impl Into<String>,
        actor: impl Into<String>,
        what: impl Into<String>,
        at: Instant,
    ) -> Activity {
        Activity {
            id: Id::new(id),
            actor: actor.into(),
            what: what.into(),
            detail: None,
            at,
            target: None,
        }
    }

    /// More about it.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Activity {
        self.detail = Some(detail.into());
        self
    }

    /// The name of the thing that the host can open.
    #[must_use]
    pub fn target(mut self, name: impl Into<String>) -> Activity {
        self.target = Some(name.into());
        self
    }
}

/// Whether there are earlier activities than those that the host passes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ActivityMore {
    /// No.
    #[default]
    None,
    /// Yes, and the user can ask for them.
    Available,
    /// They are on their way.
    Loading,
    /// They did not come.
    Failed,
}

/// What an [`ActivityHistory`] reports.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ActivityEvent {
    /// The user wants to see what this activity is about.
    Opened(Id),
    /// Only the activities of this person show, or with `None` those of everybody. A host that
    /// loads the activities bit by bit loads those of this person.
    ActorChosen(Option<String>),
    /// The user wants to see earlier activities.
    More,
}

/// Whose activities show. The host stores it.
#[derive(Clone, Debug, Default)]
pub struct ActivityState {
    actor: Option<String>,
    choice: SelectState,
}

impl ActivityState {
    /// The person whose activities show; `None` for everybody.
    pub fn actor(&self) -> Option<&str> {
        self.actor.as_deref()
    }

    /// Shows only the activities of one person, or of everybody. This reports no event.
    pub fn set_actor(&mut self, actor: Option<String>) {
        self.actor = actor;
    }
}

type Get<S> = Rc<dyn Fn(&mut S) -> &mut ActivityState>;

/// Who did what, by day and the newest first. It fills the room that its parent gives it, and
/// its list scrolls. Only the activities in view are built, however many the host passes.
#[must_use = "build gives the element"]
pub struct ActivityHistory<'a, S> {
    key: String,
    activities: &'a [Activity],
    clock: &'a NoticeClock,
    get: Get<S>,
    more: ActivityMore,
    report: Report<S, ActivityEvent>,
    /// Whether it takes no input. The host of a story has no state for it.
    pub(super) picture: bool,
}

impl<'a, S: 'static> ActivityHistory<'a, S> {
    /// The history with these activities in any order, at the time of `clock`; `get` finds its
    /// state.
    pub fn new(
        key: impl Into<String>,
        activities: &'a [Activity],
        clock: &'a NoticeClock,
        get: impl Fn(&mut S) -> &mut ActivityState + 'static,
    ) -> ActivityHistory<'a, S> {
        ActivityHistory {
            key: key.into(),
            activities,
            clock,
            get: Rc::new(get),
            more: ActivityMore::None,
            report: Report(None),
            picture: false,
        }
    }

    /// Whether there are earlier activities.
    pub fn more(mut self, more: ActivityMore) -> ActivityHistory<'a, S> {
        self.more = more;
        self
    }

    /// Reports what the user asks for.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, ActivityEvent, &mut Tx) + 'static,
    ) -> ActivityHistory<'a, S> {
        self.report = Report(Some(Rc::new(f)));
        self
    }

    /// The element. The open list of people goes into `layer`, which the host mounts over its
    /// view.
    pub fn build(self, state: &ActivityState, kit: &Kit, layer: &mut Vec<El>) -> El {
        let messages = kit.ext::<NoticeMessages>();
        let space = measures(kit).space;
        let entries = Entries::of(&self, state, kit);
        let mut rows = Vec::new();
        if !entries.days.is_empty() {
            rows.push(entries.build());
        }
        if rows.is_empty() && self.more == ActivityMore::None {
            let none = StatePanel::empty(format!("{}/empty", self.key));
            rows.push(none.title(messages.activity_empty.clone()).build(kit));
        }
        rows.extend(self.end(kit));
        let list = col()
            .key(format!("{}/list", self.key))
            .shrink()
            .min_h(0.0)
            .scroll(ScrollSpec::default())
            .children(rows);
        col()
            .key(self.key.clone())
            .role("region")
            .label(messages.activity.clone())
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .gap(space.group)
            .child(row().child(self.choice(state, kit, layer)))
            .child(Measures::reach_out(list, edge(kit)))
    }

    /// The choice of a person, from everybody who did something.
    fn choice(&self, state: &ActivityState, kit: &Kit, layer: &mut Vec<El>) -> El {
        let messages = kit.ext::<NoticeMessages>();
        let mut names: Vec<&str> = self.activities.iter().map(|a| a.actor.as_str()).collect();
        // A person whose activities are not loaded stays in the list while chosen.
        names.extend(state.actor.as_deref());
        names.sort_unstable();
        names.dedup();
        let everyone = SelectOption::new("all", messages.activity_everyone.clone());
        // The mark before the name keeps a person called "all" apart from everybody.
        let people = names
            .iter()
            .map(|name| SelectOption::new(format!("@{name}"), (*name).to_owned()));
        let current = state.actor.as_ref().map(|name| format!("@{name}"));
        let (get, open, report) = (self.get.clone(), self.get.clone(), self.report.clone());
        let select = Select::options(
            format!("{}/actor", self.key),
            std::iter::once(everyone).chain(people),
        )
        .appearance(SelectAppearance::Field)
        .width(CHOICE)
        .label(messages.activity_filter.clone())
        .current(Some(current.as_deref().unwrap_or("all")));
        if self.picture {
            return select.build(kit, layer);
        }
        let select = select.open_state(&state.choice, move |s: &mut S| &mut open(s).choice);
        select
            .on_choose(move |s: &mut S, id: &str, tx: &mut Tx| {
                let actor = id.strip_prefix('@').map(str::to_owned);
                if get(s).actor != actor {
                    get(s).actor.clone_from(&actor);
                    report.send(s, ActivityEvent::ActorChosen(actor), tx);
                }
            })
            .build(kit, layer)
    }

    /// What stands below the last activity.
    fn end(&self, kit: &Kit) -> Option<El> {
        let messages = kit.ext::<NoticeMessages>();
        let space = measures(kit).space;
        let button = |label: &str| {
            let report = self.report.clone();
            let button = Button::new(label.to_owned())
                .variant(ButtonVariant::Neutral)
                .press_on_return(true);
            pressed(button, report, ActivityEvent::More)
                .build(kit)
                .key(format!("{}/more", self.key))
        };
        let words = |words: &String| {
            text(words.clone())
                .role("status")
                .font(kit.ty.body)
                .color(kit.c.text_muted)
        };
        let parts = match self.more {
            ActivityMore::None => return None,
            ActivityMore::Available => vec![button(&messages.activity_more)],
            ActivityMore::Loading => {
                // The text says it; the spinner has an English name of its own.
                let spinner = Spinner::new().build(kit).role("none").label("");
                vec![spinner, words(&messages.activity_loading)]
            }
            ActivityMore::Failed => vec![
                words(&messages.activity_failed),
                button(&messages.activity_retry),
            ],
        };
        Some(
            row()
                .w_full()
                .flex_wrap()
                .items_center()
                .gap(space.related)
                .py(space.group)
                .children(parts),
        )
    }
}

/// An activity that shows, and what is drawn in place of a text that is too much work.
struct Deed {
    activity: Activity,
    what: Option<String>,
    detail: Option<String>,
}

/// The activities that show, from which the rows in view are built later.
struct Entries<S> {
    key: String,
    kit: Kit,
    clock: NoticeClock,
    report: Report<S, ActivityEvent>,
    picture: bool,
    /// The newest first.
    deeds: Vec<Deed>,
    /// The days and where their activities stand in `deeds`.
    days: Vec<(i64, Range<usize>)>,
}

impl<S: 'static> Entries<S> {
    fn of(history: &ActivityHistory<'_, S>, state: &ActivityState, kit: &Kit) -> Rc<Entries<S>> {
        let wanted = |a: &&Activity| state.actor.as_ref().is_none_or(|name| *name == a.actor);
        let mut shown: Vec<&Activity> = history.activities.iter().filter(wanted).collect();
        shown.sort_by_key(|a| std::cmp::Reverse(a.at));
        let days = by_day(shown.iter().map(|a| history.clock.day(a.at)));
        // All of them share one room in their order, so that a text looks the same whenever its row
        // is built.
        let room = Room::new();
        let short = |words: &String| (!room.takes(words)).then(|| brief(words.clone()));
        let deeds = shown.into_iter().map(|activity| Deed {
            what: short(&activity.what),
            detail: activity.detail.as_ref().and_then(short),
            activity: activity.clone(),
        });
        Rc::new(Entries {
            key: history.key.clone(),
            kit: kit.clone(),
            clock: history.clock.clone(),
            report: history.report.clone(),
            picture: history.picture,
            deeds: deeds.collect(),
            days,
        })
    }

    /// The days, of which only those in view are built.
    fn build(self: Rc<Self>) -> El {
        let count = self.days.len();
        if self.picture {
            // A picture has no state from which rows could be made later.
            return col().w_full().children((0..count).map(|at| self.day(at)));
        }
        let (keys, sizes) = (self.clone(), self.clone());
        let least = self.least();
        col()
            .key(format!("{}/days", self.key))
            .w_full()
            .growth(GrowthSpec::default())
            .virtual_rows(
                count,
                least,
                move |_: &S, at| keys.day_key(at).into(),
                move |_: &S, at| self.day(at),
            )
            .virtual_row_estimates(move |_: &S, at| {
                let entries = sizes.days.get(at).map_or(0, |(_, of)| of.len());
                #[allow(clippy::cast_precision_loss, reason = "an estimate")]
                let entries = entries as f32;
                (entries + 1.0) * least
            })
    }

    /// The height of an activity whose sentence takes one line.
    fn least(&self) -> f32 {
        let space = measures(&self.kit).space;
        let roles = text_roles(&self.kit);
        roles.style(roles.body).line_height
            + caption(&self.kit).line_height
            + space.hairline
            + 2.0 * space.related
    }

    fn day_key(&self, at: usize) -> String {
        let day = self.days.get(at).map_or(0, |(day, _)| *day);
        format!("{}/day/{day}", self.key)
    }

    /// A day: its name, and below it the list of its activities.
    fn day(self: &Rc<Self>, at: usize) -> El {
        let Some((day, of)) = self.days.get(at) else {
            return col();
        };
        let name = self.clock.day_name(*day, &self.kit);
        let list = col().role("list").label(name.clone()).w_full();
        let (first, count) = (of.start, of.len());
        let list = if self.picture {
            list.children((0..count).map(|at| self.entry(first + at, at > 0)))
        } else {
            let (keys, rows) = (self.clone(), self.clone());
            list.key(format!("{}/list", self.day_key(at)))
                .growth(GrowthSpec::default())
                .virtual_rows(
                    count,
                    self.least(),
                    move |_: &S, at| match keys.deeds.get(first + at) {
                        Some(deed) => keys.entry_key(&deed.activity.id).into(),
                        None => format!("{}/gone/{at}", keys.key).into(),
                    },
                    move |_: &S, at| rows.entry(first + at, at > 0),
                )
                .virtual_row_set_pos(move |at| Some((at + 1, Some(count))))
        };
        col()
            .w_full()
            .child(day_heading(&self.kit, name, at == 0))
            .child(list)
    }

    fn entry_key(&self, id: &Id) -> String {
        format!("{}/activity/{}", self.key, id.key_part())
    }

    /// The activity at a place in `deeds`; a line divides it from the one before on its day.
    fn entry(&self, at: usize, divided: bool) -> El {
        let Some(deed) = self.deeds.get(at) else {
            return row();
        };
        let (kit, activity) = (&self.kit, &deed.activity);
        let messages = kit.ext::<NoticeMessages>();
        let layout = measures(kit);
        let space = layout.space;
        let key = self.entry_key(&activity.id);
        let time = self.clock.time(activity.at, kit);
        let roles = text_roles(kit);
        let what = shortened(activity.what.clone(), deed.what.clone())
            .font(roles.style(roles.body))
            .color(kit.c.text_base)
            .selectable(true)
            .selection_color(kit.selection())
            .wrap()
            .self_stretch();
        let lines = col()
            .selection_group(true)
            .w(0.0)
            .grow(1.0)
            .min_w(0.0)
            .gap(space.hairline)
            .child(what)
            .children(
                activity
                    .detail
                    .clone()
                    .map(|words| small(kit, shortened(words, deed.detail.clone()))),
            )
            .child(quiet(kit, time.clone()));
        let open = activity.target.as_ref().map(|target| {
            let (report, id) = (self.report.clone(), activity.id.clone());
            let label = fill(
                &messages.activity_open,
                &[("target", &name(&revealed_name(target)))],
            );
            let button = Button::new(label)
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .press_on_return(true);
            pressed(button, report, ActivityEvent::Opened(id))
                .build(kit)
                .key(format!("{key}/open"))
        });
        // The button goes below the text where the line is short.
        let body = row()
            .w(0.0)
            .grow(1.0)
            .min_w(0.0)
            .flex_wrap()
            .items_center()
            .gap(space.related)
            .child(lines.min_w(CHOICE))
            .children(open);
        let entry = row()
            .key(key)
            .role("listitem")
            .label(format!("{}. {time}", activity.what))
            .w_full()
            .items_start()
            .gap(space.related)
            .py(space.related)
            .child(mark(kit, &activity.actor))
            .child(body);
        if divided {
            entry.border_sides([layout.shape.line, 0.0, 0.0, 0.0], kit.c.border_muted)
        } else {
            entry
        }
    }
}

/// Each day once, with the places of its activities. Those of a day stand together.
fn by_day(all: impl Iterator<Item = i64>) -> Vec<(i64, Range<usize>)> {
    let mut days: Vec<(i64, Range<usize>)> = Vec::new();
    for (at, own) in all.enumerate() {
        match days.last_mut() {
            Some((day, of)) if *day == own => of.end = at + 1,
            _ => days.push((own, at..at + 1)),
        }
    }
    days
}

/// The first letters of the first and the last name, in a circle. The sentence says the name, so
/// this is only for the eye.
fn mark(kit: &Kit, actor: &str) -> El {
    let mut names = actor.split_whitespace();
    let first = names.next().and_then(|name| name.chars().next());
    let last = names.next_back().and_then(|name| name.chars().next());
    let letters: String = first.into_iter().chain(last).collect();
    let size = measures(kit);
    let side = 2.0 * size.icon.regular;
    col()
        .a11y_hidden()
        .center()
        .size(side, side)
        .radius(size.shape.full)
        .fill(kit.c.layer_02)
        .child(
            text(letters.to_uppercase())
                .font(kit.ty.small_medium)
                .color(kit.c.text_base)
                .single_line(),
        )
}
