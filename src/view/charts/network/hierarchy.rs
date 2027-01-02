//! `HierarchyChart`: the builder, the layout and the input (`HRC-011` to `HRC-016`).

use std::collections::HashSet;
use std::rc::Rc;

use rune::{El, Key, KeyEvent, LiveRegion, Tx, col, el};
use rune_kit::Kit;

use super::frame;
use super::geometry::{Place, patches};
use super::hierarchy_state::{HierarchyEvent, HierarchyKind, HierarchyState};
use super::label::Label;
use super::words;
use crate::model::base::{Id, Loadable};
use crate::model::chart::Part;
use crate::model::plot::PlotInput;
use crate::view::charts::head::{Bar, Tool, head, tool};
use crate::view::charts::parts::{beside, card};
use crate::view::charts::table::{Sheet, scroll_table};
use crate::view::charts::texts::Texts;
use crate::view::messages::{Messages, fill};
use crate::view::patterns::{BreadcrumbEvent, Breadcrumbs, Crumb, loadable};
use crate::view::render::{clipped, patches as drawing, pointed};
use crate::view::tokens::{ChartTokens, measures};

type Handler<S> = Rc<dyn Fn(&mut S, HierarchyEvent, &mut Tx)>;

pub(super) type Get<S> = Rc<dyn Fn(&S) -> &HierarchyState>;
pub(super) type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut HierarchyState>;

/// How the handlers find the state and the host.
struct Link<S> {
    get: Get<S>,
    get_mut: GetMut<S>,
    emit: Option<Handler<S>>,
    /// The height of a row of the table, of the `Kit` of the last build.
    row: f32,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Self {
        Link {
            get: Rc::clone(&self.get),
            get_mut: Rc::clone(&self.get_mut),
            emit: self.emit.clone(),
            row: self.row,
        }
    }
}

impl<S: 'static> Link<S> {
    fn send(&self, s: &mut S, event: HierarchyEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    fn say(&self, s: &S, messages: &Texts<Messages>, tx: &mut Tx) {
        let state = (self.get)(s);
        let Some(piece) = state.current_piece() else {
            tx.announce(words::summary(state, messages), LiveRegion::Polite);
            return;
        };
        let name = words::full_name(state, piece.part, messages);
        let values = words::lines(state, piece.part, piece.value, messages).join(", ");
        let said = fill(&messages.net_point, &[("name", &name), ("values", &values)]);
        tx.announce(said, LiveRegion::Polite);
    }

    fn toggle_table(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let on = !state.shows_table();
        state.set_table(on);
        self.send(s, HierarchyEvent::TableToggled(on), tx);
    }

    fn toggle_kind(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let kind = match state.kind() {
            HierarchyKind::Treemap => HierarchyKind::Sunburst,
            HierarchyKind::Sunburst => HierarchyKind::Treemap,
        };
        state.set_kind(kind);
        self.send(s, HierarchyEvent::KindChanged(kind), tx);
    }

    fn focused(&self, s: &mut S, messages: &Texts<Messages>, tx: &mut Tx) {
        let id = (self.get)(s).focus_id();
        self.say(s, messages, tx);
        self.send(s, HierarchyEvent::FocusChanged(id), tx);
    }

    fn up(&self, s: &mut S, messages: &Texts<Messages>, tx: &mut Tx) -> bool {
        let up = (self.get_mut)(s).up();
        if up {
            self.focused(s, messages, tx);
        }
        up
    }

    /// Opens a group, chooses another item and shows the members of "Other" in the table
    /// (`HRC-016`).
    fn act(&self, s: &mut S, part: Part, messages: &Texts<Messages>, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        match part {
            Part::Node(at) if state.data().nodes()[at].is_group() => {
                state.drill(at);
                self.focused(s, messages, tx);
            }
            Part::Node(at) | Part::Rest(at) => {
                let id = state.data().nodes()[at].item.id.clone();
                self.send(s, HierarchyEvent::Activated(id), tx);
            }
            Part::Other { .. } => self.toggle_table(s, tx),
        }
    }

    fn input(
        &self,
        s: &mut S,
        input: PlotInput,
        sizes: [f32; 2],
        messages: &Texts<Messages>,
        tx: &mut Tx,
    ) {
        let state = (self.get_mut)(s);
        match input {
            PlotInput::Resize { width, height, .. } => state.resize([width, height], sizes),
            PlotInput::Hover { at } => state.pointer = at,
            PlotInput::Press { at } => {
                state.pointer = None;
                state.pressed = state.piece_under(at).map(|p| p.part);
                if let Some(group) = state.piece_under(at).map(|p| p.group) {
                    state.current = Some(group);
                }
                tx.focus(format!("{}/plot", state.key), false);
            }
            PlotInput::Release { at } => {
                let pressed = state.pressed.take();
                // A click: the pointer was let go on what it went down on.
                let part = state.piece_under(at).map(|p| p.part);
                if let Some(part) = part.filter(|&p| pressed == Some(p)) {
                    self.act(s, part, messages, tx);
                } else if pressed.is_none() && state.in_hole(at) {
                    self.up(s, messages, tx);
                }
            }
            PlotInput::Cancel => state.pressed = None,
            PlotInput::Drag { .. } | PlotInput::Wheel { .. } | PlotInput::Zoom { .. } => {}
        }
    }

    fn step(&self, s: &mut S, by: isize, messages: &Texts<Messages>, tx: &mut Tx) {
        if (self.get_mut)(s).step(by) {
            self.say(s, messages, tx);
        }
    }

    /// The keys of the chart. `true` keeps the key from what is around the chart.
    fn key(&self, s: &mut S, event: &KeyEvent, messages: &Texts<Messages>, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl || mods.alt {
            return false;
        }
        if let Key::Text(c) = &event.key {
            if c.eq_ignore_ascii_case("t") {
                self.toggle_table(s, tx);
                return true;
            }
            if c.eq_ignore_ascii_case("v") {
                self.toggle_kind(s, tx);
                return true;
            }
        }
        let state = (self.get)(s);
        if state.shows_table() {
            return scroll_table(&state.key, self.row, &event.key, tx);
        }
        match &event.key {
            Key::Left | Key::Up => self.step(s, -1, messages, tx),
            Key::Right | Key::Down => self.step(s, 1, messages, tx),
            Key::Home => self.step(s, isize::MIN, messages, tx),
            Key::End => self.step(s, isize::MAX, messages, tx),
            Key::Enter => {
                if let Some(part) = state.current_piece().map(|p| p.part) {
                    self.act(s, part, messages, tx);
                }
            }
            // Without anything to lead back from the key belongs to what is around.
            Key::Backspace => return self.up(s, messages, tx),
            Key::Escape => {
                return self.up(s, messages, tx) || (self.get_mut)(s).current.take().is_some();
            }
            _ => return false,
        }
        true
    }
}

/// A treemap or sunburst of the host's [`HierarchyState`], with the path to the group it shows,
/// readout, table and keyboard. It takes the size its parent gives it, so that parent needs a
/// height.
///
/// ```
/// use rune_kit_extended::model::chart::{Hierarchy, HierarchyItem};
/// use rune_kit_extended::rune::{Cx, El};
/// use rune_kit_extended::rune_kit::Kit;
/// use rune_kit_extended::view::charts::{HierarchyChart, HierarchyState};
///
/// struct App {
///     spend: HierarchyState,
/// }
///
/// fn view(app: &App, _: &mut Cx<App>) -> El {
///     HierarchyChart::new(|a: &App| &a.spend, |a: &mut App| &mut a.spend)
///         .build(app, &Kit::neutral(false))
/// }
///
/// let data = Hierarchy::new(vec![
///     HierarchyItem::new("eu", "Europe"),
///     HierarchyItem::new("de", "Germany").parent("eu").value(12.5),
/// ])?;
/// let spend = HierarchyState::new("spend", "Spending", data);
/// assert_eq!(spend.data().total(None), 12.5);
/// # let _ = view;
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct HierarchyChart<S> {
    link: Link<S>,
    data: Loadable<()>,
}

impl<S: 'static> HierarchyChart<S> {
    /// A chart whose state `get` and `get_mut` find.
    pub fn new(
        get: fn(&S) -> &HierarchyState,
        get_mut: fn(&mut S) -> &mut HierarchyState,
    ) -> HierarchyChart<S> {
        HierarchyChart::found(Rc::new(get), Rc::new(get_mut))
    }

    /// The same with a state that lies deeper in that of the host.
    pub(in crate::view) fn found(get: Get<S>, get_mut: GetMut<S>) -> HierarchyChart<S> {
        HierarchyChart {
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
    pub fn on_event(mut self, f: impl Fn(&mut S, HierarchyEvent, &mut Tx) + 'static) -> Self {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// The element.
    pub fn build(mut self, s: &S, kit: &Kit) -> El {
        let state = (self.link.get)(s);
        self.link.row = measures(kit).size.row;
        self.element(state, kit, true)
    }

    fn element(self, state: &HierarchyState, kit: &Kit, live: bool) -> El {
        let key = state.key.clone();
        let get_mut = Rc::clone(&self.link.get_mut);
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
        let mut children = self.head(state, kit, live);
        children.extend([self.path(state, kit, live), self.plot_box(state, kit, live)]);
        let note = words::note(state, &messages);
        if !note.is_empty() && !state.shows_table() {
            children.push(frame::note(&key, note, kit));
        }
        root.children(children)
    }

    fn head(&self, state: &HierarchyState, kit: &Kit, live: bool) -> Vec<El> {
        let messages = Texts::<Messages>::of(kit);
        let chart = state.key.as_str();
        let (up, kind, table) = (self.link.clone(), self.link.clone(), self.link.clone());
        let words = messages;
        let sunburst = state.kind() == HierarchyKind::Sunburst;
        let mut buttons = vec![
            tool(
                kit,
                chart,
                Tool::Up,
                [live, state.focus().is_none()],
                None,
                move |s: &mut S, tx| {
                    up.up(s, &words, tx);
                },
            ),
            tool(
                kit,
                chart,
                Tool::Sunburst,
                [live, false],
                Some(sunburst),
                move |s: &mut S, tx| kind.toggle_kind(s, tx),
            ),
            tool(
                kit,
                chart,
                Tool::Table,
                [live, false],
                Some(state.shows_table()),
                move |s: &mut S, tx| table.toggle_table(s, tx),
            ),
        ];
        let kept = buttons.split_off(2);
        let get_mut = Rc::clone(&self.link.get_mut);
        let bar = Bar::new(kept).folding(buttons, state.tools, live, move |s: &mut S| {
            let state = get_mut(s);
            state.tools = !state.tools;
        });
        head(kit, chart, state.size[0], Some(&state.title), Some(bar))
    }

    /// The path from all data to the focus.
    fn path(&self, state: &HierarchyState, kit: &Kit, live: bool) -> El {
        let messages = Texts::<Messages>::of(kit);
        let data = state.data();
        let path = data.path(state.focus());
        // A crumb is known by its depth, which no title of the host can repeat.
        let names = std::iter::once(messages.net_all.clone())
            .chain(path.iter().map(|&at| data.nodes()[at].item.title.clone()));
        let crumbs: Vec<Crumb> = names
            .enumerate()
            .map(|(depth, label)| Crumb {
                id: Id::new(depth.to_string()),
                label,
            })
            .collect();
        let crumbs_key = format!("{}/path", state.key);
        let mut shown = Breadcrumbs::new(crumbs_key, &crumbs).expanded(state.path_expanded);
        if live {
            let (link, words) = (self.link.clone(), messages.clone());
            shown = shown.on_event(move |s: &mut S, event, tx| match event {
                BreadcrumbEvent::Expanded => (link.get_mut)(s).path_expanded = true,
                BreadcrumbEvent::Selected(depth) => {
                    let Ok(depth) = depth.as_str().parse::<usize>() else {
                        return;
                    };
                    let state = (link.get_mut)(s);
                    let path = state.data().path(state.focus());
                    let to = depth.checked_sub(1).and_then(|i| path.get(i));
                    let id = to.map(|&at| state.data().nodes()[at].item.id.clone());
                    if state.set_focus(id.as_ref()) {
                        link.focused(s, &words, tx);
                    }
                }
            });
        }
        shown.build(kit)
    }

    /// The one tab stop of the chart: the picture with what lies on it, or the table.
    fn plot_box(&self, state: &HierarchyState, kit: &Kit, live: bool) -> El {
        let messages = Texts::<Messages>::of(kit);
        let table = state.shows_table();
        let name = match state.kind() {
            HierarchyKind::Treemap => &messages.net_treemap,
            HierarchyKind::Sunburst => &messages.net_sunburst,
        };
        let name = fill(
            &messages.net_path,
            &[("parent", &state.title), ("name", name)],
        );
        let summary = words::summary(state, &messages);
        let mut place = frame::plot_box(&state.key, kit, table, &name, summary);
        if live {
            let (keys, words) = (self.link.clone(), messages.clone());
            let get_mut = Rc::clone(&self.link.get_mut);
            place = place
                .on_key(move |s: &mut S, event, tx| keys.key(s, event, &words, tx))
                .on_layout_tx(move |s: &mut S, [_, _, width, height], _| {
                    get_mut(s).plot_box = [width, height];
                });
        }
        if table {
            return place.child(self.table(state, kit, name));
        }
        let mut children = vec![self.surface(state, kit, live)];
        children.extend(readout(state, kit, &messages));
        clipped(place, 0.0).children(children)
    }

    fn surface(&self, state: &HierarchyState, kit: &Kit, live: bool) -> El {
        let messages = Texts::<Messages>::of(kit);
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
            let band = Label::line(kit) + 2.0 * layout.space.control;
            let sizes = [layout.space.section, band];
            let (link, words) = (self.link.clone(), messages.clone());
            surface = pointed(surface, move |s: &mut S, input, tx| {
                link.input(s, input, sizes, &words, tx);
            });
        }
        let marks = patches(state.pieces(), state.current, kit);
        let mut children = vec![drawing(format!("{key}/marks"), &marks)];
        children.extend(labels(state, kit, &messages));
        clipped(surface, 0.0).children(children)
    }

    fn table(&self, state: &HierarchyState, kit: &Kit, name: String) -> El {
        let messages = Texts::<Messages>::of(kit);
        let columns = [
            &messages.net_item,
            &messages.net_value,
            &messages.net_share,
            &messages.net_note,
        ];
        // The items that the picture merges into "Other" among the parts of the focus.
        let parts = &state.parts;
        let merged = state.pieces().iter().filter(|p| p.level == 0);
        let merged = merged
            .filter_map(|p| match p.part {
                Part::Other { count, .. } => Some(count),
                _ => None,
            })
            .sum::<usize>();
        let merged: Rc<HashSet<usize>> = Rc::new(
            parts
                .iter()
                .rev()
                .take(merged)
                .filter_map(|&(part, _)| match part {
                    Part::Node(at) => Some(at),
                    _ => None,
                })
                .collect(),
        );
        let of = kit.clone();
        Sheet {
            key: &state.key,
            label: name,
            titles: columns.map(String::clone).to_vec(),
            count: state.rows.len(),
            row: self.link.row,
            get: Rc::clone(&self.link.get),
            get_mut: Rc::clone(&self.link.get_mut),
            widths: |state| &state.widths,
            widths_mut: |state| &mut state.widths,
            cells: move |state: &HierarchyState, at| {
                state.rows.get(at).map_or_else(Vec::new, |&node| {
                    row_cells(state, node, merged.contains(&node), &of)
                })
            },
        }
        .build(state, kit)
    }
}

fn row_cells(state: &HierarchyState, at: usize, merged: bool, kit: &Kit) -> Vec<(String, String)> {
    let messages = Texts::<Messages>::of(kit);
    let data = state.data();
    let node = &data.nodes()[at];
    let cells = [
        words::full_name(state, Part::Node(at), &messages),
        words::node_value(node, &messages),
        super::say::share_text(node.total, data.total(state.focus()), &messages),
        words::remarks(node, merged, &messages),
    ];
    cells.map(|c| (c.clone(), c)).to_vec()
}

/// The names and values on the parts, where they fit (`HRC-014`).
fn labels(state: &HierarchyState, kit: &Kit, messages: &Texts<Messages>) -> Vec<El> {
    let space = measures(kit).space;
    let pieces = state.pieces();
    // The groups that have parts drawn inside them.
    let inner = pieces.iter().filter(|p| p.level > 0).map(|p| p.group);
    let inner: HashSet<usize> = inner.collect();
    let mut out = Vec::new();
    for (i, piece) in pieces.iter().enumerate() {
        let name = words::part_name(state, piece.part, messages);
        let value = match piece.part {
            Part::Node(at) => words::node_value(&state.data().nodes()[at], messages),
            _ => messages.numbers.computed(piece.value),
        };
        // A group with parts inside has the height of its band for both.
        let rect = matches!(piece.place, Place::Rect(_));
        let banded = rect && piece.level == 0 && inner.contains(&piece.group);
        let choices = [
            Label::new(name.clone(), Some(value), banded),
            Label::new(name, None, false),
        ];
        // A flat part has room for its name where it has none for the distance above it.
        let pads = [space.control, 0.0].map(|above| [space.related, above]);
        let fitting = choices.into_iter().find_map(|label| {
            let size = label.size(kit);
            let mut places = pads.iter().filter_map(|&pad| piece.place.label(size, pad));
            places.next().map(|at| (label, at))
        });
        if let Some((label, at)) = fitting {
            // Stripes must not run through the words.
            let ground = match piece.part {
                Part::Node(_) => None,
                _ => Some(kit.ext::<ChartTokens>().background),
            };
            out.push(label.build(format!("{}/label/{i}", state.key), at, ground, kit));
        }
    }
    if state.kind() == HierarchyKind::Sunburst {
        out.extend(center(state, kit, messages));
    }
    out
}

/// The focus and its total in the hole of a sunburst.
fn center(state: &HierarchyState, kit: &Kit, messages: &Texts<Messages>) -> Option<El> {
    if state.pieces().is_empty() {
        return None;
    }
    let (center, hole, ..) = state.rings();
    let name = match state.focus() {
        Some(at) => state.data().nodes()[at].item.title.clone(),
        None => messages.net_all.clone(),
    };
    let total = messages.numbers.computed(state.data().total(state.focus()));
    let label = Label::new(name, Some(total), false);
    let [wide, high] = label.size(kit);
    let at = [center[0] - wide / 2.0, center[1] - high / 2.0];
    let fits = wide.hypot(high) <= 2.0 * hole;
    let label = label.build(format!("{}/center", state.key), at, None, kit);
    fits.then(|| label.items_center())
}

/// What is at the pointer, or else at the current part.
fn readout(state: &HierarchyState, kit: &Kit, messages: &Texts<Messages>) -> Option<El> {
    let (piece, point) = match state.pointer {
        Some(point) => (state.piece_under(point)?, point),
        None => {
            let piece = state.current_piece()?;
            (piece, piece.place.middle())
        }
    };
    let title = words::full_name(state, piece.part, messages);
    let lines = words::lines(state, piece.part, piece.value, messages);
    let lines = lines.into_iter().map(|l| (None, l)).collect();
    Some(card(kit, &state.key, title, lines, |size| {
        beside(state.plot_box, [measures(kit).ring(); 2], kit, point, size)
    }))
}

/// A chart without handlers, for the stories, whose host has no state.
#[cfg(feature = "stories")]
pub(super) fn picture(state: &HierarchyState, kit: &Kit) -> El {
    HierarchyChart::<HierarchyState>::new(|s| s, |s| s).element(state, kit, false)
}
