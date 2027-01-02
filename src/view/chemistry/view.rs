//! `ChemistryView`: a drawing with its title and its buttons.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, Icon, Tx, TxHandler, col, row, text};
use rune_kit::{ControlSize, IconButton, IconButtonVariant, Kit, glyphs};

use super::drawing::{ChemicalDrawing, Look, drawn, window};
use crate::model::chemistry::{Carbons, StructureLook};
use crate::view::messages::{ChemistryMessages, fill};
use crate::view::tokens::{caption, measures, text_roles};

/// The size of the letters as a share of running text: a drawing of its own is larger.
const LARGER: f32 = 1.15;

/// A corner of a chain with a letter on it.
static CARBONS: Icon = Icon {
    name: "chemistry-carbons",
    view: 16.0,
    body: r#"<path d="M1.5 11.5L4.6 9.2M11.4 9.2L14.5 11.5M10.4 5.1A3 3 0 1 0 10.4 8.9" stroke="currentColor" stroke-width="1.2" fill="none"/>"#,
};

/// What the user did.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ChemistryEvent {
    /// The plain text of the drawing is in the clipboard.
    Copied,
    /// All carbon atoms are written, or no more.
    CarbonsToggled(bool),
}

/// A drawing and how it is shown. The host keeps it.
#[derive(Clone, Debug)]
pub struct ChemistryState {
    key: String,
    title: String,
    drawing: ChemicalDrawing,
    look: StructureLook,
    /// Whether the user wants all carbon atoms.
    carbons: bool,
    width: f32,
}

impl ChemistryState {
    /// A drawing with a title, which is also its accessible name. The key tells it from others in
    /// the window.
    pub fn new(
        key: impl Into<String>,
        title: impl Into<String>,
        drawing: impl Into<ChemicalDrawing>,
    ) -> ChemistryState {
        ChemistryState {
            key: key.into(),
            title: title.into(),
            drawing: drawing.into(),
            look: StructureLook::default().colored(true),
            carbons: false,
            width: 0.0,
        }
    }

    /// The same with other choices for its structures. Without them the letters have the colors of
    /// the elements.
    #[must_use]
    pub fn look(mut self, look: StructureLook) -> ChemistryState {
        self.look = look;
        self
    }

    /// Shows another drawing.
    pub fn set_drawing(&mut self, drawing: impl Into<ChemicalDrawing>) {
        self.drawing = drawing.into();
    }

    /// Gives it another title.
    pub fn set_title(&mut self, title: impl Into<String>) {
        self.title = title.into();
    }

    /// The title.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// What it shows.
    pub fn drawing(&self) -> &ChemicalDrawing {
        &self.drawing
    }

    /// Whether all carbon atoms are written because the user wants it.
    pub fn shows_carbons(&self) -> bool {
        self.carbons
    }

    /// Writes all carbon atoms, or only those of its look.
    pub fn show_carbons(&mut self, all: bool) {
        self.carbons = all;
    }
}

type Emit<S> = Rc<dyn Fn(&mut S, ChemistryEvent, &mut Tx)>;

/// The host's [`ChemistryState`] as a drawing with a title and buttons. It is as wide as its parent
/// and as high as it needs: formulas and schemes go on in the next line, large structures get a
/// little smaller, and what is still too wide scrolls.
///
/// ```
/// use rune_kit_extended::model::chemistry::Structure;
/// use rune_kit_extended::rune::{Cx, El};
/// use rune_kit_extended::rune_kit::Kit;
/// use rune_kit_extended::view::chemistry::{ChemistryState, ChemistryView};
///
/// struct App {
///     caffeine: ChemistryState,
/// }
///
/// fn view(app: &App, _: &mut Cx<App>) -> El {
///     ChemistryView::new(|a: &App| &a.caffeine, |a: &mut App| &mut a.caffeine)
///         .build(app, &Kit::neutral(false))
/// }
///
/// let structure = Structure::from_smiles("CN1C=NC2=C1C(=O)N(C(=O)N2C)C")?;
/// let app = App { caffeine: ChemistryState::new("caffeine", "Caffeine", structure) };
/// assert_eq!(app.caffeine.drawing().text().as_deref(), Some("C₈H₁₀N₄O₂"));
/// # let _ = view;
/// # Ok::<(), rune_kit_extended::model::chemistry::ChemistryError>(())
/// ```
#[must_use = "build gives the element"]
pub struct ChemistryView<S> {
    get: fn(&S) -> &ChemistryState,
    get_mut: fn(&mut S) -> &mut ChemistryState,
    emit: Option<Emit<S>>,
    size: Option<f32>,
    title: bool,
    toolbar: bool,
}

impl<S: 'static> ChemistryView<S> {
    /// A drawing whose state `get` and `get_mut` find.
    pub fn new(
        get: fn(&S) -> &ChemistryState,
        get_mut: fn(&mut S) -> &mut ChemistryState,
    ) -> ChemistryView<S> {
        ChemistryView {
            get,
            get_mut,
            emit: None,
            size: None,
            title: true,
            toolbar: true,
        }
    }

    /// Reports each completed action.
    pub fn on_event(mut self, f: impl Fn(&mut S, ChemistryEvent, &mut Tx) + 'static) -> Self {
        self.emit = Some(Rc::new(f));
        self
    }

    /// The size of its letters in points. Without it they are a little larger than running text.
    pub fn size(mut self, points: f32) -> Self {
        self.size = Some(points);
        self
    }

    /// Whether the title stands above the drawing; on unless turned off.
    pub fn title(mut self, on: bool) -> Self {
        self.title = on;
        self
    }

    /// Whether it has its buttons; on unless turned off.
    pub fn toolbar(mut self, on: bool) -> Self {
        self.toolbar = on;
        self
    }

    /// The element.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let state = (self.get)(s);
        let get_mut = self.get_mut;
        let element = self.element(state, kit, true);
        element.on_layout_tx(move |s: &mut S, [_, _, width, _], _| get_mut(s).width = width)
    }

    /// The element, which does not learn its width by itself. Without `live` its buttons do nothing.
    pub(super) fn element(&self, state: &ChemistryState, kit: &Kit, live: bool) -> El {
        let words = kit.ext::<ChemistryMessages>();
        let layout = measures(kit);
        let mut root = col()
            .key(state.key.clone())
            .self_stretch()
            .min_w(0.0)
            .gap(layout.space.related);
        if self.title || self.toolbar {
            root = root.child(self.head(state, &words, kit, live));
        }
        // Before the first layout nothing is known but the window.
        let room = if state.width > 0.0 {
            state.width
        } else {
            window(kit)
        };
        let body = text_roles(kit).body.size;
        let mut look = state.look;
        if state.carbons {
            look.carbons = Carbons::All;
        }
        let look = Look::of(kit, Some(self.size.unwrap_or(body * LARGER)), look);
        let ring = layout.ring();
        let (picture, wide) = drawn(&state.drawing, room - 2.0 * ring, &look, kit);
        let label = [
            ("title", state.title.as_str()),
            ("text", &state.drawing.spoken(&words)),
        ];
        let label = if state.title.is_empty() {
            label[1].1.to_owned()
        } else {
            fill(&words.named, &label)
        };
        let picture = picture.role("img").label(label);
        root = root.child(self.stage(state, picture, wide + 2.0 * ring > room, kit));
        let unshown = state.drawing.unshown();
        if unshown > 0 {
            let count = unshown.to_string();
            root = root.child(
                text(fill(&words.unshown, &[("count", &count)]))
                    .readable(kit)
                    .key(format!("{}/unshown", state.key))
                    .font(caption(kit))
                    .color(quiet(kit))
                    .wrap()
                    .self_stretch(),
            );
        }
        root
    }

    /// The drawing in the middle, or in a box that scrolls sideways.
    fn stage(&self, state: &ChemistryState, picture: El, scrolls: bool, kit: &Kit) -> El {
        let layout = measures(kit);
        let line = row()
            .key(format!("{}/stage", state.key))
            .self_stretch()
            .min_w(0.0)
            .padding(layout.ring())
            .py(layout.space.control.max(layout.ring()));
        if !scrolls {
            return line.justify_center().child(picture);
        }
        line.scroll_x()
            // What fades at the edge goes on there.
            .scroll_edge_fade(layout.space.group)
            .role("group")
            .label(state.title.clone())
            .focusable(true)
            .focus_ring(layout.focus_width, -layout.focus_width, kit.c.border_focus)
            .child(picture)
    }

    fn head(&self, state: &ChemistryState, words: &ChemistryMessages, kit: &Kit, live: bool) -> El {
        let layout = measures(kit);
        let roles = text_roles(kit);
        let title = (self.title && !state.title.is_empty()).then(|| {
            text(state.title.clone())
                .readable(kit)
                .key(format!("{}/title", state.key))
                .font(roles.style(roles.h5))
                .color(kit.c.text_base)
                .wrap()
                .self_stretch()
                .min_w(0.0)
        });
        let mut line = row()
            .key("head")
            .self_stretch()
            .items_center()
            .gap(layout.space.related)
            .child(col().grow(1.0).flex_basis(0.0).min_w(0.0).children(title));
        if self.toolbar {
            line = line.child(self.tools(state, words, kit, live));
        }
        line
    }

    fn tools(
        &self,
        state: &ChemistryState,
        words: &ChemistryMessages,
        kit: &Kit,
        live: bool,
    ) -> El {
        let layout = measures(kit);
        let button = |icon: &'static Icon, name: &str, part: &str, pressed: Option<bool>| {
            let mut button = IconButton::new(icon)
                .variant(IconButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .help(name.to_owned())
                .press_on_return(true);
            if let Some(on) = pressed {
                button = button.pressed(on);
            }
            let (name, key) = (name.to_owned(), format!("{}/toolbar/{part}", state.key));
            let quiet = || TxHandler::any(|_| {});
            move |press: TxHandler| {
                button
                    .on_press(if live { press } else { quiet() })
                    .build(kit)
                    .key(key)
                    .label(name)
            }
        };
        let (get, get_mut) = (self.get, self.get_mut);
        let mut parts = Vec::new();
        if state.drawing.has_corners() && state.look.carbons != Carbons::All {
            let emit = self.emit.clone();
            let press = TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                let state = get_mut(s);
                state.carbons = !state.carbons;
                let on = state.carbons;
                if let Some(emit) = &emit {
                    emit(s, ChemistryEvent::CarbonsToggled(on), tx);
                }
            });
            let on = Some(state.carbons);
            parts.push(button(&CARBONS, &words.carbons, "carbons", on)(press));
        }
        if state.drawing.text().is_some() {
            let emit = self.emit.clone();
            let press = TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                if let Some(text) = get(s).drawing.text() {
                    tx.copy(text);
                }
                if let Some(emit) = &emit {
                    emit(s, ChemistryEvent::Copied, tx);
                }
            });
            parts.push(button(&glyphs::COPY, &words.copy, "copy", None)(press));
        }
        row()
            .key(format!("{}/toolbar", state.key))
            .role("toolbar")
            .label(words.toolbar.clone())
            .shrink_by(0.0)
            .items_center()
            .padding(layout.ring())
            .gap(if layout.target > 0.0 {
                layout.space.hairline
            } else {
                layout.space.related
            })
            .children(parts)
    }
}

/// The color of quiet text that can be read on the page and on a card.
fn quiet(kit: &Kit) -> rune::Color {
    kit.ext::<crate::view::tokens::Design>().state.text_quiet
}
