//! What the stories of the Gantt view show; the story catalogue knows no model.
//!
//! A story is built from a `Kit` alone, so its plan is made here and its view takes no input: a
//! handler of a view expects the state in the host, which a story has not.

use rune::{El, col, text};
use rune_kit::Kit;

use super::{GanttState, GanttView};
use crate::model::base::{Id, ModelError};
use crate::model::plan::{Dependency, Plan, Task};
use crate::model::plot::PlotInput;
use crate::model::time::{Date, Zone};

/// The size of the story, of its tree and of its axis within.
const VIEW: [f32; 2] = [388.0, 300.0];
const TREE: f32 = 150.0;
const AXIS: [f32; 2] = [224.0, 190.0];

fn plan() -> Result<Plan, ModelError> {
    // Days of March 2026; each exists.
    let day = |d| Date::new(2026, 3, d).ok_or(ModelError::InvalidDomain);
    let task = |id: &str, title: &str, from, to| {
        Ok::<_, ModelError>(Task::days(Id::new(id), title, day(from)?, day(to)?))
    };
    let tasks = vec![
        task("research", "Research", 2, 6)?.progress(1.0),
        Task::group(Id::new("build"), "Build"),
        task("design", "Design", 6, 11)?
            .parent(Id::new("build"))
            .progress(0.6),
        task("code", "Code", 11, 15)?.parent(Id::new("build")),
        Task::milestone(Id::new("release"), "Release", day(16)?),
    ];
    let link =
        |id: &str, from: &str, to: &str| Dependency::new(Id::new(id), Id::new(from), Id::new(to));
    let links = vec![
        link("a", "research", "design"),
        link("b", "design", "code"),
        link("c", "code", "release"),
    ];
    Plan::new(tasks, links)
}

fn state() -> Result<GanttState, ModelError> {
    let mut state = GanttState::new("gantt", plan()?, Zone::utc());
    // A story has no input, which would tell the axis its size.
    state.apply(PlotInput::Resize {
        width: AXIS[0],
        height: AXIS[1],
        scale: 1.0,
    });
    state.wide = VIEW[0];
    Ok(state)
}

fn drawn(kit: &Kit, editable: bool) -> El {
    let mut state = match state() {
        Ok(state) => state,
        Err(error) => return text(error.to_string()),
    };
    if editable {
        // The grips stand at the current task.
        state.go_to(&Id::new("design"));
    }
    let view = GanttView::<GanttState>::new("Schedule", |s| s, |s| s)
        .tree_width(TREE)
        .editable(editable)
        .still()
        .build(&state, kit);
    col().size(VIEW[0], VIEW[1]).child(view.inert())
}

/// A plan to read, for the stories.
pub(in crate::view) fn story_gantt(kit: &Kit) -> El {
    drawn(kit, false)
}

/// A plan whose current task can be changed, for the stories.
pub(in crate::view) fn story_gantt_editing(kit: &Kit) -> El {
    drawn(kit, true)
}
