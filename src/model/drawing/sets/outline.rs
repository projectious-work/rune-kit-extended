//! The circles and ellipses of a diagram of sets.

use std::f64::consts::{PI, TAU};

/// An ellipse: its middle, its two radii and how far it is turned. A circle has two equal radii.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Outline {
    pub(crate) center: [f64; 2],
    pub(crate) radii: [f64; 2],
    pub(crate) turn: f64,
}

/// The places at which an outline is looked at for its name and its bounds.
const LOOKS: u32 = 360;

impl Outline {
    pub(super) fn circle(center: [f64; 2], radius: f64) -> Outline {
        Outline {
            center,
            radii: [radius; 2],
            turn: 0.0,
        }
    }

    /// The place at an angle, counted from the longer radius.
    pub(crate) fn at(&self, angle: f64) -> [f64; 2] {
        let (sin, cos) = angle.sin_cos();
        let (x, y) = (self.radii[0] * cos, self.radii[1] * sin);
        let (sin, cos) = self.turn.sin_cos();
        [
            self.center[0] + x * cos - y * sin,
            self.center[1] + x * sin + y * cos,
        ]
    }

    /// Below 0 inside, 0 on the outline and above 0 outside.
    pub(super) fn outside(&self, at: [f64; 2]) -> f64 {
        let (x, y) = (at[0] - self.center[0], at[1] - self.center[1]);
        let (sin, cos) = self.turn.sin_cos();
        let (x, y) = (x * cos + y * sin, y * cos - x * sin);
        (x / self.radii[0]).powi(2) + (y / self.radii[1]).powi(2) - 1.0
    }

    /// Whether it is the same outline but for rounding.
    pub(super) fn is_same(&self, other: &Outline) -> bool {
        let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
        near(self.center[0], other.center[0])
            && near(self.center[1], other.center[1])
            && near(self.radii[0], other.radii[0])
            && near(self.radii[1], other.radii[1])
            && near(self.turn, other.turn)
    }

    fn looks(&self) -> impl Iterator<Item = [f64; 2]> + '_ {
        (0..LOOKS).map(|n| self.at(TAU * f64::from(n) / f64::from(LOOKS)))
    }
}

/// The usual outlines of one to four sets, in which every combination has a region.
pub(super) fn usual(count: usize, radius: f64) -> Vec<Outline> {
    let circle = |x: f64, y: f64| Outline::circle([x * radius, y * radius], radius);
    // As in the manual of TikZ: the circles are a fifth larger than they are far from the middle.
    let far = 1.0 / 1.2;
    match count {
        1 => vec![circle(0.0, 0.0)],
        2 => vec![circle(-0.6, 0.0), circle(0.6, 0.0)],
        // Two above, one below.
        3 => {
            let (across, half) = (far * 0.75f64.sqrt(), far / 2.0);
            vec![
                circle(-across, -half),
                circle(across, -half),
                circle(0.0, far),
            ]
        }
        // Four circles cannot have all fifteen regions, four ellipses can.
        _ => [
            (-0.72, 0.24, PI / 4.0),
            (-0.24, -0.24, PI / 4.0),
            (0.24, -0.24, -PI / 4.0),
            (0.72, 0.24, -PI / 4.0),
        ]
        .map(|(x, y, turn)| Outline {
            center: [x * radius, y * radius],
            radii: [1.68 * radius, 0.96 * radius],
            turn,
        })
        .to_vec(),
    }
}

/// Two circles for what is only in the first set, only in the second and in both.
pub(super) fn in_proportion(
    [a, b, both]: [f64; 3],
    radius: f64,
    apart: f64,
) -> Option<Vec<Outline>> {
    let (first, second) = (a + both, b + both);
    // A sum can be too large although its parts are not.
    let most = first.max(second);
    if a < 0.0 || b < 0.0 || both < 0.0 || first <= 0.0 || second <= 0.0 || !most.is_finite() {
        return None;
    }
    let (ra, rb) = (
        radius * (first / most).sqrt(),
        radius * (second / most).sqrt(),
    );
    // So small beside the other one that nobody would see it.
    if ra.min(rb) < 1.0 {
        return None;
    }
    let share = both / most * PI * radius * radius;
    let distance = if both == 0.0 {
        ra + rb + apart
    } else if a == 0.0 || b == 0.0 {
        (ra - rb).abs() / 2.0
    } else {
        let (mut near, mut far) = ((ra - rb).abs(), ra + rb);
        for _ in 0..60 {
            let middle = f64::midpoint(near, far);
            if shared(ra, rb, middle) > share {
                near = middle;
            } else {
                far = middle;
            }
        }
        f64::midpoint(near, far)
    };
    let middle = (distance + rb - ra) / 2.0;
    Some(vec![
        Outline::circle([-middle, 0.0], ra),
        Outline::circle([distance - middle, 0.0], rb),
    ])
}

/// The area that two circles at a distance share.
fn shared(a: f64, b: f64, distance: f64) -> f64 {
    if distance <= (a - b).abs() {
        return PI * a.min(b).powi(2);
    }
    if distance >= a + b {
        return 0.0;
    }
    let part = |r: f64, other: f64| {
        let off = (distance * distance + r * r - other * other) / (2.0 * distance);
        let off = off.clamp(-r, r);
        r * r * (off / r).acos() - off * (r * r - off * off).sqrt()
    };
    part(a, b) + part(b, a)
}

pub(super) fn bounds(outlines: &[Outline]) -> [f64; 4] {
    let none = [
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    ];
    outlines
        .iter()
        .flat_map(Outline::looks)
        .fold(none, |[l, t, r, b], [x, y]| {
            [l.min(x), t.min(y), r.max(x), b.max(y)]
        })
}

/// A place on the outline of one set that no other set covers, and the direction away from it: the
/// upper corner that is on its side of the diagram, or the lower one for a set below the others.
pub(super) fn name_place(outlines: &[Outline], at: usize) -> Option<([f64; 2], [f64; 2])> {
    let outline = outlines.get(at)?;
    let count = outlines.len() as f64;
    let middle = |side: usize| outlines.iter().map(|o| o.center[side]).sum::<f64>() / count;
    let (x, y) = (outline.center[0] - middle(0), outline.center[1] - middle(1));
    let side = |v: f64| if v.abs() < 1.0 { 0.0 } else { v.signum() };
    let up = if y > 1.0 && x.abs() < 1.0 { 1.0 } else { -1.0 };
    let wish = [side(x) * 0.8, up];
    let others = || outlines.iter().enumerate().filter(|(n, _)| *n != at);
    let free = |place: &[f64; 2]| others().all(|(_, o)| o.outside(*place) > 0.0);
    let good = |p: &[f64; 2]| (p[0] - middle(0)) * wish[0] + (p[1] - middle(1)) * wish[1];
    let best = outline
        .looks()
        .filter(free)
        .max_by(|a, b| good(a).total_cmp(&good(b)))?;
    let long = wish[0].hypot(wish[1]);
    Some((best, wish.map(|v| v / long)))
}
