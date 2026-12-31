//! Editing in a large network: a node follows the pointer, links begin at a handle, and the changes of
//! keys and buttons.

use rune::Tx;
use rune_kit::Kit;

use super::super::board::{Board, Tap};
use super::super::editing::{
    self, Carried, Doing, Edited, Edits, GraphEdit, Hand, Landing, Purpose, Spot, Subject, Tool,
};
use super::{Hands, NetworkMapEvent, NetworkMapState};
use crate::model::base::Id;
use crate::model::graph::{Network, NetworkChange};
use crate::view::messages::{GraphMessages, fill};
use crate::view::tokens::measures;

/// How far an arrow key or a button moves a node.
const STEP: f32 = 24.0;

impl NetworkMapState {
    /// The node that the pointer holds, with where it is.
    pub(super) fn held(&self) -> Option<(usize, [f32; 2])> {
        let held = self.edits.held()?;
        let at = self.network.position(&held.id)?;
        Some((at, self.carried_to(at, held)?))
    }

    fn carried_to(&self, at: usize, held: &Carried) -> Option<[f32; 2]> {
        let [x, y] = self.network.middle(at)?;
        let by = [0, 1].map(|i| held.at[i] - held.from[i]);
        Some([x + by[0], y + by[1]])
    }

    fn id(&self, at: usize) -> Id {
        self.network.nodes()[at].id().clone()
    }

    fn group(&self, id: &Id) -> Option<String> {
        let node = &self.network.nodes()[self.network.position(id)?];
        node.group_name().map(str::to_owned)
    }
}

fn moved_to(id: Id, middle: [f32; 2]) -> NetworkChange {
    NetworkChange::Move {
        nodes: vec![(id, middle)],
        ways: Vec::new(),
    }
}

impl Edited for NetworkMapState {
    type Model = Network;

    fn key(&self) -> &str {
        &self.key
    }

    fn model(&self) -> &Network {
        &self.network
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
        self.selected().cloned()
    }

    fn part_at(&self, at: [f32; 2], slack: f32) -> Option<Id> {
        self.network.at(at, slack).map(|at| self.id(at))
    }

    fn room(&self, subject: &Subject) -> Option<[f32; 4]> {
        let Subject::Part(id) = subject else {
            return None;
        };
        let at = self.network.position(id)?;
        let ([x, y], w) = (self.network.middle(at)?, self.network.width(at)?);
        Some([x - w / 2.0, y - w / 2.0, w, w])
    }

    fn name_of(&self, id: &Id) -> String {
        let at = self.network.position(id);
        at.map_or_else(String::new, |at| self.network.nodes()[at].name().to_owned())
    }

    fn full_name(&self, id: &Id, words: &GraphMessages) -> String {
        let at = self.network.position(id);
        at.map_or_else(String::new, |at| self.name(at, words))
    }

    fn texts(&self, subject: &Subject, words: &GraphMessages) -> [String; 2] {
        let group = |id: &Id| self.group(id).unwrap_or_default();
        match subject {
            Subject::Part(id) => [self.name_of(id), group(id)],
            // Something new belongs to the group of what it is linked with.
            Subject::New(Some(near)) => [words.new_node.clone(), group(near)],
            _ => [words.new_node.clone(), String::new()],
        }
    }

    fn second(&self, _: &Subject, words: &GraphMessages) -> Option<String> {
        Some(words.group.clone())
    }

    fn named(&self, subject: &Subject, name: &str, second: Option<&str>) -> Option<NetworkChange> {
        if name.is_empty() {
            return None;
        }
        let group = second.filter(|text| !text.is_empty()).map(str::to_owned);
        match subject {
            Subject::Part(id) => {
                let same = self.name_of(id) == name && self.group(id) == group;
                (!same).then(|| NetworkChange::Rename {
                    id: id.clone(),
                    name: name.to_owned(),
                    group,
                })
            }
            Subject::New(near) => {
                let at = near.as_ref().and_then(|id| self.network.position(id));
                let at = at.and_then(|at| self.network.middle(at));
                let at = at.unwrap_or_else(|| self.board.middle());
                Some(self.network.added(name, group, near.as_ref(), at))
            }
            _ => None,
        }
    }

    fn removed(&self, _: &GraphMessages) -> Option<(NetworkChange, String)> {
        let id = self.chosen()?;
        let name = self.name_of(&id);
        let change = NetworkChange::Remove {
            nodes: vec![id],
            links: Vec::new(),
        };
        Some((change, name))
    }

    fn targets(&self, purpose: Purpose, from: &Id) -> Vec<Option<Id>> {
        let Some(own) = self.network.position(from) else {
            return Vec::new();
        };
        let near = self.network.neighbours(own);
        if purpose == Purpose::Unlink {
            return near.iter().map(|at| Some(self.id(*at))).collect();
        }
        let mut taken = vec![false; self.network.nodes().len()];
        taken[own] = true;
        for [start, end] in self.network.links() {
            taken[*end] |= *start == own;
        }
        let free = (0..taken.len()).filter(|at| !taken[*at]);
        free.map(|at| Some(self.id(at))).collect()
    }

    fn placed(&self, purpose: Purpose, from: &Id, spot: &Spot) -> Option<NetworkChange> {
        match (purpose, spot) {
            (Purpose::Place, Spot::At(middle)) => Some(moved_to(from.clone(), *middle)),
            (Purpose::Link, Spot::End(to)) => Some(self.network.linked(from, to)),
            (Purpose::Unlink, Spot::End(to)) => Some(NetworkChange::Remove {
                nodes: Vec::new(),
                links: self.network.links_between(from, to),
            }),
            _ => None,
        }
    }

    fn landing(&self, carried: &Carried, words: &GraphMessages) -> Option<Landing> {
        let own = self.network.position(&carried.id)?;
        if !carried.link {
            return Some(Landing {
                spot: Spot::At(self.carried_to(own, carried)?),
                mark: None,
                said: String::new(),
                fits: true,
            });
        }
        let slack = editing::LINK_SLACK / self.board.scale();
        let to = self.network.at(carried.at, slack)?;
        // Neither a link to itself nor the same one again.
        if to == own || self.network.directions(own, to)[0] {
            return None;
        }
        let id = self.id(to);
        Some(Landing {
            mark: self.room(&Subject::Part(id.clone())),
            said: fill(&words.linked_to, &[("name", &self.name_of(&id))]),
            spot: Spot::End(id),
            fits: true,
        })
    }

    fn steady(&self, change: Option<&NetworkChange>) -> Option<Id> {
        let touched = |id: &Id| match change {
            Some(NetworkChange::Move { nodes, .. }) => nodes.iter().any(|(moved, _)| moved == id),
            Some(NetworkChange::Remove { nodes, .. }) => nodes.contains(id),
            _ => false,
        };
        let mut nodes = self.network.nodes().iter().map(|node| node.id());
        nodes.find(|id| !touched(id)).cloned()
    }

    fn follow(&self, change: &NetworkChange) -> Option<Option<Id>> {
        match change {
            NetworkChange::Add { nodes, .. } => {
                nodes.first().map(|new| Some(new.node.id().clone()))
            }
            _ => None,
        }
    }

    fn settle(&mut self, steady: Option<(Id, [f32; 2])>, _: &Kit, tx: &mut Tx) {
        self.board.begin_at(self.network.origin());
        // After another arrangement all of it shows again.
        let steady = steady.filter(|_| !self.board.fresh());
        let corner = steady.and_then(|(id, there)| {
            let [x, y, ..] = self.room(&Subject::Part(id))?;
            Some(([x, y], there))
        });
        if let Some((corner, there)) = corner {
            self.board.pin(self.network.size(), corner, there, tx);
        }
    }

    fn stepped(&self, by: [f32; 2]) -> Option<NetworkChange> {
        let [x, y] = self.network.middle(self.selected?)?;
        let to = [x + by[0] * STEP, y + by[1] * STEP];
        Some(moved_to(self.chosen()?, to))
    }

    fn tools(&self, words: &GraphMessages) -> Vec<Tool<NetworkChange>> {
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
        let linked = self.selected.map(|at| self.network.neighbours(at).len());
        let delete = self
            .removed(words)
            .map(|(change, name)| Doing::Change(change, fill(&words.removed, &[("name", &name)])));
        let step = |part, label, by| {
            let change = self.stepped(by).zip(name.as_ref());
            let doing = change
                .map(|(change, name)| Doing::Change(change, fill(&words.moved, &[("name", name)])));
            tool(part, label, doing, None)
        };
        let rename = chosen.clone().map(|id| Doing::Name(Subject::Part(id)));
        let link = chosen.as_ref().map(|_| Doing::Choose(Purpose::Link));
        let unlink = linked.filter(|count| *count > 0);
        let unlink = unlink.map(|_| Doing::Choose(Purpose::Unlink));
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

impl<S: 'static> Hand<S> for Hands<S> {
    type State = NetworkMapState;

    fn state<'a>(&self, s: &'a mut S) -> &'a mut NetworkMapState {
        (self.get_mut)(s)
    }

    fn kit(&self) -> &Kit {
        &self.kit
    }

    fn edit(&self, s: &mut S, edit: GraphEdit<NetworkChange>, tx: &mut Tx) {
        if let Some(host) = &self.edit {
            host(s, edit, tx);
        }
    }

    fn select(&self, s: &mut S, id: Option<Id>, tx: &mut Tx) {
        let at = id.and_then(|id| (self.get_mut)(s).network.position(&id));
        self.choose(s, at, tx);
    }

    fn lost(&self, s: &mut S, tx: &mut Tx) {
        self.report(s, NetworkMapEvent::Selected(None), tx);
    }

    fn tapped(&self, s: &mut S, tap: Tap, tx: &mut Tx) {
        self.tap(s, tap, self.slack(), tx);
    }

    fn slack(&self) -> f32 {
        editing::slack(&self.kit, measures(&self.kit).space.related)
    }
}
