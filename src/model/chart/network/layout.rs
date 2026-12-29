//! The places of the parts of a treemap and of a sunburst (`HRC-010` to `HRC-013`).

use std::f64::consts::TAU;

use super::hierarchy::{Hierarchy, Part};

/// One rectangle of a treemap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tile {
    /// What it stands for.
    pub part: Part,
    /// `[left, top, width, height]`.
    pub rect: [f64; 4],
    /// Its size in the values of the data.
    pub value: f64,
    /// 0 for a part of the focus, 1 for a part of such a group.
    pub level: usize,
    /// The place of its group among the parts of the focus, for its color.
    pub group: usize,
}

/// One piece of a ring of a sunburst.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sector {
    /// What it stands for.
    pub part: Part,
    /// Where it starts and ends, as shares of a full turn from the top, clockwise.
    pub turn: [f64; 2],
    /// Its ring, 0 for the parts of the focus.
    pub ring: usize,
    /// Its size in the values of the data.
    pub value: f64,
    /// The place of its group among the parts of the focus, for its color.
    pub group: usize,
}

/// Merges the smallest parts of `parts`, ordered largest first, into one "other" part until no
/// part is below `least`, in the unit of the sizes (`HRC-013`). "Other" comes last.
fn merged(mut parts: Vec<(Part, f64)>, parent: Option<usize>, least: f64) -> Vec<(Part, f64)> {
    if parts.last().is_none_or(|p| p.1 >= least) {
        return parts;
    }
    let mut count = 0;
    let mut other = 0.0;
    while let Some(&(_, size)) = parts.last() {
        if size >= least && other >= least {
            break;
        }
        parts.pop();
        count += 1;
        other += size;
    }
    parts.push((Part::Other { parent, count }, other));
    parts
}

/// The sum of the worst aspect ratios of a row of areas along `side`.
fn worst(sum: f64, largest: f64, smallest: f64, side: f64) -> f64 {
    let (side, sum) = (side * side, sum * sum);
    (side * largest / sum).max(sum / (side * smallest))
}

/// Squarified rectangles of `areas`, largest first, that fill `rect` in the given order.
fn squarified(areas: &[f64], rect: [f64; 4]) -> Vec<[f64; 4]> {
    let [mut left, mut top, mut width, mut height] = rect;
    let mut out = Vec::with_capacity(areas.len());
    let mut from = 0;
    while from < areas.len() {
        let side = width.min(height).max(f64::MIN_POSITIVE);
        let (mut end, mut sum) = (from, 0.0);
        let (mut largest, mut smallest, mut ratio) = (0.0_f64, f64::INFINITY, f64::INFINITY);
        while let Some(&area) = areas.get(end) {
            let (l, s) = (largest.max(area), smallest.min(area));
            let next = worst(sum + area, l, s, side);
            if end > from && next > ratio {
                break;
            }
            (largest, smallest, ratio) = (l, s, next);
            sum += area;
            end += 1;
        }
        // The row lies along the shorter side; the last row takes all that is left.
        let wide = width >= height;
        let last = end == areas.len();
        let thick = match (last, wide) {
            (true, true) => width,
            (true, false) => height,
            _ => sum / side,
        };
        let mut along = 0.0;
        for (i, &area) in areas[from..end].iter().enumerate() {
            let length = if from + i + 1 == end {
                side - along
            } else {
                area / sum * side
            };
            out.push(if wide {
                [left, top + along, thick, length]
            } else {
                [left + along, top, length, thick]
            });
            along += length;
        }
        if wide {
            left += thick;
            width = (width - thick).max(0.0);
        } else {
            top += thick;
            height = (height - thick).max(0.0);
        }
        from = end;
    }
    out
}

/// The tiles of the parts of `focus` in `rect`, at `level`.
fn level(
    data: &Hierarchy,
    focus: Option<usize>,
    rect: [f64; 4],
    least: f64,
    level: usize,
    group: usize,
) -> Vec<Tile> {
    let parts = data.parts(focus);
    let total: f64 = parts.iter().map(|p| p.1).sum();
    let room = rect[2] * rect[3];
    if total <= 0.0 || room <= 0.0 {
        return Vec::new();
    }
    let parts = merged(parts, focus, least * least / room * total);
    let areas: Vec<f64> = parts.iter().map(|p| p.1 / total * room).collect();
    let rects = squarified(&areas, rect);
    let tiles = parts.into_iter().zip(rects).enumerate();
    tiles
        .map(|(i, ((part, value), rect))| Tile {
            part,
            rect,
            value,
            level,
            group: if level == 0 { i } else { group },
        })
        .collect()
}

/// The treemap of `focus` in an area of `size` (`HRC-011`): the parts of the focus and, inside
/// each group that has room for them, its parts below a band of the height `band` for its name.
/// `least` is the side of the smallest square that a part may take.
pub fn treemap(
    data: &Hierarchy,
    focus: Option<usize>,
    size: [f64; 2],
    least: f64,
    band: f64,
) -> Vec<Tile> {
    let outer = level(data, focus, [0.0, 0.0, size[0], size[1]], least, 0, 0);
    let mut tiles = Vec::new();
    for tile in outer {
        tiles.push(tile);
        let Part::Node(at) = tile.part else { continue };
        let [left, top, width, height] = tile.rect;
        if !data.nodes()[at].is_group() || width < 2.0 * least || height < band + least {
            continue;
        }
        let inner = [left, top + band, width, height - band];
        tiles.extend(level(data, Some(at), inner, least, 1, tile.group));
    }
    tiles
}

/// The sunburst of `focus` (`HRC-012`): one ring for each entry of `radii`, the radius of the
/// middle of that ring. `least` is the shortest arc that a part may have at it.
pub fn sunburst(data: &Hierarchy, focus: Option<usize>, radii: &[f64], least: f64) -> Vec<Sector> {
    let mut out = Vec::new();
    // Groups whose parts are still to be placed: the group, its turn, its ring and color.
    let mut open = vec![(focus, [0.0_f64, 1.0_f64], 0_usize, 0_usize)];
    let mut next = 0;
    while let Some(&(parent, [from, to], ring, group)) = open.get(next) {
        next += 1;
        let Some(&radius) = radii.get(ring) else {
            continue;
        };
        let parts = data.parts(parent);
        let total: f64 = parts.iter().map(|p| p.1).sum();
        if total <= 0.0 || radius <= 0.0 {
            continue;
        }
        let share = (to - from) / total;
        let parts = merged(parts, parent, least / (TAU * radius) / share);
        let count = parts.len();
        let mut start = from;
        let mut before = 0.0;
        for (i, (part, value)) in parts.into_iter().enumerate() {
            before += value;
            // The last part ends where its parent does, whatever rounding made of the sum.
            let end = if i + 1 == count {
                to
            } else {
                from + before * share
            };
            let group = if ring == 0 { i } else { group };
            out.push(Sector {
                part,
                turn: [start, end],
                ring,
                value,
                group,
            });
            if let Part::Node(at) = part
                && data.nodes()[at].is_group()
            {
                open.push((Some(at), [start, end], ring + 1, group));
            }
            start = end;
        }
    }
    out
}
