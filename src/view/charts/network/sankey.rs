//! `SankeyChart`: the builder, the drawing, the words and the input (`HRC-030` to `HRC-035`).

use std::rc::Rc;

use rune::{Color, El, Key, KeyEvent, LiveRegion, Tx, col, el};
use rune_kit::Kit;

use super::frame;
use super::geometry::Label;
use super::sankey_state::{FlowItem, SankeyEvent, SankeyState, Spot};
use super::words::counted;
use crate::model::base::Loadable;
use crate::model::chart::{Amount, FlowSizes, NodeBox};
use crate::model::plot::PlotInput;
use crate::view::charts::head::{Bar, Tool, head, tool};
use crate::view::charts::parts::{beside, card};
use crate::view::charts::table::{Sheet, scroll_table};
use crate::view::charts::texts::Texts;
use crate::view::messages::{Messages, fill};
use crate::view::patterns::loadable;
use crate::view::render::{Numbers, Patch, clipped, patches, pointed};
use crate::view::tokens::{ChartTokens, measures};

/// How much of its color a link keeps, so that names stay readable on it, and the current one.
const FILL: f32 = 0.22;
const CURRENT_FILL: f32 = 0.55;
/// The distance between the stripes of a difference.
const STRIPE: f32 = 5.0;

type Handler<S> = Rc<dyn Fn(&mut S, SankeyEvent, &mut Tx)>;

/// How the handlers find the state and the host.
struct Link<S> {
    get: fn(&S) -> &SankeyState,
    get_mut: fn(&mut S) -> &mut SankeyState,
    emit: Option<Handler<S>>,
    /// The height of a row of the table, of the `Kit` of the last build.
    row: f32,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Self {
        Link {
            get: self.get,
            get_mut: self.get_mut,
            emit: self.emit.clone(),
            row: self.row,
        }
    }
}

fn node_name(state: &SankeyState, node: usize) -> String {
    state.graph().nodes()[node].node.title.clone()
}

fn link_name(state: &SankeyState, link: usize, messages: &Texts<Messages>) -> String {
    let facts = state.graph().links()[link];
    let (from, to) = (node_name(state, facts.from), node_name(state, facts.to));
    fill(&messages.net_link, &[("from", &from), ("to", &to)])
}

fn link_value(state: &SankeyState, link: usize, messages: &Texts<Messages>) -> String {
    super::words::amount_text(state.graph().links()[link].amount, messages)
}

fn line(messages: &Texts<Messages>, name: &str, value: &str) -> String {
    fill(&messages.chart_value, &[("series", name), ("value", value)])
}

/// Whether a link is drawn wider than its value.
fn widened(state: &SankeyState, link: usize) -> bool {
    let size = state.graph().links()[link].amount.size();
    let ribbons = &state.layout().ribbons;
    let ribbon = ribbons.iter().find(|r| r.link == link);
    ribbon.is_some_and(|r| size * state.layout().scale < r.width * (1.0 - 1e-9))
}

/// The name of a spot and the lines about it (`HRC-050`).
fn facts(
    state: &SankeyState,
    spot: Spot,
    messages: &Texts<Messages>,
) -> Option<(String, Vec<String>)> {
    Some(match state.item(spot)? {
        FlowItem::Link(link) => {
            let value = link_value(state, link, messages);
            let mut lines = vec![line(messages, &messages.net_value, &value)];
            if widened(state, link) {
                lines.push(messages.net_widened.clone());
            }
            (link_name(state, link, messages), lines)
        }
        FlowItem::Node(id) => {
            let at = state.graph().find(&id)?;
            let node = &state.graph().nodes()[at];
            let mut lines = vec![
                line(
                    messages,
                    &messages.net_in,
                    &messages.numbers.computed(node.inflow),
                ),
                line(
                    messages,
                    &messages.net_out,
                    &messages.numbers.computed(node.outflow),
                ),
            ];
            if let Some(difference) = node.difference() {
                let value = messages.numbers.computed(difference);
                lines.push(fill(&messages.net_unbalanced, &[("value", &value)]));
            }
            (node.node.title.clone(), lines)
        }
    })
}

/// What the diagram does not show as given.
fn note(state: &SankeyState, messages: &Texts<Messages>) -> String {
    let graph = state.graph();
    let amounts = || graph.links().iter().map(|l| l.amount);
    let count = |f: fn(Amount) -> bool| amounts().filter(|&a| f(a)).count();
    let nodes = graph.nodes();
    counted(
        &[
            (&messages.net_count_missing, count(|a| a == Amount::Missing)),
            (
                &messages.net_count_negative,
                count(|a| matches!(a, Amount::Negative(_))),
            ),
            (
                &messages.net_count_not_finite,
                count(|a| a == Amount::NotFinite),
            ),
            (&messages.net_count_zero, count(|a| a == Amount::Value(0.0))),
            (&messages.net_count_widened, state.layout().widened),
            (
                &messages.net_count_unbalanced,
                nodes.iter().filter(|n| n.difference().is_some()).count(),
            ),
            (
                &messages.net_count_alone,
                nodes.iter().filter(|n| !n.linked).count(),
            ),
        ],
        &messages.numbers,
    )
}

fn summary(state: &SankeyState, messages: &Texts<Messages>) -> String {
    let graph = state.graph();
    let linked = graph.nodes().iter().filter(|n| n.linked);
    let layers = linked.map(|n| n.layer + 1).max().unwrap_or(0);
    let drawn = graph.links().iter().filter(|l| l.amount.size() > 0.0);
    let (nodes, links) = (graph.nodes().len(), drawn.count());
    let summary = if links == 0 {
        messages.net_empty.clone()
    } else {
        fill(
            &messages.net_flow_summary,
            &[
                ("nodes", &messages.numbers.count(nodes)),
                ("links", &messages.numbers.count(links)),
                ("layers", &messages.numbers.count(layers)),
            ],
        )
    };
    format!("{summary} {}", note(state, messages))
        .trim()
        .to_owned()
}

impl<S: 'static> Link<S> {
    fn send(&self, s: &mut S, event: SankeyEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    fn say(&self, s: &S, messages: &Texts<Messages>, tx: &mut Tx) {
        let state = (self.get)(s);
        let spot = state.current_spot();
        if let Some((name, lines)) = spot.and_then(|sp| facts(state, sp, messages)) {
            let values = lines.join(", ");
            let said = fill(&messages.net_point, &[("name", &name), ("values", &values)]);
            tx.announce(said, LiveRegion::Polite);
        }
    }

    fn toggle_table(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let on = !state.shows_table();
        state.set_table(on);
        self.send(s, SankeyEvent::TableToggled(on), tx);
    }

    fn activate(&self, s: &mut S, tx: &mut Tx) {
        if let Some(item) = (self.get)(s).current() {
            self.send(s, SankeyEvent::Activated(item), tx);
        }
    }

    fn input(&self, s: &mut S, input: PlotInput, sizes: FlowSizes, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        match input {
            PlotInput::Resize { width, height, .. } => state.resize([width, height], sizes),
            PlotInput::Hover { at } => state.pointer = at,
            PlotInput::Press { at } => {
                state.pointer = None;
                state.pressed = state.spot_under(at);
                if let Some(spot) = state.pressed {
                    state.current = state.place_of(spot);
                }
                tx.focus(format!("{}/plot", state.key), false);
            }
            PlotInput::Release { at } => {
                let pressed = state.pressed.take();
                if pressed.is_some() && state.spot_under(at) == pressed {
                    self.activate(s, tx);
                }
            }
            PlotInput::Cancel => state.pressed = None,
            PlotInput::Drag { .. } | PlotInput::Wheel { .. } | PlotInput::Zoom { .. } => {}
        }
    }

    /// The keys of the diagram. `true` keeps the key from what is around it.
    fn key(&self, s: &mut S, event: &KeyEvent, messages: &Texts<Messages>, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl || mods.alt {
            return false;
        }
        if let Key::Text(c) = &event.key
            && c.eq_ignore_ascii_case("t")
        {
            self.toggle_table(s, tx);
            return true;
        }
        let state = (self.get_mut)(s);
        if state.shows_table() {
            return scroll_table(&state.key, self.row, &event.key, tx);
        }
        let moved = match &event.key {
            Key::Left => state.step(-1),
            Key::Right => state.step(1),
            Key::Home => state.step(isize::MIN),
            Key::End => state.step(isize::MAX),
            Key::Up => state.step_column(false),
            Key::Down => state.step_column(true),
            Key::Enter => {
                self.activate(s, tx);
                return true;
            }
            // Without anything to clear the key belongs to what is around the chart.
            Key::Escape => return state.current.take().is_some(),
            _ => return false,
        };
        if moved {
            self.say(s, messages, tx);
        }
        true
    }
}

fn faded(color: Color, share: f32) -> Color {
    color.alpha(color.a * share)
}

fn rect_of(rect: [f64; 4]) -> [f32; 4] {
    rect.map(|v| v as f32)
}

/// The stripes over the part of a node that only one side of its links fills (`HRC-035`).
fn difference(state: &SankeyState, node: &NodeBox, kit: &Kit, out: &mut Vec<Patch>) {
    let Some(difference) = state.graph().nodes()[node.node].difference() else {
        return;
    };
    let [x, y, w, h] = rect_of(node.rect);
    let high = ((difference.abs() * state.layout().scale) as f32)
        .max(measures(kit).shape.line_strong)
        .min(h);
    let top = y + h - high;
    let tokens = kit.ext::<ChartTokens>();
    let color = tokens.background;
    out.push(Patch::Rect([x, top, w, high], tokens.axis));
    let count = (high / STRIPE).ceil().max(1.0) as usize;
    for i in 0..count.min(400) {
        let at = top + i as f32 * STRIPE + STRIPE / 2.0;
        if at < y + h {
            let width = measures(kit).shape.line_strong;
            out.push(Patch::Line(vec![[x, at], [x + w, at]], width, color));
        }
    }
}

/// The links with their edges, the nodes and the mark of the current item.
fn marks(state: &SankeyState, kit: &Kit) -> Vec<Patch> {
    let tokens = kit.ext::<ChartTokens>();
    let layout = measures(kit);
    let color = |node: usize| tokens.series[node % tokens.series.len()];
    let current = state.current_spot();
    let mut out = Vec::new();
    for (i, ribbon) in state.layout().ribbons.iter().enumerate() {
        let series = color(state.graph().links()[ribbon.link].from);
        let upper: Vec<[f32; 2]> = ribbon.edge.iter().map(|p| p.map(|v| v as f32)).collect();
        let width = ribbon.width as f32;
        let lower: Vec<[f32; 2]> = upper.iter().map(|p| [p[0], p[1] + width]).collect();
        let on = current == Some(Spot::Ribbon(i));
        let share = match on {
            true => CURRENT_FILL,
            // A narrow link would else hardly be seen.
            false if width <= layout.shape.line_strong => 1.0,
            false => FILL,
        };
        out.push(Patch::Band(
            upper.clone(),
            lower.clone(),
            faded(series, share),
        ));
        if on {
            let edge = |points| Patch::Line(points, layout.focus_width, kit.c.border_focus);
            out.extend([edge(upper), edge(lower)]);
        } else if width > 2.0 * layout.shape.line_strong {
            // A gap, so that links that lie beside each other part without their colors.
            let gap = layout.shape.line;
            out.push(Patch::Line(upper, gap, tokens.background));
        }
    }
    for (i, node) in state.layout().nodes.iter().enumerate() {
        let rect = rect_of(node.rect);
        out.push(Patch::Rect(rect, color(node.node)));
        difference(state, node, kit, &mut out);
        if current == Some(Spot::Node(i)) {
            let [x, y, w, h] = rect;
            let around = vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h], [x, y]];
            out.push(Patch::Line(around, layout.focus_width, kit.c.border_focus));
        }
    }
    out
}

/// The names and values beside the nodes, where they fit (`HRC-014`).
fn labels(state: &SankeyState, kit: &Kit) -> Vec<El> {
    let numbers = Numbers::of(kit);
    let pad = measures(kit).space.related;
    let line = Label::line(kit);
    let graph = state.graph();
    let last = state.layout().nodes.iter();
    let last = last.map(|n| graph.nodes()[n.node].layer).max().unwrap_or(0);
    let width = state.area[0];
    let mut out = Vec::new();
    for (i, node) in state.layout().nodes.iter().enumerate() {
        let facts = &graph.nodes()[node.node];
        let [x, y, w, h] = rect_of(node.rect);
        // From one column to the next, shared where the labels of both point at each other.
        let room = (width - w) / last.max(1) as f32 - w - 2.0 * pad;
        let shared = facts.layer == last || facts.layer + 1 == last;
        let room = if shared && last > 1 { room / 2.0 } else { room };
        let name = facts.node.title.clone();
        let value = Some(numbers.computed(facts.size()));
        let choices = [
            Label::new(name.clone(), value.clone(), false),
            Label::new(name.clone(), value, true),
            Label::new(name, None, false),
        ];
        let found = choices.into_iter().find_map(|label| {
            let [wide, high] = label.size(kit);
            (wide <= room && high <= h.max(line) && h >= line).then_some((label, wide, high))
        });
        let Some((label, wide, high)) = found else {
            continue;
        };
        let left = match facts.layer == last && last > 0 {
            true => x - pad - wide,
            false => x + w + pad,
        };
        let top = (y + (h - high) / 2.0).max(0.0);
        out.push(label.build(format!("{}/label/{i}", state.key), [left, top], None, kit));
    }
    out
}

/// What is at the pointer, or else at the current item.
fn readout(state: &SankeyState, kit: &Kit, messages: &Texts<Messages>) -> Option<El> {
    let (spot, point) = match state.pointer {
        Some(point) => (state.spot_under(point)?, point),
        None => {
            let spot = state.current_spot()?;
            let layout = state.layout();
            let point = match spot {
                Spot::Node(i) => {
                    let [x, y, w, h] = rect_of(layout.nodes.get(i)?.rect);
                    [x + w / 2.0, y + h / 2.0]
                }
                Spot::Ribbon(i) => {
                    let ribbon = layout.ribbons.get(i)?;
                    let p = ribbon.edge.get(ribbon.edge.len() / 2)?;
                    [p[0] as f32, (p[1] + ribbon.width / 2.0) as f32]
                }
            };
            (spot, point)
        }
    };
    let (title, lines) = facts(state, spot, messages)?;
    let lines = lines.into_iter().map(|l| (None, l)).collect();
    Some(card(kit, &state.key, title, lines, |size| {
        beside(state.plot_box, [measures(kit).ring(); 2], kit, point, size)
    }))
}

/// The cells of one row: the nodes first, then the links.
fn row_cells(state: &SankeyState, at: usize, messages: &Texts<Messages>) -> Vec<(String, String)> {
    let nodes = state.graph().nodes();
    let cells = if let Some(node) = nodes.get(at) {
        let note = node.difference().map_or_else(String::new, |d| {
            fill(
                &messages.net_unbalanced,
                &[("value", &messages.numbers.computed(d))],
            )
        });
        [
            node.node.title.clone(),
            messages.numbers.computed(node.size()),
            messages.numbers.computed(node.inflow),
            messages.numbers.computed(node.outflow),
            note,
        ]
    } else {
        let link = at - nodes.len();
        let note = match state.graph().links()[link].amount {
            _ if widened(state, link) => messages.net_widened.clone(),
            a if a.size() > 0.0 => String::new(),
            _ => messages.net_not_drawn.clone(),
        };
        let none = String::new;
        [
            link_name(state, link, messages),
            link_value(state, link, messages),
            none(),
            none(),
            note,
        ]
    };
    cells.map(|c| (c.clone(), c)).to_vec()
}

/// A Sankey diagram of the host's [`SankeyState`], with readout, table and keyboard. It takes the
/// size its parent gives it, so that parent needs a height.
///
/// ```
/// use rune_kit_extended::model::chart::{FlowGraph, FlowLink, FlowNode};
/// use rune_kit_extended::rune::{Cx, El};
/// use rune_kit_extended::rune_kit::Kit;
/// use rune_kit_extended::view::charts::{SankeyChart, SankeyState};
///
/// struct App {
///     budget: SankeyState,
/// }
///
/// fn view(app: &App, _: &mut Cx<App>) -> El {
///     SankeyChart::new(|a: &App| &a.budget, |a: &mut App| &mut a.budget)
///         .build(app, &Kit::neutral(false))
/// }
///
/// let graph = FlowGraph::new(
///     vec![FlowNode::new("in", "Income"), FlowNode::new("rent", "Rent")],
///     vec![FlowLink::new("in", "rent", 900.0)],
/// )?;
/// let budget = SankeyState::new("budget", "Budget", graph);
/// assert_eq!(budget.graph().links().len(), 1);
/// # let _ = view;
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct SankeyChart<S> {
    link: Link<S>,
    data: Loadable<()>,
}

impl<S: 'static> SankeyChart<S> {
    /// A diagram whose state `get` and `get_mut` find.
    pub fn new(
        get: fn(&S) -> &SankeyState,
        get_mut: fn(&mut S) -> &mut SankeyState,
    ) -> SankeyChart<S> {
        SankeyChart {
            link: Link {
                get,
                get_mut,
                emit: None,
                row: 0.0,
            },
            data: Loadable::Ready(()),
        }
    }

    /// Whether the data are there; the chart shows the preset for anything but `Ready`.
    pub fn data(mut self, data: Loadable<()>) -> Self {
        self.data = data;
        self
    }

    /// Reports each completed action.
    pub fn on_event(mut self, f: impl Fn(&mut S, SankeyEvent, &mut Tx) + 'static) -> Self {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// The element.
    pub fn build(mut self, s: &S, kit: &Kit) -> El {
        let state = (self.link.get)(s);
        self.link.row = measures(kit).size.row;
        self.element(state, kit, true)
    }

    fn element(self, state: &SankeyState, kit: &Kit, live: bool) -> El {
        let key = state.key.clone();
        let get_mut = self.link.get_mut;
        let mut root = frame::root(&key, kit);
        if live {
            root = root.on_layout_tx(move |s: &mut S, [_, _, width, height], _| {
                get_mut(s).size = [width, height];
            });
        }
        if !matches!(self.data, Loadable::Ready(())) {
            let preset = loadable(format!("{key}/state"), &self.data, kit, |()| el());
            return root.child(preset.grow(1.0).self_stretch());
        }
        let messages = Texts::<Messages>::of(kit);
        let show = self.link.clone();
        let toggle = tool(
            kit,
            &key,
            Tool::Table,
            [live, false],
            Some(state.shows_table()),
            move |s: &mut S, tx| show.toggle_table(s, tx),
        );
        let bar = Bar::new(vec![toggle]);
        let mut children = head(kit, &key, state.size[0], Some(&state.title), Some(bar));
        children.push(self.plot_box(state, kit, live));
        let note = note(state, &messages);
        if !note.is_empty() && !state.shows_table() {
            children.push(frame::note(&key, note, kit));
        }
        root.children(children)
    }

    fn plot_box(&self, state: &SankeyState, kit: &Kit, live: bool) -> El {
        let messages = Texts::<Messages>::of(kit);
        let table = state.shows_table();
        let summary = summary(state, &messages);
        let mut place = frame::plot_box(&state.key, kit, table, &state.title, summary);
        if live {
            let (keys, words) = (self.link.clone(), messages.clone());
            let get_mut = self.link.get_mut;
            place = place
                .on_key(move |s: &mut S, event, tx| keys.key(s, event, &words, tx))
                .on_layout_tx(move |s: &mut S, [_, _, width, height], _| {
                    get_mut(s).plot_box = [width, height];
                });
        }
        if table {
            return place.child(self.table(state, kit));
        }
        let mut children = vec![self.surface(state, kit, live)];
        children.extend(readout(state, kit, &messages));
        clipped(place, 0.0).children(children)
    }

    fn surface(&self, state: &SankeyState, kit: &Kit, live: bool) -> El {
        let key = format!("{}/surface", state.key);
        let mut surface = col()
            .key(key.clone())
            .grow(1.0)
            .self_stretch()
            .min_w(0.0)
            .min_h(0.0)
            .a11y_hidden();
        if live {
            let layout = measures(kit);
            let sizes = FlowSizes {
                node: f64::from(layout.space.panel),
                gap: f64::from(layout.space.group),
                least: f64::from(layout.shape.line),
            };
            let link = self.link.clone();
            surface = pointed(surface, move |s: &mut S, input, tx| {
                link.input(s, input, sizes, tx);
            });
        }
        let mut children = vec![patches(format!("{key}/marks"), &marks(state, kit))];
        children.extend(labels(state, kit));
        clipped(surface, 0.0).children(children)
    }

    fn table(&self, state: &SankeyState, kit: &Kit) -> El {
        let messages = Texts::<Messages>::of(kit);
        let columns = [
            &messages.net_item,
            &messages.net_value,
            &messages.net_in,
            &messages.net_out,
            &messages.net_note,
        ];
        let of = kit.clone();
        Sheet {
            key: &state.key,
            label: state.title.clone(),
            titles: columns.map(String::clone).to_vec(),
            count: state.graph().nodes().len() + state.graph().links().len(),
            row: self.link.row,
            get: Rc::new(self.link.get),
            get_mut: Rc::new(self.link.get_mut),
            widths: |state| &state.widths,
            widths_mut: |state| &mut state.widths,
            cells: move |state: &SankeyState, at| {
                row_cells(state, at, &Texts::<Messages>::of(&of))
            },
        }
        .build(state, kit)
    }
}

/// A diagram without handlers, for the stories, whose host has no state.
#[cfg(feature = "stories")]
pub(super) fn picture(state: &SankeyState, kit: &Kit) -> El {
    SankeyChart::<SankeyState>::new(|s| s, |s| s).element(state, kit, false)
}
