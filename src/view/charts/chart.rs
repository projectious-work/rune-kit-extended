//! `ChartView`: the builder and the layout of a chart (`CHT-022` to `CHT-024`, `CHT-040`).

use std::rc::Rc;

use rune::{El, Tx, col, el};
use rune_kit::Kit;

use super::head::head;
use super::link::{Get, GetMut, Handler, Link};
use super::parts::{axis_title, legend, marks, notes, told, toolbar, tooltip};
use super::state::{ChartEvent, ChartState};
use super::table::table;
use super::text::{Formats, percent_text};
use crate::model::base::{Id, Loadable};
use crate::model::chart::{AxisKind, ChartSpec, Stacking};
use crate::model::plot::Axis;
use crate::view::messages::{ChartMessages, Messages};
use crate::view::patterns::loadable;
use crate::view::render::{PlotSurface, clipped, shortened, tick_label};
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
}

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
            },
            data: Loadable::Ready(()),
            title: true,
            legend: None,
            toolbar: true,
            tooltip: true,
        }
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
    pub fn build(self, s: &S, kit: &Kit) -> El {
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
        self.element(state, kit, true)
    }

    fn element(self, state: &ChartState, kit: &Kit, live: bool) -> El {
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
        children.extend(head(kit, &key, title, bar));
        let several = spec.all_series().len() > 1;
        if self.legend.unwrap_or(several) && room(LEGEND) {
            children.push(legend(&self.link, state, kit, live));
        }
        let titled = room(AXIS_TITLES) && !state.shows_table();
        let (beside, below) = if spec.is_horizontal() {
            (&spec.x().title, &spec.y().title)
        } else {
            (&spec.y().title, &spec.x().title)
        };
        if titled && !beside.is_empty() {
            children.push(axis_title(kit, beside, false));
        }
        children.push(self.plot_box(state, kit, live));
        if titled && !below.is_empty() {
            children.push(axis_title(kit, below, true));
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
        .marks(marks(state));
        if live {
            let link = self.link.clone();
            surface = surface.on_input(move |s: &mut S, input, tx| link.input(s, input, tx));
        }
        let shares = spec.stacking() == Stacking::Shares;
        let percent = kit.ext::<ChartMessages>().into_owned();
        if across {
            // A name takes at most the third of the width that the surface leaves it.
            let room = (state.plot_box[0] * NAME_SHARE - measures(kit).space.section).max(0.0);
            let (formats, of) = (self.link.formats.clone(), kit.clone());
            let axes = ChartSpec::new("", spec.x().clone(), spec.y().clone());
            surface = surface
                .tick_format(move |value, _, _| {
                    shortened(&of, &formats.x(&axes, value.floor()), room)
                })
                .x_tick_format(move |value, step, axis| {
                    if shares {
                        percent_text(&percent, value)
                    } else {
                        tick_label(value, step, axis)
                    }
                });
            return surface.build(kit).a11y_hidden();
        }
        if shares {
            surface = surface.tick_format(move |value, step, axis| match axis {
                Axis::Linear => percent_text(&percent, value),
                _ => tick_label(value, step, axis),
            });
        }
        let categories = matches!(spec.x().kind, AxisKind::Categories(_));
        // The host's format for both axes would hide the plain one of a linear x axis.
        let linear = shares && spec.x().kind == AxisKind::Linear && self.link.formats.x.is_none();
        if linear {
            surface = surface.x_tick_format(tick_label);
        }
        if categories || self.link.formats.x.is_some() {
            let formats = self.link.formats.clone();
            let axes = ChartSpec::new("", spec.x().clone(), spec.y().clone());
            // A category is drawn in the middle of its band.
            surface = surface.x_tick_format(move |value, _, _| {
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
