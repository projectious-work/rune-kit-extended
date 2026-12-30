//! `MapShapes`: the regions of a map as rings on the earth, those built in or the host's own.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use super::MapError;
use super::countries::COUNTRIES;
use super::extent::MapExtent;
use super::geojson;
use crate::model::base::{Id, ModelError};

/// The most regions of a map.
pub const MOST_MAP_REGIONS: usize = 5_000;
/// The most points of all rings of a map.
pub const MOST_MAP_POINTS: usize = 200_000;
/// The most points of one ring.
pub const MOST_RING_POINTS: usize = 20_000;
/// The most bytes of a GeoJSON text.
pub const MOST_MAP_BYTES: usize = 8 * 1024 * 1024;

/// The countries of Natural Earth, made by `scripts/world-map.py`, which describes the format.
static WORLD: &[u8] = include_bytes!("world.bin");
/// The steps of one degree in `world.bin`.
const GRID: f64 = 100.0;

/// The area of a region: polygons, each an outer ring and its holes. A ring is a list of
/// longitude and latitude in degrees; the last point need not repeat the first.
///
/// A ring must not reach over the date line: what lies on both sides of it is two polygons, as
/// GeoJSON asks for.
#[derive(Clone, Debug, PartialEq)]
pub struct MapRegion {
    /// The identity.
    pub id: Id,
    /// The name.
    pub title: String,
    pub(super) polygons: Vec<Vec<Vec<[f64; 2]>>>,
}

impl MapRegion {
    /// A region without an area so far.
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> MapRegion {
        MapRegion {
            id: Id::new(id),
            title: title.into(),
            polygons: Vec::new(),
        }
    }

    /// Adds a polygon: its outer ring first, then its holes.
    #[must_use]
    pub fn polygon(mut self, rings: Vec<Vec<[f64; 2]>>) -> MapRegion {
        self.polygons.push(rings);
        self
    }

    fn rings(&self) -> impl Iterator<Item = &Vec<[f64; 2]>> {
        self.polygons.iter().flatten()
    }
}

/// The regions of a map. Clones share them, so one map of the world serves many views.
#[derive(Clone, Debug)]
pub struct MapShapes {
    regions: Arc<[MapRegion]>,
    places: Arc<HashMap<Id, usize>>,
    /// One and the same for shapes that differ in their names only.
    origin: Arc<()>,
    world: bool,
}

/// Reads the numbers of `world.bin`. Past the end it reads zeros.
struct Bytes(std::slice::Iter<'static, u8>);

impl Bytes {
    fn number(&mut self) -> usize {
        let (mut value, mut shift) = (0, 0);
        for &byte in self.0.by_ref() {
            value |= usize::from(byte & 0x7f) << shift;
            shift += 7;
            if byte & 0x80 == 0 || shift > 21 {
                break;
            }
        }
        value
    }

    fn step(&mut self) -> i32 {
        let value = self.number() as i32;
        (value >> 1) ^ -(value & 1)
    }
}

fn world() -> Vec<MapRegion> {
    let mut bytes = Bytes(WORLD.iter());
    let lines: Vec<Vec<[f64; 2]>> = (0..bytes.number())
        .map(|_| {
            let (mut x, mut y) = (0, 0);
            (0..bytes.number())
                .map(|_| {
                    x += bytes.step();
                    y += bytes.step();
                    [f64::from(x) / GRID, f64::from(y) / GRID]
                })
                .collect()
        })
        .collect();
    let ring = |bytes: &mut Bytes| {
        let mut ring: Vec<[f64; 2]> = Vec::new();
        for _ in 0..bytes.number() {
            let which = bytes.number();
            let line = lines.get(which / 2).map_or(&[][..], Vec::as_slice);
            // The last point of a line is the first one of the next.
            let kept = line.len().saturating_sub(1);
            if which.is_multiple_of(2) {
                ring.extend(&line[..kept]);
            } else {
                ring.extend(line.iter().rev().take(kept));
            }
        }
        ring
    };
    COUNTRIES
        .iter()
        .map(|&[two, _, _, title, _]| {
            let mut region = MapRegion::new(two, title);
            for _ in 0..bytes.number() {
                let rings = (0..bytes.number()).map(|_| ring(&mut bytes)).collect();
                region.polygons.push(rings);
            }
            region
        })
        .collect()
}

pub(super) fn over(limit: &'static str) -> MapError {
    ModelError::LimitExceeded { limit }.into()
}

/// The rings without a repeated last point, if they can be drawn.
fn checked(mut regions: Vec<MapRegion>) -> Result<Vec<MapRegion>, MapError> {
    if regions.len() > MOST_MAP_REGIONS {
        return Err(over("map_regions"));
    }
    let mut points = 0;
    for (index, region) in regions.iter_mut().enumerate() {
        for ring in region.polygons.iter_mut().flatten() {
            if ring.len() > 1 && ring.first() == ring.last() {
                ring.pop();
            }
            if ring.iter().flatten().any(|v| !v.is_finite()) {
                return Err(ModelError::NonFinite { index }.into());
            }
            if !ring.iter().copied().all(on_earth) {
                return Err(MapError::InvalidPlace { index });
            }
            if ring.len() < 3 {
                return Err(MapError::InvalidRing { index });
            }
            if ring.len() > MOST_RING_POINTS {
                return Err(over("map_ring_points"));
            }
            points += ring.len();
        }
        if region.polygons.is_empty() || region.polygons.iter().any(Vec::is_empty) {
            return Err(MapError::InvalidRing { index });
        }
        if points > MOST_MAP_POINTS {
            return Err(over("map_points"));
        }
    }
    Ok(regions)
}

/// A name without what does not matter for finding it.
pub(super) fn written(name: &str) -> String {
    name.trim().to_lowercase()
}

pub(crate) fn on_earth([lon, lat]: [f64; 2]) -> bool {
    (-180.0..=180.0).contains(&lon) && (-90.0..=90.0).contains(&lat)
}

impl MapShapes {
    /// The host's own regions.
    ///
    /// # Errors
    ///
    /// A repeated identity, a ring of fewer than three points, a point that is not on the earth, or
    /// more than a limit.
    pub fn new(regions: Vec<MapRegion>) -> Result<MapShapes, MapError> {
        MapShapes::with(checked(regions)?, false)
    }

    fn with(regions: Vec<MapRegion>, world: bool) -> Result<MapShapes, MapError> {
        let mut places = HashMap::with_capacity(regions.len());
        for (at, region) in regions.iter().enumerate() {
            if places.insert(region.id.clone(), at).is_some() {
                let id = region.id.clone();
                return Err(ModelError::DuplicateId { id }.into());
            }
        }
        Ok(MapShapes {
            regions: regions.into(),
            places: places.into(),
            origin: Arc::default(),
            world,
        })
    }

    /// The countries of the earth, built into the library. The identity of a country is its code of
    /// two letters (ISO 3166-1), such as `DE`; [`MapShapes::country`] finds it by other codes.
    ///
    /// The borders are those of Natural Earth at 1:50,000,000, which shows who controls a place, not
    /// who claims it. A host that has to show other borders passes regions of its own.
    pub fn world() -> MapShapes {
        // Read once, so that all maps of the world share it.
        static WORLD: OnceLock<MapShapes> = OnceLock::new();
        let read = || {
            MapShapes::with(world(), true).unwrap_or_else(|_| MapShapes {
                // The identities of the list are unique, as a test shows.
                regions: Arc::from([]),
                places: Arc::default(),
                origin: Arc::default(),
                world: true,
            })
        };
        WORLD.get_or_init(read).clone()
    }

    /// The identity of a country of [`MapShapes::world`] by its ISO 3166-1 code of two or three letters
    /// or of three digits, in capitals or not.
    pub fn country(code: &str) -> Option<Id> {
        let codes =
            |country: &&[&str; 5]| country[..3].iter().any(|c| c.eq_ignore_ascii_case(code));
        let found = COUNTRIES.iter().find(codes).filter(|_| !code.is_empty());
        found.map(|country| Id::new(country[0]))
    }

    /// The identity of a region by a name that people write: its identity or title, and for the countries
    /// of [`MapShapes::world`] also their codes and their English and German names. Capitals and spaces
    /// around the name do not matter.
    ///
    /// ```
    /// use rune_kit_extended::model::base::Id;
    /// use rune_kit_extended::model::map::MapShapes;
    ///
    /// let world = MapShapes::world();
    /// assert_eq!(world.named("österreich"), Some(Id::new("AT")));
    /// assert_eq!(world.named("Austria"), world.named("AUT"));
    /// ```
    pub fn named(&self, name: &str) -> Option<Id> {
        self.names().remove(&written(name))
    }

    /// The regions by all their names. A region's own identity and title come before what is known of
    /// countries.
    pub(super) fn names(&self) -> HashMap<String, Id> {
        let mut names = HashMap::new();
        let mut add = |name: &str, id: &Id| {
            let name = written(name);
            if !name.is_empty() {
                names.entry(name).or_insert_with(|| id.clone());
            }
        };
        self.regions.iter().for_each(|r| add(r.id.as_str(), &r.id));
        self.regions.iter().for_each(|r| add(&r.title, &r.id));
        if self.world {
            for country in COUNTRIES {
                let id = Id::new(country[0]);
                country.iter().for_each(|name| add(name, &id));
            }
        }
        names
    }

    /// The German name of a country of [`MapShapes::world`], for [`MapShapes::renamed`].
    ///
    /// ```
    /// use rune_kit_extended::model::base::Id;
    /// use rune_kit_extended::model::map::MapShapes;
    ///
    /// let world = MapShapes::world().renamed(MapShapes::german_name);
    /// let germany = world.find(&Id::new("DE")).map(|at| world.regions()[at].title.as_str());
    /// assert_eq!(germany, Some("Deutschland"));
    /// ```
    pub fn german_name(id: &Id) -> Option<String> {
        let found = COUNTRIES.iter().find(|country| country[0] == id.as_str());
        found.map(|country| country[4].to_owned())
    }

    /// The regions of a GeoJSON text: a feature collection whose features are polygons or groups of
    /// polygons. Features with other shapes are left out.
    ///
    /// `id` and `title` name the properties that hold the identity and the name. A feature without the
    /// first takes its own `id`, one without the second its identity.
    ///
    /// ```
    /// use rune_kit_extended::model::map::MapShapes;
    ///
    /// let text = r#"{"type": "FeatureCollection", "features": [{"type": "Feature",
    ///     "properties": {"code": "N", "name": "North"},
    ///     "geometry": {"type": "Polygon", "coordinates": [[[8, 50], [9, 50], [9, 51], [8, 50]]]}}]}"#;
    /// let shapes = MapShapes::from_geojson(text, "code", "name")?;
    /// assert_eq!(shapes.regions()[0].title, "North");
    /// # Ok::<(), rune_kit_extended::model::map::MapError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Text that is no GeoJSON of features, a feature without an identity, and what
    /// [`MapShapes::new`] refuses.
    pub fn from_geojson(text: &str, id: &str, title: &str) -> Result<MapShapes, MapError> {
        if text.len() > MOST_MAP_BYTES {
            return Err(over("map_bytes"));
        }
        MapShapes::new(geojson::regions(text, id, title)?)
    }

    /// These regions with other names, such as those of the host's language. A region for which
    /// `name` gives nothing keeps its name.
    #[must_use]
    pub fn renamed(&self, name: impl Fn(&Id) -> Option<String>) -> MapShapes {
        let mut regions = self.regions.to_vec();
        for region in &mut regions {
            if let Some(title) = name(&region.id) {
                region.title = title;
            }
        }
        MapShapes {
            regions: regions.into(),
            places: Arc::clone(&self.places),
            origin: Arc::clone(&self.origin),
            world: self.world,
        }
    }

    /// The regions in their order.
    pub fn regions(&self) -> &[MapRegion] {
        &self.regions
    }

    /// The position of the region with this identity.
    pub fn find(&self, id: &Id) -> Option<usize> {
        self.places.get(id).copied()
    }

    /// Whether both are the same regions, not only equal ones; their names may differ.
    pub(super) fn shares(&self, other: &MapShapes) -> bool {
        Arc::ptr_eq(&self.origin, &other.origin)
    }

    /// The narrowest range of longitudes with every ring, from west to east. The west is greater
    /// than the east where it reaches over the date line.
    fn longitudes(&self) -> [f64; 2] {
        let ends = |ring: &Vec<[f64; 2]>| {
            ring.iter()
                .fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], p| {
                    [a.min(p[0]), b.max(p[0])]
                })
        };
        let rings = self.regions.iter().flat_map(MapRegion::rings);
        let mut ranges: Vec<[f64; 2]> = rings.map(ends).collect();
        ranges.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let west = ranges.first().map_or(-180.0, |r| r[0]);
        let east = ranges.iter().fold(west, |east, r| east.max(r[1]));
        // Leave out the widest gap between them, which without another one is that at the date line.
        let (mut out, mut widest) = ([west, east], west + 360.0 - east);
        let mut last = west;
        for [from, to] in ranges {
            if from - last > widest {
                (out, widest) = ([from, last], from - last);
            }
            last = last.max(to);
        }
        out
    }

    /// The extent that shows every region.
    pub(super) fn extent(&self) -> MapExtent {
        let points = || self.regions.iter().flat_map(MapRegion::rings).flatten();
        if self.world || points().next().is_none() {
            return MapExtent::World;
        }
        let (south, north) = points().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), p| {
            (low.min(p[1]), high.max(p[1]))
        });
        let [west, east] = self.longitudes();
        let wide = if west > east {
            east + 360.0 - west
        } else {
            east - west
        };
        // A little room, which also keeps a region without width from leaving nothing to show.
        let (dx, dy) = (wide * 0.02 + 1e-3, (north - south) * 0.02 + 1e-3);
        MapExtent::Bounds {
            west: (west - dx).max(-180.0),
            south: (south - dy).max(-90.0),
            east: (east + dx).min(180.0),
            north: (north + dy).min(90.0),
        }
    }
}
