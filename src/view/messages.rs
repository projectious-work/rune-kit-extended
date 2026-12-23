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
    /// The name of a form.
    pub form: String,
    /// The button that submits a form.
    pub form_submit: String,
    /// The label of a required field; knows `{label}`.
    pub form_required_label: String,
    /// Shown when a required field is empty.
    pub form_required: String,
    /// Knows `{min}`.
    pub form_too_short: String,
    /// Knows `{max}`.
    pub form_too_long: String,
    /// Shown when a text is no email address.
    pub form_email: String,
    /// Shown when a repeated value differs; knows `{label}`.
    pub form_differs: String,
    /// Shown when a text is no date.
    pub form_date: String,
    /// Shown when a date is too early; knows `{label}`.
    pub form_date_before: String,
    /// Shown while the host checks a value.
    pub form_checking: String,
    /// Shown when a check could not be made; knows `{reason}`.
    pub form_check_failed: String,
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
    /// The name of the command palette.
    pub command_palette: String,
    /// The name and hint of its search field.
    pub command_search: String,
    /// The name of its list.
    pub command_list: String,
    /// Said after a search; knows `{count}`.
    pub command_count: String,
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
    /// The name of the outline of a document.
    pub document_outline: String,
    /// The name of the search field of a document.
    pub document_search: String,
    /// A button of the search.
    pub document_previous: String,
    /// A button of the search.
    pub document_next: String,
    /// The current match; knows `{place}` and `{count}`.
    pub document_matches: String,
    /// The button that copies the Markdown text.
    pub document_copy: String,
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
    /// The handle that moves a panel; knows `{title}`.
    pub dashboard_move: String,
    /// What the move handle does, as its hint.
    pub dashboard_move_hint: String,
    /// The button that closes a panel; knows `{title}`.
    pub dashboard_close: String,
    /// The button that brings a closed panel back; knows `{title}`.
    pub dashboard_restore: String,
    /// Shown when every panel is closed.
    pub dashboard_empty: String,
    /// The grip that resizes the sidebar of an application shell.
    pub shell_resize_sidebar: String,
    /// The grip that resizes the inspector of an application shell.
    pub shell_resize_inspector: String,
    /// The name of the sidebar of an application shell.
    pub shell_sidebar: String,
    /// The name of the inspector of an application shell.
    pub shell_inspector: String,
    /// Title of the group levels in the column manager.
    pub grid_group_by: String,
    /// Adds `{label}` as a group level.
    pub grid_group_add: String,
    /// Takes `{label}` out of the groups.
    pub grid_group_remove: String,
    /// Moves the group level of `{label}` outward.
    pub grid_group_outer: String,
    /// Moves the group level of `{label}` inward.
    pub grid_group_inner: String,
    /// Name of the band of totals over `{count}` rows.
    pub grid_totals: String,
    /// One total: `{label}` of the column, the `{aggregate}` and the `{value}`.
    pub grid_total: String,
    /// The aggregate that counts values.
    pub grid_count: String,
    /// The aggregate that adds values up.
    pub grid_sum: String,
    /// The aggregate of the smallest value.
    pub grid_min: String,
    /// The aggregate of the largest value.
    pub grid_max: String,
    /// The aggregate of the average.
    pub grid_mean: String,
    /// The toolbar button that narrows the range of x.
    pub chart_zoom_in: String,
    /// The toolbar button that widens the range of x.
    pub chart_zoom_out: String,
    /// The toolbar button that shows all data.
    pub chart_show_all: String,
    /// The toolbar button that makes a drag select a range.
    pub chart_select: String,
    /// The toolbar button that shows the values as a table.
    pub chart_table: String,
    /// The name of the toolbar of a chart.
    pub chart_toolbar: String,
    /// The name of the legend.
    pub chart_legend: String,
    /// The heading of the x column of a table whose axis has no title.
    pub chart_x: String,
    /// Said of a sample without a value.
    pub chart_missing: String,
    /// The name of a table cell without a sample.
    pub chart_absent: String,
    /// One series in the tooltip; knows `{series}` and `{value}`.
    pub chart_value: String,
    /// The current value; knows `{series}`, `{x}` and `{value}`.
    pub chart_point: String,
    /// The range of x in a summary; knows `{from}` and `{to}`.
    pub chart_range: String,
    /// One series in a summary; knows `{series}` and `{facts}`.
    pub chart_series: String,
    /// The facts of a series; knows `{count}`, `{missing}`, `{smallest}`, `{largest}`, `{first}`
    /// and `{last}`.
    pub chart_facts: String,
    /// The facts of a series without a value; knows `{missing}`.
    pub chart_no_values: String,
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
            form: "Form".into(),
            form_submit: "Submit".into(),
            form_required_label: "{label} (required)".into(),
            form_required: "This field is required".into(),
            form_too_short: "Enter at least {min} characters".into(),
            form_too_long: "Enter at most {max} characters".into(),
            form_email: "Enter an email address".into(),
            form_differs: "This does not match {label}".into(),
            form_date: "Enter a date as YYYY-MM-DD".into(),
            form_date_before: "This date is before {label}".into(),
            form_checking: "Checking…".into(),
            form_check_failed: "The value could not be checked: {reason}".into(),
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
            command_palette: "Command palette".into(),
            command_search: "Search commands".into(),
            command_list: "Commands".into(),
            command_count: "Commands found: {count}".into(),
            grid_invalid: "This is no valid value for the column".into(),
            grid_paste_shape: "The copied cells do not fit here".into(),
            grid_paste_invalid:
                "A copied cell is no valid value for its column. Nothing was changed.".into(),
            grid_paste_limit: "The copied text is too large".into(),
            grid_group: "{label} ({count})".into(),
            grid_missing: "No value".into(),
            grid_pending: "Waiting for confirmation".into(),
            document_outline: "Contents".into(),
            document_search: "Search in the document".into(),
            document_previous: "Previous match".into(),
            document_next: "Next match".into(),
            document_matches: "{place} of {count}".into(),
            document_copy: "Copy source".into(),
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
            dashboard_move: "Move {title}".into(),
            dashboard_move_hint: "Arrow keys move the panel; with Shift they split the neighbor"
                .into(),
            dashboard_close: "Close {title}".into(),
            dashboard_restore: "Restore {title}".into(),
            dashboard_empty: "All panels are closed".into(),
            shell_resize_sidebar: "Resize sidebar".into(),
            shell_resize_inspector: "Resize inspector".into(),
            shell_sidebar: "Sidebar".into(),
            shell_inspector: "Inspector".into(),
            grid_group_by: "Group by".into(),
            grid_group_add: "Group by {label}".into(),
            grid_group_remove: "Stop grouping by {label}".into(),
            grid_group_outer: "Move group {label} outward".into(),
            grid_group_inner: "Move group {label} inward".into(),
            grid_totals: "Totals of {count} rows".into(),
            grid_total: "{label}, {aggregate}: {value}".into(),
            grid_count: "count".into(),
            grid_sum: "sum".into(),
            grid_min: "smallest".into(),
            grid_max: "largest".into(),
            grid_mean: "average".into(),
            chart_zoom_in: "Zoom in".into(),
            chart_zoom_out: "Zoom out".into(),
            chart_show_all: "Show all".into(),
            chart_select: "Select range".into(),
            chart_table: "Show table".into(),
            chart_toolbar: "Chart tools".into(),
            chart_legend: "Series".into(),
            chart_x: "x".into(),
            chart_missing: "missing".into(),
            chart_absent: "no sample".into(),
            chart_value: "{series}: {value}".into(),
            chart_point: "{series}, {x}: {value}".into(),
            chart_range: "From {from} to {to}.".into(),
            chart_series: "{series}: {facts}.".into(),
            chart_facts: "{count} values, {missing} missing, smallest {smallest}, largest {largest}, first {first}, last {last}".into(),
            chart_no_values: "no values, {missing} missing".into(),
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
