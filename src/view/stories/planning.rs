//! The stories of the resource, calendar and roadmap views (`planning-views`) and of the network
//! (`task-network`).

use rune::{El, col};
use rune_kit::Kit;

use super::Story;
use crate::view::planning::{
    story_calendar, story_capacity, story_network, story_resources, story_roadmap,
};
use crate::view::tokens::measures;

fn page(kit: &Kit, content: El) -> El {
    col()
        .padding(measures(kit).space.page)
        .fill(kit.c.bg_base)
        .child(content)
}

fn resources(kit: &Kit) -> El {
    page(kit, story_resources(kit))
}

fn capacity(kit: &Kit) -> El {
    page(kit, story_capacity(kit))
}

fn calendar(kit: &Kit) -> El {
    page(kit, story_calendar(kit))
}

fn roadmap(kit: &Kit) -> El {
    page(kit, story_roadmap(kit))
}

fn network(kit: &Kit) -> El {
    page(kit, story_network(kit))
}

pub(super) fn stories() -> Vec<Story> {
    let story = |id, component, variant, build: fn(&Kit) -> El| Story {
        id,
        component,
        variant,
        states: &["data"],
        feature: "planning",
        fixture: "a made-up project with two people",
        seed: 0,
        controls: &[],
        expected: &[],
        build,
    };
    vec![
        Story {
            states: &["data", "over-allocated"],
            expected: &[("grid", "Team"), ("column-header", "Resource")],
            ..story("planning.resources.day", "ResourceView", "day", resources)
        },
        Story {
            states: &["data", "over-allocated"],
            expected: &[("grid", "Capacity"), ("column-header", "Resource")],
            ..story("planning.capacity.week", "CapacityView", "week", capacity)
        },
        Story {
            states: &["data", "milestone"],
            expected: &[("grid", "Project calendar"), ("column-header", "Mon")],
            ..story("planning.calendar.month", "CalendarView", "month", calendar)
        },
        Story {
            states: &["data", "milestone"],
            expected: &[("grid", "Roadmap"), ("row-header", "Design")],
            ..story("planning.roadmap.month", "RoadmapView", "month", roadmap)
        },
        Story {
            states: &["data", "milestone", "critical"],
            fixture: "a made-up project of five tasks",
            expected: &[("list-box", "Task network")],
            ..story(
                "planning.network.default",
                "NetworkView",
                "default",
                network,
            )
        },
    ]
}
