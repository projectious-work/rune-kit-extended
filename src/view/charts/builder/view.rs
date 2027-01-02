//! `ChartBuilder`: the choices beside or above the chart that follows from them.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, LiveRegion, ScrollSpec, Tx, col, row, text};
use rune_kit::{Kit, Select, SelectAppearance};

use super::choices::{ALL, Choice, gap_text};
use super::state::{BuilderEvent, BuilderState, Shown};
use crate::view::charts::{
    CalendarHeatmap, ChartView, DonutChart, FinancialChart, HierarchyChart, SlopeChart,
    SpecialChart, StatisticalChart,
};
use crate::view::messages::{SpecialMessages, fill};
use crate::view::tokens::{caption, measures};

/// From this width on the choices stand beside the chart, in a column of this width.
const BESIDE: f32 = 600.0;
const COLUMN: f32 = 200.0;
/// The room of one choice in it, rather more than less.
const CHOICE: f32 = 76.0;
/// The least width of a choice above the chart.
const LEAST: f32 = 150.0;
/// The least height of the chart below the choices.
const CHART: f32 = 240.0;

/// Draws a chart of the host.
type Draw<S> = Rc<dyn Fn(&S, &Kit) -> El>;
type Handler<S> = Rc<dyn Fn(&mut S, BuilderEvent, &mut Tx)>;

/// Lets the user build a chart from the columns of the host's [`BuilderState`]: the kind, the column for
/// each role and how several rows become one value.
///
/// It takes the size its parent gives it. The lists of the choices go to `layer`, which the host draws
/// above its page.
///
/// ```
/// use rune_kit_extended::model::chart::{BuilderColumn, BuilderTable, ChartChoice};
/// use rune_kit_extended::rune::{Cx, El};
/// use rune_kit_extended::rune_kit::Kit;
/// use rune_kit_extended::view::charts::{BuilderState, ChartBuilder};
///
/// struct App {
///     builder: BuilderState,
/// }
///
/// fn view(app: &App, _: &mut Cx<App>) -> El {
///     let mut layer = Vec::new();
///     let kit = Kit::neutral(false);
///     let chart = ChartBuilder::new(|a: &App| &a.builder, |a: &mut App| &mut a.builder)
///         .build(app, &kit, &mut layer);
///     rune_kit_extended::rune::col().child(chart).children(layer)
/// }
///
/// let table = BuilderTable::new(vec![
///     BuilderColumn::names("region", "Region", vec!["North".into(), "South".into()]),
///     BuilderColumn::numbers("sales", "Sales", vec![Some(12.0), Some(9.5)]),
/// ])?;
/// let builder = BuilderState::new("builder", "Sales by region", table)?;
/// assert_eq!(builder.recipe().chart, ChartChoice::Bars);
/// # let _ = view;
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct ChartBuilder<S> {
    get: fn(&S) -> &BuilderState,
    get_mut: fn(&mut S) -> &mut BuilderState,
    emit: Option<Handler<S>>,
    map: Option<Draw<S>>,
}

impl<S: 'static> ChartBuilder<S> {
    /// A builder whose state `get` and `get_mut` find.
    pub fn new(
        get: fn(&S) -> &BuilderState,
        get_mut: fn(&mut S) -> &mut BuilderState,
    ) -> ChartBuilder<S> {
        ChartBuilder {
            get,
            get_mut,
            emit: None,
            map: None,
        }
    }

    /// Reports each choice.
    pub fn on_event(mut self, f: impl Fn(&mut S, BuilderEvent, &mut Tx) + 'static) -> Self {
        self.emit = Some(Rc::new(f));
        self
    }

    /// Draws the map for a builder that offers one ([`BuilderState::with_maps`]), such as a `MapView`
    /// of a state that the host renews when the recipe changes.
    pub fn map(mut self, f: impl Fn(&S, &Kit) -> El + 'static) -> Self {
        self.map = Some(Rc::new(f));
        self
    }

    /// The element. Open lists go to `layer`.
    pub fn build(self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let state = (self.get)(s);
        let get_mut = self.get_mut;
        let space = measures(kit).space;
        let wide = state.size[0] <= 0.0 || state.size[0] >= BESIDE;
        let choices = self.choices(state, wide, kit, layer);
        let chart = self.chart(s, kit);
        let chart = if wide { chart } else { chart.min_h(CHART) };
        let place = if wide { row() } else { col() };
        place
            .key(state.key.clone())
            .grow(1.0)
            .self_stretch()
            .min_w(0.0)
            .min_h(0.0)
            .gap(space.section)
            .on_layout_tx(move |s: &mut S, [_, _, width, height], _| {
                get_mut(s).size = [width, height];
            })
            .children([choices, chart])
    }

    fn choices(&self, state: &BuilderState, wide: bool, kit: &Kit, layer: &mut Vec<El>) -> El {
        let texts = kit.ext::<SpecialMessages>();
        let space = measures(kit).space;
        let chart = state.recipe().chart;
        let shown = ALL.iter().enumerate().filter(|(_, c)| c.applies(state));
        let shown: Vec<El> = shown
            .map(|(at, &choice)| {
                let name = choice.name(chart, &texts).to_owned();
                let select = self.select(state, at, choice, &name, kit).build(kit, layer);
                let title = text(name)
                    .readable(kit)
                    .font(caption(kit))
                    .color(kit.c.text_muted)
                    .single_line()
                    // The choice has the name itself.
                    .a11y_hidden();
                let place = col().gap(space.control).children([title, select]);
                if wide {
                    place.self_stretch()
                } else {
                    place.min_w(LEAST).flex_basis(LEAST).grow(1.0)
                }
            })
            .collect();
        let place = if wide {
            let column = col().w(COLUMN).self_stretch().min_h(0.0);
            // Kinds with many columns can have more choices than the chart is high.
            if state.size[1] > 0.0 && shown.len() as f32 * CHOICE > state.size[1] {
                // Room for the ring around the choice that has the keyboard.
                column
                    .padding(space.control)
                    .scroll(ScrollSpec::default())
                    .scroll_edge_fade(space.group)
            } else {
                column
            }
        } else {
            row().self_stretch().flex_wrap()
        };
        place
            .key(format!("{}/choices", state.key))
            .role("group")
            .label(texts.builder_choices.clone())
            .gap(space.group)
            .children(shown)
    }

    fn select(
        &self,
        state: &BuilderState,
        at: usize,
        choice: Choice,
        name: &str,
        kit: &Kit,
    ) -> Select {
        let texts = kit.ext::<SpecialMessages>();
        let (get_mut, emit) = (self.get_mut, self.emit.clone());
        let options = choice.options(state, &texts);
        let current = choice.current(state);
        let key = format!("{}/{}", state.key, choice.part());
        let words = texts.into_owned();
        Select::options(key, &options)
            .label(name)
            .placeholder(words.builder_open.clone())
            .current(current.as_deref())
            .appearance(SelectAppearance::Field)
            .fill()
            .press_on_return(true)
            .open_state(&state.open[at], move |s: &mut S| &mut get_mut(s).open[at])
            .on_choose(move |s: &mut S, option: &str, tx: &mut Tx| {
                let state = get_mut(s);
                let Some(recipe) = choice.chosen(option, state) else {
                    return;
                };
                if recipe == *state.recipe() {
                    return;
                }
                state.set_recipe(recipe.clone());
                if let Shown::Gap(gap) = &state.shown {
                    let said = gap_text(gap, recipe.chart, &words);
                    tx.announce(said, LiveRegion::Polite);
                }
                if let Some(emit) = &emit {
                    emit(s, BuilderEvent::Changed(recipe), tx);
                }
            })
    }

    fn chart(&self, s: &S, kit: &Kit) -> El {
        let (get, get_mut) = (self.get, self.get_mut);
        let state = get(s);
        let texts = kit.ext::<SpecialMessages>();
        let quiet = |words: String| {
            text(words)
                .readable(kit)
                .wrap()
                .font(caption(kit))
                .color(kit.c.text_muted)
        };
        let chart = match &state.shown {
            Shown::Core => ChartView::found(
                Rc::new(move |s: &S| &get(s).charts.core),
                Rc::new(move |s: &mut S| &mut get_mut(s).charts.core),
            )
            .build(s, kit),
            Shown::Statistical => StatisticalChart::found(
                Rc::new(move |s: &S| &get(s).charts.statistical),
                Rc::new(move |s: &mut S| &mut get_mut(s).charts.statistical),
            )
            .build(s, kit),
            Shown::Special => SpecialChart::found(
                Rc::new(move |s: &S| &get(s).charts.special),
                Rc::new(move |s: &mut S| &mut get_mut(s).charts.special),
            )
            .build(s, kit),
            Shown::Donut => DonutChart::found(
                Rc::new(move |s: &S| &get(s).charts.donut),
                Rc::new(move |s: &mut S| &mut get_mut(s).charts.donut),
            )
            .build(s, kit),
            Shown::Calendar => CalendarHeatmap::found(
                Rc::new(move |s: &S| &get(s).charts.calendar),
                Rc::new(move |s: &mut S| &mut get_mut(s).charts.calendar),
            )
            .build(s, kit),
            Shown::Slope => SlopeChart::found(
                Rc::new(move |s: &S| &get(s).charts.slope),
                Rc::new(move |s: &mut S| &mut get_mut(s).charts.slope),
            )
            .build(s, kit),
            Shown::Prices => FinancialChart::found(
                Rc::new(move |s: &S| &get(s).charts.prices),
                Rc::new(move |s: &mut S| &mut get_mut(s).charts.prices),
            )
            .build(s, kit),
            Shown::Hierarchy => HierarchyChart::found(
                Rc::new(move |s: &S| &get(s).charts.hierarchy),
                Rc::new(move |s: &mut S| &mut get_mut(s).charts.hierarchy),
            )
            .build(s, kit),
            Shown::Map => match &self.map {
                Some(map) => map(s, kit),
                None => col(),
            },
            Shown::Gap(gap) => col()
                .grow(1.0)
                .self_stretch()
                .items_center()
                .justify_center()
                .role("status")
                .child(quiet(gap_text(gap, state.recipe().chart, &texts))),
        };
        let left_out = state.left_out();
        let note = (left_out > 0).then(|| {
            let count = left_out.to_string();
            quiet(fill(&texts.builder_left_out, &[("count", &count)])).self_stretch()
        });
        col()
            .key(format!("{}/preview", state.key))
            .grow(1.0)
            .self_stretch()
            .min_w(0.0)
            .min_h(0.0)
            .gap(measures(kit).space.related)
            .child(chart)
            .children(note)
    }
}
