//! `MapExtent`: the part of the earth that a map shows at first.

use super::MapError;

/// The part of the earth that a map shows when nobody has zoomed. It decides how the round earth is
/// laid flat, too: a part of it is laid flat around its own middle, so that it is not skewed.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum MapExtent {
    /// The whole earth, without the Antarctic until the user moves there.
    World,
    /// Between these meridians and parallels, in degrees. A west greater than the east reaches over
    /// the date line.
    Bounds {
        /// The western edge.
        west: f64,
        /// The southern edge.
        south: f64,
        /// The eastern edge.
        east: f64,
        /// The northern edge.
        north: f64,
    },
}

const fn bounds(west: f64, south: f64, east: f64, north: f64) -> MapExtent {
    MapExtent::Bounds {
        west,
        south,
        east,
        north,
    }
}

impl MapExtent {
    /// Europe up to the Ural, with Iceland and Cyprus.
    pub const EUROPE: MapExtent = bounds(-11.0, 35.0, 41.0, 70.0);
    /// Africa.
    pub const AFRICA: MapExtent = bounds(-18.0, -35.0, 51.0, 37.0);
    /// Asia without the north of Russia.
    pub const ASIA: MapExtent = bounds(40.0, -10.0, 140.0, 54.0);
    /// North and Central America.
    pub const NORTH_AMERICA: MapExtent = bounds(-140.0, 9.0, -58.0, 68.0);
    /// South America.
    pub const SOUTH_AMERICA: MapExtent = bounds(-81.0, -55.0, -35.0, 12.0);
    /// Australia, New Zealand and the islands around them.
    pub const OCEANIA: MapExtent = bounds(113.0, -46.0, -175.0, 2.0);

    pub(super) fn check(self) -> Result<(), MapError> {
        let MapExtent::Bounds {
            west,
            south,
            east,
            north,
        } = self
        else {
            return Ok(());
        };
        let lons = [west, east].iter().all(|v| (-180.0..=180.0).contains(v));
        let lats = [south, north].iter().all(|v| (-90.0..=90.0).contains(v));
        // Less than some ten meters leaves nothing to compute with.
        let wide = self.width() > 1e-4 && north - south > 1e-4;
        (lons && lats && wide)
            .then_some(())
            .ok_or(MapError::InvalidExtent)
    }

    /// The degrees from west to east.
    pub(super) fn width(self) -> f64 {
        match self {
            MapExtent::World => 360.0,
            MapExtent::Bounds { west, east, .. } if west > east => east + 360.0 - west,
            MapExtent::Bounds { west, east, .. } => east - west,
        }
    }
}
