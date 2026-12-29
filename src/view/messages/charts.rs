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
    /// A number of percent, at ticks and values.
    percent: "{value} %",
    /// A value with its share of the whole.
    with_share: "{value} ({share})",
    /// The sum of a stack in the tooltip.
    total: "Total: {value}",
    /// Said in the summary of a chart whose values stand on top of each other.
    stacked: "The series are stacked.",
    /// Said in the summary of a chart that shows shares.
    shares: "The series are stacked as shares of 100 percent.",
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
}

impl KitExt for ChartMessages {
    fn derive(_: &Kit) -> ChartMessages {
        ChartMessages::default()
    }
}
