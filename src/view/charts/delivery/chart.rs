//! `FlowChart`: the builder, the layout and the input (`DLV-041` to `DLV-043`).

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, Key, KeyEvent, LiveRegion, Tx, col, el, row, text};
use rune_kit::Kit;

use super::draw::{BANDS, drawn};
use super::state::{FlowEvent, FlowState, Step};
use crate::model::base::Loadable;
use crate::model::plot::{PaintRole, PlotInput, Primitive};
use crate::model::time::Date;
use crate::view::charts::chart::{AXIS_TITLES, LEGEND, TITLE, TOOLBAR};
use crate::view::charts::head::{Bar, Tool, head, tool};
use crate::view::charts::parts::{beside, card, start_of_plot, titled};
use crate::view::charts::table::{data_row, frame, header_row};
use crate::view::charts::texts::Texts;
use crate::view::messages::{Messages, fill};
use crate::view::patterns::loadable;
use crate::view::render::{Numbers, PlotSurface, clipped, swatch};
use crate::view::tokens::{ChartTokens, Design, caption, measures};

/// The size of the sign of a band in the legend.
const SIGN: [f32; 2] = [16.0, 10.0];
/// The days that Page Up and Page Down move by.
const PAGE: isize = 7;

type Handler<S> = Rc<dyn Fn(&mut S, FlowEvent, &mut Tx)>;

/// How the handlers find the state and the host.
struct Link<S> {
    get: fn(&S) -> &FlowState,
    get_mut: fn(&mut S) -> &mut FlowState,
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

/// The values of one day under a template that knows `{day}`, `{waiting}`, `{progress}` and
/// `{done}`.
fn day_text(
    state: &FlowState,
    at: usize,
    template: &str,
    messages: &Texts<Messages>,
) -> Option<String> {
    let day = state.days().get(at)?;
    Some(fill(
        template,
        &[
            ("day", &messages.numbers.day(day.date)),
            ("waiting", &messages.numbers.computed(day.waiting)),
            ("progress", &messages.numbers.computed(day.progress)),
            ("done", &messages.numbers.computed(day.done)),
        ],
    ))
}

/// The description of the chart (`DLV-042`).
fn summary(state: &FlowState, messages: &Texts<Messages>) -> String {
    let days = state.days();
    let Some((first, last)) = days.first().zip(days.last()).filter(|_| state.has_work()) else {
        return messages.delivery_flow_empty.clone();
    };
    fill(
        &messages.delivery_flow_summary,
        &[
            ("from", &messages.numbers.day(first.date)),
            ("to", &messages.numbers.day(last.date)),
            ("waiting", &messages.numbers.computed(last.waiting)),
            ("progress", &messages.numbers.computed(last.progress)),
            ("done", &messages.numbers.computed(last.done)),
        ],
    )
}

impl<S: 'static> Link<S> {
    fn send(&self, s: &mut S, event: FlowEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    fn input(&self, s: &mut S, input: PlotInput, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        match input {
            PlotInput::Resize {
                width,
                height,
                scale,
            } => state.resize(width, height, scale),
            PlotInput::Hover { at } => state.pointer = at,
            PlotInput::Press { at } => {
                state.pointer = None;
                state.current = state.day_under(at).or(state.current);
                tx.focus(format!("{}/plot", state.key), false);
            }
            PlotInput::Release { at } => {
                // A click: the pointer was let go on the day it went down on.
                let day = state.day_under(at).filter(|&d| state.current == Some(d));
                if let Some(date) = day.and_then(|_| state.current()) {
                    self.send(s, FlowEvent::Activated(date), tx);
                }
            }
            // The range is the host's: nothing zooms or pans.
            PlotInput::Drag { .. }
            | PlotInput::Wheel { .. }
            | PlotInput::Zoom { .. }
            | PlotInput::Cancel => {}
        }
    }

    fn toggle_table(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let on = !state.shows_table();
        state.set_table(on);
        self.send(s, FlowEvent::TableToggled(on), tx);
    }

    fn step(&self, s: &mut S, step: Step, messages: &Texts<Messages>, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if !state.step(step) {
            return;
        }
        let at = state.current.unwrap_or(0);
        if let Some(said) = day_text(state, at, &messages.delivery_flow_day, messages) {
            tx.announce(said, LiveRegion::Polite);
        }
    }

    fn table_key(&self, s: &mut S, key: &Key, tx: &mut Tx) -> bool {
        let rows = format!("{}/table/rows", (self.get)(s).key);
        match key {
            Key::Up => tx.scroll_by_f64(rows, None, Some(-f64::from(self.row))),
            Key::Down => tx.scroll_by_f64(rows, None, Some(f64::from(self.row))),
            Key::PageUp => tx.scroll_page(rows, -1),
            Key::PageDown => tx.scroll_page(rows, 1),
            Key::Home => tx.scroll_to(rows, 0.0, 0.0),
            Key::End => tx.scroll_to(rows, 0.0, f32::MAX),
            _ => return false,
        }
        true
    }

    /// The keys of the chart. `true` keeps the key from what is around the chart.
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
        if (self.get)(s).shows_table() {
            return self.table_key(s, &event.key, tx);
        }
        match &event.key {
            Key::Left => self.step(s, Step::By(-1), messages, tx),
            Key::Right => self.step(s, Step::By(1), messages, tx),
            Key::PageUp => self.step(s, Step::By(-PAGE), messages, tx),
            Key::PageDown => self.step(s, Step::By(PAGE), messages, tx),
            Key::Home => self.step(s, Step::First, messages, tx),
            Key::End => self.step(s, Step::Last, messages, tx),
            Key::Enter => {
                if let Some(date) = (self.get)(s).current() {
                    self.send(s, FlowEvent::Activated(date), tx);
                }
            }
            // Without anything to clear the key belongs to what is around the chart.
            Key::Escape => return (self.get_mut)(s).current.take().is_some(),
            _ => return false,
        }
        true
    }
}

/// The cumulative flow of the host's [`FlowState`]: waiting, in progress and done work of each
/// day as stacked bands, with legend, readout, table and keyboard. It takes the size its parent
/// gives it, so that parent needs a height.
///
/// ```
/// use rune_kit_extended::model::base::Id;
/// use rune_kit_extended::model::chart::{Delivery, DeliveryRange, Measure, WorkItem};
/// use rune_kit_extended::model::time::Date;
/// use rune_kit_extended::rune::{Cx, El};
/// use rune_kit_extended::rune_kit::Kit;
/// use rune_kit_extended::view::charts::{FlowChart, FlowState};
///
/// struct App {
///     flow: FlowState,
/// }
///
/// fn view(app: &App, _: &mut Cx<App>) -> El {
///     FlowChart::new(|a: &App| &a.flow, |a: &mut App| &mut a.flow).build(app, &Kit::neutral(false))
/// }
///
/// let day = |d| Date::new(2026, 3, d).ok_or("no date");
/// let items = [WorkItem::new(Id::new("a"), day(2)?).started(day(3)?)];
/// let range = DeliveryRange { from: day(2)?, to: day(6)?, as_of: day(4)? };
/// let flow = Delivery::new(&items, range, Measure::Items)?.flow();
/// let flow = FlowState::new("flow", flow)?;
/// assert_eq!(flow.days().len(), 3);
/// # let _ = view;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[must_use = "build gives the element"]
pub struct FlowChart<S> {
    link: Link<S>,
    data: Loadable<()>,
    title: Option<String>,
}

impl<S: 'static> FlowChart<S> {
    /// A chart whose state `get` and `get_mut` find.
    pub fn new(get: fn(&S) -> &FlowState, get_mut: fn(&mut S) -> &mut FlowState) -> FlowChart<S> {
        FlowChart {
            link: Link {
                get,
                get_mut,
                emit: None,
                row: 0.0,
            },
            data: Loadable::Ready(()),
            title: None,
        }
    }

    /// The title above the chart and its name; "Cumulative flow" unless given.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Whether the data are there; the chart shows the preset for anything but `Ready`.
    pub fn data(mut self, data: Loadable<()>) -> Self {
        self.data = data;
        self
    }

    /// Reports each completed action.
    pub fn on_event(mut self, f: impl Fn(&mut S, FlowEvent, &mut Tx) + 'static) -> Self {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// The element.
    pub fn build(mut self, s: &S, kit: &Kit) -> El {
        let state = (self.link.get)(s);
        self.link.row = measures(kit).size.row;
        self.element(state, kit, true)
    }

    fn element(self, state: &FlowState, kit: &Kit, live: bool) -> El {
        let key = state.key.clone();
        let get_mut = self.link.get_mut;
        let mut root = col()
            .key(key.clone())
            .grow(1.0)
            .self_stretch()
            .min_w(0.0)
            .min_h(0.0)
            .gap(measures(kit).space.related);
        root = clipped(root, 0.0);
        if live {
            root = root.on_layout_tx(move |s: &mut S, [_, _, width, height], _| {
                get_mut(s).size = [width, height];
            });
        }
        if !matches!(self.data, Loadable::Ready(())) {
            let preset = loadable(format!("{key}/state"), &self.data, kit, |()| el());
            return root.child(preset.grow(1.0).self_stretch());
        }
        let [width, height] = state.size;
        // Before the first layout nothing is known, and everything is shown.
        let room = |least: f32| width <= 0.0 || (width >= least && height >= least);
        let messages = Texts::<Messages>::of(kit);
        let title = self
            .title
            .clone()
            .unwrap_or_else(|| messages.delivery_flow_title.clone());
        let bar = room(TOOLBAR).then(|| self.toolbar_row(state, kit, live));
        let shown = room(TITLE).then_some(title.as_str());
        let mut children: Vec<El> = head(kit, &key, width, shown, bar);
        if room(LEGEND) {
            children.push(legend(state, kit, &messages));
        }
        let named = room(AXIS_TITLES) && !state.shows_table();
        let below = if named { &messages.delivery_date } else { "" };
        let plot = self.plot_box(state, kit, live, title);
        let wide = state.plot().scene().size().0;
        children.push(titled(kit, ["", below], plot, wide));
        root.children(children)
    }

    fn toolbar_row(&self, state: &FlowState, kit: &Kit, live: bool) -> Bar {
        let show = self.link.clone();
        let toggle = tool(
            kit,
            &state.key,
            Tool::Table,
            [live, false],
            Some(state.shows_table()),
            move |s: &mut S, tx| show.toggle_table(s, tx),
        );
        Bar::new(vec![toggle])
    }

    /// The one tab stop of the chart: the plot with what lies on it, or the table.
    fn plot_box(&self, state: &FlowState, kit: &Kit, live: bool, title: String) -> El {
        let messages = Texts::<Messages>::of(kit);
        let (keys, words) = (self.link.clone(), messages.clone());
        let get_mut = self.link.get_mut;
        let table_shown = state.shows_table();
        let layout = measures(kit);
        let mut place = col()
            .key(format!("{}/plot", state.key))
            .grow(1.0)
            .self_stretch()
            .min_w(0.0)
            .min_h(0.0)
            .padding(layout.ring())
            .focusable(true)
            .focus_ring(layout.focus_width, -layout.focus_width, kit.c.border_focus)
            // Arrow keys are the chart's own; around a table they are not.
            .role(if table_shown { "group" } else { "application" })
            .label(title.clone())
            .description(summary(state, &messages));
        if live {
            place = place
                .on_key(move |s: &mut S, event, tx| keys.key(s, event, &words, tx))
                .on_layout_tx(move |s: &mut S, [_, _, width, height], _| {
                    get_mut(s).plot_box = [width, height];
                });
        }
        if table_shown {
            return place.child(self.table(state, kit, title));
        }
        let mut children = vec![self.surface(state, kit, live, title)];
        children.extend(readout(state, kit, &messages));
        clipped(place, 0.0).children(children)
    }

    fn surface(&self, state: &FlowState, kit: &Kit, live: bool, title: String) -> El {
        let first = state.days().first().map(|d| d.date.day_number());
        let numbers = Numbers::of(kit);
        let mut surface = PlotSurface::new(format!("{}/surface", state.key), title, state.plot())
            // No element has this key, so the wheel scrolls the page around the chart.
            .wheel_within(format!("{}/no-wheel", state.key))
            .marks(drawn(state, &kit.ext::<Design>()))
            .x_tick_format(move |value, _, _, before| {
                // A tick at the left edge of a day names it, also beside the days with data.
                let date = |value: f64| {
                    let whole = (value.fract() == 0.0).then_some(value as i64)?;
                    Date::from_day_number(first?.checked_add(whole)?)
                };
                let before = before.and_then(date);
                date(value).map_or_else(String::new, |d| numbers.next_day(d, before))
            });
        if live {
            let link = self.link.clone();
            surface = surface.on_input(move |s: &mut S, input, tx| link.input(s, input, tx));
        }
        // The box around it is the chart for assistive technology.
        surface.build(kit).a11y_hidden()
    }

    fn table(&self, state: &FlowState, kit: &Kit, title: String) -> El {
        let messages = Texts::<Messages>::of(kit);
        let columns = [
            &messages.delivery_date,
            &messages.delivery_waiting,
            &messages.delivery_progress,
            &messages.delivery_done,
            &messages.delivery_total,
        ];
        let header = header_row(kit, &state.key, columns.map(String::clone).to_vec());
        let (get, row, of) = (self.link.get, self.link.row, kit.clone());
        frame(
            &state.key,
            title,
            header,
            state.days().len(),
            row,
            move |s: &S, at| {
                let state = get(s);
                let cells = state.days().get(at).map_or_else(Vec::new, |d| {
                    let numbers = [d.waiting, d.progress, d.done, d.total()]
                        .map(|v| messages.numbers.computed(v));
                    let cells = std::iter::once(messages.numbers.day(d.date)).chain(numbers);
                    cells.map(|t| (t.clone(), t)).collect()
                });
                data_row(&of, &state.key, at, row, cells)
            },
        )
    }
}

/// The three bands from the top, as they are stacked.
fn legend(state: &FlowState, kit: &Kit, messages: &Texts<Messages>) -> El {
    let layout = measures(kit);
    let names = [
        &messages.delivery_edge_done,
        &messages.delivery_edge_progress,
        &messages.delivery_edge_waiting,
    ];
    let entries = BANDS
        .into_iter()
        .zip(names)
        .rev()
        .map(|((band, pattern), name)| {
            let [width, height] = SIGN;
            let sign = [
                Primitive::Rect {
                    rect: [0.0, 0.0, width, height],
                    role: PaintRole::Area(band),
                },
                Primitive::Polyline {
                    points: vec![[0.0, 1.0], [width, 1.0]],
                    width: kit.ext::<ChartTokens>().line_width,
                    pattern,
                    role: PaintRole::Series(band),
                },
            ];
            row()
                .key(format!("{}/legend/{band}", state.key))
                .role("list-item")
                .label(name.clone())
                .items_center()
                .gap(layout.space.control)
                .child(swatch(kit, SIGN, &sign))
                .child(
                    text(name.clone())
                        .readable(kit)
                        .font(caption(kit))
                        .color(kit.c.text_base)
                        .single_line()
                        .a11y_hidden(),
                )
        });
    row()
        .key(format!("{}/legend", state.key))
        .role("list")
        .label(messages.stat_legend.clone())
        .flex_wrap()
        .gap(layout.space.group)
        .children(entries.collect::<Vec<_>>())
}

/// What is at the pointer, or else at the current day.
fn readout(state: &FlowState, kit: &Kit, messages: &Texts<Messages>) -> Option<El> {
    let (width, height) = state.plot().scene().size();
    let (at, point) = match state.pointer {
        Some(point) => (state.day_under(point)?, point),
        None => {
            let at = state.current?;
            let share = (at as f32 + 0.5) / state.days().len() as f32;
            (at, [share * width, height / 2.0])
        }
    };
    let day = state.days().get(at)?;
    let lines = [
        (&messages.delivery_waiting, day.waiting),
        (&messages.delivery_progress, day.progress),
        (&messages.delivery_done, day.done),
    ];
    let lines = lines.map(|(name, value)| {
        let value = messages.numbers.computed(value);
        let line = fill(
            &messages.chart_value,
            &[("series", name), ("value", &value)],
        );
        (None, line)
    });
    let title = messages.numbers.day(day.date);
    Some(card(kit, &state.key, title, lines.to_vec(), |size| {
        let start = start_of_plot(kit, state.plot_box[0], width);
        beside(state.plot_box, start, kit, point, size)
    }))
}

/// A chart without handlers, for the stories, whose host has no state.
#[cfg(feature = "stories")]
pub(super) fn picture(state: &FlowState, kit: &Kit) -> El {
    FlowChart::<FlowState>::new(|s| s, |s| s).element(state, kit, false)
}
