//! What the stories of the notices show, at a fixed time.

use rune::{El, col};
use rune_kit::Kit;

use super::{
    Activity, ActivityHistory, ActivityState, Notice, NoticeCenter, NoticeClock, NoticeLevel,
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
