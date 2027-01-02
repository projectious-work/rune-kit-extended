//! The texts of the editor for rules (`rule-editor`).

use rune_kit::{Kit, KitExt};

use super::texts::texts;

texts! {
    /// What the editor for rules shows. A host replaces it with `Kit::with_ext`. The conditions have
    /// texts of their own in [`ConditionMessages`](super::ConditionMessages).
    RuleMessages {
        /// The name of the editor.
        rule: "Rule",
        /// The heading of what starts the rule.
        when: "When",
        /// The heading of the conditions.
        only_if: "If",
        /// The heading of what is done when the conditions hold.
        then: "Then",
        /// The heading of what is done when they do not hold.
        otherwise: "Otherwise",
        /// Stands below the conditions while there is none.
        always: "Without a condition, the actions are always done.",
        /// The choice of what starts the rule.
        trigger: "Trigger",
        /// Stands in that choice while nothing is chosen.
        choose_trigger: "Choose what starts the rule",
        /// A trigger or an action that is not there any more; `{label}` is its identity.
        gone: "{label} (no longer exists)",
        /// A field that may stay empty; `{label}` is its name.
        optional: "{label} (optional)",
        /// The button that adds an action.
        add_action: "Add action",
        /// A step that has conditions of its own.
        branch: "Branch with conditions",
        /// The name of a step; knows `{number}` and `{label}`.
        step: "Step {number}: {label}",
        /// The button that opens what can be done with a step; knows `{label}`.
        step_options: "Options for {label}",
        /// Moves a step one place up.
        move_up: "Move up",
        /// Moves a step one place down.
        move_down: "Move down",
        /// Makes a copy of a step behind it.
        duplicate: "Duplicate",
        /// Takes a step away.
        remove: "Remove",
        /// The button that puts a value of the trigger into a field; `{label}` is the field.
        insert_value: "Insert value into {label}",
        /// What this button shows.
        insert_short: "Insert value",
        /// The button that lets a field take a value of the trigger; `{label}` is the field.
        use_value: "Use a value for {label}",
        /// What this button shows.
        use_short: "Use value",
        /// The button that takes this value out again; knows `{value}` and `{label}`.
        clear_value: "Enter {label} yourself instead of {value}",
        /// No trigger is chosen.
        no_trigger: "Choose what starts the rule.",
        /// The trigger does not exist any more.
        unknown_trigger: "This trigger no longer exists. Choose another one.",
        /// The action does not exist any more.
        unknown_action: "This action no longer exists. Remove the step.",
        /// A rule or branch does nothing.
        no_steps: "Add at least one action.",
        /// There are steps for otherwise, but no condition.
        never_reached: "Without a condition, these actions are never done. Add a condition or remove them.",
        /// A field has to be filled in.
        required: "Enter a value",
        /// The action has no such field any more; `{label}` is its identity.
        unknown_field: "The field “{label}” no longer exists. Its value is not used.",
        /// The button that takes the value of such a field away.
        drop_field: "Remove this value",
        /// The trigger does not bring this value any more; `{label}` is its identity.
        unknown_value: "The value “{label}” no longer exists. Choose another one.",
        /// What is entered is no value of the field.
        unfit_value: "This value does not fit here. Choose another one.",
        /// The heading of the trial run.
        trial: "Trial run",
        /// Says what a trial run does.
        trial_about: "Shows what the rule would do for an example. Nothing is carried out.",
        /// The choice of an example.
        example: "Example",
        /// Stands in that choice while nothing is chosen.
        choose_example: "Choose an example",
        /// The button that starts a trial run.
        try_it: "Try the rule",
        /// The trial run is not done yet.
        trying: "The rule is being tried…",
        /// The rule or the example is another one than that of the result.
        trial_old: "The rule has changed since the last trial run.",
        /// No action would be done.
        trial_none: "No action would be carried out.",
        /// One action would be done.
        trial_one: "One action would be carried out.",
        /// Several actions would be done; knows `{count}`.
        trial_many: "{count} actions would be carried out.",
        /// Some of them could not be done; knows `{count}`.
        trial_fails: "Could not be carried out: {count}",
        /// A test held, and the example has no value to show.
        held: "Holds",
        /// A test held; `{value}` is what the example has.
        held_with: "Holds: the value is {value}",
        /// A test did not hold, and the example has no value to show.
        failed: "Does not hold",
        /// A test did not hold; `{value}` is what the example has.
        failed_with: "Does not hold: the value is {value}",
        /// The conditions of a branch held.
        branch_held: "The conditions hold.",
        /// The conditions of a branch did not hold.
        branch_failed: "The conditions do not hold.",
        /// What a step would do; knows `{deed}`.
        would: "Would: {deed}",
        /// Why a step could not be done; knows `{reason}`.
        cannot: "Could not: {reason}",
        /// A step would not be done.
        not_reached: "Would not be carried out",
        /// What starts the rule, in its sentence; knows `{trigger}`.
        say_when: "when {trigger}",
        /// The conditions in the sentence; knows `{conditions}`.
        say_if: "if {conditions}",
        /// The steps in the sentence; knows `{steps}`.
        say_then: "then {steps}",
        /// The steps in the sentence of a rule with neither trigger nor conditions; knows `{steps}`.
        say_always: "always {steps}",
        /// The other steps in the sentence; knows `{steps}`.
        say_otherwise: "otherwise {steps}",
        /// Joins two steps in the sentence.
        say_next: " and then ",
        /// Stands for no steps in the sentence.
        say_nothing: "do nothing",
        /// Stands for what is not chosen yet.
        say_open: "…",
    }
}
