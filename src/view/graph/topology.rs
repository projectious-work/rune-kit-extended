//! [`TopologyView`]: systems, their groups, connections and states (`topology-view@v2`).

mod editing;
#[cfg(feature = "marks")]
mod marked;

use crate::view::tokens::Readable;
use std::cell::RefCell;
use std::rc::Rc;

use rune::{El, Key, KeyEvent, LiveRegion, Tx, TxHandler, col, row, text};
use rune_kit::{Button, ButtonVariant, Kit, glyphs};

use super::board::{self, Board, Reach, Start, Tap};
use super::editing::{Edited, Edits, GraphEdit, Hand, slack as slack_of};
use super::editing_view;
use super::listing::{PAGE, columns, pages};
use super::pane;
use super::systems::{self, Systems, sign, word};
use crate::model::base::{Id, Loadable, effort};
use crate::model::graph::{Boxes, EditHistory, Health, Topology, TopologyChange};
use crate::view::messages::{GraphMessages, fill};
use crate::view::patterns::{Act, FoldedLine, StatePanel, ToolItem, loadable};
use crate::view::tokens::{caption, measures};

/// What is selected in a [`TopologyView`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TopologySelection {
    /// A system or a group.
    Part(Id),
    /// A connection.
    Connection(Id),
}

/// What a user did in a [`TopologyView`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TopologyEvent {
    /// Something else is selected, or nothing.
    Selected(Option<TopologySelection>),
    /// The selected part or connection was opened, by Enter or a double press.
    Activated(TopologySelection),
    /// A group shows what is in it now, or hides it.
    Folded {
        /// The group.
        id: Id,
        /// Whether what is in it is hidden.
        folded: bool,
    },
    /// The buttons opened all groups, or closed them (`true`).
    FoldedAll(bool),
    /// Only what is not in order shows now, or everything.
    OnlyProblems(bool),
}

/// The same as [`TopologySelection`], by position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Pick {
    Part(usize),
    Link(usize),
}

/// What a [`TopologyView`] shows and how it is looked at. The host owns it.
#[derive(Debug)]
pub struct TopologyState {
    key: String,
    topology: Topology,
    board: Board,
    folded: Vec<bool>,
    only_problems: bool,
    selected: Option<Pick>,
    /// What the host selected last; the first look shows it.
    aim: Option<Pick>,
    page: usize,
    /// The places as last computed, with the height of a system that they are for.
    boxes: RefCell<Option<(f32, Rc<Boxes>)>>,
    edits: Edits,
}

impl TopologyState {
    /// A state without systems; `key` is unique in the window.
    pub fn new(key: impl Into<String>) -> TopologyState {
        TopologyState {
            key: key.into(),
            topology: Topology::default(),
            board: Board::default(),
            folded: Vec::new(),
            only_problems: false,
            selected: None,
            aim: None,
            page: 0,
            boxes: RefCell::new(None),
            edits: Edits::default(),
        }
    }

    /// Shows this topology, for example with the states of the last report. What is still there stays
    /// selected and open or closed, and the view stays where it is unless parts came or went.
    pub fn set_topology(&mut self, topology: Topology) {
        let ids = |t: &Topology| -> Vec<(Id, Option<Id>)> {
            let items = t.parts().items().iter();
            let items = items.map(|i| (i.id().clone(), i.parent().cloned()));
            items.collect()
        };
        if ids(&self.topology) != ids(&topology) {
            self.board.forget();
        }
        self.edits.steps = [false; 2];
        self.replace(topology);
        self.page = 0;
    }

    /// Shows the topology of this history, and whether there are steps to undo and redo. Unlike with
    /// [`Self::set_topology`], the view stays where it is also where parts came or went. A new report
    /// goes into the history first, with [`EditHistory::revise`] and [`Topology::take_report`].
    pub fn show(&mut self, history: &EditHistory<Topology>) {
        self.edits.steps = [history.can_undo(), history.can_redo()];
        if self.topology != *history.now() {
            self.replace(history.now().clone());
        }
    }

    fn replace(&mut self, topology: Topology) {
        let selected = self.selected();
        let old = std::mem::replace(&mut self.topology, topology);
        let parts = self.topology.parts();
        let was = |id: &Id| old.parts().position(id).is_some_and(|at| self.folded[at]);
        let folded = parts.items().iter().map(|item| was(item.id()));
        let folded: Vec<bool> = folded.collect();
        self.folded = folded;
        self.boxes.replace(None);
        self.edits
            .clean(|id| self.topology.parts().position(id).is_some());
        self.selected = selected.and_then(|s| self.find(&s));
        self.aim = self.aim.and(self.selected);
        self.page = self.page.min(self.listed().len().saturating_sub(1) / PAGE);
    }

    /// The topology that shows.
    pub fn topology(&self) -> &Topology {
        &self.topology
    }

    fn find(&self, selection: &TopologySelection) -> Option<Pick> {
        match selection {
            TopologySelection::Part(id) => self.topology.parts().position(id).map(Pick::Part),
            TopologySelection::Connection(id) => {
                let mut links = self.topology.connections().iter();
                links.position(|link| link.id() == id).map(Pick::Link)
            }
        }
    }

    fn named(&self, pick: Pick) -> Option<TopologySelection> {
        Some(match pick {
            Pick::Part(at) => {
                TopologySelection::Part(self.topology.parts().items().get(at)?.id().clone())
            }
            Pick::Link(at) => {
                TopologySelection::Connection(self.topology.connections().get(at)?.id().clone())
            }
        })
    }

    /// What is selected.
    pub fn selected(&self) -> Option<TopologySelection> {
        self.named(self.selected?)
    }

    /// Selects a part or a connection for the host, or nothing, and opens the groups that hide it.
    pub fn select(&mut self, selection: Option<&TopologySelection>) {
        self.selected = selection.and_then(|s| self.find(s));
        self.aim = self.selected;
        self.page = 0;
        self.open_way();
    }

    /// Opens the groups that hide what is selected.
    fn open_way(&mut self) {
        let ends = match self.selected {
            Some(Pick::Part(at)) => vec![at],
            Some(Pick::Link(at)) => self.topology.ends(at).map_or(vec![], |e| e.to_vec()),
            None => return,
        };
        for end in ends {
            let mut above = self.topology.parts().parent(end);
            while let Some(at) = above {
                if std::mem::take(&mut self.folded[at]) {
                    self.boxes.replace(None);
                }
                above = self.topology.parts().parent(at);
            }
        }
        if self.only_problems && self.hides_selected() {
            self.only_problems = false;
            self.boxes.replace(None);
        }
    }

    fn hides_selected(&self) -> bool {
        match self.selected {
            Some(Pick::Part(at)) if self.topology.is_group(at) => {
                let inside = (0..self.folded.len()).filter(|n| self.topology.holds(at, *n));
                !inside.into_iter().any(|n| self.shows(n))
            }
            Some(Pick::Part(at)) => !self.shows(at),
            Some(Pick::Link(at)) => {
                let ends = self.topology.ends(at);
                ends.is_some_and(|ends| ends.iter().any(|end| !self.shows(*end)))
            }
            None => false,
        }
    }

    /// Whether a system shows under the filter.
    fn shows(&self, at: usize) -> bool {
        let links = self.topology.connections().iter().enumerate();
        let mut bad = links.filter(|(_, link)| link.health().is_problem());
        !self.only_problems
            || self.topology.health(at).is_problem()
            || bad.any(|(n, _)| self.topology.ends(n).is_some_and(|ends| ends.contains(&at)))
    }

    /// Whether only what is not in order shows.
    pub fn only_problems(&self) -> bool {
        self.only_problems
    }

    /// Shows only the systems that are not in order and the ends of such connections, or everything.
    pub fn set_only_problems(&mut self, only: bool) {
        if self.only_problems != only {
            self.only_problems = only;
            self.page = 0;
            self.forget();
            if self.hides_selected() {
                self.selected = None;
            }
        }
    }

    /// Shows or hides what is in a group; an unknown one changes nothing.
    pub fn set_folded(&mut self, id: &Id, folded: bool) {
        if let Some(at) = self.topology.parts().position(id) {
            self.folded[at] = folded && self.can_fold(at);
            self.keep_selection();
            self.forget();
        }
    }

    /// Opens or closes every group.
    pub fn fold_all(&mut self, folded: bool) {
        for at in 0..self.folded.len() {
            self.folded[at] = folded && self.can_fold(at);
        }
        self.keep_selection();
        self.forget();
    }

    /// Whether what is in a group is hidden.
    pub fn is_folded(&self, id: &Id) -> bool {
        let at = self.topology.parts().position(id);
        at.is_some_and(|at| self.folded[at])
    }

    /// The scale of the view; 1 is the natural size.
    pub fn scale(&self) -> f32 {
        self.board.scale()
    }

    /// Shows the overview map or hides it; `None` shows it where there is room and part of the
    /// drawing lies outside of the pane.
    pub fn set_overview(&mut self, shows: Option<bool>) {
        self.board.set_overview(shows);
    }

    fn can_fold(&self, at: usize) -> bool {
        self.topology.is_group(at) && self.topology.parts().below(at) > 0
    }

    fn forget(&mut self) {
        self.board.forget();
        self.boxes.replace(None);
    }

    /// Moves a selection that a closed group hides to that group.
    fn keep_selection(&mut self) {
        let Some(Pick::Part(at)) = self.selected else {
            return;
        };
        let mut above = self.topology.parts().parent(at);
        while let Some(at) = above {
            if self.folded[at] {
                self.selected = Some(Pick::Part(at));
            }
            above = self.topology.parts().parent(at);
        }
    }

    fn boxes(&self, kit: &Kit) -> Rc<Boxes> {
        let sizes = systems::sizes(kit);
        if let Some((high, boxes)) = &*self.boxes.borrow()
            && *high == sizes.system[1]
        {
            return Rc::clone(boxes);
        }
        let mut shown: Vec<bool> = (0..self.folded.len())
            .map(|at| !self.only_problems || self.topology.health(at).is_problem())
            .collect();
        for (at, link) in self.topology.connections().iter().enumerate() {
            if let Some(ends) = self
                .topology
                .ends(at)
                .filter(|_| link.health().is_problem())
            {
                for end in ends {
                    shown[end] = true;
                }
            }
        }
        let boxes = self
            .topology
            .arranged(|at| self.folded[at], |at| shown[at], sizes);
        // Only sizes that are no numbers are refused.
        let boxes = Rc::new(boxes.unwrap_or_default());
        self.boxes
            .replace(Some((sizes.system[1], Rc::clone(&boxes))));
        boxes
    }

    fn box_of(&self, at: usize) -> Option<[f32; 4]> {
        let boxes = self.boxes.borrow();
        let (_, boxes) = boxes.as_ref()?;
        let found = boxes.boxes().iter().find(|(n, _)| *n == at)?;
        Some(found.1)
    }

    /// The part of the drawing that something takes, as last computed.
    fn room_of(&self, pick: Pick) -> Option<[f32; 4]> {
        match pick {
            Pick::Part(at) => self.box_of(at),
            Pick::Link(at) => {
                let boxes = self.boxes.borrow();
                let (_, boxes) = boxes.as_ref()?;
                let mut lines = boxes.lines().iter();
                let line = lines.find(|line| line.connections.contains(&at))?;
                let (mut low, mut high) = ([f32::MAX; 2], [f32::MIN; 2]);
                for point in &line.points {
                    for i in 0..2 {
                        low[i] = low[i].min(point[i]);
                        high[i] = high[i].max(point[i]);
                    }
                }
                Some([low[0], low[1], high[0] - low[0], high[1] - low[1]])
            }
        }
    }

    fn reveal(&mut self, tx: &mut Tx) {
        if let Some(place) = self.selected.and_then(|pick| self.room_of(pick)) {
            self.board.reveal(place, tx);
        }
    }

    /// Opens or closes a group for the user: its corner stays where it is in the pane.
    fn turn(&mut self, at: usize, kit: &Kit, tx: &mut Tx) {
        let before = self.box_of(at);
        self.board.still(tx);
        self.folded[at] = !self.folded[at];
        self.keep_selection();
        self.boxes.replace(None);
        let Some([x, y, ..]) = before else {
            return;
        };
        let there = self.board.place([x, y]);
        let size = self.boxes(kit).size();
        if let Some([x, y, w, h]) = self.box_of(at) {
            self.board.pin(size, [x, y], there, tx);
            self.board.reveal([x, y, w, h], tx);
        }
    }

    /// The place of the system that needs a look most, or of the closed group around it.
    fn worst_place(&self, boxes: &Boxes) -> Option<[f32; 4]> {
        let whole = |at: usize| !self.topology.is_group(at) || self.folded[at];
        Health::ALL.iter().filter(|h| h.is_problem()).find_map(|h| {
            let mut all = boxes.boxes().iter();
            all.find(|(at, _)| whole(*at) && self.topology.health(*at) == *h)
                .map(|(_, place)| *place)
        })
    }

    /// Takes the sizes of this build. A large drawing starts large enough to read.
    fn look(&self, boxes: &Boxes, viewport: [f32; 2], kit: &Kit) {
        let first = boxes.boxes().first().map_or([0.0; 4], |(_, place)| *place);
        let aim = self.aim.and_then(|pick| self.room_of(pick));
        let aim = aim.or_else(|| self.worst_place(boxes));
        let least = pane::least(viewport, kit);
        let padding = measures(kit).space.section;
        // The first look begins at the left where what matters shows from there too.
        let room = (viewport[0] - 2.0 * padding) / least;
        let toward = match aim {
            Some([x, y, w, h]) if x + w <= room => [0.0, y + h / 2.0],
            Some([x, y, w, h]) => [x + w / 2.0, y + h / 2.0],
            None => [0.0, first[1] + first[3] / 2.0],
        };
        let start = Start {
            least,
            toward,
            grows: false,
        };
        self.board
            .measure(boxes.size(), viewport, padding, Some(start));
    }

    /// The innermost part at a point of the content, or else the connection that is near.
    fn hit(&self, at: [f32; 2], slack: f32) -> Option<Pick> {
        let boxes = self.boxes.borrow();
        let (_, boxes) = boxes.as_ref()?;
        let within =
            |[x, y, w, h]: [f32; 4]| at[0] >= x && at[0] <= x + w && at[1] >= y && at[1] <= y + h;
        let mut found = boxes.boxes().iter().rev();
        let part = found.find(|(_, place)| within(*place)).map(|(n, _)| *n);
        // A line runs over the groups, but behind the systems.
        let open = part.is_none_or(|at| self.can_fold(at) && !self.folded[at]);
        let line = open.then(|| {
            let near = boxes.lines().iter().map(|line| {
                let away = line.points.windows(2).map(|p| distance(at, p[0], p[1]));
                (away.fold(f32::MAX, f32::min), line)
            });
            let near = near.filter(|(away, _)| *away <= slack);
            near.min_by(|a, b| a.0.total_cmp(&b.0))
        });
        match line.flatten() {
            Some((_, line)) => self.worst(&line.connections).map(Pick::Link),
            None => part.map(Pick::Part),
        }
    }

    /// The connection in the worst state, the first of them.
    fn worst(&self, links: &[usize]) -> Option<usize> {
        let all = self.topology.connections();
        links.iter().copied().rev().max_by_key(|l| all[*l].health())
    }

    /// The part that stands nearest in a direction and shows; not one around or in this one.
    fn beside(&self, at: usize, axis: usize, back: bool) -> Option<usize> {
        let boxes = self.boxes.borrow();
        let (_, boxes) = boxes.as_ref()?;
        let middle = |[x, y, w, h]: [f32; 4]| [x + w / 2.0, y + h / 2.0];
        let from = middle(self.box_of(at)?);
        let open = |n: usize| self.can_fold(n) && !self.folded[n];
        let others = boxes
            .boxes()
            .iter()
            .filter(|(n, _)| !open(*n) && *n != at && !self.topology.holds(at, *n));
        let ahead = others.filter_map(|(n, place)| {
            let to = middle(*place);
            let along = (to[axis] - from[axis]) * if back { -1.0 } else { 1.0 };
            let across = (to[1 - axis] - from[1 - axis]).abs();
            (along > 1.0).then_some((along + 2.0 * across, *n))
        });
        ahead.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, n)| n)
    }

    /// A part in words: its name, second line and state, and for a group how many are in each state.
    fn say(&self, at: usize, words: &GraphMessages) -> String {
        let Some(item) = self.topology.parts().items().get(at) else {
            return String::new();
        };
        if self.topology.is_group(at) {
            let counts = Health::ALL.map(|h| (h, self.topology.count(at, h)));
            let counts = counts.iter().filter(|(_, count)| *count > 0);
            let counts: Vec<_> = counts.map(|(h, n)| count_of(*h, *n, words)).collect();
            return std::iter::once(item.name().to_owned())
                .chain(counts)
                .collect::<Vec<_>>()
                .join(", ");
        }
        let name = match item.second_line() {
            Some(detail) => format!("{}, {detail}", item.name()),
            None => item.name().to_owned(),
        };
        let state = word(self.topology.health(at), words);
        fill(&words.with_state, &[("name", &name), ("state", state)])
    }

    /// A connection in words.
    fn say_link(&self, at: usize, words: &GraphMessages) -> String {
        let link = self.topology.connections().get(at);
        let Some((link, ends)) = link.zip(self.topology.ends(at)) else {
            return String::new();
        };
        let [from, to] = ends.map(|end| self.topology.parts().items()[end].name());
        let name = match link.title() {
            Some(name) => {
                let with = [("from", from), ("to", to), ("name", name)];
                fill(&words.named_connection, &with)
            }
            None => fill(&words.connection, &[("from", from), ("to", to)]),
        };
        let state = word(link.health(), words);
        fill(&words.with_state, &[("name", &name), ("state", state)])
    }

    fn describe(&self, pick: Pick, words: &GraphMessages) -> String {
        match pick {
            Pick::Part(at) => self.say(at, words),
            Pick::Link(at) => self.say_link(at, words),
        }
    }

    fn health_of(&self, pick: Pick) -> Health {
        match pick {
            Pick::Part(at) => self.topology.health(at),
            Pick::Link(at) => {
                let link = self.topology.connections().get(at);
                link.map_or(Health::Unknown, |link| link.health())
            }
        }
    }

    /// The systems and connections that are not in order, the worst first.
    fn problems(&self) -> Vec<Pick> {
        let parts = (0..self.folded.len()).filter(|at| !self.topology.is_group(*at));
        let links = 0..self.topology.connections().len();
        let all = parts.map(Pick::Part).chain(links.map(Pick::Link));
        let mut bad: Vec<_> = all.filter(|p| self.health_of(*p).is_problem()).collect();
        bad.sort_by_key(|pick| std::cmp::Reverse(self.health_of(*pick)));
        bad
    }

    /// What the list shows: the problems, or what the selection is connected with.
    fn listed(&self) -> Vec<Pick> {
        match self.selected {
            None => self.problems(),
            Some(Pick::Link(at)) => {
                let ends = self.topology.ends(at).unwrap_or_default();
                ends.map(Pick::Part).to_vec()
            }
            Some(Pick::Part(at)) => {
                let near = |end: &usize| *end == at || self.topology.holds(at, *end);
                let leaves = |link: &usize| {
                    let ends = self.topology.ends(*link).unwrap_or_default();
                    ends.iter().any(near)
                };
                let links = (0..self.topology.connections().len()).filter(leaves);
                links.map(Pick::Link).collect()
            }
        }
    }

    fn summary(&self, words: &GraphMessages) -> String {
        if let Some(pick) = self.selected {
            return self.describe(pick, words);
        }
        let counts = Health::ALL.map(|h| (h, self.topology.total(h)));
        let counts = counts.iter().filter(|(_, count)| *count > 0);
        let counts: Vec<_> = counts.map(|(h, n)| count_of(*h, *n, words)).collect();
        counts.join(", ")
    }
}

fn count_of(health: Health, count: usize, words: &GraphMessages) -> String {
    let with = [
        ("count", count.to_string()),
        ("state", word(health, words).into()),
    ];
    fill(
        &words.state_count,
        &with.each_ref().map(|(n, v)| (*n, v.as_str())),
    )
}

/// How far a point is from the line between two others.
fn distance([x, y]: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let along = [b[0] - a[0], b[1] - a[1]];
    let long = along[0] * along[0] + along[1] * along[1];
    let t = ((x - a[0]) * along[0] + (y - a[1]) * along[1]) / long.max(f32::EPSILON);
    let t = t.clamp(0.0, 1.0);
    (x - a[0] - along[0] * t).hypot(y - a[1] - along[1] * t)
}

type Get<S> = Rc<dyn Fn(&S) -> &TopologyState>;
type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut TopologyState>;
type Report<S> = Rc<dyn Fn(&mut S, TopologyEvent, &mut Tx)>;
type Edit<S> = Rc<dyn Fn(&mut S, GraphEdit<TopologyChange>, &mut Tx)>;

/// What the handlers of one build share.
struct Hands<S> {
    get_mut: GetMut<S>,
    report: Option<Report<S>>,
    edit: Option<Edit<S>>,
    kit: Rc<Kit>,
}

impl<S> Clone for Hands<S> {
    fn clone(&self) -> Hands<S> {
        Hands {
            get_mut: Rc::clone(&self.get_mut),
            report: self.report.clone(),
            edit: self.edit.clone(),
            kit: Rc::clone(&self.kit),
        }
    }
}

impl<S: 'static> Hands<S> {
    fn report(&self, s: &mut S, event: TopologyEvent, tx: &mut Tx) {
        if let Some(report) = &self.report {
            report(s, event, tx);
        }
    }

    fn choose(&self, s: &mut S, pick: Option<Pick>, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if state.selected == pick {
            return;
        }
        tx.instant();
        state.selected = pick;
        // What shows below the pane changes its height; the drawing must not jump with it.
        state.board.still(tx);
        state.page = 0;
        // From the list a hidden part can be chosen.
        state.open_way();
        if state.boxes.borrow().is_none() {
            let size = state.boxes(&self.kit).size();
            state.board.pin(size, [0.0; 2], [0.0; 2], tx);
        }
        state.reveal(tx);
        let said = state.summary(&self.kit.ext::<GraphMessages>());
        tx.announce(said, LiveRegion::Polite);
        let selected = state.selected();
        self.report(s, TopologyEvent::Selected(selected), tx);
    }

    fn open(&self, s: &mut S, tx: &mut Tx) -> bool {
        let Some(selected) = (self.get_mut)(s).selected() else {
            return false;
        };
        self.report(s, TopologyEvent::Activated(selected), tx);
        true
    }

    fn turn(&self, s: &mut S, at: usize, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if !state.can_fold(at) {
            return;
        }
        tx.instant();
        let selected = state.selected;
        state.turn(at, &self.kit, tx);
        let words = self.kit.ext::<GraphMessages>();
        let name = state.topology.parts().items()[at].name();
        let count = state.topology.parts().below(at).to_string();
        let said = if state.folded[at] {
            fill(&words.tree_closed, &[("name", name), ("count", &count)])
        } else {
            fill(&words.tree_opened, &[("name", name)])
        };
        tx.announce(said, LiveRegion::Polite);
        let folded = state.folded[at];
        let id = state.topology.parts().items()[at].id().clone();
        let moved = (state.selected != selected).then(|| state.selected());
        self.report(s, TopologyEvent::Folded { id, folded }, tx);
        if let Some(selected) = moved {
            self.report(s, TopologyEvent::Selected(selected), tx);
        }
    }

    fn tap(&self, s: &mut S, tap: Tap, slack: f32, tx: &mut Tx) {
        if self.choose_at(s, tap.at, tx) {
            return;
        }
        let state = (self.get_mut)(s);
        let hit = state.hit(tap.at, slack / state.scale());
        if tap.twice && hit.is_some() && hit == state.selected {
            match state.subject().filter(|_| self.edit.is_some()) {
                Some(subject) => self.start_naming(s, subject, tx),
                None => {
                    self.open(s, tx);
                }
            }
        } else {
            self.choose(s, hit, tx);
        }
    }

    fn key(&self, s: &mut S, event: &KeyEvent, by: f32, tx: &mut Tx) -> bool {
        if self.edit.is_some()
            && let Some(done) = self.edit_key(s, event, tx)
        {
            return done;
        }
        let state = (self.get_mut)(s);
        if let Some(step) = pane::step_of(event, by, true) {
            state.board.step(step, tx);
            return true;
        }
        let mods = event.mods;
        if mods.ctrl || mods.cmd || mods.alt || mods.shift {
            return false;
        }
        let ends = {
            let boxes = state.boxes.borrow();
            let all = boxes.as_ref().map(|(_, b)| b.boxes());
            let ends = all.and_then(|all| Some([all.first()?.0, all.last()?.0]));
            let Some(ends) = ends else { return false };
            ends
        };
        // From a connection the arrows go on at its start.
        let at = match state.selected {
            Some(Pick::Part(at)) => Some(at),
            Some(Pick::Link(at)) => state.topology.ends(at).map(|ends| ends[0]),
            None => None,
        };
        let walk = |axis: usize, back: bool| match at {
            Some(at) => state.beside(at, axis, back).unwrap_or(at),
            None => ends[0],
        };
        let next = match &event.key {
            Key::Left => walk(0, true),
            Key::Right => walk(0, false),
            Key::Up => walk(1, true),
            Key::Down => walk(1, false),
            Key::Home => ends[0],
            Key::End => ends[1],
            // Out of a group and into it.
            Key::PageUp => match at {
                Some(at) => state.topology.parts().parent(at).unwrap_or(at),
                None => ends[0],
            },
            Key::PageDown => {
                let Some(at) = at else { return false };
                if state.folded[at] {
                    self.turn(s, at, tx);
                    return true;
                }
                let inside = state.topology.parts().children(at);
                let mut shown = inside.iter().filter(|n| state.box_of(**n).is_some());
                shown.next().copied().unwrap_or(at)
            }
            Key::Escape if state.selected.is_some() => {
                self.choose(s, None, tx);
                return true;
            }
            Key::Enter => return self.open(s, tx),
            Key::Text(t) if t == " " => {
                let Some(Pick::Part(at)) = state.selected else {
                    return false;
                };
                self.turn(s, at, tx);
                return true;
            }
            _ => return false,
        };
        self.choose(s, Some(Pick::Part(next)), tx);
        true
    }

    /// The handler of an entry of the list.
    fn press(&self, pick: Pick) -> TxHandler {
        let hands = self.clone();
        TxHandler::new(move |s: &mut S, tx: &mut Tx| hands.choose(s, Some(pick), tx))
    }

    /// A handler that only changes how the topology is looked at.
    fn change(&self, f: impl Fn(&mut TopologyState) + 'static) -> TxHandler {
        let get_mut = Rc::clone(&self.get_mut);
        TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            f(get_mut(s));
            tx.instant();
        })
    }

    /// Opens or closes every group.
    fn turn_all(&self, folded: bool) -> Act<S> {
        let hands = self.clone();
        Rc::new(move |s: &mut S, tx: &mut Tx| {
            tx.instant();
            let state = (hands.get_mut)(s);
            let selected = state.selected;
            state.fold_all(folded);
            let moved = (state.selected != selected).then(|| state.selected());
            hands.report(s, TopologyEvent::FoldedAll(folded), tx);
            if let Some(selected) = moved {
                hands.report(s, TopologyEvent::Selected(selected), tx);
            }
        })
    }

    fn filter(&self, only: bool) -> Act<S> {
        let hands = self.clone();
        Rc::new(move |s: &mut S, tx: &mut Tx| {
            tx.instant();
            let state = (hands.get_mut)(s);
            let selected = state.selected;
            state.set_only_problems(only);
            let gone = selected.is_some() && state.selected.is_none();
            hands.report(s, TopologyEvent::OnlyProblems(only), tx);
            if gone {
                hands.report(s, TopologyEvent::Selected(None), tx);
            }
        })
    }
}

/// Draws a [`TopologyState`] with buttons to zoom, to open and close groups and to see only problems,
/// and a list of the problems or of the connections of what is selected.
#[must_use = "build gives the element"]
pub struct TopologyView<S> {
    label: String,
    get: Get<S>,
    get_mut: GetMut<S>,
    report: Option<Report<S>>,
    edit: Option<Edit<S>>,
    list: bool,
    data: Loadable<()>,
}

impl<S: 'static> TopologyView<S> {
    /// A view named `label` of the state that `get` and `get_mut` reach.
    pub fn new(
        label: impl Into<String>,
        get: impl Fn(&S) -> &TopologyState + 'static,
        get_mut: impl Fn(&mut S) -> &mut TopologyState + 'static,
    ) -> TopologyView<S> {
        TopologyView {
            label: label.into(),
            get: Rc::new(get),
            get_mut: Rc::new(get_mut),
            report: None,
            edit: None,
            list: true,
            data: Loadable::Ready(()),
        }
    }

    /// What the host does with the user's actions.
    pub fn on_event(mut self, f: impl Fn(&mut S, TopologyEvent, &mut Tx) + 'static) -> Self {
        self.report = Some(Rc::new(f));
        self
    }

    /// Lets the user edit the topology. The host gives each change that it accepts to an
    /// [`EditHistory`] and shows that again with [`TopologyState::show`]. A double press gives
    /// something another name then, while Enter still opens it.
    ///
    /// The host answers at once, by showing its history again. A change that does not show when the
    /// handler ends counts as refused.
    pub fn on_edit(
        mut self,
        f: impl Fn(&mut S, GraphEdit<TopologyChange>, &mut Tx) + 'static,
    ) -> Self {
        self.edit = Some(Rc::new(f));
        self
    }

    /// Whether the list shows below the pane; it does unless the host says no.
    pub fn list(mut self, list: bool) -> Self {
        self.list = list;
        self
    }

    /// Whether the data is there; the view shows the preset for anything but `Ready`.
    pub fn data(mut self, data: Loadable<()>) -> Self {
        self.data = data;
        self
    }

    /// The element. It grows with its parent and keeps a least height. An open menu of its buttons is
    /// part of it, which a page that scrolls may cut off; [`Self::build_in`] puts it above all.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let mut layer = Vec::new();
        let view = self.build_in(s, kit, &mut layer);
        view.children(layer)
    }

    /// Like [`Self::build`], with an open menu in `layer`, which the host draws last.
    pub fn build_in(self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let state = (self.get)(s);
        let place = format!("{}/state", state.key);
        let frame = col()
            .key(state.key.clone())
            .role("group")
            .label(self.label.clone())
            .grow(1.0)
            .min_h(pane::least_height(kit))
            .self_stretch()
            .gap(measures(kit).space.related)
            .fill(kit.c.bg_base);
        if !matches!(self.data, Loadable::Ready(())) {
            return frame.child(loadable(place, &self.data, kit, |()| col()));
        }
        let edits = self.edit.is_some();
        if state.topology.parts().items().is_empty() && !edits {
            return frame.child(StatePanel::empty(place).build(kit));
        }
        let hands = Hands {
            get_mut: Rc::clone(&self.get_mut),
            report: self.report.clone(),
            edit: self.edit.clone(),
            kit: Rc::new(kit.clone()),
        };
        let get_mut = Rc::clone(&self.get_mut);
        let reach: Reach<S> = Rc::new(move |s: &mut S| &mut get_mut(s).board);
        let pane = self.pane(state, &hands, &reach, kit);
        // The scale is read after the pane has measured.
        let bar = bar(state, &hands, &reach, kit).build(&state.board.tools, kit, layer);
        let line = edits.then(|| editing_view::line(state, &hands, kit, layer));
        let frame = editing_view::framed(frame.child(bar), line, pane, &state.key, kit);
        if let Some(choosing) = state.edits.choosing.as_ref().filter(|_| edits) {
            frame.child(editing_view::choice(state, choosing, &hands, kit))
        } else if self.list {
            frame.child(list(state, &hands, kit))
        } else {
            frame
        }
    }

    fn pane(&self, state: &TopologyState, hands: &Hands<S>, reach: &Reach<S>, kit: &Kit) -> El {
        let key = format!("{}/pane", state.key);
        let boxes = state.boxes(kit);
        let viewport = pane::viewport(&key, kit);
        state.look(&boxes, viewport, kit);
        let layout = measures(kit);
        let slack = slack_of(kit, layout.space.control);
        let words = kit.ext::<GraphMessages>();
        let label = format!("{}: {}", self.label, state.summary(&words));
        let (taps, keys, by) = (hands.clone(), hands.clone(), pane::pan_step(kit));
        let edits = self.edit.is_some();
        let grab = edits.then(|| hands.grabs());
        let view = board::pane(&key, label, &state.board, reach, grab, move |s, tap, tx| {
            taps.tap(s, tap, slack, tx);
        })
        .role("tree")
        .on_key(move |s: &mut S, event, tx| keys.key(s, event, by, tx));
        let over = |view: El| match edits {
            true => view.children(editing_view::over(state, hands, viewport, kit)),
            false => view,
        };
        if boxes.boxes().is_empty() && edits && !state.only_problems {
            return over(view);
        }
        if boxes.boxes().is_empty() {
            return view.items_center().justify_center().child(
                row()
                    .items_center()
                    .gap(layout.space.control)
                    .child(sign(Health::Ok, layout.icon.regular, kit))
                    .child(
                        text(words.no_problems.clone())
                            .readable(kit)
                            .color(kit.c.text_base),
                    ),
            );
        }
        let turn = |at: usize| {
            let turns = hands.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| turns.turn(s, at, tx))
        };
        let systems = Systems {
            key: &state.key,
            topology: &state.topology,
            boxes: &boxes,
            sizes: systems::sizes(kit),
            folded: &state.folded,
            selected: state.selected,
            board: &state.board,
            viewport,
            words: &words,
            say: &|at| state.say(at, &words),
            turn: Some(&turn),
            held: state.held(),
            kit,
        };
        let view = view.children(systems.build());
        if !state.board.overview_shows(kit) {
            return over(view);
        }
        let all = systems.all().into_iter();
        let map = board::overview(&state.key, &state.board, boxes.size(), all, reach, kit);
        over(view.child(map))
    }
}

fn bar<S: 'static>(
    state: &TopologyState,
    hands: &Hands<S>,
    reach: &Reach<S>,
    kit: &Kit,
) -> FoldedLine<S> {
    let words = kit.ext::<GraphMessages>();
    let only = state.only_problems;
    let filter = ToolItem::switch(Id::new("only-problems"), words.only_problems.clone(), only);
    let filter = filter.icon(if only {
        &glyphs::CHECK
    } else {
        &glyphs::WARNING
    });
    let line = board::bar(&state.key, &state.board, reach, kit);
    let line = line.tool(filter.keep(3), hands.filter(!only));
    if !(0..state.folded.len()).any(|at| state.can_fold(at)) {
        return line;
    }
    let item = |part: &str, name: &str| ToolItem::action(Id::new(part), name);
    line.tool(
        item("unfold", &words.tree_unfold).keep(1),
        hands.turn_all(false),
    )
    .tool(item("fold", &words.tree_fold), hands.turn_all(true))
}

/// What is selected or how all are doing, in words, and one page of the list.
fn list<S: 'static>(state: &TopologyState, hands: &Hands<S>, kit: &Kit) -> El {
    let words = kit.ext::<GraphMessages>();
    let layout = measures(kit);
    let listed = state.listed();
    let count = listed.len().to_string();
    let title = match state.selected {
        None if listed.is_empty() => words.no_problems.clone(),
        None => fill(&words.problems, &[("count", &count)]),
        Some(Pick::Part(at)) => {
            let name = state.topology.parts().items()[at].name();
            let words = if listed.is_empty() {
                &words.no_connections
            } else {
                &words.connections_of
            };
            fill(words, &[("name", name)])
        }
        Some(Pick::Link(_)) => String::new(),
    };
    let first = state.page * PAGE;
    let entries = listed.iter().skip(first).take(PAGE).map(|&pick| {
        let part = match pick {
            Pick::Part(at) => format!("part/{at}"),
            Pick::Link(at) => format!("link/{at}"),
        };
        Button::new(effort::name(&state.describe(pick, &words)).into_owned())
            .variant(ButtonVariant::Ghost)
            .leading(sign(state.health_of(pick), layout.icon.small, kit))
            .press_on_return(true)
            .on_press(hands.press(pick))
            .build(kit)
            .key(format!("{}/entry/{part}", state.key))
    });
    let entries: Vec<El> = entries.collect();
    let turn = |page| hands.change(move |state| state.page = page);
    let line = |words: String| {
        text(effort::name(&words))
            .readable(kit)
            .font(caption(kit))
            .color(kit.c.text_base)
    };
    let room = pane::viewport(&format!("{}/pane", state.key), kit)[0];
    col()
        .key(format!("{}/list", state.key))
        .role("group")
        .label(title.clone())
        .self_stretch()
        .gap(layout.space.related)
        .child(
            line(state.summary(&words))
                .key(format!("{}/summary", state.key))
                .role("status"),
        )
        .children((!title.is_empty()).then(|| line(title)))
        .child(columns(entries, 7.0, room, kit))
        .children(pages(&state.key, state.page, listed.len(), turn, kit))
}

/// A topology without a pane and without handlers, for the stories.
#[cfg(feature = "stories")]
pub(super) fn story_topology(state: &TopologyState, viewport: [f32; 2], kit: &Kit) -> El {
    let boxes = state.boxes(kit);
    state.look(&boxes, viewport, kit);
    let words = kit.ext::<GraphMessages>();
    let systems = Systems {
        key: &state.key,
        topology: &state.topology,
        boxes: &boxes,
        sizes: systems::sizes(kit),
        folded: &state.folded,
        selected: state.selected,
        board: &state.board,
        viewport,
        words: &words,
        say: &|at| state.say(at, &words),
        turn: None,
        held: None,
        kit,
    };
    rune::el()
        .role("tree")
        .label(state.summary(&words))
        .size(viewport[0], viewport[1])
        .children(systems.build())
}
