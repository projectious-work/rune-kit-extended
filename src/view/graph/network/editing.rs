//! Editing in a [`GraphView`](super::GraphView): a node follows the pointer, links begin at a handle,
//! and the changes of keys and buttons (`graph-editing@v1`, `diagram-view@v3`).

use rune::Tx;
use rune_kit::Kit;

use super::super::board::{Board, Tap};
use super::super::data::{Graph, GraphItem, GraphLink, GraphNode};
use super::super::editing::{
    self, Carried, Doing, Edited, Edits, GraphEdit, Hand, Landing, Purpose, Spot, Subject, Tool,
};
use super::super::picture::longest;
use super::{GraphChange, GraphData, GraphEvent, GraphState, Hands, content};
use crate::model::base::Id;
use crate::model::graph::{EditHistory, free_id};
use crate::view::messages::{GraphMessages, fill};
use crate::view::tokens::measures;

/// How far an arrow key or a button moves a node.
const STEP: f32 = 20.0;
/// How near to the row or column of another node a dragged one goes into it, in points of the pane.
const CATCH: f32 = 6.0;
/// The room between a new node and the others, as a part of its height.
const APART: f32 = 0.8;
/// How many rows and columns are tried for a new node.
const TRIED: i16 = 40;

impl GraphState {
    /// Shows the graph of this history, and whether there are steps to undo and redo. The view stays
    /// where it is, unlike with [`Self::set_data`].
    pub fn show(&mut self, history: &EditHistory<GraphData>) {
        self.edits.steps = [history.can_undo(), history.can_redo()];
        let new = history.now();
        if self.data == *new {
            return;
        }
        let first = self.graph.nodes.is_empty();
        // What a history holds was checked already.
        if let Ok(graph) = Graph::new(new.nodes().to_vec(), new.links().to_vec()) {
            if first && !self.board.touched() {
                self.board.forget();
            }
            let (corner, _) = content(&self.graph, self.node_size.get());
            let there = self.board.place(corner);
            self.stays = Some((corner, there));
            self.replace(graph);
            if self.board.held() {
                let (begin, size) = content(&self.graph, self.node_size.get());
                self.board.begin_at(begin);
                self.board.stay(size, corner, there);
            }
        }
    }

    /// The node that the pointer holds, with where its corner is.
    fn held(&self) -> Option<(usize, [f32; 2])> {
        let held = self.edits.held()?;
        let at = self.graph.node(&held.id)?;
        Some((at, self.carried_to(at, held)))
    }

    /// The graph as it is while the pointer holds a node.
    pub(super) fn with_held(&self) -> Option<Graph> {
        let (at, place) = self.held()?;
        let mut nodes = self.graph.nodes.to_vec();
        nodes[at].at = place;
        Graph::new(nodes, self.graph.links.to_vec()).ok()
    }

    /// Where a dragged node stands: under the pointer, or in the row and column of another node that
    /// it nearly is in, so that the lines between them run straight.
    fn carried_to(&self, own: usize, held: &Carried) -> [f32; 2] {
        let from = self.graph.nodes[own].at;
        let near = CATCH / self.board.scale();
        [0, 1].map(|axis| {
            let free = from[axis] + held.at[axis] - held.from[axis];
            let others = self.graph.nodes.iter().enumerate();
            let others = others.filter(|(at, _)| *at != own);
            let others = others.map(|(_, node)| node.at[axis]);
            let off = |place: &f32| (place - free).abs();
            let nearest = others.min_by(|a, b| off(a).total_cmp(&off(b)));
            nearest.filter(|place| off(place) <= near).unwrap_or(free)
        })
    }

    fn node_of(&self, id: &Id) -> Option<&GraphNode> {
        Some(&self.graph.nodes[self.graph.node(id)?])
    }

    fn link_of(&self, id: &Id) -> Option<&GraphLink> {
        Some(&self.graph.links[self.graph.link(id)?])
    }

    /// The links from the first node to the second one.
    fn between(&self, from: &Id, to: &Id) -> Vec<Id> {
        let Some(own) = self.graph.node(from) else {
            return Vec::new();
        };
        let links = self.graph.out[own].iter().map(|at| &self.graph.links[*at]);
        let links = links.filter(|link| link.to == *to);
        links.map(|link| link.id.clone()).collect()
    }

    /// What is at a point of the content: a node, or a line up to `slack` beside it, or a node up to
    /// `slack` beside it.
    fn hit(&self, at: [f32; 2], slack: f32) -> Option<GraphItem> {
        let node = |slack: f32| {
            let [w, h] = self.node_size.get();
            let area = [
                at[0] - w - slack,
                at[1] - h - slack,
                at[0] + slack,
                at[1] + slack,
            ];
            let (nodes, _) = self.graph.near(area);
            // The last one lies on top.
            nodes.last().and_then(|at| self.graph.node_item(*at))
        };
        let exact = node(0.0);
        exact
            .or_else(|| self.line_at(at, slack))
            .or_else(|| node(slack))
    }

    fn line_at(&self, at: [f32; 2], slack: f32) -> Option<GraphItem> {
        let size = self.node_size.get();
        let lines = self.graph.lines(size, self.step.get());
        let far = |line: &[[f32; 2]]| {
            let parts = line.windows(2).map(|part| {
                // Each part runs along an axis.
                let [x, y] = [0, 1].map(|i| {
                    let (low, high) = (part[0][i].min(part[1][i]), part[0][i].max(part[1][i]));
                    at[i] - at[i].clamp(low, high)
                });
                x.hypot(y)
            });
            parts.fold(f32::INFINITY, f32::min)
        };
        let lines = lines.iter().enumerate().map(|(at, line)| (at, far(line)));
        let near = lines.min_by(|a, b| a.1.total_cmp(&b.1));
        let (at, _) = near.filter(|(_, far)| *far <= slack)?;
        Some(GraphItem::Link(self.graph.links[at].id.clone()))
    }

    /// A free place for a new node, next to another one or around the middle of the pane.
    fn free_place(&self, near: Option<&Id>) -> [f32; 2] {
        let [w, h] = self.node_size.get();
        let apart = h * APART;
        let near = near.and_then(|id| self.node_of(id)).map(GraphNode::at);
        let start = near.unwrap_or_else(|| {
            let [x, y] = self.board.middle();
            [x - w / 2.0, y - h / 2.0]
        });
        let free = |[x, y]: &[f32; 2]| {
            // A little less, because rounding must not count.
            let (w, h) = (w + 0.9 * apart, h + 0.9 * apart);
            self.graph.near([x - w, y - h, x + w, y + h]).0.is_empty()
        };
        // To the right in its row, then in the rows below and above; the columns after that.
        let first = i16::from(near.is_some());
        let places = (first..TRIED).flat_map(|column| {
            (0..TRIED).map(move |n| {
                let row = if n % 2 == 0 { -n / 2 } else { n / 2 + 1 };
                [
                    // Lines need more room between columns.
                    start[0] + f32::from(column) * (w + 2.0 * apart),
                    start[1] + f32::from(row) * (h + apart),
                ]
            })
        });
        let mut places = places.into_iter();
        places.find(free).unwrap_or(start)
    }

    fn linked(&self, from: &Id, to: &Id) -> (usize, GraphLink) {
        let id = free_id("link", |id| self.graph.link(id).is_some());
        let link = GraphLink::new(id.as_str(), from.as_str(), to.as_str());
        (self.graph.links.len(), link)
    }
}

impl Edited for GraphState {
    type Model = GraphData;

    fn key(&self) -> &str {
        &self.key
    }

    fn model(&self) -> &GraphData {
        &self.data
    }

    fn board(&self) -> &Board {
        &self.board
    }

    fn board_mut(&mut self) -> &mut Board {
        &mut self.board
    }

    fn edits(&self) -> &Edits {
        &self.edits
    }

    fn edits_mut(&mut self) -> &mut Edits {
        &mut self.edits
    }

    fn links(&self) -> bool {
        true
    }

    fn chosen(&self) -> Option<Id> {
        match self.selected.as_ref()? {
            GraphItem::Node(id) => Some(id.clone()),
            GraphItem::Link(_) => None,
        }
    }

    fn subject(&self) -> Option<Subject> {
        Some(match self.selected.clone()? {
            GraphItem::Node(id) => Subject::Part(id),
            GraphItem::Link(id) => Subject::Link(id),
        })
    }

    fn part_at(&self, at: [f32; 2], slack: f32) -> Option<Id> {
        match self.hit(at, slack)? {
            GraphItem::Node(id) => Some(id),
            GraphItem::Link(_) => None,
        }
    }

    fn room(&self, subject: &Subject) -> Option<[f32; 4]> {
        let [w, h] = self.node_size.get();
        match subject {
            Subject::Part(id) => {
                let [x, y] = self.node_of(id)?.at;
                Some([x, y, w, h])
            }
            Subject::Link(id) => {
                let lines = self.graph.lines([w, h], self.step.get());
                let ([x, y], _) = longest(lines.get(self.graph.link(id)?)?);
                Some([x - w / 4.0, y - h / 4.0, w / 2.0, h / 2.0])
            }
            _ => None,
        }
    }

    fn name_of(&self, id: &Id) -> String {
        self.node_of(id)
            .map_or_else(String::new, |node| node.name.clone())
    }

    fn full_name(&self, id: &Id, words: &GraphMessages) -> String {
        let name = self.name_of(id);
        match self.node_of(id).and_then(GraphNode::second_line) {
            Some(second) => fill(&words.in_group, &[("name", &name), ("group", second)]),
            None => name,
        }
    }

    fn texts(&self, subject: &Subject, words: &GraphMessages) -> [String; 2] {
        let text = |text: Option<&str>| text.unwrap_or_default().to_owned();
        match subject {
            Subject::Part(id) => {
                let second = self.node_of(id).and_then(GraphNode::second_line);
                [self.name_of(id), text(second)]
            }
            Subject::Link(id) => [text(self.link_of(id).and_then(GraphLink::name)), text(None)],
            _ => [words.new_node.clone(), text(None)],
        }
    }

    fn second(&self, subject: &Subject, words: &GraphMessages) -> Option<String> {
        (!matches!(subject, Subject::Link(_))).then(|| words.second_line.clone())
    }

    fn named(&self, subject: &Subject, name: &str, second: Option<&str>) -> Option<GraphChange> {
        if let Subject::Link(id) = subject {
            // No name and an empty one look the same.
            let same = self.link_of(id)?.name().unwrap_or_default() == name;
            return (!same).then(|| GraphChange::Label {
                id: id.clone(),
                label: (!name.is_empty()).then(|| name.to_owned()),
            });
        }
        if name.is_empty() {
            return None;
        }
        let detail = second.filter(|text| !text.is_empty()).map(str::to_owned);
        match subject {
            Subject::Part(id) => {
                let node = self.node_of(id)?;
                let same = node.name == name && node.detail == detail;
                (!same).then(|| GraphChange::Rename {
                    id: id.clone(),
                    name: name.to_owned(),
                    detail,
                })
            }
            Subject::New(near) => {
                let id = free_id("node", |id| self.graph.node(id).is_some());
                let place = self.free_place(near.as_ref());
                let mut node = GraphNode::new(id.as_str(), name, place);
                node.detail = detail;
                let link = near.as_ref().map(|near| self.linked(near, &id));
                Some(GraphChange::Add {
                    nodes: vec![(self.graph.nodes.len(), node)],
                    links: link.into_iter().collect(),
                })
            }
            _ => None,
        }
    }

    fn removed(&self, words: &GraphMessages) -> Option<(GraphChange, String)> {
        let (mut nodes, mut links) = (Vec::new(), Vec::new());
        let name = match self.selected.as_ref()? {
            GraphItem::Node(id) => {
                nodes.push(id.clone());
                self.name_of(id)
            }
            GraphItem::Link(id) => {
                links.push(id.clone());
                let link = self.link_of(id)?;
                let [from, to] = [&link.from, &link.to].map(|end| self.name_of(end));
                fill(&words.connection, &[("from", &from), ("to", &to)])
            }
        };
        Some((GraphChange::Remove { nodes, links }, name))
    }

    fn targets(&self, purpose: Purpose, from: &Id) -> Vec<Option<Id>> {
        let Some(own) = self.graph.node(from) else {
            return Vec::new();
        };
        let mut linked = vec![false; self.graph.nodes.len()];
        for link in &self.graph.out[own] {
            linked[self.graph.ends[*link][1]] = true;
        }
        let fits = |at: &usize| match purpose {
            Purpose::Link => *at != own && !linked[*at],
            Purpose::Unlink => linked[*at],
            Purpose::Place => false,
        };
        let fits = (0..linked.len()).filter(fits);
        fits.map(|at| Some(self.graph.nodes[at].id.clone()))
            .collect()
    }

    fn placed(&self, purpose: Purpose, from: &Id, spot: &Spot) -> Option<GraphChange> {
        match (purpose, spot) {
            (Purpose::Place, Spot::At(place)) => {
                let moves = self.node_of(from)?.at != *place;
                moves.then(|| GraphChange::Move(vec![(from.clone(), *place)]))
            }
            (Purpose::Link, Spot::End(to)) => Some(GraphChange::Add {
                nodes: Vec::new(),
                links: vec![self.linked(from, to)],
            }),
            (Purpose::Unlink, Spot::End(to)) => Some(GraphChange::Remove {
                nodes: Vec::new(),
                links: self.between(from, to),
            }),
            _ => None,
        }
    }

    fn landing(&self, carried: &Carried, words: &GraphMessages) -> Option<Landing> {
        let own = self.graph.node(&carried.id)?;
        if !carried.link {
            return Some(Landing {
                spot: Spot::At(self.carried_to(own, carried)),
                mark: None,
                said: String::new(),
                fits: true,
            });
        }
        let to = self.part_at(carried.at, 0.0)?;
        // Neither a link to itself nor the same one again.
        if to == carried.id || !self.between(&carried.id, &to).is_empty() {
            return None;
        }
        Some(Landing {
            mark: self.room(&Subject::Part(to.clone())),
            said: fill(&words.linked_to, &[("name", &self.name_of(&to))]),
            spot: Spot::End(to),
            fits: true,
        })
    }

    // The positions are those of the host, so that every point keeps its place, not only a node.
    fn steady(&self, _: Option<&GraphChange>) -> Option<Id> {
        None
    }

    fn follow(&self, change: &GraphChange) -> Option<Option<Id>> {
        match change {
            GraphChange::Add { nodes, .. } => nodes.first().map(|(_, node)| Some(node.id.clone())),
            _ => None,
        }
    }

    fn settle(&mut self, _: Option<(Id, [f32; 2])>, _: &Kit, tx: &mut Tx) {
        let (corner, size) = content(&self.graph, self.node_size.get());
        self.board.begin_at(corner);
        if let Some((point, there)) = self.stays.take() {
            self.board.pin(size, point, there, tx);
        }
    }

    fn stepped(&self, by: [f32; 2]) -> Option<GraphChange> {
        let id = self.chosen()?;
        let [x, y] = self.node_of(&id)?.at;
        let to = [x + by[0] * STEP, y + by[1] * STEP];
        Some(GraphChange::Move(vec![(id, to)]))
    }

    fn tools(&self, words: &GraphMessages) -> Vec<Tool<GraphChange>> {
        let chosen = self.chosen();
        let name = chosen.as_ref().map(|id| self.name_of(id));
        let tool = |part, label: &str, doing, keep| Tool {
            part,
            label: label.to_owned(),
            doing,
            keep,
        };
        let add = if chosen.is_some() {
            &words.add_linked
        } else {
            &words.add_node
        };
        let own = chosen.as_ref().and_then(|id| self.graph.node(id));
        let linked = own.filter(|at| !self.graph.out[*at].is_empty());
        let delete = self
            .removed(words)
            .map(|(change, name)| Doing::Change(change, fill(&words.removed, &[("name", &name)])));
        let step = |part, label, by| {
            let change = self.stepped(by).zip(name.as_ref());
            let doing = change
                .map(|(change, name)| Doing::Change(change, fill(&words.moved, &[("name", name)])));
            tool(part, label, doing, None)
        };
        let rename = self.subject().map(Doing::Name);
        let link = own.map(|_| Doing::Choose(Purpose::Link));
        let unlink = linked.map(|_| Doing::Choose(Purpose::Unlink));
        vec![
            tool("add", add, Some(Doing::Name(Subject::New(chosen))), Some(5)),
            tool("rename", &words.rename, rename, Some(2)),
            tool("link", &words.link_to, link, Some(3)),
            tool("unlink", &words.unlink, unlink, Some(0)),
            tool("delete", &words.delete, delete, Some(1)),
            step("left", &words.move_left, [-1.0, 0.0]),
            step("right", &words.move_right, [1.0, 0.0]),
            step("up", &words.move_up, [0.0, -1.0]),
            step("down", &words.move_down, [0.0, 1.0]),
        ]
    }
}

impl<S: 'static> Hands<S> {
    /// A press on the pane while the user edits. It says whether that took it.
    pub(super) fn edit_tap(&self, s: &mut S, tap: Tap, tx: &mut Tx) -> bool {
        if self.choose_at(s, tap.at, tx) {
            return true;
        }
        let state = (self.get_mut)(s);
        let hit = state.hit(tap.at, self.slack() / state.scale());
        if tap.twice && hit.is_none() {
            return false;
        }
        match state.subject() {
            Some(subject) if tap.twice && hit == state.selected => {
                self.start_naming(s, subject, tx)
            }
            _ => self.choose(s, hit, None, tx),
        }
        true
    }
}

impl<S: 'static> Hand<S> for Hands<S> {
    type State = GraphState;

    fn state<'a>(&self, s: &'a mut S) -> &'a mut GraphState {
        (self.get_mut)(s)
    }

    fn kit(&self) -> &Kit {
        &self.kit
    }

    fn edit(&self, s: &mut S, edit: GraphEdit<GraphChange>, tx: &mut Tx) {
        if let Some(host) = &self.edit {
            host(s, edit, tx);
        }
    }

    fn select(&self, s: &mut S, id: Option<Id>, tx: &mut Tx) {
        self.choose(s, id.map(GraphItem::Node), None, tx);
    }

    fn lost(&self, s: &mut S, tx: &mut Tx) {
        self.report(s, GraphEvent::Selected(None), tx);
    }

    fn tapped(&self, s: &mut S, tap: Tap, tx: &mut Tx) {
        self.tap(s, tap, tx);
    }

    fn slack(&self) -> f32 {
        editing::slack(self.kit(), measures(self.kit()).space.related)
    }
}
