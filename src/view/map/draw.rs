//! The drawing of a map: sea, grid, regions, connections and circles, and above them the marks of
//! what is selected and under the pointer.

use rune::{Color, El};
use rune_kit::Kit;

use super::state::{MapState, Target};
use crate::model::map::{RegionShape, Stretch, between};
use crate::model::plot::Primitive;
use crate::view::charts::shared::arrows;
use crate::view::render::{MapMark, map_drawing};
use crate::view::tokens::{ChartTokens, MapTokens, measures};

/// The shortest piece of a line that is drawn, in points.
const PIECE: f32 = 0.8;
/// How far a row of the sea reaches into the next one, in points.
const OVERLAP: f32 = 1.0;
/// How much of its color the first class beside the middle has: it has to stand out from land.
const WEAKEST: f64 = 0.35;

/// A color between two others, mixed as the eye sees it.
fn mix(a: Color, b: Color, share: f64) -> Color {
    let (a, b) = (a.to_oklab(), b.to_oklab());
    Color::from_oklab([0, 1, 2, 3].map(|i| between(a[i], b[i], share as f32)))
}

/// The color of a class.
pub(super) fn class_color(state: &MapState, class: usize, kit: &Kit) -> Color {
    let tokens = kit.ext::<MapTokens>();
    let share = state.classes.share(class);
    if !state.classes.diverging {
        return mix(tokens.value_low, tokens.value_high, share);
    }
    let chart = kit.ext::<ChartTokens>();
    let (end, far) = if share < 0.5 {
        (chart.diverging_low, 1.0 - 2.0 * share)
    } else {
        (chart.diverging_high, 2.0 * share - 1.0)
    };
    mix(tokens.land, end, WEAKEST + (1.0 - WEAKEST) * far)
}

/// The colors and sizes of one drawing.
pub(super) struct Look {
    classes: Vec<Color>,
    tokens: MapTokens,
    /// The width of a border.
    line: f32,
    /// The color and width of the mark of the selected item.
    strong: Color,
    mark: f32,
    /// The largest radius of a circle, and the radius of one without a value.
    pub(super) circle: [f32; 2],
    /// The least and the greatest width of a connection.
    link: [f32; 2],
}

/// The largest radius of a circle, and the radius of one without a value.
pub(super) fn circle(kit: &Kit) -> [f32; 2] {
    let plain = kit.ext::<ChartTokens>().marker_size * 0.75;
    [kit.ext::<MapTokens>().place_size / 2.0, plain]
}

impl Look {
    pub(super) fn of(state: &MapState, kit: &Kit) -> Look {
        let layout = measures(kit);
        let tokens = kit.ext::<MapTokens>().into_owned();
        Look {
            classes: (0..state.classes.count())
                .map(|class| class_color(state, class, kit))
                .collect(),
            line: layout.shape.line,
            strong: kit.c.text_base,
            mark: layout.focus_width,
            circle: circle(kit),
            link: [kit.ext::<ChartTokens>().line_width, tokens.link_width],
            tokens,
        }
    }

    /// The color of a region.
    pub(super) fn region(&self, state: &MapState, at: usize) -> Color {
        let value = state.values[at].flatten();
        value.map_or(self.tokens.land, |v| self.classes[state.classes.class(v)])
    }

    /// The width of the line of a connection, with its border.
    pub(super) fn link(&self, state: &MapState, at: usize) -> f32 {
        state.width(state.spec().links[at].value, self.link) + 2.0 * self.line
    }

    /// Everything besides the state that a drawing depends on.
    fn bits(&self) -> Vec<[u32; 4]> {
        let t = &self.tokens;
        let colors = [
            t.sea,
            t.land,
            t.border,
            t.grid_line,
            t.place,
            t.link,
            self.strong,
        ];
        let sizes = [
            [self.line, self.mark, self.circle[0], self.circle[1]],
            [self.link[0], self.link[1], 0.0, 0.0],
        ];
        let colors = colors.iter().chain(&self.classes);
        colors
            .map(|c| [c.r, c.g, c.b, c.a])
            .chain(sizes)
            .map(|part| part.map(f32::to_bits))
            .collect()
    }
}

/// A line in the view without pieces too short to see.
fn seen(state: &MapState, line: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut out: Vec<[f32; 2]> = Vec::with_capacity(line.len());
    for (i, &at) in line.iter().enumerate() {
        let at = state.frame.to_view(at);
        let near = |last: &[f32; 2]| (last[0] - at[0]).hypot(last[1] - at[1]) < PIECE;
        if i + 1 < line.len() && out.last().is_some_and(near) {
            continue;
        }
        out.push(at);
    }
    out
}

/// Whether a box of the map is in the view, with some room around it.
pub(super) fn in_view(state: &MapState, [left, top, right, bottom]: [f32; 4]) -> bool {
    let [width, height] = state.frame.size;
    let (from, to) = (
        state.frame.to_view([left, top]),
        state.frame.to_view([right, bottom]),
    );
    to[0] >= -8.0 && to[1] >= -8.0 && from[0] <= width + 8.0 && from[1] <= height + 8.0
}

/// The regions in view with their positions.
pub(super) fn regions(state: &MapState) -> impl Iterator<Item = (usize, &RegionShape)> {
    let all = state.layout.regions.iter().enumerate();
    all.filter_map(|(at, region)| Some((at, region.as_ref()?)))
        .filter(|(_, region)| in_view(state, region.bounds))
}

/// The parts of a border that are in view.
fn border(state: &MapState, line: &[Stretch], width: f32, color: Color, out: &mut Vec<MapMark>) {
    let parts = line.iter().filter(|part| in_view(state, part.bounds));
    out.extend(parts.map(|part| {
        let points = part.points.iter().map(|&at| state.frame.to_view(at));
        MapMark::Line(points.collect(), width, color)
    }));
}

/// The whole earth in rows: a rectangle, which is filled fast, and what is left at its sides. As one
/// polygon it would be cut into long thin triangles, and whoever draws one looks at every point of the
/// box around it. That alone was the whole view thirty times over.
fn sea(state: &MapState, edge: &[[f32; 2]], look: &Look, out: &mut Vec<MapMark>) {
    let color = look.tokens.sea;
    let line: Vec<[f32; 2]> = edge.iter().map(|&at| state.frame.to_view(at)).collect();
    // The edge goes up on one side and down on the other, over the same parallels.
    let (up, down) = line.split_at(line.len() / 2);
    let sides: Vec<_> = up.iter().zip(down.iter().rev()).collect();
    let [width, height] = state.frame.size;
    for pair in sides.windows(2) {
        let ((&a, &b), (&d, &c)) = (pair[0], pair[1]);
        let ([left_a, y_a], [right_b, _]) = if a[0] < b[0] { (a, b) } else { (b, a) };
        let ([left_d, y_d], [right_c, _]) = if d[0] < c[0] { (d, c) } else { (c, d) };
        // Each row reaches into the next one towards the equator, where the earth is wider. Without
        // it whatever smooths edges, as a reader of SVG, shows a thin line between two rows.
        let into = OVERLAP.copysign(y_a - y_d);
        let (y_a, y_d) = if right_b - left_a > right_c - left_d {
            (y_a + into, y_d)
        } else {
            (y_a, y_d - into)
        };
        let (top, bottom) = (y_a.min(y_d).max(0.0), y_a.max(y_d).min(height));
        if bottom <= top {
            continue;
        }
        let (left, right) = (left_a.max(left_d), right_b.min(right_c));
        let (from, to) = (left.max(0.0), right.min(width));
        out.push(MapMark::Box([from, top, to - from, bottom - top], color));
        // The sides reach into the rectangle, whose edges are moved to whole points of the screen.
        let sides = [
            [
                [left_a, y_a],
                [left + 1.0, y_a],
                [left + 1.0, y_d],
                [left_d, y_d],
            ],
            [
                [right_b, y_a],
                [right - 1.0, y_a],
                [right - 1.0, y_d],
                [right_c, y_d],
            ],
        ];
        if left > 0.0 {
            out.push(MapMark::Side(sides[0], color));
        }
        if right < width {
            out.push(MapMark::Side(sides[1], color));
        }
    }
    // The sides have hard edges, so that they meet without a gap. This line makes the edge smooth.
    out.push(MapMark::Line(line, look.line, color));
}

fn ground(state: &MapState, look: &Look) -> Vec<MapMark> {
    let t = &look.tokens;
    let mut out = Vec::new();
    if let Some(edge) = &state.layout.edge {
        sea(state, edge, look, &mut out);
    }
    let line = |line: &Vec<[f32; 2]>, width, color| MapMark::Line(seen(state, line), width, color);
    out.extend(
        state
            .layout
            .grid
            .iter()
            .map(|l| line(l, look.line, t.grid_line)),
    );
    let detail = state.detail();
    let shown: Vec<(usize, &RegionShape)> = regions(state).collect();
    out.extend(
        shown
            .iter()
            .map(|&(at, _)| MapMark::Region(state.area(&detail, at), look.region(state, at))),
    );
    for line in &detail.lines {
        border(state, line, look.line, t.border, &mut out);
    }
    let [most, plain] = look.circle;
    for (at, region) in shown {
        if state.values[at].is_some() && state.is_tiny(region) {
            let middle = state.frame.to_view(region.middle);
            out.push(MapMark::Circle(middle, plain, t.border));
            let color = look.region(state, at);
            out.push(MapMark::Circle(middle, plain - look.line, color));
        }
    }
    let spec = state.spec();
    // The largest first, so that no small one is hidden.
    let order =
        |want: fn(Target) -> Option<usize>| state.walk().iter().filter_map(move |&t| want(t));
    let links = order(|t| match t {
        Target::Link(at) => Some(at),
        _ => None,
    });
    for at in links {
        let width = look.link(state, at);
        for way in &state.ways[at] {
            out.push(line(way, width, t.border));
            out.push(line(way, width - 2.0 * look.line, t.link));
        }
    }
    let places = order(|t| match t {
        Target::Place(at) => Some(at),
        _ => None,
    });
    for at in places {
        let Some(place) = state.places[at] else {
            continue;
        };
        let radius = state.radius(spec.places[at].value, most, plain);
        let middle = state.frame.to_view(place);
        out.push(MapMark::Circle(middle, radius + look.line, t.border));
        out.push(MapMark::Circle(middle, radius, t.place));
    }
    out
}

/// The mark around an item.
fn mark(state: &MapState, target: Target, width: f32, look: &Look, out: &mut Vec<MapMark>) {
    let [most, plain] = look.circle;
    let mut ring = |at: [f32; 2], radius: f32, color| {
        out.push(MapMark::Circle(at, radius + look.line + width, look.strong));
        out.push(MapMark::Circle(at, radius + look.line, look.tokens.border));
        out.push(MapMark::Circle(at, radius, color));
    };
    match target {
        Target::Region(at) => {
            let Some(region) = &state.layout.regions[at] else {
                return;
            };
            if state.is_tiny(region) {
                let middle = state.frame.to_view(region.middle);
                ring(middle, plain, look.region(state, at));
            } else {
                let detail = state.detail();
                for line in state.layout.borders.around(at) {
                    border(state, &detail.lines[line], width, look.strong, out);
                }
            }
        }
        Target::Place(at) => {
            let Some(place) = state.places[at] else {
                return;
            };
            let radius = state.radius(state.spec().places[at].value, most, plain);
            ring(state.frame.to_view(place), radius, look.tokens.place);
        }
        Target::Link(at) => {
            let wide = state.width(state.spec().links[at].value, look.link);
            for way in &state.ways[at] {
                let line = seen(state, way);
                out.push(MapMark::Line(line.clone(), wide + 2.0 * width, look.strong));
                out.push(MapMark::Line(line, wide, look.tokens.link));
            }
        }
    }
}

/// The drawing of the map and, above it, of the marks.
/// An arrow at a place that can be moved, in each direction.
fn arrows_at(at: [f32; 2], radius: f32, look: &Look, out: &mut Vec<MapMark>) {
    let directions = [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]];
    let drawn = arrows(at, radius, &directions);
    let lines = || {
        drawn.iter().filter_map(|line| match line {
            &Primitive::Segment { from, to, .. } => Some(vec![from, to]),
            _ => None,
        })
    };
    // With a seam, so that they are seen on any region.
    out.extend(lines().map(|l| MapMark::Line(l, 3.0 * look.mark, look.tokens.border)));
    out.extend(lines().map(|l| MapMark::Line(l, look.mark, look.strong)));
}

/// Where the place under way would be, and the way there.
fn carried(state: &MapState, look: &Look, out: &mut Vec<MapMark>) {
    let Some((carried, to)) = state.carried.zip(state.carried_to()) else {
        return;
    };
    let [most, plain] = look.circle;
    let value = state.spec().places[carried.place].value;
    let radius = state.radius(value, most, plain);
    if let Some(from) = state.anchor(Target::Place(carried.place)) {
        out.push(MapMark::Line(vec![from, to], look.mark, look.strong));
    }
    out.push(MapMark::Circle(
        to,
        radius + look.line + look.mark,
        look.strong,
    ));
    out.push(MapMark::Circle(to, radius, look.tokens.place));
}

pub(super) fn drawings(
    state: &MapState,
    look: &Look,
    hovered: Option<Target>,
    moves: bool,
) -> [El; 2] {
    let frame = &state.frame;
    let origin = frame.to_view([0.0, 0.0]);
    let place = [frame.scale() as f32, origin[0], origin[1]];
    let camera = frame.camera;
    let [x, y] = camera.center;
    let view = [x, y, camera.zoom].map(f64::to_bits);
    let looks = (look.bits(), state.is_dragged());
    let version = (state.print, view, frame.size.map(f32::to_bits), looks);
    let key = |part: &str| format!("{}/surface/{part}", state.key);
    let marks = || {
        let mut marks = Vec::new();
        if let Some(target) = hovered.filter(|&t| Some(t) != state.current()) {
            mark(state, target, look.line, look, &mut marks);
        }
        if let Some(target) = state.current() {
            mark(state, target, look.mark, look, &mut marks);
            if let (true, Target::Place(at), None) = (moves, target, state.carried)
                && let Some(middle) = state.anchor(target)
            {
                let radius = state.radius(
                    state.spec().places[at].value,
                    look.circle[0],
                    look.circle[1],
                );
                arrows_at(middle, radius, look, &mut marks);
            }
        }
        carried(state, look, &mut marks);
        marks
    };
    let to = state.carried.map(|c| c.to.map(f64::to_bits));
    let over = (&version, hovered, state.current(), (moves, to));
    [
        map_drawing(key("ground"), &version, place, || ground(state, look)),
        map_drawing(key("marks"), over, place, marks),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::map::{MapShapes, MapSpec};

    #[test]
    fn map042_the_rows_of_the_sea_overlap_and_stay_on_the_earth() {
        let mut state = MapState::new("map", MapSpec::new("World", MapShapes::world())).unwrap();
        state.frame.resize([900.0, 640.0]);
        let look = Look::of(&state, &Kit::neutral(false));
        let edge = state.layout.edge.clone().unwrap();
        let mut marks = Vec::new();
        sea(&state, &edge, &look, &mut marks);
        let mut rows: Vec<[f32; 2]> = Vec::new();
        for mark in &marks {
            if let MapMark::Box([_, top, _, high], _) = mark {
                rows.push([*top, top + high]);
            }
        }
        rows.sort_by(|a, b| a[0].total_cmp(&b[0]));
        assert!(rows.len() > 20);
        for pair in rows.windows(2) {
            assert!(pair[0][1] - pair[1][0] > 0.9, "{pair:?}");
        }
        let ends = edge.iter().map(|&at| state.frame.to_view(at)[1]);
        let (top, low) = ends.fold((f32::MAX, f32::MIN), |(a, b), y| (a.min(y), b.max(y)));
        assert!(rows[0][0] >= top - 0.01 && rows.iter().all(|r| r[1] <= low + 0.01));
    }
}
