//! Takes the border of the ground away, as wide as the walker.
//!
//! `rerecast` counts distances in straight and diagonal steps, which is up to a tenth too long. Here
//! each cell carries the way to the border along, which is exact to a part of a cell (*Danielsson*).

use rerecast::{AreaType, CompactHeightfield};

/// From a cell to the border, in cells.
type Way = [i16; 2];

/// Farther than any radius.
const FAR: Way = [10_000, 10_000];
/// The steps to the four sides in the order of `rerecast`.
const SIDES: [[i16; 2]; 4] = [[-1, 0], [0, 1], [1, 0], [0, -1]];
/// For each direction of the walk along a row: steps to one side and then, if wanted, to a second one.
const DOWN: [&[usize]; 4] = [&[0], &[0, 3], &[3], &[3, 2]];
const UP: [&[usize]; 4] = [&[2], &[2, 1], &[1], &[1, 0]];

fn long([x, z]: Way) -> i32 {
    i32::from(x).pow(2) + i32::from(z).pow(2)
}

/// A span of a cell: where it is, and its number.
#[derive(Clone, Copy)]
struct Place {
    at: [u16; 2],
    span: usize,
}

fn beside(field: &CompactHeightfield, place: Place, side: usize) -> Option<Place> {
    let step = SIDES.get(side)?;
    let layer = field.spans.get(place.span)?.con(side as u8)?;
    let at = [
        place.at[0].checked_add_signed(step[0])?,
        place.at[1].checked_add_signed(step[1])?,
    ];
    let first = field.get_cell_at(at[0], at[1])?.index() as usize;
    let span = first + usize::from(layer);
    Some(Place { at, span })
}

fn walkable(field: &CompactHeightfield, span: usize) -> bool {
    field.areas.get(span).is_some_and(AreaType::is_walkable)
}

/// Blocks everything that is less than `radius` cells from the border of the ground.
pub(super) fn wear(field: &mut CompactHeightfield, radius: u16) {
    let mut ways = vec![FAR; field.spans.len()];
    let spans = |field: &CompactHeightfield, x: u16, z: u16| {
        let cell = field.get_cell_at(x, z).map(|cell| cell.index_range());
        cell.unwrap_or_default()
    };
    for z in 0..field.height {
        for x in 0..field.width {
            for span in spans(field, x, z) {
                let place = Place { at: [x, z], span };
                let inside = walkable(field, span)
                    && (0..4).all(|side| {
                        beside(field, place, side).is_some_and(|next| walkable(field, next.span))
                    });
                if let Some(way) = ways.get_mut(span).filter(|_| !inside) {
                    *way = [0; 2];
                }
            }
        }
    }
    let mut look = |x: u16, z: u16, over: &[&[usize]]| {
        for span in spans(field, x, z) {
            let mut best = ways.get(span).copied().unwrap_or(FAR);
            for path in over {
                let mut at = Some(Place { at: [x, z], span });
                let mut gone = [0_i16; 2];
                for side in *path {
                    at = at.and_then(|at| beside(field, at, *side));
                    let step = SIDES.get(*side).copied().unwrap_or_default();
                    gone = [gone[0] + step[0], gone[1] + step[1]];
                }
                let next = at.and_then(|at| ways.get(at.span)).copied();
                if let Some(next) = next.filter(|next| *next != FAR) {
                    let way = [next[0] + gone[0], next[1] + gone[1]];
                    if long(way) < long(best) {
                        best = way;
                    }
                }
            }
            if let Some(way) = ways.get_mut(span) {
                *way = best;
            }
        }
    };
    for z in 0..field.height {
        (0..field.width).for_each(|x| look(x, z, &DOWN));
        (0..field.width).rev().for_each(|x| look(x, z, &[&[2]]));
    }
    for z in (0..field.height).rev() {
        (0..field.width).rev().for_each(|x| look(x, z, &UP));
        (0..field.width).for_each(|x| look(x, z, &[&[0]]));
    }
    let least = i32::from(radius).pow(2);
    for (area, way) in field.areas.iter_mut().zip(ways) {
        if long(way) < least {
            *area = AreaType::NOT_WALKABLE;
        }
    }
}
