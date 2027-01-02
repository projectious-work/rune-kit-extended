//! Which values of a JSON document show, and the search in them (`json-tree`).

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use super::json::{JsonDocument, JsonKind};
use super::json_edit::JsonEdit;

/// A row: a value that shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JsonRow {
    /// The value, for the functions of [`JsonDocument`].
    pub value: usize,
    /// How deep it lies.
    pub depth: usize,
    /// The place in its list, from 0; `None` in an object and for the whole document.
    pub place: Option<usize>,
    /// Whether what it holds shows; `None` for a value that holds nothing.
    pub open: Option<bool>,
}

/// A JSON document whose lists and objects open and close, with a current row and a search.
#[derive(Clone)]
pub struct JsonTree {
    document: Arc<JsonDocument>,
    open: Vec<bool>,
    /// The values that show, in order.
    rows: Vec<u32>,
    cursor: usize,
    query: String,
    matches: Vec<u32>,
    /// Which match is the current one.
    found: usize,
    /// Counts the changes of the rows.
    version: u64,
}

impl fmt::Debug for JsonTree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JsonTree")
            .field("document", &self.document)
            .field("rows", &self.rows.len())
            .field("cursor", &self.cursor)
            .finish_non_exhaustive()
    }
}

impl JsonTree {
    /// A tree with the first level open.
    pub fn new(document: impl Into<Arc<JsonDocument>>) -> JsonTree {
        let document = document.into();
        let mut tree = JsonTree {
            open: vec![false; document.len()],
            document,
            rows: Vec::new(),
            cursor: 0,
            query: String::new(),
            matches: Vec::new(),
            found: 0,
            version: 0,
        };
        tree.open_levels(1);
        tree
    }

    /// The document.
    pub fn document(&self) -> &JsonDocument {
        &self.document
    }

    pub(crate) fn shared(&self) -> Arc<JsonDocument> {
        Arc::clone(&self.document)
    }

    /// The value of the current row.
    pub(crate) fn current(&self) -> usize {
        self.rows.get(self.cursor).map_or(0, |&at| at as usize)
    }

    /// How many rows show.
    #[allow(
        clippy::len_without_is_empty,
        reason = "the whole document always shows"
    )]
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// A number that changes whenever the rows do.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// The row at a place.
    pub fn row(&self, at: usize) -> Option<JsonRow> {
        let value = *self.rows.get(at)? as usize;
        let node = self.document.nodes.get(value)?;
        let in_list = value > 0 && node.name.is_empty();
        Some(JsonRow {
            value,
            depth: node.depth,
            place: in_list.then_some(node.place),
            open: (node.kind.is_branch() && node.count > 0).then(|| self.open[value]),
        })
    }

    /// The place of the current row.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Makes a row the current one; past the end it is the last one.
    pub fn move_to(&mut self, at: usize) {
        self.cursor = at.min(self.rows.len().saturating_sub(1));
    }

    /// Opens the lists and objects of so many levels, and closes the deeper ones.
    pub fn open_levels(&mut self, levels: usize) {
        for (open, node) in self.open.iter_mut().zip(&self.document.nodes) {
            *open = node.depth < levels;
        }
        self.settle();
    }

    /// Opens or closes the row at a place. Whether that changed anything.
    pub fn set_open(&mut self, at: usize, open: bool) -> bool {
        let Some(JsonRow {
            value,
            open: Some(now),
            ..
        }) = self.row(at)
        else {
            return false;
        };
        if now == open {
            return false;
        }
        self.open[value] = open;
        self.settle();
        true
    }

    /// The place of the row that holds the one at `at`.
    pub fn holder(&self, at: usize) -> Option<usize> {
        let row = self.row(at).filter(|row| row.depth > 0)?;
        let parent = self.document.nodes[row.value].parent as u32;
        self.rows.binary_search(&parent).ok()
    }

    /// Makes the rows anew. The current row stays on its value, or on what holds it.
    fn settle(&mut self) {
        let before = self.rows.get(self.cursor).copied().unwrap_or(0);
        self.rows.clear();
        let mut at = 0;
        while let Some(node) = self.document.nodes.get(at) {
            self.rows.push(at as u32);
            at = if self.open[at] { at + 1 } else { node.end };
        }
        // The rows are in the order of the text, and what holds a value stands before it.
        let mut value = before as usize;
        while self.rows.binary_search(&(value as u32)).is_err() && value > 0 {
            value = self.document.nodes[value].parent;
        }
        self.cursor = self.rows.binary_search(&(value as u32)).unwrap_or(0);
        self.version += 1;
    }

    /// Which values are open.
    #[cfg(test)]
    pub(super) fn opened(&self) -> &[bool] {
        &self.open
    }

    /// Opens what holds a value and makes it the current row.
    pub(crate) fn reveal(&mut self, value: usize) {
        let value = value.min(self.document.len() - 1);
        let mut at = value;
        while at > 0 {
            at = self.document.nodes[at].parent;
            self.open[at] = true;
        }
        self.settle();
        self.cursor = self.rows.binary_search(&(value as u32)).unwrap_or(0);
    }

    /// Shows what an edit of the document leads to, and goes to the value that it is about. All that is
    /// open stays so.
    pub(crate) fn take(&mut self, edit: &JsonEdit) {
        let shift = &edit.shift;
        let mut open = self.open.clone();
        let mut new: Vec<bool> = open.drain(shift.cut.clone()).collect();
        if !shift.same {
            let first = self.document.nodes.get(shift.at);
            let was = new.first().is_some_and(|open| *open) && first.is_some_and(|n| n.count > 0);
            new = vec![false; shift.count];
            if let Some(first) = new.first_mut() {
                *first = was && shift.stays;
            }
        }
        open.splice(shift.at..shift.at, new);
        self.document = edit.shared();
        self.open = open;
        // The rows are of the document before, so they are made before the current one is looked for.
        self.cursor = 0;
        self.reveal(edit.value());
        self.look();
    }

    /// Shows another document. What has the same path stays open, and the current row stays on its path
    /// or on what holds it.
    pub(crate) fn show(&mut self, document: impl Into<Arc<JsonDocument>>) {
        let (old, new) = (Arc::clone(&self.document), document.into());
        let mut open = vec![false; new.len()];
        let (mut pairs, mut to) = (vec![(0, 0)], 0);
        let here = self.rows.get(self.cursor).copied().unwrap_or(0) as usize;
        while let Some((before, after)) = pairs.pop() {
            if (before..old.nodes[before].end).contains(&here) {
                to = after;
            }
            if !self.open[before] {
                continue;
            }
            open[after] = true;
            pairs.extend(same_entries(&old, before, &new, after));
        }
        (self.document, self.open) = (new, open);
        self.rows = vec![to as u32];
        self.cursor = 0;
        self.settle();
        self.look();
    }

    /// The text that is searched for.
    pub fn query(&self) -> &str {
        &self.query
    }

    /// Looks for a text in the names and in the values that hold no others, whatever its case. The
    /// first match from the current row on becomes the current one.
    pub fn search(&mut self, query: &str) {
        if query == self.query {
            return;
        }
        query.clone_into(&mut self.query);
        self.version += 1;
        self.look();
        self.go_to(self.found);
    }

    /// Finds the matches. The current one is the first from the current row on, or else the first.
    fn look(&mut self) {
        self.matches.clear();
        self.found = 0;
        if self.query.is_empty() {
            return;
        }
        let wanted = self.query.to_lowercase();
        let has = |text: &str| text.to_lowercase().contains(&wanted);
        let document = &self.document;
        let hits = (0..document.len()).filter(|&at| {
            let named = document.name(at).is_some_and(|name| has(&name));
            let holds = |kind: JsonKind| !kind.is_branch();
            named || (document.kind(at).is_some_and(holds) && has(&document.shown(at)))
        });
        self.matches = hits.map(|at| at as u32).collect();
        let here = self.rows.get(self.cursor).copied().unwrap_or(0);
        let next = self.matches.partition_point(|&at| at < here);
        self.found = if next < self.matches.len() { next } else { 0 };
    }

    /// How many values match.
    pub fn found(&self) -> usize {
        self.matches.len()
    }

    /// The number of the current match, from 1.
    pub fn at_match(&self) -> Option<usize> {
        (!self.matches.is_empty()).then_some(self.found + 1)
    }

    /// Whether a value matches the search.
    pub fn is_match(&self, value: usize) -> bool {
        self.matches.binary_search(&(value as u32)).is_ok()
    }

    /// Goes to the next match, or to the one before. After the last comes the first.
    pub fn step_match(&mut self, back: bool) {
        let count = self.matches.len();
        if count > 0 {
            let by = if back { count - 1 } else { 1 };
            self.go_to((self.found + by) % count);
        }
    }

    /// Shows a match: opens what holds it and makes it the current row.
    fn go_to(&mut self, found: usize) {
        let Some(&value) = self.matches.get(found) else {
            return;
        };
        self.found = found;
        self.reveal(value as usize);
    }
}

/// The entries of two lists or objects that have the same name or place. Among equal names the first
/// stands for the first, and so on.
fn same_entries(
    old: &JsonDocument,
    before: usize,
    new: &JsonDocument,
    after: usize,
) -> Vec<(usize, usize)> {
    if old.nodes[before].kind != new.nodes[after].kind {
        return Vec::new();
    }
    if old.nodes[before].kind == JsonKind::List {
        return old.inside(before).zip(new.inside(after)).collect();
    }
    let mut named: HashMap<_, Vec<usize>> = HashMap::new();
    for at in new.inside(after) {
        named.entry(new.name(at)).or_default().push(at);
    }
    let mut seen: HashMap<_, usize> = HashMap::new();
    let all = old.inside(before).filter_map(|at| {
        let name = old.name(at);
        let nth = seen.entry(name.clone()).or_default();
        *nth += 1;
        Some((at, *named.get(&name)?.get(*nth - 1)?))
    });
    all.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::viewers::JsonLimits;

    fn tree() -> JsonTree {
        let text = r#"{"name": "Ada", "tags": ["x", {"deep": "ADA"}], "none": {}, "n": 1}"#;
        JsonTree::new(JsonDocument::parse(text, &JsonLimits::default()).unwrap())
    }

    fn shown(tree: &JsonTree) -> Vec<String> {
        let rows = (0..tree.len()).filter_map(|at| tree.row(at));
        rows.map(|r| tree.document().path(r.value)).collect()
    }

    #[test]
    fn jst010_rows_follow_what_is_open() {
        let mut tree = tree();
        assert_eq!(shown(&tree), ["$", "$.name", "$.tags", "$.none", "$.n"]);
        assert_eq!(tree.row(3).unwrap().open, None, "nothing to open");
        assert!(tree.set_open(2, true));
        assert!(!tree.set_open(2, true));
        assert!(!tree.set_open(1, true), "a text does not open");
        assert_eq!(shown(&tree)[3..5], ["$.tags[0]", "$.tags[1]"]);
        assert_eq!(tree.row(4).unwrap().place, Some(1));
        assert_eq!(tree.holder(4), Some(2));
        assert_eq!(tree.holder(0), None);
        // The current row closes with what holds it.
        tree.move_to(4);
        tree.set_open(2, false);
        assert_eq!(tree.cursor(), 2);
        tree.open_levels(usize::MAX);
        assert_eq!(tree.len(), tree.document().len());
        tree.move_to(99);
        assert_eq!(tree.cursor(), 7);
        tree.open_levels(0);
        assert_eq!((tree.len(), tree.cursor()), (1, 0));
    }

    #[test]
    fn jst011_a_search_opens_the_way_to_its_match() {
        let mut tree = tree();
        tree.search("ada");
        assert_eq!((tree.found(), tree.at_match()), (2, Some(1)));
        assert_eq!(tree.cursor(), 1);
        tree.step_match(false);
        let row = tree.row(tree.cursor()).unwrap();
        assert_eq!(tree.document().path(row.value), "$.tags[1].deep");
        assert!(tree.is_match(row.value));
        tree.step_match(false);
        assert_eq!(tree.cursor(), 1, "after the last comes the first");
        tree.step_match(true);
        assert_eq!(tree.at_match(), Some(2));
        tree.search("nowhere");
        assert_eq!((tree.found(), tree.at_match()), (0, None));
        tree.step_match(false);
    }
    #[test]
    fn jst057_another_document_keeps_what_has_the_same_path() {
        let read = |text: &str| JsonDocument::parse(text, &JsonLimits::default()).unwrap();
        let mut tree = JsonTree::new(read(r#"{"a": {"b": [1]}, "a": [[2], [3]], "c": {"d": 1}}"#));
        tree.open_levels(3);
        let all = shown(&tree).len();
        tree.move_to(all - 1);
        tree.search("1");
        // The names change their order, and the object `c` is gone.
        tree.show(read(r#"{"x": 1, "a": {"b": [1, {"z": 1}]}, "a": [[2]]}"#));
        assert_eq!(tree.cursor(), 0, "what held it is the whole");
        assert_eq!((tree.found(), tree.at_match()), (3, Some(1)));
        let open: Vec<_> = (0..tree.len())
            .filter_map(|at| tree.row(at)?.open)
            .collect();
        assert_eq!(open, [true, true, true, false, true, true]);
    }
}
