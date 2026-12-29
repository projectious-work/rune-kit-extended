//! The texts of the details of a plan in the Gantt view (`gantt-view`, `gantt-editing`). The `Kit`
//! carries them beside [`Messages`](super::Messages), so a host replaces them the same way.

use rune_kit::{Kit, KitExt};

/// Makes a group of texts from a table: the description of each text, its field and its English
/// default stand together, so that none can be forgotten.
macro_rules! texts {
    ($(#[$about:meta])+ $name:ident { $($(#[$doc:meta])+ $field:ident: $text:literal,)+ }) => {
        $(#[$about])+
        #[derive(Clone, Debug, PartialEq)]
        pub struct $name {
            $($(#[$doc])+ pub $field: String,)+
        }

        impl Default for $name {
            fn default() -> $name {
                $name {
                    $($field: $text.into(),)+
                }
            }
        }

        impl KitExt for $name {
            fn derive(_: &Kit) -> $name {
                $name::default()
            }
        }
    };
}

texts! {
    /// What the Gantt view says about the critical path.
    GanttDetailMessages {
        /// The switch that shows the critical path.
        critical: "Critical path",
        /// Why no critical path is shown, though the host asks for one.
        no_critical: "The critical path cannot be calculated for this plan",
        /// How many tasks are critical, as part of the summary of the view; knows `{count}`.
        critical_count: "critical: {count}",
        /// The deadline of a task; knows `{date}`.
        deadline: "deadline {date}",
        /// A deadline that is over before the task ends; knows `{date}` and `{days}`.
        late: "deadline {date} missed by {days}",
        /// A constraint; knows `{date}`.
        start_no_earlier: "start no earlier than {date}",
        /// A constraint; knows `{date}`.
        start_no_later: "start no later than {date}",
        /// A constraint; knows `{date}`.
        start_on: "start on {date}",
        /// A constraint; knows `{date}`.
        finish_no_earlier: "finish no earlier than {date}",
        /// A constraint; knows `{date}`.
        finish_no_later: "finish no later than {date}",
        /// A constraint; knows `{date}`.
        finish_on: "finish on {date}",
        /// A constraint that the dates of the task do not keep; knows `{constraint}`.
        broken: "{constraint}, not kept",
        /// Into how many parts the pauses split a task; knows `{count}`.
        parts: "split into {count} parts",
        /// The button that splits a task by a pause.
        split: "Split",
        /// The button that removes a pause of a task.
        join: "Join",
        /// The button that sets the deadline of a task.
        set_deadline: "Deadline",
        /// The button that sets the constraint of a task.
        set_constraint: "Constraint",
        /// The button that makes a new pause shorter.
        shorter: "Shorter",
        /// The button that makes a new pause longer.
        longer: "Longer",
        /// The button that clears a deadline or a constraint.
        clear: "Clear",
        /// The keys of these actions, after those of the others.
        keys: "X split, J join, D deadline, C constraint",
        /// The preview of a split; knows `{title}` and `{when}`.
        preview_split: "{title}: pause {when}",
        /// The preview of a removed pause; knows `{title}` and `{when}`.
        preview_join: "{title}: without the pause {when}",
        /// The preview of a deadline; knows `{title}` and `{value}`.
        preview: "{title}: {value}",
        /// The preview without a deadline; knows `{title}`.
        preview_no_deadline: "{title}: no deadline",
        /// The preview without a constraint; knows `{title}`.
        preview_no_constraint: "{title}: no constraint",
        /// Why a group of the view cannot be changed; knows `{title}`.
        no_group: "{title} is a group of this view and no task of the plan",
        /// Why a task cannot be split; knows `{title}`.
        no_split: "{title} is too short to be split",
        /// Why there is nothing to join; knows `{title}`.
        no_pauses: "{title} has no pause to remove",
    }
}
