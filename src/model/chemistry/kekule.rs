//! Pairs of neighbors: which bonds of aromatic rings are drawn double. The matching by Edmonds,
//! which also works around rings with an odd number of atoms.

use std::collections::VecDeque;

const NONE: usize = usize::MAX;

struct Search<'a> {
    around: &'a [Vec<usize>],
    partner: Vec<usize>,
    parent: Vec<usize>,
    base: Vec<usize>,
}

/// Gives as many atoms as possible a partner among their neighbors.
pub(super) fn pairs(around: &[Vec<usize>]) -> Vec<Option<usize>> {
    let count = around.len();
    let mut search = Search {
        around,
        partner: vec![NONE; count],
        parent: vec![NONE; count],
        base: (0..count).collect(),
    };
    // A first choice in the order of the text, which the search then repairs.
    for (at, near) in around.iter().enumerate() {
        if search.partner[at] == NONE {
            let free = near.iter().find(|n| search.partner[**n] == NONE);
            if let Some(&next) = free {
                search.partner[at] = next;
                search.partner[next] = at;
            }
        }
    }
    for root in 0..count {
        if search.partner[root] == NONE {
            let mut end = search.path(root);
            while end != NONE {
                let before = search.parent[end];
                let next = search.partner[before];
                search.partner[end] = before;
                search.partner[before] = end;
                end = next;
            }
        }
    }
    let found = search.partner.iter();
    found.map(|p| (*p != NONE).then_some(*p)).collect()
}

impl Search<'_> {
    /// The end of a path from `root` along which the pairs can be exchanged.
    fn path(&mut self, root: usize) -> usize {
        let count = self.around.len();
        let mut used = vec![false; count];
        self.parent.fill(NONE);
        self.base = (0..count).collect();
        used[root] = true;
        let mut queue = VecDeque::from([root]);
        while let Some(at) = queue.pop_front() {
            for &to in &self.around[at] {
                if self.base[at] == self.base[to] || self.partner[at] == to {
                    continue;
                }
                let odd = self.partner[to] != NONE && self.parent[self.partner[to]] != NONE;
                if to == root || odd {
                    self.fold(at, to, &mut used, &mut queue);
                } else if self.parent[to] == NONE {
                    self.parent[to] = at;
                    if self.partner[to] == NONE {
                        return to;
                    }
                    used[self.partner[to]] = true;
                    queue.push_back(self.partner[to]);
                }
            }
        }
        NONE
    }

    /// Folds a ring with an odd number of atoms into one.
    fn fold(&mut self, at: usize, to: usize, used: &mut [bool], queue: &mut VecDeque<usize>) {
        let common = self.common(at, to);
        let mut inside = vec![false; self.around.len()];
        self.mark(at, common, to, &mut inside);
        self.mark(to, common, at, &mut inside);
        for (i, used) in used.iter_mut().enumerate() {
            if inside[self.base[i]] {
                self.base[i] = common;
                if !*used {
                    *used = true;
                    queue.push_back(i);
                }
            }
        }
    }

    fn mark(&mut self, mut at: usize, common: usize, mut child: usize, inside: &mut [bool]) {
        while self.base[at] != common {
            let partner = self.partner[at];
            inside[self.base[at]] = true;
            inside[self.base[partner]] = true;
            self.parent[at] = child;
            child = partner;
            at = self.parent[partner];
        }
    }

    fn common(&self, mut a: usize, mut b: usize) -> usize {
        let mut seen = vec![false; self.around.len()];
        loop {
            a = self.base[a];
            seen[a] = true;
            if self.partner[a] == NONE {
                break;
            }
            a = self.parent[self.partner[a]];
        }
        loop {
            b = self.base[b];
            if seen[b] {
                return b;
            }
            b = self.parent[self.partner[b]];
        }
    }
}
