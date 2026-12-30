//! The lines that fill an area, cut at its edge. Its edge may have dents and cross itself.

use super::super::element::Hatch;
use super::path::thinned;

/// The slant of the lines in radians: up to the right.
const SLANT: f32 = -0.72;
/// The room between two lines, as a multiple of the width of the edge.
const ROOM: f32 = 4.0;
/// The least room between two lines, in points.
const LEAST: f32 = 4.0;
/// The most lines from one side of an area to the other.
const ROWS: f32 = 300.0;
/// The most parts of lines in one area; with more, the room between the lines grows.
const PARTS: usize = 1_200;
/// The most points of an edge.
const EDGE: usize = 800;

/// A part of a line within the area: its row, and from where to where it goes there.
#[derive(Clone, Copy, Debug)]
struct Part {
    row: i32,
    from: f32,
    to: f32,
}

/// The lines of a hatching in the area that `edge` goes around, for an edge of this width. They stop
/// `inset` before it.
pub(super) fn lines(edge: &[[f32; 2]], hatch: Hatch, width: f32, inset: f32) -> Vec<Vec<[f32; 2]>> {
    let edge = thinned(edge, EDGE);
    let room = (ROOM * width).max(LEAST);
    let slanted = |slant, joined| slanted(&edge, slant, room, inset, joined);
    match hatch {
        Hatch::Solid => Vec::new(),
        Hatch::Lines => slanted(SLANT, false),
        Hatch::Zigzag => slanted(SLANT, true),
        Hatch::Crossed => {
            let mut all = slanted(SLANT, false);
            all.extend(slanted(SLANT + 1.6, false));
            all
        }
    }
}

fn slanted(
    edge: &[[f32; 2]],
    slant: f32,
    room: f32,
    inset: f32,
    joined: bool,
) -> Vec<Vec<[f32; 2]>> {
    let (sin, cos) = slant.sin_cos();
    // Turned, so that the lines are level.
    let level: Vec<[f32; 2]> = edge
        .iter()
        .map(|p| [p[0] * cos + p[1] * sin, p[1] * cos - p[0] * sin])
        .collect();
    let (low, high) = level.iter().fold((f32::MAX, f32::MIN), |(low, high), p| {
        (low.min(p[1]), high.max(p[1]))
    });
    let mut room = room.max((high - low) / ROWS);
    let mut parts = within(&level, room);
    while parts.len() > PARTS {
        room *= 2.0;
        parts = within(&level, room);
    }
    for part in &mut parts {
        let inset = inset.min((part.to - part.from) / 4.0);
        (part.from, part.to) = (part.from + inset, part.to - inset);
    }
    let chains = if joined {
        chained(&parts, &level, room)
    } else {
        let ends = |part: &Part| [part.from, part.to].map(|x| [x, height(part.row, room)]);
        parts.iter().map(|part| ends(part).to_vec()).collect()
    };
    let back = |p: [f32; 2]| [p[0] * cos - p[1] * sin, p[0] * sin + p[1] * cos];
    chains
        .into_iter()
        .map(|chain| chain.into_iter().map(back).collect())
        .collect()
}

/// Where a row is. Rows keep their place while an area grows.
fn height(row: i32, room: f32) -> f32 {
    (row as f32 + 0.5) * room
}

/// The parts of all rows that lie within the area, row by row, from left to right.
fn within(edge: &[[f32; 2]], room: f32) -> Vec<Part> {
    let mut crossings: Vec<(i32, f32, i32)> = Vec::new();
    let next = edge.iter().cycle().skip(1);
    for (a, b) in edge.iter().zip(next) {
        let (top, bottom, way) = if a[1] < b[1] { (a, b, 1) } else { (b, a, -1) };
        let first = (top[1] / room - 0.5).ceil() as i32;
        for row in first.. {
            let y = height(row, room);
            if y >= bottom[1] {
                break;
            }
            let share = ((y - top[1]) / (bottom[1] - top[1])).clamp(0.0, 1.0);
            crossings.push((row, top[0] + (bottom[0] - top[0]) * share, way));
        }
    }
    crossings.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut out = Vec::new();
    let (mut now, mut depth, mut from) = (i32::MIN, 0, 0.0);
    for (row, x, way) in crossings {
        if row != now {
            (now, depth) = (row, 0);
        }
        if depth == 0 {
            from = x;
        }
        depth += way;
        if depth == 0 && x - from > 0.5 {
            out.push(Part { row, from, to: x });
        }
    }
    out
}

/// Joins parts of rows next to each other into lines to and fro, where the way between them lies in
/// the area.
fn chained(parts: &[Part], edge: &[[f32; 2]], room: f32) -> Vec<Vec<[f32; 2]>> {
    let mut out: Vec<Vec<[f32; 2]>> = Vec::new();
    // The lines that reached the row before, each with its last part and whether it ended at the right.
    let mut open: Vec<(usize, Part, bool)> = Vec::new();
    for row in parts.chunk_by(|a, b| a.row == b.row) {
        let mut reached = Vec::with_capacity(row.len());
        for &part in row {
            let y = height(part.row, room);
            let fits = |(_, last, right): &(usize, Part, bool)| {
                last.row + 1 == part.row
                    && last.from < part.to
                    && part.from < last.to
                    && clear(*last, part, *right, edge, room)
            };
            let found = open.iter().position(fits).map(|at| open.swap_remove(at));
            let (chain, right) = found.map_or_else(
                || {
                    out.push(Vec::new());
                    (out.len() - 1, false)
                },
                |(chain, _, right)| (chain, right),
            );
            let (start, end) = if right {
                (part.to, part.from)
            } else {
                (part.from, part.to)
            };
            out[chain].extend([[start, y], [end, y]]);
            reached.push((chain, part, !right));
        }
        open = reached;
    }
    out
}

/// Whether the way along the edge from one part to the next stays in the area.
fn clear(last: Part, part: Part, right: bool, edge: &[[f32; 2]], room: f32) -> bool {
    // A little within, because the ends themselves are on the edge.
    let end = |p: Part| {
        let inset = ((p.to - p.from) / 4.0).min(1.0);
        let x = if right { p.to - inset } else { p.from + inset };
        [x, height(p.row, room)]
    };
    let (a, b) = (end(last), end(part));
    [0.25, 0.5, 0.75].into_iter().all(|share| {
        let at = [0, 1].map(|i| a[i] + (b[i] - a[i]) * share);
        winds(at, edge)
    })
}

/// Whether the edge goes around a point, however often.
fn winds([x, y]: [f32; 2], edge: &[[f32; 2]]) -> bool {
    let mut depth = 0;
    let next = edge.iter().cycle().skip(1);
    for (a, b) in edge.iter().zip(next) {
        if (a[1] > y) != (b[1] > y) && x < a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) {
            depth += if b[1] > a[1] { 1 } else { -1 };
        }
    }
    depth != 0
}
