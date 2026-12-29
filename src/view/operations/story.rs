//! The pictures of this module for the catalogue of stories. They take no input: a handler of a view
//! expects the state in the host, which a story has not.

use rune::{El, col};
use rune_kit::Kit;

use super::{
    LogState, LogView, Resource, ResourceCatalog, ResourceState, ResourceStatus, StatusCard, Usage,
};
use crate::model::log::{LogEntry, LogLevel, LogLimits};
use crate::view::tokens::measures;

/// Room for a view that fills its place, in rows.
const HEIGHT: f32 = 14.0;

fn place(kit: &Kit, view: El) -> El {
    col()
        .w_full()
        .h(measures(kit).size.row * HEIGHT)
        .child(view)
        .inert()
}

pub(in crate::view) fn story_log(kit: &Kit) -> El {
    let mut state = LogState::new("story-log", LogLimits::default());
    for (level, time, source, text) in [
        (LogLevel::Info, "09:14:02", "api", "Started"),
        (LogLevel::Debug, "09:14:03", "api", "Connection opened"),
        (LogLevel::Warning, "09:14:07", "mail", "Slow answer"),
        (LogLevel::Error, "09:14:09", "mail", "No answer\n  at send"),
    ] {
        state.push(&LogEntry::new(level, text).time(time).source(source));
    }
    state.select(Some(4));
    let view = LogView::new(|s: &LogState| s, |s: &mut LogState| s).still();
    place(kit, view.build(&state, kit))
}

pub(in crate::view) fn story_catalog(kit: &Kit) -> El {
    let mut state = ResourceState::new("story-resources");
    let resources = vec![
        Resource::new("web", "shop-web", "Service", ResourceStatus::Healthy)
            .place("Frankfurt")
            .usage(Usage::new("CPU", 0.34, "34 %")),
        Resource::new("db", "orders", "Database", ResourceStatus::Degraded)
            .note("Copies are late")
            .usage(Usage::new("Storage", 0.93, "93 %")),
    ];
    // Two identities that differ are never refused.
    let _ = state.set_resources(resources);
    let view = ResourceCatalog::new(|s: &ResourceState| s, |s: &mut ResourceState| s).still();
    let queue = StatusCard::new("queue", "Waiting jobs", "1,204", ResourceStatus::Degraded)
        .note("Twice as many as an hour ago");
    col()
        .self_stretch()
        .gap(measures(kit).space.section)
        .child(queue.build(kit).w_full())
        .child(place(kit, view.build(&state, kit)))
}
