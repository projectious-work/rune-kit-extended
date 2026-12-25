//! What the stories of the resource, calendar and roadmap views show; the story catalogue knows
//! no model.

use rune::{El, col, text};
use rune_kit::Kit;

use super::common::Heights;
use super::{
    CalendarState, CalendarView, CapacityState, CapacityView, NetworkState, NetworkView,
    ResourceState, ResourceView, RoadmapState, RoadmapView,
};
use crate::model::base::{Id, ModelError};
use crate::model::plan::{Assignment, CapacityRules, Critical, Dependency, Plan, Resource, Task};
use crate::model::time::{Date, Zone};

/// The sizes of the stories.
const RESOURCES: [f32; 2] = [388.0, 200.0];
const CALENDAR: [f32; 2] = [388.0, 480.0];
const ROADMAP: [f32; 2] = [388.0, 320.0];
const CAPACITY: [f32; 2] = [388.0, 200.0];
/// The room for the names beside the cells and lanes of a story.
const NETWORK: [f32; 2] = [388.0, 160.0];
const NAMES: f32 = 168.0;
const LANES: f32 = 140.0;

/// A day of 2026, counted from 2 March, a Monday.
fn day(n: i64) -> Result<Date, ModelError> {
    let first = Date::new(2026, 3, 2).map(Date::day_number);
    let found = first.and_then(|first| Date::from_day_number(first + n));
    found.ok_or(ModelError::InvalidDomain)
}

/// Two phases and two people, one of whom has more than a day's work on some days.
fn plan() -> Result<Plan, ModelError> {
    let id = |name: &str| Id::new(name);
    let task = |name: &str, title: &str, from, to, parent: &str| {
        let task = Task::days(id(name), title, day(from)?, day(to)?);
        Ok::<_, ModelError>(task.parent(id(parent)))
    };
    let tasks = vec![
        Task::group(id("design"), "Design"),
        task("research", "Research", 0, 5, "design")?,
        task("sketches", "Sketches", 1, 10, "design")?,
        Task::milestone(id("approval"), "Approval", day(14)?).parent(id("design")),
        Task::group(id("build"), "Build"),
        task("interface", "Interface", 15, 40, "build")?,
    ];
    let share =
        |n: &str, task: &str, who: &str, part| Assignment::share(id(n), id(task), id(who), part);
    let work = vec![
        share("1", "research", "mira", 750),
        share("2", "sketches", "mira", 500),
        share("3", "interface", "noor", 1_000),
    ];
    let people = vec![
        Resource::new(id("mira"), "Mira Vale", 480),
        Resource::new(id("noor"), "Noor Hale", 360),
    ];
    Plan::new(tasks, Vec::new())?.with_resources(people, work)
}

fn framed(size: [f32; 2], kit: &Kit, content: Result<El, ModelError>) -> El {
    let content = content.unwrap_or_else(|error| text(error.to_string()));
    col()
        .size(size[0], size[1])
        .fill(kit.c.bg_base)
        .child(content)
}

/// Resources with an over-allocation, for the stories.
pub(in crate::view) fn story_resources(kit: &Kit) -> El {
    let view = plan().map(|plan| {
        let mut state = ResourceState::new("story-resources", plan, Zone::utc());
        // A story has no input, which would tell the view its room.
        let size = [RESOURCES[0] - NAMES, RESOURCES[1]];
        state.resize(size, Heights::of(kit).resource);
        ResourceView::<ResourceState>::new("Team", |s| s, |s| s).picture(&state, kit)
    });
    framed(RESOURCES, kit, view)
}

/// Utilization by week with an over-allocation, for the stories.
pub(in crate::view) fn story_capacity(kit: &Kit) -> El {
    let view = plan().and_then(|plan| {
        let rules = CapacityRules::default();
        let mut state = CapacityState::new("story-capacity", plan, Zone::utc(), rules)?;
        let size = [CAPACITY[0] - NAMES, CAPACITY[1]];
        state.resize(size, Heights::of(kit).resource);
        let view = CapacityView::<CapacityState>::new("Capacity", |s| s, |s| s);
        Ok(view.picture(&state, kit))
    });
    framed(CAPACITY, kit, view)
}

/// A month with more on some days than there is room for, for the stories.
pub(in crate::view) fn story_calendar(kit: &Kit) -> El {
    let view = plan().map(|plan| {
        let mut state = CalendarState::new("story-calendar", plan, Zone::utc());
        state.size = [CALENDAR[0], CALENDAR[1] - Heights::of(kit).head];
        CalendarView::<CalendarState>::new("Project calendar", |s| s, |s| s).picture(&state, kit)
    });
    framed(CALENDAR, kit, view)
}

/// The lanes of the two phases, for the stories.
pub(in crate::view) fn story_roadmap(kit: &Kit) -> El {
    let view = plan().map(|plan| {
        let mut state = RoadmapState::new("story-roadmap", plan, Zone::utc());
        let high = Heights::of(kit);
        let size = [ROADMAP[0] - LANES, ROADMAP[1] - high.head];
        state.resize(size, high.road);
        RoadmapView::<RoadmapState>::new("Roadmap", |s| s, |s| s).picture(&state, kit)
    });
    framed(ROADMAP, kit, view)
}

/// A task with two that follow it; the way to one of them is critical.
fn network_plan() -> Result<(Plan, Critical), ModelError> {
    let id = |name: &str| Id::new(name);
    let task = |name: &str, title: &str, from, to| {
        Ok::<_, ModelError>(Task::days(id(name), title, day(from)?, day(to)?))
    };
    let tasks = vec![
        task("research", "Research", 0, 5)?.progress(1.0),
        task("sketches", "Sketches", 7, 12)?.progress(0.5),
        Task::milestone(id("approval"), "Approval", day(14)?),
    ];
    let link = |name: &str, to: &str| Dependency::new(id(name), id("research"), id(to));
    let links = vec![link("1", "sketches"), link("2", "approval")];
    let critical = Critical {
        tasks: ["research", "sketches"].into_iter().map(id).collect(),
        links: ["1"].into_iter().map(id).collect(),
    };
    Ok((Plan::new(tasks, links)?, critical))
}

/// A network with a critical way, for the stories.
pub(in crate::view) fn story_network(kit: &Kit) -> El {
    let view = network_plan().and_then(|(plan, critical)| {
        let mut state = NetworkState::new("story-network", plan, Zone::utc())?;
        state.set_critical(critical)?;
        state.resize(NETWORK, Heights::of(kit).head);
        // Far enough for two layers beside each other.
        state.zoom_by(-2);
        let view = NetworkView::<NetworkState>::new("Task network", |s| s, |s| s);
        Ok(view.picture(&state, kit))
    });
    framed(NETWORK, kit, view)
}
