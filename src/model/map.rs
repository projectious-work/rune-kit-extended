//! Module `model.map`: regions, places and values on a map that works offline (`maps`).
//!
//! A host takes the countries that are built in ([`MapShapes::world`]) or its own regions
//! ([`MapShapes::from_geojson`]), adds values and places in a [`MapSpec`] and shows it with
//! `view::map`. Regions are drawn so that equal areas on the ground are equal on the map.

mod classes;
#[rustfmt::skip] // Made by a script; one country to a line reads as the table it is.
mod countries;
mod detail;
mod effort;
mod extent;
mod frame;
mod geojson;
mod label;
mod layout;
mod project;
mod shapes;
mod spec;
#[cfg(test)]
mod tests;

pub use classes::MapScale;
pub(crate) use classes::{Classes, between};
pub(crate) use detail::{Coarse, Stretch};
pub use extent::MapExtent;
pub use frame::MapViewport;
pub(crate) use frame::{Camera, Frame};
pub(crate) use label::inside;
pub(crate) use layout::{Layout, RegionShape, Toward, nearest};
pub(crate) use shapes::on_earth;
pub use shapes::{
    MOST_MAP_BYTES, MOST_MAP_POINTS, MOST_MAP_REGIONS, MOST_RING_POINTS, MapRegion, MapShapes,
};
pub use spec::{MOST_MAP_LINKS, MOST_MAP_PLACES, MapLink, MapPlace, MapSpec};

use crate::model::base::{Id, ModelError};

/// A region, a place or a connection of a map.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MapItem {
    /// The region with this identity.
    Region(Id),
    /// The place with this identity.
    Place(Id),
    /// The connection with this identity.
    Link(Id),
}

/// Why a map refused its data. No error repeats a text of the data (`RKA-060`).
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum MapError {
    /// What every model refuses: a repeated or unknown identity, a value that is not finite, too much.
    #[error(transparent)]
    Model(#[from] ModelError),
    /// A longitude beyond 180 degrees or a latitude beyond 90.
    #[error("the place at index {index} is not on the earth")]
    InvalidPlace {
        /// Which region or place.
        index: usize,
    },
    /// A region without an area: no ring, or one of fewer than three points.
    #[error("the region at index {index} has a ring of fewer than three points")]
    InvalidRing {
        /// Which region.
        index: usize,
    },
    /// A place or connection whose value is negative: no circle or line can show it.
    #[error("the place or connection at index {index} has a negative value")]
    NegativeValue {
        /// Which place or connection.
        index: usize,
    },
    /// Text that is no GeoJSON of features.
    #[error("the text is no GeoJSON of features")]
    NotGeoJson,
    /// A feature that has neither the property for its identity nor an identity of its own.
    #[error("the feature at index {index} has no identity")]
    MissingId {
        /// Which feature.
        index: usize,
    },
    /// An extent whose edges are not on the earth or enclose nothing.
    #[error("the extent of the map is empty or not on the earth")]
    InvalidExtent,
    /// A scale with limits that do not increase, or with no or too many classes.
    #[error("the classes of the scale do not increase or are too many")]
    InvalidScale,
}
