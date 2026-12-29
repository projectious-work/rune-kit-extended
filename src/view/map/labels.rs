//! The names on the map, where there is room for them.

use rune::{Color, El, text};
use rune_kit::Kit;

use super::draw::{Look, regions};
use super::state::{MapState, Target};
use super::text::Words;
use crate::model::map::inside;
use crate::view::render::measure_name;
use crate::view::tokens::{measures, overline};

/// The most names on a map.
const MOST: usize = 60;

/// `[left, top, right, bottom]` in the view.
type Room = [f32; 4];

fn apart(a: Room, b: Room) -> bool {
    a[2] <= b[0] || b[2] <= a[0] || a[3] <= b[1] || b[3] <= a[1]
}

/// The text color that is easier to read on a ground.
fn ink(ground: Color, kit: &Kit) -> Color {
    let light = |color: Color| color.to_oklab()[0];
    let far = |color: Color| (light(color) - light(ground)).abs();
    let (text, page) = (kit.c.text_base, kit.c.bg_base);
    if far(text) >= far(page) { text } else { page }
}

/// The names of places beside their circles, then those of regions inside them, largest first.
/// None covers a circle or another name.
pub(super) fn labels(state: &MapState, look: &Look, words: &Words<'_>, kit: &Kit) -> Vec<El> {
    let space = measures(kit).space;
    let [width, height] = state.frame.size;
    let [most, plain] = look.circle;
    let circle = |target: Target| match target {
        Target::Place(at) => {
            let radius = state.radius(state.spec().places[at].value, most, plain);
            Some((target, state.frame.to_view(state.places[at]?), radius))
        }
        _ => None,
    };
    let circles: Vec<_> = state.walk().iter().filter_map(|&t| circle(t)).collect();
    let mut taken: Vec<Room> = circles
        .iter()
        .map(|&(_, [x, y], r)| [x - r, y - r, x + r, y + r])
        .collect();
    let mut out = Vec::new();
    let mut put = |target: Target, at: [f32; 2], [wide, high]: [f32; 2], color, name: String| {
        let room = [at[0], at[1], at[0] + wide, at[1] + high];
        let seen = room[0] >= 0.0 && room[1] >= 0.0 && room[2] <= width && room[3] <= height;
        if out.len() >= MOST || !seen || !taken.iter().all(|&other| apart(room, other)) {
            return false;
        }
        taken.push(room);
        let key = match target {
            Target::Region(at) => format!("{}/label/region-{at}", state.key),
            Target::Place(at) | Target::Link(at) => format!("{}/label/place-{at}", state.key),
        };
        out.push(
            text(name)
                .key(key)
                .font(overline(kit))
                .color(color)
                .single_line()
                .absolute(at[0], at[1])
                // Room for what rounding adds, so that no text is cut.
                .w(wide + space.hairline)
                .a11y_hidden(),
        );
        true
    };
    let size = |name: &str| {
        let (wide, high) = measure_name(kit, name);
        [wide.ceil(), high.ceil()]
    };
    // Far more circles than names have room; the largest come first.
    for &(target, [x, y], radius) in circles.iter().take(4 * MOST) {
        let name = words.name(target);
        let [wide, high] = size(&name);
        let (beside, top) = (radius + space.control, y - high / 2.0);
        let Target::Place(at) = target else { continue };
        let ground = state.places[at]
            .and_then(|p| state.layout.region_at(p.map(f64::from)))
            .map_or(kit.c.bg_base, |region| look.region(state, region));
        let color = ink(ground, kit);
        let _ = put(target, [x + beside, top], [wide, high], color, name.clone())
            || put(target, [x - beside - wide, top], [wide, high], color, name);
    }
    let walked =
        |at: usize| state.values[at].is_some() || state.walk().contains(&Target::Region(at));
    let mut areas: Vec<_> = regions(state).filter(|&(at, _)| walked(at)).collect();
    areas.sort_by(|a, b| b.1.extent().total_cmp(&a.1.extent()));
    let scale = state.frame.scale() as f32;
    for (at, region) in areas {
        // A region narrower than two letters has no room for a name.
        if region.extent() * scale < 2.0 * space.group {
            break;
        }
        let target = Target::Region(at);
        let name = words.name(target);
        let [wide, high] = size(&name);
        let middle = region.middle;
        let half = [wide / 2.0 / scale, high / 2.0 / scale];
        let corner = |x: f32, y: f32| [middle[0] + half[0] * x, middle[1] + half[1] * y];
        let corners = [-1.0, -0.5, 0.0, 0.5, 1.0].map(|x| [corner(x, -1.0), corner(x, 1.0)]);
        if corners.iter().flatten().all(|&c| inside(&region.rings, c)) {
            let [x, y] = state.frame.to_view(middle);
            let color = ink(look.region(state, at), kit);
            put(
                target,
                [x - wide / 2.0, y - high / 2.0],
                [wide, high],
                color,
                name,
            );
        }
    }
    out
}
