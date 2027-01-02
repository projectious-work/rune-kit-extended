//! [`NodeEditorView`]: a graph that the user builds and arranges (`node-editor@v1`).

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;

use rune::{El, Key, KeyEvent, LiveRegion, Tx, TxHandler, col, el, row};
use rune_kit::node_graph::{
    ArrowKeys, ChangePhase, GraphEdgeId, GraphNodeId, GridStyle, NodeGraph, NodeGraphChange,
    NodeGraphState, WheelMode,
};
use rune_kit::zoom_pan::ZoomPanView;
use rune_kit::{Button, ButtonVariant, Kit, glyphs};

use super::board::{self, Overview};
use super::inspector;
use super::listing::quiet;
use super::pane::{self, MAX_SCALE, MIN_SCALE, Move};
use super::parts::{self, CardSizes};
use crate::model::base::{Id, Loadable, Presence, Spot, effort};
use crate::model::graph::{Flow, FlowChange, FlowHistory, PortRef};
use crate::view::messages::{GraphMessages, fill};
use crate::view::patterns::people::{self, with_presence};
use crate::view::patterns::{Act, Fold, FoldedLine, StatePanel, ToolChoice, ToolItem, loadable};
use crate::view::tokens::{GraphTokens, measures};

/// What a user did in a [`NodeEditorView`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum NodeEditorEvent {
    /// The user wants this change. The host gives it to its [`FlowHistory`] and shows that again with
    /// [`NodeEditorState::show`]; otherwise nothing changes.
    Proposed(FlowChange),
    /// The user wants the last step back.
    Undo,
    /// The user wants the step again that was last undone.
    Redo,
    /// Other nodes and links are selected.
    Selected {
        /// The nodes.
        nodes: Vec<Id>,
        /// The links.
        links: Vec<Id>,
    },
    /// A node was opened, by Enter or a double press.
    Activated(Id),
}

/// What a port fits, see [`NodeEditorState::fits`].
#[derive(Debug, Default)]
struct Fits {
    port: Option<PortRef>,
    ends: BTreeSet<PortRef>,
    /// The second port of the last question.
    last: Option<PortRef>,
}

/// What a [`NodeEditorView`] shows and how it is looked at. The host owns it, beside its
/// [`FlowHistory`].
#[derive(Debug)]
pub struct NodeEditorState {
    pub(super) key: String,
    pub(super) flow: Flow,
    steps: [bool; 2],
    graph: RefCell<NodeGraphState>,
    sizes: Cell<Option<CardSizes>>,
    /// The port that a link starts at while its other end is chosen in the panel.
    pub(super) linking: Option<PortRef>,
    /// The port whose links the panel turned to a later page, with that page.
    pub(super) turned: Option<(PortRef, usize)>,
    /// The ends that a link from one port can have, for as long as one is drawn.
    fits: RefCell<Fits>,
    pub(super) page: usize,
    overview: Option<bool>,
    /// Whether the user has done anything on the pane: until then a new size chooses the look again.
    touched: bool,
    /// The look that the view chose by itself; Rune does not say when the user pans or zooms.
    first: Option<ZoomPanView>,
    /// The size of the pane when it was last laid out.
    viewport: [f32; 2],
    /// The line of buttons above the pane.
    tools: Fold,
    presence: Presence,
}

with_presence!(NodeEditorState);

impl NodeEditorState {
    /// A state without nodes; `key` is unique in the window.
    pub fn new(key: impl Into<String>) -> NodeEditorState {
        NodeEditorState {
            key: key.into(),
            flow: Flow::default(),
            steps: [false; 2],
            graph: RefCell::new(NodeGraphState::new()),
            sizes: Cell::new(None),
            linking: None,
            turned: None,
            fits: RefCell::default(),
            page: 0,
            overview: None,
            touched: false,
            first: None,
            viewport: [0.0; 2],
            tools: Fold::default(),
            presence: Presence::default(),
        }
    }

    /// Shows the graph of this history, and whether there are steps to undo and redo. What is still
    /// there stays selected, and the view stays where it is.
    pub fn show(&mut self, history: &FlowHistory) {
        self.flow = history.flow().clone();
        self.fits.take();
        self.steps = [history.can_undo(), history.can_redo()];
        self.sync();
    }

    /// The graph that shows.
    pub fn flow(&self) -> &Flow {
        &self.flow
    }

    /// Where the user is, for the others: the first selected node. A selected link counts as its
    /// first node, with the link as the part of the spot.
    pub fn spot(&self) -> Option<Spot> {
        let graph = self.graph.borrow();
        if let Some(node) = graph.selected_nodes().iter().next() {
            return Some(Spot::at(Id::new(node.as_str())));
        }
        let link = Id::new(graph.selected_edges().iter().next()?.as_str());
        let node = self.flow.link(&link)?.from().node.clone();
        Some(Spot::at(node).in_part(link))
    }

    /// The selected nodes and links.
    pub fn selected(&self) -> (Vec<Id>, Vec<Id>) {
        let graph = self.graph.borrow();
        let nodes = graph.selected_nodes().iter().map(|n| Id::new(n.as_str()));
        let links = graph.selected_edges().iter().map(|e| Id::new(e.as_str()));
        (nodes.collect(), links.collect())
    }

    /// Selects these nodes for the host, and nothing else; unknown ones are left out.
    pub fn select(&mut self, nodes: &[Id]) {
        let graph = self.graph.get_mut();
        graph.clear_selection();
        for id in nodes {
            graph.select_node(&GraphNodeId::new(id.as_str()), true);
        }
        self.linking = None;
        self.page = 0;
    }

    /// Whether a link between two ports is possible. While a link is drawn, one of the two stays the
    /// same for every port of the graph, so what that one fits is looked up once.
    fn fits(&self, a: &PortRef, b: &PortRef) -> bool {
        let mut fits = self.fits.borrow_mut();
        let same = |own: &PortRef, last: &Option<PortRef>| last.as_ref() == Some(own);
        let other = if same(a, &fits.port) {
            b
        } else if same(b, &fits.port) {
            a
        } else {
            let [own, other] = if same(b, &fits.last) { [b, a] } else { [a, b] };
            fits.ends = self.flow.targets(own).into_iter().collect();
            fits.port = Some(own.clone());
            other
        };
        let found = fits.ends.contains(other);
        fits.last = Some(b.clone());
        found
    }

    pub(super) fn select_link(&mut self, id: &Id) {
        let graph = self.graph.get_mut();
        graph.select_edge(&GraphEdgeId::new(id.as_str()), false);
        self.linking = None;
        self.page = 0;
    }

    /// The scale of the view; 1 is the natural size.
    pub fn scale(&self) -> f32 {
        self.graph.borrow().scale()
    }

    /// Shows the overview map or hides it; `None` shows it where there is room and part of the graph
    /// lies outside of the pane.
    pub fn set_overview(&mut self, shows: Option<bool>) {
        self.overview = shows;
    }

    /// Lets Rune's node graph show the graph of the host again: a change that the host did not make is
    /// gone.
    fn sync(&mut self) {
        if let Some(sizes) = self.sizes.get() {
            parts::mirror(self.graph.get_mut(), &self.flow, sizes);
        }
        if let Some(port) = &self.linking
            && self.flow.port(port).is_none()
        {
            self.linking = None;
        }
    }

    /// Takes the sizes of this build.
    fn measure(&self, kit: &Kit) {
        let layout = measures(kit);
        let sizes = CardSizes::of(&layout);
        if self.sizes.get() != Some(sizes) {
            self.sizes.set(Some(sizes));
            let mut graph = self.graph.borrow_mut();
            graph.set_snap_grid(Some(parts::grid(&layout)));
            parts::mirror(&mut graph, &self.flow, sizes);
        }
    }

    /// Chooses the first look for a pane of this size: all of the graph, but large enough to read and
    /// not larger than natural.
    fn look(&mut self, viewport: [f32; 2], least: f32, padding: f32, tx: &mut Tx) {
        let before = std::mem::replace(&mut self.viewport, viewport);
        if viewport.iter().any(|v| *v <= 0.0) || before == viewport {
            return;
        }
        let graph = self.graph.get_mut();
        if self.touched || self.first.is_some_and(|v| v != graph.camera().view()) {
            // Rune holds the middle of the pane. When the panel below grows, the nodes must not move.
            let by = [0, 1].map(|i| (before[i] - viewport[i]) / 2.0);
            graph.camera_mut().pan_by(by, tx);
            graph.sync_live_shapes();
            return;
        }
        graph.measure_viewport(viewport, padding, MIN_SCALE, MAX_SCALE);
        graph.fit_graph(tx);
        let scale = graph.scale();
        let wanted = scale.clamp(least, 1.0);
        if let Some([x, y, w, h]) = graph.graph_bounds()
            && (wanted - scale).abs() > f32::EPSILON
        {
            // In the middle where it has room, otherwise from its upper left corner.
            let to = [(w, viewport[0]), (h, viewport[1])]
                .map(|(long, room)| ((room - long * wanted) / 2.0).max(padding));
            let pan = [0.0; 2];
            let view = ZoomPanView::Held { scale: wanted, pan };
            graph.camera_mut().set_view(view, tx);
            let here = graph.world_to_screen([x, y]);
            let by = [to[0] - here[0], to[1] - here[1]];
            graph.camera_mut().pan_by(by, tx);
            graph.sync_live_shapes();
        }
        if let Some(selected) = graph.selection_bounds() {
            graph.reveal_rect(selected, tx);
        }
        self.first = Some(graph.camera().view());
    }

    fn step(&mut self, step: Move, tx: &mut Tx) {
        let graph = self.graph.get_mut();
        if step == Move::Fit {
            graph.fit_graph(tx);
        } else {
            pane::apply(graph.camera_mut(), step, tx);
            graph.sync_live_shapes();
        }
    }

    fn center(&mut self, at: [f32; 2], tx: &mut Tx) {
        self.touched = true;
        let graph = self.graph.get_mut();
        let viewport = graph.camera().geom().viewport;
        let here = graph.world_to_screen(at);
        let by = [viewport[0] / 2.0 - here[0], viewport[1] / 2.0 - here[1]];
        graph.camera_mut().pan_by(by, tx);
        graph.sync_live_shapes();
    }

    /// Whether the overview map shows, with what it is made from.
    fn overview(&self, kit: &Kit) -> Option<Overview> {
        let graph = self.graph.borrow();
        let content = graph.graph_bounds()?;
        let viewport = graph.camera().geom().viewport;
        let [x, y, w, h] = graph.visible_world_rect(viewport, 0.0);
        let [left, top, wide, high] = content;
        let outside = left < x || top < y || left + wide > x + w || top + high > y + h;
        let room = viewport[0] >= measures(kit).size.touch * 12.0;
        self.overview
            .unwrap_or(outside && room)
            .then_some(Overview {
                viewport,
                visible: [x, y, x + w, y + h],
                content,
            })
    }

    /// A free place for a new node, in the middle of the pane.
    fn place(&self, step: f32) -> [f32; 2] {
        let graph = self.graph.borrow();
        let viewport = graph.camera().geom().viewport;
        let middle = graph.screen_to_world(viewport.map(|v| v / 2.0));
        let side = self.sizes.get().map_or([0.0; 2], |sizes| {
            // As wide as every card and as high as one without ports.
            sizes.card([0, 0])
        });
        let mut at = [0, 1].map(|i| ((middle[i] - side[i] / 2.0) / step).round() * step);
        let taken = |at: [f32; 2]| {
            let near = |node: [f32; 2]| (0..2).all(|i| (node[i] - at[i]).abs() < step);
            self.flow.nodes().any(|node| near(node.at()))
        };
        while taken(at) {
            at = [at[0] + step, at[1] + step];
        }
        at
    }
}

type Get<S> = Rc<dyn Fn(&S) -> &NodeEditorState>;
type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut NodeEditorState>;
type Report<S> = Rc<dyn Fn(&mut S, NodeEditorEvent, &mut Tx)>;

/// What the handlers of one build share.
pub(super) struct Hands<S> {
    get_mut: GetMut<S>,
    report: Option<Report<S>>,
    words: Rc<GraphMessages>,
    /// The step of the grid.
    step: f32,
}

impl<S> Clone for Hands<S> {
    fn clone(&self) -> Hands<S> {
        Hands {
            get_mut: Rc::clone(&self.get_mut),
            report: self.report.clone(),
            words: Rc::clone(&self.words),
            step: self.step,
        }
    }
}

impl<S: 'static> Hands<S> {
    fn report(&self, s: &mut S, event: NodeEditorEvent, tx: &mut Tx) {
        if let Some(report) = &self.report {
            report(s, event, tx);
        }
    }

    /// Says a word to assistive technology.
    fn say(words: &str, tx: &mut Tx) {
        tx.announce(words.to_owned(), LiveRegion::Polite);
    }

    /// Does something that may change what is selected, and tells the host once if it did.
    fn selecting(&self, s: &mut S, tx: &mut Tx, f: impl FnOnce(&Self, &mut S, &mut Tx)) {
        (self.get_mut)(s).touched = true;
        let before = (self.get_mut)(s).selected();
        f(self, s, tx);
        let after = (self.get_mut)(s).selected();
        if before != after {
            let (nodes, links) = after;
            self.report(s, NodeEditorEvent::Selected { nodes, links }, tx);
        }
    }

    /// Gives a change to the host, shows what became of it and selects the nodes that are new. It says
    /// whether the host made the change.
    fn propose(&self, s: &mut S, change: FlowChange, tx: &mut Tx) -> bool {
        tx.instant();
        let before = (self.get_mut)(s).flow.clone();
        let new: Vec<Id> = match &change {
            FlowChange::Add { nodes, .. } => nodes.iter().map(|n| n.id().clone()).collect(),
            _ => Vec::new(),
        };
        self.report(s, NodeEditorEvent::Proposed(change), tx);
        let state = (self.get_mut)(s);
        state.sync();
        if state.flow == before {
            Self::say(&self.words.refused, tx);
            return false;
        }
        if let Some(first) = new.first().filter(|id| state.flow.node(id).is_some()) {
            state.select(&new);
            let first = GraphNodeId::new(first.as_str());
            state.graph.get_mut().reveal_node(&first, tx);
        }
        true
    }

    /// A handler that proposes what `make` gives.
    pub(super) fn change(
        &self,
        make: impl Fn(&NodeEditorState, f32) -> Option<FlowChange> + 'static,
        said: String,
    ) -> TxHandler {
        let act = self.edit(make, said);
        TxHandler::new(move |s: &mut S, tx: &mut Tx| act(s, tx))
    }

    /// Adds a node of the kind `id`.
    fn add(&self, s: &mut S, id: &Id, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let Some(kind) = state.flow.kinds().iter().find(|kind| kind.id() == id) else {
            return;
        };
        let said = fill(&self.words.add_kind, &[("kind", kind.name())]);
        let id = id.clone();
        let add = move |state: &NodeEditorState, step| state.flow.added(&id, state.place(step));
        self.edit(add, said)(s, tx);
    }

    /// Like [`Self::change`], for a line of tools.
    fn edit(
        &self,
        make: impl Fn(&NodeEditorState, f32) -> Option<FlowChange> + 'static,
        said: String,
    ) -> Act<S> {
        let hands = self.clone();
        Rc::new(move |s: &mut S, tx: &mut Tx| {
            let Some(change) = make((hands.get_mut)(s), hands.step) else {
                return;
            };
            hands.selecting(s, tx, |hands, s, tx| {
                if hands.propose(s, change.clone(), tx) {
                    Self::say(&said, tx);
                }
            });
        })
    }

    /// The same for a link that was chosen in the panel: the choice ends.
    pub(super) fn linked(
        &self,
        make: impl Fn(&NodeEditorState, f32) -> Option<FlowChange> + 'static,
        said: String,
    ) -> TxHandler {
        let hands = self.clone();
        TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            let state = (hands.get_mut)(s);
            state.linking = None;
            state.page = 0;
            if let Some(change) = make(state, hands.step)
                && hands.propose(s, change, tx)
            {
                Self::say(&said, tx);
            }
        })
    }

    /// A handler that only changes the state of the view.
    pub(super) fn turn(&self, f: impl Fn(&mut NodeEditorState, &mut Tx) + 'static) -> TxHandler {
        let act = self.look(f);
        TxHandler::new(move |s: &mut S, tx: &mut Tx| act(s, tx))
    }

    /// Like [`Self::turn`], for a line of tools.
    fn look(&self, f: impl Fn(&mut NodeEditorState, &mut Tx) + 'static) -> Act<S> {
        let hands = self.clone();
        Rc::new(move |s: &mut S, tx: &mut Tx| {
            tx.instant();
            hands.selecting(s, tx, |hands, s, tx| f((hands.get_mut)(s), tx));
        })
    }

    fn history(&self, s: &mut S, redo: bool, tx: &mut Tx) {
        if !(self.get_mut)(s).steps[usize::from(redo)] {
            return;
        }
        tx.instant();
        self.selecting(s, tx, |hands, s, tx| {
            let (event, said) = if redo {
                (NodeEditorEvent::Redo, &hands.words.redone)
            } else {
                (NodeEditorEvent::Undo, &hands.words.undone)
            };
            hands.report(s, event, tx);
            (hands.get_mut)(s).sync();
            Self::say(said, tx);
        });
    }

    /// Takes what the user did on the pane.
    fn changed(&self, s: &mut S, change: NodeGraphChange, tx: &mut Tx) {
        (self.get_mut)(s).touched = true;
        let proposed = match change {
            NodeGraphChange::MoveNodes {
                phase: ChangePhase::Commit,
                moves,
            } => {
                let moves = moves.into_iter().filter(|m| m.from != m.to);
                let moves: Vec<_> = moves.map(|m| (Id::new(m.id.as_str()), m.to)).collect();
                (!moves.is_empty()).then_some(FlowChange::Move(moves))
            }
            NodeGraphChange::Connect { edge } => {
                let flow = &(self.get_mut)(s).flow;
                let ends = [&edge.from, &edge.to].map(parts::port_ref);
                flow.linked(&ends[0], &ends[1]).ok()
            }
            // Only a link that has the focus and is not selected; the rest goes by `delete`.
            NodeGraphChange::RemoveEdges { ids } => Some(FlowChange::Remove {
                nodes: Vec::new(),
                links: ids.iter().map(|id| Id::new(id.as_str())).collect(),
            }),
            NodeGraphChange::SelectionChanged { nodes, edges } => {
                let state = (self.get_mut)(s);
                state.linking = None;
                state.page = 0;
                let nodes = nodes.iter().map(|id| Id::new(id.as_str())).collect();
                let links = edges.iter().map(|id| Id::new(id.as_str())).collect();
                self.report(s, NodeEditorEvent::Selected { nodes, links }, tx);
                return;
            }
            _ => return,
        };
        if let Some(change) = proposed {
            self.propose(s, change, tx);
        } else {
            (self.get_mut)(s).sync();
        }
    }

    fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let shift = event.mods.shift;
        if event.is_command('z') {
            self.history(s, shift, tx);
        } else if event.is_command('y') {
            self.history(s, true, tx);
        } else if event.is_command('d') {
            let state = (self.get_mut)(s);
            let Some(change) = copy(state, self.step) else {
                return false;
            };
            self.selecting(s, tx, |hands, s, tx| {
                hands.propose(s, change, tx);
            });
        } else if matches!(event.key, Key::Delete | Key::Backspace) {
            let state = (self.get_mut)(s);
            let key = format!("{}/pane", state.key);
            let Some(change) = delete(state) else {
                return false;
            };
            tx.focus(key, true);
            self.selecting(s, tx, |hands, s, tx| {
                if hands.propose(s, change, tx) {
                    Self::say(&hands.words.delete, tx);
                }
            });
        } else {
            return false;
        }
        true
    }
}

/// The change that removes what is selected.
pub(super) fn delete(state: &NodeEditorState) -> Option<FlowChange> {
    let (nodes, links) = state.selected();
    let any = !nodes.is_empty() || !links.is_empty();
    any.then_some(FlowChange::Remove { nodes, links })
}

/// The change that copies the selected nodes.
pub(super) fn copy(state: &NodeEditorState, step: f32) -> Option<FlowChange> {
    let (nodes, _) = state.selected();
    (!nodes.is_empty()).then(|| state.flow.copied(&nodes, [2.0 * step; 2]))
}

/// The change that moves the selected nodes.
pub(super) fn shift(state: &NodeEditorState, by: [f32; 2]) -> Option<FlowChange> {
    let (nodes, _) = state.selected();
    let nodes = nodes.into_iter().filter_map(|id| {
        let [x, y] = state.flow.node(&id)?.at();
        Some((id, [x + by[0], y + by[1]]))
    });
    let nodes: Vec<_> = nodes.collect();
    (!nodes.is_empty()).then_some(FlowChange::Move(nodes))
}

/// Draws a [`NodeEditorState`]: the graph on a pane, buttons for steps, zoom and arranging, a palette of
/// the kinds of nodes, and a panel that does everything with buttons that the pane does by dragging.
#[must_use = "build gives the element"]
pub struct NodeEditorView<S> {
    label: String,
    get: Get<S>,
    get_mut: GetMut<S>,
    report: Option<Report<S>>,
    read_only: bool,
    data: Loadable<()>,
}

impl<S: 'static> NodeEditorView<S> {
    /// A view named `label` of the state that `get` and `get_mut` reach.
    pub fn new(
        label: impl Into<String>,
        get: impl Fn(&S) -> &NodeEditorState + 'static,
        get_mut: impl Fn(&mut S) -> &mut NodeEditorState + 'static,
    ) -> NodeEditorView<S> {
        NodeEditorView {
            label: label.into(),
            get: Rc::new(get),
            get_mut: Rc::new(get_mut),
            report: None,
            read_only: false,
            data: Loadable::Ready(()),
        }
    }

    /// What the host does with the user's actions. Without it nothing can be changed.
    pub fn on_event(mut self, f: impl Fn(&mut S, NodeEditorEvent, &mut Tx) + 'static) -> Self {
        self.report = Some(Rc::new(f));
        self
    }

    /// Whether the user can only look and select.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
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
        let layout = measures(kit);
        let frame = col()
            .key(state.key.clone())
            .role("group")
            .label(self.label.clone())
            .grow(1.0)
            .min_h(pane::least_height(kit))
            .self_stretch()
            .gap(layout.space.related)
            .fill(kit.c.bg_base);
        let place = format!("{}/state", state.key);
        if !matches!(self.data, Loadable::Ready(())) {
            return frame.child(loadable(place, &self.data, kit, |()| col()));
        }
        let edits = self.report.is_some() && !self.read_only;
        let empty = state.flow.nodes().len() == 0;
        if empty && !edits {
            return frame.child(StatePanel::empty(place).build(kit));
        }
        state.measure(kit);
        let hands = Hands {
            get_mut: Rc::clone(&self.get_mut),
            report: self.report.clone(),
            words: Rc::new(kit.ext::<GraphMessages>().into_owned()),
            step: parts::grid(&layout),
        };
        let pane = self.pane(state, &hands, edits, kit);
        // The scale is read after the pane has measured.
        let narrow = pane::narrow(&format!("{}/pane", state.key), kit);
        let tools = bar(state, &hands, edits, narrow, kit).build(&state.tools, kit, layer);
        let frame = frame.child(tools);
        let frame = if edits {
            let keys = hands.clone();
            frame
                .children((!narrow).then(|| palette(state, &hands, kit)))
                .on_key_preview(move |s: &mut S, event: &KeyEvent, tx| keys.key(s, event, tx))
        } else {
            frame
        };
        frame
            .child(pane)
            .child(inspector::panel(state, &hands, edits, kit))
    }

    fn pane(&self, state: &NodeEditorState, hands: &Hands<S>, edits: bool, kit: &Kit) -> El {
        let layout = measures(kit);
        let key = format!("{}/pane", state.key);
        let viewport = pane::viewport(&key, kit);
        let (get_mut, get) = (Rc::clone(&self.get_mut), Rc::clone(&self.get));
        let (changes, opens) = (hands.clone(), hands.clone());
        let port = if layout.target > 0.0 {
            layout.target
        } else {
            layout.size.row
        };
        let padding = layout.space.section;
        let presence = state.presence.clone();
        // A link carries the meaning of the graph; the grid does not.
        let tokens = kit.ext::<GraphTokens>();
        let (edge, line) = (tokens.edge, 1.5 * tokens.edge_width);
        let dots = kit.c.border_muted;
        let graph = NodeGraph::new(move |s: &mut S| get_mut(s).graph.get_mut())
            .key(key)
            .label(format!(
                "{}: {}",
                self.label,
                inspector::summary(state, kit)
            ))
            .grid(GridStyle::Dots {
                spacing: 2.0 * parts::grid(&layout),
            })
            .with_look(move |look| {
                look.edge = edge;
                look.edge_width = line;
                look.grid = dots;
            })
            .port_hit_size(port)
            .min_scale(MIN_SCALE)
            .max_scale(MAX_SCALE)
            .padding(padding)
            .wheel_mode(WheelMode::Zoom)
            .arrow_keys(ArrowKeys::Focus)
            .focusable_edges(true)
            .read_only(!edits)
            .node_view(move |node, ctx, kit| {
                let card = parts::card(node, ctx.selected || ctx.dragging, kit);
                let id = Id::new(node.id.as_str());
                let radius = measures(kit).shape.control;
                card.children(people::over(kit, presence.at(&id), radius))
            })
            .connection_validator(move |s, request| {
                let [a, b] = [&request.from, &request.to].map(parts::port_ref);
                get(s).fits(&a, &b)
            })
            .on_change(move |s: &mut S, change, tx| changes.changed(s, change, tx))
            .on_node_activate(move |s: &mut S, id: GraphNodeId, tx| {
                opens.report(s, NodeEditorEvent::Activated(Id::new(id.as_str())), tx);
            })
            .build(&state.graph.borrow(), viewport, kit);
        // Rune names the cards itself, so the pane says who is at which.
        let others = state.flow.nodes().filter_map(|node| {
            let said = people::said(kit, state.presence.at(node.id()))?;
            Some(format!("{}: {said}", node.name()))
        });
        let others: Vec<String> = others.collect();
        let graph = if others.is_empty() {
            graph
        } else {
            graph.description(others.join("; "))
        };
        let looks = Rc::clone(&self.get_mut);
        let least = pane::least(viewport, kit);
        let graph = graph
            .radius(layout.shape.control)
            .fill(kit.c.bg_base)
            .border(layout.shape.line, kit.c.border_muted)
            .on_layout_tx(move |s: &mut S, [_, _, w, h], tx| {
                looks(s).look([w, h], least, padding, tx);
            });
        let Some(look) = state.overview(kit) else {
            return graph;
        };
        let tokens = kit.ext::<GraphTokens>();
        let shown = state.graph.borrow();
        let nodes = shown.nodes().iter().map(|node| {
            let ([x, y], [w, h]) = (node.position, node.size);
            let color = if shown.is_node_selected(&node.id) {
                tokens.highlight
            } else {
                tokens.node_border
            };
            ([x, y, w, h], color)
        });
        let centers = Rc::clone(&self.get_mut);
        let center = move |s: &mut S, at, tx: &mut Tx| centers(s).center(at, tx);
        // Above the nodes, which have an order of their own.
        let map = board::overview_map(&state.key, look, nodes, center, kit);
        graph.child(el().absolute(0.0, 0.0).paint_order(300).child(map))
    }
}

/// The buttons for steps, arranging and zoom.
fn bar<S: 'static>(
    state: &NodeEditorState,
    hands: &Hands<S>,
    edits: bool,
    narrow: bool,
    kit: &Kit,
) -> FoldedLine<S> {
    let words = &hands.words;
    let layout = measures(kit);
    let press = |step: Move| hands.look(move |state, tx| state.step(step, tx));
    let shows = state.overview(kit).is_some();
    let folds = Rc::clone(&hands.get_mut);
    let mut line = pane::toolbar(&state.key, kit, move |s: &mut S| &mut folds(s).tools);
    if edits && narrow {
        line = line.menu(kinds(state, hands), {
            let hands = hands.clone();
            move |s, id, tx| hands.add(s, id, tx)
        });
    }
    if edits {
        let step = |part: &str, name: &str, redo: bool| {
            let hands = hands.clone();
            let act: Act<S> = Rc::new(move |s, tx| hands.history(s, redo, tx));
            let disabled = !state.steps[usize::from(redo)];
            (
                ToolItem::action(Id::new(part), name)
                    .keep(2)
                    .disabled(disabled),
                act,
            )
        };
        let ((undo, back), (redo, forth)) = (
            step("undo", &words.undo, false),
            step("redo", &words.redo, true),
        );
        line = line.tool(undo.keep(3), back).tool(redo, forth);
    }
    let line = pane::zooms(line, state.scale(), kit, &press).tool(
        board::overview_tool(shows, kit),
        hands.look(move |state, _| state.overview = Some(!shows)),
    );
    if !edits {
        return line;
    }
    let gap = [layout.size.touch * 2.0, layout.size.touch / 2.0];
    let arrange = move |state: &NodeEditorState, _| {
        let sizes = state.sizes.get()?;
        let size = |node: &_| sizes.node(&state.flow, node);
        state.flow.arranged(size, gap).ok()?
    };
    let item = ToolItem::action(Id::new("arrange"), words.arrange.clone());
    line.tool(
        item.disabled(state.flow.nodes().len() < 2),
        hands.edit(arrange, words.arrange.clone()),
    )
}

/// The menu of the kinds of nodes, where a line for each has no room.
fn kinds<S>(state: &NodeEditorState, hands: &Hands<S>) -> ToolItem {
    let kinds = state.flow.kinds().iter();
    let kinds = kinds.map(|kind| ToolChoice::new(kind.id().clone(), kind.name()));
    ToolItem::menu(Id::new("add"), hands.words.palette.clone(), kinds)
        .icon(&glyphs::PLUS)
        .keep(4)
}

/// The kinds of nodes that can be added.
fn palette<S: 'static>(state: &NodeEditorState, hands: &Hands<S>, kit: &Kit) -> El {
    let words = &hands.words;
    let layout = measures(kit);
    let kinds = state.flow.kinds().iter().map(|kind| {
        let id = kind.id().clone();
        let said = fill(&words.add_kind, &[("kind", kind.name())]);
        let hands = hands.clone();
        Button::new(effort::name(kind.name()))
            .variant(ButtonVariant::Ghost)
            .leading(rune::icon(&glyphs::PLUS, layout.icon.small).color(kit.c.icon_muted))
            .press_on_return(true)
            .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                hands.add(s, &id, tx)
            }))
            .build(kit)
            .key(format!("{}/add/{}", state.key, kind.id().key_part()))
            .label(said)
    });
    row()
        .key(format!("{}/palette", state.key))
        .role("toolbar")
        .label(words.palette.clone())
        .flex_wrap()
        .items_center()
        .gap(layout.space.related)
        .child(quiet(words.palette.clone(), kit))
        .children(kinds.collect::<Vec<_>>())
}
