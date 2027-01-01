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

struct Draft<'a> {
    logic: &'a Logic,
    shapes: &'a [Measured],
    /// The cells of each column with their middle lines, from top to bottom.
    columns: Vec<Vec<(Cell, f32)>>,
}

impl Draft<'_> {
    /// The pins of a cell towards the right or the left: the signal and the distance from the middle.
    fn pins(&self, cell: Cell, right: bool) -> Vec<(usize, f32)> {
        match cell {
            Cell::Lane(signal) => vec![(signal, 0.0)],
            Cell::Part(at) if right => {
                let first = self.logic.first[at];
                let outputs = self.shapes[at].outputs.iter().enumerate();
                outputs.map(|(pin, y)| (first + pin, *y)).collect()
            }
            Cell::Part(at) => {
                let inputs = self.logic.links[at].iter().copied();
                inputs.zip(self.shapes[at].inputs.iter().copied()).collect()
            }
        }
    }

    /// The signals between a column and the next one, by number.
    fn nets(&self, channel: usize) -> Vec<Option<Net>> {
        let mut nets: Vec<Option<Net>> = vec![None; self.logic.source.len()];
        for (column, right) in [(channel, true), (channel + 1, false)] {
            for &(cell, y) in self.columns.get(column).into_iter().flatten() {
                for (signal, offset) in self.pins(cell, right) {
                    let net = nets[signal].get_or_insert_with(Net::default);
                    let ends = if right { &mut net.left } else { &mut net.right };
                    ends.push(y + offset);
                }
            }
        }
        for net in &mut nets {
            net.take_if(|net| net.left.len() + net.right.len() < 2);
        }
        nets
    }

    /// Where the pins of a cell would like its middle line to be, looking at one channel beside it.
    fn wishes(&self, (cell, y): (Cell, f32), right: bool, nets: &[Option<Net>]) -> Vec<f32> {
        let mut wishes = Vec::new();
        for (signal, offset) in self.pins(cell, right) {
            let Some(net) = &nets[signal] else { continue };
            let (own, other) = if right {
                (&net.left, &net.right)
            } else {
                (&net.right, &net.left)
            };
            let ends: Vec<f32> = if other.is_empty() {
                let same = |end: &&f32| (**end - y - offset).abs() > 0.1;
                own.iter().filter(same).copied().collect()
            } else {
                other.clone()
            };
            if !ends.is_empty() {
                wishes.push(ends.iter().sum::<f32>() / ends.len() as f32 - offset);
            }
        }
        wishes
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
    /// their order.
    fn pull(&mut self, column: usize, left: bool, right: bool, sort: bool) {
        let before = column.checked_sub(1).filter(|_| left);
        let before = before.map(|channel| self.nets(channel));
        let after = right.then(|| self.nets(column));
        let mut cells: Vec<(Cell, f32, f32)> = self.columns[column]
            .iter()
            .map(|&(cell, y)| {
                let mut wishes = Vec::new();
                for (nets, right) in [(&before, false), (&after, true)] {
                    if let Some(nets) = nets {
                        wishes.extend(self.wishes((cell, y), right, nets));
                    }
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
        self.columns[column] = self.spread(&cells);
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
    fn straighten(&mut self, column: usize, follow: bool) {
        let before = column.checked_sub(1).map(|channel| self.nets(channel));
        let after = Some(self.nets(column));
        for at in 0..self.columns[column].len() {
            let (cell, y) = self.columns[column][at];
            // Every end that a pin of the cell could be level with, as a place of its middle line.
            let mut goals: Vec<(f32, usize)> = Vec::new();
            for (nets, right) in [(&before, false), (&after, true)] {
                let Some(nets) = nets else { continue };
                for (signal, offset) in self.pins(cell, right) {
                    let Some(net) = &nets[signal] else { continue };
                    let ends = if right { &net.right } else { &net.left };
                    let weight = if follow && !right { 2 } else { 1 };
                    goals.extend(ends.iter().map(|end| (end - offset, weight)));
                }
            }
            let cells = &self.columns[column];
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
                self.columns[column][at].1 = place;
            }
        }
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
        let nets = channels.map(|c| self.nets(c).into_iter().flatten().collect::<Vec<_>>());
        nets.map(|nets| {
            let length: f32 = nets.iter().map(|net| net.span()[1] - net.span()[0]).sum();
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
        columns,
    };
    for column in 0..count {
        let cells: Vec<_> = draft.columns[column]
            .iter()
            .map(|&(cell, _)| (cell, 0.0, 1.0))
            .collect();
        draft.columns[column] = draft.spread(&cells);
    }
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
    for (column, cells) in draft.columns.iter_mut().enumerate() {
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
        let mut settled = draft.columns.clone();
        std::mem::swap(&mut draft.columns, &mut settled);
        for _ in 0..3 {
            for column in (0..count).chain((0..count).rev()) {
                draft.pull(column, true, true, false);
            }
        }
        let effort = draft.effort();
        if effort < best.0 {
            best = (effort, draft.columns.clone());
        }
        draft.columns = settled;
    }
    draft.columns = best.1;
    for _ in 0..3 {
        (0..count)
            .rev()
            .for_each(|column| draft.straighten(column, false));
        (0..count).for_each(|column| draft.straighten(column, true));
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
                    let pins = draft.pins(cell, true).into_iter();
                    starts.extend(pins.map(|(signal, pin)| (signal, y + pin, left + end)));
                }
                Cell::Lane(signal) => {
                    places.wires[signal].lines.push(vec![[x, y], [right, y]]);
                }
            }
        }
        let nets = draft.nets(column);
        for (signal, y, start) in starts {
            if nets[signal].is_some() && start < right {
                places.wires[signal]
                    .lines
                    .push(vec![[start, y], [right, y]]);
            }
        }
        let numbers: Vec<usize> = (0..nets.len()).filter(|at| nets[*at].is_some()).collect();
        let nets: Vec<Net> = nets.into_iter().flatten().collect();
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

/// Joins lines that only continue each other.
fn join(lines: &mut Vec<Vec<[f32; 2]>>) {
    let near = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).abs() < 0.01 && (a[1] - b[1]).abs() < 0.01;
    lines.retain(|line| line.windows(2).any(|w| !near(w[0], w[1])));
    let mut at = 0;
    while at < lines.len() {
        let end = lines[at][lines[at].len() - 1];
        let touching: Vec<usize> = (0..lines.len())
            .filter(|other| {
                *other != at
                    && (near(lines[*other][0], end)
                        || near(lines[*other][lines[*other].len() - 1], end))
            })
            .collect();
        let &[other] = &touching[..] else {
            at += 1;
            continue;
        };
        let mut rest = lines[other].clone();
        if !near(rest[0], end) {
            rest.reverse();
        }
        lines[at].extend(rest.into_iter().skip(1));
        lines.swap_remove(other);
        at = if at == lines.len() { other } else { at };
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
