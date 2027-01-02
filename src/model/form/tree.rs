//! A large hierarchy to pick from, whose branches may be loaded later (`advanced-inputs`, ADV-040
//! to ADV-045).

use std::collections::{BTreeMap, BTreeSet};

use super::transfer::Cursor;
use crate::model::base::{Applied, Id, ModelError, RequestId};

/// One node as the host gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeNode {
    /// Its identity, unique in the whole tree.
    pub id: Id,
    /// What it shows and what a search matches.
    pub label: String,
    /// Whether it has children, which are asked for when it is first unfolded.
    pub has_children: bool,
    /// It cannot be chosen; it can still be unfolded.
    pub disabled: bool,
}

impl TreeNode {
    /// A node without children.
    pub fn leaf(id: impl Into<String>, label: impl Into<String>) -> TreeNode {
        TreeNode {
            id: Id::new(id),
            label: label.into(),
            has_children: false,
            disabled: false,
        }
    }

    /// A node with children.
    pub fn branch(id: impl Into<String>, label: impl Into<String>) -> TreeNode {
        TreeNode {
            has_children: true,
            ..TreeNode::leaf(id, label)
        }
    }
}

/// Whether the children of a node, or the roots, are there.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Children {
    Unloaded,
    Loading(RequestId),
    Loaded(Vec<usize>),
    Failed(String),
}

#[derive(Clone, Debug)]
struct Entry {
    node: TreeNode,
    lower: String,
    parent: Option<usize>,
    depth: usize,
    open: bool,
    children: Children,
}

/// One row that the tree shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeRow<'a> {
    /// A node.
    Node {
        /// The node.
        node: &'a TreeNode,
        /// Its level; 0 for a root.
        depth: usize,
        /// Whether it is unfolded.
        open: bool,
    },
    /// The children of this node, or the roots, are being loaded.
    Loading {
        /// The node; `None` for the roots.
        parent: Option<&'a Id>,
        /// The level of the row.
        depth: usize,
    },
    /// Loading them failed.
    Failed {
        /// The node; `None` for the roots.
        parent: Option<&'a Id>,
        /// The level of the row.
        depth: usize,
        /// The text of the host.
        reason: &'a str,
    },
}

#[derive(Clone, Copy, Debug)]
enum Row {
    Node(usize),
    Status(Option<usize>),
}

/// What the user did.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TreeEvent {
    /// Searched for this text.
    Searched(String),
    /// Unfolded a node.
    Expanded(Id),
    /// Folded a node.
    Collapsed(Id),
    /// Asked to load the children of a node, or the roots, again.
    Retried(Option<Id>),
    /// Moved the current row.
    Cursor(Cursor),
    /// Chose a node; where several may be chosen, this adds or removes it.
    Chose(Id),
}

/// What the host has to do after a call.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TreeOutput {
    /// Get the children and call [`TreeState::answer`].
    NeedChildren {
        /// The identity of the request.
        request_id: RequestId,
        /// The node; `None` for the roots.
        parent: Option<Id>,
    },
    /// The chosen nodes are now these, in the order in which they were chosen.
    Selected(Vec<Id>),
}

/// The nodes, what is unfolded and chosen, and the rows that show. The rows are kept and made
/// again only when something changes them.
#[derive(Clone, Debug)]
pub struct TreeState {
    entries: Vec<Entry>,
    index: BTreeMap<Id, usize>,
    roots: Children,
    multiple: bool,
    selected: Vec<Id>,
    chosen: BTreeSet<Id>,
    query: String,
    rows: Vec<Row>,
    cursor: usize,
    requests: u64,
}

impl TreeState {
    /// An empty tree where one node may be chosen, or several.
    pub fn new(multiple: bool) -> TreeState {
        TreeState {
            entries: Vec::new(),
            index: BTreeMap::new(),
            roots: Children::Unloaded,
            multiple,
            selected: Vec::new(),
            chosen: BTreeSet::new(),
            query: String::new(),
            rows: Vec::new(),
            cursor: 0,
            requests: 0,
        }
    }

    /// Gives the roots at once. An identity twice changes nothing.
    pub fn set_roots(&mut self, nodes: Vec<TreeNode>) -> Result<(), ModelError> {
        let mut fresh = TreeState::new(self.multiple);
        fresh.requests = self.requests;
        fresh.roots = Children::Loaded(fresh.insert(None, nodes)?);
        fresh.selected.clone_from(&self.selected);
        fresh.chosen.clone_from(&self.chosen);
        fresh.refresh();
        *self = fresh;
        Ok(())
    }

    /// Gives the children of a node at once, for a host that has them.
    pub fn set_children(&mut self, parent: &Id, nodes: Vec<TreeNode>) -> Result<(), ModelError> {
        let at = self.at(parent)?;
        if matches!(self.entries[at].children, Children::Loaded(_)) {
            return Err(ModelError::DuplicateId { id: parent.clone() });
        }
        let children = self.insert(Some(at), nodes)?;
        self.entries[at].children = Children::Loaded(children);
        self.entries[at].node.has_children = true;
        self.refresh();
        Ok(())
    }

    /// Chooses these nodes; the host calls it to show a stored choice. Identities of nodes that
    /// are not loaded yet are kept.
    pub fn select(&mut self, ids: &[Id]) {
        self.selected.clear();
        self.chosen.clear();
        for id in ids {
            if (self.multiple || self.selected.is_empty()) && self.chosen.insert(id.clone()) {
                self.selected.push(id.clone());
            }
        }
    }

    /// Asks for the roots, for a host that loads them later. Nothing if they are there or asked
    /// for.
    pub fn request_roots(&mut self) -> Option<TreeOutput> {
        self.request(None)
    }

    /// The chosen nodes, in the order in which they were chosen.
    pub fn selected(&self) -> &[Id] {
        &self.selected
    }

    /// Whether a node is chosen.
    pub fn is_selected(&self, id: &Id) -> bool {
        self.chosen.contains(id)
    }

    /// Whether several nodes may be chosen.
    pub fn is_multiple(&self) -> bool {
        self.multiple
    }

    /// The searched text.
    pub fn query(&self) -> &str {
        &self.query
    }

    /// Whether a search is shown.
    pub fn is_searching(&self) -> bool {
        !self.query.trim().is_empty()
    }

    /// How many rows the tree shows.
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// Whether it shows none.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// The place of the current row.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// The row at a place.
    pub fn row(&self, at: usize) -> Option<TreeRow<'_>> {
        Some(match *self.rows.get(at)? {
            Row::Node(at) => {
                let entry = &self.entries[at];
                TreeRow::Node {
                    node: &entry.node,
                    depth: entry.depth,
                    open: entry.open,
                }
            }
            Row::Status(parent) => {
                let depth = parent.map_or(0, |p| self.entries[p].depth + 1);
                let parent_id = parent.map(|p| &self.entries[p].node.id);
                match self.children(parent) {
                    Children::Failed(reason) => TreeRow::Failed {
                        parent: parent_id,
                        depth,
                        reason,
                    },
                    _ => TreeRow::Loading {
                        parent: parent_id,
                        depth,
                    },
                }
            }
        })
    }

    /// The labels of the nodes above a node, from the root.
    pub fn path(&self, id: &Id) -> Vec<&str> {
        let mut path = Vec::new();
        let mut at = self.index.get(id).and_then(|&at| self.entries[at].parent);
        while let Some(parent) = at {
            path.push(self.entries[parent].node.label.as_str());
            at = self.entries[parent].parent;
        }
        path.reverse();
        path
    }

    /// Applies what the user did and says what the host has to do.
    pub fn apply(&mut self, event: &TreeEvent) -> Vec<TreeOutput> {
        let mut out = Vec::new();
        match event {
            TreeEvent::Searched(query) => {
                self.query.clone_from(query);
                self.cursor = 0;
                self.refresh();
            }
            TreeEvent::Expanded(id) => out.extend(self.unfold(id, true)),
            TreeEvent::Collapsed(id) => out.extend(self.unfold(id, false)),
            TreeEvent::Retried(parent) => {
                let at = parent.as_ref().and_then(|p| self.index.get(p).copied());
                let known = at.is_some() == parent.is_some();
                if known && matches!(self.children(at), Children::Failed(_)) {
                    out.extend(self.request(at));
                }
            }
            TreeEvent::Cursor(to) => {
                let last = self.rows.len().saturating_sub(1);
                self.cursor = match to {
                    Cursor::By(by) => self.cursor.saturating_add_signed(*by).min(last),
                    Cursor::First => 0,
                    Cursor::Last => last,
                };
            }
            TreeEvent::Chose(id) => out.extend(self.choose(id)),
        }
        out
    }

    /// The answer of the host to a request. An identity that the tree has already, or twice among
    /// the nodes, is refused and changes nothing.
    pub fn answer(
        &mut self,
        request: RequestId,
        nodes: Result<Vec<TreeNode>, String>,
    ) -> Result<Applied, ModelError> {
        let open = Children::Loading(request);
        let parent = if self.roots == open {
            None
        } else {
            match self.entries.iter().position(|e| e.children == open) {
                Some(at) => Some(at),
                None => return Ok(Applied::Stale),
            }
        };
        let children = match nodes {
            Ok(nodes) => Children::Loaded(self.insert(parent, nodes)?),
            Err(reason) => Children::Failed(reason),
        };
        match parent {
            Some(at) => self.entries[at].children = children,
            None => self.roots = children,
        }
        self.refresh();
        Ok(Applied::Accepted)
    }

    fn at(&self, id: &Id) -> Result<usize, ModelError> {
        let at = self.index.get(id).copied();
        at.ok_or_else(|| ModelError::UnknownId { id: id.clone() })
    }

    fn children(&self, parent: Option<usize>) -> &Children {
        parent.map_or(&self.roots, |at| &self.entries[at].children)
    }

    /// Adds nodes below a parent, all or none.
    fn insert(
        &mut self,
        parent: Option<usize>,
        nodes: Vec<TreeNode>,
    ) -> Result<Vec<usize>, ModelError> {
        let mut new = BTreeSet::new();
        let twice = nodes
            .iter()
            .find(|n| self.index.contains_key(&n.id) || !new.insert(&n.id));
        if let Some(node) = twice {
            return Err(ModelError::DuplicateId {
                id: node.id.clone(),
            });
        }
        let depth = parent.map_or(0, |p| self.entries[p].depth + 1);
        let start = self.entries.len();
        for node in nodes {
            self.index.insert(node.id.clone(), self.entries.len());
            self.entries.push(Entry {
                lower: node.label.to_lowercase(),
                node,
                parent,
                depth,
                open: false,
                children: Children::Unloaded,
            });
        }
        Ok((start..self.entries.len()).collect())
    }

    fn request(&mut self, parent: Option<usize>) -> Option<TreeOutput> {
        if matches!(
            self.children(parent),
            Children::Loading(_) | Children::Loaded(_)
        ) {
            return None;
        }
        self.requests += 1;
        let request_id = RequestId(self.requests);
        let state = Children::Loading(request_id);
        match parent {
            Some(at) => self.entries[at].children = state,
            None => self.roots = state,
        }
        self.refresh();
        Some(TreeOutput::NeedChildren {
            request_id,
            parent: parent.map(|at| self.entries[at].node.id.clone()),
        })
    }

    fn unfold(&mut self, id: &Id, open: bool) -> Option<TreeOutput> {
        let at = self.index.get(id).copied()?;
        if !self.entries[at].node.has_children || self.entries[at].open == open {
            return None;
        }
        self.entries[at].open = open;
        let output = match self.entries[at].children {
            Children::Unloaded if open => self.request(Some(at)),
            _ => None,
        };
        self.refresh();
        self.cursor_to(at);
        output
    }

    fn choose(&mut self, id: &Id) -> Option<TreeOutput> {
        let at = self.index.get(id).copied()?;
        self.cursor_to(at);
        if self.entries[at].node.disabled {
            return None;
        }
        if !self.multiple {
            if self.chosen.contains(id) {
                return None;
            }
            self.selected.clear();
            self.chosen.clear();
        }
        if self.chosen.remove(id) {
            self.selected.retain(|s| s != id);
        } else {
            self.chosen.insert(id.clone());
            self.selected.push(id.clone());
        }
        Some(TreeOutput::Selected(self.selected.clone()))
    }

    fn cursor_to(&mut self, entry: usize) {
        let found = self
            .rows
            .iter()
            .position(|r| matches!(r, Row::Node(at) if *at == entry));
        if let Some(row) = found {
            self.cursor = row;
        }
    }

    /// Makes the rows again: the unfolded tree, or with a search the matches in the order of the
    /// tree.
    fn refresh(&mut self) {
        let query = self.query.trim().to_lowercase();
        let search = !query.is_empty();
        let mut rows = Vec::new();
        // A stack instead of recursion: a deep tree of the host must not overflow.
        let mut stack = Vec::new();
        self.push_children(None, search, &mut stack);
        while let Some(row) = stack.pop() {
            match row {
                Row::Node(at) => {
                    let entry = &self.entries[at];
                    if !search || entry.lower.contains(&query) {
                        rows.push(row);
                    }
                    if search || entry.open {
                        self.push_children(Some(at), search, &mut stack);
                    }
                }
                Row::Status(_) => rows.push(row),
            }
        }
        self.cursor = self.cursor.min(rows.len().saturating_sub(1));
        self.rows = rows;
    }

    /// Puts the rows of the children on the stack, last first.
    fn push_children(&self, parent: Option<usize>, search: bool, stack: &mut Vec<Row>) {
        match self.children(parent) {
            Children::Loaded(children) => {
                stack.extend(children.iter().rev().map(|&at| Row::Node(at)));
            }
            Children::Loading(_) | Children::Failed(_) if !search => {
                stack.push(Row::Status(parent));
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(multiple: bool) -> TreeState {
        let mut t = TreeState::new(multiple);
        let roots = vec![
            TreeNode::branch("src", "src"),
            TreeNode::leaf("readme", "Readme"),
        ];
        t.set_roots(roots).unwrap_or_else(|e| panic!("{e}"));
        t
    }

    fn labels(t: &TreeState) -> Vec<String> {
        (0..t.len())
            .filter_map(|r| t.row(r))
            .map(|row| match row {
                TreeRow::Node { node, depth, .. } => format!("{depth}:{}", node.label),
                TreeRow::Loading { depth, .. } => format!("{depth}:loading"),
                TreeRow::Failed { depth, reason, .. } => format!("{depth}:{reason}"),
            })
            .collect()
    }

    fn unfold(t: &mut TreeState, id: &str) -> Option<RequestId> {
        let out = t.apply(&TreeEvent::Expanded(Id::new(id)));
        out.iter().find_map(|o| match o {
            TreeOutput::NeedChildren { request_id, .. } => Some(*request_id),
            TreeOutput::Selected(_) => None,
        })
    }

    #[test]
    fn adv041_children_are_asked_for_once_and_failures_can_be_retried() {
        let mut t = tree(false);
        let first = unfold(&mut t, "src").unwrap_or(RequestId(0));
        assert_eq!(labels(&t), ["0:src", "1:loading", "0:Readme"]);
        t.apply(&TreeEvent::Collapsed(Id::new("src")));
        assert_eq!(unfold(&mut t, "src"), None);
        assert_eq!(
            t.answer(first, Err("offline".into())),
            Ok(Applied::Accepted)
        );
        assert_eq!(labels(&t), ["0:src", "1:offline", "0:Readme"]);
        let out = t.apply(&TreeEvent::Retried(Some(Id::new("src"))));
        let [TreeOutput::NeedChildren { request_id, .. }] = out[..] else {
            panic!("{out:?}");
        };
        assert_eq!(t.answer(first, Ok(vec![])), Ok(Applied::Stale));
        let twice = vec![TreeNode::leaf("readme", "again")];
        assert!(t.answer(request_id, Ok(twice)).is_err());
        assert_eq!(labels(&t), ["0:src", "1:loading", "0:Readme"]);
        let nodes = vec![TreeNode::leaf("lib", "lib.rs")];
        assert_eq!(t.answer(request_id, Ok(nodes)), Ok(Applied::Accepted));
        assert_eq!(labels(&t), ["0:src", "1:lib.rs", "0:Readme"]);
    }

    #[test]
    fn adv042_a_search_shows_matches_with_their_path() {
        let mut t = tree(false);
        let children = vec![TreeNode::leaf("lib", "lib.rs")];
        t.set_children(&Id::new("src"), children)
            .unwrap_or_else(|e| panic!("{e}"));
        t.apply(&TreeEvent::Searched("LIB".into()));
        assert_eq!(labels(&t), ["1:lib.rs"]);
        assert_eq!(t.path(&Id::new("lib")), ["src"]);
    }

    #[test]
    fn adv043_one_or_several_nodes_are_chosen_by_themselves() {
        let chose = |t: &mut TreeState, id: &str| t.apply(&TreeEvent::Chose(Id::new(id)));
        let mut one = tree(false);
        chose(&mut one, "src");
        chose(&mut one, "readme");
        assert_eq!(one.selected(), [Id::new("readme")]);
        assert!(chose(&mut one, "readme").is_empty(), "nothing changed");
        let mut several = tree(true);
        chose(&mut several, "src");
        chose(&mut several, "readme");
        chose(&mut several, "src");
        assert_eq!(several.selected(), [Id::new("readme")]);
    }

    #[test]
    fn adv041_roots_can_be_loaded_later() {
        let mut t = TreeState::new(false);
        let Some(TreeOutput::NeedChildren { request_id, parent }) = t.request_roots() else {
            panic!("no request");
        };
        assert_eq!(parent, None);
        assert_eq!(labels(&t), ["0:loading"]);
        assert_eq!(t.request_roots(), None);
        let nodes = vec![TreeNode::leaf("a", "A")];
        assert_eq!(t.answer(request_id, Ok(nodes)), Ok(Applied::Accepted));
        assert_eq!(labels(&t), ["0:A"]);
    }

    #[test]
    fn adv045_ten_thousand_nodes_and_a_deep_chain() {
        let mut t = TreeState::new(false);
        let nodes = (0..10_000).map(|i| TreeNode::leaf(format!("n{i}"), format!("Node {i}")));
        t.set_roots(nodes.collect())
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(t.len(), 10_000);
        let mut deep = TreeState::new(false);
        deep.set_roots(vec![TreeNode::branch("d0", "d")])
            .unwrap_or_else(|e| panic!("{e}"));
        for i in 0..2_000 {
            let child = vec![TreeNode::branch(format!("d{}", i + 1), "d")];
            deep.set_children(&Id::new(format!("d{i}")), child)
                .unwrap_or_else(|e| panic!("{e}"));
        }
        deep.apply(&TreeEvent::Searched("d".into()));
        assert_eq!(deep.len(), 2_001);
    }
}
