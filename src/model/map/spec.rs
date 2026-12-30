//! `MapSpec`: what a map shows.

use std::collections::HashSet;

use super::MapError;
use super::classes::MapScale;
use super::extent::MapExtent;
use super::shapes::{MapShapes, on_earth, written};
use crate::model::base::{Id, ModelError};

/// The most places of a map.
pub const MOST_MAP_PLACES: usize = 5_000;
/// The most connections of a map.
pub const MOST_MAP_LINKS: usize = 5_000;

/// A place on the map, such as a town or a site, with a value that sets the size of its circle.
#[derive(Clone, Debug, PartialEq)]
pub struct MapPlace {
    /// The identity.
    pub id: Id,
    /// The name.
    pub title: String,
    /// Longitude and latitude in degrees.
    pub at: [f64; 2],
    /// The value; `None` where there is none.
    pub value: Option<f64>,
}

impl MapPlace {
    /// A place at a longitude and a latitude.
    pub fn new(id: impl Into<String>, title: impl Into<String>, at: [f64; 2]) -> MapPlace {
        MapPlace {
            id: Id::new(id),
            title: title.into(),
            at,
            value: None,
        }
    }

    /// Its value.
    #[must_use]
    pub fn value(mut self, value: f64) -> MapPlace {
        self.value = Some(value);
        self
    }
}

/// A connection between two places, such as a transport or a line, along the shortest way over the
/// earth. Its value sets its width.
#[derive(Clone, Debug, PartialEq)]
pub struct MapLink {
    /// The identity.
    pub id: Id,
    /// The place where it begins.
    pub from: Id,
    /// The place where it ends.
    pub to: Id,
    /// The value; `None` where there is none.
    pub value: Option<f64>,
}

impl MapLink {
    /// A connection of two places of the map.
    pub fn new(id: impl Into<String>, from: impl Into<String>, to: impl Into<String>) -> MapLink {
        MapLink {
            id: Id::new(id),
            from: Id::new(from),
            to: Id::new(to),
            value: None,
        }
    }

    /// Its value.
    #[must_use]
    pub fn value(mut self, value: f64) -> MapLink {
        self.value = Some(value);
        self
    }
}

/// What a map shows: regions, values of regions as colors, places as circles and connections of
/// places as lines.
///
/// ```
/// use rune_kit_extended::model::map::{MapExtent, MapPlace, MapShapes, MapSpec};
///
/// let map = MapSpec::new("Sales by country", MapShapes::world())
///     .extent(MapExtent::EUROPE)
///     .values("Sales", [("DE", 420.0), ("FR", 310.0)])
///     .places("Staff", vec![MapPlace::new("berlin", "Berlin", [13.4, 52.5]).value(40.0)]);
/// assert!(map.check().is_ok());
/// ```
#[derive(Clone, Debug)]
pub struct MapSpec {
    pub(crate) title: String,
    pub(crate) shapes: MapShapes,
    pub(crate) extent: Option<MapExtent>,
    pub(crate) scale: MapScale,
    pub(crate) value_title: String,
    pub(crate) values: Vec<(Id, Option<f64>)>,
    pub(crate) place_title: String,
    pub(crate) places: Vec<MapPlace>,
    pub(crate) link_title: String,
    pub(crate) links: Vec<MapLink>,
}

impl MapSpec {
    /// A map with this title that shows the regions without values.
    pub fn new(title: impl Into<String>, shapes: MapShapes) -> MapSpec {
        MapSpec {
            title: title.into(),
            shapes,
            extent: None,
            scale: MapScale::default(),
            value_title: String::new(),
            values: Vec::new(),
            place_title: String::new(),
            places: Vec::new(),
            link_title: String::new(),
            links: Vec::new(),
        }
    }

    /// The part of the earth that is shown at first: the world for the countries that are built in,
    /// and all regions of the host otherwise.
    #[must_use]
    pub fn extent(mut self, extent: MapExtent) -> MapSpec {
        self.extent = Some(extent);
        self
    }

    /// How values become colors.
    #[must_use]
    pub fn scale(mut self, scale: MapScale) -> MapSpec {
        self.scale = scale;
        self
    }

    /// The values of regions, by identity, and what they mean. `None` in place of a number says
    /// that the value of this region is missing.
    #[must_use]
    pub fn values<I: Into<String>, V: Into<Option<f64>>>(
        mut self,
        title: impl Into<String>,
        values: impl IntoIterator<Item = (I, V)>,
    ) -> MapSpec {
        self.value_title = title.into();
        let values = values.into_iter();
        self.values = values.map(|(id, v)| (Id::new(id), v.into())).collect();
        self
    }

    /// The values of regions by the names that people write, as [`MapShapes::named`] finds them, and the
    /// names that got no color: those of no region, and further ones of a region that has a value.
    ///
    /// ```
    /// use rune_kit_extended::model::map::{MapShapes, MapSpec};
    ///
    /// let values = [("Deutschland", 420.0), ("France", 310.0), ("Atlantis", 5.0)];
    /// let map = MapSpec::new("Sales by country", MapShapes::world());
    /// let (map, unknown) = map.named_values("Sales", values);
    /// assert_eq!(unknown, ["Atlantis"]);
    /// assert!(map.check().is_ok());
    /// ```
    #[must_use]
    pub fn named_values<N: Into<String>, V: Into<Option<f64>>>(
        self,
        title: impl Into<String>,
        values: impl IntoIterator<Item = (N, V)>,
    ) -> (MapSpec, Vec<String>) {
        let (mut found, mut unknown) = (Vec::new(), Vec::new());
        let regions = self.shapes.names();
        let mut seen = HashSet::new();
        for (name, value) in values {
            let name = name.into();
            match regions.get(&written(&name)) {
                Some(id) if seen.insert(id.clone()) => found.push((id.as_str().to_owned(), value)),
                _ => unknown.push(name),
            }
        }
        (self.values(title, found), unknown)
    }

    /// The places, and what their values mean.
    #[must_use]
    pub fn places(mut self, title: impl Into<String>, places: Vec<MapPlace>) -> MapSpec {
        self.place_title = title.into();
        self.places = places;
        self
    }

    /// The connections between places, and what their values mean.
    #[must_use]
    pub fn links(mut self, title: impl Into<String>, links: Vec<MapLink>) -> MapSpec {
        self.link_title = title.into();
        self.links = links;
        self
    }

    /// The title.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The regions.
    pub fn shapes(&self) -> &MapShapes {
        &self.shapes
    }

    /// Whether the map can be shown.
    ///
    /// # Errors
    ///
    /// A value that is not finite, a repeated identity or one that the map does not have, a place that
    /// is not on the earth, a place or connection with a negative value, a scale or an extent that is
    /// not valid, or more places or connections than the limit.
    pub fn check(&self) -> Result<(), MapError> {
        self.scale.check()?;
        self.extent.map_or(Ok(()), MapExtent::check)?;
        let mut seen = HashSet::new();
        for (index, (id, value)) in self.values.iter().enumerate() {
            if self.shapes.find(id).is_none() {
                return Err(ModelError::UnknownId { id: id.clone() }.into());
            }
            if !seen.insert(id) {
                return Err(ModelError::DuplicateId { id: id.clone() }.into());
            }
            if value.is_some_and(|v| !v.is_finite()) {
                return Err(ModelError::NonFinite { index }.into());
            }
        }
        if self.places.len() > MOST_MAP_PLACES {
            let limit = "map_places";
            return Err(ModelError::LimitExceeded { limit }.into());
        }
        seen.clear();
        for (index, place) in self.places.iter().enumerate() {
            if !seen.insert(&place.id) {
                let id = place.id.clone();
                return Err(ModelError::DuplicateId { id }.into());
            }
            if place.at.iter().chain(&place.value).any(|v| !v.is_finite()) {
                return Err(ModelError::NonFinite { index }.into());
            }
            if !on_earth(place.at) {
                return Err(MapError::InvalidPlace { index });
            }
            if place.value.is_some_and(|v| v < 0.0) {
                return Err(MapError::NegativeValue { index });
            }
        }
        self.check_links()
    }

    fn check_links(&self) -> Result<(), MapError> {
        if self.links.len() > MOST_MAP_LINKS {
            let limit = "map_links";
            return Err(ModelError::LimitExceeded { limit }.into());
        }
        let places: HashSet<&Id> = self.places.iter().map(|p| &p.id).collect();
        let mut seen = HashSet::new();
        for (index, link) in self.links.iter().enumerate() {
            if let Some(end) = [&link.from, &link.to]
                .iter()
                .find(|e| !places.contains(**e))
            {
                let id = (*end).clone();
                return Err(ModelError::UnknownId { id }.into());
            }
            if !seen.insert(&link.id) {
                let id = link.id.clone();
                return Err(ModelError::DuplicateId { id }.into());
            }
            if link.value.is_some_and(|v| !v.is_finite()) {
                return Err(ModelError::NonFinite { index }.into());
            }
            if link.value.is_some_and(|v| v < 0.0) {
                return Err(MapError::NegativeValue { index });
            }
        }
        Ok(())
    }

    pub(crate) fn shown_extent(&self) -> MapExtent {
        self.extent.unwrap_or_else(|| self.shapes.extent())
    }

    /// Whether another map lays out like this one.
    pub(crate) fn same_ground(&self, other: &MapSpec) -> bool {
        self.shapes.shares(&other.shapes) && self.extent == other.extent
    }
}
