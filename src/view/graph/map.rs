//! [`NetworkMapView`]: a large network whose nodes are arranged automatically (`network-layouts@v2`).

mod editing;
#[cfg(feature = "marks")]
mod marked;

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, Key, KeyEvent, LiveRegion, TextEdit, Tx, TxHandler, col, row, text};
use rune_kit::{Button, ButtonVariant, Kit, TextInput};

use super::board::{self, Board, Reach, Tap};
use super::dots::{self, Dots};
use super::editing::{Edited, Edits, GraphEdit, Hand, slack as slack_of};
use super::editing_view;
use super::listing::{PAGE, columns, pages, quiet};
use super::pane;
use crate::model::base::effort;
use crate::model::base::{Id, Loadable};
use crate::model::graph::{EditHistory, Network, NetworkChange};
use crate::view::messages::{GraphMessages, Messages, fill};
use crate::view::patterns::{StatePanel, loadable};
use crate::view::render::hovered;
use crate::view::tokens::{caption, measures};

/// The most groups whose names show.
const GROUPS: usize = 15;

/// What a user did in a [`NetworkMapView`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NetworkMapEvent {
    /// Another node is selected, or none.
    Selected(Option<Id>),
    /// The selected node was opened.
    Activated(Id),
}

/// What a [`NetworkMapView`] shows and how it is looked at. The host owns it.
#[derive(Debug)]
pub struct NetworkMapState {
    key: String,
    network: Network,
    board: Board,
    selected: Option<usize>,
    hovered: Option<usize>,
    /// The group that stands out.
    group: Option<usize>,
    query: TextEdit,
    /// The nodes that the search finds.
    found: Vec<usize>,
    page: usize,
    edits: Edits,
}

impl NetworkMapState {
    /// A state without nodes; `key` is unique in the window.
    pub fn new(key: impl Into<String>) -> NetworkMapState {
        NetworkMapState {
            key: key.into(),
            network: Network::default(),
            board: Board::default(),
            selected: None,
            hovered: None,
            group: None,
            query: TextEdit::new(""),
            found: Vec::new(),
            page: 0,
            edits: Edits::default(),
        }
    }

    /// Shows this network and fits it to the pane. The selection stays on a node that is still
    /// there.
    pub fn set_network(&mut self, network: Network) {
        self.edits.steps = [false; 2];
        self.replace(network);
        self.board.forget();
        self.group = None;
    }

    /// Shows the network of this history, and whether there are steps to undo and redo. Unlike with
    /// [`Self::set_network`], the view stays where it is, other than where most nodes have another
    /// place, as after another arrangement.
    pub fn show(&mut self, history: &EditHistory<Network>) {
        self.edits.steps = [history.can_undo(), history.can_redo()];
        let new = history.now();
        if self.network == *new {
            return;
        }
        let nodes = self.network.nodes().iter().enumerate();
        let moved = nodes.filter(|(at, node)| {
            let there = new.position(node.id()).and_then(|at| new.middle(at));
            there.is_some_and(|there| Some(there) != self.network.middle(*at))
        });
        let moved = moved.count();
        if moved > 1 && 2 * moved > new.nodes().len() {
            self.board.forget();
        }
        let origin = self.network.origin();
        let there = self.board.place(origin);
        self.replace(new.clone());
        if self.board.held() {
            self.board.begin_at(self.network.origin());
            self.board.stay(self.network.size(), origin, there);
        }
    }

    fn replace(&mut self, network: Network) {
        let selected = self.selected().cloned();
        let group = self.group.and_then(|at| self.network.groups().get(at));
        let group = group.and_then(|name| {
            let nodes = network.nodes().iter();
            let mut own = nodes
                .enumerate()
                .filter(|(_, n)| n.group_name() == Some(name));
            own.next().and_then(|(at, _)| network.group_of(at))
        });
        self.group = group;
        self.network = network;
        let there = |id: &Id| self.network.position(id).is_some();
        self.edits.clean(there);
        self.hovered = None;
        self.search();
        self.select(selected.as_ref());
    }

    /// The network that shows.
    pub fn network(&self) -> &Network {
        &self.network
    }

    /// The selected node.
    pub fn selected(&self) -> Option<&Id> {
        Some(self.network.nodes().get(self.selected?)?.id())
    }

    /// Selects a node for the host, or none; one that is unknown selects none.
    pub fn select(&mut self, id: Option<&Id>) {
        self.selected = id.and_then(|id| self.network.position(id));
        self.page = 0;
    }

    /// The scale of the view; 1 is the natural size.
    pub fn scale(&self) -> f32 {
        self.board.scale()
    }

    /// Shows the overview map or hides it; `None` shows it where there is room and part of the
    /// network lies outside of the pane.
    pub fn set_overview(&mut self, shows: Option<bool>) {
        self.board.set_overview(shows);
    }

    /// Searches for a text in the names, as the user does in the field.
    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = TextEdit::new(query.into());
        self.search();
    }

    fn search(&mut self) {
        self.found = self.network.find(&self.query.text);
        self.page = 0;
    }

    fn searches(&self) -> bool {
        !self.query.text.trim().is_empty()
    }

    /// The nodes of the list: what the search finds, or what the selected node is linked with, or all.
    fn listed(&self) -> Vec<usize> {
        if self.searches() {
            self.found.clone()
        } else if let Some(at) = self.selected {
            self.network.neighbours(at).to_vec()
        } else {
            (0..self.network.nodes().len()).collect()
        }
    }

    fn name(&self, at: usize, words: &GraphMessages) -> String {
        let Some(node) = self.network.nodes().get(at) else {
            return String::new();
        };
        match node.group_name() {
            Some(group) => fill(&words.in_group, &[("name", node.name()), ("group", group)]),
            None => node.name().to_owned(),
        }
    }

    /// What is selected, in words.
    fn summary(&self, words: &GraphMessages) -> String {
        if let Some(at) = self.selected {
            return self.name(at, words);
        }
        let count = |n: usize| n.to_string();
        let nodes = count(self.network.nodes().len());
        let links = count(self.network.links().len());
        fill(
            &words.network_counts,
            &[("nodes", &nodes), ("links", &links)],
        )
    }

    fn reveal(&mut self, tx: &mut Tx) {
        let place = |at| Some((self.network.middle(at)?, self.network.width(at)?));
        if let Some(([x, y], w)) = self.selected.and_then(place) {
            self.board.reveal([x - w, y - w, 2.0 * w, 2.0 * w], tx);
        }
    }
}

type Get<S> = Rc<dyn Fn(&S) -> &NetworkMapState>;
type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut NetworkMapState>;
type Report<S> = Rc<dyn Fn(&mut S, NetworkMapEvent, &mut Tx)>;
type Edit<S> = Rc<dyn Fn(&mut S, GraphEdit<NetworkChange>, &mut Tx)>;

/// What the handlers of one build share.
struct Hands<S> {
    get_mut: GetMut<S>,
    report: Option<Report<S>>,
    edit: Option<Edit<S>>,
    words: Rc<GraphMessages>,
    kit: Rc<Kit>,
}

impl<S> Clone for Hands<S> {
    fn clone(&self) -> Hands<S> {
        Hands {
            get_mut: Rc::clone(&self.get_mut),
            report: self.report.clone(),
            edit: self.edit.clone(),
            words: Rc::clone(&self.words),
            kit: Rc::clone(&self.kit),
        }
    }
}

impl<S: 'static> Hands<S> {
    fn reach(&self) -> Reach<S> {
        let get_mut = Rc::clone(&self.get_mut);
        Rc::new(move |s: &mut S| &mut get_mut(s).board)
    }

    fn report(&self, s: &mut S, event: NetworkMapEvent, tx: &mut Tx) {
        if let Some(report) = &self.report {
            report(s, event, tx);
        }
    }

    /// Selects for the user: one event where the selection changes.
    fn choose(&self, s: &mut S, at: Option<usize>, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if state.selected == at {
            return;
        }
        tx.instant();
        state.selected = at;
        // What shows below the pane changes its height; the drawing must not jump with it.
        state.board.still(tx);
        if !state.searches() {
            state.page = 0;
        }
        state.reveal(tx);
        tx.announce(state.summary(&self.words), LiveRegion::Polite);
        let id = state.selected().cloned();
        self.report(s, NetworkMapEvent::Selected(id), tx);
    }

    fn open(&self, s: &mut S, tx: &mut Tx) -> bool {
        let Some(id) = (self.get_mut)(s).selected().cloned() else {
            return false;
        };
        self.report(s, NetworkMapEvent::Activated(id), tx);
        true
    }

    fn tap(&self, s: &mut S, tap: Tap, slack: f32, tx: &mut Tx) {
        if self.choose_at(s, tap.at, tx) {
            return;
        }
        let state = (self.get_mut)(s);
        let hit = state.network.at(tap.at, slack / state.scale());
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
        let network = &state.network;
        let last = network.nodes().len().checked_sub(1);
        let walk = |axis: usize, back: bool| match state.selected {
            Some(at) => network.beside(at, axis, back).or(Some(at)),
            None => network.at(state.board.middle(), f32::MAX),
        };
        let next = match event.key {
            Key::Right => walk(0, false),
            Key::Left => walk(0, true),
            Key::Down => walk(1, false),
            Key::Up => walk(1, true),
            Key::Home => last.map(|_| 0),
            Key::End => last,
            Key::Escape if state.selected.is_some() => None,
            Key::Enter => return self.open(s, tx),
            _ => return false,
        };
        self.choose(s, next, tx);
        true
    }

    /// The handler of an entry of the list.
    fn press(&self, at: usize) -> TxHandler {
        let hands = self.clone();
        TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            if (hands.get_mut)(s).selected == Some(at) {
                hands.open(s, tx);
            } else {
                hands.choose(s, Some(at), tx);
            }
        })
    }

    /// A handler that only changes how the network is looked at.
    fn change(&self, f: impl Fn(&mut NetworkMapState, &mut Tx) + 'static) -> TxHandler {
        let get_mut = Rc::clone(&self.get_mut);
        TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            f(get_mut(s), tx);
            tx.instant();
        })
    }
}

/// Draws a [`NetworkMapState`] with a search, buttons to zoom, an overview map and a list of its nodes.
#[must_use = "build gives the element"]
pub struct NetworkMapView<S> {
    label: String,
    get: Get<S>,
    get_mut: GetMut<S>,
    report: Option<Report<S>>,
    edit: Option<Edit<S>>,
    list: bool,
    data: Loadable<()>,
}

impl<S: 'static> NetworkMapView<S> {
    /// A view named `label` of the state that `get` and `get_mut` reach.
    pub fn new(
        label: impl Into<String>,
        get: impl Fn(&S) -> &NetworkMapState + 'static,
        get_mut: impl Fn(&mut S) -> &mut NetworkMapState + 'static,
    ) -> NetworkMapView<S> {
        NetworkMapView {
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
    pub fn on_event(mut self, f: impl Fn(&mut S, NetworkMapEvent, &mut Tx) + 'static) -> Self {
        self.report = Some(Rc::new(f));
        self
    }

    /// Lets the user edit the network. The host gives each change that it accepts to an [`EditHistory`]
    /// and shows that again with [`NetworkMapState::show`]. A double press gives a node another name
    /// then, while Enter still opens it.
    ///
    /// The host answers at once, by showing its history again. A change that does not show when the
    /// handler ends counts as refused.
    pub fn on_edit(
        mut self,
        f: impl Fn(&mut S, GraphEdit<NetworkChange>, &mut Tx) + 'static,
    ) -> Self {
        self.edit = Some(Rc::new(f));
        self
    }

    /// Whether the list of nodes shows below the pane; it does unless the host says no.
    pub fn list(mut self, list: bool) -> Self {
        self.list = list;
        self
    }

    /// Whether the data is there; the view shows the preset for anything but `Ready`, such as
    /// `Loading` while the host arranges a large network.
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
        if state.network.nodes().is_empty() && !edits {
            return frame.child(StatePanel::empty(place).build(kit));
        }
        let hands = Hands {
            get_mut: Rc::clone(&self.get_mut),
            report: self.report.clone(),
            edit: self.edit.clone(),
            words: Rc::new(kit.ext::<GraphMessages>().into_owned()),
            kit: Rc::new(kit.clone()),
        };
        let picture = self.pane(state, &hands, kit);
        // The scale is read after the pane has measured.
        let frame = frame.child(bar(state, &hands, kit, layer));
        let line = edits.then(|| editing_view::line(state, &hands, kit, layer));
        let mut frame = editing_view::framed(frame, line, picture, &state.key, kit);
        if (0..state.network.nodes().len()).any(|at| state.network.group_of(at).is_some()) {
            frame = frame.child(legend(state, &hands, kit));
        }
        if let Some(choosing) = state.edits.choosing.as_ref().filter(|_| edits) {
            frame = frame.child(editing_view::choice(state, choosing, &hands, kit));
        } else if self.list {
            frame = frame.child(list(state, &hands, kit));
        }
        frame
    }

    fn pane(&self, state: &NetworkMapState, hands: &Hands<S>, kit: &Kit) -> El {
        let key = format!("{}/pane", state.key);
        let layout = measures(kit);
        let viewport = pane::viewport(&key, kit);
        state.board.begin_at(state.network.origin());
        state
            .board
            .measure(state.network.size(), viewport, layout.space.section, None);
        let reach = hands.reach();
        let slack = slack_of(kit, layout.space.related);
        let label = format!("{}: {}", self.label, state.summary(&hands.words));
        let (taps, keys, by) = (hands.clone(), hands.clone(), pane::pan_step(kit));
        let edits = self.edit.is_some();
        let grab = edits.then(|| hands.grabs());
        let view = board::pane(
            &key,
            label,
            &state.board,
            &reach,
            grab,
            move |s, tap, tx| {
                taps.tap(s, tap, slack, tx);
            },
        )
        .on_key(move |s: &mut S, event, tx| keys.key(s, event, by, tx));
        let get_mut = Rc::clone(&self.get_mut);
        let view = hovered(view, move |s: &mut S, at, _: &mut Tx| {
            let state = get_mut(s);
            let slack = slack / state.scale();
            let at = at.map(|at| state.board.content(at));
            state.hovered = at.and_then(|at| state.network.at(at, slack));
        });
        let dots = Dots {
            key: &state.key,
            network: &state.network,
            board: &state.board,
            viewport,
            selected: state.selected,
            hovered: state.hovered,
            held: state.held(),
            all_bright: state.edits.seeks(),
            group: state.group,
            found: state.searches().then_some(state.found.as_slice()),
            widest: state.network.widest(),
            kit,
        };
        let mut view = view.children(dots.build());
        if state.board.overview_shows(kit) {
            view = view.child(board::overview(
                &state.key,
                &state.board,
                state.network.size(),
                dots.all().into_iter(),
                &reach,
                kit,
            ));
        }
        if edits {
            view = view.children(editing_view::over(state, hands, viewport, kit));
        }
        view
    }
}

/// The search and the buttons that zoom.
fn bar<S: 'static>(
    state: &NetworkMapState,
    hands: &Hands<S>,
    kit: &Kit,
    layer: &mut Vec<El>,
) -> El {
    let words = &hands.words;
    let layout = measures(kit);
    let (edits, typed, keys) = (
        Rc::clone(&hands.get_mut),
        Rc::clone(&hands.get_mut),
        hands.clone(),
    );
    let field = TextInput::new(&state.query)
        .label(words.find.clone())
        .placeholder(words.find.clone())
        .on_edit(move |s: &mut S| &mut edits(s).query)
        .on_change(move |s: &mut S, tx: &mut Tx| {
            typed(s).search();
            tx.instant();
        })
        .build(kit)
        .key(format!("{}/query", state.key))
        .on_key_preview(move |s: &mut S, event: &KeyEvent, tx| {
            if event.key != Key::Enter {
                return false;
            }
            // The next one that the search finds, and the first after the last.
            let state = (keys.get_mut)(s);
            let next = state.found.iter().find(|at| Some(**at) > state.selected);
            if let Some(at) = next.or(state.found.first()).copied() {
                keys.choose(s, Some(at), tx);
            }
            true
        });
    // The field gives way before the last button does.
    let tools = board::bar(&state.key, &state.board, &hands.reach(), kit);
    row()
        .items_center()
        .gap(layout.space.group)
        .child(field.w(0.0).grow(1.0).max_w(layout.size.touch * 5.0))
        .child(tools.beside(&state.board.tools, kit, layer))
}

/// The groups with their signs; a press lets one stand out.
fn legend<S: 'static>(state: &NetworkMapState, hands: &Hands<S>, kit: &Kit) -> El {
    let layout = measures(kit);
    // A group that lost its last node to a change keeps its color, but shows no more.
    let mut used = vec![false; state.network.groups().len()];
    let nodes = 0..state.network.nodes().len();
    for group in nodes.filter_map(|at| state.network.group_of(at)) {
        used[group] = true;
    }
    let groups = state.network.groups().iter().enumerate();
    let groups: Vec<_> = groups.filter(|(at, _)| used[*at]).collect();
    let entries = groups.iter().take(GROUPS).map(|&(at, name)| {
        let on = state.group == Some(at);
        Button::new(effort::name(name).into_owned())
            .variant(ButtonVariant::Ghost)
            .leading(dots::sign(at, layout.icon.small, kit))
            .pressed(on)
            .press_on_return(true)
            .on_press(hands.change(move |state, _| state.group = (!on).then_some(at)))
            .build(kit)
            .key(format!("{}/group/{at}", state.key))
    });
    let entries: Vec<El> = entries.collect();
    let more = (groups.len() > GROUPS).then(|| {
        let count = (groups.len() - GROUPS).to_string();
        let more = fill(&kit.ext::<Messages>().graph_and_more, &[("count", &count)]);
        quiet(more, kit)
    });
    row()
        .key(format!("{}/groups", state.key))
        .role("group")
        .label(hands.words.groups.clone())
        .flex_wrap()
        .items_center()
        .gap(layout.space.related)
        .children(entries)
        .children(more)
}

/// What the list shows, in words, and one page of it.
fn list<S: 'static>(state: &NetworkMapState, hands: &Hands<S>, kit: &Kit) -> El {
    let words = &hands.words;
    let layout = measures(kit);
    let nodes = state.listed();
    let name = state
        .selected
        .and_then(|at| state.network.nodes().get(at))
        .map(|n| effort::name(n.name()));
    let count = nodes.len().to_string();
    let title = match name {
        _ if state.searches() && nodes.is_empty() => words.nothing_found.clone(),
        _ if state.searches() => fill(&words.found, &[("count", &count)]),
        Some(name) if nodes.is_empty() => fill(&words.linked_with_nothing, &[("name", &name)]),
        Some(name) => fill(&words.linked_with, &[("name", &name)]),
        None => state.summary(words),
    };
    let first = state.page * PAGE;
    let room = pane::viewport(&format!("{}/pane", state.key), kit)[0];
    let selected = state.selected.filter(|_| !state.searches());
    let entries = nodes.iter().skip(first).take(PAGE).map(|&at| {
        let name = state.name(at, words);
        let name = match selected.map(|own| state.network.directions(own, at)) {
            Some([true, true]) => fill(&words.linked_both, &[("name", &name)]),
            Some([true, false]) => fill(&words.linked_to, &[("name", &name)]),
            Some([false, true]) => fill(&words.linked_from, &[("name", &name)]),
            _ => name,
        };
        let here = state.selected == Some(at);
        let node = &state.network.nodes()[at];
        // The group stands in a column of its own; read aloud, it follows the name.
        let shown = match selected.map(|own| state.network.directions(own, at)) {
            Some(_) => name.clone(),
            None => node.name().to_owned(),
        };
        let group = selected.is_none().then(|| node.group_name()).flatten();
        let group = group.map(|group| quiet(effort::name(group).into_owned(), kit));
        let gap = layout.space.group;
        Button::new(name.clone())
            .label_with(move |font, color| {
                let name = text(effort::name(&shown))
                    .readable_by(color)
                    .font(font)
                    .color(color);
                row()
                    .grow(1.0)
                    .min_w(0.0)
                    .items_center()
                    .gap(gap)
                    .child(name.truncate().min_w(0.0).grow(1.0))
                    .children(group)
            })
            .variant(ButtonVariant::Ghost)
            .pressed(here)
            .press_on_return(true)
            .on_press(hands.press(at))
            .build(kit)
            .key(format!("{}/entry/{at}", state.key))
            .label(name)
    });
    let entries: Vec<El> = entries.collect();
    let list = col()
        .key(format!("{}/list", state.key))
        .role("group")
        .label(kit.ext::<Messages>().graph_list.clone())
        .self_stretch()
        .gap(layout.space.related)
        .child(
            text(title)
                .readable(kit)
                .key(format!("{}/summary", state.key))
                .role("status")
                .font(caption(kit))
                .color(kit.c.text_base),
        )
        .child(columns(entries, 3.9, room, kit));
    let turn = |page| hands.change(move |state, _| state.page = page);
    list.children(pages(&state.key, state.page, nodes.len(), turn, kit))
}

/// A network without a pane and without handlers, for the stories.
#[cfg(feature = "stories")]
pub(super) fn story_map(state: &NetworkMapState, viewport: [f32; 2], kit: &Kit) -> El {
    let padding = measures(kit).space.section;
    state
        .board
        .measure(state.network.size(), viewport, padding, None);
    let dots = Dots {
        key: &state.key,
        network: &state.network,
        board: &state.board,
        viewport,
        selected: state.selected,
        hovered: None,
        held: None,
        all_bright: false,
        group: None,
        found: None,
        widest: state.network.widest(),
        kit,
    };
    rune::el()
        .role("figure")
        .label(state.summary(&kit.ext::<GraphMessages>()))
        .size(viewport[0], viewport[1])
        .children(dots.build())
}
