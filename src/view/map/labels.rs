//! The names on the map, where there is room for them.

use crate::view::tokens::Readable;
use std::collections::HashSet;

use rune::{Color, El, text};
use rune_kit::Kit;

use super::draw::{Look, in_view, regions};
use super::state::{MapState, Target};
use super::text::Words;
use crate::model::base::effort;
use crate::model::map::{RegionShape, inside};
use crate::view::render::measure_name;
use crate::view::tokens::{MapTokens, edged, ink_on, measures, overline};

/// The most names on a map.
const MOST: usize = 60;

/// `[left, top, right, bottom]` in the view.
type Room = [f32; 4];

fn apart(a: Room, b: Room) -> bool {
    a[2] <= b[0] || b[2] <= a[0] || a[3] <= b[1] || b[3] <= a[1]
}

/// Whether a line passes through a room, both in units of the map.
fn crosses(line: &[[f32; 2]], [left, top, right, bottom]: Room) -> bool {
    line.windows(2).any(|pair| {
        let (from, to) = (pair[0], pair[1]);
        // The share of the piece that is between both sides, then between top and bottom as well.
        let (mut first, mut last) = (0.0_f32, 1.0_f32);
        for (axis, low, high) in [(0, left, right), (1, top, bottom)] {
            let (start, way) = (from[axis], to[axis] - from[axis]);
            if way == 0.0 {
                if start < low || start > high {
                    return false;
                }
                continue;
            }
            let (a, b) = ((low - start) / way, (high - start) / way);
            (first, last) = (first.max(a.min(b)), last.min(a.max(b)));
        }
        first <= last
    })
}

/// The names that have found room, and what is in the way of the next.
struct Placed<'a> {
    state: &'a MapState,
    kit: &'a Kit,
    taken: Vec<Room>,
    /// The connections in view: their lines and the boxes around those, in units of the map, and half
    /// their width.
    ways: Vec<(&'a [[f32; 2]], Room, f32)>,
    out: Vec<El>,
}

impl Placed<'_> {
    /// Whether a connection passes through a room of the view.
    fn is_crossed(&self, room: Room) -> bool {
        let frame = &self.state.frame;
        let [left, top] = frame.to_map([room[0], room[1]]).map(|v| v as f32);
        let [right, bottom] = frame.to_map([room[2], room[3]]).map(|v| v as f32);
        self.ways.iter().any(|&(line, around, half)| {
            let room = [left - half, top - half, right + half, bottom + half];
            !apart(around, room) && crosses(line, room)
        })
    }

    /// Puts a name there if that place is free, on the color of a region or, without one, with an
    /// edge around its letters.
    fn put(&mut self, target: Target, name: &str, room: Room, ground: Option<Color>) -> bool {
        let [width, height] = self.state.frame.size;
        let seen = room[0] >= 0.0 && room[1] >= 0.0 && room[2] <= width && room[3] <= height;
        if self.out.len() >= MOST
            || !seen
            || !self.taken.iter().all(|&other| apart(room, other))
            || self.is_crossed(room)
        {
            return false;
        }
        self.taken.push(room);
        // The room of an edged name counts the edge.
        let inset = ground.map_or(measures(self.kit).space.hairline, |_| 0.0);
        let key = |kind: &str, at: usize| format!("{}/label/{kind}-{at}", self.state.key);
        let write = |ink| {
            let said = text(name.to_owned())
                .readable(self.kit)
                .font(overline(self.kit));
            said.color(ink).single_line()
        };
        let said = match ground {
            Some(ground) => write(ink_on(self.kit, ground)),
            None => edged(self.kit.c.text_base, self.kit.ext::<MapTokens>().sea, write),
        };
        let said = said
            .absolute(room[0] + inset, room[1])
            // Room for what rounding adds, so that no text is cut.
            .w(room[2] - room[0] + measures(self.kit).space.hairline)
            .a11y_hidden()
            // The drawing below is another at once after each pan or zoom, so a name that glides
            // would leave its place.
            .instant_changes();
        self.out.push(match target {
            Target::Region(at) => said.key(key("region", at)),
            Target::Place(at) | Target::Link(at) => said.key(key("place", at)),
        });
        true
    }

    /// The name beside, below or above a circle, with an edge around its letters: it can reach
    /// over regions, borders and the sea.
    fn beside(&mut self, target: Target, name: &str, [x, y]: [f32; 2], radius: f32) {
        let gap = measures(self.kit).space.hairline;
        let inset = gap;
        let (wide, high) = measure_name(self.kit, name);
        let (wide, high) = (wide.ceil() + 2.0 * inset, high.ceil());
        let far = radius + gap;
        let places = [
            [x + far, y - high / 2.0],
            [x - far - wide, y - high / 2.0],
            [x - wide / 2.0, y + far],
            [x - wide / 2.0, y - far - high],
        ];
        for [left, top] in places {
            if self.put(target, name, [left, top, left + wide, top + high], None) {
                return;
            }
        }
    }

    /// The name of a region inside it.
    fn within(&mut self, at: usize, name: &str, region: &RegionShape, ground: Color) {
        let scale = self.state.frame.scale() as f32;
        let (wide, high) = measure_name(self.kit, name);
        let (wide, high) = (wide.ceil(), high.ceil());
        let middle = region.middle;
        let half = [wide / 2.0 / scale, high / 2.0 / scale];
        let corner = |x: f32, y: f32| [middle[0] + half[0] * x, middle[1] + half[1] * y];
        let corners = [-1.0, -0.5, 0.0, 0.5, 1.0].map(|x| [corner(x, -1.0), corner(x, 1.0)]);
        if !corners.iter().flatten().all(|&c| inside(&region.rings, c)) {
            return;
        }
        let [x, y] = self.state.frame.to_view(middle);
        let (left, top) = (x - wide / 2.0, y - high / 2.0);
        let room = [left, top, left + wide, top + high];
        self.put(Target::Region(at), name, room, Some(ground));
    }
}

/// The names of places beside their circles, then those of regions inside them, largest first.
/// None covers a circle, a connection or another name.
pub(super) fn labels(state: &MapState, look: &Look, words: &Words<'_>, kit: &Kit) -> Vec<El> {
    let [most, plain] = look.circle;
    let circle = |target: Target| match target {
        Target::Place(at) => {
            let radius = state.radius(state.spec().places[at].value, most, plain);
            Some((target, state.frame.to_view(state.places[at]?), radius))
        }
        _ => None,
    };
    let circles: Vec<_> = state.walk().iter().filter_map(|&t| circle(t)).collect();
    let box_of = |&(_, [x, y], r): &(Target, [f32; 2], f32)| [x - r, y - r, x + r, y + r];
    let scale = state.frame.scale() as f32;
    let ways = (0..state.ways.len()).flat_map(|at| {
        let half = look.link(state, at) / 2.0 / scale;
        let lines = state.ways[at].iter().zip(&state.boxes[at]);
        lines.map(move |(line, &around)| (line.as_slice(), around, half))
    });
    let mut placed = Placed {
        state,
        kit,
        taken: circles.iter().map(box_of).collect(),
        ways: ways.filter(|way| in_view(state, way.1)).collect(),
        out: Vec::new(),
    };
    // Far more circles than names have room; the largest come first.
    for &(target, at, radius) in circles.iter().take(4 * MOST) {
        placed.beside(target, &effort::name(&words.name(target)), at, radius);
    }
    let told: HashSet<Target> = state.walk().iter().copied().collect();
    let mut areas: Vec<_> = regions(state)
        .filter(|&(at, _)| told.contains(&Target::Region(at)))
        .collect();
    areas.sort_by(|a, b| b.1.extent().total_cmp(&a.1.extent()));
    for (at, region) in areas {
        // A region narrower than two letters has no room for a name.
        if placed.out.len() >= MOST || region.extent() * scale < 2.0 * measures(kit).space.group {
            break;
        }
        let name = words.name(Target::Region(at));
        placed.within(at, &effort::name(&name), region, look.region(state, at));
    }
    placed.out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map015_a_line_crosses_a_room_that_it_passes_or_touches() {
        let room = [10.0, 10.0, 20.0, 14.0];
        // Through it, inside of it, along its edge, and in a corner.
        for line in [
            [[0.0, 12.0], [100.0, 12.0]],
            [[12.0, 11.0], [13.0, 12.0]],
            [[15.0, 0.0], [15.0, 10.0]],
            [[8.0, 12.0], [12.0, 8.0]],
        ] {
            assert!(crosses(&line, room), "{line:?}");
        }
        for line in [
            [[0.0, 15.0], [100.0, 15.0]],
            [[0.0, 12.0], [9.0, 12.0]],
            [[7.0, 12.0], [12.0, 7.0]],
        ] {
            assert!(!crosses(&line, room), "{line:?}");
        }
    }
}
