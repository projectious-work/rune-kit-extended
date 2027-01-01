//! Mind maps (`mind-map`): one concept in the middle and its branches around it, as circles that are
//! joined by bars which grow out of them, after the mind maps of TikZ.

use std::collections::BTreeSet;
use std::f64::consts::PI;
use std::sync::Arc;

use super::mindmap_label::{Fitted, fitted, shown, whole};
use super::mindmap_places::{places, thickness};
use super::{Anchor, Area, Paint, Picture, Sketch, Tone, Type};
use crate::model::base::{Id, ModelError};
use crate::model::graph::{Tree, TreeItem};

mod text;

/// The most concepts that a mind map has. With more, nobody finds the one they look for.
pub const MOST_CONCEPTS: usize = 500;

/// The least radius of a concept in the middle, beside it, and further out, in heights of its text.
const RADII: [f64; 4] = [2.6, 2.2, 1.9, 1.7];
/// In how many steps the color of the middle runs out into a bar that leads away from it.
const FADE: usize = 24;
/// How far a step reaches below the one before it, so that no seam shows.
const LAP: f32 = 1.0;

/// One concept in the middle and everything that hangs on it.
///
/// ```
/// use rune_kit_extended::model::drawing::Mindmap;
/// use rune_kit_extended::model::graph::TreeItem;
///
/// let map = Mindmap::new(vec![
///     TreeItem::new("trip", "Trip to Rome"),
///     TreeItem::new("stay", "Where to stay").below("trip"),
///     TreeItem::new("see", "What to see").below("trip"),
///     TreeItem::new("forum", "Forum").below("see"),
/// ])?;
/// assert_eq!(map.concepts().roots().len(), 1);
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mindmap {
    concepts: Tree,
    quiet: BTreeSet<Id>,
}

impl Mindmap {
    /// Checks the concepts. The one without a parent stands in the middle, the others around it,
    /// clockwise in the order of the host.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] above [`MOST_CONCEPTS`], [`ModelError::InvalidDomain`] unless
    /// exactly one concept has no parent, and what [`Tree::new`] refuses.
    pub fn new(concepts: Vec<TreeItem>) -> Result<Mindmap, ModelError> {
        if concepts.len() > MOST_CONCEPTS {
            return Err(ModelError::LimitExceeded { limit: "concepts" });
        }
        let concepts = Tree::new(concepts)?;
        if concepts.roots().len() != 1 {
            return Err(ModelError::InvalidDomain);
        }
        Ok(Mindmap {
            concepts,
            quiet: BTreeSet::new(),
        })
    }

    /// Draws a concept and those that hang on it in a paler color, such as ideas for later. A concept
    /// that is not there changes nothing.
    #[must_use]
    pub fn quiet(mut self, id: impl Into<String>) -> Mindmap {
        self.quiet.insert(Id::new(id));
        self
    }

    /// The concepts.
    pub fn concepts(&self) -> &Tree {
        &self.concepts
    }

    /// Whether each concept is drawn in a paler color.
    fn paler(&self) -> Vec<bool> {
        let tree = &self.concepts;
        let mut paler = vec![false; tree.items().len()];
        for (at, _) in self.outwards() {
            let own = self.quiet.contains(tree.items()[at].id());
            paler[at] = own || tree.parent(at).is_some_and(|parent| paler[parent]);
        }
        paler
    }

    /// Every concept after its parent and before the next one beside that, with the number of the
    /// branch of the middle that it is in.
    fn outwards(&self) -> Vec<(usize, Option<usize>)> {
        let tree = &self.concepts;
        let mut open: Vec<_> = tree.roots().iter().map(|&at| (at, None)).collect();
        let mut order = Vec::with_capacity(tree.items().len());
        while let Some((at, branch)) = open.pop() {
            order.push((at, branch));
            let below = tree.children(at).iter().enumerate().rev();
            open.extend(below.map(|(i, &c)| (c, branch.or(Some(i)))));
        }
        order
    }

    /// Fits all names and arranges the concepts around the middle of the first one. `measure` gives
    /// the width and line height of a text at a level.
    pub(super) fn arranged(&self, measure: impl Fn(&str, usize) -> [f64; 2]) -> Arranged {
        let tree = &self.concepts;
        let mut names: Vec<Fitted> = (0..tree.items().len())
            .map(|at| {
                let level = tree.level(at);
                let height = measure("Ag", level)[1];
                let least = RADII[level.min(RADII.len() - 1)] * height;
                let width = |text: &str| measure(text, level)[0];
                fitted(tree.items()[at].name(), least, height, width)
            })
            .collect();
        // Those around one concept are of one size, so that none seems to matter more.
        for at in 0..names.len() {
            let below = tree.children(at);
            let most = below.iter().map(|&c| names[c].radius).fold(0.0, f64::max);
            for &c in below {
                names[c].radius = most;
            }
        }
        let radii: Vec<f64> = names.iter().map(|name| name.radius).collect();
        let middles = places(tree, &radii);
        Arranged { names, middles }
    }
}

impl Picture for Mindmap {
    fn sketch(&self, pen: &mut Sketch<'_>) {
        let tree = &self.concepts;
        let arranged = self.arranged(|text, level| pen.measure(text, style(level)).map(f64::from));
        let middle = |at: usize| arranged.middles[at].map(|v| v as f32);
        let tone = |branch: Option<usize>| branch.map_or(Tone::Ink, Tone::Series);
        let order = self.outwards();
        for &(at, branch) in &order {
            let Some(parent) = tree.parent(at) else {
                continue;
            };
            let ends = [parent, at];
            let [from, to] = ends.map(|at| arranged.middles[at]);
            let outline = bar(from, to, ends.map(|at| arranged.names[at].radius));
            let outline: Vec<[f32; 2]> = outline.iter().map(|p| p.map(|v| v as f32)).collect();
            pen.shape(outline.clone(), Paint::full(tone(branch)));
            if let (Some(series), None) = (branch, tree.parent(parent)) {
                fade(pen, &outline, series);
            }
        }
        let paler = self.paler();
        // The parts in their order: those that hang on a concept follow it at once.
        let ids: Arc<[Id]> = order
            .iter()
            .map(|(at, _)| tree.items()[*at].id().clone())
            .collect();
        let mut ends = vec![0; order.len()];
        let mut number = vec![0; order.len()];
        for (n, (at, _)) in order.iter().enumerate() {
            (number[*at], ends[*at]) = (n, n + 1);
        }
        for (at, _) in order.iter().rev() {
            if let Some(parent) = tree.parent(*at) {
                ends[parent] = ends[parent].max(ends[*at]);
            }
        }
        for &(at, branch) in &order {
            let (item, name) = (&tree.items()[at], &arranged.names[at]);
            let (place, radius) = (middle(at), name.radius as f32);
            let (paint, ink) = if paler[at] {
                (Paint::node(tone(branch)), Tone::Ink)
            } else {
                (Paint::full(tone(branch)), Tone::Ground)
            };
            pen.circle(place, radius, paint);
            let style = style(tree.level(at));
            let height = pen.measure("Ag", style)[1];
            let first = place[1] - (name.lines.len() as f32 - 1.0) * height / 2.0;
            for (i, line) in name.lines.iter().enumerate() {
                let y = first + i as f32 * height;
                pen.text([place[0], y], Anchor::Middle, line, style, ink);
            }
            let above = tree
                .parent(at)
                .map(|p| whole(&shown(tree.items()[p].name())));
            let more = item.second_line().map(str::to_owned);
            let detail: Vec<String> = more.into_iter().chain(above).collect();
            let area = Area::Disc(place, radius);
            pen.part(item.id(), whole(item.name()), detail.join(", "), area);
            if let Some(parent) = tree.parent(at) {
                // Neither on what it hangs on already nor on itself.
                let but = vec![number[parent]..number[parent] + 1, number[at]..ends[at]];
                pen.movable_onto_most(item.id(), &ids, but);
            }
        }
        // The one in the middle says what all of it is about.
        if let Some(&(first, _)) = order.first() {
            pen.summarize(whole(tree.items()[first].name()));
        }
    }
}

/// The style of the names at a level.
fn style(level: usize) -> Type {
    match level {
        0 => Type::Strong,
        1 => Type::Label,
        _ => Type::Small,
    }
}

/// Lets the color of the middle run out into a bar that leads away from it. `outline` goes along one
/// side of the bar and back along the other.
fn fade(pen: &mut Sketch<'_>, outline: &[[f32; 2]], series: usize) {
    let (there, back) = outline.split_at(outline.len() / 2);
    let sides: Vec<[[f32; 2]; 2]> = there
        .iter()
        .copied()
        .zip(back.iter().rev().copied())
        .map(|(a, b)| [a, b])
        .collect();
    let (Some(&first), Some(&last)) = (sides.first(), sides.last()) else {
        return;
    };
    let middle = |[a, b]: [[f32; 2]; 2]| [f32::midpoint(a[0], b[0]), f32::midpoint(a[1], b[1])];
    let far = |side: [[f32; 2]; 2]| {
        let (from, to) = (middle(first), middle(side));
        (to[0] - from[0]).hypot(to[1] - from[1])
    };
    let whole = far(last);
    // The two points of the bar at a distance from its begin.
    let across = |way: f32| {
        let pair = sides.windows(2).find(|pair| far(pair[1]) >= way);
        pair.map_or(last, |pair| {
            let (from, to) = (far(pair[0]), far(pair[1]));
            let part = ((way - from) / (to - from).max(f32::EPSILON)).clamp(0.0, 1.0);
            [0, 1].map(|side| {
                [0, 1].map(|k| pair[0][side][k] + (pair[1][side][k] - pair[0][side][k]) * part)
            })
        })
    };
    // From the branch to the middle, so that each step covers where the one before it begins.
    for step in (0..FADE).rev() {
        let from = whole * step as f32 / FADE as f32;
        let to = (whole * (step + 1) as f32 / FADE as f32 + LAP).min(whole);
        let inside = |side: &&[[f32; 2]; 2]| far(**side) > from && far(**side) < to;
        let mut cuts = vec![across(from)];
        cuts.extend(sides.iter().filter(inside));
        cuts.push(across(to));
        let there = cuts.iter().map(|cut| cut[0]);
        let shape: Vec<_> = there.chain(cuts.iter().rev().map(|cut| cut[1])).collect();
        let ink = 100 - 100 * (step + 1) / (FADE + 1);
        let ink = u8::try_from(ink).unwrap_or(100);
        pen.shape(shape, Paint::full(Tone::Toward { series, ink }));
    }
}

/// The names in their circles and where these stand.
pub(super) struct Arranged {
    pub(super) names: Vec<Fitted>,
    pub(super) middles: Vec<[f64; 2]>,
}

/// The outline of the bar between two circles: it leaves each of them at an angle of 20 degrees with
/// a soft curve and is straight in between.
pub(super) fn bar(from: [f64; 2], to: [f64; 2], radii: [f64; 2]) -> Vec<[f64; 2]> {
    const STEPS: usize = 8;
    let way = [to[0] - from[0], to[1] - from[1]];
    let length = way[0].hypot(way[1]);
    if length <= radii[0] + radii[1] {
        return Vec::new();
    }
    let along = [way[0] / length, way[1] / length];
    let half = thickness(radii[0], radii[1]) / 2.0;
    let free = length - radii[0] - radii[1];
    // One side from the first circle to the second, as distance along the way and from its middle.
    let mut side: Vec<[f64; 2]> = Vec::with_capacity(STEPS * 2 + 2);
    for (end, radius) in radii.into_iter().enumerate() {
        let part = (free / radius).min(1.0);
        let (sin, cos) = (PI / 9.0).sin_cos();
        let start = [radius * cos, radius * sin];
        let reach = radius * 0.5 * part;
        let points = [
            start,
            [start[0] + reach * 0.5 * sin, start[1] - reach * 0.5 * cos],
            [radius + reach * 0.5, half],
            [radius + reach, half],
        ];
        let curve = (0..=STEPS).map(|i| bezier(points, i as f64 / STEPS as f64));
        if end == 0 {
            side.extend(curve);
        } else {
            let mut curve: Vec<_> = curve.map(|[x, y]| [length - x, y]).collect();
            curve.reverse();
            side.extend(curve);
        }
    }
    let place = |[x, y]: [f64; 2], s: f64| {
        let y = y * s;
        [
            from[0] + x * along[0] - y * along[1],
            from[1] + x * along[1] + y * along[0],
        ]
    };
    let there = side.iter().map(|&p| place(p, 1.0));
    let back = side.iter().rev().map(|&p| place(p, -1.0));
    there.chain(back).collect()
}

fn bezier([a, b, c, d]: [[f64; 2]; 4], t: f64) -> [f64; 2] {
    let s = 1.0 - t;
    [0, 1].map(|i| {
        s * s * s * a[i] + 3.0 * s * s * t * b[i] + 3.0 * s * t * t * c[i] + t * t * t * d[i]
    })
}
