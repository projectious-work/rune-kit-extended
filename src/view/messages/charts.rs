//! The texts of the charts of `stacked-charts`, `point-charts`, `band-charts`, `calendar-heatmap`,
//! `range-overview` and `chart-notes`.

use rune_kit::{Kit, KitExt};

/// Makes [`ChartMessages`] from a table: the description of each text, its field and its English
/// default stand together, so that none can be forgotten.
macro_rules! texts {
    ($($(#[$doc:meta])+ $field:ident: $text:literal,)+) => {
        /// The texts of stacked, point, band and difference charts, of the calendar heatmap, the
        /// range overview, trends and notes, in English by default. The `Kit` carries them, so a
        /// host replaces them once with `Kit::with_ext`.
        #[derive(Clone, Debug, PartialEq)]
        pub struct ChartMessages {
            $($(#[$doc])+ pub $field: String,)+
        }

        impl Default for ChartMessages {
            fn default() -> ChartMessages {
                ChartMessages {
                    $($field: $text.into(),)+
                }
            }
        }
    };
}

texts! {
    /// The button that shows what is at the pointer larger.
    magnifier: "Magnifier",
    /// A number of percent, at ticks and values.
    percent: "{value} %",
    /// A line at a value that the host marks, in the summary.
    reference: "{label} at {value}.",
    /// A marked range of values, in the summary.
    reference_range: "{label} from {from} to {to}.",
    /// The title of the axis of a chart that shows shares.
    share_axis: "{title} (share)",
    /// A value with its share of the whole.
    with_share: "{value} ({share})",
    /// The sum of a stack in the tooltip.
    total: "Total: {value}",
    /// Said in the summary of a chart whose values stand on top of each other.
    stacked: "The series are stacked.",
    /// Said in the summary of a chart that shows shares.
    shares: "The series are stacked as shares of 100 percent.",
    /// The name in the legend of a series that is read at the second value axis.
    second_axis: "{series} (right axis)",
    /// Said in the summary of a chart with a second value axis.
    second_axis_said: "At the right axis: {series}.",
    /// The lowest and highest value of a band.
    range: "{low} to {high}",
    /// A value with its error bar.
    with_range: "{value} ({low} to {high})",
    /// The facts of a band.
    band_facts: "{count} ranges, {missing} missing, from {lowest} to {highest}",
    /// The facts of a band without a value.
    band_empty: "no ranges, {missing} missing",
    /// The difference of two lines in the tooltip.
    difference: "Difference: {value}",
    /// What the filled area between two lines says.
    difference_summary: "{of} is above {to} at {above} and below at {below} of {count} places.",
    /// A bubble with its third value.
    with_size: "{value}, {size}",
    /// The third value of a bubble under the title that the host gave.
    size_named: "{title}: {value}",
    /// The name of the small picture of all data below a chart.
    overview: "Shown range",
    /// The names of the parts of the window on it.
    overview_start: "Start of the shown range",
    /// The other end.
    overview_end: "End of the shown range",
    /// The whole window.
    overview_window: "Shown range, moved as a whole",
    /// The name of the list of notes.
    notes: "Notes",
    /// The button that begins a note.
    note_begin: "Add a note to this value",
    /// What a note is about.
    note_place: "{series}, {x}",
    /// The name of the field for a new note.
    note_new: "Note on {place}",
    /// What the empty field says.
    note_hint: "What happened here?",
    /// The button that keeps a new note.
    note_add: "Add",
    /// The button that leaves it.
    note_cancel: "Cancel",
    /// The button that deletes a note.
    note_delete: "Delete note {number}",
    /// A note in the tooltip and in an announcement.
    note_line: "Note {number}: {text}",
    /// Said when a note was added.
    note_added: "Note {number} added",
    /// Said when a note was deleted.
    note_deleted: "Note deleted",
    /// Said when a value cannot be the start of an index chart.
    index_refused: "This cannot be the start: a line is zero or negative there",
    /// The small parts of a donut together.
    donut_rest: "Other",
    /// What the sum in the middle of a donut is.
    donut_total: "Total",
    /// The headers of the table of a donut.
    donut_part: "Part",
    /// The value of a part.
    donut_value: "Value",
    /// Its share of the whole.
    donut_share: "Share",
    /// The description of a donut.
    donut_summary: "{count} parts, {total} in total. The largest is {largest} with {share}.",
    /// The description of a donut without a value.
    donut_empty: "No part has a value.",
    /// A day of a calendar without a value.
    days_missing: "No value",
    /// The headers of the table of a calendar.
    days_day: "Day",
    /// The value of a day.
    days_value: "Value",
    /// The description of a calendar.
    days_summary: "{count} days with a value from {from} to {to}. Lowest {low} on {low_day}, highest {high} on {high_day}.",
    /// The description of a calendar without a value.
    days_empty: "No day from {from} to {to} has a value.",
    /// The header of the names in the table of a slope chart.
    slope_name: "Name",
    /// The difference of the two values.
    slope_change: "Change",
    /// What is said about a line.
    slope_said: "{name}: {before} to {after}, {change}",
    /// The description of a slope chart.
    slope_summary: "{count} lines from {from} to {to}: {up} rise, {down} fall.",
}

impl KitExt for ChartMessages {
    fn derive(_: &Kit) -> ChartMessages {
        ChartMessages::default()
    }
}
