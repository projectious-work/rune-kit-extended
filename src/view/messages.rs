//! Module `view.messages`: the texts that the library supplies (`navigation-and-states`).
//!
//! `Locale` and the formatters of numbers and dates come with the features that use them.

use rune_kit::{Kit, KitExt};

/// Every text that the library supplies, in English by default. The `Kit` carries it, so a host
/// replaces it once with `Kit::with_ext`.
#[derive(Clone, Debug, PartialEq)]
pub struct Messages {
    /// The name of the page navigation.
    pub pagination: String,
    /// The button for the page before.
    pub previous_page: String,
    /// The button for the page after.
    pub next_page: String,
    /// A page button; knows `{page}` and `{pages}`.
    pub page: String,
    /// The name of the path.
    pub breadcrumbs: String,
    /// The button that shows the hidden part of the path.
    pub more_crumbs: String,
    /// The name of the list of steps.
    pub steps: String,
    /// A step; knows `{step}`, `{steps}`, `{label}` and `{state}`.
    pub step: String,
    /// The state of a finished step.
    pub step_done: String,
    /// The state of the current step.
    pub step_current: String,
    /// The state of a step not reached yet.
    pub step_upcoming: String,
    /// The state of a step with an error.
    pub step_error: String,
    /// The title while data is loading.
    pub loading: String,
    /// The title when there is no data.
    pub empty: String,
    /// The title when a search or filter finds nothing.
    pub no_results: String,
    /// The title when loading failed.
    pub failed: String,
    /// The connection works.
    pub connection_online: String,
    /// The connection is being set up.
    pub connection_connecting: String,
    /// There is no connection.
    pub connection_offline: String,
    /// Nothing is left to save.
    pub save_saved: String,
    /// Changes on their way; knows `{count}`.
    pub save_saving: String,
    /// Changes not sent yet; knows `{count}`.
    pub save_waiting: String,
    /// Changes that could not be saved; knows `{count}`.
    pub save_failed: String,
    /// The button for another try.
    pub retry: String,
    /// The count of conflicts; knows `{count}`.
    pub conflicts: String,
    /// The heading of the user's value.
    pub conflict_mine: String,
    /// The heading of the other value.
    pub conflict_theirs: String,
    /// The button that keeps the user's value.
    pub conflict_keep_mine: String,
    /// The button that takes the other value.
    pub conflict_take_theirs: String,
    /// The name of a decision button; knows `{decision}` and `{title}`.
    pub conflict_decision: String,
    /// A refused action; knows `{action}`.
    pub permission_denied: String,
    /// The title when the session is over.
    pub session_expired: String,
    /// The button that signs in again.
    pub sign_in: String,
    /// Shown when typed text is no value of its column.
    pub grid_invalid: String,
    /// Shown when a paste does not fit.
    pub grid_paste_shape: String,
    /// Shown when a pasted text is no value of its column.
    pub grid_paste_invalid: String,
    /// Shown when a paste exceeds a limit.
    pub grid_paste_limit: String,
    /// A group; knows `{label}` and `{count}`.
    pub grid_group: String,
    /// The name of a group without a value.
    pub grid_missing: String,
    /// The name of the sign of a pending row.
    pub grid_pending: String,
    /// The button that exports the shown rows.
    pub grid_export: String,
    /// The name of the column manager.
    pub grid_columns: String,
    /// The switch of a column; knows `{label}`.
    pub grid_show: String,
    /// The switch that freezes a column; knows `{label}`.
    pub grid_freeze: String,
    /// Knows `{label}`.
    pub grid_move_earlier: String,
    /// Knows `{label}`.
    pub grid_move_later: String,
    /// The sort button of a column; knows `{label}` and `{state}`.
    pub grid_sort: String,
    /// A sort state.
    pub grid_sort_none: String,
    /// A sort state; knows `{place}`.
    pub grid_sort_ascending: String,
    /// A sort state; knows `{place}`.
    pub grid_sort_descending: String,
    /// The name of the search field.
    pub grid_search: String,
    /// The button that removes search and filters.
    pub grid_clear_filters: String,
    /// A value to filter by; knows `{label}` and `{count}`.
    pub grid_filter_value: String,
}

impl Default for Messages {
    fn default() -> Messages {
        Messages {
            pagination: "Pages".into(),
            previous_page: "Previous page".into(),
            next_page: "Next page".into(),
            page: "Page {page} of {pages}".into(),
            breadcrumbs: "Path".into(),
            more_crumbs: "Show the whole path".into(),
            steps: "Steps".into(),
            step: "Step {step} of {steps}: {label}, {state}".into(),
            step_done: "done".into(),
            step_current: "current".into(),
            step_upcoming: "not started".into(),
            step_error: "has an error".into(),
            loading: "Loading".into(),
            empty: "Nothing here yet".into(),
            no_results: "No results".into(),
            failed: "This could not be loaded".into(),
            connection_online: "Online".into(),
            connection_connecting: "Connecting".into(),
            connection_offline: "You are offline".into(),
            save_saved: "All changes saved".into(),
            save_saving: "Saving changes: {count}".into(),
            save_waiting: "Changes waiting to be saved: {count}".into(),
            save_failed: "Changes not saved: {count}".into(),
            retry: "Try again".into(),
            conflicts: "Changes in conflict: {count}".into(),
            conflict_mine: "Yours".into(),
            conflict_theirs: "Theirs".into(),
            conflict_keep_mine: "Keep mine".into(),
            conflict_take_theirs: "Take theirs".into(),
            conflict_decision: "{decision}: {title}".into(),
            permission_denied: "{action} is not available".into(),
            session_expired: "Your session has expired".into(),
            sign_in: "Sign in".into(),
            grid_invalid: "This is no valid value for the column".into(),
            grid_paste_shape: "The copied cells do not fit here".into(),
            grid_paste_invalid:
                "A copied cell is no valid value for its column. Nothing was changed.".into(),
            grid_paste_limit: "The copied text is too large".into(),
            grid_group: "{label} ({count})".into(),
            grid_missing: "No value".into(),
            grid_pending: "Waiting for confirmation".into(),
            grid_export: "Export".into(),
            grid_columns: "Columns".into(),
            grid_show: "Show {label}".into(),
            grid_freeze: "Keep {label} in view".into(),
            grid_move_earlier: "Move {label} earlier".into(),
            grid_move_later: "Move {label} later".into(),
            grid_sort: "Sort by {label}: {state}".into(),
            grid_sort_none: "not sorted".into(),
            grid_sort_ascending: "ascending, place {place}".into(),
            grid_sort_descending: "descending, place {place}".into(),
            grid_search: "Search".into(),
            grid_clear_filters: "Clear filters".into(),
            grid_filter_value: "{label} ({count})".into(),
        }
    }
}

impl KitExt for Messages {
    fn derive(_: &Kit) -> Messages {
        Messages::default()
    }
}

/// Replaces each `{name}` of `template` by its value. Unknown placeholders stay as written, and
/// inserted text is not searched again, so that a label may contain braces.
#[cfg(feature = "patterns")]
pub(crate) fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        rest = &rest[open..];
        let known = values.iter().find_map(|(name, value)| {
            let after = rest[1..].strip_prefix(name)?.strip_prefix('}')?;
            Some((*value, after))
        });
        if let Some((value, after)) = known {
            out.push_str(value);
            rest = after;
        } else {
            out.push('{');
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    out
}
