//! [`DiagramView`]: Mermaid text of the host, drawn by Rune's renderer.

use std::borrow::Cow;
use std::rc::Rc;

use rune::{El, GrowthSpec, ScrollSpec, Tx, TxHandler, col, el, icon, row, text};
use rune_kit::mermaid::{Drawing, MermaidError, try_drawing};
use rune_kit::zoom_pan::{Canvas, ZoomPan};
use rune_kit::{Kit, MarkdownStyle, glyphs};

use super::pane::{self, MAX_SCALE, MIN_SCALE, Move};
use crate::model::base::effort::slow_layout;
use crate::model::base::{Loadable, ModelError};
use crate::view::messages::Messages;
use crate::view::patterns::{StatePanel, loadable};
use crate::view::tokens::{measures, text_roles};

/// The characters of one shown line of a text that cannot be drawn.
const LINE: usize = 100;

/// Limits of the text of a diagram (`RKA-056`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiagramLimits {
    /// The longest text, in bytes.
    pub diagram_bytes: usize,
}

impl Default for DiagramLimits {
    fn default() -> DiagramLimits {
        DiagramLimits {
            diagram_bytes: 262_144,
        }
    }
}

/// Why a text is shown instead of a drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DiagramProblem {
    /// The type of the diagram is unknown.
    Unsupported,
    /// More parts than Rune draws.
    TooManyItems,
    /// Nested deeper than Rune draws.
    TooDeep,
    /// Too complex for Rune's layout.
    TooComplex,
    /// Nothing in the text reads as a part of a diagram.
    Nothing,
    /// The renderer failed, or on the web is not there yet.
    Unavailable,
}

impl DiagramProblem {
    fn of(error: &MermaidError) -> DiagramProblem {
        match error {
            MermaidError::UnsupportedDiagram { .. } => DiagramProblem::Unsupported,
            MermaidError::ItemLimitExceeded { .. } => DiagramProblem::TooManyItems,
            MermaidError::DepthLimitExceeded { .. } => DiagramProblem::TooDeep,
            MermaidError::LayoutLimitExceeded { .. } => DiagramProblem::TooComplex,
            MermaidError::Empty | MermaidError::NoItems { .. } => DiagramProblem::Nothing,
            _ => DiagramProblem::Unavailable,
        }
    }

    fn message(self, messages: &Messages) -> &str {
        match self {
            DiagramProblem::Unsupported => &messages.diagram_unsupported,
            DiagramProblem::TooManyItems => &messages.diagram_too_many,
            DiagramProblem::TooDeep => &messages.diagram_too_deep,
            DiagramProblem::TooComplex => &messages.diagram_too_complex,
            DiagramProblem::Nothing => &messages.diagram_nothing,
            DiagramProblem::Unavailable => &messages.diagram_unavailable,
        }
    }
}

/// What a [`DiagramView`] shows and how it is looked at. The host owns it.
#[derive(Debug)]
pub struct DiagramState {
    key: String,
    zoom: ZoomPan,
    source: String,
    lines: Rc<[String]>,
    title: Option<String>,
    description: Option<String>,
    problem: Option<DiagramProblem>,
    size: Option<[f32; 2]>,
}

/// The drawing of `source` in the colors and fonts of `kit`.
fn draw(source: &str, kit: &Kit) -> Result<Drawing, MermaidError> {
    let style = MarkdownStyle::from_kit(kit);
    try_drawing(source, &style, measures(kit).size.content)
}

/// The lines of `source`, long ones cut at characters into several.
fn lines_of(source: &str) -> Rc<[String]> {
    let mut lines = Vec::new();
    for line in source.lines() {
        let mut rest = line;
        while let Some((cut, _)) = rest.char_indices().nth(LINE) {
            lines.push(rest[..cut].to_owned());
            rest = &rest[cut..];
        }
        lines.push(rest.to_owned());
    }
    lines.into()
}

impl DiagramState {
    /// A state without text; `key` is unique in the window.
    pub fn new(key: impl Into<String>) -> DiagramState {
        DiagramState {
            key: key.into(),
            zoom: ZoomPan::new(),
            source: String::new(),
            lines: Rc::from([]),
            title: None,
            description: None,
            problem: None,
            size: None,
        }
    }

    /// Shows another text. Above the limit nothing changes. The view stays where it was if the
    /// new drawing has the same size, and fits otherwise.
    pub fn set_source(
        &mut self,
        source: impl Into<String>,
        limits: &DiagramLimits,
    ) -> Result<(), ModelError> {
        let source = source.into();
        if source.len() > limits.diagram_bytes {
            return Err(ModelError::LimitExceeded {
                limit: "diagram_bytes",
            });
        }
        // The labels are laid out like paragraphs, and each ends with its line.
        if source.lines().any(slow_layout) {
            return Err(ModelError::LimitExceeded {
                limit: "paragraph_effort",
            });
        }
        // Colors do not change a size, so the neutral Kit tells whether the view can stay.
        let (size, problem) = if source.trim().is_empty() {
            (None, None)
        } else {
            match draw(&source, &Kit::neutral(false)) {
                Ok(drawing) => (Some(drawing.size), None),
                Err(error) => (None, Some(DiagramProblem::of(&error))),
            }
        };
        if size != self.size {
            self.zoom = ZoomPan::new();
        }
        (self.size, self.problem) = (size, problem);
        self.lines = lines_of(&source);
        self.source = source;
        Ok(())
    }

    /// The title that names the drawing.
    pub fn set_title(&mut self, title: impl Into<String>) {
        self.title = Some(title.into());
    }

    /// What the drawing says, for those who do not see it.
    pub fn set_description(&mut self, description: impl Into<String>) {
        self.description = Some(description.into());
    }

    /// The text, unchanged.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Why the text cannot be drawn, if it cannot.
    pub fn problem(&self) -> Option<DiagramProblem> {
        self.problem
    }

    /// The scale of the view; 1 is the natural size.
    pub fn scale(&self) -> f32 {
        self.zoom.scale()
    }

    fn alternative(&self) -> String {
        match &self.description {
            Some(description) => format!("{description}\n{}", self.source.trim()),
            None => self.source.trim().to_owned(),
        }
    }
}

/// How the view reaches its state in the state of the host.
type Get<S> = Rc<dyn Fn(&S) -> &DiagramState>;
type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut DiagramState>;

/// Draws the Mermaid text of a [`DiagramState`] with buttons to zoom.
#[must_use = "build gives the element"]
pub struct DiagramView<S> {
    label: Option<String>,
    get: Get<S>,
    get_mut: GetMut<S>,
    data: Loadable<()>,
}

/// `lens` with the signature that Rune's pane asks for.
fn zoom_of<S: 'static>(get_mut: GetMut<S>) -> impl for<'a> Fn(&'a mut S) -> &'a mut ZoomPan {
    move |s| &mut get_mut(s).zoom
}

impl<S: 'static> DiagramView<S> {
    /// A view named `label` of the state that `get` and `get_mut` reach.
    pub fn new(
        label: impl Into<String>,
        get: impl Fn(&S) -> &DiagramState + 'static,
        get_mut: impl Fn(&mut S) -> &mut DiagramState + 'static,
    ) -> DiagramView<S> {
        DiagramView {
            label: Some(label.into()),
            get: Rc::new(get),
            get_mut: Rc::new(get_mut),
            data: Loadable::Ready(()),
        }
    }

    /// Whether the text is there; the view shows the preset for anything but `Ready`.
    pub fn data(mut self, data: Loadable<()>) -> Self {
        self.data = data;
        self
    }

    /// The element. It grows with its parent and keeps a least height.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let state = (self.get)(s);
        let label = self.label.unwrap_or_default();
        let place = format!("{}/state", state.key);
        let body = if !matches!(self.data, Loadable::Ready(())) {
            loadable(place, &self.data, kit, |()| col())
        } else if state.source.trim().is_empty() {
            StatePanel::empty(place).build(kit)
        } else {
            match draw(&state.source, kit) {
                Ok(drawing) => drawn(state, drawing, &label, &self.get_mut, kit),
                Err(error) => {
                    let text = source::<S>(state, kit);
                    unread(state, DiagramProblem::of(&error), kit).child(text)
                }
            }
        };
        frame(&state.key, label, kit).child(body)
    }
}

fn frame(key: &str, label: String, kit: &Kit) -> El {
    col()
        .key(key.to_owned())
        .role("group")
        .label(label)
        .grow(1.0)
        .min_h(pane::least_height(kit))
        .self_stretch()
        .gap(measures(kit).space.related)
        .fill(kit.c.bg_base)
}

fn figure(state: &DiagramState, drawing: Drawing, kit: &Kit) -> El {
    let messages = kit.ext::<Messages>();
    let name = state.title.clone();
    drawing
        .el
        .label(name.unwrap_or_else(|| messages.diagram_label.clone()))
        .description(state.alternative())
}

/// The buttons and the pane with the drawing.
fn drawn<S: 'static>(
    state: &DiagramState,
    drawing: Drawing,
    label: &str,
    get_mut: &GetMut<S>,
    kit: &Kit,
) -> El {
    let key = format!("{}/pane", state.key);
    let press = |step: Move| {
        let get_mut = Rc::clone(get_mut);
        TxHandler::new(move |s: &mut S, tx: &mut Tx| pane::apply(&mut get_mut(s).zoom, step, tx))
    };
    let (size, surface) = (drawing.size, drawing.surface);
    let view = Canvas::new(
        zoom_of(Rc::clone(get_mut)),
        size,
        figure(state, drawing, kit),
    )
    .key(key.clone())
    .label(label.to_owned())
    .padding(measures(kit).space.group)
    .min_scale(MIN_SCALE)
    .max_scale(MAX_SCALE)
    .build(&state.zoom, pane::viewport(&key, kit));
    // The scale is read after the pane has measured.
    let bar = pane::toolbar(&state.key, state.zoom.scale(), kit, &press);
    let (get_mut, by) = (Rc::clone(get_mut), pane::pan_step(kit));
    let view = view.fill(surface).on_key(move |s: &mut S, event, tx| {
        let Some(step) = pane::step_of(event, by, false) else {
            return false;
        };
        pane::apply(&mut get_mut(s).zoom, step, tx);
        true
    });
    col()
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .gap(measures(kit).space.related)
        .child(bar)
        .child(view)
}

/// The reason why a diagram cannot be drawn, with room for its text below.
fn unread(state: &DiagramState, problem: DiagramProblem, kit: &Kit) -> El {
    let messages = kit.ext::<Messages>();
    let layout = measures(kit);
    let reason = row()
        .key(format!("{}/problem", state.key))
        .role("alert")
        .label(problem.message(&messages).to_owned())
        .gap(layout.space.related)
        .items_center()
        .child(icon(&glyphs::WARNING, layout.icon.regular).color(kit.c.warning.icon))
        .child(
            text(problem.message(&messages).to_owned())
                .font(kit.ty.body)
                .color(kit.c.text_base),
        );
    col()
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .gap(layout.space.related)
        .child(reason)
}

/// The text, of which only the lines in view are built.
fn source<S: 'static>(state: &DiagramState, kit: &Kit) -> El {
    let messages = kit.ext::<Messages>();
    let layout = measures(kit);
    let style = text_roles(kit);
    let (font, color) = (style.style(style.code), kit.c.text_base);
    let height = layout.icon.regular + layout.space.control;
    let lines = Rc::clone(&state.lines);
    let key = state.key.clone();
    let rows = col()
        .key(format!("{key}/lines"))
        .growth(GrowthSpec::default())
        .virtual_rows(
            lines.len(),
            height,
            move |_: &S, at| Cow::Owned(format!("{key}/line/{at}")),
            move |_: &S, at| {
                let line = lines.get(at).cloned().unwrap_or_default();
                el().h(height).child(text(line).font(font).color(color))
            },
        );
    col()
        .key(format!("{}/source", state.key))
        .role("group")
        .label(messages.diagram_source.clone())
        .description(state.source.clone())
        .focusable(true)
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .padding(layout.space.panel)
        .fill(kit.c.layer_01)
        .radius(layout.shape.panel)
        .scroll(ScrollSpec::default())
        .child(rows)
}

/// A drawing without a pane and without handlers, for the stories.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_diagram(state: &DiagramState, kit: &Kit) -> El {
    let press = |_: Move| TxHandler::any(|_| {});
    let shown = match draw(&state.source, kit) {
        Ok(drawing) => figure(state, drawing, kit),
        Err(error) => unread(state, DiagramProblem::of(&error), kit),
    };
    col()
        .gap(measures(kit).space.related)
        .items_start()
        .child(pane::toolbar(&state.key, 1.0, kit, &press))
        .child(shown)
}

#[cfg(test)]
mod tests {
    use super::{DiagramLimits, DiagramProblem, DiagramState, LINE, lines_of};
    use crate::model::base::ModelError;

    fn set(state: &mut DiagramState, source: &str) {
        state.set_source(source, &DiagramLimits::default()).unwrap();
    }

    #[test]
    fn dgm011_text_over_the_limit_changes_nothing() {
        let mut state = DiagramState::new("d");
        set(&mut state, "flowchart LR\n a-->b");
        let limits = DiagramLimits { diagram_bytes: 8 };
        let error = state.set_source("flowchart LR\n a-->c", &limits);
        let limit = "diagram_bytes";
        assert_eq!(error, Err(ModelError::LimitExceeded { limit }));
        assert_eq!(state.source(), "flowchart LR\n a-->b");
    }

    #[test]
    fn dgm011_a_label_cannot_stop_the_application() {
        let mut state = DiagramState::new("d");
        set(&mut state, "flowchart LR\n a-->b");
        let limits = DiagramLimits::default();
        let label = |text: &str| format!("flowchart LR\n a[\"{text}\"]-->b");
        let error = state.set_source(label(&"<-".repeat(60_000)), &limits);
        let limit = "paragraph_effort";
        assert_eq!(error, Err(ModelError::LimitExceeded { limit }));
        assert_eq!(state.source(), "flowchart LR\n a-->b");
        // Many lines with ordinary labels are no effort, however long the text is.
        let lines = "%% a -> b, see the plan (part 2)\n".repeat(7_000);
        set(&mut state, &format!("flowchart LR\n{lines} a-->b"));
        assert_eq!(state.problem(), None);
        set(&mut state, &label(&"word ".repeat(1_000)));
    }

    #[test]
    fn dgm012_each_refusal_of_rune_has_its_reason() {
        let mut state = DiagramState::new("d");
        let deep = format!("flowchart TD\n{}a-->b", "subgraph s\n".repeat(20));
        let many: String = (0..500).map(|i| format!("n{i}-->n{}\n", i + 1)).collect();
        for (source, want) in [
            ("kanban\n todo", DiagramProblem::Unsupported),
            ("flowchart TD\n ???", DiagramProblem::Nothing),
            (deep.as_str(), DiagramProblem::TooDeep),
            (
                &format!("flowchart TD\n{many}"),
                DiagramProblem::TooManyItems,
            ),
        ] {
            set(&mut state, source);
            assert_eq!(state.problem(), Some(want));
        }
        set(&mut state, "  ");
        assert_eq!(state.problem(), None);
    }

    #[test]
    fn dgm012_long_lines_are_cut_between_characters() {
        let long = "é".repeat(LINE + 1);
        let lines = lines_of(&format!("a\n{long}\n"));
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[1..].concat(), long);
    }
}
