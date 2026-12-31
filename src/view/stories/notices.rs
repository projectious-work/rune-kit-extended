//! The stories of the notices: the notification center (`notification-center`) and the activity
//! history (`activity-history`), a step of a tour and a quick start (`guided-tours`). They are pictures and take no input.

use rune::El;
use rune_kit::Kit;

use super::Story;
use crate::view::notices::{story_activity, story_center, story_quick_start, story_tour};
use crate::view::tokens::measures;

pub(super) fn stories() -> Vec<Story> {
    let story = |id, component, build: fn(&Kit) -> El| Story {
        id,
        component,
        variant: "days",
        states: &[],
        feature: "notices",
        fixture: "fixed values",
        seed: 0,
        controls: &[],
        expected: &[],
        build,
    };
    vec![
        Story {
            states: &["unread", "read", "success", "error", "with an action"],
            expected: &[("region", "Notifications"), ("list", "Today")],
            ..story("notices.center.days", "NoticeCenter", |kit| {
                page(kit, story_center(kit))
            })
        },
        Story {
            states: &["two people", "with something to open"],
            expected: &[("region", "Activities"), ("button", "Open Rye bread")],
            ..story("notices.activity.days", "ActivityHistory", |kit| {
                page(kit, story_activity(kit))
            })
        },
        Story {
            variant: "step",
            states: &["second of four steps"],
            expected: &[("heading", "Find an order"), ("button", "Next")],
            ..story("notices.tour.step", "Tour", |kit| {
                page(kit, story_tour(kit))
            })
        },
        Story {
            variant: "tasks",
            states: &["done", "next", "open"],
            expected: &[("region", "First steps"), ("button", "Add a good")],
            ..story("notices.quick-start.tasks", "QuickStart", |kit| {
                page(kit, story_quick_start(kit))
            })
        },
    ]
}

/// The ground that a story stands on.
fn page(kit: &Kit, content: El) -> El {
    rune::col()
        .padding(measures(kit).space.page)
        .fill(kit.c.bg_base)
        .child(content)
}
