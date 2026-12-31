//! Editing in a topology: systems and groups go into other groups, connections begin at a handle, and
//! the changes of keys and buttons. Where everything stands follows from the groups.

use rune::Tx;
use rune_kit::Kit;

use super::super::board::{Board, Tap};
use super::super::editing::{
    self, Carried, Doing, Edited, Edits, GraphEdit, Hand, Landing, Purpose, Spot, Subject, Tool,
};
use super::{Hands, Pick, TopologyEvent, TopologyState};
use crate::model::base::Id;
use crate::model::graph::{Topology, TopologyChange};
use crate::view::messages::{GraphMessages, fill};
use crate::view::tokens::measures;

impl TopologyState {
    /// The part that the pointer holds.
    pub(super) fn held(&self) -> Option<usize> {
        self.topology.parts().position(&self.edits.held()?.id)
    }

    fn id(&self, at: usize) -> Id {
        self.topology.parts().items()[at].id().clone()
    }

    /// The group that something new belongs to: the selected one, or that of the selected system.
    fn group_for(&self, near: Option<&Id>) -> Option<Id> {
        let at = self.topology.parts().position(near?)?;
        self.group_around(at).map(|at| self.id(at))
    }

    /// A group itself, or the group of a system.
    fn group_around(&self, at: usize) -> Option<usize> {
        if self.topology.is_group(at) {
            Some(at)
        } else {
            self.topology.parts().parent(at)
        }
    }

    /// The innermost part at a point of the content.
    fn part_under(&self, at: [f32; 2]) -> Option<usize> {
        let boxes = self.boxes.borrow();
        let (_, boxes) = boxes.as_ref()?;
        let within =
            |[x, y, w, h]: [f32; 4]| at[0] >= x && at[0] <= x + w && at[1] >= y && at[1] <= y + h;
        let mut all = boxes.boxes().iter().rev();
        all.find(|(_, place)| within(*place)).map(|(at, _)| *at)
    }
}

impl Edited for TopologyState {
    type Model = Topology;

    fn key(&self) -> &str {
        &self.key
    }

    fn model(&self) -> &Topology {
        &self.topology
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
        match self.selected? {
            Pick::Part(at) => Some(self.id(at)),
            Pick::Link(_) => None,
        }
    }

    fn subject(&self) -> Option<Subject> {
        Some(match self.selected? {
            Pick::Part(at) => Subject::Part(self.id(at)),
            Pick::Link(at) => Subject::Link(self.topology.connections().get(at)?.id().clone()),
        })
    }

    fn part_at(&self, at: [f32; 2], slack: f32) -> Option<Id> {
        let part = match self.hit(at, slack)? {
            Pick::Part(at) => Some(at),
            // Only a choice looks through the lines; a press on one means it.
            Pick::Link(_) => self
                .part_under(at)
                .filter(|_| self.edits.choosing.is_some()),
        };
        part.map(|at| self.id(at))
    }

    fn room(&self, subject: &Subject) -> Option<[f32; 4]> {
        match subject {
            Subject::Part(id) => self.box_of(self.topology.parts().position(id)?),
            Subject::Link(id) => {
                let mut links = self.topology.connections().iter();
                self.room_of(Pick::Link(links.position(|link| link.id() == id)?))
            }
            _ => None,
        }
    }

    fn name_of(&self, id: &Id) -> String {
        let parts = self.topology.parts();
        let at = parts.position(id);
        at.map_or_else(String::new, |at| parts.items()[at].name().to_owned())
    }

    fn full_name(&self, id: &Id, words: &GraphMessages) -> String {
        let name = self.name_of(id);
        let parts = self.topology.parts();
        match parts.position(id).and_then(|at| parts.parent(at)) {
            Some(group) => {
                let group = parts.items()[group].name();
                fill(&words.in_group, &[("name", &name), ("group", group)])
            }
            None => name,
        }
    }

    fn texts(&self, subject: &Subject, words: &GraphMessages) -> [String; 2] {
        let name = match subject {
            Subject::Part(id) => self.name_of(id),
            Subject::Link(id) => {
                let mut links = self.topology.connections().iter();
                let link = links.find(|link| link.id() == id);
                let title = link.and_then(|link| link.title());
                title.unwrap_or_default().to_owned()
            }
            Subject::New(_) => words.new_system.clone(),
            Subject::NewGroup(_) => words.new_group.clone(),
        };
        [name, String::new()]
    }

    // The second line of a system comes with the reports of the host.
    fn second(&self, _: &Subject, _: &GraphMessages) -> Option<String> {
        None
    }

    fn named(&self, subject: &Subject, name: &str, _: Option<&str>) -> Option<TopologyChange> {
        if let Subject::Link(id) = subject {
            let mut links = self.topology.connections().iter();
            let link = links.find(|link| link.id() == id)?;
            // No name and an empty one look the same.
            let same = link.title().unwrap_or_default() == name;
            return (!same).then(|| TopologyChange::Label {
                id: id.clone(),
                name: (!name.is_empty()).then(|| name.to_owned()),
            });
        }
        if name.is_empty() {
            return None;
        }
        Some(match subject {
            Subject::New(near) => {
                let group = self.group_for(near.as_ref());
                self.topology.added_system(name, group.as_ref())
            }
            Subject::NewGroup(near) => {
                let group = self.group_for(near.as_ref());
                self.topology.added_group(name, group.as_ref())
            }
            Subject::Part(id) if self.name_of(id) != name => TopologyChange::Rename {
                id: id.clone(),
                name: name.to_owned(),
            },
            _ => return None,
        })
    }

    fn removed(&self, words: &GraphMessages) -> Option<(TopologyChange, String)> {
        let (mut parts, mut connections) = (Vec::new(), Vec::new());
        let name = match self.selected? {
            Pick::Part(at) => {
                parts.push(self.id(at));
                self.name_of(&self.id(at))
            }
            Pick::Link(at) => {
                let link = self.topology.connections().get(at)?;
                connections.push(link.id().clone());
                let [from, to] = [link.from(), link.to()].map(|end| self.name_of(end));
                fill(&words.connection, &[("from", &from), ("to", &to)])
            }
        };
        Some((TopologyChange::Remove { parts, connections }, name))
    }

    fn targets(&self, purpose: Purpose, from: &Id) -> Vec<Option<Id>> {
        let parts = self.topology.parts();
        let Some(own) = parts.position(from) else {
            return Vec::new();
        };
        let around = parts.parent(own);
        // What the part or something in it is connected with cannot hold it.
        let mut linked = vec![false; parts.items().len()];
        for link in 0..self.topology.connections().len() {
            let [a, b] = self.topology.ends(link).unwrap_or([own; 2]);
            for (end, other) in [(a, b), (b, a)] {
                if end == own || self.topology.holds(own, end) {
                    linked[other] = true;
                }
            }
        }
        let open = |at: usize| {
            let mut around = std::iter::successors(Some(at), |at| parts.parent(*at));
            !around.any(|at| linked[at])
        };
        let apart = |at: &usize| *at != own && !self.topology.holds(own, *at);
        let fits = (0..parts.items().len()).filter(apart).filter(|at| {
            if purpose == Purpose::Link {
                !self.topology.holds(*at, own)
            } else {
                self.topology.is_group(*at) && Some(*at) != around && open(*at)
            }
        });
        let top = around.filter(|_| purpose == Purpose::Place).map(|_| None);
        let fits = fits.map(|at| Some(self.id(at)));
        top.into_iter().chain(fits).collect()
    }

    fn placed(&self, purpose: Purpose, from: &Id, spot: &Spot) -> Option<TopologyChange> {
        match (purpose, spot) {
            (Purpose::Place, Spot::Within(within)) => Some(TopologyChange::Place {
                id: from.clone(),
                within: within.clone(),
            }),
            (Purpose::Link, Spot::End(to)) => Some(self.topology.connected(from, to)),
            _ => None,
        }
    }

    fn landing(&self, carried: &Carried, words: &GraphMessages) -> Option<Landing> {
        let parts = self.topology.parts();
        let own = parts.position(&carried.id)?;
        let under = self.part_under(carried.at);
        // Over itself nothing happens.
        if under.is_some_and(|at| at == own || self.topology.holds(own, at)) {
            return None;
        }
        if carried.link {
            let to = under.filter(|at| !self.topology.holds(*at, own))?;
            let id = self.id(to);
            return Some(Landing {
                mark: self.box_of(to),
                said: fill(&words.linked_to, &[("name", &self.name_of(&id))]),
                spot: Spot::End(id),
                fits: true,
            });
        }
        let group = under.and_then(|at| self.group_around(at));
        if group == parts.parent(own) {
            return None;
        }
        Some(Landing {
            mark: group.and_then(|at| self.box_of(at)),
            said: match group {
                Some(at) => fill(&words.goes_into, &[("name", parts.items()[at].name())]),
                None => words.top_level.clone(),
            },
            spot: Spot::Within(group.map(|at| self.id(at))),
            fits: true,
        })
    }

    fn steady(&self, change: Option<&TopologyChange>) -> Option<Id> {
        let parts = self.topology.parts();
        let gone = match change {
            Some(TopologyChange::Remove { parts, .. }) => parts.first(),
            _ => None,
        };
        let gone = gone.and_then(|id| parts.position(id));
        let own = match change {
            Some(TopologyChange::Place { id, within }) => {
                Some(within.clone().unwrap_or_else(|| id.clone()))
            }
            _ if gone.is_some() => gone.and_then(|at| parts.parent(at)).map(|at| self.id(at)),
            _ => self.chosen(),
        };
        own.or_else(|| {
            let mut stays = parts.roots().iter().filter(|at| Some(**at) != gone);
            stays.next().map(|at| self.id(*at))
        })
    }

    fn follow(&self, change: &TopologyChange) -> Option<Option<Id>> {
        let parts = self.topology.parts();
        match change {
            TopologyChange::Add {
                groups, systems, ..
            } => {
                let systems = systems.iter().map(|(_, system)| system.id());
                let mut new = systems.chain(groups.iter().map(|(_, group)| group.id()));
                new.next().map(|id| Some(id.clone()))
            }
            TopologyChange::Remove { parts: gone, .. } => {
                let at = parts.position(gone.first()?)?;
                Some(parts.parent(at).map(|at| self.id(at)))
            }
            _ => None,
        }
    }

    fn settle(&mut self, steady: Option<(Id, [f32; 2])>, kit: &Kit, tx: &mut Tx) {
        let size = self.boxes(kit).size();
        let place = steady.and_then(|(id, there)| {
            let [x, y, ..] = self.box_of(self.topology.parts().position(&id)?)?;
            Some(([x, y], there))
        });
        if let Some((place, there)) = place {
            self.board.pin(size, place, there, tx);
        }
    }

    // Where a system stands follows from its group, so there is nothing to push.
    fn stepped(&self, _: [f32; 2]) -> Option<TopologyChange> {
        None
    }

    fn tools(&self, words: &GraphMessages) -> Vec<Tool<TopologyChange>> {
        let chosen = self.chosen();
        let tool = |part, label: &str, doing, keep| Tool {
            part,
            label: label.to_owned(),
            doing,
            keep: Some(keep),
        };
        let choose = |purpose| chosen.as_ref().map(|_| Doing::Choose(purpose));
        let delete = self
            .removed(words)
            .map(|(change, name)| Doing::Change(change, fill(&words.removed, &[("name", &name)])));
        let (system, group) = (
            Doing::Name(Subject::New(chosen.clone())),
            Doing::Name(Subject::NewGroup(chosen.clone())),
        );
        let rename = self.subject().map(Doing::Name);
        vec![
            tool("add", &words.add_system, Some(system), 5),
            tool("add-group", &words.add_group, Some(group), 0),
            tool("rename", &words.rename, rename, 2),
            tool("link", &words.link_to, choose(Purpose::Link), 3),
            tool("place", &words.move_into, choose(Purpose::Place), 1),
            tool("delete", &words.delete, delete, 1),
        ]
    }
}

impl<S: 'static> Hand<S> for Hands<S> {
    type State = TopologyState;

    fn state<'a>(&self, s: &'a mut S) -> &'a mut TopologyState {
        (self.get_mut)(s)
    }

    fn kit(&self) -> &Kit {
        &self.kit
    }

    fn edit(&self, s: &mut S, edit: GraphEdit<TopologyChange>, tx: &mut Tx) {
        if let Some(host) = &self.edit {
            host(s, edit, tx);
        }
    }

    fn select(&self, s: &mut S, id: Option<Id>, tx: &mut Tx) {
        let at = id.and_then(|id| (self.get_mut)(s).topology.parts().position(&id));
        self.choose(s, at.map(Pick::Part), tx);
    }

    fn lost(&self, s: &mut S, tx: &mut Tx) {
        self.report(s, TopologyEvent::Selected(None), tx);
    }

    fn tapped(&self, s: &mut S, tap: Tap, tx: &mut Tx) {
        self.tap(s, tap, self.slack(), tx);
    }

    fn slack(&self) -> f32 {
        editing::slack(&self.kit, measures(&self.kit).space.control)
    }
}
