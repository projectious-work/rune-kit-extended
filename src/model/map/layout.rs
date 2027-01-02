//! The map laid flat: every region, place and line of the grid in units of the map, and the way
//! from one to the next.

use super::MapError;
use super::detail::Borders;
use super::effort::{MOST_PAIRS, can_be_filled};
use super::extent::MapExtent;
use super::frame::{Frame, Rect};
use super::label::{inside, spot};
use super::project::Projection;
use super::shapes::{MapRegion, over};
use super::spec::MapSpec;

/// The longer side of what zoom 1 shows, in units of the map.
const UNITS: f64 = 1_000.0;
/// The longest piece of a line, in degrees: a parallel bends on the map.
const LONGEST: f64 = 2.0;
/// The most points that this adds to a map and to one ring. Edges beyond that stay straight, so
/// that long ones cannot fill the memory.
const MOST_PIECES: usize = 100_000;
const MOST_RING_PIECES: usize = 2_000;
/// The parallels between which the whole earth is shown at first.
const WORLD_SOUTH: f64 = -57.0;
const WORLD_NORTH: f64 = 84.0;

/// A direction of the keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Toward {
    Left,
    Right,
    Up,
    Down,
}

/// A region on the map.
#[derive(Clone, Debug)]
pub(crate) struct RegionShape {
    /// Outer rings and holes: a place inside an odd number of them is in the region.
    pub(crate) rings: Vec<Vec<[f32; 2]>>,
    /// For each point of the rings, whether the way to it follows the edge at the date line, where the
    /// source cuts regions: that is no border.
    pub(crate) hidden: Vec<Vec<bool>>,
    /// `[left, top, right, bottom]` of all rings, and of the largest polygon.
    pub(crate) bounds: [f32; 4],
    pub(crate) main: [f32; 4],
    /// Where its name stands.
    pub(crate) middle: [f32; 2],
}

impl RegionShape {
    pub(crate) fn contains(&self, at: [f32; 2]) -> bool {
        let [left, top, right, bottom] = self.bounds;
        let [x, y] = at;
        (left..=right).contains(&x) && (top..=bottom).contains(&y) && inside(&self.rings, at)
    }

    /// The longer side of its largest part.
    pub(crate) fn extent(&self) -> f32 {
        let [left, top, right, bottom] = self.main;
        (right - left).max(bottom - top)
    }
}

/// Everything that does not change while the user moves the map.
#[derive(Clone, Debug)]
pub(crate) struct Layout {
    projection: Projection,
    /// Units for one radius of the earth.
    unit: f64,
    /// By the position of the region; `None` for one that is on the other side of the earth.
    pub(crate) regions: Vec<Option<RegionShape>>,
    pub(crate) borders: Borders,
    /// The meridians and parallels.
    pub(crate) grid: Vec<Vec<[f32; 2]>>,
    /// The edge of the whole earth; `None` where the sea fills the view.
    pub(crate) edge: Option<Vec<[f32; 2]>>,
    home: Rect,
    reach: Rect,
}

/// The places between two, so that no piece is longer than `most` degrees, with the second one.
fn pieces(from: [f64; 2], to: [f64; 2], most: f64) -> impl Iterator<Item = [f64; 2]> {
    let mut wide = to[0] - from[0];
    // The short way around the earth.
    if wide.abs() > 180.0 {
        wide -= 360.0 * wide.signum();
    }
    let high = to[1] - from[1];
    let count = (wide.abs().max(high.abs()) / most).ceil().max(1.0);
    (1..=count as usize).map(move |i| {
        let share = i as f64 / count;
        if share >= 1.0 {
            to
        } else {
            [from[0] + wide * share, from[1] + high * share]
        }
    })
}

pub(super) fn bounds<'a>(points: impl Iterator<Item = &'a [f32; 2]>) -> [f32; 4] {
    points.fold(
        [
            f32::INFINITY,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NEG_INFINITY,
        ],
        |[left, top, right, bottom], &[x, y]| {
            [left.min(x), top.min(y), right.max(x), bottom.max(y)]
        },
    )
}

fn box_size([left, top, right, bottom]: [f32; 4]) -> f32 {
    (right - left) * (bottom - top)
}

/// The box around places of the earth that the map has.
fn around(projection: Projection, points: impl Iterator<Item = [f64; 2]>) -> Rect {
    points.filter_map(|p| projection.to_map(p)).fold(
        [
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        ],
        |[left, top, right, bottom], [x, y]| [left.min(x), top.min(y), right.max(x), bottom.max(y)],
    )
}

/// The edge of an extent as a line with many points.
fn rim([west, south]: [f64; 2], wide: f64, north: f64) -> impl Iterator<Item = [f64; 2]> {
    (0..=64).flat_map(move |i| {
        let share = f64::from(i) / 64.0;
        let (x, y) = (west + wide * share, south + (north - south) * share);
        [
            [x, south],
            [x, north],
            [west, y],
            [west + wide, y],
            [x, (south + north) / 2.0],
        ]
    })
}

/// A step of the grid that gives about five lines over `span` degrees.
fn grid_step(span: f64) -> f64 {
    let steps = [
        0.01, 0.02, 0.05, 0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 30.0,
    ];
    let found = steps.into_iter().find(|step| span / step <= 7.0);
    found.unwrap_or(30.0)
}

impl Layout {
    /// The layout of a map that [`MapSpec::check`] accepts.
    ///
    /// # Errors
    ///
    /// Regions whose edges cross each other so often on the map that filling them takes too long.
    pub(crate) fn new(spec: &MapSpec) -> Result<Layout, MapError> {
        let extent = spec.shown_extent();
        let projection = Projection::of(extent);
        let (south_west, wide, north) = match extent {
            MapExtent::World => ([-180.0, WORLD_SOUTH], 360.0, WORLD_NORTH),
            MapExtent::Bounds {
                west, south, north, ..
            } => ([west, south], extent.width(), north),
        };
        // The equator, which is the widest line of the whole earth.
        let widest = (extent == MapExtent::World).then_some([[-180.0, 0.0], [180.0, 0.0]]);
        let rim_of = rim(south_west, wide, north).chain(widest.into_iter().flatten());
        let home = around(projection, rim_of);
        let unit = UNITS / (home[2] - home[0]).max(home[3] - home[1]).max(1e-9);
        let home = home.map(|v| v * unit);
        let whole = extent == MapExtent::World;
        let reach = if whole {
            around(projection, rim([-180.0, -90.0], 360.0, 90.0)).map(|v| v * unit)
        } else {
            home
        };
        let mut layout = Layout {
            projection,
            unit,
            regions: Vec::new(),
            borders: Borders::default(),
            grid: Vec::new(),
            edge: None,
            home,
            reach,
        };
        if whole {
            let up = (-90..=90).step_by(2).map(|lat| [180.0, f64::from(lat)]);
            let down = (-90..=90)
                .rev()
                .step_by(2)
                .map(|lat| [-180.0, f64::from(lat)]);
            layout.edge = Some(up.chain(down).filter_map(|p| layout.place(p)).collect());
        }
        // Lines of a small part of the earth need shorter pieces to bend as smoothly.
        let most = (wide.max(north - south_west[1]) / 40.0).clamp(1e-3, LONGEST);
        let (mut spare, mut pairs) = (MOST_PIECES, [MOST_PAIRS; 2]);
        let regions = spec.shapes.regions().iter();
        layout.regions = regions
            .map(|region| layout.region(region, most, &mut spare))
            .collect();
        for region in layout.regions.iter().flatten() {
            if !can_be_filled(region.rings.iter(), &mut pairs) {
                return Err(over("map_crossings"));
            }
        }
        layout.borders = Borders::of(&layout.regions);
        layout.grid = layout.lines(south_west, wide, north, whole);
        Ok(layout)
    }

    /// The length of a degree of the equator, in units of the map.
    #[cfg(feature = "marks")]
    pub(crate) fn degree(&self) -> f32 {
        self.unit.to_radians() as f32
    }

    /// Where a place of the earth is, in units of the map.
    pub(crate) fn place(&self, at: [f64; 2]) -> Option<[f32; 2]> {
        let at = self.projection.to_map(at)?;
        Some(at.map(|v| (v * self.unit) as f32))
    }

    /// The shortest way over the earth between two places, as lines: it is cut where it leaves one
    /// side of the map to come back on the other.
    pub(crate) fn way(&self, from: [f64; 2], to: [f64; 2]) -> Vec<Vec<[f32; 2]>> {
        let vector = |[lon, lat]: [f64; 2]| {
            let (lon, lat) = (lon.to_radians(), lat.to_radians());
            [lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin()]
        };
        let (a, b) = (vector(from), vector(to));
        let dot: f64 = (0..3).map(|i| a[i] * b[i]).sum();
        let angle = dot.clamp(-1.0, 1.0).acos();
        // Opposite places have no shortest way; the line then follows longitude and latitude.
        let round = angle > 1e-6 && angle < std::f64::consts::PI - 1e-6;
        let count = (angle.to_degrees() / LONGEST).ceil().max(1.0) as usize;
        let mut lines = Vec::new();
        let mut line: Vec<[f32; 2]> = Vec::new();
        let mut last = from[0];
        for i in 0..=count {
            let share = i as f64 / count as f64;
            let at = if i == 0 {
                from
            } else if i == count {
                to
            } else if round {
                let weights = [((1.0 - share) * angle).sin(), (share * angle).sin()];
                let [x, y, z] = [0, 1, 2].map(|i| a[i] * weights[0] + b[i] * weights[1]);
                [y.atan2(x).to_degrees(), z.atan2(x.hypot(y)).to_degrees()]
            } else {
                [0, 1].map(|i| from[i] + (to[i] - from[i]) * share)
            };
            let torn = self.projection == Projection::World && (at[0] - last).abs() > 180.0;
            last = at[0];
            let place = self.place(at);
            if torn || place.is_none() {
                lines.push(std::mem::take(&mut line));
            }
            line.extend(place);
        }
        lines.push(line);
        lines.retain(|line| line.len() > 1);
        lines
    }

    pub(crate) fn to_earth(&self, at: [f64; 2]) -> [f64; 2] {
        self.projection.to_earth(at.map(|v| v / self.unit))
    }

    /// Like [`Layout::place`] for the middle of a view.
    pub(crate) fn center(&self, at: [f64; 2]) -> Option<[f64; 2]> {
        Some(self.projection.to_map(at)?.map(|v| v * self.unit))
    }

    pub(crate) fn frame(&self) -> Frame {
        Frame::new(self.home, self.reach)
    }

    fn region(&self, region: &MapRegion, most: f64, spare: &mut usize) -> Option<RegionShape> {
        let mut rings = Vec::new();
        let mut hidden = Vec::new();
        let mut main: Option<([f32; 4], usize, usize)> = None;
        for polygon in &region.polygons {
            let from = rings.len();
            for ring in polygon {
                let Some((flat, edge)) = self.ring(ring, most, spare) else {
                    // An outer ring too far away takes its holes with it.
                    if rings.len() == from {
                        break;
                    }
                    continue;
                };
                rings.push(flat);
                hidden.push(edge);
            }
            if let Some(outer) = rings.get(from) {
                let bounds = bounds(outer.iter());
                if main.is_none_or(|(largest, ..)| box_size(bounds) > box_size(largest)) {
                    main = Some((bounds, from, rings.len()));
                }
            }
        }
        let (main, from, to) = main?;
        Some(RegionShape {
            bounds: bounds(rings.iter().flatten()),
            middle: spot(&rings[from..to], main),
            main,
            rings,
            hidden,
        })
    }

    /// A ring on the map and which ways are hidden; `None` where a part is too far away.
    fn ring(
        &self,
        ring: &[[f64; 2]],
        most: f64,
        spare: &mut usize,
    ) -> Option<(Vec<[f32; 2]>, Vec<bool>)> {
        let mut flat: Vec<[f32; 2]> = Vec::with_capacity(ring.len() + 1);
        let mut edge = Vec::with_capacity(ring.len() + 1);
        let mut own = MOST_RING_PIECES;
        let mut from = *ring.last()?;
        for &to in ring {
            let at_edge = |p: [f64; 2]| p[0].abs() >= 180.0 || p[1].abs() >= 90.0;
            let hidden = at_edge(from) && at_edge(to);
            let bends = own > 0 && *spare > 0;
            let most = if bends { most } else { f64::INFINITY };
            for (i, piece) in pieces(from, to, most).enumerate() {
                let next = self.place(piece)?;
                let added = usize::from(i > 0);
                (own, *spare) = (own.saturating_sub(added), spare.saturating_sub(added));
                // Two points of the earth can be one on the map.
                if flat.last() != Some(&next) {
                    flat.push(next);
                    edge.push(hidden);
                }
            }
            from = to;
        }
        if flat.len() > 1 && flat.first() == flat.last() {
            flat.pop();
            edge.pop();
        }
        Some((flat, edge))
    }

    /// The meridians and parallels in and around the extent.
    fn lines(
        &self,
        [west, south]: [f64; 2],
        wide: f64,
        north: f64,
        whole: bool,
    ) -> Vec<Vec<[f32; 2]>> {
        let step = grid_step(wide.max(north - south));
        // A view that is wider or higher than the extent shows some of what is around it.
        let (more_x, more_y) = if whole {
            (0.0, 90.0)
        } else {
            (wide, north - south)
        };
        let lons = (
            west - more_x,
            (west + wide + more_x).min(west - more_x + 360.0),
        );
        let lats = ((south - more_y).max(-90.0), (north + more_y).min(90.0));
        let every = |(from, to): (f64, f64)| {
            let first = (from / step).ceil();
            (0..400)
                .map(move |i| (first + f64::from(i)) * step)
                .take_while(move |&v| v <= to)
        };
        let piece =
            |(from, to): (f64, f64), share: i32| from + (to - from) * f64::from(share) / 90.0;
        let mut out = Vec::new();
        let mut add = |points: &mut dyn Iterator<Item = [f64; 2]>| {
            let mut line = Vec::new();
            for point in points {
                match self.place(point) {
                    Some(at) => line.push(at),
                    None => out.push(std::mem::take(&mut line)),
                }
            }
            out.push(line);
        };
        for lon in every(lons) {
            add(&mut (0..=90).map(|i| [lon, piece(lats, i)]));
        }
        for lat in every(lats) {
            add(&mut (0..=90).map(|i| [piece(lons, i), lat]));
        }
        out.retain(|line| line.len() > 1);
        out
    }

    /// The region at a place of the map.
    pub(crate) fn region_at(&self, at: [f64; 2]) -> Option<usize> {
        let at = at.map(|v| v as f32);
        let found = |region: &Option<RegionShape>| region.as_ref().is_some_and(|r| r.contains(at));
        // Of regions above each other the last one is drawn on top.
        self.regions.iter().rposition(found)
    }
}

/// The nearest place in a direction: one that is more that way than sideways, or else any that
/// lies that way at all.
pub(crate) fn nearest(from: [f32; 2], toward: Toward, places: &[[f32; 2]]) -> Option<usize> {
    let ways = |at: [f32; 2]| {
        let (x, y) = (at[0] - from[0], at[1] - from[1]);
        match toward {
            Toward::Left => (-x, y.abs()),
            Toward::Right => (x, y.abs()),
            Toward::Up => (-y, x.abs()),
            Toward::Down => (y, x.abs()),
        }
    };
    let best = |narrow: bool| {
        let all = places.iter().enumerate().map(|(i, &at)| (i, ways(at)));
        let there =
            all.filter(|(_, (along, aside))| *along > 0.01 && (!narrow || *aside <= *along));
        let cost = |(along, aside): (f32, f32)| along + 2.0 * aside;
        there
            .min_by(|a, b| cost(a.1).total_cmp(&cost(b.1)))
            .map(|(i, _)| i)
    };
    best(true).or_else(|| best(false))
}
