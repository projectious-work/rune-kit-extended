//! The element that shows a plot (`surface`).

use std::rc::Rc;

use rune::{El, Tx, canvas, el, memo, text};
use rune_kit::Kit;

use super::input::wire;
use super::labels::{Edge, Label, default_text, place};
use super::paint::{Paints, shape};
use crate::model::plot::{Axis, PlotInput, PlotState};

type Format = Rc<dyn Fn(f64, f64, Axis) -> String>;
type Wire = Box<dyn FnOnce(El) -> El>;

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
        }
    }

    /// Passes each input to `f`, which calls [`PlotState::apply`].
    pub fn on_input<S: 'static>(
        mut self,
        f: impl Fn(&mut S, PlotInput, &mut Tx) + 'static,
    ) -> PlotSurface<'a> {
        self.wire = Some(Box::new(move |root| wire(root, f)));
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

    /// The element, which takes the size its parent gives it.
    pub fn build(self, kit: &Kit) -> El {
        let paints = Paints::of(kit);
        let mut children = vec![self.base(paints), self.overlay(&paints)];
        children.extend(self.labels(kit));
        let root = el()
            .key(self.key)
            .grow(1.0)
            .self_stretch()
            .min_w(0.0)
            .min_h(0.0)
            .clip_rounded(0.0)
            .role("img")
            .label(self.name)
            .children(children);
        match self.wire {
            Some(wire) => wire(root),
            None => root,
        }
    }

    /// The scene, drawn again only when its primitives or the colors differ.
    fn base(&self, paints: Paints) -> El {
        let key = format!("{}/base", self.key);
        let scene = self.plot.scene();
        let version = (scene.fingerprint(), paints.bits());
        let primitives = scene.shared_primitives();
        memo(key.clone(), version, move || {
            layer(canvas(shape(&primitives, &paints)), key)
        })
    }

    fn overlay(&self, paints: &Paints) -> El {
        let drawn = canvas(shape(self.plot.overlay(), paints));
        layer(drawn, format!("{}/overlay", self.key))
    }

    fn labels(&self, kit: &Kit) -> Vec<El> {
        let scene = self.plot.scene();
        let style = kit.ty.small;
        let (x_axis, y_axis) = self.plot.axes();
        let (x_step, y_step) = scene.steps();
        let format = |value, step, axis| match &self.format {
            Some(f) => f(value, step, axis),
            None => default_text(value, step, axis),
        };
        let measure = |s: &str| rune::text::measure(s, &[], style, None);
        let x = place(
            scene.x_ticks().iter().copied(),
            |value| format(value, x_step, x_axis),
            Edge::Bottom {
                width: scene.size().0,
                height: scene.size().1,
            },
            measure,
        );
        let y = place(
            scene.y_ticks().iter().copied(),
            |value| format(value, y_step, y_axis),
            // One line of this style is as high whatever it says.
            Edge::Left {
                line: measure("0").1,
                height: scene.size().1,
            },
            measure,
        );
        let element = |name: &'static str| {
            let key = &self.key;
            move |label: Label| {
                text(label.text)
                    .key(format!("{key}/{name}-{}", label.tick))
                    .font(style)
                    .color(kit.c.text_muted)
                    .single_line()
                    .absolute(label.at[0], label.at[1])
                    .a11y_hidden()
            }
        };
        let x = x.into_iter().map(element("x-tick"));
        x.chain(y.into_iter().map(element("y-tick"))).collect()
    }
}

/// A canvas over the whole surface that assistive technology does not see.
fn layer(canvas: El, key: String) -> El {
    canvas
        .key(key)
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .a11y_hidden()
}
