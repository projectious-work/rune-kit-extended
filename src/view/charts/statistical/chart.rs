//! `StatisticalChart`: the builder and the layout (`STA-060`, `STA-070`).

use std::rc::Rc;

use rune::{El, Tx, col, el};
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
use crate::view::charts::chart::{AXIS_TITLES, LEGEND, TITLE, TOOLBAR};
use crate::view::charts::head::{Bar, Tool, head, tool};
use crate::view::charts::parts::{beside, card, start_of_plot, titled};
use crate::view::messages::{Messages, fill};
use crate::view::patterns::loadable;
use crate::view::render::{Numbers, PlotSurface, clipped, text_width};
use crate::view::tokens::{Density, caption, measures};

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
    pub(super) link: Link<S>,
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
        StatisticalChart::found(Rc::new(get), Rc::new(get_mut))
    }

    /// A chart whose state the closures find, such as one inside another state.
    pub(in crate::view) fn found(
        get: Rc<dyn Fn(&S) -> &StatisticalState>,
        get_mut: Rc<dyn Fn(&mut S) -> &mut StatisticalState>,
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

    fn element(mut self, state: &StatisticalState, kit: &Kit, live: bool) -> El {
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
        let messages = kit.ext::<Messages>();
        let words = Words {
            formats: &self.link.formats,
            messages: &messages,
        };
        let spec = state.spec();
        let mut children = Vec::new();
        let title = (self.title && room(TITLE)).then(|| spec.title());
        let bar = (self.toolbar && room(TOOLBAR)).then(|| self.toolbar_row(state, kit, live));
        children.extend(head(kit, &key, width, title, bar));
        if self.legend && room(LEGEND) {
            children.extend(legend(state, kit, &words));
        }
        let (x, y) = spec.axis_titles();
        let named = room(AXIS_TITLES) && !state.shows_table();
        let names = if named { [y, x] } else { ["", ""] };
        let plot = self.plot_box(state, kit, live, &words);
        children.push(titled(kit, names, plot, state.plot().scene().size().0));
        root.children(children)
    }

    /// Zoom, all data and the table.
    fn toolbar_row(&self, state: &StatisticalState, kit: &Kit, live: bool) -> Bar {
        let (chart, table) = (state.key.as_str(), state.shows_table());
        let [zoom_in, zoom_out, all, show] = [(); 4].map(|()| self.link.clone());
        let mut buttons = vec![
            tool(
                kit,
                chart,
                Tool::ZoomIn,
                [live, table],
                None,
                move |s: &mut S, tx| {
                    zoom_in.zoom(s, ZOOM, tx);
                },
            ),
            tool(
                kit,
                chart,
                Tool::ZoomOut,
                [live, table],
                None,
                move |s: &mut S, tx| {
                    zoom_out.zoom(s, 1.0 / ZOOM, tx);
                },
            ),
            tool(
                kit,
                chart,
                Tool::All,
                [live, table],
                None,
                move |s: &mut S, tx| {
                    all.show_all(s, tx);
                },
            ),
            tool(
                kit,
                chart,
                Tool::Table,
                [live, false],
                Some(table),
                move |s: &mut S, tx| {
                    show.toggle_table(s, tx);
                },
            ),
        ];
        let kept = buttons.split_off(3);
        let get_mut = Rc::clone(&self.link.get_mut);
        Bar::new(kept).folding(buttons, state.tools, live, move |s: &mut S| {
            let state = get_mut(s);
            state.tools = !state.tools;
        })
    }

    /// The one tab stop of the chart: the plot with what lies on it, or the table.
    fn plot_box(&self, state: &StatisticalState, kit: &Kit, live: bool, words: &Words<'_>) -> El {
        let (keys, messages) = (self.link.clone(), words.messages.clone());
        let get_mut = Rc::clone(&self.link.get_mut);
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
            let start = start_of_plot(kit, state.plot_box[0], plot);
            beside(state.plot_box, start, kit, point, size)
        }))
    }

    fn surface(&self, state: &StatisticalState, kit: &Kit, live: bool, words: &Words<'_>) -> El {
        let marks = drawn(state, kit);
        let across = self.ticks(state, kit, words, true);
        let mut surface = PlotSurface::new(
            format!("{}/surface", state.key),
            state.spec().title().to_string(),
            state.plot(),
        )
        .wheel_within(state.key.clone())
        .fills(marks.fills)
        .marks(marks.marks)
        .words(notes(state, kit, words))
        .x_tick_format(move |value, step, axis, _| across(value, step, axis))
        .tick_format(self.ticks(state, kit, words, false));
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
        kit: &Kit,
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
        // The labels get at most a third of the width. Where value and share have no room there, the
        // value stands alone; the readout and the table say the share.
        let total = total.filter(|&total| {
            let value = formats.value.as_ref();
            let value = value.map_or_else(|| formats.numbers.tick(total), |f| f(total));
            let part = fill(&percent, &[("value", "100")]);
            let widest = fill(&share, &[("value", &value), ("share", &part)]);
            let [width, _] = state.size;
            let widest = text_width(&widest, caption(kit)) + measures(kit).space.group;
            width <= 0.0 || widest <= width / 3.0
        });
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
                    formats.numbers.tick(value)
                } else {
                    String::new()
                };
            }
            let shown = formats
                .value
                .as_ref()
                .map_or_else(|| formats.numbers.tick(value), |f| f(value));
            match total {
                Some(total) if value >= 0.0 && value <= total => {
                    let part = formats.numbers.tick((value / total * 100.0).round());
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
