//! Moves a part of a circuit in its text (`drag-parts`). What was connected stays connected: a wire that
//! ends at the part follows it with right angles, and where more things meet, a new wire goes there.

use std::collections::BTreeSet;
use std::ops::Range;

use super::nets::between;
use super::{Circuit, CircuitPart, GridPoint, Stand};
use crate::model::base::Id;
use crate::model::drawing::notation::{Kind, Word};
use crate::model::drawing::parts::{as_one, readable};

/// How bad it is that a wire touches what it does not belong to, for each step that it runs along
/// something else, and for each bend. A step of its length counts 1.
const TOUCH: i64 = 100_000;
const ALONG: i64 = 200;
const BEND: i64 = 4;
/// How far beyond its ends a wire may go to get around something.
const ASIDE: i32 = 3;
/// The most places for the middle of a wire that are tried.
const TRIES: i32 = 60;
/// So many points at the moved end of a wire can change; the others stay as they are written.
const HEAD: usize = 6;

/// A wire of the text.
struct Wire {
    /// The bytes from its first to its last number.
    at: Range<usize>,
    points: Vec<GridPoint>,
    changed: bool,
}

/// The number that stands here and the one behind its comma.
fn point(words: &[Word]) -> Option<GridPoint> {
    let read = |word: &Word| word.text.parse::<f64>().ok().map(|v| v as i32);
    let [x, comma, y, ..] = words else {
        return None;
    };
    comma.is(",").then_some(())?;
    Some([read(x)?, read(y)?])
}

fn wire(words: &[Word]) -> Option<Wire> {
    let points: Option<Vec<_>> = words.get(1..)?.chunks(4).map(point).collect();
    Some(Wire {
        at: words.get(1)?.at.start..words.last()?.at.end,
        points: points?,
        changed: false,
    })
}

fn said(points: &[GridPoint]) -> String {
    let points = points.iter().map(|[x, y]| format!("{x}, {y}"));
    points.collect::<Vec<_>>().join(" -> ")
}

fn plus([x, y]: GridPoint, [dx, dy]: GridPoint) -> GridPoint {
    [x.saturating_add(dx), y.saturating_add(dy)]
}

/// Whether a line goes through a point, or begins or ends there.
fn meets(line: &[GridPoint], at: GridPoint) -> bool {
    let inside = |pair: &[GridPoint]| between(at, pair[0], pair[1]);
    line.contains(&at) || line.windows(2).any(inside)
}

/// How many steps two lines share that run along the grid.
fn shared(a: [GridPoint; 2], b: [GridPoint; 2]) -> i64 {
    let side = |i: usize| {
        let level = a[0][i] == a[1][i] && b[0][i] == b[1][i] && a[0][i] == b[0][i];
        let ends = |line: [GridPoint; 2]| {
            let (one, two) = (line[0][1 - i], line[1][1 - i]);
            (one.min(two), one.max(two))
        };
        let (a, b) = (ends(a), ends(b));
        let long = a.1.min(b.1) - a.0.max(b.0);
        if level { i64::from(long.max(0)) } else { 0 }
    };
    side(0).max(side(1))
}

/// The lines through the body of a part, from each end to its middle.
fn body(part: &CircuitPart) -> Vec<[GridPoint; 2]> {
    match part.shape {
        Stand::Between(_, from, to) => vec![[from, to]],
        Stand::At(_, at, _) => part.terminals().into_iter().map(|end| [end, at]).collect(),
    }
}

/// What a wire should not touch: ends of others, and lines that it would run along.
struct Others {
    ends: Vec<GridPoint>,
    /// The ends without those of the part that moved.
    joined: Vec<GridPoint>,
    lines: Vec<[GridPoint; 2]>,
}

impl Others {
    /// Lets a wire touch these places.
    fn allow(&mut self, own: &BTreeSet<GridPoint>) {
        self.ends.retain(|at| !own.contains(at));
    }

    /// How bad a wire is.
    fn cost(&self, path: &[GridPoint]) -> i64 {
        let touched = self.ends.iter().filter(|at| meets(path, **at));
        let touched = touched.count() as i64;
        let pairs = || path.windows(2).map(|pair| [pair[0], pair[1]]);
        let along: i64 = pairs()
            .map(|pair| {
                self.lines
                    .iter()
                    .map(|line| shared(pair, *line))
                    .sum::<i64>()
            })
            .sum();
        let long: i64 = pairs()
            .map(|[a, b]| i64::from((a[0] - b[0]).abs()) + i64::from((a[1] - b[1]).abs()))
            .sum();
        touched * TOUCH + along * ALONG + long + BEND * path.len() as i64
    }
}

/// The ways with right angles between two points: with one bend, and with two.
fn ways([ax, ay]: GridPoint, [bx, by]: GridPoint) -> Vec<Vec<GridPoint>> {
    let (from, to) = ([ax, ay], [bx, by]);
    let mut out = Vec::new();
    if ax == bx || ay == by {
        out.push(vec![from, to]);
    }
    out.push(vec![from, [bx, ay], to]);
    out.push(vec![from, [ax, by], to]);
    let places = |a: i32, b: i32| {
        let (low, high) = (a.min(b) - ASIDE, a.max(b) + ASIDE);
        low..=high.min(low + TRIES)
    };
    out.extend(places(ax, bx).map(|x| vec![from, [x, ay], [x, by], to]));
    out.extend(places(ay, by).map(|y| vec![from, [ax, y], [bx, y], to]));
    out
}

/// A line without points that say nothing: those that are there twice, and those on a straight line,
/// except where something else joins.
fn simple(points: impl IntoIterator<Item = GridPoint>, joined: &[GridPoint]) -> Vec<GridPoint> {
    let mut out: Vec<GridPoint> = Vec::new();
    for at in points {
        out.push(at);
        while let [.., a, b, c] = out.as_slice() {
            let level = |i: usize| a[i] == b[i] && b[i] == c[i];
            let flat = level(0) || level(1);
            // A way there and back is only needed where something joins it.
            let on = |at: GridPoint, line: [GridPoint; 2]| meets(&line, at);
            let lost = |at: &GridPoint| {
                let before = on(*at, [*a, *b]) || on(*at, [*b, *c]);
                before && !on(*at, [*a, *c])
            };
            if a == b || b == c || (flat && !joined.iter().any(lost)) {
                let last = out.len() - 2;
                out.remove(last);
            } else {
                break;
            }
        }
    }
    out.dedup();
    out
}

impl Circuit {
    /// The change of a text that moves the part `id` by steps of the grid, after the user dragged it: the
    /// bytes to replace, and by what. Wires that end at the part follow it. Where the part joins something
    /// else, such as another part or two wires, a new wire leads from there to it. `None` if there is no
    /// such part, or if it or a wire would stand outside of the grid.
    pub fn moved(text: &str, id: &Id, by: [f32; 2]) -> Option<(Range<usize>, String)> {
        let circuit = Circuit::parse(text).ok()?;
        let by = by.map(|v| v.round() as i32);
        let part = circuit.part(id).filter(|_| by != [0; 2])?;
        let far = super::FARTHEST_GRID_POINT;
        let inside = |v: &i32| (-far..=far).contains(v);
        let mut moved = part.clone();
        match &mut moved.shape {
            Stand::Between(_, from, to) => (*from, *to) = (plus(*from, by), plus(*to, by)),
            Stand::At(_, at, _) => *at = plus(*at, by),
        }
        moved
            .terminals()
            .iter()
            .flatten()
            .all(inside)
            .then_some(())?;

        let (mut wires, mut changes) = (Vec::new(), Vec::new());
        // Where a new wire can stand: below the last one, or below everything.
        let mut below = 0;
        for words in readable(text) {
            if words[0].is("wire") {
                below = words.last()?.at.end;
                wires.push(wire(&words)?);
            } else if words[0].name() == Some(id.as_str()) && !words[0].is("symbols") {
                let coordinates = |pair: &[Word]| pair[0].kind == Kind::Plain && pair[1].is(",");
                let first = 2 + words.get(2..)?.windows(2).position(coordinates)?;
                let (last, points) = match moved.shape {
                    Stand::Between(_, from, to) => (first + 6, vec![from, to]),
                    Stand::At(_, at, _) => (first + 2, vec![at]),
                };
                let at = words[first].at.start..words.get(last)?.at.end;
                changes.push((at, said(&points)));
            }
        }
        if below == 0 {
            below = text.trim_end().len();
        }
        let below = text[below..].find('\n').map_or(text.len(), |at| below + at);

        let added = rewired(&circuit, [part, &moved], &mut wires)?;
        for wire in wires.iter().filter(|wire| wire.changed) {
            if wire.points.len() > 1 {
                changes.push((wire.at.clone(), said(&wire.points)));
            } else {
                // The part came to where the wire begins.
                let from = text[..wire.at.start].rfind('\n').unwrap_or(0);
                let end = text[wire.at.end..].find('\n');
                let end = end.map_or(text.len(), |at| wire.at.end + at);
                changes.push((from..end, String::new()));
            }
        }
        if !added.is_empty() {
            let lines = added.iter().map(|wire| format!("\nwire {}", said(wire)));
            changes.push((below..below, lines.collect()));
        }
        let change = as_one(text, changes)?;
        // With the new points there may be too many.
        let mut next = text.to_owned();
        next.replace_range(change.0.clone(), &change.1);
        Circuit::parse(&next).ok().map(|_| change)
    }
}

/// Leads the wires at the old ends of a part to its new ones, and gives the new wires that it takes.
/// `None` if one of them would leave the grid.
fn rewired(
    circuit: &Circuit,
    [part, moved]: [&CircuitPart; 2],
    wires: &mut [Wire],
) -> Option<Vec<Vec<GridPoint>>> {
    let far = super::FARTHEST_GRID_POINT;
    let inside = |v: &i32| (-far..=far).contains(v);
    let all = circuit.parts.iter().filter(|other| other.id != part.id);
    let terminals: Vec<_> = all.clone().flat_map(CircuitPart::terminals).collect();
    let bodies: Vec<_> = all.chain([moved]).flat_map(body).collect();
    let mut added = Vec::new();
    for (from, to) in part.terminals().into_iter().zip(moved.terminals()) {
        let ends =
            |wire: &Wire| [wire.points.first(), wire.points.last()].map(|p| p == Some(&from));
        let here: Vec<_> = (0..wires.len())
            .filter(|w| meets(&wires[*w].points, from))
            .collect();
        let parts = terminals.iter().filter(|at| **at == from).count();
        if here.is_empty() && parts == 0 {
            continue;
        }
        // Everything that a new way should keep away from, but for the wire that is changed.
        let others = |without: Option<usize>| {
            let wires = wires
                .iter()
                .enumerate()
                .filter(|(at, _)| Some(*at) != without);
            let lines = wires.map(|(_, wire)| wire.points.as_slice());
            let lines = lines.chain(added.iter().map(Vec::as_slice));
            let mut others = Others {
                ends: moved.terminals(),
                joined: terminals.clone(),
                lines: bodies.clone(),
            };
            for line in lines {
                others.joined.extend(line.first());
                others.joined.extend(line.last());
                others
                    .lines
                    .extend(line.windows(2).map(|pair| [pair[0], pair[1]]));
            }
            others.ends.extend(&others.joined);
            others
        };
        let follows = match here.as_slice() {
            [one] if parts == 0 && ends(&wires[*one]) != [false; 2] => {
                let others = others(Some(*one));
                let mut points = wires[*one].points.clone();
                let last = ends(&wires[*one])[1];
                if last {
                    points.reverse();
                }
                followed(&points, to, others).map(|mut points| {
                    if last {
                        points.reverse();
                    }
                    (*one, points)
                })
            }
            _ => None,
        };
        if let Some((at, points)) = follows {
            wires[at].points = points;
            wires[at].changed = true;
            continue;
        }
        if here.iter().any(|w| meets(&wires[*w].points, to)) {
            // It only went along its wire.
            continue;
        }
        let mut others = others(None);
        others.allow(&BTreeSet::from([from, to]));
        let best = ways(from, to).into_iter().map(|way| simple(way, &[]));
        let best = best.filter(|way| way.iter().flatten().all(inside));
        added.push(best.min_by_key(|way| others.cost(way))?);
    }
    Some(added)
}

/// A wire whose first end goes to another place. `None` if something joins its first piece, which
/// has to stay then.
fn followed(points: &[GridPoint], to: GridPoint, mut others: Others) -> Option<Vec<GridPoint>> {
    let [from, next, ..] = points else {
        return None;
    };
    if others.joined.iter().any(|at| between(*at, *from, *next)) {
        return None;
    }
    let (head, rest) = points.split_at(points.len().min(HEAD));
    let whole = |mut head: Vec<GridPoint>| {
        head.extend(rest);
        head
    };
    let straight = from[0] == next[0] || from[1] == next[1];
    if !straight {
        // A slanting wire stays one.
        let points = [to].into_iter().chain(head[1..].iter().copied());
        return Some(whole(simple(points, &others.joined)));
    }
    // What the wire touches already is its own.
    let own = others.joined.iter().copied();
    let own = own.filter(|at| meets(&points[1..], *at));
    let own: BTreeSet<_> = own.chain([to]).collect();
    let free = |at: usize| {
        let piece = &points[at..=at + 1];
        !others.joined.contains(&piece[0]) && !own.iter().any(|p| between(*p, piece[0], piece[1]))
    };
    // To the first bend, or past it to the next one.
    let mut goals = vec![1];
    if points.len() > 2 && free(1) {
        goals.push(2);
    }
    others.allow(&own);
    let all = goals.into_iter().flat_map(|goal| {
        let (joined, after) = (&others.joined, &head[goal + 1..]);
        let ways = ways(to, head[goal]).into_iter();
        ways.map(move |way| simple(way.iter().chain(after).copied(), joined))
    });
    all.min_by_key(|path| others.cost(path)).map(whole)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(text: &str, id: &str, by: [f32; 2]) -> String {
        let (range, with) = Circuit::moved(text, &Id::new(id), by).unwrap();
        let mut text = text.to_owned();
        text.replace_range(range, &with);
        text
    }

    /// Which parts are connected with which.
    fn nets(text: &str) -> Vec<Vec<String>> {
        let circuit = Circuit::parse(text).unwrap();
        let parts = circuit.parts().iter();
        let joined = parts.map(|part| circuit.connected(part.id()));
        let named = joined.map(|ids| ids.iter().map(|id| id.as_str().to_owned()).collect());
        named.collect()
    }

    const LOOP: &str = "U1 battery 0, 0 -> 0, 4 value \"9 V\" # source
H1 lamp 6, 0 -> 6, 4
wire 0, 0 -> 6, 0
wire 0, 4 -> 6, 4
";

    #[test]
    fn wires_follow_a_part() {
        let moved = after(LOOP, "H1", [2.0, 0.0]);
        assert_eq!(
            moved,
            "U1 battery 0, 0 -> 0, 4 value \"9 V\" # source
H1 lamp 8, 0 -> 8, 4
wire 0, 0 -> 8, 0
wire 0, 4 -> 8, 4
"
        );
        let down = after(LOOP, "H1", [0.0, 2.0]);
        assert_eq!(nets(&down), nets(LOOP), "{down}");
        // And back again, without a trace.
        assert_eq!(after(&moved, "H1", [-2.0, 0.0]), LOOP);
        assert_eq!(after(&down, "H1", [0.0, -2.0]), LOOP);
    }

    #[test]
    fn where_more_things_meet_a_wire_is_added() {
        let text = "R1 resistor 0, 0 -> 4, 0\nR2 resistor 4, 0 -> 8, 0\ng ground at 4, 0";
        let moved = after(text, "g", [0.0, 2.0]);
        assert_eq!(
            moved,
            "R1 resistor 0, 0 -> 4, 0\nR2 resistor 4, 0 -> 8, 0\ng ground at 4, 2\nwire 4, 0 -> 4, 2"
        );
        assert_eq!(nets(&moved), nets(text));
        // The next time that wire follows, and at its first place it goes.
        let aside = after(&moved, "g", [2.0, 1.0]);
        assert_eq!(nets(&aside), nets(text), "{aside}");
        assert_eq!(aside.matches("wire").count(), 1);
        let back = after(&moved, "g", [0.0, -2.0]);
        assert_eq!(back.trim_end(), text);
    }

    #[test]
    fn what_joins_in_the_middle_of_a_wire_stays_joined() {
        let text = "A terminal at 0, 0\nB terminal at 8, 0\nC terminal at 4, 3\nwire 0, 0 -> 8, 0\nwire 4, 3 -> 4, 0\n";
        for (id, by) in [("B", [0.0, 2.0]), ("A", [-1.0, -3.0]), ("C", [1.0, 1.0])] {
            let moved = after(text, id, by);
            assert_eq!(nets(&moved), nets(text), "{moved}");
        }
    }

    #[test]
    fn a_part_moves_without_wires_and_not_out_of_the_grid() {
        let text = "\"wire\" terminal at -3, 4 \"2, 3\"\nsymbols us";
        let id = Id::new("wire");
        let (range, by) = Circuit::moved(text, &id, [1.0, -1.0]).unwrap();
        assert_eq!((&text[range], by.as_str()), ("-3, 4", "-2, 3"));
        assert_eq!(Circuit::moved(text, &id, [0.0, 2_000.0]), None);
        assert_eq!(Circuit::moved(text, &Id::new("x"), [1.0, 0.0]), None);
        assert_eq!(Circuit::moved(text, &id, [0.2, f32::NAN]), None);
    }

    /// Parts with wires on all sides, drawn close to each other.
    const DENSE: &str = "U1 battery 0, 0 -> 0, 5
S1 switch 0, 0 -> 4, 0
R1 resistor 4, 0 -> 9, 0
C1 capacitor 9, 0 -> 9, 5
H1 led 14, 0 -> 14, 5
R2 resistor 14, 0 -> 19, 0
M1 motor 19, 0 -> 19, 5
g ground at 9, 5
Q2 npn at 16, 9
T terminal at 11, 7
wire 9, 0 -> 14, 0
wire 0, 5 -> 19, 5
wire 16, 7 -> 16, 5
wire 15, 9 -> 11, 9 -> 11, 7
wire 16, 11 -> 21, 7
";

    /// `DRP-020`: two parts that were connected still are, wherever one of them goes.
    #[test]
    fn what_is_connected_stays_connected() {
        let joined = |text: &str| -> Vec<(String, String)> {
            let all = nets(text)
                .into_iter()
                .zip(Circuit::parse(text).unwrap().parts().to_vec());
            let pairs = all.flat_map(|(ids, part)| {
                let own = part.id().as_str().to_owned();
                ids.into_iter().map(move |id| (own.clone(), id))
            });
            pairs.collect()
        };
        let before = joined(DENSE);
        let (mut all, mut alone) = (0, 0);
        for id in ["U1", "S1", "R1", "C1", "H1", "R2", "M1", "g", "Q2", "T"] {
            for x in -6..=6 {
                for y in -6..=6 {
                    if (x, y) == (0, 0) {
                        continue;
                    }
                    let moved = after(DENSE, id, [x as f32, y as f32]);
                    let now = joined(&moved);
                    let lost = before.iter().find(|pair| !now.contains(pair));
                    assert_eq!(lost, None, "{id} {x} {y}:\n{moved}");
                    all += 1;
                    alone += usize::from(now.len() == before.len());
                }
            }
        }
        // Where a part lands on others, it is connected with them.
        assert!(alone * 10 > all * 7, "{alone} of {all}");
    }

    #[test]
    fn a_way_beyond_every_number_gives_nothing() {
        let text = "R0 resistor 5, 5 -> 5, 9\n";
        for by in [3e9, -3e9, f32::INFINITY] {
            assert_eq!(Circuit::moved(text, &Id::new("R0"), [by, by]), None);
        }
    }
}
