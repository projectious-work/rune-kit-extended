//! What changed in a scene since a view drew it, so that only that is made anew.

use std::ops::Range;

/// How many changes a scene remembers. A view that is behind by more starts afresh.
const MOST: usize = 4096;

/// The changes of a scene since its objects, their shapes or their kind of drawing changed.
#[derive(Clone, Debug)]
pub(crate) struct History {
    /// The revision from which on the changes are known.
    base: u64,
    /// The revision that each change led to, and the objects that it touched.
    changes: Vec<(u64, Range<u32>)>,
}

impl History {
    pub(crate) fn new(revision: u64) -> History {
        History {
            base: revision,
            changes: Vec::new(),
        }
    }

    /// Something changed that a view cannot follow object by object.
    pub(crate) fn restart(&mut self, revision: u64) {
        *self = History::new(revision);
    }

    /// These objects have another place, color or opacity.
    pub(crate) fn note(&mut self, revision: u64, objects: Range<u32>) {
        if self.changes.len() == MOST {
            // The newer half stays, so that views that draw each frame can always follow.
            let (base, _) = self.changes[MOST / 2];
            self.changes.drain(..=MOST / 2);
            self.base = base;
        }
        self.changes.push((revision, objects));
    }

    /// The objects that changed since `revision`, or nothing if the scene never had that revision
    /// or does not remember it. Revisions are unique, also between copies of a scene.
    pub(crate) fn since(&self, revision: u64) -> Option<impl Iterator<Item = Range<u32>> + '_> {
        let from = if revision == self.base {
            0
        } else {
            let at = self
                .changes
                .binary_search_by_key(&revision, |(own, _)| *own);
            at.ok()? + 1
        };
        let changes = self.changes.get(from..)?;
        Some(changes.iter().map(|(_, objects)| objects.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::{History, MOST};

    #[test]
    fn spd001_a_view_gets_what_changed_since_it_drew() {
        let mut history = History::new(5);
        history.note(7, 1..2);
        history.note(9, 4..8);
        let since = |history: &History, at| history.since(at).map(Iterator::collect::<Vec<_>>);
        assert_eq!(since(&history, 5), Some(vec![1..2, 4..8]));
        assert_eq!(since(&history, 7), Some(std::iter::once(4..8).collect()));
        assert_eq!(since(&history, 9), Some(Vec::new()));
        // Another copy of the scene had this one.
        assert_eq!(since(&history, 8), None);
        history.restart(10);
        assert_eq!(since(&history, 9), None);
    }

    #[test]
    fn spd001_a_long_history_forgets_its_older_half() {
        let mut history = History::new(0);
        for revision in 1..=MOST as u64 * 2 {
            history.note(revision, 0..1);
        }
        assert!(history.changes.len() <= MOST);
        assert!(history.since(1).is_none());
        let last = MOST as u64 * 2;
        assert_eq!(history.since(last - 1).map(Iterator::count), Some(1));
    }
}
