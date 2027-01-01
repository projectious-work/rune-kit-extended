//! Where the parts of a logic diagram stand: in columns from left to right, each beside what it
//! takes its signals from.

use std::collections::{BTreeMap, BTreeSet};

use super::route::{Net, Routed, crossings, route};
use super::{GateKind, Logic, LogicKind, Norm};
use crate::model::drawing::Type;

/// Free space between two parts, one above the other.
const GAP: f32 = 24.0;
/// Free space beside a wire that passes a column.
const LANE_GAP: f32 = 16.0;
/// Places are multiples of this.
const STEP: f32 = 8.0;
/// Between two inputs of a gate.
const PIN: f32 = 16.0;
/// Between two inputs or outputs of a block.
const BLOCK_PIN: f32 = 24.0;
/// The rectangle of a gate, and the space around its curved shape.
const BOX: [f32; 2] = [32.0, 40.0];
const CURVED: [f32; 2] = [44.0, 36.0];
/// The width of a triangle.
const TRIANGLE: f32 = 28.0;
/// How far the curved back of an OR gate reaches into it.
pub(in crate::model::drawing) const OR_BACK: f32 = 7.0;
/// The circle of a negation.
pub(in crate::model::drawing) const BUBBLE: f32 = 7.0;
/// The width of a column without a part, so that one can be dropped there.
const EMPTY: f32 = 48.0;
/// How far apart two rows are, and the part of it in which a part moves.
pub(in crate::model::drawing) const ROW: f32 = 8.0;
pub(in crate::model::drawing) const ROW_STEP: f32 = 0.5;
/// Rounds in which the order within the columns improves: the most, the fewest, and the places in all
/// columns that one more round costs.
const ROUNDS: [usize; 2] = [12, 2];
const ROUND_COST: usize = 2_400;

/// The size of one part and the places of its pins, counted from its middle line.
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::model::drawing) struct Measured {
    pub size: [f32; 2],
    /// The height of the curved shape within it.
    pub body: f32,
    /// How far each input reaches into it.
    pub depths: Vec<f32>,
    pub inputs: Vec<f32>,
    pub outputs: Vec<f32>,
}

/// One signal's lines and the points where they meet.
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::model::drawing) struct Wire {
    pub lines: Vec<Vec<[f32; 2]>>,
    pub dots: Vec<[f32; 2]>,
}

/// An arranged logic diagram.
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::model::drawing) struct LogicPlaces {
    pub shapes: Vec<Measured>,
    /// The left end of the middle line of each part.
    pub parts: Vec<[f32; 2]>,
    /// One per signal.
    pub wires: Vec<Wire>,
    /// The left end of each column.
    pub columns: Vec<f32>,
    /// The column of each part.
    pub column: Vec<usize>,
    /// The height of row 0.
    pub top: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Cell {
    Part(usize),
    /// A signal that passes the column.
    Lane(usize),
}

fn pins(count: usize, pitch: f32) -> Vec<f32> {
    let middle = count.saturating_sub(1) as f32 / 2.0;
    (0..count).map(|at| (at as f32 - middle) * pitch).collect()
}

/// How far the line of an input goes on into a curved gate.
fn depth(kind: GateKind, norm: Norm, pin: f32, body: f32) -> f32 {
    let bent = matches!(
        kind,
        GateKind::Or | GateKind::Nor | GateKind::Xor | GateKind::Xnor
    );
    if norm == Norm::Iec || !bent || pin.abs() >= body / 2.0 {
        return 0.0;
    }
    let share = pin / body + 0.5;
    OR_BACK * 4.0 * share * (1.0 - share)
}

fn measured(logic: &Logic, at: usize, width: &impl Fn(&str, Type) -> f32, gap: f32) -> Measured {
    let part = &logic.parts[at];
    let (inputs, outputs) = (part.inputs.len(), part.outputs());
    match part.kind {
        LogicKind::Input | LogicKind::Output => {
            let name = width(&part.name, Type::Label) + gap;
            let value = logic
                .value(&part.id)
                .map_or(0.0, |_| width("0", Type::Strong) + 2.0 * gap);
            Measured {
                size: [name + value, PIN],
                depths: vec![0.0; inputs],
                inputs: vec![0.0; inputs],
                outputs: vec![0.0; outputs],
                body: PIN,
            }
        }
        LogicKind::Gate(kind) => {
            let single = matches!(kind, GateKind::Not | GateKind::Buffer);
            let [wide, high] = match logic.norm {
                Norm::Iec => BOX,
                Norm::Us if single => [TRIANGLE, BOX[0]],
                Norm::Us => CURVED,
            };
            let inputs = pins(inputs, PIN);
            let bubble = if kind.is_negated() { BUBBLE } else { 0.0 };
            Measured {
                size: [wide + bubble, high.max(PIN * inputs.len() as f32)],
                body: high,
                depths: inputs
                    .iter()
                    .map(|pin| depth(kind, logic.norm, *pin, high))
                    .collect(),
                inputs,
                outputs: vec![0.0],
            }
        }
        LogicKind::Block => {
            let widest = |names: &[String]| {
                let widths = names.iter().map(|name| width(name, Type::Small));
                widths.fold(0.0, f32::max)
            };
            let names = widest(&part.input_names) + widest(&part.output_names) + 48.0;
            let high = BLOCK_PIN * inputs.max(outputs).max(2) as f32 + PIN;
            Measured {
                size: [names.max(width(&part.name, Type::Label)).max(72.0), high],
                body: high,
                depths: vec![0.0; inputs],
                inputs: pins(inputs, BLOCK_PIN),
                outputs: pins(outputs, BLOCK_PIN),
            }
        }
    }
}

/// The column of each part: as far left as its signals allow. Signals that close a loop do not count,
/// and two gates that feed each other stand in one column.
fn columns(logic: &Logic) -> Vec<usize> {
    let count = logic.parts.len();
    let from: Vec<BTreeSet<usize>> = logic
        .links
        .iter()
        .map(|links| links.iter().map(|signal| logic.source[*signal]).collect())
        .collect();
    let mut state = vec![0_u8; count];
    let mut column = vec![0; count];
    for start in 0..count {
        // Depth first; an entry is a part and what is left of its sources.
        let mut open = vec![(start, from[start].iter())];
        if state[start] > 0 {
            continue;
        }
        state[start] = 1;
        while let Some((at, sources)) = open.last_mut() {
            let at = *at;
            match sources.next() {
                Some(&source) if source == at || from[source].contains(&at) => {}
                Some(&source) if state[source] == 0 => {
                    state[source] = 1;
                    open.push((source, from[source].iter()));
                }
                Some(&source) if state[source] == 2 => {
                    column[at] = column[at].max(column[source] + 1);
                }
                Some(_) => {}
                None => {
                    state[at] = 2;
                    if logic.parts[at].kind != LogicKind::Input {
                        column[at] = column[at].max(1);
                    }
                    let done = column[at];
                    open.pop();
                    if let Some((next, _)) = open.last() {
                        column[*next] = column[*next].max(done + 1);
                    }
                }
            }
        }
    }
    let output = |at: &usize| logic.parts[*at].kind == LogicKind::Output;
    let last = (0..count).filter(|at| !output(at)).map(|at| column[at]);
    let last = last.max().unwrap_or(0) + 1;
    (0..count).filter(output).for_each(|at| column[at] = last);
    column
}

/// The heights of the pins at one side of a column, by signal.
#[derive(Clone, Debug, Default)]
struct Ends {
    /// Where the heights of each signal begin, and the end of the last one.
    first: Vec<usize>,
    heights: Vec<f32>,
}

impl Ends {
    fn new(signals: usize, pins: &[(usize, f32)]) -> Ends {
        let mut first = vec![0; signals + 1];
        pins.iter().for_each(|(signal, _)| first[signal + 1] += 1);
        (0..signals).for_each(|signal| first[signal + 1] += first[signal]);
        let (mut next, mut heights) = (first.clone(), vec![0.0; pins.len()]);
        for (signal, y) in pins {
            heights[next[*signal]] = *y;
            next[*signal] += 1;
        }
        Ends { first, heights }
    }

    fn of(&self, signal: usize) -> &[f32] {
        &self.heights[self.first[signal]..self.first[signal + 1]]
    }
}

/// The space between two columns, as one of them sees it.
#[derive(Clone, Copy)]
struct Channel<'a> {
    own: &'a Ends,
    other: &'a Ends,
    /// Whether it lies at the right of the column.
    right: bool,
}

type Cells = Vec<(Cell, f32)>;

struct Draft<'a> {
    logic: &'a Logic,
    shapes: &'a [Measured],
    /// The cells of each column with their middle lines, from top to bottom.
    columns: Vec<Cells>,
    /// The pins of each column at its left and at its right, always those of `columns`.
    ends: Vec<[Ends; 2]>,
}

impl Draft<'_> {
    /// Goes through the pins of a cell towards the right or the left: the signal and the distance from
    /// the middle.
    fn pins(&self, cell: Cell, right: bool, mut each: impl FnMut(usize, f32)) {
        match cell {
            Cell::Lane(signal) => each(signal, 0.0),
            Cell::Part(at) if right => {
                let first = self.logic.first[at];
                let outputs = self.shapes[at].outputs.iter().enumerate();
                outputs.for_each(|(pin, y)| each(first + pin, *y));
            }
            Cell::Part(at) => {
                let inputs = self.logic.links[at].iter().zip(&self.shapes[at].inputs);
                inputs.for_each(|(signal, y)| each(*signal, *y));
            }
        }
    }

    /// The pins of a column, at its left and at its right.
    fn ends_of(&self, cells: &[(Cell, f32)]) -> [Ends; 2] {
        [false, true].map(|right| {
            let mut pins = Vec::with_capacity(cells.len());
            for &(cell, y) in cells {
                self.pins(cell, right, |signal, offset| {
                    pins.push((signal, y + offset))
                });
            }
            Ends::new(self.logic.source.len(), &pins)
        })
    }

    /// Gives a column its cells and tells whether that changes anything.
    fn set(&mut self, column: usize, cells: Cells) -> bool {
        if self.columns[column] == cells {
            return false;
        }
        self.ends[column] = self.ends_of(&cells);
        self.columns[column] = cells;
        true
    }

    fn set_all(&mut self, columns: Vec<Cells>) {
        self.ends = columns.iter().map(|cells| self.ends_of(cells)).collect();
        self.columns = columns;
    }

    /// The signals between a column and the next one, with their numbers.
    fn nets(&self, channel: usize) -> impl Iterator<Item = (usize, Net<'_>)> {
        let ends = move |column: usize, side: usize, signal: usize| {
            let ends = self.ends.get(column);
            ends.map_or(&[][..], |ends| ends[side].of(signal))
        };
        let all = (0..self.logic.source.len()).map(move |signal| {
            let (left, right) = (ends(channel, 1, signal), ends(channel + 1, 0, signal));
            (signal, Net::new(left, right))
        });
        all.filter(|(_, net)| net.left.len() + net.right.len() > 1)
    }

    /// Adds where the pins of a cell would like its middle line to be, looking at one channel beside it:
    /// at its `own` pins there and at the `other` ones across.
    fn wishes(&self, (cell, y): (Cell, f32), channel: Channel<'_>, wishes: &mut Vec<f32>) {
        let Channel { own, other, right } = channel;
        self.pins(cell, right, |signal, offset| {
            let other = other.of(signal);
            let (sum, count) = if other.is_empty() {
                let same = |end: &&f32| (**end - y - offset).abs() > 0.1;
                let ends = own.of(signal).iter().filter(same);
                (ends.clone().sum::<f32>(), ends.count())
            } else {
                (other.iter().sum(), other.len())
            };
            if count > 0 {
                wishes.push(sum / count as f32 - offset);
            }
        });
    }

    fn reach(&self, cell: Cell) -> (f32, f32) {
        match cell {
            Cell::Part(at) => {
                let named = self.logic.parts[at].kind == LogicKind::Block;
                (
                    self.shapes[at].size[1] / 2.0,
                    if named { GAP + PIN } else { GAP },
                )
            }
            Cell::Lane(_) => (0.0, LANE_GAP),
        }
    }

    fn apart(&self, above: Cell, below: Cell) -> f32 {
        let output =
            |cell| matches!(cell, Cell::Part(at) if self.logic.parts[at].kind == LogicKind::Output);
        if output(above) && output(below) {
            return BLOCK_PIN;
        }
        let ((a, gap_a), (b, gap_b)) = (self.reach(above), self.reach(below));
        let gap = match (above, below) {
            (Cell::Part(_), Cell::Part(_)) => gap_b,
            (Cell::Lane(_), Cell::Part(_)) => LANE_GAP + gap_b - GAP,
            _ => gap_a.min(gap_b),
        };
        ((a + b + gap) / STEP).ceil() * STEP
    }

    /// Moves the cells of a column to where `left` and `right` of them pull; `sort` may also change
    /// their order. Tells whether a cell moved.
    fn pull(&mut self, column: usize, left: bool, right: bool, sort: bool) -> bool {
        // Its own pins and those on the other side of the channel, for each side that pulls.
        let before = column.checked_sub(1).filter(|_| left);
        let before = before.map(|before| Channel {
            own: &self.ends[column][0],
            other: &self.ends[before][1],
            right: false,
        });
        // Behind the last column nothing stands, but lines may turn back there.
        let nothing = Ends::new(self.logic.source.len(), &[]);
        let next = self.ends.get(column + 1).map_or(&nothing, |next| &next[0]);
        let after = right.then(|| Channel {
            own: &self.ends[column][1],
            other: next,
            right: true,
        });
        let mut wishes = Vec::new();
        let mut cells: Vec<(Cell, f32, f32)> = self.columns[column]
            .iter()
            .map(|&(cell, y)| {
                wishes.clear();
                for channel in before.into_iter().chain(after) {
                    self.wishes((cell, y), channel, &mut wishes);
                }
                let weight = wishes.len() as f32;
                if wishes.is_empty() {
                    (cell, y, 0.01)
                } else {
                    (cell, wishes.iter().sum::<f32>() / weight, weight)
                }
            })
            .collect();
        if sort {
            cells.sort_by(|a, b| a.1.total_cmp(&b.1));
        }
        let cells = self.spread(&cells);
        self.set(column, cells)
    }

    /// The places nearest to the wishes that keep the order and the distances: wishes that come too
    /// close become one group at their common mean.
    fn spread(&self, cells: &[(Cell, f32, f32)]) -> Vec<(Cell, f32)> {
        let mut offsets = Vec::with_capacity(cells.len());
        let mut groups: Vec<(f32, f32, usize)> = Vec::new();
        for (at, &(cell, wish, weight)) in cells.iter().enumerate() {
            let offset = match at.checked_sub(1) {
                Some(before) => offsets[before] + self.apart(cells[before].0, cell),
                None => 0.0,
            };
            offsets.push(offset);
            let mut group = (wish - offset, weight, 1);
            while let Some(last) = groups.pop_if(|last| last.0 >= group.0) {
                let weight = last.1 + group.1;
                let mean = (last.0 * last.1 + group.0 * group.1) / weight;
                group = (mean, weight, last.2 + group.2);
            }
            groups.push(group);
        }
        let places = groups
            .iter()
            .flat_map(|(base, _, count)| std::iter::repeat_n((base / STEP).round() * STEP, *count));
        let cells = cells.iter().zip(offsets).zip(places);
        cells
            .map(|(((cell, ..), offset), base)| (*cell, base + offset))
            .collect()
    }

    /// Moves single cells within the room that their neighbors leave them, where that takes a bend
    /// out of a wire. With `follow` the wires from the left count more, so that a whole chain moves.
    /// Tells whether a cell moved.
    fn straighten(&mut self, column: usize, follow: bool) -> bool {
        let mut cells = self.columns[column].clone();
        let before = column
            .checked_sub(1)
            .map(|before| (&self.ends[before][1], false));
        let after = self.ends.get(column + 1).map(|after| (&after[0], true));
        for at in 0..cells.len() {
            let (cell, y) = cells[at];
            // Every end that a pin of the cell could be level with, as a place of its middle line.
            let mut goals: Vec<(f32, usize)> = Vec::new();
            for (ends, right) in before.into_iter().chain(after) {
                let weight = if follow && !right { 2 } else { 1 };
                self.pins(cell, right, |signal, offset| {
                    let ends = ends.of(signal).iter();
                    goals.extend(ends.map(|end| (end - offset, weight)));
                });
            }
            let above = at.checked_sub(1).map(|n| cells[n]);
            let low = above.map_or(f32::NEG_INFINITY, |(c, y)| y + self.apart(c, cell));
            let below = cells.get(at + 1);
            let high = below.map_or(f32::INFINITY, |(c, y)| y - self.apart(cell, *c));
            let level = |place: f32| -> usize {
                let met = goals.iter().filter(|goal| (goal.0 - place).abs() < 0.1);
                met.map(|goal| goal.1).sum()
            };
            let places = goals.iter().map(|goal| &goal.0);
            let fits = places.filter(|goal| **goal >= low && **goal <= high);
            let better = fits.filter(|goal| level(**goal) > level(y));
            // The most wires, and of equal places the nearest one.
            let best = better.max_by(|a, b| {
                let near = (**b - y).abs().total_cmp(&(**a - y).abs());
                level(**a).cmp(&level(**b)).then(near)
            });
            if let Some(place) = best.copied() {
                cells[at].1 = place;
            }
        }
        self.set(column, cells)
    }

    /// The height of the topmost part.
    fn top(&self) -> f32 {
        let cells = self.columns.iter().flatten();
        let parts = cells.filter(|(cell, _)| matches!(cell, Cell::Part(_)));
        let top = parts.map(|(_, y)| *y).reduce(f32::min);
        top.unwrap_or(0.0)
    }

    /// How hard the wires are to follow: crossings first, then their length.
    fn effort(&self) -> f32 {
        let channels = 0..self.columns.len();
        let nets = channels.map(|c| self.nets(c).map(|(_, net)| net).collect::<Vec<_>>());
        nets.map(|nets| {
            let length: f32 = nets.iter().map(|net| net.span[1] - net.span[0]).sum();
            crossings(&nets) as f32 * 1_000.0 + length
        })
        .sum()
    }
}

fn draft<'a>(logic: &'a Logic, shapes: &'a [Measured], column: &[usize]) -> Draft<'a> {
    let count = column.iter().max().map_or(0, |last| last + 1);
    let mut columns: Vec<Vec<(Cell, f32)>> = vec![Vec::new(); count];
    let mut reached: Vec<Option<[usize; 2]>> = vec![None; logic.source.len()];
    for (at, links) in logic.links.iter().enumerate() {
        for signal in links {
            let [low, high] = reached[*signal].get_or_insert([column[at]; 2]);
            (*low, *high) = ((*low).min(column[at]), (*high).max(column[at]));
        }
    }
    for (at, column) in column.iter().enumerate() {
        columns[*column].push((Cell::Part(at), 0.0));
    }
    for (signal, reached) in reached.iter().enumerate() {
        let own = column[logic.source[signal]];
        let Some([low, high]) = *reached else {
            continue;
        };
        // Backwards from its own column to the first one, and forwards to the last one.
        let back = (low <= own).then_some(low..=own).into_iter().flatten();
        for passed in back.chain(own + 1..high) {
            columns[passed].push((Cell::Lane(signal), 0.0));
        }
    }
    let mut draft = Draft {
        logic,
        shapes,
        columns: Vec::new(),
        ends: Vec::new(),
    };
    for cells in &mut columns {
        let even = cells.iter().map(|&(cell, _)| (cell, 0.0, 1.0));
        *cells = draft.spread(&even.collect::<Vec<_>>());
    }
    draft.set_all(columns);
    draft
}

/// Arranges the parts. `width` measures a name, `gap` is the distance between a line and its text.
pub(in crate::model::drawing) fn places(
    logic: &Logic,
    width: impl Fn(&str, Type) -> f32,
    gap: f32,
) -> LogicPlaces {
    let shapes: Vec<Measured> = (0..logic.parts.len())
        .map(|at| measured(logic, at, &width, gap))
        .collect();
    let mut column = columns(logic);
    let draft = arranged(logic, &shapes, &column);
    let top = draft.top();
    let given = logic.parts.iter().any(|part| part.place.is_some());
    let draft = if given {
        placed(&draft, &mut column, top)
    } else {
        draft
    };
    let mut places = finish(&draft, &shapes);
    (places.column, places.top) = (column, top);
    places
}

/// The column and the row of each part.
pub(super) fn stands(logic: &Logic) -> Vec<[f32; 2]> {
    // How wide a name is changes no column and no row.
    let places = places(logic, |_, _| 0.0, 0.0);
    let rows = places.parts.iter().map(|at| (at[1] - places.top) / ROW);
    let all = places.column.iter().zip(rows);
    all.map(|(column, row)| [*column as f32, row]).collect()
}

/// The same parts with those in their place that the host gave one. The others stay, and the wires that
/// pass a column go where there is room.
fn placed<'a>(before: &Draft<'a>, column: &mut [usize], top: f32) -> Draft<'a> {
    let logic = before.logic;
    let mut middle = vec![0.0; logic.parts.len()];
    let mut passed = BTreeMap::new();
    for (column, cells) in before.columns.iter().enumerate() {
        for (cell, y) in cells {
            match cell {
                Cell::Part(at) => middle[*at] = *y,
                Cell::Lane(signal) => {
                    passed.insert((column, *signal), *y);
                }
            }
        }
    }
    for (at, part) in logic.parts.iter().enumerate() {
        if let Some([to, row]) = part.place {
            // What takes a signal has a column before it, from which the signal comes.
            let first = usize::from(!part.inputs.is_empty());
            (column[at], middle[at]) = ((to as usize).max(first), top + row * ROW);
        }
    }
    let mut draft = draft(logic, before.shapes, column);
    let mut columns = std::mem::take(&mut draft.columns);
    for (column, cells) in columns.iter_mut().enumerate() {
        let wish = |signal: usize| {
            let source = middle[logic.source[signal]];
            passed.get(&(column, signal)).copied().unwrap_or(source)
        };
        let lanes = cells
            .iter()
            .filter(|(cell, _)| matches!(cell, Cell::Lane(_)));
        let lanes = lanes.count() as i32;
        let level = |y: f32| (y / STEP).round() as i32;
        let parts = || {
            cells.iter().filter_map(|(cell, _)| match cell {
                Cell::Part(at) => {
                    let (y, high) = (middle[*at], before.shapes[*at].size[1] / 2.0 + LANE_GAP);
                    Some([
                        ((y - high) / STEP).floor() as i32,
                        ((y + high) / STEP).ceil() as i32,
                    ])
                }
                Cell::Lane(_) => None,
            })
        };
        // What is taken, in steps, with the ends of each part still free.
        let mut taken = BTreeSet::new();
        parts().for_each(|[low, high]| taken.extend(low + 1..high));
        let blocked = taken.len() as i32;
        for (cell, y) in cells.iter_mut() {
            match cell {
                Cell::Part(at) => *y = middle[*at],
                Cell::Lane(signal) => {
                    let wish = level(wish(*signal));
                    let ways = (0..=blocked + 4 * lanes).flat_map(|far| [wish - far, wish + far]);
                    let free = ways
                        .into_iter()
                        .find(|at| !taken.contains(at))
                        .unwrap_or(wish);
                    let apart = (LANE_GAP / STEP) as i32;
                    taken.extend(free - apart + 1..free + apart);
                    *y = free as f32 * STEP;
                }
            }
        }
        cells.sort_by(|a, b| a.1.total_cmp(&b.1));
    }
    draft.set_all(columns);
    draft
}

/// Finds the order and the heights within the columns.
fn arranged<'a>(logic: &'a Logic, shapes: &'a [Measured], column: &[usize]) -> Draft<'a> {
    let mut draft = draft(logic, shapes, column);
    let count = draft.columns.len();
    let mut best = (f32::INFINITY, draft.columns.clone());
    let cells: usize = draft.columns.iter().map(Vec::len).sum();
    let [most, fewest] = ROUNDS;
    for round in 0..(ROUND_COST / cells.max(1)).clamp(fewest, most) {
        // The inputs keep the host's order.
        for column in 0..count {
            draft.pull(column, true, round % 3 == 2, column > 0);
        }
        for column in (0..count).rev() {
            draft.pull(column, round % 3 == 2, true, column > 0);
        }
        let settled = draft.columns.clone();
        for _ in 0..3 {
            let mut moved = false;
            for column in (0..count).chain((0..count).rev()) {
                moved |= draft.pull(column, true, true, false);
            }
            // The next time would do the same.
            if !moved {
                break;
            }
        }
        let effort = draft.effort();
        if effort < best.0 {
            best = (effort, draft.columns.clone());
        }
        draft.set_all(settled);
    }
    draft.set_all(best.1);
    for _ in 0..3 {
        let mut moved = false;
        for column in (0..count).rev() {
            moved |= draft.straighten(column, false);
        }
        for column in 0..count {
            moved |= draft.straighten(column, true);
        }
        if !moved {
            break;
        }
    }
    draft
}

/// Gives the columns and the wires between them their places from left to right.
fn finish(draft: &Draft<'_>, shapes: &[Measured]) -> LogicPlaces {
    let mut places = LogicPlaces {
        shapes: shapes.to_vec(),
        parts: vec![[0.0; 2]; shapes.len()],
        wires: vec![Wire::default(); draft.logic.source.len()],
        ..LogicPlaces::default()
    };
    let mut x = 0.0;
    for (column, cells) in draft.columns.iter().enumerate() {
        let width = cells.iter().filter_map(|(cell, _)| match cell {
            Cell::Part(at) => Some(shapes[*at].size[0]),
            Cell::Lane(_) => None,
        });
        let empty = column > 0 && !cells.iter().any(|(cell, _)| matches!(cell, Cell::Part(_)));
        let right = x + width.fold(if empty { EMPTY } else { 0.0 }, f32::max);
        places.columns.push(x);
        // From where each line to the right starts.
        let mut starts = Vec::new();
        for &(cell, y) in cells {
            match cell {
                Cell::Part(at) => {
                    let end = shapes[at].size[0];
                    let input = draft.logic.parts[at].kind == LogicKind::Input;
                    let left = if input { right - end } else { x };
                    places.parts[at] = [left, y];
                    let own = &shapes[at];
                    let inward = own.inputs.iter().zip(&own.depths);
                    for (signal, (pin, depth)) in draft.logic.links[at].iter().zip(inward) {
                        let line = vec![[left, y + pin], [left + depth, y + pin]];
                        places.wires[*signal].lines.push(line);
                    }
                    draft.pins(cell, true, |signal, pin| {
                        starts.push((signal, y + pin, left + end));
                    });
                }
                Cell::Lane(signal) => {
                    places.wires[signal].lines.push(vec![[x, y], [right, y]]);
                }
            }
        }
        let (numbers, nets): (Vec<usize>, Vec<Net<'_>>) = draft.nets(column).unzip();
        for (signal, y, start) in starts {
            if numbers.binary_search(&signal).is_ok() && start < right {
                places.wires[signal]
                    .lines
                    .push(vec![[start, y], [right, y]]);
            }
        }
        let Routed { width, wires } = route(&nets);
        for (signal, wire) in numbers.into_iter().zip(wires) {
            let into = &mut places.wires[signal];
            let moved = |[from, y]: [f32; 2]| [from + right, y];
            let lines = wire.lines.into_iter();
            let lines = lines.map(|line| line.into_iter().map(moved).collect());
            into.lines.extend(lines);
            into.dots.extend(wire.dots.into_iter().map(moved));
        }
        x = right + width;
    }
    for wire in &mut places.wires {
        join(&mut wire.lines);
    }
    places
}

fn near(a: [f32; 2], b: [f32; 2]) -> bool {
    (a[0] - b[0]).abs() < 0.01 && (a[1] - b[1]).abs() < 0.01
}

/// Which lines begin or end in each of many strips from left to right, by their numbers.
struct Tips {
    left: f32,
    wide: f32,
    strips: Vec<Vec<([f32; 2], usize)>>,
}

impl Tips {
    fn new(lines: &[Vec<[f32; 2]>]) -> Tips {
        let across = || {
            lines
                .iter()
                .flat_map(|line| Tips::both(line))
                .map(|tip| tip[0])
        };
        let left = across().fold(f32::INFINITY, f32::min);
        let right = across().fold(f32::NEG_INFINITY, f32::max);
        let mut tips = Tips {
            left,
            wide: ((right - left) / lines.len().max(1) as f32).max(1.0),
            strips: vec![Vec::new(); lines.len() + 1],
        };
        for (number, line) in lines.iter().enumerate() {
            tips.add(line, number);
        }
        tips
    }

    fn both(line: &[[f32; 2]]) -> [[f32; 2]; 2] {
        [line[0], line[line.len() - 1]]
    }

    fn strip(&self, x: f32) -> usize {
        (((x - self.left) / self.wide) as usize).min(self.strips.len() - 1)
    }

    fn add(&mut self, line: &[[f32; 2]], number: usize) {
        for tip in Tips::both(line) {
            let strip = self.strip(tip[0]);
            self.strips[strip].push((tip, number));
        }
    }

    fn remove(&mut self, line: &[[f32; 2]], number: usize) {
        for tip in Tips::both(line) {
            let strip = self.strip(tip[0]);
            self.strips[strip].retain(|(_, other)| *other != number);
        }
    }

    /// The only line but `own` with a tip at a place; `None` if there are none or several.
    fn only(&self, at: [f32; 2], own: usize) -> Option<usize> {
        // What is near may lie in the next strip. The steps are wider than `near`, for the rounding.
        let strips = self.strip(at[0] - 0.02)..=self.strip(at[0] + 0.02);
        let tips = self.strips[strips].iter().flatten();
        let mut met = tips.filter(|(tip, number)| *number != own && near(*tip, at));
        let (_, first) = *met.next()?;
        met.all(|(_, number)| *number == first).then_some(first)
    }
}

/// Joins lines that only continue each other.
fn join(lines: &mut Vec<Vec<[f32; 2]>>) {
    lines.retain(|line| line.windows(2).any(|w| !near(w[0], w[1])));
    let mut tips = Tips::new(lines);
    let mut at = 0;
    while at < lines.len() {
        let end = lines[at][lines[at].len() - 1];
        let Some(other) = tips.only(end, at) else {
            at += 1;
            continue;
        };
        let last = lines.len() - 1;
        tips.remove(&lines[at], at);
        tips.remove(&lines[other], other);
        let mut rest = lines.swap_remove(other);
        // The last line has the number of the other one now.
        if let Some(moved) = lines.get(other) {
            tips.remove(moved, last);
            if at != last {
                tips.add(moved, other);
            }
        }
        at = if at == last { other } else { at };
        if !near(rest[0], end) {
            rest.reverse();
        }
        lines[at].extend(rest.into_iter().skip(1));
        tips.add(&lines[at], at);
    }
    for line in lines {
        let mut at = 1;
        while at + 1 < line.len() {
            let [a, b, c] = [line[at - 1], line[at], line[at + 1]];
            let flat =
                |axis: usize| (a[axis] - b[axis]).abs() < 0.01 && (b[axis] - c[axis]).abs() < 0.01;
            if flat(0) || flat(1) {
                line.remove(at);
            } else {
                at += 1;
            }
        }
    }
}
