//! The texts of creating, naming, deleting and arranging tasks, and of moving them in the roadmap
//! and the calendar (`gantt-editing`, `planning-views`). The `Kit` carries them beside
//! [`Messages`](super::Messages), so a host replaces them the same way.

use rune_kit::{Kit, KitExt};

use super::texts::texts;

texts! {
    /// What the views of a plan say while tasks are created, named, deleted, arranged and moved.
    PlanEditMessages {
        /// The button that creates a task.
        new_task: "New task",
        /// The button that creates a milestone.
        new_milestone: "New milestone",
        /// The button that changes the title of a task.
        rename: "Rename",
        /// The button that deletes a task with its parts.
        delete: "Delete task",
        /// The button that makes a task a part of the one before it.
        deeper: "Indent",
        /// The button that takes a task out of the one that it is part of.
        higher: "Outdent",
        /// The button that moves a task before the one before it.
        earlier: "Move up",
        /// The button that moves a task behind the one after it.
        later: "Move down",
        /// The keys that create a milestone, as they stand on keyboards.
        milestone_key: "Shift+N",
        /// The keys that arrange a task, before the arrow.
        arrange_key: "Alt+Shift+",
        /// The keys of editing where tasks can be created and arranged.
        keys: "N new task, R rename, Delete deletes the task, Alt and Shift with an arrow arrange it, M move, S start, E end, P progress, L link, U deletes a link",
        /// The name of the field for the title of a task.
        title: "Title of the task",
        /// What a new task asks for.
        naming_new: "Title of the new task",
        /// What a task that gets another title asks for; knows `{title}`.
        naming: "New title of {title}",
        /// A change of a title; knows `{before}` and `{after}`.
        renamed: "{before} is called {after}",
        /// A new task; knows `{title}`.
        created: "{title} is new",
        /// A deleted task; knows `{title}`.
        deleted: "{title} is deleted",
        /// A deleted task with parts; knows `{title}` and `{count}`.
        deleted_parts: "{title} is deleted, with parts: {count}",
        /// The new place of a task within another one; knows `{title}` and `{parent}`.
        placed_in: "{title} in {parent}",
        /// The new place of a task that is part of none; knows `{title}`.
        placed_top: "{title} on the top level",
        /// What a new place stands before; knows `{place}` and `{next}`.
        placed_before: "{place}, before {next}",
        /// What a task that is held over no place asks for; knows `{title}`.
        placing: "{title}: drop it on or between tasks",
        /// Why a task cannot be arranged further; knows `{title}`.
        no_place: "{title} cannot go further that way",
        /// Why nothing can be arranged while tasks are shown by groups.
        no_tree: "Tasks are shown by groups. Show the plan itself to create or arrange tasks",
        /// The lane that a task moves to; knows `{title}` and `{lane}`.
        to_lane: "{title} to {lane}",
        /// The button that takes the lane above.
        lane_before: "Lane above",
        /// The button that takes the lane below.
        lane_after: "Lane below",
        /// The keys that move a task in the roadmap.
        roadmap_keys: "M move, S start, E end; then Left and Right change the days, Up and Down the lane, Enter proposes, Escape cancels",
        /// The keys that move a task in the calendar.
        calendar_keys: "V move, S start, E end; then the arrows change the days, Enter proposes, Escape cancels",
    }
}
