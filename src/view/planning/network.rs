//! `NetworkView`: the tasks of a plan as a network of their dependencies (`task-network`).

use std::rc::Rc;

use rune::{El, Key, KeyEvent, Tx, col, el, row, text};
use rune_kit::Kit;

use super::common::{Emit, Link, PAGE, say, shell, toolbar};
use super::network_state::{NetworkEvent, NetworkItem, NetworkState, TITLE_ZOOM, Walk};
use super::network_text::{link_name, sign, task_name};
use super::parts::{button, words};
use super::text::{Dates, when};
use crate::model::base::Loadable;
use crate::model::plan::{Kind, NetworkStep};
use crate::model::plot::{PaintRole, PlotInput, Primitive, StrokePattern};
use crate::model::time::Date;
use crate::view::messages::{Messages, fill};
use crate::view::patterns::loadable;
use crate::view::render::{clip, clipped, lines_in, plan_input};
use crate::view::tokens::{ChartTokens, PlanningTokens, measures};

/// The zoom from which a box has its dates.
const DATES_ZOOM: f32 = 0.8;

type Ties<S> = Link<S, NetworkState, NetworkEvent>;
type Act<S> = fn(&Ties<S>, &mut S, &mut Tx);
/// A button of the toolbar: its text, the end of its key, whether it is pressed, whether it can
/// be pressed and what it does.
type Tool<'a, S> = (&'a str, &'static str, Option<bool>, bool, Act<S>);

/// The tasks of a plan in layers from left to right, joined by the arrows of their dependencies.
///
/// Give it room to grow into: it takes the size its parent gives it.
#[must_use = "build gives the element"]
pub struct NetworkView<S> {
    name: String,
    link: Ties<S>,
    data: Loadable<()>,
}

/// Makes the box or line there the selected one, says it and reports it.
fn pick<S: 'static>(
    link: &Ties<S>,
    s: &mut S,
    (step, by_target): (NetworkStep, bool),
    tx: &mut Tx,
) -> Option<NetworkItem> {
    // The lines are drawn where they are now, so the boxes must not glide after them.
    tx.instant();
    let state = (link.get_mut)(s);
    let item = state.pick(step, by_target)?;
    let net = state.net();
    let name = match step {
        NetworkStep::Node(n) => task_name(state, net.nodes()[n].task, &link.messages, &link.dates),
        NetworkStep::Link(l) => link_name(state, net.links()[l].dependency, &link.messages),
    };
    say(tx, name);
    link.send(s, NetworkEvent::Selected(Some(item.clone())), tx);
    Some(item)
}

/// Reports a change of the shown part, if there was one.
fn moved<S: 'static>(
    link: &Ties<S>,
    s: &mut S,
    change: impl FnOnce(&mut NetworkState) -> bool,
    tx: &mut Tx,
) {
    tx.instant();
    if change((link.get_mut)(s)) {
        link.send(s, NetworkEvent::ViewChanged, tx);
    }
}

fn toggle_filter<S: 'static>(link: &Ties<S>, s: &mut S, tx: &mut Tx) {
    let state = (link.get_mut)(s);
    let only = !state.critical_only();
    tx.instant();
    if state.filter(only) {
        link.send(s, NetworkEvent::FilterChanged(only), tx);
    }
}

fn toggle_list<S: 'static>(link: &Ties<S>, s: &mut S, tx: &mut Tx) {
    let state = (link.get_mut)(s);
    let listed = !state.listed();
    if state.set_listed(listed) {
        // The keys work on in what is shown now.
        let shown = if listed { "list" } else { "graph" };
        tx.focus(format!("{}/{shown}", state.key), false);
        link.send(s, NetworkEvent::ListChanged(listed), tx);
    }
}

fn step_critical<S: 'static>(link: &Ties<S>, s: &mut S, forward: bool, tx: &mut Tx) {
    if let Some(step) = (link.get)(s).next_critical(forward) {
        pick(link, s, (step, false), tx);
    }
}

/// The keys of the picture and of the list.
fn keys<S: 'static>(link: &Ties<S>, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
    let mods = event.mods;
    if mods.cmd || mods.ctrl || mods.alt {
        return false;
    }
    let state = (link.get)(s);
    let listed = state.listed();
    let walk = match &event.key {
        Key::Left | Key::Right | Key::Up | Key::Down if listed => return false,
        Key::Left | Key::Right | Key::Up | Key::Down if mods.shift => {
            let frame = state.frame();
            let [x, y] = [0, 1].map(|i| frame.node[i] + frame.gap[i]);
            let by = match event.key {
                Key::Left => [-x / 2.0, 0.0],
                Key::Right => [x / 2.0, 0.0],
                Key::Up => [0.0, -y],
                _ => [0.0, y],
            };
            moved(link, s, |state| state.pan(by), tx);
            return true;
        }
        Key::Right => Walk::Forward,
        Key::Left => Walk::Back,
        Key::Up => Walk::Up,
        Key::Down => Walk::Down,
        Key::Home => Walk::First,
        Key::End => Walk::Last,
        Key::Enter if !listed => {
            if let Some(item) = state.selected().cloned() {
                link.send(s, NetworkEvent::Activated(item), tx);
            }
            return true;
        }
        Key::Escape if state.selected().is_some() => {
            (link.get_mut)(s).select(None);
            link.send(s, NetworkEvent::Selected(None), tx);
            return true;
        }
        Key::Text(c) => return letter(link, s, c, tx),
        _ => return false,
    };
    if let Some(target) = state.walk(walk) {
        pick(link, s, target, tx);
    }
    true
}

fn letter<S: 'static>(link: &Ties<S>, s: &mut S, typed: &str, tx: &mut Tx) -> bool {
    match typed.to_ascii_lowercase().as_str() {
        "+" | "=" => moved(link, s, |state| state.zoom_by(1), tx),
        "-" => moved(link, s, |state| state.zoom_by(-1), tx),
        "f" => moved(link, s, NetworkState::fit, tx),
        "o" => toggle_filter(link, s, tx),
        "n" => step_critical(link, s, true, tx),
        "p" => step_critical(link, s, false, tx),
        "l" => toggle_list(link, s, tx),
        _ => return false,
    }
    true
}

/// A press at a point of the picture: it selects what is there, a second one asks for it.
fn press<S: 'static>(link: &Ties<S>, s: &mut S, at: [f32; 2], near: f32, tx: &mut Tx) {
    let state = (link.get)(s);
    match state.hit(at, near) {
        Some(step) => {
            let again = state.item_of(step);
            if pick(link, s, (step, false), tx).is_none() {
                link.send(s, NetworkEvent::Activated(again), tx);
            }
        }
        None if state.selected().is_some() => {
            (link.get_mut)(s).select(None);
            link.send(s, NetworkEvent::Selected(None), tx);
        }
        None => {}
    }
}

/// Pointer, wheel and layout of the picture.
fn input<S: 'static>(link: &Ties<S>, s: &mut S, input: PlotInput, near: f32, tx: &mut Tx) {
    match input {
        PlotInput::Resize { width, height, .. } => {
            // The boxes must not glide from full size to the fitted one.
            tx.instant();
            (link.get_mut)(s).resize([width, height], link.high.head);
        }
        PlotInput::Press { at } => {
            let state = (link.get_mut)(s);
            state.grab(at);
            tx.focus(format!("{}/graph", state.key), false);
        }
        PlotInput::Drag { at } => (link.get_mut)(s).drag(at),
        PlotInput::Release { at } => match (link.get_mut)(s).release() {
            Some(true) => link.send(s, NetworkEvent::ViewChanged, tx),
            Some(false) => press(link, s, at, near, tx),
            None => {}
        },
        PlotInput::Cancel => {
            tx.instant();
            (link.get_mut)(s).cancel();
        }
        PlotInput::Wheel { dx, dy, .. } => moved(link, s, |state| state.pan([-dx, -dy]), tx),
        PlotInput::Hover { .. } => {}
    }
}

fn buttons<S: 'static>(link: &Ties<S>, state: &NetworkState, kit: &Kit) -> Vec<El> {
    let messages = kit.ext::<Messages>();
    let marked = state.has_critical();
    let all: [Tool<S>; 7] = [
        (
            &messages.network_zoom_out,
            "zoom-out",
            None,
            true,
            |l, s, tx| {
                moved(l, s, |state| state.zoom_by(-1), tx);
            },
        ),
        (
            &messages.network_zoom_in,
            "zoom-in",
            None,
            true,
            |l, s, tx| {
                moved(l, s, |state| state.zoom_by(1), tx);
            },
        ),
        (&messages.network_fit, "fit", None, true, |l, s, tx| {
            moved(l, s, NetworkState::fit, tx);
        }),
        (
            &messages.network_only,
            "only",
            Some(state.critical_only()),
            marked,
            toggle_filter,
        ),
        (
            &messages.network_previous,
            "previous",
            None,
            marked,
            |l, s, tx| {
                step_critical(l, s, false, tx);
            },
        ),
        (&messages.network_next, "next", None, marked, |l, s, tx| {
            step_critical(l, s, true, tx);
        }),
        (
            &messages.network_list,
            "list",
            Some(state.listed()),
            true,
            toggle_list,
        ),
    ];
    let ready = link.live;
    all.into_iter()
        .map(|(label, name, pressed, enabled, act)| {
            let link = link.clone();
            let key = format!("{}/toolbar/{name}", state.key);
            button(
                kit,
                label,
                key,
                pressed,
                ready && enabled,
                move |s: &mut S, tx| act(&link, s, tx),
            )
        })
        .collect()
}

/// The box of the task of a node, where the view stands.
fn node_el<S>(link: &Ties<S>, state: &NetworkState, kit: &Kit, node: usize) -> El {
    let layout = measures(kit);
    let tokens = kit.ext::<PlanningTokens>();
    let net = state.net();
    let [x, y, w, h] = net.rect(node, &state.frame());
    let at = net.nodes()[node].task;
    let task = &state.plan().tasks()[at];
    let scheduled = &state.schedule()[at];
    let critical = state.critical().tasks.contains(task.id());
    let selected = state.current() == Some(task.id());
    let (width, color) = if selected {
        (2.0 * layout.shape.line_strong, kit.c.border_focus)
    } else if critical {
        (layout.shape.line_strong, tokens.conflict)
    } else {
        (layout.shape.line, tokens.dependency)
    };
    // Signs that do not depend on color: critical, milestone and summary.
    let kind = match scheduled.kind {
        Kind::Milestone => "◆ ",
        Kind::Summary => "Σ ",
        _ => "",
    };
    let mark = if critical { "! " } else { "" };
    let title = format!("{mark}{kind}{}", task.title());
    let frame = col()
        .key(format!("{}/task/{}", state.key, task.id()))
        .role("option")
        .label(task_name(state, at, &link.messages, &link.dates))
        .a11y_selected(selected)
        .focusable(false)
        .size(w, h)
        .fill(kit.c.bg_base)
        .border(width, color)
        .radius(layout.shape.control);
    // Room between title and bar where no dates stand between them and fill the box.
    let gap = match state.zoom() {
        zoom if zoom < DATES_ZOOM => layout.space.control,
        _ => 0.0,
    };
    let mut out = clipped(frame, layout.shape.control)
        .justify_center()
        .gap(gap)
        .px(layout.space.related * state.zoom());
    if selected {
        let selection = kit.ext::<ChartTokens>().selection;
        let tint = el().w(w).h(h).fill(selection.alpha(selection.a * 0.2));
        out = out.child(tint.a11y_hidden().absolute(0.0, 0.0));
    }
    if state.zoom() >= TITLE_ZOOM {
        let line = words(kit, title)
            .font(kit.ty.small_medium)
            .truncate()
            .min_w(0.0);
        out = out.child(row().min_w(0.0).a11y_hidden().child(line));
    }
    if state.zoom() >= DATES_ZOOM {
        let done = format!("{:.0}%", scheduled.progress * 100.0);
        let dates = format!("{} · {done}", when(scheduled, &link.messages, &link.dates));
        let line = words(kit, dates)
            .color(kit.c.text_muted)
            .truncate()
            .min_w(0.0);
        out = out.child(row().min_w(0.0).a11y_hidden().child(line));
    }
    let track = (w - 2.0 * (layout.space.related * state.zoom() + width)).max(0.0);
    let bar = el()
        .w(track)
        .h(layout.space.control * state.zoom())
        .fill(tokens.non_working)
        .a11y_hidden()
        .child(
            el().w(track * scheduled.progress as f32)
                .h(layout.space.control * state.zoom())
                .fill(tokens.task),
        );
    out.child(bar)
        .absolute(x - state.offset[0], y - state.offset[1])
}

/// The lines of the shown links with their arrows, and what is written on them.
struct Lines {
    plain: Vec<Primitive>,
    critical: Vec<Primitive>,
    signs: Vec<El>,
}

fn lines<S>(link: &Ties<S>, state: &NetworkState, kit: &Kit) -> Lines {
    let layout = measures(kit);
    let net = state.net();
    let frame = state.frame();
    let [left, top] = state.offset;
    let mut out = Lines {
        plain: Vec::new(),
        critical: Vec::new(),
        signs: Vec::new(),
    };
    let selected = state.selected_step();
    for at in net.links_in(state.shown().0) {
        let route: Vec<[f32; 2]> = net
            .route(at, &frame)
            .into_iter()
            .map(|[x, y]| [x - left, y - top])
            .collect();
        let above = route.iter().all(|p| p[1] < 0.0);
        if above || route.iter().all(|p| p[1] > state.size[1]) {
            continue;
        }
        let Some(&end) = route.last() else { continue };
        let dependency = net.links()[at].dependency;
        let id = state.plan().dependencies()[dependency].id();
        let critical = state.critical().links.contains(id);
        let chosen = selected == Some(NetworkStep::Link(at));
        let line = |points, width, role| Primitive::Polyline {
            points,
            width,
            pattern: StrokePattern::Solid,
            role,
        };
        if chosen {
            let halo = 5.0 * layout.shape.line_strong;
            out.plain
                .push(line(route.clone(), halo, PaintRole::Selection));
        }
        let (into, width, head) = if critical {
            let width = 1.75 * layout.shape.line_strong;
            (&mut out.critical, width, layout.space.related)
        } else {
            let width = layout.shape.line;
            (&mut out.plain, width, layout.space.control)
        };
        let back = end[0] - head * state.zoom().max(0.6);
        let side = head * state.zoom().max(0.6);
        into.push(line(route, width, PaintRole::Dependency));
        let arrow = vec![[back, end[1] - side], end, [back, end[1] + side]];
        into.push(line(arrow, width, PaintRole::Dependency));
        let text = sign(state, dependency, &link.messages);
        if state.zoom() >= 0.8 && !text.is_empty() {
            let room = frame.gap[0];
            let high = link.high.title;
            let label = row()
                .size(room, high)
                .justify_end()
                .items_center()
                .px(layout.space.control)
                .a11y_hidden()
                .child(
                    words(kit, text)
                        .color(kit.c.text_muted)
                        .truncate()
                        .min_w(0.0),
                );
            out.signs.push(label.absolute(end[0] - room, end[1] - high));
        }
    }
    out
}

/// What a selected link is to assistive technology: the boxes say the rest.
fn selected_link<S>(link: &Ties<S>, state: &NetworkState, kit: &Kit) -> Option<(String, El)> {
    let Some(NetworkStep::Link(at)) = state.selected_step() else {
        return None;
    };
    let dependency = state.net().links()[at].dependency;
    let id = state.plan().dependencies()[dependency].id();
    let key = format!("{}/link/{id}", state.key);
    let [x, y] = state.net().route(at, &state.frame()).pop()?;
    let small = measures(kit).shape.line;
    let element = el()
        .key(key.clone())
        .role("option")
        .label(link_name(state, dependency, &link.messages))
        .a11y_selected(true)
        .size(small, small)
        .absolute(x - state.offset[0], y - state.offset[1]);
    Some((key, element))
}

fn summary(state: &NetworkState, messages: &Messages) -> String {
    let marked = state.critical().tasks.len() + state.critical().links.len();
    fill(
        &messages.network_summary,
        &[
            ("tasks", &state.net().nodes().len().to_string()),
            ("links", &state.net().links().len().to_string()),
            ("critical", &marked.to_string()),
        ],
    )
}

/// The key of the built element that is selected: a shown box, or the given one of a link.
fn active_key(state: &NetworkState, link: Option<&str>) -> Option<String> {
    let Some(NetworkStep::Node(node)) = state.selected_step() else {
        return link.map(str::to_owned);
    };
    let (layers, rows) = state.shown();
    let task = &state.plan().tasks()[state.net().nodes()[node].task];
    let shown = state.net().nodes_in(layers, rows).contains(&node);
    shown.then(|| format!("{}/task/{}", state.key, task.id()))
}

/// The picture: lines below, boxes above them.
fn graph<S: 'static>(link: &Ties<S>, state: &NetworkState, kit: &Kit, name: &str) -> El {
    let layout = measures(kit);
    let tokens = kit.ext::<PlanningTokens>();
    let drawn = lines(link, state, kit);
    let (layers, rows) = state.shown();
    let boxes: Vec<El> = state
        .net()
        .nodes_in(layers, rows)
        .into_iter()
        .map(|node| node_el(link, state, kit, node))
        .collect();
    let mut all = el()
        .key(format!("{}/surface", state.key))
        .w_full()
        .h_full()
        .child(lines_in(
            format!("{}/lines", state.key),
            kit,
            &drawn.plain,
            tokens.dependency,
        ))
        .child(lines_in(
            format!("{}/critical", state.key),
            kit,
            &drawn.critical,
            tokens.conflict,
        ))
        .children(boxes)
        .children(drawn.signs);
    let chosen = selected_link(link, state, kit);
    let active = active_key(state, chosen.as_ref().map(|(key, _)| key.as_str()));
    all = all.children(chosen.map(|(_, element)| element));
    if state.net().nodes().is_empty() {
        let none = words(kit, link.messages.plan_no_tasks.clone());
        all = all.child(none.absolute(layout.space.group, layout.space.group));
    }
    if link.live {
        let near = layout.space.related;
        let turn = link.clone();
        let within = format!("{}/graph", state.key);
        all = plan_input(
            all,
            move |s: &mut S, event, tx| input(&turn, s, event, near, tx),
            Some(within),
        );
    }
    let mut out = el()
        .key(format!("{}/graph", state.key))
        .role("listbox")
        .label(name.to_owned())
        .description(summary(state, &link.messages))
        .focusable(true)
        .grow(1.0)
        .self_stretch()
        .min_w(0.0)
        .min_h(0.0)
        .child(
            clip(all.absolute(0.0, 0.0))
                .absolute(0.0, 0.0)
                .w_full()
                .h_full(),
        );
    if link.live {
        let keys_of = link.clone();
        out = out.on_key(move |s: &mut S, event, tx| keys(&keys_of, s, event, tx));
    }
    if let Some(active) = active {
        out = out.active_descendant(active);
    }
    out
}

/// One task of the list: a button with its title and, below, everything about it.
fn entry<S: 'static>(link: &Ties<S>, state: &NetworkState, kit: &Kit, node: usize) -> El {
    let space = measures(kit).space;
    let at = state.net().nodes()[node].task;
    let task = &state.plan().tasks()[at];
    let name = task_name(state, at, &link.messages, &link.dates);
    let key = format!("{}/list/{}", state.key, task.id());
    let chosen = Some(state.current() == Some(task.id()));
    let go = link.clone();
    let title = button(
        kit,
        task.title(),
        key,
        chosen,
        link.live,
        move |s: &mut S, tx| {
            pick(&go, s, (NetworkStep::Node(node), false), tx);
        },
    );
    col()
        .role("listitem")
        .label(name.clone())
        .self_stretch()
        .gap(space.hairline)
        .child(row().child(title))
        .child(
            text(name)
                .font(kit.ty.small)
                .color(kit.c.text_muted)
                .a11y_hidden(),
        )
}

/// The tasks of the shown network as a list, page by page (`TNW-051`).
fn list<S: 'static>(link: &Ties<S>, state: &NetworkState, kit: &Kit) -> El {
    let space = measures(kit).space;
    let total = state.net().nodes().len();
    let page = state.page.min(total.saturating_sub(1) / PAGE);
    let end = (page * PAGE + PAGE).min(total);
    let entries: Vec<El> = (page * PAGE..end)
        .map(|node| entry(link, state, kit, node))
        .collect();
    let mut ways = Vec::new();
    for (to, label, name, shown) in [
        (
            page.wrapping_sub(1),
            &link.messages.plan_list_previous,
            "earlier",
            page > 0,
        ),
        (page + 1, &link.messages.plan_list_next, "more", end < total),
    ] {
        if shown {
            let turn = link.clone();
            let key = format!("{}/list-{name}", state.key);
            ways.push(button(
                kit,
                label,
                key,
                None,
                link.live,
                move |s: &mut S, tx| {
                    moved(
                        &turn,
                        s,
                        |state| {
                            state.page = to;
                            true
                        },
                        tx,
                    );
                },
            ));
        }
    }
    let keys_of = link.clone();
    let list = col()
        .key(format!("{}/list", state.key))
        .focusable(link.live)
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .gap(space.related);
    let mut out = clip(list)
        .child(row().gap(space.control).children(ways))
        .child(
            col()
                .role("list")
                .label(link.messages.network_list_title.clone())
                .self_stretch()
                .gap(space.related)
                .children(entries),
        );
    if link.live {
        out = out.on_key(move |s: &mut S, event, tx| keys(&keys_of, s, event, tx));
    }
    out
}

impl<S: 'static> NetworkView<S> {
    /// The view named `name` to assistive technology. `get` and `get_mut` find its state.
    pub fn new(
        name: impl Into<String>,
        get: fn(&S) -> &NetworkState,
        get_mut: fn(&mut S) -> &mut NetworkState,
    ) -> NetworkView<S> {
        NetworkView {
            name: name.into(),
            link: Link::new(get, get_mut),
            data: Loadable::Ready(()),
        }
    }

    /// Shows the preset of this state instead of the network.
    pub fn data(mut self, data: Loadable<()>) -> NetworkView<S> {
        self.data = data;
        self
    }

    /// Writes dates in the host's way instead of `2026-03-02`.
    pub fn format_date(mut self, format: impl Fn(Date) -> String + 'static) -> NetworkView<S> {
        let format: Dates = Rc::new(format);
        self.link.dates = format;
        self
    }

    /// Reports each completed action.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, NetworkEvent, &mut Tx) + 'static,
    ) -> NetworkView<S> {
        let emit: Emit<S, NetworkEvent> = Rc::new(f);
        self.link.emit = Some(emit);
        self
    }

    /// The element.
    pub fn build(mut self, s: &S, kit: &Kit) -> El {
        self.link.dressed(kit);
        let state = (self.link.get)(s);
        let ready = matches!(self.data, Loadable::Ready(()));
        let mut tools = buttons(&self.link, state, kit);
        if !ready {
            tools.clear();
        }
        let root = shell(&state.key, kit).child(toolbar(&state.key, kit, tools));
        if !ready {
            let key = format!("{}/state", state.key);
            return root.child(loadable(key, &self.data, kit, |()| el()));
        }
        if state.listed() {
            return root.child(list(&self.link, state, kit));
        }
        root.child(graph(&self.link, state, kit, &self.name))
    }

    /// The picture alone, without handlers, for a story whose host has no state.
    #[cfg(feature = "stories")]
    pub(super) fn picture(mut self, state: &NetworkState, kit: &Kit) -> El {
        self.link.dressed(kit);
        self.link.live = false;
        graph(&self.link, state, kit, &self.name)
    }
}
