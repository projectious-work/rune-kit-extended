//! `SpecialChart`: the builder and the layout.

use std::rc::Rc;

use rune::{El, Tx, col, el, row, text};
use rune_kit::{Kit, SegmentedControl, SegmentedMetrics};

use super::input::{Link, inside_text, name, values};
use super::legend::legend;
use super::sheet::{Caption, Inks, Paint, Picture, Voice};
use super::state::{SpecialEvent, SpecialState};
use crate::model::base::Loadable;
use crate::model::plot::StrokePattern;
use crate::view::charts::chart::{AXIS_TITLES, LEGEND, TITLE, TOOLBAR};
use crate::view::charts::head::{Tool, bar, head, tool};
use crate::view::charts::parts::{axis_title, beside, button, card};
use crate::view::charts::table::{data_row, frame, header_row};
use crate::view::messages::SpecialMessages;
use crate::view::patterns::loadable;
use crate::view::render::{Figure, clipped, figures, kept_figures, measure, pointed};
use crate::view::tokens::{ChartTokens, caption, measures};

/// The most that one text widens the columns.
const WIDEST: f32 = 220.0;
/// The rows of the table from whose texts the width of its columns follows.
const MEASURED: usize = 40;

/// A gauge, bullet, funnel, radar, distribution, Marimekko, horizon, record, field, hexagon, polar,
/// ternary or Smith chart of the host's [`SpecialState`], with legend, readout, table and keyboard.
///
/// It takes the size its parent gives it, so that parent needs a height.
///
/// ```
/// use rune_kit_extended::model::chart::{Funnel, SpecialSpec, Stage};
/// use rune_kit_extended::rune::{Cx, El};
/// use rune_kit_extended::rune_kit::Kit;
/// use rune_kit_extended::view::charts::{SpecialChart, SpecialState};
///
/// struct App {
///     orders: SpecialState,
/// }
///
/// fn view(app: &App, _: &mut Cx<App>) -> El {
///     SpecialChart::new(|a: &App| &a.orders, |a: &mut App| &mut a.orders)
///         .build(app, &Kit::neutral(false))
/// }
///
/// let stages = vec![
///     Stage::new("visit", "Visits", Some(1200.0)),
///     Stage::new("order", "Orders", Some(300.0)),
/// ];
/// let orders = SpecialState::new("orders", SpecialSpec::new("Orders", Funnel::new(stages)?));
/// assert_eq!(orders.spec().title(), "Orders");
/// # let _ = view;
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct SpecialChart<S> {
    link: Link<S>,
    data: Loadable<()>,
    title: bool,
    legend: bool,
    toolbar: bool,
    tooltip: bool,
}

/// The Kit with segments that a finger can hit where the pointer is one.
fn for_touch(kit: &Kit) -> Kit {
    let mut kit = kit.clone();
    let own = kit.metrics.segmented;
    let mut metrics = own.unwrap_or_else(|| SegmentedMetrics::kit(&kit));
    metrics.height = metrics
        .height
        .max(measures(&kit).target + 2.0 * metrics.inset);
    kit.metrics.segmented = Some(metrics);
    kit
}

impl<S: 'static> SpecialChart<S> {
    /// A chart whose state `get` and `get_mut` find.
    pub fn new(
        get: fn(&S) -> &SpecialState,
        get_mut: fn(&mut S) -> &mut SpecialState,
    ) -> SpecialChart<S> {
        SpecialChart::found(Rc::new(get), Rc::new(get_mut))
    }

    /// A chart whose state the closures find, such as one inside another state.
    pub(in crate::view) fn found(
        get: Rc<dyn Fn(&S) -> &SpecialState>,
        get_mut: Rc<dyn Fn(&mut S) -> &mut SpecialState>,
    ) -> SpecialChart<S> {
        SpecialChart {
            link: Link {
                get,
                get_mut,
                emit: None,
                row: 0.0,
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

    /// Whether the title stands above the chart; on unless turned off.
    pub fn title(mut self, on: bool) -> Self {
        self.title = on;
        self
    }

    /// Whether a chart that needs a legend has one; on unless turned off.
    pub fn legend(mut self, on: bool) -> Self {
        self.legend = on;
        self
    }

    /// Whether the chart has its buttons; on unless turned off. The keys work either way.
    pub fn toolbar(mut self, on: bool) -> Self {
        self.toolbar = on;
        self
    }

    /// Whether a readout shows the values at a place; on unless turned off.
    pub fn tooltip(mut self, on: bool) -> Self {
        self.tooltip = on;
        self
    }

    /// Reports each completed action.
    pub fn on_event(mut self, f: impl Fn(&mut S, SpecialEvent, &mut Tx) + 'static) -> Self {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// The element.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let state = (self.link.get)(s);
        self.element(state, kit, true)
    }

    pub(super) fn element(mut self, state: &SpecialState, kit: &Kit, live: bool) -> El {
        let layout = measures(kit);
        self.link.row = layout.size.row;
        let key = state.key.as_str();
        let get_mut = Rc::clone(&self.link.get_mut);
        let mut root = col()
            .key(key.to_owned())
            .grow(1.0)
            .self_stretch()
            .min_w(0.0)
            .min_h(0.0)
            .gap(layout.space.related);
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
        let table = state.shows_table();
        let mut children = Vec::new();
        let title = (self.title && room(TITLE)).then(|| state.spec().title());
        let bar = (self.toolbar && room(TOOLBAR)).then(|| self.bar(state, kit, live));
        children.extend(head(kit, key, title, bar));
        if self.legend && room(LEGEND) && !table {
            children.extend(legend(&self.link, state, kit, live));
        }
        let (x, y) = state.spec().axis_titles();
        let titled = room(AXIS_TITLES) && !table;
        if titled && !y.is_empty() {
            children.push(axis_title(kit, y, false));
        }
        children.push(self.plot_box(state, kit, live));
        if titled && !x.is_empty() {
            children.push(axis_title(kit, x, true));
        }
        if !table && room(TOOLBAR) {
            children.extend(self.ranges(state, kit, live));
            children.extend(note(state, kit));
        }
        root.children(children)
    }

    /// The choice of the picture and the table.
    fn bar(&self, state: &SpecialState, kit: &Kit, live: bool) -> El {
        let texts = kit.ext::<SpecialMessages>();
        let shapes = state.kind().shapes(&texts);
        let mut parts = Vec::new();
        if shapes.len() > 1 && !state.shows_table() {
            let key = format!("{}/shape", state.key);
            let link = self.link.clone();
            let mut choice = SegmentedControl::new(&shapes, Some(state.shape()))
                .key(key.clone())
                .label(texts.shapes.clone())
                .fit();
            for at in 0..shapes.len() {
                choice = choice.segment_key(at, format!("{key}/{at}"));
            }
            // A story has no state of a host that a press could reach.
            if live {
                choice = choice.on_pick(move |s: &mut S, at, tx| link.show_shape(s, at, tx));
            }
            parts.push(choice.build(&for_touch(kit)));
        }
        let link = self.link.clone();
        parts.push(tool(
            kit,
            &state.key,
            Tool::Table,
            [live, false],
            Some(state.shows_table()),
            move |s: &mut S, tx| link.toggle_table(s, tx),
        ));
        bar(kit, &state.key, parts)
    }

    /// How many records are inside the ranges, and the button that takes them away.
    fn ranges(&self, state: &SpecialState, kit: &Kit, live: bool) -> Option<El> {
        if !state.ranged() {
            return None;
        }
        let texts = kit.ext::<SpecialMessages>();
        if state.ranges().iter().all(Option::is_none) {
            return Some(quiet(texts.range_hint.clone(), kit).self_stretch());
        }
        let (link, words) = (self.link.clone(), texts.clone().into_owned());
        let key = format!("{}/clear", state.key);
        let (clear, key) = button(&texts.clear_ranges, key, live, move |s: &mut S, tx| {
            link.clear_ranges(s, &words, tx);
        });
        let layout = measures(kit);
        let line = row()
            .self_stretch()
            .flex_wrap()
            .items_center()
            .padding(layout.ring())
            .gap(layout.space.group)
            .child(quiet(inside_text(state, &texts), kit))
            .child(clear.build(kit).key(key));
        Some(line)
    }

    /// The one tab stop of the chart: the picture with what lies on it, or the table.
    fn plot_box(&self, state: &SpecialState, kit: &Kit, live: bool) -> El {
        let texts = kit.ext::<SpecialMessages>();
        let table = state.shows_table();
        let words = state.look(&texts).words;
        let mut summary = vec![state.kind().summary(&words)];
        summary.extend(words.left(state.kind().left()));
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
            .role(if table { "group" } else { "application" })
            .label(state.spec().title().to_owned())
            .description(summary.join(" "));
        if live {
            let (keys, texts) = (self.link.clone(), texts.clone().into_owned());
            let get_mut = Rc::clone(&self.link.get_mut);
            place = place
                .on_key(move |s: &mut S, event, tx| keys.key(s, event, &texts, tx))
                .on_layout_tx(move |s: &mut S, [_, _, width, height], _| {
                    get_mut(s).plot_box = [width, height];
                });
        }
        if table {
            return place.child(self.table(state, kit));
        }
        if state.kind().count() == 0 {
            return place.child(quiet(texts.empty.clone(), kit));
        }
        let picture = state.picture(kit);
        let shown = match state.pointer {
            // While a range is drawn, the readout would cover it.
            _ if state.pull.is_some() => None,
            Some(at) => state.item_under(at),
            None => state.current,
        };
        let mut children = vec![self.surface(state, &picture, shown, kit, live)];
        if self.tooltip {
            children.extend(shown.map(|at| readout(state, &picture, at, kit, &texts)));
        }
        clipped(place, 0.0).children(children)
    }

    fn surface(
        &self,
        state: &SpecialState,
        picture: &Rc<Picture>,
        shown: Option<usize>,
        kit: &Kit,
        live: bool,
    ) -> El {
        let key = format!("{}/surface", state.key);
        let mut surface = col()
            .key(key.clone())
            .grow(1.0)
            .self_stretch()
            .min_w(0.0)
            .min_h(0.0)
            // The box around it is the chart for assistive technology.
            .a11y_hidden();
        if live {
            let texts = kit.ext::<SpecialMessages>().into_owned();
            let link = self.link.clone();
            surface = pointed(surface, move |s: &mut S, input, tx| {
                link.input(s, input, &texts, tx);
            });
        }
        let inks = Inks::of(kit);
        let marks = Rc::clone(picture);
        let of_marks = inks.clone();
        let drawn = kept_figures(format!("{key}/marks"), picture.version(&inks), move || {
            marks.marks.iter().map(|m| m.figure(&of_marks)).collect()
        });
        let mut over = shown.map_or_else(Vec::new, |at| outline(picture, at, &inks, kit));
        over.extend(active_axis(state, picture, &inks, kit));
        let captions = picture.captions.iter().enumerate();
        let captions = captions.map(|(i, c)| label(format!("{key}/label/{i}"), c, &inks, kit));
        clipped(surface, 0.0)
            .child(drawn)
            .children((!over.is_empty()).then(|| figures(format!("{key}/current"), over)))
            .children(captions.collect::<Vec<_>>())
    }

    fn table(&self, state: &SpecialState, kit: &Kit) -> El {
        let texts = kit.ext::<SpecialMessages>().into_owned();
        let headers = state.kind().headers(&state.look(&texts).words);
        let least = headers.len() as f32 * column(state, &headers, &texts, kit);
        let (get, row, of) = (Rc::clone(&self.link.get), self.link.row, kit.clone());
        let title = state.spec().title().to_owned();
        let header = header_row(kit, &state.key, headers);
        let count = state.kind().count();
        let table = frame(&state.key, title, header, count, row, move |s: &S, at| {
            let state = get(s);
            let words = state.look(&texts).words;
            let kind = state.kind();
            let cells = if at < kind.count() {
                kind.cells(at, &words)
            } else {
                Vec::new()
            };
            let cells = cells.into_iter().map(|c| (c.clone(), c)).collect();
            data_row(&of, &state.key, at, row, cells)
        });
        // Where the columns would get too narrow to read, the table scrolls to the side.
        row_across(&state.key).child(table.min_w(least))
    }
}

/// The width in which every column shows its header and its first values.
fn column(state: &SpecialState, headers: &[String], texts: &SpecialMessages, kit: &Kit) -> f32 {
    let (kind, words) = (state.kind(), state.look(texts).words);
    let cells = (0..kind.count().min(MEASURED)).flat_map(|at| kind.cells(at, &words));
    let widths = cells
        .chain(headers.iter().cloned())
        .map(|c| measure(kit, &c).0);
    let widest = widths.fold(0.0, f32::max).ceil();
    // A long text must not push all others out of sight.
    widest.min(WIDEST) + 2.0 * measures(kit).space.related
}

fn row_across(key: &str) -> El {
    row()
        .key(format!("{key}/table/across"))
        .grow(1.0)
        .self_stretch()
        .min_w(0.0)
        .min_h(0.0)
        .scroll_x()
}

fn quiet(words: String, kit: &Kit) -> El {
    text(words)
        .wrap()
        .font(caption(kit))
        .color(kit.c.text_muted)
}

/// What the chart does not show as given, in words that may take two lines.
fn note(state: &SpecialState, kit: &Kit) -> Option<El> {
    let texts = kit.ext::<SpecialMessages>();
    let left = state.look(&texts).words.left(state.kind().left());
    let note = quiet(left.join(" "), kit).key(format!("{}/note", state.key));
    (!left.is_empty()).then(|| note.self_stretch())
}

fn label(key: String, caption: &Caption, inks: &Inks, kit: &Kit) -> El {
    let [x, y, wide, high] = caption.rect;
    let color = match caption.voice {
        Voice::Quiet => kit.c.text_muted,
        _ => kit.c.text_base,
    };
    let words = text(caption.words.clone())
        .font(caption.voice.font(kit))
        .color(color)
        .single_line();
    let holder = row()
        .key(key)
        .absolute(x, y)
        // Room for what rounding adds, so that no text is cut.
        .w(wide + 1.0)
        .h(high)
        .items_center()
        .justify_center()
        .child(words);
    if caption.plate {
        holder.fill(inks.color(Paint::Ground))
    } else {
        holder
    }
}

/// The marks around the item of the readout, on a ground that keeps them apart from what is below.
fn outline(picture: &Picture, item: usize, inks: &Inks, kit: &Kit) -> Vec<Figure> {
    let strong = measures(kit).shape.line_strong;
    let size = kit.ext::<ChartTokens>().marker_size;
    let lines = picture.outline(item, strong, size);
    let ground = lines.iter().map(|(line, width)| {
        let color = inks.color(Paint::Ground);
        Figure::Line(line.clone(), 2.0 * width, StrokePattern::Solid, color)
    });
    let ink = inks.color(Paint::Text);
    let over = lines
        .iter()
        .map(|(line, width)| Figure::Line(line.clone(), *width, StrokePattern::Solid, ink));
    let row = picture.row(item);
    let row = row.map(|row| Figure::Rect(row, inks.color(Paint::Tint)));
    row.into_iter().chain(ground).chain(over).collect()
}

/// The axis that the keyboard is at, once it is in use.
fn active_axis(state: &SpecialState, picture: &Picture, inks: &Inks, kit: &Kit) -> Option<Figure> {
    let shown = state.current.is_some() && state.pointer.is_none();
    let &[x, top, bottom] = picture.sliders.get(state.axis).filter(|_| shown)?;
    let line = vec![[x, top], [x, bottom]];
    let width = 2.0 * measures(kit).shape.line_strong;
    let color = inks.color(Paint::Text);
    Some(Figure::Line(line, width, StrokePattern::Solid, color))
}

/// What is at the pointer, or else at the current item.
fn readout(
    state: &SpecialState,
    picture: &Picture,
    at: usize,
    kit: &Kit,
    texts: &SpecialMessages,
) -> El {
    let [wide, high] = state.area;
    // An item without a place in the drawing is read out in its middle.
    let middle = [wide / 2.0, high / 2.0];
    let place = state
        .pointer
        .or_else(|| picture.anchor(at))
        .unwrap_or(middle);
    let lines = values(state, at, texts).into_iter().map(|l| (None, l));
    let title = name(state, at, texts);
    card(kit, &state.key, title, lines.collect(), |size| {
        beside(state.plot_box, wide, kit, place, size)
    })
}

/// A chart without handlers, for the stories, whose host has no state.
#[cfg(feature = "stories")]
pub(super) fn picture(state: &SpecialState, kit: &Kit) -> El {
    SpecialChart::<SpecialState>::new(|s| s, |s| s).element(state, kit, false)
}
