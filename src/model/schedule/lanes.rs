//! How appointments that overlap stand beside each other within a day or a row.

/// A range with its place among those that it overlaps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placed {
    /// What it is, as the range said.
    pub what: usize,
    /// Its start and excluded end.
    pub span: [i64; 2],
    /// The lane, from 0.
    pub lane: usize,
    /// How many lanes the group of overlapping ranges takes.
    pub lanes: usize,
}

/// A group with more ranges beside each other than there are lanes. Its last lane says how many
/// are not shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Crowd {
    /// From the first start to the last end of those not shown.
    pub span: [i64; 2],
    /// How many.
    pub count: usize,
    /// How many lanes the group takes, with this one.
    pub lanes: usize,
}

/// What [`pack`] gives.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Packed {
    /// The ranges with a lane, by start.
    pub placed: Vec<Placed>,
    /// The groups that are too crowded.
    pub crowds: Vec<Crowd>,
}

/// Puts the ranges `(start, end, what)` into lanes so that none covers another. A range counts as at
/// least `least` long, the length that it is drawn with. A group takes as many lanes as it needs,
/// but at most `most`, of which there are at least two.
///
/// The work grows with the ranges and the lanes, not with the square of the ranges.
pub fn pack(ranges: &[(i64, i64, usize)], least: i64, most: usize) -> Packed {
    let most = most.max(2);
    let mut ranges: Vec<_> = ranges
        .iter()
        .map(|&(start, end, what)| (start, end.max(start.saturating_add(least)), what))
        .collect();
    ranges.sort_by_key(|&(start, end, what)| (start, std::cmp::Reverse(end), what));
    let mut out = Packed::default();
    let mut from = 0;
    while from < ranges.len() {
        // A group ends where nothing that began before goes on.
        let mut end = ranges[from].1;
        let mut to = from + 1;
        while to < ranges.len() && ranges[to].0 < end {
            end = end.max(ranges[to].1);
            to += 1;
        }
        group(&ranges[from..to], most, &mut out);
        from = to;
    }
    out
}

fn group(ranges: &[(i64, i64, usize)], most: usize, out: &mut Packed) {
    let mut ends: Vec<i64> = Vec::new();
    let mut lanes = Vec::with_capacity(ranges.len());
    for &(start, end, _) in ranges {
        let lane = ends.iter().position(|&e| e <= start);
        let lane = match lane {
            Some(lane) => {
                ends[lane] = end;
                Some(lane)
            }
            None if ends.len() < most => {
                ends.push(end);
                Some(ends.len() - 1)
            }
            None => None,
        };
        lanes.push(lane);
    }
    let crowded = lanes.iter().any(Option::is_none);
    let count = ends.len();
    // The last lane of a crowded group is kept for the number of the others.
    let shown = if crowded { count - 1 } else { count };
    let mut hidden: Option<Crowd> = None;
    for (&(start, end, what), lane) in ranges.iter().zip(lanes) {
        if let Some(lane) = lane.filter(|&l| l < shown) {
            out.placed.push(Placed {
                what,
                span: [start, end],
                lane,
                lanes: count,
            });
            continue;
        }
        let crowd = hidden.get_or_insert(Crowd {
            span: [start, end],
            count: 0,
            lanes: count,
        });
        crowd.span[1] = crowd.span[1].max(end);
        crowd.count += 1;
    }
    out.crowds.extend(hidden);
}
