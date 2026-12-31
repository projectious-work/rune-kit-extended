//! The tree of descent as a circle, with the names beside it.

use super::parts::{Hold, Look, Sheet, circle, on_circle};
use super::phylogeny::{CLOSED, PhylogenyState};
use crate::view::render::Figure;

/// The least width of the circle, in points, and the most.
const LEAST: f32 = 120.0;
const MOST: f32 = 640.0;
/// How far the root stands from the middle, as a share of the radius.
const ROOT: f32 = 0.06;
/// The way from the circle to where a line to a name bends, and to the name.
const BEND: f32 = 8.0;
const REACH: f32 = 22.0;

/// Moves places apart until each has `line` of room between 0 and `high`, in their order.
pub(super) fn spread(wanted: &[f32], line: f32, high: f32) -> Vec<f32> {
    let mut places: Vec<f32> = wanted.to_vec();
    let mut low = line / 2.0;
    for place in &mut places {
        *place = place.max(low);
        low = *place + line;
    }
    let mut top = high - line / 2.0;
    for place in places.iter_mut().rev() {
        *place = place.min(top);
        top = *place - line;
    }
    places
}

/// Where the circle is.
struct Around {
    middle: [f32; 2],
    radius: f32,
    names: f32,
    line: f32,
    size: [f32; 2],
}

impl PhylogenyState {
    fn around(&self, look: &Look) -> Around {
        let names = self.names_width(look, (look.room[0] * 0.3).max(72.0));
        let line = (look.line() * 1.15).ceil();
        let beside = 2.0 * (names + REACH);
        // Half of the names stand on each side.
        let rows = self.places.rows().len().div_ceil(2) as f32 * line;
        let room = (look.room[0] - beside).min(look.room[1] - 2.0 * line);
        let across = room.clamp(LEAST, MOST).max((rows * 0.7).min(MOST));
        let scale = 2.0 * line;
        let size = [
            (across + beside).max(look.room[0]),
            (across + 2.0 * line).max(rows + line) + scale,
        ];
        Around {
            middle: [size[0] / 2.0, (size[1] - scale) / 2.0],
            radius: across / 2.0,
            names,
            line,
            size,
        }
    }

    pub(super) fn round_size(&self, look: &Look) -> [f32; 2] {
        self.around(look).size
    }

    pub(super) fn round_sheet(&self, look: &Look) -> Sheet<usize> {
        let mut sheet = Sheet::default();
        let around = self.around(look);
        let rows = self.places.rows();
        let count = rows.len() as f32;
        let far = |x: f32| around.radius * (ROOT + (1.0 - ROOT) * x);
        // The distance from the middle and the turn from the top.
        let polar = |node: usize| {
            let [x, row] = self.places.at(node)?;
            Some((far(x), (row + 0.5) / count))
        };
        let at = |radius: f32, turn: f32| on_circle(around.middle, radius, turn);
        let taxa = self.phylogeny.taxa();
        let shown: Vec<usize> = (0..taxa.len()).filter(|n| polar(*n).is_some()).collect();
        // What is selected is drawn last.
        for strong in [false, true] {
            for &node in &shown {
                if self.leads(node) != strong {
                    continue;
                }
                let (width, color) = self.stroke(look, node);
                let Some((radius, turn)) = polar(node) else {
                    continue;
                };
                let Some((inner, start)) = taxa[node].parent().and_then(polar) else {
                    continue;
                };
                let half = width / 2.0;
                sheet.line(vec![at(inner - half, turn), at(radius, turn)], width, color);
                sheet.line(circle(around.middle, inner, start, turn), width, color);
            }
        }
        for &node in shown.iter().filter(|n| !taxa[**n].children().is_empty()) {
            let Some((radius, turn)) = polar(node) else {
                continue;
            };
            if self.folded[node] {
                let half = (0.32 / count).min(0.02);
                let to = radius + CLOSED;
                let corners = vec![at(radius, turn), at(to, turn - half), at(to, turn + half)];
                sheet
                    .figures
                    .push(Figure::Triangles(corners, self.stroke(look, node).1));
            } else {
                self.dot(&mut sheet, look, node, at(radius, turn), 28.0);
            }
        }
        let high = around.size[1] - 2.0 * around.line;
        let turn = |row: usize| (row as f32 + 0.5) / count;
        for right in [true, false] {
            let mut side: Vec<usize> = (0..rows.len())
                .filter(|r| (turn(*r) < 0.5) == right)
                .collect();
            if !right {
                side.reverse();
            }
            let bend = around.radius + BEND;
            let wanted: Vec<f32> = side.iter().map(|r| at(bend, turn(*r))[1]).collect();
            let places = spread(&wanted, around.line, high);
            for (&row, y) in side.iter().zip(places) {
                let node = rows[row];
                let Some((radius, turn)) = polar(node) else {
                    continue;
                };
                let gap =
                    if self.folded[node] { CLOSED } else { 0.0 } + 2.0 * look.tokens.outline_width;
                let sign = if right { 1.0 } else { -1.0 };
                let edge = around.middle[0] + sign * (around.radius + REACH - 4.0);
                let (width, color) = PhylogenyState::guide(look);
                let out = (radius + gap).max(bend);
                let way = vec![at(radius + gap, turn), at(out, turn), [edge, y]];
                sheet.line(way, width, color);
                let left = if right {
                    edge + 4.0
                } else {
                    edge - 4.0 - around.names
                };
                let hold = if right { Hold::Left } else { Hold::Right };
                let place = [left, y - around.line / 2.0, around.names, around.line];
                self.tip(&mut sheet, look, node, place, hold);
                sheet.spots.push(self.spot(look, node, place));
            }
        }
        let below = around.size[1] - look.line() * 0.6;
        self.scale(&mut sheet, look, [2.0, below], far(1.0) - far(0.0));
        sheet
    }
}

#[cfg(test)]
mod tests {
    use super::spread;

    #[test]
    fn bio014_names_beside_the_circle_never_lie_on_each_other() {
        let places = spread(&[5.0, 6.0, 7.0, 95.0, 99.0], 10.0, 100.0);
        assert!(places.windows(2).all(|p| p[1] - p[0] >= 9.99));
        assert!(places[0] >= 4.99 && places[4] <= 95.01);
    }
}
