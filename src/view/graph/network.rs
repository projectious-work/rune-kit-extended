//! [`GraphView`]: nodes and links of the host, at the host's positions, read only.

use std::cell::Cell;
use std::rc::Rc;

use rune::{Drag, El, Key, KeyEvent, LiveRegion, Phase, Tx, TxHandler, col, row, text};
use rune_kit::zoom_pan::{Canvas, DRAG_THRESHOLD, WheelMode, ZoomPan, ZoomPanGeom, ZoomPanView};
use rune_kit::{Button, ButtonVariant, Kit};

use super::data::{Graph, GraphItem, GraphLink, GraphNode, Walk};
use super::pane::{self, MAX_SCALE, MIN_SCALE, Move};
use super::picture::{self, Picture, item_text, summary};
use crate::model::base::{Loadable, ModelError, effort};
use crate::view::messages::{Messages, fill};
use crate::view::patterns::{Act, Fold, StatePanel, loadable};
use crate::view::tokens::{caption, measures};

/// How many nodes the list shows at once.
const PAGE: usize = 8;

/// What a user did in a [`GraphView`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum GraphEvent {
    /// Another node or link is selected, or none.
    Selected(Option<GraphItem>),
    /// The selected node or link was opened.
    Activated(GraphItem),
}

/// What a [`GraphView`] shows and how it is looked at. The host owns it.
#[derive(Debug)]
pub struct GraphState {
    key: String,
    graph: Graph,
    zoom: ZoomPan,
    selected: Option<GraphItem>,
    /// The node that a selected link was reached from.
    anchor: Option<usize>,
    /// The page of the list.
    page: usize,
    /// The view when a drag began, how far the pointer had moved, and whether it pans.
    drag: (ZoomPanView, [f32; 2], bool),
    /// The size of a node as last built, for the keys that bring a node into view.
    node_size: Cell<[f32; 2]>,
    /// The line of buttons above the pane.
    tools: Fold,
}

/// Where the content of the pane lies: the position of its corner and its size.
pub(super) fn content(graph: &Graph, node: [f32; 2]) -> ([f32; 2], [f32; 2]) {
    let [x0, y0, x1, y1] = graph.bounds;
    // Room for the line of a self link and the ring of a selection.
    let margin = node[1];
    let corner = [x0 - margin, y0 - margin];
    let size = [
        x1 - x0 + node[0] + 2.0 * margin,
        y1 - y0 + node[1] + 2.0 * margin,
    ];
    (corner, size)
}

impl GraphState {
    /// A state without nodes; `key` is unique in the window.
    pub fn new(key: impl Into<String>) -> GraphState {
        GraphState {
            key: key.into(),
            graph: Graph::default(),
            zoom: ZoomPan::new(),
            selected: None,
            anchor: None,
            page: 0,
            drag: (ZoomPanView::Fit, [0.0; 2], false),
            node_size: Cell::new([0.0; 2]),
            tools: Fold::default(),
        }
    }

    /// Shows these nodes and links. With bad data nothing changes. The view stays where it was
    /// if the nodes span the same size, and fits otherwise. A selection that is gone is cleared.
    pub fn set_data(
        &mut self,
        nodes: Vec<GraphNode>,
        links: Vec<GraphLink>,
    ) -> Result<(), ModelError> {
        let graph = Graph::new(nodes, links)?;
        let extent = |[x0, y0, x1, y1]: [f32; 4]| [x1 - x0, y1 - y0];
        if extent(graph.bounds) != extent(self.graph.bounds) || self.graph.nodes.is_empty() {
            self.zoom = ZoomPan::new();
        }
        self.graph = graph;
        let selected = self.selected.take().filter(|s| self.graph.holds(s));
        let anchor = self.anchor;
        self.choose(selected, anchor);
        Ok(())
    }

    /// The nodes, in the host's order.
    pub fn nodes(&self) -> &[GraphNode] {
        &self.graph.nodes
    }

    /// The links, in the host's order.
    pub fn links(&self) -> &[GraphLink] {
        &self.graph.links
    }

    /// The selected node or link.
    pub fn selected(&self) -> Option<&GraphItem> {
        self.selected.as_ref()
    }

    /// Selects a node or link for the host, or nothing; one that is unknown selects nothing.
    pub fn select(&mut self, item: Option<GraphItem>) {
        let item = item.filter(|i| self.graph.holds(i));
        self.choose(item, None);
    }

    /// The scale of the view; 1 is the natural size.
    pub fn scale(&self) -> f32 {
        self.zoom.scale()
    }

    /// Sets the selection with the node it belongs to, and turns the list to its page.
    fn choose(&mut self, item: Option<GraphItem>, anchor: Option<usize>) -> bool {
        let changed = self.selected != item;
        self.anchor = match &item {
            Some(GraphItem::Node(id)) => self.graph.node(id),
            Some(GraphItem::Link(id)) => self.graph.link(id).and_then(|at| {
                let ends = self.graph.ends[at];
                anchor.filter(|a| ends.contains(a)).or(Some(ends[0]))
            }),
            None => None,
        };
        let last = self.graph.nodes.len().saturating_sub(1) / PAGE;
        self.page = self.anchor.map_or(self.page.min(last), |a| a / PAGE);
        self.selected = item;
        changed
    }

    /// Pans so that the selection shows, if it does not.
    fn reveal(&mut self, tx: &mut Tx) {
        let size = self.node_size.get();
        let middle = |at: usize| {
            let [x, y] = self.graph.nodes[at].at();
            [x + size[0] / 2.0, y + size[1] / 2.0]
        };
        let target = match &self.selected {
            Some(GraphItem::Node(id)) => self.graph.node(id).map(middle),
            Some(GraphItem::Link(id)) => self.graph.link(id).map(|at| {
                let [a, b] = self.graph.ends[at].map(middle);
                [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
            }),
            None => None,
        };
        let viewport = self.zoom.geom().viewport;
        let Some(target) = target.filter(|_| viewport[0] > 0.0) else {
            return;
        };
        let (corner, _) = content(&self.graph, size);
        let at = self
            .zoom
            .to_viewport([target[0] - corner[0], target[1] - corner[1]]);
        let half = [size[0], size[1]].map(|v| v * self.zoom.scale() / 2.0);
        let outside = |i: usize| at[i] < half[i] || at[i] > viewport[i] - half[i];
        if outside(0) || outside(1) {
            let delta = [viewport[0] / 2.0 - at[0], viewport[1] / 2.0 - at[1]];
            self.zoom.pan_by(delta, tx);
        }
    }

    /// Follows a drag on the background. Unlike Rune's own, it builds the view again while it
    /// pans, because only what is near the pane is built.
    fn drag(&mut self, drag: &Drag, tx: &mut Tx) {
        let (from, last, panning) = self.drag;
        match drag.phase {
            Phase::Down => self.drag = (self.zoom.view(), [0.0; 2], false),
            Phase::Move => {
                let travel = [drag.dx, drag.dy];
                if panning || travel[0].hypot(travel[1]) >= DRAG_THRESHOLD {
                    self.zoom
                        .pan_by([travel[0] - last[0], travel[1] - last[1]], tx);
                    self.drag = (from, travel, true);
                }
            }
            Phase::Up if drag.cancelled() => {
                if panning {
                    self.zoom.set_view(from, tx);
                }
            }
            Phase::Up => {
                if !panning && drag.clicks == 2 {
                    self.zoom.fit(tx);
                }
            }
        }
    }

    /// The part of the graph that the pane of `viewport` shows, widened by half a pane.
    fn visible(&self, node: [f32; 2], viewport: [f32; 2], padding: f32) -> ([f32; 4], f32) {
        let (corner, size) = content(&self.graph, node);
        let geom = ZoomPanGeom {
            content: size,
            viewport,
            padding,
            min_scale: MIN_SCALE,
            max_scale: MAX_SCALE,
            grows: false,
            ..ZoomPanGeom::default()
        };
        let (scale, pan) = geom.resolve(self.zoom.view());
        let [x, y, ..] = geom.content_rect(scale, pan);
        let low = [
            corner[0] + (-x - viewport[0] / 2.0) / scale,
            corner[1] + (-y - viewport[1] / 2.0) / scale,
        ];
        let high = [
            low[0] + 2.0 * viewport[0] / scale,
            low[1] + 2.0 * viewport[1] / scale,
        ];
        ([low[0], low[1], high[0], high[1]], scale)
    }
}

/// How the view reaches its state in the state of the host.
type Get<S> = Rc<dyn Fn(&S) -> &GraphState>;
type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut GraphState>;
type Report<S> = Rc<dyn Fn(&mut S, GraphEvent, &mut Tx)>;

/// What the handlers of one build share.
pub(super) struct Hands<S> {
    get_mut: GetMut<S>,
    report: Option<Report<S>>,
    messages: Rc<Messages>,
}

impl<S> Clone for Hands<S> {
    fn clone(&self) -> Hands<S> {
        Hands {
            get_mut: Rc::clone(&self.get_mut),
            report: self.report.clone(),
            messages: Rc::clone(&self.messages),
        }
    }
}

impl<S: 'static> Hands<S> {
    fn report(&self, s: &mut S, event: GraphEvent, tx: &mut Tx) {
        if let Some(report) = &self.report {
            report(s, event, tx);
        }
    }

    /// Selects for the user: one event where the selection changes.
    fn choose(&self, s: &mut S, item: Option<GraphItem>, anchor: Option<usize>, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if !state.choose(item.clone(), anchor) {
            return;
        }
        state.reveal(tx);
        let said = summary(&state.graph, state.selected.as_ref(), &self.messages);
        tx.announce(said, LiveRegion::Polite);
        self.report(s, GraphEvent::Selected(item), tx);
    }

    /// The handler of a node or link: a press selects, and on the selected one it opens. It gives
    /// the keys to the element `focus`.
    pub(super) fn press(&self, item: GraphItem, focus: Option<String>) -> TxHandler {
        let hands = self.clone();
        TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            if let Some(focus) = &focus {
                tx.focus(focus.clone(), false);
            }
            if (hands.get_mut)(s).selected.as_ref() == Some(&item) {
                hands.report(s, GraphEvent::Activated(item.clone()), tx);
            } else {
                hands.choose(s, Some(item.clone()), None, tx);
            }
        })
    }

    fn step(&self, step: Move) -> Act<S> {
        let hands = self.clone();
        Rc::new(move |s: &mut S, tx: &mut Tx| {
            pane::apply(&mut (hands.get_mut)(s).zoom, step, tx);
        })
    }

    /// The keys of the pane: zoom, pan, and the walk along the links.
    fn key(&self, s: &mut S, event: &KeyEvent, by: f32, tx: &mut Tx) -> bool {
        if let Some(step) = pane::step_of(event, by, true) {
            pane::apply(&mut (self.get_mut)(s).zoom, step, tx);
            return true;
        }
        let mods = event.mods;
        if mods.ctrl || mods.cmd || mods.alt || mods.shift {
            return false;
        }
        let state = (self.get_mut)(s);
        let step = match event.key {
            Key::Right => Walk::Forward,
            Key::Left => Walk::Back,
            Key::Down => Walk::Next,
            Key::Up => Walk::Previous,
            Key::Home => Walk::First,
            Key::End => Walk::Last,
            Key::Escape if state.selected.is_some() => {
                self.choose(s, None, None, tx);
                return true;
            }
            Key::Enter => {
                let Some(item) = state.selected.clone() else {
                    return false;
                };
                self.report(s, GraphEvent::Activated(item), tx);
                return true;
            }
            _ => return false,
        };
        let next = state
            .graph
            .walk(state.selected.as_ref(), state.anchor, step);
        if let Some((item, anchor)) = next {
            self.choose(s, Some(item), anchor, tx);
        }
        true
    }
}

/// Draws a [`GraphState`] with buttons to zoom and a list of its nodes.
#[must_use = "build gives the element"]
pub struct GraphView<S> {
    label: String,
    get: Get<S>,
    get_mut: GetMut<S>,
    report: Option<Report<S>>,
    node_size: Option<[f32; 2]>,
    list: bool,
    data: Loadable<()>,
}

fn zoom_of<S: 'static>(get_mut: GetMut<S>) -> impl for<'a> Fn(&'a mut S) -> &'a mut ZoomPan {
    move |s| &mut get_mut(s).zoom
}

/// The size of a node where the host gives none.
fn node_size(kit: &Kit) -> [f32; 2] {
    let size = measures(kit).size;
    [size.touch * 4.0, size.row * 2.0]
}

impl<S: 'static> GraphView<S> {
    /// A view named `label` of the state that `get` and `get_mut` reach.
    pub fn new(
        label: impl Into<String>,
        get: impl Fn(&S) -> &GraphState + 'static,
        get_mut: impl Fn(&mut S) -> &mut GraphState + 'static,
    ) -> GraphView<S> {
        GraphView {
            label: label.into(),
            get: Rc::new(get),
            get_mut: Rc::new(get_mut),
            report: None,
            node_size: None,
            list: true,
            data: Loadable::Ready(()),
        }
    }

    /// What the host does with the user's actions.
    pub fn on_event(mut self, f: impl Fn(&mut S, GraphEvent, &mut Tx) + 'static) -> Self {
        self.report = Some(Rc::new(f));
        self
    }

    /// The width and height of every node at the natural size, instead of those of the `Kit`.
    pub fn node_size(mut self, size: [f32; 2]) -> Self {
        self.node_size = Some(size).filter(|s| s.iter().all(|v| v.is_finite() && *v > 0.0));
        self
    }

    /// Whether the list of nodes shows below the pane; it does unless the host says no.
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
        if state.graph.nodes.is_empty() {
            return frame.child(StatePanel::empty(place).build(kit));
        }
        let hands = Hands {
            get_mut: Rc::clone(&self.get_mut),
            report: self.report.clone(),
            messages: Rc::new(kit.ext::<Messages>().into_owned()),
        };
        let (pane, left_out) = self.pane(state, &hands, kit);
        let press = |step: Move| hands.step(step);
        // The scale is read after the pane has measured.
        let folds = Rc::clone(&self.get_mut);
        let bar = pane::toolbar(&state.key, kit, move |s: &mut S| &mut folds(s).tools);
        let bar = pane::zooms(bar, state.zoom.scale(), kit, &press).build(&state.tools, kit, layer);
        let mut frame = frame.child(bar).child(pane);
        if left_out {
            frame = frame.child(
                text(hands.messages.graph_not_all.clone())
                    .key(format!("{}/not-all", state.key))
                    .role("status")
                    .font(caption(kit))
                    .color(kit.c.text_muted),
            );
        }
        if self.list {
            frame = frame.child(list(state, &hands, kit));
        }
        frame
    }

    /// The pane, and whether something near it was left out.
    fn pane(&self, state: &GraphState, hands: &Hands<S>, kit: &Kit) -> (El, bool) {
        let key = format!("{}/pane", state.key);
        let node = self.node_size.unwrap_or_else(|| node_size(kit));
        state.node_size.set(node);
        let viewport = pane::viewport(&key, kit);
        let padding = measures(kit).space.group;
        let (visible, scale) = state.visible(node, viewport, padding);
        let (corner, size) = content(&state.graph, node);
        let drawn = picture::draw(&Picture {
            key: &state.key,
            graph: &state.graph,
            selected: state.selected.as_ref(),
            visible,
            corner,
            size,
            node,
            scale,
            kit,
            messages: &hands.messages,
            // A press in the picture gives the pane the keys.
            press: Some(&|item| hands.press(item, Some(key.clone()))),
        });
        let name = fill_name(&self.label, state, &hands.messages);
        let view = Canvas::new(zoom_of(Rc::clone(&self.get_mut)), size, drawn.el)
            .key(key.clone())
            .label(name)
            .padding(padding)
            .min_scale(MIN_SCALE)
            .max_scale(MAX_SCALE)
            // A wheel that pans moves the picture without building it again.
            .wheel_mode(WheelMode::Zoom)
            .build(&state.zoom, viewport);
        let drags = Rc::clone(&self.get_mut);
        let (keys, by, pane_key) = (hands.clone(), pane::pan_step(kit), key);
        let view = view
            .on_drag(move |s: &mut S, drag, tx| {
                if drag.phase == Phase::Down {
                    tx.focus(pane_key.clone(), false);
                }
                drags(s).drag(drag, tx);
            })
            .on_key(move |s: &mut S, event, tx| keys.key(s, event, by, tx));
        (view, drawn.left_out)
    }
}

/// The name of the pane, with what is selected.
fn fill_name(label: &str, state: &GraphState, messages: &Messages) -> String {
    let said = summary(&state.graph, state.selected.as_ref(), messages);
    format!("{label}: {said}")
}

/// The selected item in words, and one page of the nodes.
fn list<S: 'static>(state: &GraphState, hands: &Hands<S>, kit: &Kit) -> El {
    let messages = &hands.messages;
    let layout = measures(kit);
    let count = state.graph.nodes.len();
    let first = state.page * PAGE;
    let last = (first + PAGE).min(count);
    let said = summary(&state.graph, state.selected.as_ref(), messages);
    let entries = (first..last).filter_map(|at| {
        let item = state.graph.node_item(at)?;
        let name = item_text(&state.graph, &item, messages);
        let current = state.selected.as_ref() == Some(&item);
        let button = Button::new(name.clone())
            .variant(ButtonVariant::Ghost)
            .press_on_return(true)
            .on_press(hands.press(item, None))
            .build(kit)
            .key(format!("{}/entry/{at}", state.key))
            .label(name);
        let button = if current {
            button.border(layout.shape.line_strong, kit.c.border_focus)
        } else {
            button
        };
        Some(button.a11y_selected(current))
    });
    col()
        .key(format!("{}/list", state.key))
        .role("group")
        .label(messages.graph_list.clone())
        .gap(layout.space.related)
        .self_stretch()
        .child(
            text(effort::brief(said))
                .key(format!("{}/summary", state.key))
                .role("status")
                .font(caption(kit))
                .color(kit.c.text_base),
        )
        .child(
            row()
                .flex_wrap()
                .gap(layout.space.related)
                .children(entries.collect::<Vec<_>>()),
        )
        .child(pages(state, [first, last, count], hands, kit))
}

/// The buttons that turn the list, with the nodes it shows.
fn pages<S: 'static>(
    state: &GraphState,
    [first, last, count]: [usize; 3],
    hands: &Hands<S>,
    kit: &Kit,
) -> El {
    let messages = &hands.messages;
    let turn = |part: &str, name: &str, target: Option<usize>| {
        let get_mut = Rc::clone(&hands.get_mut);
        Button::new(name.to_owned())
            .variant(ButtonVariant::Ghost)
            .press_on_return(true)
            .disabled(target.is_none())
            .on_press(TxHandler::new(move |s: &mut S, _: &mut Tx| {
                if let Some(page) = target {
                    get_mut(s).page = page;
                }
            }))
            .build(kit)
            .key(format!("{}/{part}", state.key))
    };
    // Named, so that a picture leaves the buttons out.
    let turn = |part: &str, name: &str, target| {
        row()
            .key(format!("{}/{part}/view-control", state.key))
            .child(turn(part, name, target))
    };
    let range = fill(
        &messages.graph_range,
        &[
            ("first", &(first + 1).to_string()),
            ("last", &last.to_string()),
            ("count", &count.to_string()),
        ],
    );
    let before = state.page.checked_sub(1);
    let after = (last < count).then_some(state.page + 1);
    row()
        .gap(measures(kit).space.related)
        .items_center()
        .child(turn("before", &messages.graph_previous, before))
        .child(
            text(range)
                .key(format!("{}/range", state.key))
                .font(caption(kit))
                .color(kit.c.text_muted),
        )
        .child(turn("after", &messages.graph_next, after))
}

/// A graph without a pane and without handlers, for the stories.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_graph(state: &GraphState, kit: &Kit) -> El {
    let messages = kit.ext::<Messages>();
    let node = node_size(kit);
    let (corner, size) = content(&state.graph, node);
    let drawn = picture::draw(&Picture {
        key: &state.key,
        graph: &state.graph,
        selected: state.selected.as_ref(),
        visible: state.graph.bounds,
        corner,
        size,
        node,
        scale: 1.0,
        kit,
        messages: &messages,
        press: None,
    });
    col()
        .gap(measures(kit).space.related)
        .items_start()
        .child(pane::story_toolbar(&state.key, kit))
        .child(drawn.el)
}
