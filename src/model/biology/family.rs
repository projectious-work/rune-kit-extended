//! Where the persons of a [`Pedigree`] stand: a row for each generation, couples side by side and
//! children below the middle of their parents.

use super::Pedigree;
use super::pedigree::Sex;

/// The distance between persons who are neither a couple nor brothers and sisters.
const STRANGERS: f32 = 1.4;
/// How often the rows are moved towards each other.
const ROUNDS: usize = 24;
/// How much a person without a relative in the other row holds their place.
const LOOSE: f32 = 0.05;

/// The places of a [`Pedigree`], in distances between two neighbours and in generations.
#[derive(Clone, Debug, PartialEq)]
pub struct FamilyPlaces {
    rows: Vec<Vec<usize>>,
    generation: Vec<usize>,
    across: Vec<f32>,
    lanes: Vec<usize>,
    width: f32,
}

impl FamilyPlaces {
    /// The persons of each generation from left to right, the oldest generation first.
    pub fn rows(&self) -> &[Vec<usize>] {
        &self.rows
    }

    /// The generation of a person, from 0, and the distance from the left edge.
    pub fn at(&self, person: usize) -> Option<(usize, f32)> {
        Some((*self.generation.get(person)?, self.across[person]))
    }

    /// The number of a person in their generation, from 1.
    pub fn number(&self, person: usize) -> Option<usize> {
        let row = self.rows.get(*self.generation.get(person)?)?;
        row.iter().position(|p| *p == person).map(|at| at + 1)
    }

    /// The distance from the first to the last person of the widest row.
    pub fn width(&self) -> f32 {
        self.width
    }

    /// Which of several lines above each other joins the children of a couple, from 0, so that lines of
    /// different couples never lie on each other.
    pub fn lane(&self, couple: usize) -> usize {
        self.lanes.get(couple).copied().unwrap_or(0)
    }
}

/// Groups of persons in one generation, found by following numbers to a common one.
struct Groups(Vec<usize>);

impl Groups {
    fn of(&mut self, mut at: usize) -> usize {
        while self.0[at] != at {
            self.0[at] = self.0[self.0[at]];
            at = self.0[at];
        }
        at
    }
}

impl Pedigree {
    /// Arranges the family. Children stand in their order, except that one whose partner comes from another
    /// family of the pedigree stands at the edge, beside them.
    pub fn places(&self) -> FamilyPlaces {
        let generation = self.generations();
        let rows = self.ordered(&generation);
        let across = self.spread(&rows);
        let lanes = self.lanes(&generation, &across);
        let last = rows.iter().filter_map(|row| row.last());
        let width = last.map(|p| across[*p]).fold(0.0, f32::max);
        FamilyPlaces {
            rows,
            generation,
            across,
            lanes,
            width,
        }
    }

    /// The generation of each person. Partners are in the same one, unless one of them descends from the
    /// other.
    fn generations(&self) -> Vec<usize> {
        let count = self.persons().len();
        let mut groups = Groups((0..count).collect());
        for couple in &self.couples {
            let [one, other] = couple.partners.map(|p| groups.of(p));
            if one != other
                && !self.leads(&mut groups, one, other)
                && !self.leads(&mut groups, other, one)
            {
                groups.0[other] = one;
            }
        }
        let group: Vec<usize> = (0..count).map(|p| groups.of(p)).collect();
        // From parents to children, by groups; no group comes back to itself.
        let mut below: Vec<Vec<usize>> = vec![Vec::new(); count];
        let mut waits = vec![0usize; count];
        for couple in &self.couples {
            for (parent, child) in couple
                .partners
                .iter()
                .flat_map(|p| couple.children.iter().map(move |c| (*p, *c)))
            {
                below[group[parent]].push(group[child]);
                waits[group[child]] += 1;
            }
        }
        let mut order: Vec<usize> = (0..count)
            .filter(|g| group[*g] == *g && waits[*g] == 0)
            .collect();
        let mut level = vec![0usize; count];
        let founders: Vec<usize> = order.clone();
        let mut next = 0;
        while next < order.len() {
            let at = order[next];
            next += 1;
            for &child in &below[at] {
                level[child] = level[child].max(level[at] + 1);
                waits[child] -= 1;
                if waits[child] == 0 {
                    order.push(child);
                }
            }
        }
        // Who has no parents here stands just above their children.
        for at in founders {
            let first = below[at].iter().map(|c| level[*c]).min();
            level[at] = first.map_or(level[at], |l| l.saturating_sub(1));
        }
        group.iter().map(|g| level[*g]).collect()
    }

    /// Whether a way from parents to children leads from one group to another.
    fn leads(&self, groups: &mut Groups, from: usize, to: usize) -> bool {
        let mut seen = vec![false; self.persons().len()];
        seen[from] = true;
        loop {
            let mut grown = false;
            for couple in &self.couples {
                let above = couple.partners.map(|p| groups.of(p));
                if !above.iter().any(|g| seen[*g]) {
                    continue;
                }
                for child in &couple.children {
                    let child = groups.of(*child);
                    if child == to {
                        return true;
                    }
                    grown |= !std::mem::replace(&mut seen[child], true);
                }
            }
            if !grown {
                return false;
            }
        }
    }

    /// The persons of each generation from left to right.
    fn ordered(&self, generation: &[usize]) -> Vec<Vec<usize>> {
        let count = self.persons().len();
        let mut couples: Vec<Vec<usize>> = vec![Vec::new(); count];
        for (at, couple) in self.couples.iter().enumerate() {
            for partner in couple.partners {
                couples[partner].push(at);
            }
        }
        let deepest = generation.iter().copied().max().unwrap_or(0);
        let mut rows: Vec<Vec<usize>> = vec![Vec::new(); deepest + 1];
        let mut placed = vec![false; count];
        let mut starts: Vec<usize> = (0..count).filter(|p| self.origin[*p].is_none()).collect();
        starts.sort_by_key(|p| generation[*p]);
        // Married in: they are placed with their partner, unless nobody else is.
        let leads = |p: &usize| {
            let partners = couples[*p].iter().flat_map(|c| self.couples[*c].partners);
            !partners.into_iter().any(|q| self.origin[q].is_some())
        };
        let (first, rest): (Vec<usize>, Vec<usize>) = starts.into_iter().partition(leads);
        let mut open: Vec<usize> = first.into_iter().chain(rest).collect();
        open.reverse();
        while let Some(person) = open.pop() {
            if placed[person] {
                continue;
            }
            let mut group = vec![person];
            placed[person] = true;
            for (n, &couple) in couples[person].iter().enumerate() {
                let [one, other] = self.couples[couple].partners;
                let partner = if one == person { other } else { one };
                if placed[partner] || generation[partner] != generation[person] {
                    continue;
                }
                placed[partner] = true;
                // A man stands left as usual, a second partner on the other side; someone whose family
                // follows stands on the right.
                let man = self.persons()[partner].sex() == Sex::Male;
                let left = self.origin[partner].is_none() && (man != (n % 2 == 1));
                if left {
                    group.insert(0, partner);
                } else {
                    group.push(partner);
                }
            }
            // The children of the first in the row come first, so they go onto the stack last.
            for &member in group.iter().rev() {
                for &couple in couples[member].iter().rev() {
                    let children = &self.couples[couple].children;
                    let outward = |c: &usize| {
                        let partners = couples[*c].iter().flat_map(|u| self.couples[*u].partners);
                        let mut others = partners.into_iter().filter(|q| q != c);
                        others.any(|q| !placed[q] && self.origin[q].is_some_and(|o| o != couple))
                    };
                    let (edge, inner): (Vec<usize>, Vec<usize>) =
                        children.iter().partition(|c| outward(c));
                    open.extend(inner.into_iter().chain(edge).rev());
                }
            }
            rows[generation[person]].extend(group);
        }
        rows
    }

    /// The distance of each person from the left edge.
    fn spread(&self, rows: &[Vec<usize>]) -> Vec<f32> {
        let count = self.persons().len();
        let mut couples: Vec<Vec<usize>> = vec![Vec::new(); count];
        for (at, couple) in self.couples.iter().enumerate() {
            for partner in couple.partners {
                couples[partner].push(at);
            }
        }
        let close = |a: usize, b: usize| {
            let together = couples[a]
                .iter()
                .any(|c| self.couples[*c].partners.contains(&b));
            together || (self.origin[a].is_some() && self.origin[a] == self.origin[b])
        };
        let mut across = vec![0.0f32; count];
        let gaps: Vec<Vec<f32>> = rows
            .iter()
            .map(|row| {
                let mut at = 0.0;
                let mut before = None;
                row.iter()
                    .map(|&person| {
                        at +=
                            before.map_or(0.0, |b| if close(b, person) { 1.0 } else { STRANGERS });
                        before = Some(person);
                        across[person] = at;
                        at
                    })
                    .collect()
            })
            .collect();
        let middle = |of: &[usize], across: &[f32]| {
            let all = of.iter().map(|p| across[*p]);
            let low = all.clone().fold(f32::INFINITY, f32::min);
            f32::midpoint(low, all.fold(f32::NEG_INFINITY, f32::max))
        };
        for round in 0..ROUNDS {
            // Parents over their children, then children below their parents.
            let down = round % 2 == 1;
            let order: Vec<usize> = if down {
                (0..rows.len()).collect()
            } else {
                (0..rows.len()).rev().collect()
            };
            for row in order {
                let wish = |person: usize| -> Option<f32> {
                    let shift = if down {
                        let own = |p: usize| {
                            let couple = &self.couples[self.origin[p]?];
                            Some(
                                middle(&couple.partners, &across)
                                    - middle(&couple.children, &across),
                            )
                        };
                        // Who married in moves with their partner.
                        own(person).or_else(|| {
                            let partners = couples[person]
                                .iter()
                                .flat_map(|c| self.couples[*c].partners);
                            partners.into_iter().find_map(own)
                        })?
                    } else {
                        let with = couples[person].iter().map(|c| &self.couples[*c]);
                        let with: Vec<f32> = with
                            .filter(|c| !c.children.is_empty())
                            .map(|c| middle(&c.children, &across) - middle(&c.partners, &across))
                            .collect();
                        if with.is_empty() {
                            return None;
                        }
                        with.iter().sum::<f32>() / with.len() as f32
                    };
                    Some(across[person] + shift)
                };
                let wishes: Vec<(f32, f32)> = rows[row]
                    .iter()
                    .map(|p| wish(*p).map_or((across[*p], LOOSE), |w| (w, 1.0)))
                    .collect();
                let settled = settle(&wishes, &gaps[row]);
                for (person, at) in rows[row].iter().zip(settled) {
                    across[*person] = at;
                }
            }
        }
        let low = across.iter().copied().fold(f32::INFINITY, f32::min);
        across.iter().map(|x| x - low).collect()
    }

    fn lanes(&self, generation: &[usize], across: &[f32]) -> Vec<usize> {
        let mut taken: Vec<(usize, usize, f32, f32)> = Vec::new();
        let couples = self.couples.iter();
        couples
            .map(|couple| {
                let [one, other] = couple.partners;
                let middle = f32::midpoint(across[one], across[other]);
                let ends = couple.children.iter().map(|c| across[*c]);
                let low = ends.clone().fold(middle, f32::min);
                let high = ends.fold(middle, f32::max);
                let row = generation[one].max(generation[other]);
                if couple.children.is_empty() {
                    return 0;
                }
                let free = |lane: usize| {
                    let mut others = taken.iter().filter(|t| t.0 == row && t.1 == lane);
                    others.all(|t| t.3 + 0.2 < low || high + 0.2 < t.2)
                };
                let lane = (0..=self.couples.len()).find(|l| free(*l)).unwrap_or(0);
                taken.push((row, lane, low, high));
                lane
            })
            .collect()
    }
}

/// The places closest to the wishes, with their weights, that keep the order and at least the distances of
/// `gaps` (the places of a row without any wish).
fn settle(wishes: &[(f32, f32)], gaps: &[f32]) -> Vec<f32> {
    // Without the distances the places must only not fall; runs that would fall share their mean.
    let mut runs: Vec<(f32, f32, usize)> = Vec::with_capacity(wishes.len());
    for ((wish, weight), gap) in wishes.iter().zip(gaps) {
        let mut run = (wish - gap, *weight, 1);
        while let Some(before) = runs.last().copied().filter(|b| b.0 > run.0) {
            runs.pop();
            let weight = before.1 + run.1;
            run = (
                (before.0 * before.1 + run.0 * run.1) / weight,
                weight,
                before.2 + run.2,
            );
        }
        runs.push(run);
    }
    let shifts = runs
        .iter()
        .flat_map(|run| std::iter::repeat_n(run.0, run.2));
    shifts.zip(gaps).map(|(shift, gap)| shift + gap).collect()
}
