//! The texts of the additions to the grid: details, trees, conditions, views, actions, entry into
//! blocks and formats.

use rune_kit::{Kit, KitExt};

macro_rules! texts {
    ($($(#[$doc:meta])+ $field:ident: $text:literal,)+) => {
        /// The texts of the additions to the grid, in English by default. The `Kit` carries them
        /// beside [`Messages`](super::Messages), so a host replaces them once with `Kit::with_ext`.
        #[derive(Clone, Debug, PartialEq)]
        pub struct GridTexts {
            $($(#[$doc])+ pub $field: String,)+
        }

        impl Default for GridTexts {
            fn default() -> GridTexts {
                GridTexts {
                    $($field: $text.into(),)+
                }
            }
        }
    };
}

texts! {
    /// The word for a value that is true.
    yes: "Yes",
    /// The word for a value that is false.
    no: "No",
    /// The button that makes the values of a card large enough to change them by finger; `{label}`
    /// is the card. The button shows [`card_edit_short`](GridTexts::card_edit_short).
    card_edit: "Edit {label}",
    /// What that button shows.
    card_edit_short: "Edit",
    /// The same button of the card whose values can be changed.
    card_done: "Done with {label}",
    /// What it shows then.
    card_done_short: "Done",
    /// The details below a row; `{label}` is the row.
    details: "Details of {label}",
    /// The box that ticks a row; `{label}` is the row.
    tick_row: "Select {label}",
    /// The box that ticks every shown row.
    tick_all: "Select all shown rows",
    /// The title of the column with the boxes.
    ticks: "Selection",
    /// The button that takes a row out of the pinned ones; `{label}` is the row.
    unpin: "Unpin {label}",
    /// The pinned row; `{label}` is the row.
    pinned: "Pinned: {label}",

    /// The size of a block; `{rows}` and `{columns}` are numbers.
    block: "{rows} × {columns} cells",
    /// How many cells of a block have a value; `{count}` is the number.
    block_filled: "Filled: {count}",
    /// The sum of a block.
    block_sum: "Sum: {value}",
    /// The mean of a block.
    block_mean: "Mean: {value}",
    /// The bar below the table.
    block_bar: "Selected cells",
    /// The button that fills a block from its first row.
    fill_down: "Fill down",
    /// The button that fills a block from its first column.
    fill_right: "Fill right",
    /// The button that empties a block.
    fill_clear: "Empty",
    /// The button after which a tap moves the other corner of the block.
    fill_extend: "Extend selection",
    /// The button that asks for a chart of the block.
    fill_chart: "Chart",
    /// Why a proposal was refused, where one cell has a reason.
    refused_one: "Not accepted: {reason}",
    /// Why a proposal was refused; `{count}` is the number of cells.
    refused_many: "{count} cells are not accepted. {reason}",
    /// Why an entry into rows of a provider that are not there is refused.
    not_loaded: "Some of these rows are not loaded yet.",
    /// Why a block makes no chart: it has no numbers.
    chart_no_numbers: "A chart needs at least one column of numbers.",
    /// Why a block makes no chart: too many rows.
    chart_rows: "These are too many rows for one chart.",
    /// Why a block makes no chart: too many columns of numbers.
    chart_series: "These are too many columns for one chart.",
    /// The title of a chart of one column by another.
    chart_title: "{series} by {label}",
    /// The title of a chart of rows without names.
    chart_title_plain: "{series}",
    /// The title of the axis that numbers the rows.
    chart_row: "Row",

    /// The conditions of a filter.
    conditions: "Conditions",
    /// A group whose conditions all have to be true.
    match_all: "All of these are true",
    /// A group of which one condition has to be true.
    match_any: "At least one of these is true",
    /// The choice between the two.
    match_by: "How the conditions combine",
    /// The button that adds a condition.
    condition_add: "Add condition",
    /// The button that adds a group.
    condition_add_group: "Add group",
    /// The button that removes a condition; `{label}` is the condition.
    condition_remove: "Remove: {label}",
    /// The button that removes a group.
    condition_remove_group: "Remove group",
    /// The button that removes every condition.
    condition_clear: "Remove all conditions",
    /// The choice of a column.
    condition_column: "Column",
    /// The choice of a comparison.
    condition_operator: "Comparison",
    /// The field of a value.
    condition_value: "Value",
    /// What an incomplete condition says.
    condition_open: "Has no effect yet: enter a value",
    /// What a value that the column cannot read says.
    condition_unread: "The column has no such value",
    /// How many rows a condition would leave by itself.
    condition_rows: "{count} of {all} rows",
    /// How many rows are left.
    condition_result: "Shows {count} of {all} rows",
    /// What no condition says.
    condition_none: "No conditions: every row is shown",
    /// Joins sentences of which all are true.
    word_and: " and ",
    /// Joins sentences of which one is true.
    word_or: " or ",
    /// Comparison: the value is one of the list.
    op_is: "is",
    /// Comparison: the value is none of the list.
    op_is_not: "is not",
    /// Comparison of text.
    op_contains: "contains",
    /// Comparison of text.
    op_contains_not: "does not contain",
    /// Comparison of numbers.
    op_at_least: "is at least",
    /// Comparison of numbers.
    op_at_most: "is at most",
    /// Comparison of dates.
    op_from: "is on or after",
    /// Comparison of dates.
    op_until: "is on or before",
    /// The cell is empty.
    op_missing: "is empty",
    /// The cell has a value.
    op_present: "is not empty",

    /// The saved views.
    views: "Saved views",
    /// The name of a view that the arrangement differs from.
    view_changed: "{label}, changed",
    /// The button that keeps the arrangement in the chosen view.
    view_replace: "Update “{label}”",
    /// The button that keeps the arrangement in a new view.
    view_save: "Save as new view",
    /// The button that brings the chosen view back.
    view_reset: "Discard changes",
    /// The button that removes the chosen view.
    view_remove: "Delete “{label}”",
    /// The button that really removes it.
    view_remove_sure: "Delete “{label}” now",
    /// The button that renames the chosen view.
    view_rename: "Rename “{label}”",
    /// The field for the name of a view.
    view_name: "Name of the view",
    /// Keeps the name.
    view_keep: "Save",
    /// Leaves everything as it is.
    view_cancel: "Cancel",
    /// The name is empty.
    view_name_empty: "Enter a name.",
    /// The name is too long.
    view_name_long: "The name is too long.",
    /// The name is taken.
    view_name_taken: "Another view has this name.",
    /// The view named columns that the table does not have.
    view_lost: "This view uses columns that the table no longer has. They are left out.",
    /// The grid cannot show the view.
    view_unusable: "This view cannot be shown. The table stays as it is.",

    /// How many rows are selected.
    bulk_selected: "{count} selected",
    /// The actions on the selected rows.
    bulk_actions: "Actions for the selected rows",
    /// The button that empties the selection.
    bulk_none: "Clear selection",
    /// The heading of what an action will do; `{label}` is the action.
    bulk_preview: "{label}: what will change",
    /// How many rows change.
    bulk_changed: "{count} of {all} rows change",
    /// How many rows go.
    bulk_removed: "{count} of {all} rows are deleted",
    /// How many rows stay as they are, and why.
    bulk_left_out: "{count} stay as they are: {reason}",
    /// Nothing would change.
    bulk_nothing: "This changes none of the selected rows.",
    /// One change.
    bulk_change: "{row}, {column}: {before} → {after}",
    /// One row that goes.
    bulk_remove: "{row} is deleted",
    /// How many more changes there are.
    bulk_more: "and {count} more",
    /// Carries the action out; `{label}` is the action and `{count}` the number of rows.
    bulk_confirm: "{label} ({count})",
    /// Leaves everything as it is.
    bulk_cancel: "Cancel",
    /// The rows changed since the preview was made.
    bulk_outdated: "The rows have changed since. Look at the preview again.",
    /// Makes the preview again.
    bulk_again: "Show again",
    /// The title of the lists that arrange a pivot.
    pivot_arrange: "Arrange fields",
    /// The button that folds those lists away.
    pivot_hide: "Hide the fields",
    /// The button that shows them again.
    pivot_show: "Show the fields",
    /// What an empty list says.
    pivot_drop: "Drop a field here",
    /// The button with the menu of a field; `{label}` is the field.
    pivot_options: "Options of {label}",
    /// The button with the menu that gives a field its place; `{label}` is the field.
    pivot_add: "Add {label}",
    /// A choice of that menu.
    pivot_add_rows: "Add to rows",
    /// A choice of that menu.
    pivot_add_columns: "Add to columns",
    /// A choice of that menu.
    pivot_add_values: "Add to values",
    /// Moves a field up in its list.
    pivot_earlier: "Move up",
    /// Moves a field down in its list.
    pivot_later: "Move down",
    /// Moves a field from the rows to the columns.
    pivot_across: "Move to columns",
    /// Moves a field from the columns to the rows.
    pivot_back: "Move to rows",
    /// Takes a field out of its list.
    pivot_leave: "Remove",
}

impl KitExt for GridTexts {
    fn derive(_: &Kit) -> GridTexts {
        GridTexts::default()
    }
}
