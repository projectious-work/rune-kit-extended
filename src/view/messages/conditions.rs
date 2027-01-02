//! The texts of conditions on values of the host (`rule-editor`).

use rune_kit::{Kit, KitExt};

use super::texts::texts;

texts! {
    /// What the editor for conditions shows. A host replaces it with `Kit::with_ext`.
    ConditionMessages {
        /// The name of the editor.
        conditions: "Conditions",
        /// A group whose conditions all have to hold.
        match_all: "All of these hold",
        /// A group of which one condition has to hold.
        match_any: "At least one of these holds",
        /// The choice between the two.
        match_by: "How the conditions combine",
        /// The button that adds a condition.
        add: "Add condition",
        /// The button that adds a group.
        add_group: "Add group",
        /// The button that removes a condition; `{label}` is the condition.
        remove: "Remove: {label}",
        /// The button that removes a group.
        remove_group: "Remove group",
        /// The choice of a field.
        field: "Field",
        /// The choice of a comparison.
        operator: "Comparison",
        /// The entry of a value.
        value: "Value",
        /// What no condition says.
        none: "No conditions",
        /// Stands for a value that is not entered yet.
        open: "…",
        /// The condition needs a value.
        no_value: "Enter a value",
        /// The entered text is no number.
        no_number: "Enter a number",
        /// The field does not exist any more; `{label}` is its identity.
        unknown_field: "The field “{label}” no longer exists. Choose another one.",
        /// The field has another kind now.
        unfit_operator: "This field cannot be compared like this. Choose another comparison.",
        /// The value is none of the field, such as an option that was removed.
        unfit_value: "This field no longer has this value. Choose another one.",
        /// A field or option that is not there any more, in its list; knows `{label}`.
        gone: "{label} (no longer exists)",
        /// Yes, as a value.
        yes: "yes",
        /// No, as a value.
        no: "no",
        /// Joins sentences that all have to hold.
        word_and: " and ",
        /// Joins sentences of which one is enough.
        word_or: " or ",
        /// Comparison: the same value.
        op_is: "is",
        /// Comparison: another value.
        op_is_not: "is not",
        /// Comparison of text.
        op_contains: "contains",
        /// Comparison of text.
        op_contains_not: "does not contain",
        /// Comparison of numbers.
        op_at_least: "is at least",
        /// Comparison of numbers.
        op_at_most: "is at most",
        /// Comparison of days.
        op_from: "is on or after",
        /// Comparison of days.
        op_until: "is on or before",
        /// Nothing is there.
        op_missing: "is empty",
        /// Anything is there.
        op_present: "is not empty",
    }
}
