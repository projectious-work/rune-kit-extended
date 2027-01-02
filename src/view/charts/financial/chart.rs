//! `FinancialChart`: the builder and the layout (`FIN-010`, `FIN-030`).

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, Tx, col, el, text};
use rune_kit::Kit;

use super::input::{Get, GetMut, Handler, Link};
use super::parts::{legend, over, readout, time_of, time_step, toolbar};
use super::state::{FinancialEvent, FinancialState, Pane};
use super::table::table;
use super::text::Formats;
use crate::model::base::Loadable;
use crate::view::charts::head::head;
use crate::view::messages::Messages;
use crate::view::patterns::loadable;
use crate::view::render::{Numbers, PlotSurface, clipped};
use crate::view::tokens::{Density, caption, measures};

/// The least width and height at which the chart shows each part (`small`).
const PANE_TITLES: f32 = 240.0;
const LEGEND: f32 = 200.0;
const TOOLBAR: f32 = 160.0;
const TITLE: f32 = 120.0;
/// How much more height the price pane takes than the volume pane.
const PRICE_SHARE: f32 = 3.0;

/// Candles or OHLC bars with volume and overlays, in two panes on one time axis, of the host's
/// [`FinancialState`]. It takes the size its parent gives it, so that parent needs a height.
///
/// ```
/// use rune_kit_extended::model::chart::{FinancialSpec, Period};
/// use rune_kit_extended::model::plot::Candle;
/// use rune_kit_extended::rune::{Cx, El};
/// use rune_kit_extended::rune_kit::Kit;
/// use rune_kit_extended::view::charts::{FinancialChart, FinancialState};
///
/// struct App {
///     prices: FinancialState,
/// }
///
/// fn view(app: &App, _: &mut Cx<App>) -> El {
///     FinancialChart::new(|a: &App| &a.prices, |a: &mut App| &mut a.prices)
///         .build(app, &Kit::neutral(false))
/// }
///
/// let candle = Candle { t_ms: 0, open: 2.0, high: 4.0, low: 1.0, close: 3.0 };
/// let periods = vec![Period { candle, volume: None }];
/// let prices = FinancialState::new("prices", FinancialSpec::new("Prices", periods))?;
/// assert_eq!(prices.summary().without_volume, 1);
/// # let _ = view;
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct FinancialChart<S> {
    pub(super) link: Link<S>,
    data: Loadable<()>,
    title: bool,
    toolbar: bool,
}

impl<S: 'static> FinancialChart<S> {
    /// A chart whose state `get` and `get_mut` find.
    pub fn new(
        get: fn(&S) -> &FinancialState,
        get_mut: fn(&mut S) -> &mut FinancialState,
    ) -> FinancialChart<S> {
        FinancialChart::found(Rc::new(get), Rc::new(get_mut))
    }

    /// The same with a state that lies deeper in that of the host.
    pub(in crate::view) fn found(get: Get<S>, get_mut: GetMut<S>) -> FinancialChart<S> {
        FinancialChart {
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
            toolbar: true,
        }
    }

    /// Whether the data are there; the chart shows the preset for anything but `Ready`.
    pub fn data(mut self, data: Loadable<()>) -> Self {
        self.data = data;
        self
    }

    /// Writes times, in milliseconds since the Unix epoch, in the host's way.
    pub fn format_time(mut self, f: impl Fn(i64) -> String + 'static) -> Self {
        self.link.formats.time = Some(Rc::new(f));
        self
    }

    /// Writes prices in the host's way, outside the axis labels.
    pub fn format_price(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.link.formats.price = Some(Rc::new(f));
        self
    }

    /// Writes volumes in the host's way, outside the axis labels.
    pub fn format_volume(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.link.formats.volume = Some(Rc::new(f));
        self
    }

    /// Whether the title stands above the chart; on unless turned off.
    pub fn title(mut self, on: bool) -> Self {
        self.title = on;
        self
    }

    /// Whether the chart has its buttons; on unless turned off. The keys work either way.
    pub fn toolbar(mut self, on: bool) -> Self {
        self.toolbar = on;
        self
    }

    /// Reports each completed action.
    pub fn on_event(mut self, f: impl Fn(&mut S, FinancialEvent, &mut Tx) + 'static) -> Self {
        let f: Handler<S> = Rc::new(f);
        self.link.emit = Some(f);
        self
    }

    /// The element.
    pub fn build(mut self, s: &S, kit: &Kit) -> El {
        let state = (self.link.get)(s);
        self.link.row = measures(kit).size.row;
        let messages = kit.ext::<Messages>();
        self.link.said = Rc::new([
            messages.live_following_said.clone(),
            messages.live_paused_said.clone(),
        ]);
        self.element(state, kit, true)
    }

    fn element(mut self, state: &FinancialState, kit: &Kit, live: bool) -> El {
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
        let mut children = Vec::new();
        let title = (self.title && room(TITLE)).then(|| state.spec().title());
        let bar = (self.toolbar && room(TOOLBAR)).then(|| toolbar(&self.link, state, kit, live));
        children.extend(head(kit, &key, width, title, bar));
        if room(LEGEND) {
            children.push(legend(&self.link, state, kit, live));
        }
        children.push(self.plot_box(state, kit, live, room(PANE_TITLES)));
        root.children(children)
    }

    /// The one tab stop of the chart: both panes with what lies on them, or the table.
    fn plot_box(&self, state: &FinancialState, kit: &Kit, live: bool, titled: bool) -> El {
        let messages = kit.ext::<Messages>();
        let summary =
            self.link
                .formats
                .summary(&messages, state.spec(), state.described(), state.places);
        let (keys, words) = (self.link.clone(), messages.clone().into_owned());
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
            .gap(layout.space.related)
            .focusable(true)
            .focus_ring(layout.focus_width, -layout.focus_width, kit.c.border_focus)
            // Arrow keys are the chart's own; around a table they are not.
            .role(if table_shown { "group" } else { "application" })
            .label(state.spec().title().to_string())
            .description(summary);
        if live {
            place = place
                .on_key(move |s: &mut S, event, tx| keys.key(s, event, &words, tx))
                .on_layout_tx(move |s: &mut S, [_, _, width, height], _| {
                    get_mut(s).boxed = [width, height];
                });
        }
        if table_shown {
            return place.child(table(&self.link, state, kit));
        }
        let price = self.surface(state, live, Pane::Price);
        let volume = self.surface(state, live, Pane::Volume);
        // Both get the room of the wider labels, so that their times line up.
        let volumes = state.spec().shows_volumes();
        let widest = match volumes {
            true => price.y_label_width(kit).max(volume.y_label_width(kit)),
            false => price.y_label_width(kit),
        };
        let mut children = Vec::new();
        let panes = [
            (price, &messages.financial_price, "price", PRICE_SHARE),
            (volume, &messages.financial_volume, "volume", 1.0),
        ];
        for (surface, name, part, share) in panes.into_iter().take(1 + usize::from(volumes)) {
            if titled {
                let title = text(name.clone())
                    .readable(kit)
                    .font(caption(kit))
                    .color(kit.c.text_muted)
                    .single_line();
                // In line with the title of the chart, out of the ring of this box.
                children.push(rune::row().mx(-layout.ring()).child(title));
            }
            let surface = surface.y_room(widest).build(kit).a11y_hidden();
            children.push(
                col()
                    .key(format!("{}/{part}", state.key))
                    .flex_basis(0.0)
                    .grow(share)
                    .self_stretch()
                    .min_h(0.0)
                    .child(surface),
            );
        }
        children.extend(readout(&self.link, state, kit));
        clipped(place, 0.0).children(children)
    }

    /// The surface of one pane. Only the lower one names the times.
    fn surface<'a>(&self, state: &'a FinancialState, live: bool, pane: Pane) -> PlotSurface<'a> {
        let (plot, part) = match pane {
            Pane::Price => (state.price_plot(), "price"),
            Pane::Volume => (state.volume_plot(), "volume"),
        };
        let mut surface = PlotSurface::new(
            format!("{}/{part}/surface", state.key),
            state.spec().title().to_string(),
            plot,
        )
        .wheel_within(state.key.clone())
        .marks(over(state, pane));
        if live {
            let link = self.link.clone();
            surface = surface.on_input(move |s: &mut S, input, tx| link.input(s, pane, input, tx));
        }
        match pane {
            Pane::Price if state.spec().shows_volumes() => {
                surface.x_tick_format(|_, _, _, _| String::new())
            }
            _ => {
                let formats = self.link.formats.clone();
                let gaps = state.spec().keeps_gaps();
                let times = state.times();
                surface.x_tick_format(move |value, step, _, before| {
                    let time = |value: f64| match gaps {
                        true => Some(value as i64),
                        false => time_of(&times, value),
                    };
                    // Without gaps the axis counts the periods.
                    let step = if gaps { step } else { time_step(&times) };
                    let before = before.and_then(time);
                    time(value).map_or_else(String::new, |t| formats.tick(t, step, before))
                })
            }
        }
    }
}

/// A chart without handlers, for the stories, whose host has no state.
#[cfg(feature = "stories")]
pub(super) fn picture(state: &FinancialState, kit: &Kit) -> El {
    FinancialChart::<FinancialState>::new(|s| s, |s| s).element(state, kit, false)
}
