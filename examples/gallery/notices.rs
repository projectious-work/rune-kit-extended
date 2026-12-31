//! The pages `notifications` (`notification-center@v1`) and `activity` (`activity-history@v1`): the
//! messages of a made-up bakery and who changed what in its shop. The gallery is the host: it
//! keeps the entries, and its clock stands still until a new message comes.

use rune::{El, Tx, col, row};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::time::{Instant, Zone};
use rune_kit_extended::rune_kit::{Button, Kit};
use rune_kit_extended::view::notices::{
    Activity, ActivityEvent, ActivityHistory, ActivityMore, ActivityState, Notice, NoticeBell,
    NoticeCenter, NoticeClock, NoticeEvent, NoticeFilter, NoticeLevel, NoticePopover,
};

use rune_kit_extended::view::patterns::{FoldedToolbar, FoldedToolbarState, ToolItem};

use super::patterns::button;
use super::{Gallery, layout, phone};

const MINUTE: i64 = 60_000;
const HOUR: i64 = 60 * MINUTE;
/// 2026-05-04, 16:00 in universal time.
const START: i64 = 1_777_910_400_000;
const BELL: &str = "notices-bell";
const PEOPLE: [&str; 4] = ["Mira Vale", "Theo Brandt", "Ines Falk", "Stock count"];
/// What they did: how many hours ago, who, the sentence after the name, more about it, and the
/// name of what the page can open.
type Deed = (i64, usize, &'static str, &'static str, &'static str);
const DEEDS: [Deed; 8] = [
    (
        1,
        0,
        "changed the price of the rye bread",
        "From 3.90 to 4.20",
        "Rye bread",
    ),
    (
        2,
        3,
        "corrected the stock of three goods",
        "Flour, yeast and salt",
        "",
    ),
    (5, 1, "added a recipe", "", "Plum cake"),
    (
        7,
        0,
        "invited Ines Falk to the shop",
        "She may change goods and prices",
        "",
    ),
    (23, 2, "published the opening hours", "", "Opening hours"),
    (
        26,
        1,
        "removed two goods",
        "Gingerbread and mulled wine",
        "",
    ),
    (
        74,
        2,
        "answered a question about allergens",
        "",
        "Question 118",
    ),
    (77, 3, "found no differences", "", ""),
];
const EARLIER: [Deed; 3] = [
    (
        121,
        0,
        "opened the shop for orders",
        "",
        "Settings of the shop",
    ),
    (
        146,
        1,
        "added twelve goods",
        "Copied from the price list",
        "",
    ),
    (171, 0, "created the shop", "", ""),
];

/// The state of both pages.
pub struct News {
    tools: FoldedToolbarState,
    now: i64,
    notices: Vec<Notice>,
    /// What was removed last, to bring it back.
    removed: Vec<Notice>,
    filter: NoticeFilter,
    open: bool,
    said: String,
    history: ActivityState,
    more: ActivityMore,
    did: String,
}

fn at(millis: i64) -> Instant {
    // Every time of this page is within a year of its start.
    Instant::from_millis(millis).unwrap_or_else(|| unreachable!())
}

fn start() -> Vec<Notice> {
    let ago = |minutes: i64| at(START - minutes * MINUTE);
    vec![
        Notice::new("export", "The list of orders is ready", ago(12))
            .level(NoticeLevel::Success)
            .detail("318 orders of April, as a table.")
            .source("Orders")
            .action("Open the file"),
        Notice::new("oven", "Oven 2 is hotter than planned", ago(95))
            .level(NoticeLevel::Warning)
            .detail("It has had 248 degrees for ten minutes; the plan says 230.")
            .source("Bakery"),
        Notice::new("mail", "Three mails could not be sent", ago(150))
            .level(NoticeLevel::Error)
            .detail("The mail server does not answer.")
            .source("Mail")
            .action("Send again"),
        Notice::new("ines", "Ines Falk joined the shop", ago(420))
            .source("People")
            .read(true),
        Notice::new("hours", "The new opening hours are online", ago(1_385))
            .level(NoticeLevel::Success)
            .source("Web page")
            .read(true),
        Notice::new("update", "The shop has a new version", ago(4_600))
            .detail("Orders can now be sorted by the time of collection.")
            .source("Shop")
            .action("See what is new")
            .read(true),
    ]
}

impl News {
    /// Both pages as they start.
    pub fn new() -> News {
        News {
            tools: FoldedToolbarState::new("notices/try"),
            now: START,
            notices: start(),
            removed: Vec::new(),
            filter: NoticeFilter::All,
            open: false,
            said: "Mark, remove or open a notification.".into(),
            history: ActivityState::default(),
            more: ActivityMore::Available,
            did: "Choose a person, or open what somebody changed.".into(),
        }
    }

    fn clock(&self) -> NoticeClock {
        NoticeClock::new(at(self.now), Zone::utc())
    }

    /// A new message, five minutes after the last one.
    fn add(&mut self, level: NoticeLevel, title: &str, detail: &str, tx: &mut Tx) {
        self.now += 5 * MINUTE;
        let id = format!("new-{}", self.now);
        let notice = Notice::new(id, title, at(self.now))
            .level(level)
            .detail(detail)
            .source("Orders");
        notice.announce(tx);
        self.said = format!("New: {title}");
        self.notices.push(notice);
    }

    fn event(&mut self, event: NoticeEvent) {
        let title = |notices: &[Notice], id: &Id| {
            let found = notices.iter().find(|n| n.id == *id);
            found.map(|n| n.title.clone()).unwrap_or_default()
        };
        match event {
            NoticeEvent::Action(id) => {
                self.said = format!("Opened: {}", title(&self.notices, &id));
                self.mark(&id, true);
                self.open = false;
            }
            NoticeEvent::Read(id, read) => {
                self.mark(&id, read);
                let words = if read { "Read" } else { "Unread" };
                self.said = format!("{words}: {}", title(&self.notices, &id));
            }
            NoticeEvent::AllRead => {
                self.notices.iter_mut().for_each(|n| n.read = true);
                self.said = "All notifications are read.".into();
            }
            NoticeEvent::Removed(id) => {
                self.said = format!("Removed: {}", title(&self.notices, &id));
                self.removed = self.notices.extract_if(.., |n| n.id == id).collect();
            }
            NoticeEvent::Cleared => {
                self.removed = std::mem::take(&mut self.notices);
                self.said = "All notifications are removed.".into();
            }
            NoticeEvent::FilterChanged(filter) => self.filter = filter,
            // What a later version adds.
            _ => {}
        }
    }

    /// Brings back what was removed last.
    fn undo(&mut self) {
        self.said = match self.removed.as_slice() {
            [] => return,
            [one] => format!("Back again: {}", one.title),
            _ => "All notifications are back.".into(),
        };
        self.notices.append(&mut self.removed);
    }

    fn mark(&mut self, id: &Id, read: bool) {
        for notice in self.notices.iter_mut().filter(|n| n.id == *id) {
            notice.read = read;
        }
    }

    fn deeds(&self) -> Vec<Activity> {
        let more = if self.more == ActivityMore::None {
            &EARLIER[..]
        } else {
            &[]
        };
        let deeds = DEEDS.iter().chain(more).enumerate();
        deeds
            .map(|(n, (hours, who, what, detail, target))| {
                let who = PEOPLE[*who];
                let when = at(START - hours * HOUR);
                let mut deed = Activity::new(n.to_string(), who, format!("{who} {what}"), when);
                if !detail.is_empty() {
                    deed = deed.detail(*detail);
                }
                if !target.is_empty() {
                    deed = deed.target(*target);
                }
                deed
            })
            .collect()
    }

    fn activity(&mut self, event: ActivityEvent) {
        match event {
            ActivityEvent::Opened(id) => {
                let deeds = self.deeds();
                let found = deeds.into_iter().find(|a| a.id == id);
                let target = found.and_then(|a| a.target).unwrap_or_default();
                self.did = format!("Opened: {target}");
            }
            ActivityEvent::ActorChosen(None) => self.did = "The activities of everyone.".into(),
            ActivityEvent::ActorChosen(Some(name)) => {
                self.did = format!("Only the activities of {name}.");
            }
            // The first time the made-up server fails, so that the page shows that too.
            ActivityEvent::More => {
                let failed = self.more == ActivityMore::Failed;
                self.more = if failed {
                    ActivityMore::None
                } else {
                    ActivityMore::Failed
                };
                self.did = if failed {
                    "The activities since the shop was created.".into()
                } else {
                    "Loading failed once; try again.".into()
                };
            }
            _ => {}
        }
    }
}

fn center<'a>(key: &str, news: &'a News, clock: &'a NoticeClock) -> NoticeCenter<'a, Gallery> {
    NoticeCenter::new(key, &news.notices, clock)
        .filter(news.filter)
        .on_event(|g: &mut Gallery, event, _| g.news.event(event))
}

/// A button that makes a message come.
fn comes(
    k: &Kit,
    key: &str,
    label: &str,
    level: NoticeLevel,
    words: (&'static str, &'static str),
) -> El {
    Button::new(label.to_owned())
        .press_on_return(true)
        .on_press(move |g: &mut Gallery, tx: &mut Tx| g.news.add(level, words.0, words.1, tx))
        .build(k)
        .key(key.to_owned())
}

/// The buttons of the page in one line, for a phone.
fn tries(done: [&'static str; 2], failed: [&'static str; 2]) -> FoldedToolbar<Gallery> {
    let action = |id: &str, name: &str| ToolItem::action(Id::new(id), name);
    FoldedToolbar::new(
        "Try it",
        |g: &Gallery| &g.news.tools,
        |g: &mut Gallery| &mut g.news.tools,
    )
    .item(action("done", "Pack an order").keep(2))
    .item(action("undo", "Undo removing").keep(1))
    .item(action("failed", "Let a payment fail"))
    .item(action("reset", "Reset"))
    .on_choose(move |g: &mut Gallery, id, tx| match id.as_str() {
        "done" => g.news.add(NoticeLevel::Success, done[0], done[1], tx),
        "failed" => g.news.add(NoticeLevel::Error, failed[0], failed[1], tx),
        "undo" => g.news.undo(),
        _ => *g.news = News::new(),
    })
}

/// The page with the notification center, and the bell that shows the same in a popover.
pub fn notifications(state: &Gallery, k: &Kit) -> El {
    let news = &state.news;
    let clock = news.clock();
    let bell = NoticeBell::new(BELL, &news.notices)
        .on_press(|g: &mut Gallery, _| g.news.open = !g.news.open)
        .build(k);
    if news.open {
        NoticePopover::new(BELL)
            .on_close(|g: &mut Gallery, _| g.news.open = false)
            .build(
                center("notices-popup", news, &clock),
                k,
                &mut state.layers.borrow_mut(),
            );
    }
    let done = ("Order 1027 is packed", "It can be collected from 17:30 on.");
    let failed = ("Order 1028 could not be paid", "The bank refused the card.");
    if phone::compact(k).on {
        let main = col().w_full().grow(1.0).min_h(0.0);
        let main = main.child(center("notices", news, &clock).build(k));
        let line = row().w_full().items_center().child(bell);
        let tools =
            tries(done.into(), failed.into()).build(state, k, &mut state.layers.borrow_mut());
        let line = line.child(tools.w(0.0).grow(1.0));
        let said = said(k, "notices/said", &news.said);
        return layout::told(k, Some(line), said, main, None);
    }
    let items = [
        bell,
        comes(
            k,
            "notices-done",
            "Pack an order",
            NoticeLevel::Success,
            done,
        ),
        comes(
            k,
            "notices-failed",
            "Let a payment fail",
            NoticeLevel::Error,
            failed,
        ),
        // Removing acts at once, so the page offers the way back.
        Button::new("Undo removing")
            .press_on_return(true)
            .disabled(news.removed.is_empty())
            .on_press(|g: &mut Gallery, _: &mut Tx| g.news.undo())
            .build(k)
            .key("notices-undo"),
        button(k, "notices-reset", "Reset", |g| {
            *g.news = News::new();
        }),
        said(k, "notices/said", &news.said),
    ];
    let main = col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .child(center("notices", news, &clock).build(k));
    layout::work(
        k,
        Some(layout::controls(k, items)),
        layout::panel(k, main),
        None,
    )
}

/// The page with the activity history.
pub fn activity(state: &Gallery, k: &Kit) -> El {
    let news = &state.news;
    let (clock, deeds) = (news.clock(), news.deeds());
    let history = ActivityHistory::new("activity", &deeds, &clock, |g: &mut Gallery| {
        &mut g.news.history
    })
    .more(news.more)
    .on_event(|g: &mut Gallery, event, _| g.news.activity(event))
    .build(&news.history, k, &mut state.layers.borrow_mut());
    let line = layout::controls(k, [said(k, "activity/said", &news.did)]);
    layout::work(k, Some(line), layout::panel(k, history), None)
}

fn said(k: &Kit, key: &str, words: &str) -> El {
    layout::status(k, key, words).wrap().shrink().min_w(0.0)
}
