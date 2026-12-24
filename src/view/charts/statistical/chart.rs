//! `StatisticalChart`: the builder and the layout (`STA-060`, `STA-070`).

use std::rc::Rc;

use rune::{El, Tx, col, el, row, text};
use rune_kit::Kit;

use super::draw::{anchor, drawn, notes};
use super::input::{Handler, Link, ZOOM};
use super::legend::legend;
use super::state::{StatisticalEvent, StatisticalState};
use super::table::table;
use super::text::{Formats, Words};
use crate::model::base::Loadable;
use crate::model::chart::Figures;
use crate::model::plot::Axis;
use crate::view::charts::chart::{AXIS_TITLES, LEGEND, TITLE, TOOLBAR, heading_font};
use crate::view::charts::parts::{axis_title, beside, button, card};
use crate::view::messages::{Messages, fill};
use crate::view::patterns::loadable;
use crate::view::render::{PlotSurface, clipped, tick_text};
use crate::view::tokens::{Density, measures};

/// A histogram, box plot, heatmap, waterfall or Pareto chart of the host's
/// [`StatisticalState`], with legend, toolbar, readout, table and keyboard. It takes the size its
/// parent gives it, so that parent needs a height.
///
/// ```
/// use rune_kit_extended::model::chart::{Binning, StatSpec};
/// use rune_kit_extended::rune::{Cx, El};
/// use rune_kit_extended::rune_kit::Kit;
/// use rune_kit_extended::view::charts::{StatisticalChart, StatisticalState};
///
/// struct App {
///     ages: StatisticalState,
/// }
///
/// fn view(app: &App, _: &mut Cx<App>) -> El {
///     StatisticalChart::new(|a: &App| &a.ages, |a: &mut App| &mut a.ages)
///         .build(app, &Kit::neutral(false))
/// }
///
/// let values = vec![Some(21.0), Some(34.0), None];
/// let spec = StatSpec::histogram("Ages", values, Binning::Count(2));
/// let ages = StatisticalState::new("ages", spec)?;
/// assert_eq!(ages.items(), 2);
/// # let _ = view;
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct StatisticalChart<S> {
    link: Link<S>,
    data: Loadable<()>,
    title: bool,
    legend: bool,
    toolbar: bool,
    tooltip: bool,
}

impl<S: 'static> StatisticalChart<S> {
    /// A chart whose state `get` and `get_mut` find.
    pub fn new(
        get: fn(&S) -> &StatisticalState,
        get_mut: fn(&mut S) -> &mut StatisticalState,
    ) -> StatisticalChart<S> {
        StatisticalChart {
            link: Link {
                row: Density::default().row(),
                get,
                get_mut,
                emit: None,
                formats: Formats::default(),
            },
            data: Loadable::Ready(()),
            title: true,
            legend: true,
            toolbar: true,
            tooltip: true,
        }
    }

    /// Whether the data are there; the chart shows the preset for anything but `Ready`.
    pub fn data(mut self, data: Loadable<()>) -> Self {
        self.data = data;
        self
    }

    /// Writes the values of the data in the host's way, also on the axes of numbers. Counts and
    /// shares stay as they are.
    pub fn format_value(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.link.formats.value = Some(Rc::new(f));
        self
    }

    /// Whether the title stands above the chart; on unless turned off.
    pub fn title(mut self, on: bool) -> Self {
        self.title = on;
        self
    }

    /// Whether the chart has a legend where its kind has one; on unless turned off.
    pub fn legend(mut self, on: bool) -> Self {
        self.legend = on;
        self
    }

    /// Whether the chart has its buttons; on unless turned off. The keys work either way.
    pub fn toolbar(mut self, on: bool) -> Self {
        self.toolbar = on;
        self
    }

    /// Whether a readout shows the values of an item; on unless turned off.
    pub fn tooltip(mut self, on: bool) -> Self {
        self.tooltip = on;
        self
    }

    /// Reports each completed action.
    pub fn on_event(mut self, f: impl Fn(&mut S, StatisticalEvent, &mut Tx) + 'static) -> Self {
        let f: Handler<S> = Rc::new(f);
        self.link.emit = Some(f);
        self
    }

    /// The element.
    pub fn build(mut self, s: &S, kit: &Kit) -> El {
        let state = (self.link.get)(s);
        self.link.row = measures(kit).size.row;
        self.element(state, kit, true)
    }

    fn element(self, state: &StatisticalState, kit: &Kit, live: bool) -> El {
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
        let messages = kit.ext::<Messages>();
        let words = Words {
            formats: &self.link.formats,
            messages: &messages,
        };
        let spec = state.spec();
        let mut children = Vec::new();
        if self.title && room(TITLE) && !spec.title().is_empty() {
            children.push(
                text(spec.title().to_string())
                    .key(format!("{key}/title"))
                    .font(heading_font(kit))
                    .color(kit.c.text_base)
                    .single_line(),
            );
        }
        if self.toolbar && room(TOOLBAR) {
            children.push(self.toolbar_row(state, kit, live));
        }
        if self.legend && room(LEGEND) {
            children.extend(legend(state, kit, &words));
        }
        let (x, y) = spec.axis_titles();
        let titled = room(AXIS_TITLES) && !state.shows_table();
        if titled && !y.is_empty() {
            children.push(axis_title(kit, y, false));
        }
        children.push(self.plot_box(state, kit, live, &words));
        if titled && !x.is_empty() {
            children.push(axis_title(kit, x, true));
        }
        root.children(children)
    }

    /// Zoom, all data and the table.
    fn toolbar_row(&self, state: &StatisticalState, kit: &Kit, live: bool) -> El {
        let messages = kit.ext::<Messages>();
        let key = |name: &str| format!("{}/toolbar/{name}", state.key);
        let table = state.shows_table();
        let link = || self.link.clone();
        let (zoom_in, zoom_out, all, show) = (link(), link(), link(), link());
        let plain = [
            button(
                &messages.chart_zoom_in,
                key("zoom-in"),
                live,
                move |s: &mut S, tx| {
                    zoom_in.zoom(s, ZOOM, tx);
                },
            ),
            button(
                &messages.chart_zoom_out,
                key("zoom-out"),
                live,
                move |s: &mut S, tx| {
                    zoom_out.zoom(s, 1.0 / ZOOM, tx);
                },
            ),
            button(
                &messages.chart_show_all,
                key("all"),
                live,
                move |s: &mut S, tx| {
                    all.show_all(s, tx);
                },
            ),
        ];
        let (toggle, toggle_key) = button(
            &messages.chart_table,
            key("table"),
            live,
            move |s: &mut S, tx| {
                show.toggle_table(s, tx);
            },
        );
        let mut buttons: Vec<El> = plain
            .into_iter()
            .map(|(b, key)| b.disabled(table).build(kit).key(key))
            .collect();
        buttons.push(toggle.pressed(table).build(kit).key(toggle_key));
        row()
            .key(format!("{}/toolbar", state.key))
            .role("toolbar")
            .label(messages.chart_toolbar.clone())
            .flex_wrap()
            // The chart clips at its edge; the borders and focus rings of the buttons need room.
            .padding(measures(kit).ring())
            .gap(measures(kit).space.control)
            .children(buttons)
    }

    /// The one tab stop of the chart: the plot with what lies on it, or the table.
    fn plot_box(&self, state: &StatisticalState, kit: &Kit, live: bool, words: &Words<'_>) -> El {
        let (keys, messages) = (self.link.clone(), words.messages.clone());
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
            .label(state.spec().title().to_string())
            .description(words.summary(state));
        if live {
            place = place
                .on_key(move |s: &mut S, event, tx| keys.key(s, event, &messages, tx))
                .on_layout_tx(move |s: &mut S, [_, _, width, height], _| {
                    get_mut(s).plot_box = [width, height];
                });
        }
        if table_shown {
            return place.child(table(&self.link, state, kit));
        }
        let mut children = vec![self.surface(state, kit, live, words)];
        children.extend(notes(state, kit, words));
        children.extend(self.readout(state, kit, words));
        clipped(place, 0.0).children(children)
    }

    /// What is at the pointer, or else at the current item (`STA-060`).
    fn readout(&self, state: &StatisticalState, kit: &Kit, words: &Words<'_>) -> Option<El> {
        if !self.tooltip {
            return None;
        }
        let (at, point) = match state.pointer {
            Some(point) => (state.item_under(point)?, point),
            None => {
                let at = state.current?;
                (at, anchor(state, at)?)
            }
        };
        let lines = words.lines(state, at);
        let lines = lines.into_iter().map(|l| (None, l)).collect();
        let title = words.title(state, at);
        Some(card(kit, &state.key, title, lines, |size| {
            let plot = state.plot().scene().size().0;
            beside(state.plot_box, plot, kit, point, size)
        }))
    }

    fn surface(&self, state: &StatisticalState, kit: &Kit, live: bool, words: &Words<'_>) -> El {
        let marks = drawn(state, kit);
        let mut surface = PlotSurface::new(
            format!("{}/surface", state.key),
            state.spec().title().to_string(),
            state.plot(),
        )
        .wheel_within(state.key.clone())
        .fills(marks.fills)
        .marks(marks.marks)
        .x_tick_format(self.ticks(state, words, true))
        .tick_format(self.ticks(state, words, false));
        if live {
            let link = self.link.clone();
            surface = surface.on_input(move |s: &mut S, input, tx| link.input(s, input, tx));
        }
        // The box around it is the chart for assistive technology.
        surface.build(kit).a11y_hidden()
    }

    /// How the labels of one axis are written.
    fn ticks(
        &self,
        state: &StatisticalState,
        words: &Words<'_>,
        along_x: bool,
    ) -> impl Fn(f64, f64, Axis) -> String + 'static {
        let (axis, names) = if along_x {
            (state.frame.axes.0, Rc::from(&*state.frame.x_names))
        } else {
            let names: Rc<[String]> = Rc::from(&*state.frame.y_names);
            (state.frame.axes.1, names)
        };
        let formats = self.link.formats.clone();
        let share = words.messages.stat_share_tick.to_string();
        let percent = words.messages.stat_percent.to_string();
        let counts = !along_x && matches!(state.figures(), Figures::Histogram(_));
        let total = match state.figures() {
            Figures::Pareto(p) if !along_x => Some(p.total).filter(|&t| t > 0.0),
            _ => None,
        };
        move |value, _, _| {
            if axis == Axis::Band {
                // The engine counts the bands of the y axis from the top, as the rows are.
                let at = value.floor().max(0.0) as usize;
                return names.get(at).cloned().unwrap_or_default();
            }
            if counts {
                // There is no half a value.
                let whole = value.fract() == 0.0;
                return if whole {
                    tick_text(value)
                } else {
                    String::new()
                };
            }
            let shown = formats
                .value
                .as_ref()
                .map_or_else(|| tick_text(value), |f| f(value));
            match total {
                Some(total) if value >= 0.0 && value <= total => {
                    let part = tick_text((value / total * 100.0).round());
                    let part = fill(&percent, &[("value", &part)]);
                    fill(&share, &[("value", &shown), ("share", &part)])
                }
                _ => shown,
            }
        }
    }
}

/// A chart without handlers, for the stories, whose host has no state.
#[cfg(feature = "stories")]
pub(super) fn picture(state: &StatisticalState, kit: &Kit) -> El {
    StatisticalChart::<StatisticalState>::new(|s| s, |s| s).element(state, kit, false)
}
