//! Editing in a tree diagram: where a dragged card lands, and the changes of keys and buttons.

use rune::Tx;
use rune_kit::Kit;

use super::super::board::{Board, Tap};
use super::super::editing::{
    Carried, Doing, Edited, Edits, GraphEdit, Hand, Landing, Purpose, Spot, Subject, Tool,
};
use super::{Hands, TreeDiagramEvent, TreeDiagramState};
use crate::model::base::Id;
use crate::model::graph::{Tree, TreeChange};
use crate::view::messages::{GraphMessages, fill};

/// The part of a card at each side where a dragged one lands beside it, not below it.
const SIDE: f32 = 0.22;

fn optional(text: &str) -> Option<String> {
    (!text.is_empty()).then(|| text.to_owned())
}

impl TreeDiagramState {
    /// The entry that the pointer holds.
    pub(super) fn held(&self) -> Option<usize> {
        self.tree.position(&self.edits.held()?.id)
    }

    /// The entries of the row that an entry stands in, and its place among them.
    fn row(&self, at: usize) -> (&[usize], usize) {
        let row = match self.tree.parent(at) {
            Some(parent) => self.tree.children(parent),
            None => self.tree.roots(),
        };
        let own = row.iter().position(|n| *n == at);
        (row, own.unwrap_or_default())
    }

    fn id(&self, at: usize) -> Id {
        self.tree.items()[at].id().clone()
    }

    fn place(&self, at: usize, parent: Option<usize>, before: Option<usize>) -> TreeChange {
        TreeChange::Place {
            id: self.id(at),
            parent: parent.map(|at| self.id(at)),
            before: before.map(|at| self.id(at)),
        }
    }

    /// The change that moves the selected entry over its neighbour, and none at the end of the row.
    fn along_row(&self, at: usize, back: bool) -> Option<TreeChange> {
        let (row, own) = self.row(at);
        let before = if back {
            Some(row[own.checked_sub(1)?])
        } else {
            row.get(own + 1)?;
            row.get(own + 2).copied()
        };
        Some(self.place(at, self.tree.parent(at), before))
    }

    /// The change that moves the selected entry a level up, behind the one above it, or down, below the
    /// one before it.
    fn across_levels(&self, at: usize, up: bool) -> Option<TreeChange> {
        if up {
            let parent = self.tree.parent(at)?;
            let (row, own) = self.row(parent);
            let after = row.get(own + 1).copied();
            return Some(self.place(at, self.tree.parent(parent), after));
        }
        let (row, own) = self.row(at);
        Some(self.place(at, Some(row[own.checked_sub(1)?]), None))
    }

    /// The card near a point, and the side of it that the point is at: -1 before it, 1 after it.
    fn near(&self, at: [f32; 2], gap: f32) -> Option<(usize, i8)> {
        let places = self.places.borrow();
        let (card, places) = places.as_ref()?;
        let across = 1 - self.direction().along();
        let along = self.direction().along();
        places.cards().iter().find_map(|(n, place)| {
            let deep = at[along] - place[along];
            let far = at[across] - place[across];
            let wide = card[across];
            let within = deep >= 0.0 && deep <= card[along] && far >= -gap && far <= wide + gap;
            let side = if far < wide * SIDE {
                -1
            } else if far > wide * (1.0 - SIDE) {
                1
            } else {
                0
            };
            within.then_some((*n, side))
        })
    }

    /// A thin box in the gap beside a card.
    fn beside_card(&self, at: usize, after: bool, gap: f32) -> Option<[f32; 4]> {
        let (place, card) = self.place_of(at)?;
        let across = 1 - self.direction().along();
        let mut mark = [place[0], place[1], card[0], card[1]];
        mark[2 + across] = 0.0;
        mark[across] += if after { card[across] + gap } else { -gap };
        Some(mark)
    }
}

impl Edited for TreeDiagramState {
    type Model = Tree;

    fn key(&self) -> &str {
        &self.key
    }

    fn model(&self) -> &Tree {
        &self.tree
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
        false
    }

    fn chosen(&self) -> Option<Id> {
        self.selected().cloned()
    }

    fn part_at(&self, at: [f32; 2], _: f32) -> Option<Id> {
        self.card_at(at).map(|at| self.id(at))
    }

    fn room(&self, subject: &Subject) -> Option<[f32; 4]> {
        let Subject::Part(id) = subject else {
            return None;
        };
        let ([x, y], [w, h]) = self.place_of(self.tree.position(id)?)?;
        Some([x, y, w, h])
    }

    fn name_of(&self, id: &Id) -> String {
        let at = self.tree.position(id);
        at.map_or_else(String::new, |at| self.tree.items()[at].name().to_owned())
    }

    fn full_name(&self, id: &Id, words: &GraphMessages) -> String {
        let name = self.name_of(id);
        let at = self.tree.position(id);
        match at.and_then(|at| self.tree.items()[at].second_line()) {
            Some(second) => fill(&words.in_group, &[("name", &name), ("group", second)]),
            None => name,
        }
    }

    fn texts(&self, subject: &Subject, words: &GraphMessages) -> [String; 2] {
        let Subject::Part(id) = subject else {
            return [words.new_entry.clone(), String::new()];
        };
        let at = self.tree.position(id);
        let second = at.and_then(|at| self.tree.items()[at].second_line());
        [self.name_of(id), second.unwrap_or_default().to_owned()]
    }

    fn second(&self, _: &Subject, words: &GraphMessages) -> Option<String> {
        Some(words.second_line.clone())
    }

    fn named(&self, subject: &Subject, name: &str, second: Option<&str>) -> Option<TreeChange> {
        if name.is_empty() {
            return None;
        }
        let detail = second.and_then(optional);
        match subject {
            Subject::Part(id) => {
                let item = &self.tree.items()[self.tree.position(id)?];
                let same = item.name() == name && item.second_line() == detail.as_deref();
                (!same).then(|| TreeChange::Rename {
                    id: id.clone(),
                    name: name.to_owned(),
                    detail,
                })
            }
            Subject::New(near) => Some(self.tree.added(name, detail, near.as_ref())),
            _ => None,
        }
    }

    fn removed(&self, _: &GraphMessages) -> Option<(TreeChange, String)> {
        let id = self.chosen()?;
        let name = self.name_of(&id);
        Some((TreeChange::Remove(vec![id]), name))
    }

    fn targets(&self, _: Purpose, from: &Id) -> Vec<Option<Id>> {
        let Some(own) = self.tree.position(from) else {
            return Vec::new();
        };
        let parent = self.tree.parent(own);
        // Neither below itself nor where it is.
        let mut below = vec![false; self.tree.items().len()];
        let mut open = vec![own];
        while let Some(at) = open.pop() {
            below[at] = true;
            open.extend(self.tree.children(at));
        }
        let fits = (0..below.len()).filter(|at| !below[*at] && Some(*at) != parent);
        let top = parent.map(|_| None);
        top.into_iter()
            .chain(fits.map(|at| Some(self.id(at))))
            .collect()
    }

    fn placed(&self, _: Purpose, from: &Id, spot: &Spot) -> Option<TreeChange> {
        let (parent, before) = match spot {
            Spot::Within(parent) => (parent.clone(), None),
            Spot::Between(parent, before) => (parent.clone(), before.clone()),
            _ => return None,
        };
        Some(TreeChange::Place {
            id: from.clone(),
            parent,
            before,
        })
    }

    fn landing(&self, carried: &Carried, words: &GraphMessages) -> Option<Landing> {
        let own = self.tree.position(&carried.id)?;
        // Half of the room between two cards belongs to each of them.
        let gap = self.gap.get() / 2.0;
        let (at, side) = self.near(carried.at, gap)?;
        if at == own {
            return None;
        }
        let land = |spot, mark, text: &str| {
            Some(Landing {
                spot,
                mark,
                said: fill(text, &[("name", self.tree.items()[at].name())]),
                fits: true,
            })
        };
        if side == 0 {
            if self.tree.parent(own) == Some(at) {
                return None;
            }
            let id = self.id(at);
            let mark = self.room(&Subject::Part(id.clone()));
            return land(Spot::Within(Some(id)), mark, &words.goes_below);
        }
        let (row, place) = self.row(at);
        let same_row = self.tree.parent(at) == self.tree.parent(own);
        let after = side > 0;
        let neighbour = if after {
            row.get(place + 1)
        } else {
            place.checked_sub(1).map(|before| &row[before])
        };
        if same_row && neighbour == Some(&own) {
            return None;
        }
        let before = if after { neighbour.copied() } else { Some(at) };
        let parent = self.tree.parent(at).map(|at| self.id(at));
        let spot = Spot::Between(parent, before.map(|at| self.id(at)));
        let text = if after {
            &words.goes_after
        } else {
            &words.goes_before
        };
        land(spot, self.beside_card(at, after, gap), text)
    }

    fn steady(&self, change: Option<&TreeChange>) -> Option<Id> {
        let own = match change {
            Some(TreeChange::Add(new)) => new.first().and_then(|(_, item)| item.parent().cloned()),
            Some(TreeChange::Remove(ids)) => {
                let at = ids.first().and_then(|id| self.tree.position(id));
                at.and_then(|at| self.tree.parent(at)).map(|at| self.id(at))
            }
            Some(TreeChange::Place { id, parent, .. }) => {
                Some(parent.clone().unwrap_or_else(|| id.clone()))
            }
            Some(TreeChange::Rename { id, .. }) => Some(id.clone()),
            None => self.chosen(),
        };
        own.or_else(|| self.tree.roots().first().map(|at| self.id(*at)))
    }

    fn follow(&self, change: &TreeChange) -> Option<Option<Id>> {
        match change {
            TreeChange::Add(new) => Some(new.first().map(|(_, item)| item.id().clone())),
            TreeChange::Remove(ids) => {
                let at = ids.first().and_then(|id| self.tree.position(id))?;
                Some(self.tree.parent(at).map(|at| self.id(at)))
            }
            _ => None,
        }
    }

    fn settle(&mut self, steady: Option<(Id, [f32; 2])>, kit: &Kit, tx: &mut Tx) {
        let card = self.card.get();
        let size = self.places(card, kit).size();
        let steady = steady.and_then(|(id, there)| Some((self.tree.position(&id)?, there)));
        if let Some((at, there)) = steady
            && let Some((place, _)) = self.place_of(at)
        {
            self.board.pin(size, place, there, tx);
        }
    }

    fn stepped(&self, by: [f32; 2]) -> Option<TreeChange> {
        let at = self.selected?;
        let along = self.direction().along();
        if by[along] == 0.0 {
            self.along_row(at, by[1 - along] < 0.0)
        } else {
            self.across_levels(at, by[along] < 0.0)
        }
    }

    fn tools(&self, words: &GraphMessages) -> Vec<Tool<TreeChange>> {
        let chosen = self.chosen();
        let moved = chosen.as_ref().map(|id| {
            let name = self.name_of(id);
            fill(&words.moved, &[("name", &name)])
        });
        let shift = |back: bool| {
            let change = self.along_row(self.selected?, back)?;
            Some(Doing::Change(change, moved.clone()?))
        };
        let tool = |part, label: &str, doing, keep| Tool {
            part,
            label: label.to_owned(),
            doing,
            keep: Some(keep),
        };
        let add = if chosen.is_some() {
            &words.add_below
        } else {
            &words.add_entry
        };
        let delete = self
            .removed(words)
            .map(|(change, name)| Doing::Change(change, fill(&words.removed, &[("name", &name)])));
        let near = chosen.clone();
        vec![
            tool("add", add, Some(Doing::Name(Subject::New(near))), 5),
            tool(
                "rename",
                &words.rename,
                chosen.clone().map(|id| Doing::Name(Subject::Part(id))),
                3,
            ),
            tool(
                "place",
                &words.move_below,
                chosen.map(|_| Doing::Choose(Purpose::Place)),
                2,
            ),
            tool("earlier", &words.earlier, shift(true), 0),
            tool("later", &words.later, shift(false), 0),
            tool("delete", &words.delete, delete, 1),
        ]
    }
}

impl<S: 'static> Hand<S> for Hands<S> {
    type State = TreeDiagramState;

    fn state<'a>(&self, s: &'a mut S) -> &'a mut TreeDiagramState {
        (self.get_mut)(s)
    }

    fn kit(&self) -> &Kit {
        &self.kit
    }

    fn edit(&self, s: &mut S, edit: GraphEdit<TreeChange>, tx: &mut Tx) {
        if let Some(host) = &self.edit {
            host(s, edit, tx);
        }
    }

    fn select(&self, s: &mut S, id: Option<Id>, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let at = id.and_then(|id| state.tree.position(&id));
        // A closed entry above it opens, and what is open stays where it is.
        if let Some(parent) = at.and_then(|at| state.tree.parent(at))
            && state.folded[parent]
        {
            self.turn(s, parent, tx);
        }
        self.choose(s, at, tx);
    }

    fn lost(&self, s: &mut S, tx: &mut Tx) {
        self.report(s, TreeDiagramEvent::Selected(None), tx);
    }

    fn tapped(&self, s: &mut S, tap: Tap, tx: &mut Tx) {
        self.tap(s, tap, tx);
    }

    fn slack(&self) -> f32 {
        0.0
    }
}

impl<S: 'static> Hands<S> {
    /// What a double press does: it gives a name where the user edits, and opens otherwise.
    pub(super) fn open_or_name(&self, s: &mut S, tx: &mut Tx) {
        let id = (self.get_mut)(s).chosen();
        match id.filter(|_| self.edit.is_some()) {
            Some(id) => self.start_naming(s, Subject::Part(id), tx),
            None => {
                self.open(s, tx);
            }
        }
    }
}
