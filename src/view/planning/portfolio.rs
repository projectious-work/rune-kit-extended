//! `PortfolioView`: several projects on one time axis, their scenarios side by side and the
//! resources that they share (`portfolio-views`).

use std::rc::Rc;

use rune::{El, GrowthSpec, Key, KeyEvent, ScrollPos, ScrollSpec, Tx, TxHandler, col, el};
use rune_kit::{Kit, glyphs};

use super::common::{Emit, Link, choice, head_line, is_narrow, rule, say, shell, wide_choice};
use super::portfolio_edit::PortfolioProposal;
use super::portfolio_rows::{Plot, Says, Ties};
use super::portfolio_state::{PortfolioEvent, PortfolioItem, PortfolioMode, PortfolioState};
use crate::model::base::{Id, Loadable, effort};
use crate::model::time::Date;
use crate::view::messages::{PortfolioMessages, fill};
use crate::view::patterns::{FoldedToolbar, StatePanel, ToolChoice, ToolItem, loadable};
use crate::view::tokens::{ChartTokens, measures};

/// The projects of a portfolio, to compare them, their scenarios and their shared resources.
///
/// The view reads the figures only. With [`PortfolioView::editable`] it proposes to move projects of
/// the shown scenario, and the host answers. The host opens a project on [`PortfolioEvent::Activated`], such
/// as in a [`GanttView`](super::GanttView).
///
/// Give it room to grow into: it takes the size its parent gives it.
#[must_use = "build gives the element"]
pub struct PortfolioView<S> {
    name: String,
    link: Ties<S>,
    data: Loadable<()>,
}

fn step_to<S: 'static>(
    link: &Ties<S>,
    s: &mut S,
    row: usize,
    texts: &PortfolioMessages,
    tx: &mut Tx,
) {
    let state = (link.get_mut)(s);
    let Some(item) = state
        .count()
        .checked_sub(1)
        .and_then(|last| state.item(row.min(last)))
    else {
        return;
    };
    if state.current() == Some(&item) {
        return;
    }
    state.select(&item);
    reveal(link, s, tx);
    let state = (link.get)(s);
    // Only the words of the line are wanted, for which any kit does.
    let kit = Kit::neutral(false);
    let says = Says {
        link,
        state,
        kit: &kit,
        texts,
    };
    say(tx, says.spoken(&item));
    link.send(s, PortfolioEvent::CurrentChanged(item), tx);
}

/// Chooses a line that was pressed.
pub(super) fn pick<S: 'static>(
    link: &Ties<S>,
    s: &mut S,
    item: &PortfolioItem,
    texts: &PortfolioMessages,
    tx: &mut Tx,
) {
    link.end_trip(s, false, tx);
    tx.focus(format!("{}/list", (link.get)(s).key), false);
    if let Some(row) = (link.get)(s).row_of(item) {
        step_to(link, s, row, texts, tx);
    }
}

/// Scrolls so that the current line is in view.
fn reveal<S: 'static>(link: &Ties<S>, s: &mut S, tx: &mut Tx) {
    let state = (link.get_mut)(s);
    let Some(row) = state.current().and_then(|item| state.row_of(item)) else {
        return;
    };
    let [offset, height] = state.down;
    let from = row as f32 * state.row;
    let to = offset.max(from + state.row - height).min(from);
    if height > 0.0 && to.to_bits() != offset.to_bits() {
        state.down[0] = to;
        tx.scroll_to(format!("{}/scroll", state.key), 0.0, to);
    }
}

fn set_mode<S: 'static>(link: &Ties<S>, s: &mut S, mode: PortfolioMode, tx: &mut Tx) {
    if (link.get_mut)(s).set_mode(mode) {
        tx.scroll_to(format!("{}/scroll", (link.get)(s).key), 0.0, 0.0);
        link.send(s, PortfolioEvent::ModeChanged(mode), tx);
    }
}

fn set_scenario<S: 'static>(link: &Ties<S>, s: &mut S, at: usize, tx: &mut Tx) {
    let state = (link.get_mut)(s);
    let Some((id, name)) = state
        .scenarios()
        .get(at)
        .map(|s| (s.id.clone(), s.name.clone()))
    else {
        return;
    };
    if state.set_scenario(&id) {
        say(tx, name);
        link.send(s, PortfolioEvent::ScenarioChanged(id), tx);
    }
}

fn open<S: 'static>(link: &Ties<S>, s: &mut S, tx: &mut Tx) -> bool {
    let Some(PortfolioItem::Project(id)) = (link.get)(s).current().cloned() else {
        return false;
    };
    link.send(s, PortfolioEvent::Activated(id), tx);
    true
}

/// The keys of the lines. `false` leaves a key to what is around the view.
fn keys<S: 'static>(
    link: &Ties<S>,
    s: &mut S,
    event: &KeyEvent,
    texts: &PortfolioMessages,
    tx: &mut Tx,
) -> bool {
    let mods = event.mods;
    if mods.cmd || mods.ctrl || mods.alt {
        return false;
    }
    if link.trip_key(s, event, tx) {
        return true;
    }
    let state = (link.get)(s);
    let last = state.count().saturating_sub(1);
    let page = ((state.down[1] / state.row) as usize)
        .saturating_sub(1)
        .max(1);
    let row = state.current().and_then(|item| state.row_of(item));
    let scenario = state.scenario_at();
    // The scenarios stand side by side in their own mode; there is none to choose.
    let choose = state.mode() != PortfolioMode::Scenarios;
    let target = match (&event.key, row) {
        (Key::Down | Key::PageDown | Key::Home | Key::Up | Key::PageUp, None) => 0,
        (Key::Up, Some(row)) => row.saturating_sub(1),
        (Key::Down, Some(row)) => (row + 1).min(last),
        (Key::PageUp, Some(row)) => row.saturating_sub(page),
        (Key::PageDown, Some(row)) => (row + page).min(last),
        (Key::Home, _) => 0,
        (Key::End, _) => last,
        (Key::Left, _) if choose && scenario > 0 => {
            set_scenario(link, s, scenario - 1, tx);
            return true;
        }
        (Key::Right, _) if choose => {
            set_scenario(link, s, scenario + 1, tx);
            return true;
        }
        (Key::Enter, _) => return open(link, s, tx),
        (Key::Escape, _) => return (link.get_mut)(s).clear(),
        _ => return false,
    };
    step_to(link, s, target, texts, tx);
    true
}

impl<S: 'static> PortfolioView<S> {
    /// The view named `name` to assistive technology. `get` and `get_mut` find its state.
    pub fn new(
        name: impl Into<String>,
        get: fn(&S) -> &PortfolioState,
        get_mut: fn(&mut S) -> &mut PortfolioState,
    ) -> PortfolioView<S> {
        PortfolioView {
            name: name.into(),
            link: Link::new(get, get_mut),
            data: Loadable::Ready(()),
        }
    }

    /// Shows the preset of this state instead of the portfolio.
    pub fn data(mut self, data: Loadable<()>) -> PortfolioView<S> {
        self.data = data;
        self
    }

    /// Writes dates in the host's way instead of `2 Mar 2026`.
    pub fn format_date(mut self, format: impl Fn(Date) -> String + 'static) -> PortfolioView<S> {
        self.link.dated(format);
        self
    }

    /// Reports each completed action.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, PortfolioEvent, &mut Tx) + 'static,
    ) -> PortfolioView<S> {
        let emit: Emit<S, PortfolioEvent> = Rc::new(f);
        self.link.emit = Some(emit);
        self
    }

    /// Lets the user move the projects of the shown scenario in time, by a drag of their bars, keys and
    /// buttons. Each change comes to [`PortfolioView::on_proposal`]; the view changes no plan.
    pub fn editable(mut self, editable: bool) -> PortfolioView<S> {
        self.link.editable = editable;
        self
    }

    /// The projects that the user cannot move.
    pub fn locked(mut self, projects: impl IntoIterator<Item = Id>) -> PortfolioView<S> {
        self.link.locked = Rc::new(projects.into_iter().collect());
        self
    }

    /// Hands each move that the user asks for to the host, which answers with
    /// [`PortfolioState::accept`] or [`PortfolioState::reject`].
    pub fn on_proposal(
        mut self,
        f: impl Fn(&mut S, PortfolioProposal, &mut Tx) + 'static,
    ) -> PortfolioView<S> {
        let asks: Emit<S, PortfolioProposal> = Rc::new(f);
        self.link.trips = Some(asks);
        self
    }

    /// The element. An open menu stands in it, so a part of the page that scrolls or clips may cut it
    /// off; [`PortfolioView::build_in`] avoids that.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let mut layer = Vec::new();
        let view = self.build_in(s, kit, &mut layer);
        view.children(layer)
    }

    /// The element, with an open menu in `layer`, which the host puts over its window with
    /// `rune_kit::root`.
    pub fn build_in(mut self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        self.link.dressed(kit);
        let texts = Rc::new(kit.ext::<PortfolioMessages>().into_owned());
        let state = (self.link.get)(s);
        let ready = matches!(self.data, Loadable::Ready(()));
        let space = measures(kit).space;
        let root = shell(&state.key, kit)
            .gap(space.group)
            .child(self.toolbar(state, kit, &texts, ready, layer));
        if !ready {
            let key = format!("{}/state", state.key);
            return root.child(loadable(key, &self.data, kit, |()| el()));
        }
        let moves = self.link.moves(state);
        let plot = Plot::new(state, kit, self.link.first, moves);
        let says = Says {
            link: &self.link,
            state,
            kit,
            texts: &texts,
        };
        if state.count() == 0 {
            let title = if state.mode() == PortfolioMode::Capacity {
                &texts.no_resources
            } else {
                &texts.no_projects
            };
            let empty = StatePanel::empty(format!("{}/empty", state.key)).title(title.clone());
            return root.child(empty.build(kit));
        }
        let below = col()
            .key(format!("{}/below", state.key))
            .role("status")
            .gap(space.hairline)
            .px(space.related)
            .children(says.below());
        let list = self.list(&says, &plot, Rc::clone(&texts));
        let narrow = is_narrow(state.wide, kit);
        let line = moves.then(|| self.link.trip_line(state, kit, narrow, layer));
        let notice = moves.then(|| self.link.trip_notice(state, kit)).flatten();
        // On a phone the buttons are near the thumb.
        let (above, last) = if narrow { (None, line) } else { (line, None) };
        root.children(above)
            .children(notice)
            .child(list)
            .children(says.legend())
            .child(below)
            .children(last)
    }

    /// The modes, the scenarios and the way to a project.
    fn toolbar(
        &self,
        state: &PortfolioState,
        kit: &Kit,
        texts: &PortfolioMessages,
        live: bool,
        layer: &mut Vec<El>,
    ) -> El {
        const MODES: [PortfolioMode; 3] = [
            PortfolioMode::Projects,
            PortfolioMode::Scenarios,
            PortfolioMode::Capacity,
        ];
        let narrow = is_narrow(state.wide, kit);
        let key = |name: &str| format!("{}/toolbar/{name}", state.key);
        let labels = [
            ("projects", texts.projects.as_str()),
            ("scenarios", &texts.scenarios),
            ("capacity", &texts.capacity),
        ];
        let chosen = MODES.iter().position(|&m| m == state.mode()).unwrap_or(0);
        let picked = self.link.clone();
        let pick = live.then_some(move |s: &mut S, at: usize, tx: &mut Tx| {
            set_mode(&picked, s, MODES[at], tx);
        });
        let modes = if narrow {
            wide_choice(kit, &texts.mode, key, &labels, chosen, (state.wide, pick))
        } else {
            choice(kit, &texts.mode, key, &labels, chosen, pick)
        };
        let (get, get_mut) = (self.link.get, self.link.get_mut);
        let mut tools = FoldedToolbar::new(
            texts.toolbar.clone(),
            move |s: &S| &get(s).tools,
            move |s: &mut S| &mut get_mut(s).tools,
        );
        let mut items = Vec::new();
        if state.scenarios().len() > 1 && state.mode() != PortfolioMode::Scenarios {
            let choices = state.scenarios().iter().enumerate().map(|(at, scenario)| {
                let mut choice =
                    ToolChoice::new(scenario_key(&scenario.id), effort::name(&scenario.name));
                choice.checked = Some(at == state.scenario_at());
                choice
            });
            let name = &state.scenarios()[state.scenario_at()].name;
            let label = fill(&texts.scenario, &[("name", &effort::name(name))]);
            let menu = ToolItem::menu(Id::new("scenario"), label, choices);
            items.push(menu.icon(&glyphs::CHEVRON_DOWN).keep(2));
        }
        if state.mode() != PortfolioMode::Capacity {
            let chosen = matches!(state.current(), Some(PortfolioItem::Project(_)));
            let open = ToolItem::action(Id::new("open"), texts.open.clone());
            items.push(open.keep(1).disabled(!chosen));
        }
        let any = !items.is_empty();
        for item in items {
            let item = if live { item } else { item.disabled(true) };
            tools = tools.item(if narrow { item.in_menu() } else { item });
        }
        let link = self.link.clone();
        let tools = tools.on_choose(move |s: &mut S, id, tx| {
            let all = (link.get)(s).scenarios().iter();
            let mut all = all.map(|scenario| scenario_key(&scenario.id));
            if let Some(at) = all.position(|key| key == *id) {
                set_scenario(&link, s, at, tx);
            } else {
                open(&link, s, tx);
            }
        });
        let tools = any.then(|| tools.build_of(&state.tools, kit, layer));
        let tools = tools.map(|t| if narrow { t } else { t.grow(1.0) });
        head_line(kit, narrow, [Some(modes), tools].into_iter().flatten())
    }

    /// The headings and the scrolled lines.
    fn list(&self, says: &Says<'_, S>, plot: &Plot, texts: Rc<PortfolioMessages>) -> El {
        let (state, kit) = (says.state, says.kit);
        let space = measures(kit).space;
        let (measure, scrolls) = (self.link.clone(), self.link.clone());
        let (keyed, built) = (self.link.clone(), self.link.clone());
        let high = plot.high;
        let lines = {
            let (kit, plot, texts) = (kit.clone(), plot.clone(), Rc::clone(&texts));
            col()
                .key(format!("{}/lines", state.key))
                .w_full()
                .growth(GrowthSpec::default())
                .virtual_rows_version(state.revision)
                .virtual_rows(
                    state.count(),
                    high,
                    move |s: &S, at| line_key((keyed.get)(s), at).into(),
                    move |s: &S, at| {
                        let says = Says {
                            link: &built,
                            state: (built.get)(s),
                            kit: &kit,
                            texts: &texts,
                        };
                        line(&says, &plot, at)
                    },
                )
        };
        let scroll = col()
            .key(format!("{}/scroll", state.key))
            // Not higher than its lines, so that what is said below stands right under them.
            .shrink()
            .min_h(0.0)
            .self_stretch()
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .on_scroll_offset_state(move |s: &mut S, at: ScrollPos, tx| {
                let state = (scrolls.get_mut)(s);
                (state.down, state.row) = ([at.offset[1], at.viewport[1]], high);
                tx.live_only();
            })
            .child(lines);
        let total = (state.mode() == PortfolioMode::Scenarios).then(|| {
            says.total(plot)
                .key(format!("{}/total", state.key))
                .role("group")
                .h(plot.high)
                .px(if plot.narrow { space.related } else { 0.0 })
                .fill(kit.c.layer_01)
        });
        let key_link = self.link.clone();
        let mut list = col()
            .key(format!("{}/list", state.key))
            .role("listbox")
            .label(self.name.clone())
            .focusable(true)
            .shrink()
            .min_h(0.0)
            .self_stretch()
            .gap(space.control)
            .on_layout_tx(move |s: &mut S, [_, _, width, _], tx| {
                let state = (measure.get_mut)(s);
                if (state.wide - width).abs() > 0.5 {
                    state.wide = width;
                    state.names.lay(width);
                } else {
                    tx.live_only();
                }
            })
            .on_key(move |s: &mut S, event, tx| keys(&key_link, s, event, &texts, tx))
            .children(says.heads(plot))
            .children(total)
            .child(rule(kit))
            .child(scroll);
        if let Some(row) = state.current().and_then(|item| state.row_of(item)) {
            list = list.active_descendant(line_key(state, row));
        }
        list
    }
}

/// What the menu reports for a scenario, apart from the other items.
fn scenario_key(id: &Id) -> Id {
    Id::new(format!("scenario-{id}"))
}

fn line_key(state: &PortfolioState, at: usize) -> String {
    match state.item(at) {
        Some(PortfolioItem::Project(id)) => format!("{}/project/{}", state.key, id.key_part()),
        Some(PortfolioItem::Resource(id)) => format!("{}/resource/{}", state.key, id.key_part()),
        None => String::new(),
    }
}

/// One line with its state and its press.
fn line<S: 'static>(says: &Says<'_, S>, plot: &Plot, at: usize) -> El {
    let (state, kit) = (says.state, says.kit);
    let Some(item) = state.item(at) else {
        return el();
    };
    let current = state.current() == Some(&item);
    let space = measures(kit).space;
    let (link, texts) = (says.link.clone(), says.texts.clone());
    let spoken = says.spoken(&item);
    let mut out = says
        .line(plot, &item)
        .a11y_hidden()
        .w_full()
        .h_full()
        .px(if plot.narrow { space.related } else { 0.0 });
    if current {
        // As the Gantt view paints its current row.
        let selection = kit.ext::<ChartTokens>().selection;
        out = out.fill(selection.alpha(selection.a * 0.2));
    }
    col()
        .w_full()
        .h(plot.high)
        .role("option")
        .label(spoken)
        .a11y_selected(current)
        .position_in_set(at + 1, state.count())
        .focusable(false)
        .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            pick(&link, s, &item, &texts, tx);
        }))
        .child(out)
        .child(
            rule(kit)
                .absolute(0.0, plot.high - measures(kit).shape.line)
                .w_full(),
        )
}
