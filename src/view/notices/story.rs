//! What the stories of the notices show, at a fixed time.

use rune::{El, col};
use rune_kit::Kit;

use super::{
    Activity, ActivityHistory, ActivityState, Notice, NoticeCenter, NoticeClock, NoticeLevel,
    QuickStart, QuickStartTask, TourStep,
};
use crate::model::time::{Instant, Zone};

/// The size of a story.
const VIEW: [f32; 2] = [480.0, 400.0];
const HOUR: i64 = 3_600_000;
/// 2026-05-04, 16:00 in universal time.
const NOW: i64 = 1_777_910_400_000;

fn at(hours_ago: i64) -> Option<Instant> {
    Instant::from_millis(NOW - hours_ago * HOUR)
}

fn framed(content: Option<El>) -> El {
    col().size(VIEW[0], VIEW[1]).children(content)
}

/// Messages of two days, two of them unread.
pub(in crate::view) fn story_center(kit: &Kit) -> El {
    let center = || {
        let clock = NoticeClock::new(at(0)?, Zone::utc());
        let notices = [
            Notice::new("export", "The export is ready", at(1)?)
                .level(NoticeLevel::Success)
                .source("Orders")
                .action("Open the file"),
            Notice::new("sync", "The connection was lost", at(3)?)
                .level(NoticeLevel::Error)
                .detail("The last changes are not saved yet.")
                .source("Storage"),
            Notice::new("plan", "Mira Vale shared a plan with you", at(20)?)
                .source("Plans")
                .read(true),
        ];
        let center = NoticeCenter::<()>::new("notices", &notices, &clock);
        Some(center.build(kit))
    };
    framed(center())
}

/// Activities of two people.
pub(in crate::view) fn story_activity(kit: &Kit) -> El {
    let history = || {
        let clock = NoticeClock::new(at(0)?, Zone::utc());
        let activities = [
            Activity::new("1", "Mira Vale", "Mira Vale changed a price", at(2)?)
                .detail("From 3.90 to 4.20")
                .target("Rye bread"),
            Activity::new("2", "Theo Brandt", "Theo Brandt added a recipe", at(26)?),
        ];
        let mut history = ActivityHistory::new("activity", &activities, &clock, |s| s);
        history.picture = true;
        Some(history.build(&ActivityState::default(), kit, &mut Vec::new()))
    };
    framed(history())
}

/// The card of the second of four steps, without the window around it.
pub(in crate::view) fn story_tour(kit: &Kit) -> El {
    let step = TourStep::new(
        "Find an order",
        "Write a name or a number. The list shows what fits while you write.",
    );
    super::tour::picture(kit, &step, (1, 4)).w(CARD)
}

/// Three tasks, one of them done.
pub(in crate::view) fn story_quick_start(kit: &Kit) -> El {
    let task = QuickStartTask::new;
    let tasks = [
        task("name", "Name your shop", "", "").done(true),
        task(
            "goods",
            "Add your first good",
            "Customers see it at once.",
            "Add a good",
        ),
        task("team", "Invite your team", "Up to five people.", "Invite"),
    ];
    let list = QuickStart::<()>::new("quick-start", "First steps", &tasks);
    col().w(VIEW[0]).child(list.build(kit))
}

/// The width of a card, in points.
const CARD: f32 = 340.0;
