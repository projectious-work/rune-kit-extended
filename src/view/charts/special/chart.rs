//! `SpecialChart`: the builder and the layout.

use std::rc::Rc;

use rune::{Cursor, El, Tx, col, el, row, text};
use rune_kit::{Kit, SegmentedControl, SegmentedMetrics};

use super::input::{Link, inside_text, name, values};
use super::kind::Probe;
use super::legend::legend;
use super::lens::{magnifier, readout_place};
use super::rail::{Carried, SpecialMove};
use super::sheet::{Axes, Caption, Inks, Paint, Picture, Under, Voice, arc};
use super::state::{SpecialEvent, SpecialState};
use super::zoom::ZOOM;
use crate::model::base::{Loadable, effort};
use crate::model::plot::{MarkerShape, PlotInput, Primitive, StrokePattern};
use crate::view::charts::chart::{AXIS_TITLES, LEGEND, TITLE, TOOLBAR};
use crate::view::charts::grip::{RING, arrows, grip};
use crate::view::charts::head::{Bar, Tool, head, tool};
use crate::view::charts::parts::{button, card, titled};
use crate::view::charts::table::{data_row, frame, header_row};
use crate::view::charts::texts::Texts;
use crate::view::messages::{MoveMessages, SpecialMessages};
use crate::view::patterns::loadable;
use crate::view::render::{
    Figure, clipped, figures, kept_figures, measure, plane, pointed_by, text_width,
};
use crate::view::tokens::{ChartTokens, caption, edged, ink_on, measures, scrolling, segments};

/// The most that one text widens the columns.
const WIDEST: f32 = 220.0;
/// The rows of the table from whose texts the width of its columns follows.
const MEASURED: usize = 40;

/// A gauge, bullet, funnel, radar, distribution, Marimekko, horizon, record, field, hexagon, polar,
/// ternary, Smith, dumbbell, event, XY, flow or tally chart of the host's [`SpecialState`], with legend, readout, table and keyboard.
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
                mover: None,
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

    /// Lets the user move the values, and asks for each that they moved (`value-dragging`): with the
    /// mouse at the value, with a finger at the handle of the current item, and with Alt and the
    /// arrow keys, with Shift too for the second value of an item. The chart shows where a value on
    /// its way would be; afterwards it shows what the host has put into the state, so a host that
    /// refuses does nothing.
    ///
    /// The values of gauges, goals, funnels, radars, polar charts, dumbbells and events move, and
    /// the heights of the points of an XY chart. The other kinds show parts of a whole, or what the
    /// library computed from the values, and have no place at which one value stands.
    pub fn on_move(mut self, f: impl Fn(&mut S, SpecialMove, &mut Tx) + 'static) -> Self {
        self.link.mover = Some(Rc::new(f));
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
        children.extend(head(kit, key, width, title, bar));
        if self.legend && room(LEGEND) && !table {
            children.extend(legend(&self.link, state, kit, live));
        }
        let (x, y) = state.spec().axis_titles();
        let named = room(AXIS_TITLES) && !table;
        let names = if named { [y, x] } else { ["", ""] };
        let plot = self.plot_box(state, kit, live);
        children.push(titled(kit, names, plot, 0.0));
        if !table && room(TOOLBAR) {
            children.extend(self.ranges(state, kit, live));
            children.extend(note(state, kit));
        }
        root.children(children)
    }

    /// The choice of the picture and the table.
    fn bar(&self, state: &SpecialState, kit: &Kit, live: bool) -> Bar {
        let texts = Texts::<SpecialMessages>::of(kit);
        let shapes = state.kind().shapes(&texts);
        let link = self.link.clone();
        let table = tool(
            kit,
            &state.key,
            Tool::Table,
            [live, false],
            Some(state.shows_table()),
            move |s: &mut S, tx| link.toggle_table(s, tx),
        );
        let mut bar = Bar::new(vec![table]);
        if state.kind().home().is_some() {
            let get_mut = Rc::clone(&self.link.get_mut);
            bar = bar.folding(
                self.zooms(state, kit, live),
                state.tools,
                live,
                move |s: &mut S| {
                    let state = get_mut(s);
                    state.tools = !state.tools;
                },
            );
        }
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
            let wide = segments_width(kit, &shapes);
            let choice = scrolling(kit, choice).build(&segments(kit));
            bar = bar.choice(row().max_w_full().child(choice), wide);
        }
        bar
    }

    /// The magnifier and the buttons that zoom the plane.
    fn zooms(&self, state: &SpecialState, kit: &Kit, live: bool) -> Vec<El> {
        let table = state.shows_table();
        let button = |of: Tool, press: fn(&Link<S>, &mut S, &mut Tx)| {
            let link = self.link.clone();
            tool(
                kit,
                &state.key,
                of,
                [live, table],
                None,
                move |s: &mut S, tx| press(&link, s, tx),
            )
        };
        vec![
            tool(
                kit,
                &state.key,
                Tool::Magnifier,
                [live, table],
                Some(state.magnifies()),
                {
                    let link = self.link.clone();
                    move |s: &mut S, tx| link.toggle_magnifier(s, tx)
                },
            ),
            button(Tool::ZoomIn, |l, s, tx| l.zoom(s, None, ZOOM, tx)),
            button(Tool::ZoomOut, |l, s, tx| l.zoom(s, None, 1.0 / ZOOM, tx)),
            button(Tool::All, |l, s, tx| l.show_all(s, tx)),
        ]
    }

    /// How many records are inside the ranges, and the button that takes them away.
    fn ranges(&self, state: &SpecialState, kit: &Kit, live: bool) -> Option<El> {
        if !state.ranged() {
            return None;
        }
        let texts = Texts::<SpecialMessages>::of(kit);
        if state.ranges().iter().all(Option::is_none) {
            return Some(quiet(texts.range_hint.clone(), kit).self_stretch());
        }
        let (link, words) = (self.link.clone(), texts.clone());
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
        let texts = Texts::<SpecialMessages>::of(kit);
        let table = state.shows_table();
        let words = state.look(&texts).words;
        let mut summary = vec![state.kind().summary(&words)];
        summary.extend(words.left(state.kind().left()));
        if self.link.mover.is_some() && state.can_move() {
            let hints = kit.ext::<MoveMessages>();
            summary.push(hints.values.clone());
            summary.extend(state.has_second().then(|| hints.second.clone()));
        }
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
            let (keys, texts) = (self.link.clone(), texts.clone());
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
            _ if state.carried.is_some()
                || state.pull.is_some()
                || state.grip.is_some_and(|g| g.moved) =>
            {
                None
            }
            Some(at) => state.item_under(at),
            None => state.current,
        };
        // Between the items a chart may still have something to say, such as a function's value.
        let probe = state
            .pointer
            .filter(|_| shown.is_none() && state.grip.is_none());
        let probe = probe
            .and_then(|at| Some((at, picture.axes_at(at)?)))
            .and_then(|(at, axes)| state.kind().probe(&state.look(&texts), &axes, at));
        let read = (shown, probe.as_ref());
        let mut children = vec![self.surface(state, &picture, read, kit, live)];
        let moves = live && self.link.mover.is_some();
        if moves && state.finger {
            children.extend(self.grip(state, kit));
        }
        if let Some(carried) = state.carried {
            children.push(carried_card(state, &carried, kit, &texts));
        } else if self.tooltip {
            children.extend(probe.map(|p| probed(state, p, kit)));
            children.extend(shown.map(|at| readout(state, &picture, at, kit, &texts)));
        }
        clipped(place, 0.0).children(children)
    }

    /// What a finger pulls at the current item.
    fn grip(&self, state: &SpecialState, kit: &Kit) -> Option<El> {
        // Under way the handle stays under the finger that it follows.
        let at = state.carried.map(|c| c.rail).or(state.rail(false))?.at();
        let half = measures(kit).target / 2.0;
        let corner = [at[0] - half, at[1] - half];
        let (pulls, taps) = (self.link.clone(), self.link.clone());
        Some(grip(
            kit,
            &state.key,
            ([measures(kit).ring(); 2], at),
            move |s: &mut S, pull, tx| pulls.pull(s, pull, corner, tx),
            move |s: &mut S, at, tx| taps.tap(s, at, tx),
        ))
    }

    fn surface(
        &self,
        state: &SpecialState,
        picture: &Rc<Picture>,
        (shown, probe): (Option<usize>, Option<&Probe>),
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
            let texts = Texts::<SpecialMessages>::of(kit);
            let link = self.link.clone();
            let handler = move |s: &mut S, input: PlotInput, finger, tx: &mut Tx| {
                link.input(s, input, finger, &texts, tx);
            };
            surface = if state.kind().home().is_some() {
                plane(surface, handler, format!("{}/plot", state.key))
            } else {
                pointed_by(surface, handler)
            };
            if let Some(cursor) = self.cursor(state) {
                surface = surface.cursor(cursor);
            }
        }
        let inks = Inks::of(kit);
        let marks = Rc::clone(picture);
        let of_marks = inks.clone();
        let drawn = kept_figures(format!("{key}/marks"), picture.version(&inks), move || {
            marks.marks.iter().map(|m| m.figure(&of_marks)).collect()
        });
        let mut over = shown.map_or_else(Vec::new, |at| outline(picture, at, &inks, kit));
        over.extend(active_axis(state, picture, &inks, kit));
        over.extend(
            probe
                .zip(state.pointer.and_then(|at| picture.axes_at(at)))
                .map_or_else(Vec::new, |(p, axes)| marks_of(p, &axes, &inks, kit)),
        );
        if live && self.link.mover.is_some() {
            over.extend(moving(state, &inks, kit));
        }
        let captions = picture.captions.iter().enumerate();
        let captions = captions.map(|(i, c)| label(format!("{key}/label/{i}"), c, &inks, kit));
        clipped(surface, 0.0)
            .child(drawn)
            .children((!over.is_empty()).then(|| figures(format!("{key}/current"), over)))
            .children(captions.collect::<Vec<_>>())
            .children(magnifier(state, kit))
    }

    /// What a mouse does where it is: it holds a value, or would take one.
    fn cursor(&self, state: &SpecialState) -> Option<Cursor> {
        self.link.mover.as_ref()?;
        if state.carried.is_some() {
            return Some(Cursor::Grabbing);
        }
        state.graspable(state.pointer?).map(|_| Cursor::Grab)
    }

    fn table(&self, state: &SpecialState, kit: &Kit) -> El {
        let texts = Texts::<SpecialMessages>::of(kit);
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
fn column(
    state: &SpecialState,
    headers: &[String],
    texts: &Texts<SpecialMessages>,
    kit: &Kit,
) -> f32 {
    let (kind, words) = (state.kind(), state.look(texts).words);
    let cells = (0..kind.count().min(MEASURED)).flat_map(|at| kind.cells(at, &words));
    let widths = cells
        .chain(headers.iter().cloned())
        .map(|c| measure(kit, &effort::name(&c)).0);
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
    let texts = Texts::<SpecialMessages>::of(kit);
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
    let write = |ink| {
        let words = text(caption.words.clone()).font(caption.voice.font(kit));
        words.color(ink).single_line()
    };
    let words = match caption.under {
        Under::Page => write(color),
        Under::Marks => edged(color, inks.color(Paint::Ground), write),
        Under::Area(paint) => write(ink_on(kit, inks.color(paint))),
    };
    row()
        .key(key)
        .absolute(x, y)
        // Room for what rounding adds, so that no text is cut.
        .w(wide + 1.0)
        .h(high)
        .items_center()
        .justify_center()
        .child(words)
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

/// Where the value under way would be, or else the arrows beside the values that can be moved.
fn moving(state: &SpecialState, inks: &Inks, kit: &Kit) -> Vec<Figure> {
    let strong = measures(kit).shape.line_strong;
    let line = |points: Vec<[f32; 2]>, width: f32| {
        // A ground around it keeps it apart from what is below.
        [(3.0 * width, Paint::Ground), (width, Paint::Text)].map(|(width, paint)| {
            Figure::Line(
                points.clone(),
                width,
                StrokePattern::Solid,
                inks.color(paint),
            )
        })
    };
    if let Some(carried) = state.carried {
        let mark = carried.rail.mark_of(carried.to);
        let mark = match mark[0] == mark[1] {
            true => arc(mark[0], RING, [0.0, 1.0]),
            false => mark.to_vec(),
        };
        return line(mark, 1.5 * strong).into();
    }
    let rails = [false, true].map(|second| state.rail(second));
    let arrows = rails.iter().flatten().flat_map(|rail| {
        let drawn = arrows(rail.at(), rail.radius(), &rail.directions());
        drawn.into_iter().filter_map(|primitive| match primitive {
            Primitive::Segment { from, to, .. } => Some(vec![from, to]),
            _ => None,
        })
    });
    let arrows: Vec<[Figure; 2]> = arrows.map(|points| line(points, strong)).collect();
    // All grounds first, so that none covers another arrow.
    let (ground, over): (Vec<_>, Vec<_>) = arrows.into_iter().map(|[a, b]| (a, b)).unzip();
    ground.into_iter().chain(over).collect()
}

/// What a value on its way would be.
fn carried_card(
    state: &SpecialState,
    carried: &Carried,
    kit: &Kit,
    texts: &Texts<SpecialMessages>,
) -> El {
    let (rail, words) = (carried.rail, state.look(texts).words);
    let said = state.kind().moved(rail.part, carried.to, &words);
    let [a, b] = rail.mark_of(carried.to);
    let place = [f32::midpoint(a[0], b[0]), f32::midpoint(a[1], b[1])];
    let title = name(state, rail.item, texts);
    card(kit, &state.key, title, vec![(None, said)], |size| {
        readout_place(state, kit, place, size)
    })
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

/// The marks at a place that is no item: a line across the plot and a ring on each function.
fn marks_of(probe: &Probe, axes: &Axes, inks: &Inks, kit: &Kit) -> Vec<Figure> {
    let [_, top, _, high] = axes.rect;
    let shape = measures(kit).shape;
    let size = kit.ext::<ChartTokens>().marker_size;
    let line = vec![[probe.across, top], [probe.across, top + high]];
    let line = Figure::Line(
        line,
        shape.line,
        StrokePattern::Solid,
        inks.color(Paint::Axis),
    );
    let rings = probe.places.iter().flat_map(|&(at, series)| {
        let sign = |size, paint| Figure::Sign(at, size, MarkerShape::Circle, inks.color(paint));
        [
            sign(1.8 * size, Paint::Ground),
            sign(1.4 * size, Paint::Series(series)),
            sign(0.8 * size, Paint::Ground),
        ]
    });
    std::iter::once(line).chain(rings).collect()
}

/// What a chart says at the pointer between its items.
fn probed(state: &SpecialState, probe: Probe, kit: &Kit) -> El {
    let place = state.pointer.unwrap_or_default();
    let lines = probe.lines.into_iter().map(|l| (None, l)).collect();
    card(kit, &state.key, probe.title, lines, |size| {
        readout_place(state, kit, place, size)
    })
}

/// What is at the pointer, or else at the current item.
fn readout(
    state: &SpecialState,
    picture: &Picture,
    at: usize,
    kit: &Kit,
    texts: &Texts<SpecialMessages>,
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
        readout_place(state, kit, place, size)
    })
}

/// A chart without handlers, for the stories, whose host has no state.
#[cfg(feature = "stories")]
pub(super) fn picture(state: &SpecialState, kit: &Kit) -> El {
    SpecialChart::<SpecialState>::new(|s| s, |s| s).element(state, kit, false)
}

/// How wide a control of [`segments`] is that shows `names` and is as wide as they need.
fn segments_width(kit: &Kit, names: &[impl AsRef<str>]) -> f32 {
    let own = segments(kit).metrics.segmented;
    let own = own.unwrap_or_else(|| SegmentedMetrics::kit(kit));
    // The segments are as wide as the widest of them.
    let one = names.iter().map(|n| text_width(n.as_ref(), kit.ty.ui));
    let one = one.fold(0.0, f32::max).ceil() + 2.0 * own.padding_x;
    let count = names.len() as f32;
    one * count + own.gap * (count - 1.0).max(0.0) + 2.0 * own.inset
}
