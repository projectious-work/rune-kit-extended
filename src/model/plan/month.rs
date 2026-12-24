//! The bars of one week of a calendar (`PLV-030` to `PLV-032`).

/// The first day of the week that holds `day`, for weeks that start on the weekday `first`
/// (0 is Monday).
pub fn week_start(day: i64, first: u8) -> i64 {
    // 1970-01-01 was a Thursday, the fourth day from Monday.
    day - (day + 3 - i64::from(first)).rem_euclid(7)
}

/// The part of a range that one week shows as a bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Segment {
    /// What the bar is, as the range said.
    pub what: usize,
    /// The first day of the week it covers, 0 to 6.
    pub column: u8,
    /// How many days.
    pub length: u8,
    /// The line of the week it stands on, from 0.
    pub lane: usize,
    /// Whether it began before this week.
    pub before: bool,
    /// Whether it goes on after it.
    pub after: bool,
}

/// What one day of a week has.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DayItem {
    /// All ranges that cover the day, in their order.
    pub all: Vec<usize>,
    /// How many of them have no bar.
    pub hidden: usize,
}

/// The bars and days of one week.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WeekLayout {
    /// The bars with room, none over another.
    pub bars: Vec<Segment>,
    /// The seven days.
    pub days: [DayItem; 7],
}

/// The ranges `(first day, excluded end, what)` of the week from `start`, on at most `lanes`
/// lines. Give them in the order of [`Spans`](super::Spans). A range takes the first line that is
/// free on all its days. A day with more than there are lines keeps its last one for the number of
/// the hidden ones.
pub fn lay_week(ranges: &[(i64, i64, usize)], start: i64, lanes: usize) -> WeekLayout {
    let mut days: [DayItem; 7] = Default::default();
    let mut taken: Vec<[bool; 7]> = Vec::new();
    let mut bars = Vec::new();
    for &(first, end, what) in ranges {
        let (from, to) = ((first - start).max(0), (end - start).min(7));
        if from >= to {
            continue;
        }
        let columns = from as usize..to as usize;
        let free = |line: &[bool; 7]| line[columns.clone()].iter().all(|&t| !t);
        let lane = taken.iter().position(free).unwrap_or_else(|| {
            taken.push([false; 7]);
            taken.len() - 1
        });
        for column in columns.clone() {
            taken[lane][column] = true;
            days[column].all.push(what);
        }
        bars.push(Segment {
            what,
            column: from as u8,
            length: (to - from) as u8,
            lane,
            before: first < start,
            after: end > start + 7,
        });
    }
    let crowded: [bool; 7] = std::array::from_fn(|c| taken.iter().skip(lanes).any(|line| line[c]));
    bars.retain(|bar| {
        let columns = usize::from(bar.column)..usize::from(bar.column + bar.length);
        let room = if crowded[columns.clone()].iter().any(|&c| c) {
            lanes.saturating_sub(1)
        } else {
            lanes
        };
        let shown = bar.lane < room;
        if !shown {
            columns.for_each(|c| days[c].hidden += 1);
        }
        shown
    });
    WeekLayout { bars, days }
}
