//! `NetworkView`: the tasks of a plan as a network of their dependencies (`task-network`).

use std::rc::Rc;

use rune::{El, Key, KeyEvent, Tx, el};
use rune_kit::{Kit, glyphs};

use super::common::{Emit, Link, button_group, grouped_toolbar, say, shell, sign_button};
use super::network_draw::{lines, node_el};
use super::network_list::list;
use super::network_state::{NetworkEvent, NetworkItem, NetworkState, Walk};
use super::network_text::{link_name, task_name};
use super::parts::{button, words};
use super::text::Dates;
use crate::model::base::Loadable;
use crate::model::plan::NetworkStep;
use crate::model::plot::PlotInput;
use crate::model::time::Date;
use crate::view::messages::{Messages, fill};
use crate::view::patterns::loadable;
use crate::view::render::{arrows, clip, plan_input};
use crate::view::tokens::measures;

pub(super) type Ties<S> = Link<S, NetworkState, NetworkEvent>;
/// What a button of the toolbar does.
type Act<S> = fn(&Ties<S>, &mut S, &mut Tx);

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
pub(super) fn pick<S: 'static>(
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
pub(super) fn moved<S: 'static>(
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
pub(super) fn keys<S: 'static>(link: &Ties<S>, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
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
        PlotInput::Zoom { at, factor } => {
            moved(link, s, |state| state.zoom_about(at, factor), tx);
        }
        PlotInput::Hover { .. } => {}
    }
}

/// The groups of the toolbar: the view, the critical part, and the list.
fn tools<S: 'static>(link: &Ties<S>, state: &NetworkState, kit: &Kit) -> Vec<El> {
    let messages = kit.ext::<Messages>();
    let key = |name: &str| format!("{}/toolbar/{name}", state.key);
    let sign = |glyph, label: &str, name, enabled: bool, act: Act<S>| {
        let link = link.clone();
        let live = link.live && enabled;
        sign_button(kit, glyph, label, key(name), live, move |s: &mut S, tx| {
            act(&link, s, tx);
        })
    };
    let switch = |label: &str, name, on, enabled: bool, act: Act<S>| {
        let link = link.clone();
        let live = link.live && enabled;
        button(
            kit,
            label,
            key(name),
            Some(on),
            live,
            move |s: &mut S, tx| {
                act(&link, s, tx);
            },
        )
    };
    let marked = state.has_critical();
    let mut out = Vec::new();
    if !state.listed() {
        out.push(button_group(
            kit,
            vec![
                sign(
                    &glyphs::MINUS,
                    &messages.network_zoom_out,
                    "zoom-out",
                    true,
                    |l, s, tx| {
                        moved(l, s, |state| state.zoom_by(-1), tx);
                    },
                ),
                sign(
                    &glyphs::PLUS,
                    &messages.network_zoom_in,
                    "zoom-in",
                    true,
                    |l, s, tx| {
                        moved(l, s, |state| state.zoom_by(1), tx);
                    },
                ),
                sign(
                    &glyphs::FIT,
                    &messages.network_fit,
                    "fit",
                    true,
                    |l, s, tx| {
                        moved(l, s, NetworkState::fit, tx);
                    },
                ),
            ],
        ));
    }
    let only = state.critical_only();
    out.push(button_group(
        kit,
        vec![
            switch(&messages.network_only, "only", only, marked, toggle_filter),
            sign(
                &glyphs::CHEVRON_LEFT,
                &messages.network_previous,
                "previous",
                marked,
                |l, s, tx| {
                    step_critical(l, s, false, tx);
                },
            ),
            sign(
                &glyphs::CHEVRON_RIGHT,
                &messages.network_next,
                "next",
                marked,
                |l, s, tx| {
                    step_critical(l, s, true, tx);
                },
            ),
        ],
    ));
    let listed = state.listed();
    out.push(switch(
        &messages.network_list,
        "list",
        listed,
        true,
        toggle_list,
    ));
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
    let (layers, rows) = state.shown();
    let boxes: Vec<El> = state
        .net()
        .nodes_in(layers, rows)
        .into_iter()
        .map(|node| node_el(link, state, kit, node))
        .collect();
    let (drawn, signs) = lines(link, state, kit);
    let mut all = el()
        .key(format!("{}/surface", state.key))
        .w_full()
        .h_full()
        .child(arrows(
            format!("{}/lines", state.key),
            &drawn,
            kit.c.bg_base,
        ))
        .children(signs)
        .children(boxes);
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
        let tools = if ready {
            tools(&self.link, state, kit)
        } else {
            Vec::new()
        };
        let layout = measures(kit);
        let bar = grouped_toolbar(&state.key, kit, tools);
        let root = shell(&state.key, kit).gap(layout.space.group).child(bar);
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
