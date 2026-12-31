//! Which values of a JSON document show, and the search in them (`json-tree`).

use std::fmt;
use std::sync::Arc;

use super::json::{JsonDocument, JsonKind};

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
        self.matches.clear();
        self.found = 0;
        self.version += 1;
        if query.is_empty() {
            return;
        }
        let wanted = query.to_lowercase();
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
        self.go_to(if next < self.matches.len() { next } else { 0 });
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
        let mut at = value as usize;
        while at > 0 {
            at = self.document.nodes[at].parent;
            self.open[at] = true;
        }
        self.settle();
        self.cursor = self.rows.binary_search(&value).unwrap_or(0);
    }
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
}
