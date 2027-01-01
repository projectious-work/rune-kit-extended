//! `NetworkView`: the tasks of a plan as a network of their dependencies (`task-network`).

use std::rc::Rc;

use rune::{El, Key, KeyEvent, Tx, TxHandler, el};
use rune_kit::{Kit, glyphs};

use super::common::{Emit, Link, is_narrow, say, shell};
use super::edit::PlanProposal;
use super::network_draw::{lines, node_el};
use super::network_edit::NetworkDraft;
use super::network_list::list;
use super::network_state::{NetworkEvent, NetworkItem, NetworkState, Walk};
use super::network_text::{link_name, task_name};
use super::parts::words;
use crate::model::base::{Id, Loadable};
use crate::model::plan::NetworkStep;
use crate::model::plot::PlotInput;
use crate::model::time::Date;
use crate::view::messages::{Messages, fill};
use crate::view::patterns::{FoldedLine, ToolItem, loadable};
use crate::view::render::{arrows, clip, plan_input, pulled};
use crate::view::tokens::measures;

pub(super) type Ties<S> = Link<S, NetworkState, NetworkEvent>;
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
    if matches!(
        (link.get)(s).edit.draft,
        Some(NetworkDraft::Connect { tip: None, .. })
    ) && let NetworkItem::Task(id) = (link.get)(s).item_of(step)
    {
        // The box is the second end of the dependency that is being drawn.
        link.connect_to(s, Some(id.clone()), tx);
        return Some(NetworkItem::Task(id));
    }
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
    if link.edit_keys(s, event, tx) {
        return true;
    }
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

/// A press of a box or a line.
fn press_on<S: 'static>(link: &Ties<S>, s: &mut S, step: NetworkStep, tx: &mut Tx) {
    let again = (link.get)(s).item_of(step);
    if pick(link, s, (step, false), tx).is_none() {
        link.send(s, NetworkEvent::Activated(again), tx);
    }
}

/// The box with a pointer that draws a dependency from it. A finger draws only from the selected one;
/// elsewhere it moves the picture.
fn pulled_box<S: 'static>(link: &Ties<S>, state: &NetworkState, element: El, node: usize) -> El {
    let held = NetworkStep::Node(node);
    let chosen = state.selected_step() == Some(held);
    if !link.live || !link.editable || (link.touch && !chosen) {
        return element;
    }
    let (press, drag) = (link.clone(), link.clone());
    let element = element.on_press(TxHandler::new(move |s: &mut S, tx| {
        tx.focus(format!("{}/graph", (press.get)(s).key), false);
        press_on(&press, s, held, tx);
    }));
    pulled(element, link.touch, move |s: &mut S, pull, tx| {
        drag.pull_box(s, node, pull, tx);
    })
}

/// A press at a point of the picture: it selects what is there, a second one asks for it.
fn press<S: 'static>(link: &Ties<S>, s: &mut S, at: [f32; 2], near: f32, tx: &mut Tx) {
    let state = (link.get)(s);
    match state.hit(at, near) {
        Some(step) => press_on(link, s, step, tx),
        None if state.edit.draft.is_some() => link.finish_draft(s, false, tx),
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

/// The toolbar: the critical part, the view and the list.
fn tools<S: 'static>(link: &Ties<S>, state: &NetworkState, kit: &Kit) -> FoldedLine<S> {
    let messages = kit.ext::<Messages>();
    let get_mut = link.get_mut;
    let name = messages.plan_toolbar.clone();
    let key = format!("{}/toolbar", state.key);
    let mut line = FoldedLine::new(&key, name, move |s: &mut S| &mut get_mut(s).tools);
    let mut add = |item: ToolItem, act: fn(&Ties<S>, &mut S, &mut Tx)| {
        let link = link.clone();
        line.add(item, Rc::new(move |s, tx| act(&link, s, tx)));
    };
    let item = |part: &str, name: &str| ToolItem::action(Id::new(part), name);
    if !state.listed() {
        add(
            item("zoom-out", &messages.network_zoom_out)
                .icon_only(&glyphs::MINUS)
                .group(0),
            |l, s, tx| moved(l, s, |state| state.zoom_by(-1), tx),
        );
        add(
            item("zoom-in", &messages.network_zoom_in)
                .icon_only(&glyphs::PLUS)
                .group(0),
            |l, s, tx| moved(l, s, |state| state.zoom_by(1), tx),
        );
        add(
            item("fit", &messages.network_fit)
                .icon_only(&glyphs::FIT)
                .keep(2),
            |l, s, tx| moved(l, s, NetworkState::fit, tx),
        );
    }
    let marked = state.has_critical();
    let only = ToolItem::switch(
        Id::new("only"),
        messages.network_only.clone(),
        state.critical_only(),
    );
    add(only.keep(3).disabled(!marked), toggle_filter);
    add(
        item("previous", &messages.network_previous)
            .icon_only(&glyphs::CHEVRON_LEFT)
            .group(1)
            .disabled(!marked),
        |l, s, tx| step_critical(l, s, false, tx),
    );
    add(
        item("next", &messages.network_next)
            .icon_only(&glyphs::CHEVRON_RIGHT)
            .group(1)
            .disabled(!marked),
        |l, s, tx| step_critical(l, s, true, tx),
    );
    let list = ToolItem::switch(
        Id::new("list"),
        messages.network_list.clone(),
        state.listed(),
    );
    add(list.keep(1), toggle_list);
    line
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

/// The summary with the keys that change the plan.
fn described<S>(link: &Ties<S>, state: &NetworkState) -> String {
    let said = summary(state, &link.messages);
    match (link.editable, link.structured) {
        (false, _) => said,
        (true, false) => format!("{said}. {}", link.net.keys),
        (true, true) => format!("{said}. {}", link.net.task_keys),
    }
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
        .map(|node| pulled_box(link, state, node_el(link, state, kit, node), node))
        .collect();
    let (mut drawn, signs) = lines(link, state, kit);
    let (arrow, marks) = link.draft_marks(state, kit);
    drawn.extend(arrow);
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
        .children(boxes)
        .children(marks);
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
        .description(described(link, state))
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

    /// Writes dates in the host's way instead of `2 Mar 2026`.
    pub fn format_date(mut self, format: impl Fn(Date) -> String + 'static) -> NetworkView<S> {
        self.link.dated(format);
        self
    }

    /// Lets the user create and delete dependencies: by a drag from box to box, by keys and by buttons.
    /// Each step asks [`NetworkView::on_proposal`] once; the plan stays until the host sets another
    /// one. Off unless turned on.
    pub fn editable(mut self, editable: bool) -> NetworkView<S> {
        self.link.editable = editable;
        self
    }

    /// Where the plan may change, lets the user create, rename and delete tasks too.
    pub fn structure(mut self, structure: bool) -> NetworkView<S> {
        self.link.structured = structure;
        self
    }

    /// The tasks that the user cannot change; no new dependency may lead to them.
    pub fn locked(mut self, tasks: impl IntoIterator<Item = Id>) -> NetworkView<S> {
        self.link.locked = Rc::new(tasks.into_iter().collect());
        self
    }

    /// Reports each change that the user asks for. The host answers with [`NetworkState::accept`] or
    /// [`NetworkState::reject`].
    pub fn on_proposal(
        mut self,
        f: impl Fn(&mut S, PlanProposal, &mut Tx) + 'static,
    ) -> NetworkView<S> {
        self.link.plans = Some(Rc::new(f));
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

    /// The element. An open menu of its buttons is part of it, which a page that scrolls may cut off;
    /// [`Self::build_in`] puts it above all.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let mut layer = Vec::new();
        let view = self.build_in(s, kit, &mut layer);
        view.children(layer)
    }

    /// Like [`Self::build`], with an open menu in `layer`, which the host draws last.
    pub fn build_in(mut self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        self.link.dressed(kit);
        let state = (self.link.get)(s);
        let ready = matches!(self.data, Loadable::Ready(()));
        let bar = ready.then(|| tools(&self.link, state, kit).build(&state.tools, kit, layer));
        let layout = measures(kit);
        let root = shell(&state.key, kit).gap(layout.space.group).children(bar);
        if !ready {
            let key = format!("{}/state", state.key);
            return root.child(loadable(key, &self.data, kit, |()| el()));
        }
        let shown = if state.listed() {
            list(&self.link, state, kit)
        } else {
            graph(&self.link, state, kit, &self.name)
        };
        if !self.link.editable {
            return root.child(shown);
        }
        let line = self.link.edit_line(state, kit, layer);
        let notice = self.link.edit_notice(state, kit);
        if is_narrow(state.size[0], kit) {
            // On a phone the buttons are near the thumb.
            root.children(notice).child(shown).child(line)
        } else {
            root.child(line).children(notice).child(shown)
        }
    }

    /// The picture alone, without handlers, for a story whose host has no state.
    #[cfg(feature = "stories")]
    pub(super) fn picture(mut self, state: &NetworkState, kit: &Kit) -> El {
        self.link.dressed(kit);
        self.link.live = false;
        graph(&self.link, state, kit, &self.name)
    }
}
