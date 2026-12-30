//! Places for the atoms of a molecule that says only what is bound to what: rings as polygons,
//! chains in zigzag, and the whole lying down.

use std::collections::BTreeMap;
use std::f32::consts::{PI, TAU};

use super::place::{Point, far, heading, middle, minus, plus, system, toward};
use super::settle::{beyond, mirror, untangle};
use super::smiles::ring_bonds;
use super::stereo;
use super::structure::{Atom, Bond, Order, Structure, Turn};

/// The room between molecules that stand beside each other, in lengths of a bond.
const APART: f32 = 1.6;
const SIXTH: f32 = PI / 3.0;

/// Atoms whose rings hang together, with places around an own origin.
type System = BTreeMap<usize, Point>;

struct Desk<'a> {
    made: &'a Structure,
    around: Vec<Vec<usize>>,
    systems: Vec<System>,
    /// The system of each atom in a ring.
    member: Vec<Option<usize>>,
    places: Vec<Option<Point>>,
    /// How many atoms lie behind each atom, seen from where it was reached.
    order: Vec<usize>,
}

/// Gives every atom its place and draws the wedges.
pub(super) fn arrange(made: &mut Structure) {
    let mut in_ring = vec![false; made.bonds.len()];
    for bond in made.rings.iter().flat_map(|r| ring_bonds(r, &made.bonds)) {
        in_ring[bond] = true;
    }
    show_hydrogen(made, &mut in_ring);
    let around = made.around();
    let (systems, member) = systems(made, &in_ring);
    let mut desk = Desk {
        made,
        around,
        systems,
        member,
        places: vec![None; made.atoms.len()],
        order: Vec::new(),
    };
    let mut parts: Vec<Vec<usize>> = Vec::new();
    for atom in 0..made.atoms.len() {
        if desk.places[atom].is_none() {
            let root = desk.root(atom);
            desk.order.clear();
            desk.spread(root);
            parts.push(std::mem::take(&mut desk.order));
        }
    }
    let around = std::mem::take(&mut desk.around);
    let mut places: Vec<Point> = desk.places.iter().map(|p| p.unwrap_or_default()).collect();
    let mut unshown = 0;
    for sides in &made.sides {
        let [a, b] = made.bonds[sides.bond].ends;
        let [p, q] = sides.outer.map(|o| places[o]);
        let side = |at: Point| {
            let [dx, dy] = minus(places[b], places[a]);
            let [x, y] = minus(at, places[a]);
            dx * y - dy * x > 0.0
        };
        if (side(p) == side(q)) == sides.same {
            continue;
        }
        if in_ring[sides.bond] {
            // Turning it over would tear the ring.
            unshown += 1;
        } else {
            let part = beyond(a, b, &made.bonds, &around);
            mirror(&mut places, &part, a, b);
        }
    }
    // Each molecule by itself, as they stand on each other until now.
    let mut left = 0.0;
    for part in &parts {
        let number: BTreeMap<usize, usize> =
            part.iter().enumerate().map(|(i, a)| (*a, i)).collect();
        let mut own: Vec<Point> = part.iter().map(|a| places[*a]).collect();
        let own_bonds = made.bonds.iter().zip(&in_ring);
        let (bonds, rings): (Vec<_>, Vec<bool>) = own_bonds
            .filter(|(b, _)| number.contains_key(&b.ends[0]))
            .map(|(b, ring)| {
                let mut bond = b.clone();
                bond.ends = b.ends.map(|e| number[&e]);
                (bond, *ring)
            })
            .unzip();
        let mut near = vec![Vec::new(); part.len()];
        for (at, bond) in bonds.iter().enumerate() {
            near[bond.ends[0]].push(at);
            near[bond.ends[1]].push(at);
        }
        untangle(&mut own, &bonds, &near, &rings);
        lie_down(&mut own, &bonds);
        let low = own.iter().map(|p| p[0]).fold(f32::MAX, f32::min);
        let high = own.iter().map(|p| p[0]).fold(f32::MIN, f32::max);
        let centre = middle(own.iter().copied());
        for (atom, at) in part.iter().zip(own) {
            places[*atom] = [at[0] - low + left, at[1] - centre[1]];
        }
        left += high - low + APART;
    }
    for (atom, at) in made.atoms.iter_mut().zip(places) {
        atom.at = at;
    }
    made.unshown = unshown;
    stereo::wedges(made, &in_ring);
}

/// The rings that share an atom, together.
fn systems(made: &Structure, in_ring: &[bool]) -> (Vec<System>, Vec<Option<usize>>) {
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for ring in 0..made.rings.len() {
        let touches = |group: &Vec<usize>| {
            let mut all = group.iter().flat_map(|r| &made.rings[*r]);
            all.any(|a| made.rings[ring].contains(a))
        };
        let (near, mut rest): (Vec<_>, Vec<_>) = groups.into_iter().partition(touches);
        let mut whole: Vec<usize> = near.into_iter().flatten().collect();
        whole.push(ring);
        rest.push(whole);
        groups = rest;
    }
    let mut member = vec![None; made.atoms.len()];
    let placed = groups.iter().enumerate().map(|(number, group)| {
        let rings: Vec<&Vec<usize>> = group.iter().map(|r| &made.rings[*r]).collect();
        for atom in rings.iter().flat_map(|r| r.iter()) {
            member[*atom] = Some(number);
        }
        let own = |a: &usize| rings.iter().any(|r| r.contains(a));
        let links = made.bonds.iter().zip(in_ring);
        let links = links.filter(|(b, ring)| **ring && b.ends.iter().all(own));
        system(&rings, &links.map(|(b, _)| b.ends).collect::<Vec<_>>())
    });
    let placed = placed.collect();
    (placed, member)
}

impl Desk<'_> {
    fn neighbors(&self, atom: usize) -> Vec<usize> {
        let bonds = self.around[atom].iter();
        bonds.map(|b| self.made.bonds[*b].other(atom)).collect()
    }

    /// The atom farthest from another one along the bonds.
    fn farthest(&self, from: usize) -> usize {
        let mut seen = vec![false; self.around.len()];
        seen[from] = true;
        let mut layer = vec![from];
        loop {
            let mut next = Vec::new();
            for at in &layer {
                for to in self.neighbors(*at) {
                    if !seen[to] {
                        seen[to] = true;
                        next.push(to);
                    }
                }
            }
            if next.is_empty() {
                return layer.iter().copied().min().unwrap_or(from);
            }
            layer = next;
        }
    }

    /// Where a molecule begins: in its largest system of rings, or at the end of its longest chain.
    fn root(&self, atom: usize) -> usize {
        let mut seen = vec![false; self.around.len()];
        seen[atom] = true;
        let mut open = vec![atom];
        let mut best: Option<usize> = None;
        while let Some(at) = open.pop() {
            let size = |a: usize| self.member[a].map_or(0, |s| self.systems[s].len());
            if size(at) > best.map_or(0, size) {
                best = Some(at);
            }
            for to in self.neighbors(at) {
                if !seen[to] {
                    seen[to] = true;
                    open.push(to);
                }
            }
        }
        best.unwrap_or_else(|| self.farthest(atom))
    }

    fn put(&mut self, atom: usize, at: Point) {
        self.places[atom] = Some(at);
        self.order.push(atom);
    }

    fn spread(&mut self, root: usize) {
        let mut open = Vec::new();
        if let Some(system) = self.member[root] {
            let places = self.systems[system].clone();
            open.extend(places.keys().copied());
            for (atom, at) in places {
                self.put(atom, at);
            }
        } else {
            self.put(root, [0.0; 2]);
            open.push(root);
        }
        let mut next = 0;
        while next < open.len() {
            let at = open[next];
            next += 1;
            let mut children = self.neighbors(at);
            children.retain(|n| self.places[*n].is_none());
            // The largest part first: it goes on where there is the most room.
            children.sort_by_key(|n| std::cmp::Reverse(self.weight(at, *n)));
            let ways = self.ways(at, children.len());
            for (child, way) in children.into_iter().zip(ways) {
                self.attach(at, child, way, &mut open);
            }
        }
    }

    /// The number of atoms behind a neighbor.
    fn weight(&self, from: usize, to: usize) -> usize {
        let part = beyond(from, to, &self.made.bonds, &self.around);
        part.iter().filter(|p| **p).count()
    }

    fn straight(&self, atom: usize) -> bool {
        let orders = self.around[atom].iter().map(|b| self.made.bonds[*b].order);
        let mut doubles = 0;
        for order in orders {
            match order {
                Order::Triple | Order::Quadruple => return true,
                Order::Double => doubles += 1,
                _ => {}
            }
        }
        doubles > 1
    }

    /// The directions of the bonds that an atom still needs, the best one first.
    fn ways(&self, atom: usize, count: usize) -> Vec<f32> {
        let Some(own) = self.places[atom].filter(|_| count > 0) else {
            return Vec::new();
        };
        let near = self.neighbors(atom);
        let mut taken: Vec<f32> = near
            .iter()
            .filter_map(|n| self.places[*n])
            .map(|p| heading(own, p))
            .collect();
        taken.sort_by(f32::total_cmp);
        let mut ways: Vec<f32> = match taken.as_slice() {
            [] => match count {
                1 => vec![PI / 6.0],
                2 if self.straight(atom) => vec![0.0, PI],
                2 => vec![PI / 6.0, 5.0 * PI / 6.0],
                3 => vec![PI / 6.0, 5.0 * PI / 6.0, -PI / 2.0],
                _ => (0..count).map(|i| TAU * i as f32 / count as f32).collect(),
            },
            &[back] => match count {
                1 if self.straight(atom) => vec![back + PI],
                1 => vec![back + 2.0 * SIXTH, back - 2.0 * SIXTH],
                2 => vec![back + 2.0 * SIXTH, back - 2.0 * SIXTH],
                _ => {
                    let step = TAU / (count + 1) as f32;
                    let mut all: Vec<f32> = (1..=count).map(|i| back + step * i as f32).collect();
                    // Straight on comes first.
                    let off = |way: &f32| ((way - back - PI).abs() * 100.0) as i32;
                    all.sort_by_key(off);
                    return all;
                }
            },
            _ => return self.in_gap(&taken, count),
        };
        if taken.len() == 1 || count == 1 {
            let lone = |way: &f32| (self.lonely(plus(own, toward(*way)), atom) * 1000.0) as i64;
            ways.sort_by_key(lone);
        }
        ways.truncate(count);
        ways
    }

    /// Directions in the widest gap between the bonds that an atom has.
    fn in_gap(&self, taken: &[f32], count: usize) -> Vec<f32> {
        let gap = |i: usize| {
            let next = taken.get(i + 1).copied().unwrap_or(taken[0] + TAU);
            next - taken[i]
        };
        let widest = (0..taken.len()).max_by(|a, b| gap(*a).total_cmp(&gap(*b)));
        let widest = widest.unwrap_or(0);
        let room = gap(widest);
        let step = (room / (count + 1) as f32).min(SIXTH);
        let first = taken[widest] + room / 2.0 - step * (count - 1) as f32 / 2.0;
        (0..count).map(|i| first + step * i as f32).collect()
    }

    /// How near the atoms around a place are; less is better.
    fn lonely(&self, at: Point, from: usize) -> f32 {
        let others = self.places.iter().enumerate();
        let others = others.filter(|(a, _)| *a != from).filter_map(|(_, p)| *p);
        let near: f32 = others.map(|p| 1.0 / far(p, at).max(0.1).powi(2)).sum();
        // Where nothing decides, a chain goes to the right and stays level.
        near + 0.002 * at[1].abs() - 0.001 * at[0]
    }

    fn attach(&mut self, from: usize, child: usize, way: f32, open: &mut Vec<usize>) {
        let Some(own) = self.places[from] else {
            return;
        };
        let at = plus(own, toward(way));
        let Some(system) = self.member[child] else {
            self.put(child, at);
            open.push(child);
            return;
        };
        let local = self.systems[system].clone();
        let corner = local[&child];
        let ring = self.neighbors(child);
        let ring: Vec<f32> = {
            let inside = ring.iter().filter_map(|n| local.get(n));
            let mut all: Vec<f32> = inside.map(|p| heading(corner, *p)).collect();
            all.sort_by(f32::total_cmp);
            all
        };
        let outside = self.neighbors(child).len() - ring.len();
        let ways = self.in_gap(&ring, outside.max(1));
        // The bond comes from where the ring has room for it.
        let turn = way + PI - ways[0];
        let (sin, cos) = turn.sin_cos();
        for (atom, p) in local {
            let [x, y] = minus(p, corner);
            self.put(atom, plus(at, [x * cos - y * sin, x * sin + y * cos]));
            open.push(atom);
        }
    }
}

/// Turns a molecule so that most of its bonds have the usual directions, 30 degrees from the
/// horizontal or upright, and so that it is wide rather than high.
fn lie_down(places: &mut [Point], bonds: &[Bond]) {
    let turned = |[x, y]: Point, angle: f32| {
        let (sin, cos) = angle.sin_cos();
        [x * cos - y * sin, x * sin + y * cos]
    };
    let ways: Vec<f32> = bonds
        .iter()
        .map(|b| heading(places[b.ends[0]], places[b.ends[1]]))
        .collect();
    let cost = |angle: f32| {
        let usual = ways.iter().map(|way| {
            // The distance to 30, 90 and 150 degrees, then to 0, 60 and 120.
            let off = (way + angle - PI / 6.0).rem_euclid(SIXTH);
            let off = off.min(SIXTH - off);
            if off < 0.04 {
                1.0
            } else if off > PI / 6.0 - 0.04 {
                0.4
            } else {
                0.0
            }
        });
        let mut out = [f32::MAX, f32::MIN, f32::MAX, f32::MIN];
        for p in places.iter().map(|p| turned(*p, angle)) {
            out = [
                out[0].min(p[0]),
                out[1].max(p[0]),
                out[2].min(p[1]),
                out[3].max(p[1]),
            ];
        }
        let shape = (out[3] - out[2]) - 0.25 * (out[1] - out[0]);
        0.35 * shape - usual.sum::<f32>()
    };
    let mut angles: Vec<i32> = vec![0, 60, 120];
    // The angle that each bond asks for, in whole degrees.
    for way in &ways {
        let least = (30.0 - way.to_degrees()).round() as i32;
        angles.extend([0, 60, 120].map(|more| (least + more).rem_euclid(180)));
    }
    angles.sort_unstable();
    angles.dedup();
    let costs = angles.iter().map(|a| (cost((*a as f32).to_radians()), *a));
    let best = costs.min_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((0.0, 0));
    if best.0 < cost(0.0) - 0.05 {
        for at in places.iter_mut() {
            *at = turned(*at, (best.1 as f32).to_radians());
        }
    }
}

/// Writes the hydrogen of an atom whose bonds all lie in rings, where a wedge on a bond of the
/// ring would be hard to read.
fn show_hydrogen(made: &mut Structure, in_ring: &mut Vec<bool>) {
    let around = made.around();
    for (atom, own) in around.iter().enumerate() {
        let hidden = |t: &Turn| t.around.contains(&None);
        if made.atoms[atom].hydrogens != 1
            || !made.atoms[atom].turn.as_ref().is_some_and(hidden)
            || own.iter().any(|b| !in_ring[*b])
        {
            continue;
        }
        let new = made.atoms.len();
        made.atoms.push(Atom {
            symbol: "H".into(),
            ..Atom::default()
        });
        made.bonds.push(Bond::new(atom, new, Order::Single));
        in_ring.push(false);
        let own = &mut made.atoms[atom];
        own.hydrogens = 0;
        if let Some(turn) = &mut own.turn {
            let gap = turn.around.iter_mut().find(|n| n.is_none());
            gap.into_iter().for_each(|n| *n = Some(new));
        }
    }
}
