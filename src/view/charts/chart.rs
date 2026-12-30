//! `ChartView`: the builder and the layout of a chart (`CHT-022` to `CHT-024`, `CHT-040`).

use std::rc::Rc;

use rune::{El, Tx, col, el};
use rune_kit::Kit;

use super::head::head;
use super::link::{Get, GetMut, Handler, Link, Press};
use super::notes::{NoteMode, panel, signs};
use super::overview::overview;
use super::parts::{axis_title, legend, marks, notes, told, toolbar, tooltip};
use super::state::{ChartEvent, ChartState};
use super::table::table;
use super::text::{Formats, percent_text};
use crate::model::base::{Id, Loadable};
use crate::model::chart::{AxisKind, ChartSpec, Stacking};
use crate::model::plot::Axis;
use crate::view::messages::{ChartMessages, Messages, fill};
use crate::view::patterns::loadable;
use crate::view::render::{Numbers, PlotSurface, clipped, shortened};
use crate::view::tokens::{Density, measures, text_roles};

/// The part of the width that the names of categories beside a chart take at most.
const NAME_SHARE: f32 = 1.0 / 3.0;
/// The least width and height at which a chart shows each part (`small`).
pub(super) const AXIS_TITLES: f32 = 240.0;
pub(super) const LEGEND: f32 = 200.0;
pub(super) const TOOLBAR: f32 = 160.0;
pub(super) const TITLE: f32 = 120.0;

/// A chart of the host's [`ChartState`] with legend, toolbar, tooltip and keyboard.
///
/// It takes the size its parent gives it, so that parent needs a height.
#[must_use = "build gives the element"]
pub struct ChartView<S> {
    link: Link<S>,
    data: Loadable<()>,
    title: bool,
    legend: Option<bool>,
    toolbar: bool,
    tooltip: bool,
    percent: bool,
    /// The charts above and below, whose plots start at the same place.
    peers: Option<Peers<S>>,
    /// The width of the widest label at the y axis of all of them.
    y_room: f32,
}

/// Finds the charts of the group of a chart.
type Peers<S> = Rc<dyn Fn(&S) -> &[ChartState]>;

impl<S: 'static> ChartView<S> {
    /// A chart whose state `get` and `get_mut` find.
    pub fn new(get: fn(&S) -> &ChartState, get_mut: fn(&mut S) -> &mut ChartState) -> ChartView<S> {
        ChartView::found(Rc::new(get), Rc::new(get_mut))
    }

    /// A chart whose state the closures find, such as one inside a document.
    pub(in crate::view) fn found(get: Get<S>, get_mut: GetMut<S>) -> ChartView<S> {
        ChartView {
            link: Link {
                row: Density::default().row(),
                get,
                get_mut,
                emit: None,
                formats: Formats::default(),
                said: Rc::default(),
                said_note: Rc::default(),
                notes: NoteMode::Read,
                press: Press::Nothing,
                after: None,
            },
            data: Loadable::Ready(()),
            title: true,
            legend: None,
            toolbar: true,
            tooltip: true,
            percent: false,
            peers: None,
            y_room: 0.0,
        }
    }

    /// The same view of another state, which reports nothing.
    #[cfg(feature = "export")]
    pub(super) fn over(mut self, get: Get<S>, get_mut: GetMut<S>) -> ChartView<S> {
        (self.link.get, self.link.get_mut) = (get, get_mut);
        self.link.emit = None;
        self
    }

    /// Does something after everything that the user did with the chart.
    pub(super) fn after(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.link.after = Some(Rc::new(f));
        self
    }

    /// Lines the plot up with those of these charts.
    pub(super) fn peers(mut self, f: impl Fn(&S) -> &[ChartState] + 'static) -> Self {
        self.peers = Some(Rc::new(f));
        self
    }

    /// What a press without a drag does.
    pub(super) fn press(mut self, press: Press) -> Self {
        self.link.press = press;
        self
    }

    /// Writes the values at the y axis as percent.
    pub(super) fn percent_axis(mut self) -> Self {
        self.percent = true;
        self
    }

    /// Whether the user can write and delete notes on the values, with a button, the key N and a
    /// list below the chart; without this the notes of the state are only shown (`NOT-012`).
    pub fn notes(mut self, mode: NoteMode) -> Self {
        self.link.notes = mode;
        if mode == NoteMode::Edit && self.link.press == Press::Nothing {
            self.link.press = Press::Pick;
        }
        self
    }

    /// Whether the data are there; the chart shows the preset for anything but `Ready`.
    pub fn data(mut self, data: Loadable<()>) -> Self {
        self.data = data;
        self
    }

    /// Writes x values in the host's way, also on the axis. On an axis of categories the value
    /// is the position of the category.
    pub fn format_x(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.link.formats.x = Some(Rc::new(f));
        self
    }

    /// Writes the values of a series in the host's way, in the tooltip, table, summary and
    /// announcements.
    pub fn format_value(mut self, f: impl Fn(&Id, f64) -> String + 'static) -> Self {
        self.link.formats.value = Some(Rc::new(f));
        self
    }

    /// Whether the title stands above the chart; on unless turned off.
    pub fn title(mut self, on: bool) -> Self {
        self.title = on;
        self
    }

    /// Whether the chart has a legend; unless said, with two or more series.
    pub fn legend(mut self, on: bool) -> Self {
        self.legend = Some(on);
        self
    }

    /// Whether the chart has its buttons; on unless turned off. The keys work either way.
    pub fn toolbar(mut self, on: bool) -> Self {
        self.toolbar = on;
        self
    }

    /// Whether a tooltip shows the values at a place; on unless turned off.
    pub fn tooltip(mut self, on: bool) -> Self {
        self.tooltip = on;
        self
    }

    /// Reports each completed action.
    pub fn on_event(mut self, f: impl Fn(&mut S, ChartEvent, &mut Tx) + 'static) -> Self {
        let f: Handler<S> = Rc::new(f);
        self.link.emit = Some(f);
        self
    }

    /// The element.
    pub fn build(mut self, s: &S, kit: &Kit) -> El {
        if let Some(peers) = &self.peers {
            let wide = |c: &ChartState| PlotSurface::new("", "", c.plot()).y_label_width(kit);
            self.y_room = peers(s).iter().map(wide).fold(0.0, f32::max);
        }
        let get = Rc::clone(&self.link.get);
        self.build_of(get(s), kit)
    }

    /// The element of a state that the caller has at hand.
    pub(in crate::view) fn build_of(mut self, state: &ChartState, kit: &Kit) -> El {
        self.link.row = measures(kit).size.row;
        let messages = kit.ext::<Messages>();
        self.link.said = Rc::new([
            messages.live_following_said.clone(),
            messages.live_paused_said.clone(),
        ]);
        let more = kit.ext::<ChartMessages>();
        self.link.said_note = Rc::new([more.note_added.clone(), more.note_deleted.clone()]);
        self.element(state, kit, true)
    }

    fn element(mut self, state: &ChartState, kit: &Kit, live: bool) -> El {
        self.link.formats.numbers = Numbers::of(kit);
        let key = state.key.clone();
        let get_mut = Rc::clone(&self.link.get_mut);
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
        let spec = state.spec();
        let mut children = Vec::new();
        let title = (self.title && room(TITLE)).then(|| spec.title());
        let bar = (self.toolbar && room(TOOLBAR)).then(|| toolbar(&self.link, state, kit, live));
        children.extend(head(kit, &key, width, title, bar));
        let several = spec.all_series().len() > 1;
        if self.legend.unwrap_or(several) && room(LEGEND) {
            children.push(legend(&self.link, state, kit, live));
        }
        let titled = room(AXIS_TITLES) && !state.shows_table();
        let values = &spec.y().title;
        let values = if spec.stacking() == Stacking::Shares && !values.is_empty() {
            let share = &kit.ext::<ChartMessages>().share_axis;
            &fill(share, &[("title", values)])
        } else {
            values
        };
        let (beside, below) = if spec.is_horizontal() {
            (&spec.x().title, values)
        } else {
            (values, &spec.x().title)
        };
        if titled && !beside.is_empty() {
            children.push(axis_title(kit, beside, false));
        }
        children.push(self.plot_box(state, kit, live));
        if titled && !below.is_empty() {
            children.push(axis_title(kit, below, true));
        }
        if room(LEGEND) {
            if !state.shows_table() {
                children.extend(overview(&self.link, state, kit, live));
            }
            let edits = self.link.notes == NoteMode::Edit;
            children.extend(panel(&self.link, state, kit, [live, edits]));
        }
        root.children(children)
    }

    /// The one tab stop of the chart: the plot with what lies on it, or the table.
    fn plot_box(&self, state: &ChartState, kit: &Kit, live: bool) -> El {
        let messages = kit.ext::<Messages>();
        let more = kit.ext::<ChartMessages>();
        let spec = state.spec();
        let key = format!("{}/plot", state.key);
        let summary = self
            .link
            .formats
            .summary(&messages, &more, spec, state.described());
        let keys = self.link.clone();
        let words = (messages.clone().into_owned(), more.clone().into_owned());
        let get_mut = Rc::clone(&self.link.get_mut);
        let table_shown = state.shows_table();
        let layout = measures(kit);
        let mut place = col()
            .key(key)
            .grow(1.0)
            .self_stretch()
            .min_w(0.0)
            .min_h(0.0)
            .padding(layout.ring())
            .focusable(true)
            .focus_ring(layout.focus_width, -layout.focus_width, kit.c.border_focus)
            // Arrow keys are the chart's own; around a table they are not.
            .role(if table_shown { "group" } else { "application" })
            .label(spec.title().to_string())
            .description(summary);
        if live {
            place = place
                .on_key(move |s: &mut S, event, tx| keys.key(s, event, (&words.0, &words.1), tx))
                .on_layout_tx(move |s: &mut S, [_, _, width, height], _| {
                    get_mut(s).plot_box = [width, height];
                });
        }
        if table_shown {
            return place.child(table(&self.link, state, kit));
        }
        let mut children = vec![self.surface(state, kit, live)];
        children.extend(notes(state, kit));
        children.extend(signs(state, kit));
        let told = told(state).filter(|_| self.tooltip);
        children.extend(told.map(|told| tooltip(&self.link, state, kit, told)));
        clipped(place, 0.0).children(children)
    }

    fn surface(&self, state: &ChartState, kit: &Kit, live: bool) -> El {
        let spec = state.spec();
        let across = spec.is_horizontal();
        // No element has the second key, so the wheel scrolls the page around the chart.
        let within = if across { "/no-wheel" } else { "" };
        let mut surface = PlotSurface::new(
            format!("{}/surface", state.key),
            spec.title().to_string(),
            state.plot(),
        )
        .wheel_within(format!("{}{within}", state.key))
        .y_room(self.y_room)
        .marks(marks(state));
        if live {
            let link = self.link.clone();
            surface = surface.on_input(move |s: &mut S, input, tx| link.input(s, input, tx));
        }
        let shares = self.percent || spec.stacking() == Stacking::Shares;
        let percent = kit.ext::<ChartMessages>().into_owned();
        let numbers = self.link.formats.numbers.clone();
        if across {
            // A name takes at most the third of the width that the surface leaves it.
            let room = (state.plot_box[0] * NAME_SHARE - measures(kit).space.section).max(0.0);
            let (formats, of) = (self.link.formats.clone(), kit.clone());
            let axes = ChartSpec::new("", spec.x().clone(), spec.y().clone());
            surface = surface
                .tick_format(move |value, _, _| {
                    shortened(&of, &formats.x(&axes, value.floor()), room)
                })
                .x_tick_format(move |value, step, axis, before| {
                    if shares {
                        percent_text(&numbers, &percent, value)
                    } else {
                        numbers.axis(value, step, axis, before)
                    }
                });
            return surface.build(kit).a11y_hidden();
        }
        // The host's format for both axes would hide the plain one of an x axis of numbers or times.
        let categories = matches!(spec.x().kind, AxisKind::Categories(_));
        if shares && !categories && self.link.formats.x.is_none() {
            let numbers = numbers.places();
            surface = surface.x_tick_format(move |value, step, axis, before| {
                numbers.axis(value, step, axis, before)
            });
        }
        if shares {
            surface = surface.tick_format(move |value, step, axis| match axis {
                Axis::Linear => percent_text(&numbers, &percent, value),
                _ => numbers.axis(value, step, axis, None),
            });
        }
        if categories || self.link.formats.x.is_some() {
            let formats = self.link.formats.clone();
            let axes = ChartSpec::new("", spec.x().clone(), spec.y().clone());
            // A category is drawn in the middle of its band.
            surface = surface.x_tick_format(move |value, _, _, _| {
                formats.x(&axes, if categories { value.floor() } else { value })
            });
        }
        // The box around it is the chart for assistive technology.
        surface.build(kit).a11y_hidden()
    }
}

/// A chart without handlers, for the stories, whose host has no state.
#[cfg(feature = "stories")]
pub(super) fn picture(state: &ChartState, kit: &Kit) -> El {
    ChartView::<ChartState>::new(|s| s, |s| s).element(state, kit, false)
}

/// The same without the title, for the story of a data block, whose frame has the caption.
#[cfg(all(feature = "stories", feature = "embeds"))]
pub(super) fn block_picture(state: &ChartState, kit: &Kit) -> El {
    ChartView::<ChartState>::new(|s| s, |s| s)
        .title(false)
        .element(state, kit, false)
}

/// The style of a title, a heading of the design layer.
pub(super) fn heading_font(kit: &Kit) -> rune::TextStyle {
    let roles = text_roles(kit);
    roles.style(roles.h5)
}
