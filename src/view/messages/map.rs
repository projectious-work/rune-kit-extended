//! `MapMessages`: the texts of maps.

use rune_kit::{Kit, KitExt};

/// Every text that a map supplies, in English by default. The `Kit` carries it, as it does
/// [`Messages`](super::Messages). The buttons share the texts of charts.
#[derive(Clone, Debug, PartialEq)]
pub struct MapMessages {
    /// The first column of the table.
    pub item: String,
    /// The meaning of the values of regions, where the host names none.
    pub value: String,
    /// The meaning of the values of places, where the host names none.
    pub place_value: String,
    /// The meaning of the values of connections, where the host names none.
    pub link_value: String,
    /// The name of a connection.
    pub link: String,
    /// A region, place or connection without a value.
    pub no_value: String,
    /// The name of the legend.
    pub legend: String,
    /// A class of values below its limit `{high}`.
    pub below: String,
    /// A class of values from `{low}` to below `{high}`.
    pub between: String,
    /// A class of values from `{low}` on.
    pub from: String,
    /// The regions of the summary: their number `{count}`, and the ends with their names.
    pub summary_regions: String,
    /// The places of the summary: their number.
    pub summary_places: String,
    /// The connections of the summary: their number.
    pub summary_links: String,
    /// The summary of a map without values: the number of its regions.
    pub summary_plain: String,
    /// The number of regions, places and connections whose value is missing.
    pub summary_missing: String,
    /// The number of regions, places and connections that are not on the part of the earth that is shown.
    pub off_map: String,
    /// What is announced for a region, place or connection: its name and its values.
    pub point: String,
}

impl Default for MapMessages {
    fn default() -> MapMessages {
        MapMessages {
            item: "Name".into(),
            value: "Value".into(),
            place_value: "Size".into(),
            link_value: "Amount".into(),
            link: "{from} – {to}".into(),
            no_value: "No value".into(),
            legend: "Legend".into(),
            below: "Below {high}".into(),
            between: "{low} to {high}".into(),
            from: "{low} and more".into(),
            summary_regions:
                "Regions with a value: {count}. Highest: {highest}, {high}. Lowest: {lowest}, {low}."
                    .into(),
            summary_places: "Places: {count}.".into(),
            summary_links: "Connections: {count}.".into(),
            summary_plain: "Regions: {count}.".into(),
            summary_missing: "Without a value: {count}.".into(),
            off_map: "Not on this map: {count}. The table has them.".into(),
            point: "{name}: {values}".into(),
        }
    }
}

impl KitExt for MapMessages {
    fn derive(_: &Kit) -> MapMessages {
        MapMessages::default()
    }
}
