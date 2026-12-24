//! Module `view.messages`: the texts that the library supplies (`navigation-and-states`).
//!
//! `Locale` holds the conventions of the host's locale; more of them and the formatters of numbers
//! come with the features that use them.

use rune_kit::{Kit, KitExt};

#[cfg(feature = "planning")]
use crate::model::time::Weekday;

/// Makes [`Messages`] from a table: the description of each text, its field and its English
/// default stand together, so that none can be forgotten.
macro_rules! messages {
    ($($(#[$doc:meta])+ $field:ident: $text:literal,)+) => {
        /// Every text that the library supplies, in English by default. The `Kit` carries it, so a
        /// host replaces it once with `Kit::with_ext`.
        #[derive(Clone, Debug, PartialEq)]
        pub struct Messages {
            $($(#[$doc])+ pub $field: String,)+
        }

        impl Default for Messages {
            fn default() -> Messages {
                Messages {
                    $($field: $text.into(),)+
                }
            }
        }
    };
}

messages! {
    /// The name of the page navigation.
    pagination: "Pages",
    /// The button for the page before.
    previous_page: "Previous page",
    /// The button for the page after.
    next_page: "Next page",
    /// A page button; knows `{page}` and `{pages}`.
    page: "Page {page} of {pages}",
    /// The name of the path.
    breadcrumbs: "Path",
    /// The button that shows the hidden part of the path.
    more_crumbs: "Show the whole path",
    /// The name of the list of steps.
    steps: "Steps",
    /// A step; knows `{step}`, `{steps}`, `{label}` and `{state}`.
    step: "Step {step} of {steps}: {label}, {state}",
    /// The state of a finished step.
    step_done: "done",
    /// The state of the current step.
    step_current: "current",
    /// The state of a step not reached yet.
    step_upcoming: "not started",
    /// The state of a step with an error.
    step_error: "has an error",
    /// The name of a form.
    form: "Form",
    /// The button that submits a form.
    form_submit: "Submit",
    /// The label of a required field; knows `{label}`.
    form_required_label: "{label} (required)",
    /// Shown when a required field is empty.
    form_required: "This field is required",
    /// Knows `{min}`.
    form_too_short: "Enter at least {min} characters",
    /// Knows `{max}`.
    form_too_long: "Enter at most {max} characters",
    /// Shown when a text is no email address.
    form_email: "Enter an email address",
    /// Shown when a repeated value differs; knows `{label}`.
    form_differs: "This does not match {label}",
    /// Shown when a text is no date.
    form_date: "Enter a date as YYYY-MM-DD",
    /// Shown when a date is too early; knows `{label}`.
    form_date_before: "This date is before {label}",
    /// Shown while the host checks a value.
    form_checking: "Checking…",
    /// Shown when a check could not be made; knows `{reason}`.
    form_check_failed: "The value could not be checked: {reason}",
    /// The name of a property inspector.
    property_inspector: "Properties",
    /// The name and hint of the search field of a property inspector.
    property_search: "Search settings",
    /// Said of a setting whose value differs between the selected objects.
    property_mixed: "Mixed values",
    /// Said of a setting that differs from its default.
    property_changed: "Changed from the default",
    /// Said of a setting that cannot be changed.
    property_read_only: "Read only",
    /// The button that takes a value back to its default.
    property_reset: "Reset",
    /// The name of that button; knows `{label}`.
    property_reset_of: "Reset {label}",
    /// The number of changed settings of a group; knows `{count}`.
    property_changed_count: "{count} changed",
    /// Shown for a value that does not fit its setting.
    property_invalid: "This value cannot be shown",
    /// Shown when no object is selected.
    property_no_selection: "Nothing is selected",
    /// The title while data is loading.
    loading: "Loading",
    /// The title when there is no data.
    empty: "Nothing here yet",
    /// The title when a search or filter finds nothing.
    no_results: "No results",
    /// The title when loading failed.
    failed: "This could not be loaded",
    /// The connection works.
    connection_online: "Online",
    /// The connection is being set up.
    connection_connecting: "Connecting",
    /// There is no connection.
    connection_offline: "You are offline",
    /// Nothing is left to save.
    save_saved: "All changes saved",
    /// Changes on their way; knows `{count}`.
    save_saving: "Saving changes: {count}",
    /// Changes not sent yet; knows `{count}`.
    save_waiting: "Changes waiting to be saved: {count}",
    /// Changes that could not be saved; knows `{count}`.
    save_failed: "Changes not saved: {count}",
    /// The button for another try.
    retry: "Try again",
    /// The count of conflicts; knows `{count}`.
    conflicts: "Changes in conflict: {count}",
    /// The heading of the user's value.
    conflict_mine: "Yours",
    /// The heading of the other value.
    conflict_theirs: "Theirs",
    /// The button that keeps the user's value.
    conflict_keep_mine: "Keep mine",
    /// The button that takes the other value.
    conflict_take_theirs: "Take theirs",
    /// The name of a decision button; knows `{decision}` and `{title}`.
    conflict_decision: "{decision}: {title}",
    /// A refused action; knows `{action}`.
    permission_denied: "{action} is not available",
    /// The title when the session is over.
    session_expired: "Your session has expired",
    /// The button that signs in again.
    sign_in: "Sign in",
    /// The name of the command palette.
    command_palette: "Command palette",
    /// The name and hint of its search field.
    command_search: "Search commands",
    /// The name of its list.
    command_list: "Commands",
    /// Said after a search; knows `{count}`.
    command_count: "Commands found: {count}",
    /// Shown when typed text is no value of its column.
    grid_invalid: "This is no valid value for the column",
    /// Shown when a paste does not fit.
    grid_paste_shape: "The copied cells do not fit here",
    /// Shown when a pasted text is no value of its column.
    grid_paste_invalid: "A copied cell is no valid value for its column. Nothing was changed.",
    /// Shown when a paste exceeds a limit.
    grid_paste_limit: "The copied text is too large",
    /// A group; knows `{label}` and `{count}`.
    grid_group: "{label} ({count})",
    /// The name of a group without a value.
    grid_missing: "No value",
    /// The name of the sign of a pending row.
    grid_pending: "Waiting for confirmation",
    /// The name of the outline of a document.
    document_outline: "Contents",
    /// The name of the search field of a document.
    document_search: "Search in the document",
    /// A button of the search.
    document_previous: "Previous match",
    /// A button of the search.
    document_next: "Next match",
    /// The current match; knows `{place}` and `{count}`.
    document_matches: "{place} of {count}",
    /// The button that copies the Markdown text.
    document_copy: "Copy source",
    /// The button that exports the shown rows.
    grid_export: "Export",
    /// The name of the column manager.
    grid_columns: "Columns",
    /// The switch of a column; knows `{label}`.
    grid_show: "Show {label}",
    /// The switch that freezes a column; knows `{label}`.
    grid_freeze: "Keep {label} in view",
    /// Knows `{label}`.
    grid_move_earlier: "Move {label} earlier",
    /// Knows `{label}`.
    grid_move_later: "Move {label} later",
    /// The sort button of a column; knows `{label}` and `{state}`.
    grid_sort: "Sort by {label}: {state}",
    /// A sort state.
    grid_sort_none: "not sorted",
    /// A sort state; knows `{place}`.
    grid_sort_ascending: "ascending, place {place}",
    /// A sort state; knows `{place}`.
    grid_sort_descending: "descending, place {place}",
    /// The name of the search field.
    grid_search: "Search",
    /// The button that removes search and filters.
    grid_clear_filters: "Clear filters",
    /// A value to filter by; knows `{label}` and `{count}`.
    grid_filter_value: "{label} ({count})",
    /// The handle that moves a panel; knows `{title}`.
    dashboard_move: "Move {title}",
    /// What the move handle does, as its hint.
    dashboard_move_hint: "Arrow keys move the panel; with Shift they split the neighbor",
    /// The button that closes a panel; knows `{title}`.
    dashboard_close: "Close {title}",
    /// The button that brings a closed panel back; knows `{title}`.
    dashboard_restore: "Restore {title}",
    /// Shown when every panel is closed.
    dashboard_empty: "All panels are closed",
    /// The grip that resizes the sidebar of an application shell.
    shell_resize_sidebar: "Resize sidebar",
    /// The grip that resizes the inspector of an application shell.
    shell_resize_inspector: "Resize inspector",
    /// The name of the sidebar of an application shell.
    shell_sidebar: "Sidebar",
    /// The name of the inspector of an application shell.
    shell_inspector: "Inspector",
    /// Title of the group levels in the column manager.
    grid_group_by: "Group by",
    /// Adds `{label}` as a group level.
    grid_group_add: "Group by {label}",
    /// Takes `{label}` out of the groups.
    grid_group_remove: "Stop grouping by {label}",
    /// Moves the group level of `{label}` outward.
    grid_group_outer: "Move group {label} outward",
    /// Moves the group level of `{label}` inward.
    grid_group_inner: "Move group {label} inward",
    /// Name of the band of totals over `{count}` rows.
    grid_totals: "Totals of {count} rows",
    /// One total: `{label}` of the column, the `{aggregate}` and the `{value}`.
    grid_total: "{label}, {aggregate}: {value}",
    /// The aggregate that counts values.
    grid_count: "count",
    /// The aggregate that adds values up.
    grid_sum: "sum",
    /// The aggregate of the smallest value.
    grid_min: "smallest",
    /// The aggregate of the largest value.
    grid_max: "largest",
    /// The aggregate of the average.
    grid_mean: "average",
    /// The toolbar button that narrows the range of x.
    chart_zoom_in: "Zoom in",
    /// The toolbar button that widens the range of x.
    chart_zoom_out: "Zoom out",
    /// The toolbar button that shows all data.
    chart_show_all: "Show all",
    /// The toolbar button that makes a drag select a range.
    chart_select: "Select range",
    /// The toolbar button that shows the values as a table.
    chart_table: "Show table",
    /// The name of the toolbar of a chart.
    chart_toolbar: "Chart tools",
    /// The name of the legend.
    chart_legend: "Series",
    /// The heading of the x column of a table whose axis has no title.
    chart_x: "x",
    /// Said of a sample without a value.
    chart_missing: "missing",
    /// The name of a table cell without a sample.
    chart_absent: "no sample",
    /// One series in the tooltip; knows `{series}` and `{value}`.
    chart_value: "{series}: {value}",
    /// The current value; knows `{series}`, `{x}` and `{value}`.
    chart_point: "{series}, {x}: {value}",
    /// The range of x in a summary; knows `{from}` and `{to}`.
    chart_range: "From {from} to {to}.",
    /// One series in a summary; knows `{series}` and `{facts}`.
    chart_series: "{series}: {facts}.",
    /// The facts of a series; knows `{count}`, `{missing}`, `{smallest}`, `{largest}`, `{first}`
    /// and `{last}`.
    chart_facts: "{count} values, {missing} missing, smallest {smallest}, largest {largest}, first {first}, last {last}",
    /// The facts of a series without a value; knows `{missing}`.
    chart_no_values: "no values, {missing} missing",
    /// The name of the pane of prices.
    financial_price: "Price",
    /// The name of the pane of volumes, and of a volume.
    financial_volume: "Volume",
    /// The first price of a period.
    financial_open: "Open",
    /// The highest price of a period.
    financial_high: "High",
    /// The lowest price of a period.
    financial_low: "Low",
    /// The last price of a period.
    financial_close: "Close",
    /// The column of periods.
    financial_period: "Period",
    /// The column that says whether a period rose or fell.
    financial_direction: "Direction",
    /// A close above the opening.
    financial_rising: "Rising",
    /// A close below the opening.
    financial_falling: "Falling",
    /// A close at the opening.
    financial_unchanged: "Unchanged",
    /// How the legend explains rising candles.
    financial_rising_candle: "Rising: hollow",
    /// How the legend explains falling candles.
    financial_falling_candle: "Falling: filled",
    /// How the legend explains rising OHLC bars.
    financial_rising_bar: "Rising: close tick higher",
    /// How the legend explains falling OHLC bars.
    financial_falling_bar: "Falling: close tick lower",
    /// Several periods in one mark; knows `{from}`, `{to}` and `{count}`.
    financial_span: "{from} to {to} ({count} periods)",
    /// That marks stand for several periods; knows `{count}`.
    financial_grouped: "1 mark = {count} periods",
    /// Periods of a mark without a volume; knows `{count}`.
    financial_without_volume: "{count} without volume",
    /// The readout as it is announced; knows `{time}` and `{values}`.
    financial_point: "{time}. {values}",
    /// The summary of prices; knows `{count}`, `{from}`, `{to}`, `{open}`, `{close}`, `{high}`,
    /// `{high_time}`, `{low}`, `{low_time}`, `{rising}`, `{falling}` and `{unchanged}`.
    financial_summary: "{count} periods from {from} to {to}. First open {open}, last close {close}. Highest {high} ({high_time}), lowest {low} ({low_time}). {rising} rising, {falling} falling, {unchanged} unchanged.",
    /// The volumes of a summary; knows `{total}` and `{missing}`.
    financial_summary_volume: "Total volume {total}. Periods without volume: {missing}.",
    /// An overlay of a summary; knows `{title}`, `{value}` and `{without}`.
    financial_summary_overlay: "{title}: last {value}; no value for the first {without} periods.",
    /// The summary of a chart without periods.
    financial_no_periods: "No periods.",
    /// The name of the toolbar of a Gantt view.
    gantt_toolbar: "Calendar",
    /// A zoom level.
    gantt_day: "Day",
    /// A zoom level.
    gantt_week: "Week",
    /// A zoom level.
    gantt_month: "Month",
    /// A zoom level.
    gantt_quarter: "Quarter",
    /// The button that shows the current task.
    gantt_go_to: "Go to task",
    /// The button that shows today.
    gantt_today: "Today",
    /// The header of the column of titles.
    gantt_task_column: "Task",
    /// The header of the column of first days.
    gantt_start_column: "Start",
    /// The header of the column of last days.
    gantt_end_column: "End",
    /// The short names of the twelve months, separated by spaces.
    gantt_months: "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec",
    /// A quarter on the calendar axis; knows `{quarter}`.
    gantt_quarter_label: "Q{quarter}",
    /// The kind of a task.
    gantt_task: "task",
    /// The kind of a task with parts.
    gantt_summary: "summary task",
    /// The kind of a point in time.
    gantt_milestone: "milestone",
    /// Said of a task without a time.
    gantt_no_dates: "no dates",
    /// From one date to another; knows `{start}` and `{end}`.
    gantt_range: "{start} to {end}",
    /// The name of a row; knows `{title}`, `{kind}`, `{when}` and `{progress}`.
    gantt_row: "{title}, {kind}, {when}, {progress}% done",
    /// The tasks that a task depends on; knows `{list}`.
    gantt_depends: "depends on {list}",
    /// One of them; knows `{title}`, `{type}` and `{lag}`.
    gantt_after: "{title} ({type}{lag})",
    /// A type of dependency.
    gantt_finish_to_start: "finish to start",
    /// A type of dependency.
    gantt_start_to_start: "start to start",
    /// A type of dependency.
    gantt_finish_to_finish: "finish to finish",
    /// A type of dependency.
    gantt_start_to_finish: "start to finish",
    /// A lag behind the type; knows `{lag}`.
    gantt_lag: ", lag {lag}",
    /// A lag in days; knows `{count}`.
    gantt_days: "{count} days",
    /// A lag in hours; knows `{count}`.
    gantt_hours: "{count} h",
    /// A lag in minutes; knows `{count}`.
    gantt_minutes: "{count} min",
    /// Said of a task whose change the host has not decided yet.
    gantt_pending: "pending",
    /// The name of a plan without dates; knows `{count}`.
    gantt_count: "{count} tasks",
    /// The summary of a plan; knows `{count}`, `{start}` and `{end}`.
    gantt_plan: "{count} tasks from {start} to {end}",
    /// The name of the line of editing actions of a Gantt view.
    gantt_edit_bar: "Editing",
    /// The button that moves a task.
    gantt_move: "Move",
    /// The button that changes the start of a task.
    gantt_change_start: "Change start",
    /// The button that changes the end of a task.
    gantt_change_end: "Change end",
    /// The button that changes the progress of a task.
    gantt_change_progress: "Progress",
    /// The button that makes a dependency.
    gantt_link: "Link",
    /// The button that deletes a dependency.
    gantt_unlink: "Delete link",
    /// The button that moves a preview back in time.
    gantt_earlier: "Earlier",
    /// The button that moves a preview on in time.
    gantt_later: "Later",
    /// The button that lowers the progress of a preview.
    gantt_less: "Less",
    /// The button that raises the progress of a preview.
    gantt_more: "More",
    /// The button that chooses the task or dependency before.
    gantt_previous: "Previous",
    /// The button that chooses the task or dependency after.
    gantt_next: "Next",
    /// The button that changes the type of a new dependency.
    gantt_type: "Type",
    /// The button that proposes the previewed change.
    gantt_apply: "Apply",
    /// The button that drops the previewed change.
    gantt_cancel: "Cancel",
    /// The button that closes a message of a Gantt view.
    gantt_dismiss: "Dismiss",
    /// The keys of editing.
    gantt_edit_keys: "M move, S start, E end, P progress, L link, Delete deletes a link",
    /// What is said when an action by keys starts.
    gantt_mode: "{value}. Enter proposes, Escape cancels",
    /// The preview of new dates.
    gantt_preview_time: "{title}: {when}",
    /// The preview of a new progress.
    gantt_preview_progress: "{title}: {progress}% done",
    /// The preview of a new dependency.
    gantt_preview_link: "{to} depends on {from}, {type}",
    /// A new dependency before its other end is chosen.
    gantt_preview_choose: "Link from {from}: choose a task",
    /// The preview of a deletion of a dependency.
    gantt_preview_unlink: "Delete: {to} depends on {from}, {type}",
    /// What is said when a change was proposed.
    gantt_proposed: "Proposed, waiting for an answer: {value}",
    /// What is said when a preview was dropped.
    gantt_cancelled: "Cancelled",
    /// The message for a change that the host rejected.
    gantt_rejected: "Not changed, {title}: {reason}",
    /// Why a summary task keeps its values.
    gantt_no_summary: "{title} is a summary task and follows its parts",
    /// Why a milestone has no start, end or progress to change.
    gantt_no_milestone: "{title} is a milestone and can only be moved",
    /// Why a locked task keeps its values.
    gantt_no_locked: "{title} is locked",
    /// Why a pending task cannot be changed.
    gantt_no_waiting: "{title} waits for an answer",
    /// Why a task without dates cannot be moved.
    gantt_no_dates_to_change: "{title} has no dates",
    /// Why a dependency is refused.
    gantt_no_cycle: "Not linked, it would close a cycle: {tasks}",
    /// Why a dependency of a task on itself is refused.
    gantt_no_self: "A task cannot depend on itself",
    /// Why a dependency that exists is refused.
    gantt_no_twice: "{to} already depends on {from} in this way",
    /// Why there is nothing to delete.
    gantt_no_links: "{title} has no dependency to delete",
    /// A task that editing may not change, in the name of its row.
    gantt_locked: "locked",
    /// The names of the days of the week from Monday, separated by spaces.
    plan_weekdays: "Mon Tue Wed Thu Fri Sat Sun",
    /// The name of the toolbar of a resource, calendar or roadmap view.
    plan_toolbar: "View",
    /// The button that goes back in time.
    plan_previous: "Previous",
    /// The button that goes forward in time.
    plan_next: "Next",
    /// The zoom level of a roadmap in years.
    plan_year: "Year",
    /// The button that closes a list of tasks.
    plan_close: "Close",
    /// The button that shows the entries before those of a list.
    plan_list_previous: "Earlier entries",
    /// The button that shows the entries after those of a list.
    plan_list_next: "More entries",
    /// A number of hours.
    plan_hours: "{hours} h",
    /// A number of hours and minutes.
    plan_hours_minutes: "{hours} h {minutes} min",
    /// The load of a resource against what it can work.
    plan_load: "{load} / {capacity}",
    /// What a resource can work on a working day.
    plan_per_day: "{amount} per day",
    /// The assignments of a resource whose tasks have no days.
    plan_without_days: "without dates: {count}",
    /// The header of the column of the resources.
    plan_resource: "Resource",
    /// The summary of a resource view.
    plan_resources: "Resources: {count}",
    /// The name of a cell of a resource view.
    plan_cell: "{name}, {when}, {load} of {capacity}",
    /// The cell of a week, by its first day.
    plan_week_of: "week of {date}",
    /// How much more work than capacity a day has.
    plan_over: "over-allocated by {amount}",
    /// How many days of a week are over-allocated.
    plan_over_days: "over-allocated days: {count}",
    /// The tasks that load a cell.
    plan_from: "from {list}",
    /// The entries that a name leaves out.
    plan_and_more: "and {count} more",
    /// One entry of the list of the tasks of a cell.
    plan_cause: "{title}: {amount}",
    /// What a list says without entries.
    plan_no_tasks: "No tasks",
    /// A day without work, in the name of its cell.
    plan_non_working: "non-working day",
    /// The tasks of a day that have no bar.
    plan_more: "+{count} more",
    /// The number of tasks of a day.
    plan_count: "Tasks: {count}",
    /// The title of the list of the tasks of a day.
    plan_day_list: "Tasks on {date}",
    /// The lane of the tasks below no summary task.
    plan_other_lane: "Other",
    /// The name of a task or milestone of a roadmap.
    plan_mark: "{title}, {kind}, {when}, lane {lane}",
    /// The summary of a roadmap.
    plan_lanes: "Lanes: {count}",
    /// Today, by its date, on a roadmap.
    plan_today_on: "Today, {date}",
}

impl KitExt for Messages {
    fn derive(_: &Kit) -> Messages {
        Messages::default()
    }
}

/// The conventions of the host's locale (`RKA-082`). The `Kit` carries it, as it does
/// [`Messages`].
#[cfg(feature = "planning")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Locale {
    /// The day that weeks start on; Monday unless the host says otherwise.
    pub first_day_of_week: Weekday,
}

#[cfg(feature = "planning")]
impl Default for Locale {
    fn default() -> Locale {
        Locale {
            first_day_of_week: Weekday::Monday,
        }
    }
}

#[cfg(feature = "planning")]
impl Locale {
    /// The same conventions with weeks that start on `day`.
    #[must_use]
    pub fn first_day_of_week(mut self, day: Weekday) -> Locale {
        self.first_day_of_week = day;
        self
    }
}

#[cfg(feature = "planning")]
impl KitExt for Locale {
    fn derive(_: &Kit) -> Locale {
        Locale::default()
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
