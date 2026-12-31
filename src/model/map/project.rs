//! From the round earth to the flat map and back. Both ways of laying it flat keep areas.

use std::f64::consts::PI;

use super::extent::MapExtent;

/// The numbers of the Equal Earth projection (Šavrič, Patterson and Jenny, 2018).
const A: [f64; 4] = [1.340_264, -0.081_106, 0.000_893, 0.003_796];
const HALF_ROOT: f64 = 0.866_025_403_784_438_6;
/// What lies further from the middle than about 100 degrees is left out: near the opposite point
/// the map would be torn apart.
const LEAST_COS: f64 = -0.17;

/// A way of laying the earth flat, with x to the east and y to the south, in radii of the earth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Projection {
    /// Equal Earth, for the whole earth.
    World,
    /// Lambert's azimuthal equal-area projection around a middle in radians, for a part of it.
    Around { lon: f64, sin: f64, cos: f64 },
}

fn equal_earth_y(t: f64) -> f64 {
    let s = t * t;
    t * (A[0] + A[1] * s + s * s * s * (A[2] + A[3] * s))
}

fn equal_earth_slope(t: f64) -> f64 {
    let s = t * t;
    A[0] + 3.0 * A[1] * s + s * s * s * (7.0 * A[2] + 9.0 * A[3] * s)
}

impl Projection {
    pub(super) fn of(extent: MapExtent) -> Projection {
        let MapExtent::Bounds {
            west, south, north, ..
        } = extent
        else {
            return Projection::World;
        };
        if extent.width() > 180.0 {
            return Projection::World;
        }
        let lat = ((south + north) / 2.0).to_radians();
        Projection::Around {
            lon: (west + extent.width() / 2.0).to_radians(),
            sin: lat.sin(),
            cos: lat.cos(),
        }
    }

    /// The place on the map; `None` for what is too far from the middle.
    pub(super) fn to_map(self, [lon, lat]: [f64; 2]) -> Option<[f64; 2]> {
        let (lon, lat) = (lon.to_radians(), lat.to_radians());
        match self {
            Projection::World => {
                let t = (HALF_ROOT * lat.sin()).asin();
                let x = lon * t.cos() / (HALF_ROOT * equal_earth_slope(t));
                Some([x, -equal_earth_y(t)])
            }
            Projection::Around {
                lon: middle,
                sin,
                cos,
            } => {
                let turn = lon - middle;
                let away = sin * lat.sin() + cos * lat.cos() * turn.cos();
                let wide = (2.0 / (1.0 + away)).sqrt();
                (away > LEAST_COS).then(|| {
                    let up = cos * lat.sin() - sin * lat.cos() * turn.cos();
                    [wide * lat.cos() * turn.sin(), -wide * up]
                })
            }
        }
    }

    /// The place on the earth, in degrees; the nearest one for a place beside the map.
    pub(super) fn to_earth(self, [x, y]: [f64; 2]) -> [f64; 2] {
        let (lon, lat) = match self {
            Projection::World => {
                let most = HALF_ROOT.asin();
                let mut t = (-y / A[0]).clamp(-most, most);
                for _ in 0..12 {
                    let off = (equal_earth_y(t) + y) / equal_earth_slope(t);
                    t = (t - off).clamp(-most, most);
                }
                let lat = (t.sin() / HALF_ROOT).clamp(-1.0, 1.0).asin();
                (x * HALF_ROOT * equal_earth_slope(t) / t.cos(), lat)
            }
            Projection::Around {
                lon: middle,
                sin,
                cos,
            } => {
                let up = -y;
                let far = x.hypot(up).min(2.0);
                if far < 1e-12 {
                    (middle, sin.atan2(cos))
                } else {
                    let (sin_c, cos_c) = (2.0 * (far / 2.0).asin()).sin_cos();
                    let lat = cos_c * sin + up * sin_c * cos / far;
                    let turn = (x * sin_c).atan2(far * cos * cos_c - up * sin * sin_c);
                    (middle + turn, lat.clamp(-1.0, 1.0).asin())
                }
            }
        };
        let lon = match self {
            Projection::World => lon.clamp(-PI, PI),
            Projection::Around { .. } => (lon + PI).rem_euclid(2.0 * PI) - PI,
        };
        [lon.to_degrees(), lat.to_degrees()]
    }
}
