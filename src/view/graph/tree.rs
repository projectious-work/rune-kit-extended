//! [`TreeDiagramView`]: a hierarchy as cards that open and close (`tree-diagram@v2`).

mod editing;
#[cfg(feature = "marks")]
mod marked;

use crate::view::tokens::Readable;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use rune::{El, Key, KeyEvent, LiveRegion, Tx, TxHandler, col, text};
use rune_kit::Kit;

use super::board::{self, Board, Reach, Start, Tap};
use super::branches::{self, Branches};
use super::editing::{Edits, GraphEdit, Hand};
use super::editing_view;
use super::pane;
use crate::model::base::{Id, Loadable, effort};
use crate::model::graph::{Direction, EditHistory, Tree, TreeChange, TreePlaces};
use crate::view::messages::{GraphMessages, fill};
use crate::view::patterns::{Act, StatePanel, ToolItem, loadable};
use crate::view::tokens::{caption, measures};

/// What a user did in a [`TreeDiagramView`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TreeDiagramEvent {
    /// Another entry is selected, or none.
    Selected(Option<Id>),
    /// The selected entry was opened, by Enter or a double press.
    Activated(Id),
    /// What is below an entry shows now, or is hidden.
    Folded {
        /// The entry.
        id: Id,
        /// Whether what is below it is hidden.
        folded: bool,
    },
    /// The buttons opened all entries, or closed them (`true`).
    FoldedAll(bool),
}

/// What a [`TreeDiagramView`] shows and how it is looked at. The host owns it.
#[derive(Debug)]
pub struct TreeDiagramState {
    key: String,
    tree: Tree,
    board: Board,
    /// The direction in a wide pane and in one as narrow as a phone.
    directions: [Direction; 2],
    /// The one of them that shows.
    direction: Cell<Direction>,
    folded: Vec<bool>,
    selected: Option<usize>,
    /// What the host selected last; the first look shows it.
    aim: Option<usize>,
    /// The places as last computed, with the size of the cards that they are for.
    places: RefCell<Option<([f32; 2], Rc<TreePlaces>)>>,
    /// The size of a card as last built.
    card: Cell<[f32; 2]>,
    /// The room between two cards of one level, as last built.
    gap: Cell<f32>,
    edits: Edits,
}

impl TreeDiagramState {
    /// A state without entries; `key` is unique in the window.
    pub fn new(key: impl Into<String>) -> TreeDiagramState {
        TreeDiagramState {
            key: key.into(),
            tree: Tree::default(),
            board: Board::default(),
            directions: [Direction::Down; 2],
            direction: Cell::new(Direction::Down),
            folded: Vec::new(),
            selected: None,
            aim: None,
            places: RefCell::new(None),
            card: Cell::new([0.0; 2]),
            gap: Cell::new(0.0),
            edits: Edits::default(),
        }
    }

    /// Shows this hierarchy. Entries that are still there stay open or closed and selected; new ones
    /// are open.
    pub fn set_tree(&mut self, tree: Tree) {
        self.edits.steps = [false; 2];
        self.replace(tree);
        self.board.forget();
    }

    /// Shows the hierarchy of this history, and whether there are steps to undo and redo. Unlike
    /// [`Self::set_tree`], the view stays where it is.
    pub fn show(&mut self, history: &EditHistory<Tree>) {
        self.edits.steps = [history.can_undo(), history.can_redo()];
        if self.tree != *history.now() {
            self.replace(history.now().clone());
        }
    }

    fn replace(&mut self, tree: Tree) {
        let selected = self.selected().cloned();
        let was = |id: &Id| self.tree.position(id).is_some_and(|at| self.folded[at]);
        self.folded = tree.items().iter().map(|item| was(item.id())).collect();
        self.tree = tree;
        self.edits.clean(|id| self.tree.position(id).is_some());
        self.selected = None;
        self.places.replace(None);
        self.select(selected.as_ref());
    }

    /// The hierarchy that shows.
    pub fn tree(&self) -> &Tree {
        &self.tree
    }

    /// The way from an entry to those below it, as last shown; from top to bottom at first.
    pub fn direction(&self) -> Direction {
        self.direction.get()
    }

    /// Lets the hierarchy grow in this direction.
    pub fn set_direction(&mut self, direction: Direction) {
        self.set_directions(direction, direction);
    }

    /// Lets the hierarchy grow in one direction where the pane is wide, and in another one where it is
    /// as narrow as a phone. Once the user has selected something, zoomed or moved the drawing, it keeps
    /// the direction that shows, until everything is opened or closed or another hierarchy shows.
    pub fn set_directions(&mut self, wide: Direction, narrow: Direction) {
        self.directions = [wide, narrow];
        self.direction.set(wide);
        self.forget();
    }

    /// Takes the direction for the room, as long as nobody has used the drawing.
    fn turn_to(&self, viewport: [f32; 2], kit: &Kit) {
        let direction = self.directions[usize::from(viewport[0] < pane::phone(kit))];
        if !self.board.touched() && self.direction.replace(direction) != direction {
            self.places.replace(None);
        }
    }

    /// Hides what is below the entries of this depth and of all deeper ones, and shows what is above.
    /// 0 leaves only the entries at the top.
    pub fn fold_from(&mut self, level: usize) {
        for at in 0..self.folded.len() {
            self.folded[at] = self.tree.level(at) >= level && self.tree.below(at) > 0;
        }
        self.keep_selection();
        self.forget();
    }

    /// Shows or hides what is below an entry; an unknown one changes nothing.
    pub fn set_folded(&mut self, id: &Id, folded: bool) {
        if let Some(at) = self.tree.position(id) {
            self.folded[at] = folded && self.tree.below(at) > 0;
            self.keep_selection();
            self.forget();
        }
    }

    /// Whether what is below an entry is hidden.
    pub fn is_folded(&self, id: &Id) -> bool {
        self.tree.position(id).is_some_and(|at| self.folded[at])
    }

    /// The selected entry.
    pub fn selected(&self) -> Option<&Id> {
        Some(self.tree.items().get(self.selected?)?.id())
    }

    /// Selects an entry for the host, or none, and opens what hides it.
    pub fn select(&mut self, id: Option<&Id>) {
        self.selected = id.and_then(|id| self.tree.position(id));
        self.aim = self.selected;
        let mut above = self.selected.and_then(|at| self.tree.parent(at));
        while let Some(at) = above {
            if std::mem::take(&mut self.folded[at]) {
                self.places.replace(None);
            }
            above = self.tree.parent(at);
        }
    }

    /// The scale of the view; 1 is the natural size.
    pub fn scale(&self) -> f32 {
        self.board.scale()
    }

    /// Shows the overview map or hides it; `None` shows it where there is room and part of the tree
    /// lies outside of the pane.
    pub fn set_overview(&mut self, shows: Option<bool>) {
        self.board.set_overview(shows);
    }

    fn forget(&mut self) {
        self.board.forget();
        self.places.replace(None);
    }

    /// Moves a selection that is hidden to the entry that hides it.
    fn keep_selection(&mut self) {
        let mut above = self.selected;
        while let Some(at) = above {
            above = self.tree.parent(at);
            if let Some(parent) = above.filter(|p| self.folded[*p]) {
                self.selected = Some(parent);
            }
        }
    }

    fn places(&self, card: [f32; 2], kit: &Kit) -> Rc<TreePlaces> {
        if let Some((size, places)) = &*self.places.borrow()
            && *size == card
        {
            return Rc::clone(places);
        }
        self.card.set(card);
        let gap = branches::gap(self.direction(), kit);
        self.gap.set(gap[1 - self.direction().along()]);
        let folded = |at: usize| self.folded[at];
        let places = Rc::new(self.tree.arranged(folded, self.direction(), card, gap));
        self.places.replace(Some((card, Rc::clone(&places))));
        places
    }

    /// The box of an entry and of those that show directly below it, as last computed.
    fn family(&self, at: usize) -> Option<[f32; 4]> {
        let places = self.places.borrow();
        let (card, places) = places.as_ref()?;
        let near = |n: usize| n == at || self.tree.parent(n) == Some(at);
        let mut cards = places.cards().iter().filter(|(n, _)| near(*n));
        let (_, first) = cards.next()?;
        let mut whole = [first[0], first[1], first[0], first[1]];
        for (_, [x, y]) in cards {
            whole = [
                whole[0].min(*x),
                whole[1].min(*y),
                whole[2].max(*x),
                whole[3].max(*y),
            ];
        }
        let [x0, y0, x1, y1] = whole;
        Some([x0, y0, x1 - x0 + card[0], y1 - y0 + card[1]])
    }

    fn place_of(&self, at: usize) -> Option<([f32; 2], [f32; 2])> {
        let places = self.places.borrow();
        let (card, places) = places.as_ref()?;
        let found = places.cards().iter().find(|(n, _)| *n == at)?;
        Some((found.1, *card))
    }

    /// The entry whose card is at a point of the content.
    fn card_at(&self, at: [f32; 2]) -> Option<usize> {
        let places = self.places.borrow();
        let (card, places) = places.as_ref()?;
        let within =
            |place: &[f32; 2]| (0..2).all(|i| at[i] >= place[i] && at[i] <= place[i] + card[i]);
        let found = places.cards().iter().find(|(_, place)| within(place));
        found.map(|(at, _)| *at)
    }

    fn reveal(&mut self, tx: &mut Tx) {
        if let Some(([x, y], card)) = self.selected.and_then(|at| self.place_of(at)) {
            self.board.reveal([x, y, card[0], card[1]], tx);
        }
    }

    /// Opens or closes an entry for the user: its card stays where it is in the pane.
    fn turn(&mut self, at: usize, kit: &Kit, tx: &mut Tx) {
        let before = self.place_of(at);
        self.board.still(tx);
        self.folded[at] = !self.folded[at];
        self.keep_selection();
        self.places.replace(None);
        let Some((place, card)) = before else {
            return;
        };
        let there = self.board.place(place);
        let size = self.places(card, kit).size();
        if let Some((place, _)) = self.place_of(at) {
            self.board.pin(size, place, there, tx);
        }
        if let Some(family) = self.family(at) {
            self.board.reveal(family, tx);
        }
    }

    /// Takes the sizes of this build. A large tree starts at its top, large enough to read.
    fn look(&self, places: &TreePlaces, card: [f32; 2], viewport: [f32; 2], kit: &Kit) {
        let aim = self.aim.and_then(|at| self.place_of(at));
        let top = places.cards().first().map_or([0.0; 2], |(_, place)| *place);
        let top = aim.map_or(top, |(place, _)| place);
        let start = Start {
            least: pane::least(viewport, kit),
            toward: [top[0] + card[0] / 2.0, top[1] + card[1] / 2.0],
            grows: false,
        };
        let padding = measures(kit).space.section;
        self.board
            .measure(places.size(), viewport, padding, Some(start));
    }

    /// The entry that a step across the levels leads to: the next one of the same depth that shows.
    fn beside(&self, at: usize, back: bool) -> Option<usize> {
        let places = self.places.borrow();
        let (_, places) = places.as_ref()?;
        let level = self.tree.level(at);
        let mut same = places
            .cards()
            .iter()
            .map(|(n, _)| *n)
            .filter(|n| self.tree.level(*n) == level);
        if back {
            same.take_while(|n| *n != at).last()
        } else {
            same.find(|n| *n == at)?;
            same.next()
        }
    }

    /// An entry in words, with whether it is open.
    pub(super) fn say(&self, at: usize, words: &GraphMessages) -> String {
        let Some(item) = self.tree.items().get(at) else {
            return String::new();
        };
        let name = match item.second_line() {
            Some(detail) => format!("{}, {detail}", item.name()),
            None => item.name().to_owned(),
        };
        let count = self.tree.below(at).to_string();
        match (self.tree.below(at), self.folded[at]) {
            (0, _) => name,
            (_, false) => fill(&words.tree_opened, &[("name", &name)]),
            (_, true) => fill(&words.tree_closed, &[("name", &name), ("count", &count)]),
        }
    }

    fn summary(&self, words: &GraphMessages) -> String {
        match self.selected {
            Some(at) => self.say(at, words),
            None => {
                let count = self.tree.items().len().to_string();
                fill(&words.tree_counts, &[("count", &count)])
            }
        }
    }
}

type Get<S> = Rc<dyn Fn(&S) -> &TreeDiagramState>;
type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut TreeDiagramState>;
type Report<S> = Rc<dyn Fn(&mut S, TreeDiagramEvent, &mut Tx)>;
type Edit<S> = Rc<dyn Fn(&mut S, GraphEdit<TreeChange>, &mut Tx)>;
type CardOf<S> = Rc<dyn Fn(&S, &Id, &Kit) -> El>;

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
    fn report(&self, s: &mut S, event: TreeDiagramEvent, tx: &mut Tx) {
        if let Some(report) = &self.report {
            report(s, event, tx);
        }
    }

    fn choose(&self, s: &mut S, at: Option<usize>, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if state.selected == at {
            return;
        }
        tx.instant();
        state.selected = at;
        // What shows below the pane changes its height; the drawing must not jump with it.
        state.board.still(tx);
        state.reveal(tx);
        let said = state.summary(&self.kit.ext::<GraphMessages>());
        tx.announce(said, LiveRegion::Polite);
        let id = state.selected().cloned();
        self.report(s, TreeDiagramEvent::Selected(id), tx);
    }

    fn open(&self, s: &mut S, tx: &mut Tx) -> bool {
        let Some(id) = (self.get_mut)(s).selected().cloned() else {
            return false;
        };
        self.report(s, TreeDiagramEvent::Activated(id), tx);
        true
    }

    fn turn(&self, s: &mut S, at: usize, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if state.tree.below(at) == 0 {
            return;
        }
        let selected = state.selected;
        state.turn(at, &self.kit, tx);
        let words = self.kit.ext::<GraphMessages>();
        tx.announce(state.say(at, &words), LiveRegion::Polite);
        let folded = state.folded[at];
        let id = state.tree.items()[at].id().clone();
        let moved = (state.selected != selected).then(|| state.selected().cloned());
        self.report(s, TreeDiagramEvent::Folded { id, folded }, tx);
        if let Some(selected) = moved {
            self.report(s, TreeDiagramEvent::Selected(selected), tx);
        }
    }

    /// Opens or closes everything for a button.
    fn turn_all(&self, s: &mut S, folded: bool, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let selected = state.selected;
        state.fold_from(if folded { 0 } else { usize::MAX });
        tx.instant();
        let moved = (state.selected != selected).then(|| state.selected().cloned());
        self.report(s, TreeDiagramEvent::FoldedAll(folded), tx);
        if let Some(selected) = moved {
            self.report(s, TreeDiagramEvent::Selected(selected), tx);
        }
    }

    fn tap(&self, s: &mut S, tap: Tap, tx: &mut Tx) {
        if self.choose_at(s, tap.at, tx) {
            return;
        }
        let state = (self.get_mut)(s);
        let hit = state.card_at(tap.at);
        if tap.twice && hit.is_some() && hit == state.selected {
            self.open_or_name(s, tx);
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
        let across = state.direction() == Direction::Down;
        // Along the levels, towards the top or away from it, or across them, back or on.
        let (along, back) = match event.key {
            Key::Up => (across, true),
            Key::Down => (across, false),
            Key::Left => (!across, true),
            Key::Right => (!across, false),
            Key::Enter => return self.open(s, tx),
            Key::Escape if state.selected.is_some() => {
                self.choose(s, None, tx);
                return true;
            }
            _ => return self.other_key(s, event, tx),
        };
        let Some(at) = state.selected else {
            let first = state.tree.roots().first().copied();
            self.choose(s, first, tx);
            return true;
        };
        if along && !back && state.folded[at] {
            self.turn(s, at, tx);
            return true;
        }
        let next = match (along, back) {
            (true, true) => state.tree.parent(at),
            (true, false) => {
                // The middle one stands nearest.
                let below = state.tree.children(at);
                below.get(below.len().saturating_sub(1) / 2).copied()
            }
            (false, _) => state.beside(at, back),
        };
        self.choose(s, next.or(Some(at)), tx);
        true
    }

    fn other_key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let state = (self.get_mut)(s);
        match (&event.key, state.selected) {
            (Key::Home, _) => {
                let first = state.tree.roots().first().copied();
                self.choose(s, first, tx);
            }
            (Key::End, _) => {
                let places = state.places.borrow();
                let last = places.as_ref().and_then(|(_, p)| p.cards().last());
                let last = last.map(|(at, _)| *at);
                drop(places);
                self.choose(s, last, tx);
            }
            (Key::Text(t), Some(at)) if t == " " => self.turn(s, at, tx),
            _ => return false,
        }
        true
    }
}

/// Draws a [`TreeDiagramState`] with buttons to zoom, to open and to close everything.
#[must_use = "build gives the element"]
pub struct TreeDiagramView<S> {
    label: String,
    get: Get<S>,
    get_mut: GetMut<S>,
    report: Option<Report<S>>,
    edit: Option<Edit<S>>,
    card: Option<CardOf<S>>,
    card_size: Option<[f32; 2]>,
    data: Loadable<()>,
}

impl<S: 'static> TreeDiagramView<S> {
    /// A view named `label` of the state that `get` and `get_mut` reach.
    pub fn new(
        label: impl Into<String>,
        get: impl Fn(&S) -> &TreeDiagramState + 'static,
        get_mut: impl Fn(&mut S) -> &mut TreeDiagramState + 'static,
    ) -> TreeDiagramView<S> {
        TreeDiagramView {
            label: label.into(),
            get: Rc::new(get),
            get_mut: Rc::new(get_mut),
            report: None,
            edit: None,
            card: None,
            card_size: None,
            data: Loadable::Ready(()),
        }
    }

    /// What the host does with the user's actions.
    pub fn on_event(mut self, f: impl Fn(&mut S, TreeDiagramEvent, &mut Tx) + 'static) -> Self {
        self.report = Some(Rc::new(f));
        self
    }

    /// Lets the user edit the hierarchy. The host gives each change that it accepts to an
    /// [`EditHistory`] and shows that again with [`TreeDiagramState::show`]. A double press gives an
    /// entry another name then, while Enter still opens it.
    ///
    /// The host answers at once, by showing its history again. A change that does not show when the
    /// handler ends counts as refused.
    pub fn on_edit(mut self, f: impl Fn(&mut S, GraphEdit<TreeChange>, &mut Tx) + 'static) -> Self {
        self.edit = Some(Rc::new(f));
        self
    }

    /// What stands on the card of an entry instead of its name and second line. Assistive technology
    /// still gets those, and nothing on the card can be pressed.
    pub fn card(mut self, f: impl Fn(&S, &Id, &Kit) -> El + 'static) -> Self {
        self.card = Some(Rc::new(f));
        self
    }

    /// The width and height of every card at the natural size, instead of those of the `Kit`.
    pub fn card_size(mut self, size: [f32; 2]) -> Self {
        self.card_size = Some(size).filter(|s| s.iter().all(|v| v.is_finite() && *v > 0.0));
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
        if state.tree.items().is_empty() && !edits {
            return frame.child(StatePanel::empty(place).build(kit));
        }
        let hands = Hands {
            get_mut: Rc::clone(&self.get_mut),
            report: self.report.clone(),
            edit: self.edit.clone(),
            kit: Rc::new(kit.clone()),
        };
        let words = kit.ext::<GraphMessages>();
        let get_mut = Rc::clone(&self.get_mut);
        let reach: Reach<S> = Rc::new(move |s: &mut S| &mut get_mut(s).board);
        let pane = self.pane(s, state, &hands, &reach, kit);
        let all = |part: &str, name: &str, folded: bool| {
            let hands = hands.clone();
            let act: Act<S> = Rc::new(move |s, tx| hands.turn_all(s, folded, tx));
            (ToolItem::action(Id::new(part), name), act)
        };
        let ((unfold, opens), (fold, closes)) = (
            all("unfold", &words.tree_unfold, false),
            all("fold", &words.tree_fold, true),
        );
        // The scale is read after the pane has measured.
        let bar = board::bar(&state.key, &state.board, &reach, kit)
            .tool(unfold.keep(1), opens)
            .tool(fold, closes)
            .build(&state.board.tools, kit, layer);
        let line = edits.then(|| editing_view::line(state, &hands, kit, layer));
        let frame = editing_view::framed(frame.child(bar), line, pane, &state.key, kit);
        if let Some(choosing) = state.edits.choosing.as_ref().filter(|_| edits) {
            let choice = editing_view::choice(state, choosing, &hands, kit);
            return frame.child(choice);
        }
        frame.child(
            text(effort::brief(state.summary(&words)))
                .readable(kit)
                .key(format!("{}/summary", state.key))
                .role("status")
                .font(caption(kit))
                .color(kit.c.text_base),
        )
    }

    fn pane(
        &self,
        s: &S,
        state: &TreeDiagramState,
        hands: &Hands<S>,
        reach: &Reach<S>,
        kit: &Kit,
    ) -> El {
        let key = format!("{}/pane", state.key);
        let card = self.card_size.unwrap_or_else(|| branches::card_size(kit));
        let viewport = pane::viewport(&key, kit);
        state.turn_to(viewport, kit);
        let places = state.places(card, kit);
        state.look(&places, card, viewport, kit);
        let words = kit.ext::<GraphMessages>();
        let label = format!("{}: {}", self.label, state.summary(&words));
        let (taps, keys, turns, by) = (
            hands.clone(),
            hands.clone(),
            hands.clone(),
            pane::pan_step(kit),
        );
        let edits = self.edit.is_some();
        let grab = edits.then(|| hands.grabs());
        let view = board::pane(&key, label, &state.board, reach, grab, move |s, tap, tx| {
            taps.tap(s, tap, tx);
        })
        .role("tree")
        .on_key(move |s: &mut S, event, tx| keys.key(s, event, by, tx));
        let turn = move |at: usize| {
            let turns = turns.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| turns.turn(s, at, tx))
        };
        let own = self.card.as_ref();
        let content = own.map(|own| move |id: &Id| own(s, id, kit));
        let branches = Branches {
            key: &state.key,
            tree: &state.tree,
            places: &places,
            card,
            direction: state.direction(),
            folded: &state.folded,
            selected: state.selected,
            board: &state.board,
            viewport,
            words: &words,
            say: &|at| state.say(at, &words),
            content: content.as_ref().map(|c| c as &dyn Fn(&Id) -> El),
            turn: Some(&turn),
            held: state.held(),
            kit,
        };
        let mut view = view.children(branches.build());
        if state.board.overview_shows(kit) {
            let all = branches.all();
            let map = board::overview(&state.key, &state.board, places.size(), all, reach, kit);
            view = view.child(map);
        }
        if edits {
            view = view.children(editing_view::over(state, hands, viewport, kit));
        }
        view
    }
}

/// A tree without a pane and without handlers, for the stories.
#[cfg(feature = "stories")]
pub(super) fn story_tree(state: &TreeDiagramState, viewport: [f32; 2], kit: &Kit) -> El {
    let card = branches::card_size(kit);
    state.turn_to(viewport, kit);
    let places = state.places(card, kit);
    state.look(&places, card, viewport, kit);
    let words = kit.ext::<GraphMessages>();
    let branches = Branches {
        key: &state.key,
        tree: &state.tree,
        places: &places,
        card,
        direction: state.direction(),
        folded: &state.folded,
        selected: state.selected,
        board: &state.board,
        viewport,
        words: &words,
        say: &|at| state.say(at, &words),
        content: None,
        turn: None,
        held: None,
        kit,
    };
    rune::el()
        .role("tree")
        .label(state.summary(&words))
        .size(viewport[0], viewport[1])
        .children(branches.build())
}
