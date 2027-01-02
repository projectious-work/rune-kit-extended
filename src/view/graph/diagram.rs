//! [`DiagramView`]: Mermaid text of the host, drawn by Rune's renderer.

mod aid;

use crate::view::tokens::Readable;
use std::borrow::Cow;
use std::cell::Cell;
use std::rc::Rc;

use rune::{El, GrowthSpec, ScrollSpec, Tx, col, el, icon, row, text};
use rune_kit::mermaid::{Drawing, MermaidError, try_drawing};
use rune_kit::{Kit, MarkdownStyle, glyphs};

use super::look::{Look, begins};
use super::pane::{self, Move};
use crate::model::base::effort::Sum;
use crate::model::base::{Loadable, ModelError};
use crate::view::messages::Messages;
use crate::view::patterns::{Act, Fold, StatePanel, loadable};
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
    /// The renderer failed, or in a browser has not drawn the text yet; see [`DiagramView`].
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
    look: Look,
    /// The size of the drawing before and how it was looked at, until the new size is known.
    before: Option<([f32; 2], Look)>,
    source: String,
    lines: Rc<[String]>,
    pub(super) title: Option<String>,
    description: Option<String>,
    // In a browser both are known only after the text was set.
    problem: Cell<Option<DiagramProblem>>,
    /// Whether where the drawing begins is still asked for.
    unsure: Cell<bool>,
    size: Cell<Option<[f32; 2]>>,
    /// The line of buttons above the pane.
    tools: Fold,
}

/// The drawing of `source` in the colors and fonts of `kit`.
fn draw(source: &str, kit: &Kit) -> Result<Drawing, MermaidError> {
    let style = MarkdownStyle::from_kit(kit);
    try_drawing(source, &style, measures(kit).size.content)
}

/// Where the drawing of `source`, which has this size, begins, and whether that is sure. Rune draws what
/// runs across from top to bottom where it is too wide; with all the room it does not. In a browser that
/// second drawing comes later.
fn beginning(source: &str, size: [f32; 2]) -> ([f32; 2], bool) {
    let sure = Cell::new(true);
    let begins = begins(source, || {
        let style = MarkdownStyle::from_kit(&Kit::neutral(false));
        match try_drawing(source, &style, f32::MAX) {
            Ok(across) => across.size != size,
            Err(error) => {
                sure.set(DiagramProblem::of(&error) != DiagramProblem::Unavailable);
                true
            }
        }
    });
    (begins, sure.get())
}

/// The size of the drawing of `source`. Colors do not change it, so the neutral Kit tells it.
fn size_of(source: &str) -> Result<[f32; 2], DiagramProblem> {
    match draw(source, &Kit::neutral(false)) {
        Ok(drawing) => Ok(drawing.size),
        Err(error) => Err(DiagramProblem::of(&error)),
    }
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
            look: Look::default(),
            before: None,
            source: String::new(),
            lines: Rc::from([]),
            title: None,
            description: None,
            problem: Cell::new(None),
            unsure: Cell::new(false),
            size: Cell::new(None),
            tools: Fold::default(),
        }
    }

    /// Shows another text. Above the limit nothing changes. The view stays where it was if the
    /// new drawing has the same size. Otherwise the user gets a first look: all of the drawing, or its
    /// beginning where all of it would be too small to read.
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
        // The labels are laid out like paragraphs, all at once, and each ends with its line.
        let mut labels = Sum::default();
        if source.lines().any(|line| labels.text(line)) {
            return Err(ModelError::LimitExceeded {
                limit: "paragraph_effort",
            });
        }
        let measured = (!source.trim().is_empty()).then(|| size_of(&source));
        self.replace(source, measured);
        Ok(())
    }

    /// Shows `source`, of which `measured` tells the size or the problem.
    fn replace(&mut self, source: String, measured: Option<Result<[f32; 2], DiagramProblem>>) {
        let shown = self.size.take();
        let kept = self.before.take();
        let before = match (shown, kept) {
            (Some(size), Some((old, look))) if size == old => Some((size, look)),
            (Some(size), _) => Some((size, std::mem::take(&mut self.look))),
            (None, kept) => kept,
        };
        self.look = Look::default();
        match measured {
            Some(Ok(size)) => {
                self.size.set(Some(size));
                self.problem.set(None);
                self.begin(&source, size);
                self.before = before;
            }
            Some(Err(problem)) => {
                self.problem.set(Some(problem));
                self.before = before.filter(|_| problem == DiagramProblem::Unavailable);
            }
            None => self.problem.set(None),
        }
        self.lines = lines_of(&source);
        self.source = source;
    }

    /// Asks again for a drawing that was not there when the text was set.
    fn settle(&self) {
        if self.problem.get() == Some(DiagramProblem::Unavailable) {
            match size_of(&self.source) {
                Ok(size) => {
                    self.size.set(Some(size));
                    self.problem.set(None);
                    self.begin(&self.source, size);
                }
                Err(problem) => self.problem.set(Some(problem)),
            }
        } else if self.unsure.get()
            && let Some(size) = self.size.get()
        {
            self.begin(&self.source, size);
        }
    }

    /// Lets the first look begin where the drawing of this size does.
    fn begin(&self, source: &str, size: [f32; 2]) {
        let (begins, sure) = beginning(source, size);
        self.look.begin(begins);
        self.unsure.set(!sure);
    }

    /// How the drawing is looked at: as the one before if it has the same size.
    fn look(&self) -> &Look {
        match &self.before {
            Some((size, look)) if self.size.get() == Some(*size) => look,
            _ => &self.look,
        }
    }

    fn look_mut(&mut self) -> &mut Look {
        match &mut self.before {
            Some((size, look)) if self.size.get() == Some(*size) => look,
            _ => &mut self.look,
        }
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
        self.settle();
        self.problem.get()
    }

    /// The scale of the view; 1 is the natural size.
    pub fn scale(&self) -> f32 {
        self.look().scale()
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
///
/// # In a browser
///
/// There Rune draws diagrams with a program of its own, `mermaid.wasm`, beside the application. Until
/// it is loaded and has drawn the text, the view shows the text with
/// [`DiagramProblem::Unavailable`]. An application for the browser has to
///
/// - serve `mermaid.wasm` of the same revision of Rune beside its page, or name its address with
///   `rune_kit::mermaid::set_web_mermaid_url`;
/// - wake its window when a drawing is ready, with `rune_kit::mermaid::set_web_waker`;
/// - build its view again when `rune_kit::mermaid::web_ready_generation` has changed.
#[must_use = "build gives the element"]
pub struct DiagramView<S> {
    label: Option<String>,
    get: Get<S>,
    get_mut: GetMut<S>,
    data: Loadable<()>,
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

    /// The element. It grows with its parent and keeps a least height. An open menu of its buttons is
    /// part of it, which a page that scrolls may cut off; [`Self::build_in`] puts it above all.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let mut layer = Vec::new();
        let view = self.build_in(s, kit, &mut layer);
        view.children(layer)
    }

    /// Like [`Self::build`], with an open menu in `layer`, which the host draws last.
    pub fn build_in(self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let state = (self.get)(s);
        let label = self.label.unwrap_or_default();
        let place = format!("{}/state", state.key);
        let body = if !matches!(self.data, Loadable::Ready(())) {
            loadable(place, &self.data, kit, |()| col())
        } else if state.source.trim().is_empty() {
            StatePanel::empty(place).build(kit)
        } else {
            match draw(&state.source, kit) {
                Ok(drawing) => {
                    state.settle();
                    drawn(state, drawing, &label, &self.get_mut, (kit, layer))
                }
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
    (kit, layer): (&Kit, &mut Vec<El>),
) -> El {
    let key = format!("{}/pane", state.key);
    let press = |step: Move| -> Act<S> {
        let get_mut = Rc::clone(get_mut);
        Rc::new(move |s: &mut S, tx: &mut Tx| get_mut(s).look_mut().step(step, tx))
    };
    let (size, surface) = (drawing.size, drawing.surface);
    let reach = Rc::clone(get_mut);
    let view = state
        .look()
        .pane(
            (&key, label),
            size,
            figure(state, drawing, kit),
            move |s: &mut S| reach(s).look_mut(),
            kit,
        )
        .fill(surface);
    // The scale is read after the pane has measured.
    let folds = Rc::clone(get_mut);
    let bar = pane::toolbar(&state.key, kit, move |s: &mut S| &mut folds(s).tools);
    let bar = pane::zooms(bar, state.look().scale(), kit, &press).build(&state.tools, kit, layer);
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
                .readable(kit)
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
                el().h(height)
                    .child(text(line).readable_by(color).font(font).color(color))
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
    let shown = match draw(&state.source, kit) {
        Ok(drawing) => figure(state, drawing, kit),
        Err(error) => unread(state, DiagramProblem::of(&error), kit),
    };
    col()
        .gap(measures(kit).space.related)
        .items_start()
        .child(pane::story_toolbar(&state.key, kit))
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
    fn dgm004_a_drawing_that_comes_later_is_found_and_keeps_the_zoom_of_its_size() {
        let late = Some(Err(DiagramProblem::Unavailable));
        let (first, same) = ("flowchart LR\n a-->b", "flowchart LR\n b-->a");
        let other = "flowchart LR\n a-->b-->c-->d";
        let mut state = DiagramState::new("d");
        set(&mut state, first);
        // A mark that only the first look has.
        state.look_mut().begin([0.25; 2]);
        let kept = |state: &DiagramState| state.look().begins() == [0.25; 2];
        for text in [same, first] {
            state.replace(text.to_owned(), late);
            assert!(!kept(&state), "the size is not known yet");
            assert_eq!(state.problem(), None);
            assert!(kept(&state), "{text}");
        }
        // Two texts in a row before the first is drawn.
        state.replace(other.to_owned(), late);
        state.replace(same.to_owned(), late);
        assert_eq!(state.problem(), None);
        assert!(kept(&state));
        state.replace(other.to_owned(), late);
        assert_eq!(state.problem(), None);
        assert!(!kept(&state), "another size fits again");
        set(&mut state, first);
        assert!(!kept(&state));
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
