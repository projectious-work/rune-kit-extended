//! The element that shows a plot (`surface`).

use std::rc::Rc;

use rune::{El, Tx, canvas, col, el, memo, row, text};
use rune_kit::Kit;

use super::input::{Fingers, wire};
use super::labels::{Edge, Label, Numbers, place};
use super::paint::{Paints, shape};
use crate::model::plot::{AXIS, Axis, PaintRole, PlotInput, PlotState, Primitive};
use crate::view::tokens::ChartTokens;
use crate::view::tokens::{caption, measures};

type Format = Rc<dyn Fn(f64, f64, Axis) -> String>;
/// It also gets the value of the label before.
type FormatX = Rc<dyn Fn(f64, f64, Axis, Option<f64>) -> String>;
type Wire = Box<dyn FnOnce(El, Option<String>, Fingers) -> El>;

/// The step to which the room of the y labels is rounded up, so that the plot does not shake while
/// the numbers change.
const ROOM_STEP: f32 = 8.0;
/// The least width and height of a plot with labels beside it.
const LEAST_PLOT: f32 = 40.0;
/// The share of the width that the plot keeps, so that the y labels take at most a third.
const LEAST_SHARE: f32 = 2.0 / 3.0;
/// The room of the labels grows this much faster than the plot: it takes what the plot does not
/// need, up to its size, and the plot takes the rest.
const ROOM_FIRST: f32 = 1_000_000.0;

/// Where the tick labels of a [`PlotSurface`] stand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LabelPlace {
    /// Left of and below the plot, in room of their own, so that no label covers data. A surface
    /// too small for that room and a plot of 40 by 40 points shows no labels.
    #[default]
    Beside,
    /// Along the edges inside the plot, over the data.
    Inside,
}

/// The labels of both axes and the room beside the plot that they take.
struct Ticked {
    x: Vec<Label>,
    y: Vec<Label>,
    /// The width of the widest y label.
    #[cfg(feature = "charts-core")]
    widest: f32,
    /// The room left of the plot that the y labels take.
    left: f32,
    line: f32,
}

/// The room right of a plot with labels beside it, for the half of the last x label that reaches
/// beyond its tick.
pub(crate) fn right_room(kit: &Kit) -> f32 {
    measures(kit).space.group
}

/// The room above such a plot, for the upper half of a y label at its top.
pub(crate) fn top_room(kit: &Kit) -> f32 {
    (rune::text::measure("0", &[], caption(kit), None).1 / 2.0).ceil()
}

/// The marks at the ticks of these labels, from the axis outward.
fn tick_marks(
    labels: &[Label],
    ticks: &[(f32, f64)],
    length: f32,
    ends: impl Fn(f32) -> [[f32; 2]; 2],
) -> Vec<Primitive> {
    let at = labels.iter().filter_map(|l| ticks.get(l.tick)).map(|t| t.0);
    // The middle of a category that is cut can lie outside.
    at.filter(|at| (0.0..=length).contains(at))
        .map(|at| {
            let [from, to] = ends(at);
            Primitive::Segment {
                from,
                to,
                width: AXIS,
                role: PaintRole::Axis,
            }
        })
        .collect()
}

/// Draws the scene and overlay of a plot and passes its input on.
///
/// The plot learns its size from the input, so without [`PlotSurface::on_input`] it stays empty.
///
/// ```
/// use rune_kit_extended::model::plot::{Axis, PlotState, Viewport, Window};
/// use rune_kit_extended::rune::{Cx, El};
/// use rune_kit_extended::rune_kit::Kit;
/// use rune_kit_extended::view::render::PlotSurface;
///
/// struct App {
///     plot: PlotState,
/// }
///
/// fn view(app: &App, _: &mut Cx<App>) -> El {
///     PlotSurface::new("sales", "Sales per day", &app.plot)
///         .on_input(|app: &mut App, input, _| {
///             // An event here is a new viewport or a proposed move.
///             let _event = app.plot.apply(input);
///         })
///         .build(&Kit::neutral(false))
/// }
/// # let window = Window::new(0.0, 1.0).map(|w| Viewport { x: w, y: w });
/// # let app = window.map(|v| App { plot: PlotState::new(Axis::Linear, Axis::Linear, v) });
/// # let mut rt = app.map(|a| {
/// #     rune_kit_extended::rune::Runtime::new(a, view, (100.0, 100.0), rune_kit_extended::rune::Env::new(false, 1.0))
/// # });
/// ```
#[must_use = "build gives the element that shows the plot"]
pub struct PlotSurface<'a> {
    key: String,
    name: String,
    plot: &'a PlotState,
    wire: Option<Wire>,
    format: Option<Format>,
    place: LabelPlace,
    /// The element whose focus lets the wheel reach the plot; `None` for always.
    wheel_within: Option<String>,
    /// How the labels of the x axis are written, if not like those of both.
    x_format: Option<FormatX>,
    /// Rectangles in colors of their own, drawn above the overlay and below the marks.
    #[cfg(feature = "charts-statistical")]
    fills: Vec<([f32; 4], rune::Color)>,
    /// Drawn above the overlay.
    marks: Vec<Primitive>,
    /// The least room of the y labels, so that surfaces above each other line up.
    least_left: f32,
}

impl<'a> PlotSurface<'a> {
    /// The surface of `plot` under the element key `key`, named `name` to assistive technology.
    pub fn new(
        key: impl Into<String>,
        name: impl Into<String>,
        plot: &'a PlotState,
    ) -> PlotSurface<'a> {
        PlotSurface {
            key: key.into(),
            name: name.into(),
            plot,
            wire: None,
            format: None,
            place: LabelPlace::default(),
            wheel_within: None,
            x_format: None,
            #[cfg(feature = "charts-statistical")]
            fills: Vec::new(),
            marks: Vec::new(),
            least_left: 0.0,
        }
    }

    /// Passes each input to `f`, which calls [`PlotState::apply`].
    pub fn on_input<S: 'static>(
        mut self,
        f: impl Fn(&mut S, PlotInput, &mut Tx) + 'static,
    ) -> PlotSurface<'a> {
        self.wire = Some(Box::new(move |root, within, fingers| {
            wire(root, f, within, fingers)
        }));
        self
    }

    /// Passes the wheel on only while the focus is inside the element with this key, or while a
    /// modifier key is held; otherwise the page around the plot scrolls. Without this the wheel
    /// always belongs to the plot.
    #[cfg(feature = "charts-core")]
    pub(crate) fn wheel_within(mut self, key: impl Into<String>) -> PlotSurface<'a> {
        self.wheel_within = Some(key.into());
        self
    }

    /// Writes the tick labels of the x axis with `f`, for an axis that needs other texts than
    /// the y axis. It also gets the value of the label before, if there is one.
    #[cfg(feature = "charts-core")]
    pub(crate) fn x_tick_format(
        mut self,
        f: impl Fn(f64, f64, Axis, Option<f64>) -> String + 'static,
    ) -> PlotSurface<'a> {
        self.x_format = Some(Rc::new(f));
        self
    }

    /// Fills these rectangles, in points of the plot area, with colors from the tokens, above the
    /// overlay and below the marks: a color scale needs more colors than there are roles.
    #[cfg(feature = "charts-statistical")]
    pub(crate) fn fills(mut self, fills: Vec<([f32; 4], rune::Color)>) -> PlotSurface<'a> {
        self.fills = fills;
        self
    }

    /// Draws these shapes, in points of the plot area, above the overlay.
    #[cfg(feature = "charts-core")]
    pub(crate) fn marks(mut self, marks: Vec<Primitive>) -> PlotSurface<'a> {
        self.marks = marks;
        self
    }

    /// The width of the widest y label.
    #[cfg(feature = "charts-core")]
    pub(crate) fn y_label_width(&self, kit: &Kit) -> f32 {
        self.ticked(kit).widest
    }

    /// Gives the y labels at least the room of a label this wide, so that the plot areas of
    /// surfaces above each other start at the same place.
    #[cfg(feature = "charts-core")]
    pub(crate) fn y_room(mut self, widest: f32) -> PlotSurface<'a> {
        self.least_left = widest;
        self
    }

    /// Writes tick labels with `f`, which gets the value, the tick step and the axis kind, and
    /// must return one line of text.
    pub fn tick_format(
        mut self,
        f: impl Fn(f64, f64, Axis) -> String + 'static,
    ) -> PlotSurface<'a> {
        self.format = Some(Rc::new(f));
        self
    }

    /// Where the tick labels stand; beside the plot unless said otherwise. The positions of the
    /// inputs are relative to the plot area, without the room of the labels.
    pub fn labels(mut self, place: LabelPlace) -> PlotSurface<'a> {
        self.place = place;
        self
    }

    /// The element, which takes the size its parent gives it.
    pub fn build(mut self, kit: &Kit) -> El {
        let paints = Paints::of(kit);
        let ticked = self.ticked(kit);
        let area = self.area(paints);
        let name = std::mem::take(&mut self.name);
        let root = col()
            .key(self.key.clone())
            .grow(1.0)
            .self_stretch()
            .min_w(0.0)
            .min_h(0.0)
            .clip_rounded(0.0)
            .role("img")
            .label(name);
        match self.place {
            LabelPlace::Inside => root.child(self.inside(kit, area, ticked)),
            LabelPlace::Beside => root.children(self.beside(kit, area, ticked)),
        }
    }

    /// The plot area: the two drawings and, where the input is wanted, its wiring.
    fn area(&mut self, paints: Paints) -> El {
        let root = el()
            .key(format!("{}/area", self.key))
            .grow(1.0)
            .flex_basis(LEAST_PLOT)
            .self_stretch()
            .min_w(0.0)
            .min_h(0.0)
            // The surface is the one image; its parts say nothing of their own.
            .a11y_hidden()
            .children(vec![self.base(paints), self.overlay(&paints)]);
        let mut root = root;
        #[cfg(feature = "charts-statistical")]
        if !self.fills.is_empty() {
            let drawn = canvas(super::paint::filled(&self.fills));
            root = root.child(layer(drawn, format!("{}/fills", self.key)));
        }
        if !self.marks.is_empty() {
            let drawn = canvas(shape(&self.marks, self.plot.scene().anchors(), &paints));
            root = root.child(layer(drawn, format!("{}/marks", self.key)));
        }
        match self.wire.take() {
            Some(wire) => {
                let within = self.wheel_within.take();
                let bands = self.plot.axes().1 == Axis::Band;
                let fingers = Fingers {
                    zoom: true,
                    both_ways: bands,
                    hold: true,
                    // Up and down does nothing on a chart, so it is for the page.
                    page: !bands || within.is_some(),
                };
                wire(root, within, fingers)
            }
            None => root,
        }
    }

    fn inside(&self, kit: &Kit, area: El, ticked: Ticked) -> El {
        let x = ticked.x.into_iter().map(|l| self.inner(kit, "x-tick", l));
        let y = ticked.y.into_iter().map(|l| self.inner(kit, "y-tick", l));
        row().grow(1.0).self_stretch().min_h(0.0).child(
            area.clip_rounded(0.0)
                .children(x.chain(y).collect::<Vec<_>>()),
        )
    }

    /// The row of the y labels and the plot, and below it the row of the x labels. Both rows share
    /// their width alike, so that the x labels stand under their ticks.
    fn beside(&self, kit: &Kit, area: El, ticked: Ticked) -> Vec<El> {
        let (width, height) = self.plot.scene().size();
        let space = measures(kit).space;
        // From an axis to its labels, alike on both; a mark takes the first part of it.
        let (apart, mark) = (space.related, space.control);
        // A plot of the least size has given up its room for the labels, or nearly.
        let shown = width > LEAST_PLOT + 0.5 && height > LEAST_PLOT + 0.5;
        let left = ticked.left;
        let bottom = ticked.line + apart;
        let room = |most: f32| {
            el().flex_basis(0.0)
                .grow(ROOM_FIRST)
                .min_w(0.0)
                .max_w(most)
                .self_stretch()
        };
        let right = right_room(kit);
        let paints = Paints::of(kit);
        let drawn = |marks: Vec<Primitive>, name: &str| {
            layer(
                canvas(shape(&marks, None, &paints)),
                format!("{}/{name}", self.key),
            )
        };
        let mut y_labels = Vec::new();
        let mut x_labels = Vec::new();
        if shown {
            let scene = self.plot.scene();
            let lowest = height + bottom - ticked.line;
            let marks = tick_marks(&ticked.y, scene.y_ticks(), height, |y| {
                [[left - mark, y], [left, y]]
            });
            y_labels = ticked
                .y
                .into_iter()
                .map(|l| {
                    let top = l.at[1].min(lowest).max(-top_room(kit));
                    self.text(kit, "y-tick", &l)
                        .pin(None, Some(top), Some(apart), None)
                })
                .collect();
            if !marks.is_empty() {
                y_labels.push(drawn(marks, "y-marks"));
            }
            let marks = tick_marks(&ticked.x, scene.x_ticks(), width, |x| [[x, 0.0], [x, mark]]);
            x_labels = ticked
                .x
                .iter()
                .map(|l| self.text(kit, "x-tick", l).absolute(l.at[0], apart))
                .collect();
            if !marks.is_empty() {
                x_labels.push(drawn(marks, "x-marks"));
            }
        }
        let upper = row()
            .grow(1.0)
            .flex_basis(LEAST_PLOT)
            .self_stretch()
            .min_h(0.0)
            .child(room(left).children(y_labels))
            .child(area.min_w_frac(LEAST_SHARE).clip_rounded(0.0))
            .child(room(right));
        let below = el()
            .grow(1.0)
            .flex_basis(LEAST_PLOT)
            .min_w_frac(LEAST_SHARE)
            .self_stretch()
            .children(x_labels);
        let lower = row()
            .flex_basis(0.0)
            .grow(ROOM_FIRST)
            .min_h(0.0)
            .max_h(bottom)
            .self_stretch()
            .child(room(left))
            .child(below)
            .child(room(right));
        let above = el()
            .flex_basis(0.0)
            .grow(ROOM_FIRST)
            .min_h(0.0)
            .max_h(top_room(kit));
        vec![above, upper, lower]
    }

    /// The scene, drawn again only when its primitives or the colors differ.
    fn base(&self, paints: Paints) -> El {
        let key = format!("{}/base", self.key);
        let scene = self.plot.scene();
        let version = (scene.fingerprint(), paints.bits());
        let primitives = scene.shared_primitives();
        let anchors = scene.anchors();
        memo(key.clone(), version, move || {
            layer(canvas(shape(&primitives, anchors, &paints)), key)
        })
    }

    fn overlay(&self, paints: &Paints) -> El {
        let drawn = canvas(shape(self.plot.overlay(), None, paints));
        layer(drawn, format!("{}/overlay", self.key))
    }

    /// The labels that fit along each axis, with their positions relative to the plot area as
    /// they stand inside it.
    fn ticked(&self, kit: &Kit) -> Ticked {
        let scene = self.plot.scene();
        let style = caption(kit);
        let (x_axis, y_axis) = self.plot.axes();
        let (x_step, y_step) = scene.steps();
        let numbers = Numbers::of(kit);
        let places = numbers.places();
        let format = |value, step, axis, before| match &self.format {
            Some(f) => f(value, step, axis),
            None => numbers.axis(value, step, axis, before),
        };
        let measure = |s: &str| rune::text::measure(s, &[], style, None);
        // One line of this style is as high whatever it says.
        let line = measure("0").1;
        let space = measures(kit).space;
        let y = place(
            scene.y_ticks().iter().copied(),
            |value, before| format(value, y_step, y_axis, before),
            Edge::Left { line },
            measure,
            space.control,
        );
        let widest = y.iter().map(|l| measure(&l.text).0).fold(0.0, f32::max);
        let left = match y.is_empty() && self.least_left <= 0.0 {
            true => 0.0,
            false => ((widest.max(self.least_left) + space.related) / ROOM_STEP).ceil() * ROOM_STEP,
        };
        let within = match self.place {
            // They stand below the y labels, so they may reach below those too.
            LabelPlace::Beside => [-left, scene.size().0 + right_room(kit)],
            LabelPlace::Inside => [f32::NEG_INFINITY, f32::INFINITY],
        };
        let x = place(
            scene.x_ticks().iter().copied(),
            |value, before| match &self.x_format {
                Some(f) => f(value, x_step, x_axis, before),
                None => match &self.format {
                    Some(f) => f(value, x_step, x_axis),
                    None => places.axis(value, x_step, x_axis, before),
                },
            },
            Edge::Bottom {
                height: scene.size().1,
                within,
                slack: space.control,
            },
            measure,
            space.control,
        );
        Ticked {
            x,
            y,
            #[cfg(feature = "charts-core")]
            widest,
            left,
            line,
        }
    }

    /// The text of a label, without a place.
    fn text(&self, kit: &Kit, name: &str, label: &Label) -> El {
        text(label.text.clone())
            .key(format!("{}/{name}-{}", self.key, label.tick))
            .font(caption(kit))
            .color(kit.ext::<ChartTokens>().label)
            .single_line()
            .a11y_hidden()
    }

    fn inner(&self, kit: &Kit, name: &str, label: Label) -> El {
        self.text(kit, name, &label)
            .absolute(label.at[0], label.at[1])
    }
}

/// A canvas over the whole plot area that assistive technology does not see.
fn layer(canvas: El, key: String) -> El {
    canvas
        .key(key)
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .a11y_hidden()
}
