//! `OperationsMessages`: the texts of the log view and the resource catalog.

use super::set::message_set;

message_set! {
    /// The texts of the feature `operations`, in English by default. A host replaces them with
    /// `Kit::with_ext`.
    OperationsMessages {
        /// The name of the list of lines.
        log: "Log",
        /// The name of the search field.
        log_search: "Search the log",
        /// The name of the choice of the least level.
        log_level: "Show from level",
        /// The choice that shows every level.
        log_from_all: "All",
        /// The choice that shows information and what matters more.
        log_from_info: "Info",
        /// The choice that shows warnings and errors.
        log_from_warning: "Warnings",
        /// The choice that shows errors only.
        log_from_error: "Errors",
        /// The level of every step.
        level_trace: "Trace",
        /// The level of what helps to find a fault.
        level_debug: "Debug",
        /// The level of what happens as planned.
        level_info: "Info",
        /// The level of what may become a fault.
        level_warning: "Warning",
        /// The level of a fault.
        level_error: "Error",
        /// The box that hides lines without a match.
        log_only_matches: "Only matches",
        /// The button that goes to the match before.
        log_previous: "Previous match",
        /// The button that goes to the match after.
        log_next: "Next match",
        /// Where the search is; knows `{place}` and `{count}`.
        log_matches: "{place} of {count}",
        /// How much of the log is shown; knows `{shown}` and `{count}`.
        log_count: "{shown} of {count} lines",
        /// The button that goes to the newest line and follows it.
        log_newest: "Newest line",
        /// The same button when lines arrived since; knows `{count}`.
        log_new: "New lines: {count}",
        /// The button that shows one source only; knows `{source}`.
        log_only_source: "Only {source}",
        /// The button that ends that.
        log_all_sources: "Show all sources",
        /// The button that copies a line.
        log_copy: "Copy",
        /// What is said when a line was copied.
        log_copied: "Copied",
        /// The button that closes the details of a line.
        log_close: "Close details",
        /// The details of a line; knows `{number}`.
        log_line: "Line {number}",
        /// Shown in a line whose text goes on; knows `{count}`.
        log_more: "+{count}",
        /// The same in words; knows `{count}`.
        log_more_lines: "further lines: {count}",
        /// Shown when a long text was cut; knows `{count}`.
        log_cut: "The text was too long; {count} bytes are missing at its end.",
        /// Shown while there are no lines.
        log_empty: "No lines yet",
        /// Shown when the filter hides every line.
        log_nothing: "No line matches",
        /// The button that shows every line again.
        log_reset: "Show all lines",
        /// The name of the resources.
        catalog: "Resources",
        /// The name of the search field.
        catalog_search: "Search resources",
        /// The name of the line of state cards.
        catalog_states: "Resources by state",
        /// How much of the catalog is shown; knows `{shown}` and `{count}`.
        catalog_count: "{shown} of {count} resources",
        /// The name of the choice of a kind.
        catalog_kinds: "Kind",
        /// The choice that shows every kind.
        catalog_all_kinds: "All kinds",
        /// Shown while there are no resources.
        catalog_empty: "No resources",
        /// Shown when the filter hides every resource.
        catalog_nothing: "No resource matches",
        /// The button that shows every resource again.
        catalog_reset: "Show all resources",
        /// The state of a resource that does its work.
        state_healthy: "Healthy",
        /// The state of a resource that works with limits.
        state_degraded: "Degraded",
        /// The state of a resource that does not work.
        state_failed: "Failed",
        /// The state of a resource that changes.
        state_changing: "Changing",
        /// The state of a resource that is off on purpose.
        state_stopped: "Stopped",
        /// The state of a resource that nobody could ask.
        state_unknown: "Unknown",
        /// How much is used; knows `{label}` and `{value}`.
        usage: "{label}: {value}",
        /// Added to a use above its first limit.
        usage_high: "high",
        /// Added to a use above its second limit.
        usage_critical: "critical",
        /// Shown for a use that is not known.
        usage_unknown: "Not known",
    }
}
