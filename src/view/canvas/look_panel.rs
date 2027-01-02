//! `LookPanel`: the look of what is chosen on a canvas, and what can be done with it.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{Cx, El, ScrollSpec, TextEdit, Tx, col, row, text};
use rune_kit::{ControlSize, Kit, Sheet, SheetState, Slider};

use crate::model::canvas::{BoardAct, Common, LookChange, Shared};
use crate::view::messages::{CanvasLookMessages, fill};
use crate::view::tokens::{Measures, caption, measures};

mod acts;
mod choices;
mod colors;
mod signs;

/// The least size of the choices, in points; on touch they are as large as a finger needs.
const SIDE: f32 = 28.0;

/// Which part of the panel is folded out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Open {
    /// The field for a color of the user's own: for areas, not for lines.
    Color { area: bool },
    /// The ends of lines: for their ends, not for their starts.
    Head { end: bool },
}

/// The state of a [`LookPanel`], which the host stores: what is folded out, a color that the user
/// types, and the sheet on a phone.
#[derive(Clone, Debug)]
pub struct LookPanelState {
    key: String,
    open: Option<Open>,
    typed: TextEdit,
    /// Whether the user wanted to use a text that is no color.
    wrong: bool,
    /// The opacity under the pointer while the user drags it, in percent.
    dragged: Option<f32>,
    sheet: SheetState,
}

impl Default for LookPanelState {
    fn default() -> LookPanelState {
        LookPanelState::new("look")
    }
}

impl LookPanelState {
    pub(super) fn set_key(&mut self, key: String) {
        self.key = key;
    }

    /// The state of the panel under the element key `key`.
    pub fn new(key: impl Into<String>) -> LookPanelState {
        LookPanelState {
            key: key.into(),
            open: None,
            typed: TextEdit::new(""),
            wrong: false,
            dragged: None,
            sheet: SheetState::new(),
        }
    }

    /// Folds everything in. The host calls it when other elements are chosen, so that a color that was
    /// typed for the ones before does not stay.
    pub fn fold(&mut self) {
        self.open = None;
        self.wrong = false;
        self.dragged = None;
    }

    /// Opens the sheet of [`LookPanel::build_sheet`].
    pub fn open_sheet(&mut self) {
        drop(self.sheet.open());
    }

    /// Closes it.
    pub fn close_sheet(&mut self) {
        drop(self.sheet.close());
        self.fold();
    }

    /// Whether it is open.
    pub fn sheet_is_open(&self) -> bool {
        self.sheet.is_open()
    }

    fn toggle(&mut self, part: Open) -> bool {
        let opens = self.open != Some(part);
        self.fold();
        self.open = opens.then_some(part);
        opens
    }
}

type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut LookPanelState>;
type Change<S> = Rc<dyn Fn(&mut S, LookChange, &mut Tx)>;
type Preview<S> = Rc<dyn Fn(&mut S, Option<LookChange>, &mut Tx)>;
type Act<S> = Rc<dyn Fn(&mut S, BoardAct, &mut Tx)>;

/// What the parts of the panel report to.
struct Link<S> {
    get_mut: GetMut<S>,
    change: Change<S>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            get_mut: Rc::clone(&self.get_mut),
            change: Rc::clone(&self.change),
        }
    }
}

/// What the parts of the panel are drawn with.
struct Draw<'a> {
    kit: &'a Kit,
    words: &'a CanvasLookMessages,
    layout: Measures,
    state: &'a LookPanelState,
}

impl Draw<'_> {
    fn key(&self, part: &str) -> String {
        format!("{}/{part}", self.state.key)
    }

    fn side(&self) -> f32 {
        self.layout.target.max(SIDE)
    }

    fn quiet(&self, words: impl Into<String>) -> El {
        text(words.into())
            .readable(self.kit)
            .font(caption(self.kit))
            .color(self.kit.c.text_muted)
            .wrap()
    }

    /// The name of a property, with what its choices do not show: that values are mixed, or a value that
    /// is none of the choices.
    fn name(&self, name: &str, note: Option<String>) -> El {
        let name = text(name.to_owned())
            .readable(self.kit)
            .font(caption(self.kit))
            .color(self.kit.c.text_base);
        col()
            // Without a least width of 0 it takes its room, and the choices go below it.
            .child(name)
            .children(note.map(|note| self.quiet(note)))
    }

    /// A property beside its choices, or above them where both have no room in one line.
    fn line(&self, part: &str, name: &str, note: Option<String>, control: El) -> El {
        row()
            .key(self.key(&format!("{part}/line")))
            .w_full()
            .flex_wrap()
            .items_center()
            .gap(self.layout.space.control)
            .child(
                self.name(name, note)
                    .key(self.key(&format!("{part}/name")))
                    .grow(1.0),
            )
            .child(control)
    }

    fn mixed<T: Copy>(&self, common: Common<T>) -> Option<String> {
        common.one().is_none().then(|| self.words.mixed.clone())
    }
}

/// A side panel that shows the look that the chosen elements have in common and changes it, with
/// buttons to order, align, group, copy and delete them. It shows only what fits the elements. The host
/// owns the drawing: the panel reports each change, which [`restyle`](crate::model::canvas::restyle)
/// carries out.
///
/// ```
/// # use rune_kit_extended::model::base::Id;
/// # use rune_kit_extended::model::canvas::{Canvas, Element, Form, Shared, restyle};
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::canvas::{LookPanel, LookPanelState};
/// struct App {
///     canvas: Canvas,
///     chosen: Vec<Id>,
///     look: LookPanelState,
/// }
/// let mut canvas = Canvas::new();
/// canvas.add(Element::new(Id::new("a"), Form::Ellipse, [0.0, 0.0, 80.0, 40.0]))?;
/// let app = App { canvas, chosen: vec![Id::new("a")], look: LookPanelState::new("look") };
/// let chosen: Vec<_> = app.chosen.iter().filter_map(|id| app.canvas.get(id)).collect();
/// let panel = LookPanel::new(&app.look, Shared::of(&chosen), |app: &mut App| &mut app.look)
///     .on_change(|app, change, _| {
///         restyle(&mut app.canvas, &app.chosen, change);
///     })
///     .build(&Kit::neutral(false));
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct LookPanel<'a, S> {
    state: &'a LookPanelState,
    shared: Shared,
    get_mut: GetMut<S>,
    change: Change<S>,
    preview: Option<Preview<S>>,
    act: Option<Act<S>>,
}

/// The width that a [`LookPanel`] is made for as a side panel, in points: six colors in a line.
pub const LOOK_PANEL_WIDTH: f32 = 240.0;

impl<'a, S: 'static> LookPanel<'a, S> {
    /// The panel for elements that have `shared` in common. `state_mut` finds its state in the host.
    pub fn new(
        state: &'a LookPanelState,
        shared: Shared,
        state_mut: impl Fn(&mut S) -> &mut LookPanelState + 'static,
    ) -> LookPanel<'a, S> {
        LookPanel {
            state,
            shared,
            get_mut: Rc::new(state_mut),
            change: Rc::new(|_, _, _| {}),
            preview: None,
            act: None,
        }
    }

    /// Reports each change that the user makes. One change is one step to undo.
    pub fn on_change(mut self, f: impl Fn(&mut S, LookChange, &mut Tx) + 'static) -> Self {
        self.change = Rc::new(f);
        self
    }

    /// Reports what a change would be while the user still drags, so that the host can show it without a
    /// step to undo. `None` says that the user gave up; a change ends the preview, too.
    pub fn on_preview(mut self, f: impl Fn(&mut S, Option<LookChange>, &mut Tx) + 'static) -> Self {
        self.preview = Some(Rc::new(f));
        self
    }

    /// Adds the buttons that order, align, mirror, group, copy, lock and delete. Without it the panel has
    /// none, which fits the look of what is drawn next.
    pub fn on_act(mut self, f: impl Fn(&mut S, BoardAct, &mut Tx) + 'static) -> Self {
        self.act = Some(Rc::new(f));
        self
    }

    /// The panel as a column that takes the size its parent gives it and scrolls. The host gives it the
    /// ground and the width, such as [`LOOK_PANEL_WIDTH`].
    pub fn build(self, kit: &Kit) -> El {
        let layout = measures(kit);
        let key = self.state.key.clone();
        let body = self.body(kit).padding(layout.space.page);
        col()
            .key(format!("{key}/scroll"))
            .self_stretch()
            .grow(1.0)
            .min_h(0.0)
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .child(body)
    }

    /// The panel as a sheet from the bottom, for a narrow window; in a wide one it is a dialog. It is in
    /// `layer` while [`LookPanelState::open_sheet`] has opened it. When it closes, the focus goes to the
    /// element `back`, the button that opened it.
    pub fn build_sheet(self, back: &str, kit: &Kit, cx: &Cx<S>, layer: &mut Vec<El>) {
        if !self.state.sheet.is_open() {
            return;
        }
        let words = kit.ext::<CanvasLookMessages>();
        let (state, get_mut) = (self.state, Rc::clone(&self.get_mut));
        let folds = Rc::clone(&self.get_mut);
        Sheet::new(format!("{}/sheet", state.key), &state.sheet)
            .title(words.look.clone())
            .close_label(words.close.clone())
            .grabber_label(words.resize.clone())
            .child(self.body(kit))
            .focus_return(back)
            .bind(move |s: &mut S| &mut get_mut(s).sheet)
            .on_close(move |s: &mut S| folds(s).fold())
            .build(kit, cx, layer);
    }

    fn body(&self, kit: &Kit) -> El {
        let words = kit.ext::<CanvasLookMessages>();
        let draw = Draw {
            kit,
            words: &words,
            layout: measures(kit),
            state: self.state,
        };
        let link = Link {
            get_mut: Rc::clone(&self.get_mut),
            change: Rc::clone(&self.change),
        };
        let shared = &self.shared;
        let colors = colors::section(&draw, &link, shared);
        let mut strokes = choices::strokes(&draw, &link, shared);
        strokes.extend(choices::ends(&draw, &link, shared));
        let letters = choices::letters(&draw, &link, shared);
        let opacity = shared
            .opacity
            .map(|opacity| self.opacity(&draw, &link, opacity));
        let acts = self.act.as_ref();
        let acts = acts.map(|act| acts::section(&draw, act, shared));
        let locked = shared.count > 0 && shared.count == shared.locked;
        let locked = locked.then(|| draw.quiet(words.all_locked.clone()).key(draw.key("locked")));
        let gap = draw.layout.space.related;
        let part = |name: &str, lines: Vec<El>| {
            let part = col().key(draw.key(name)).w_full().gap(gap);
            (!lines.is_empty()).then(|| part.children(lines))
        };
        col()
            .key(self.state.key.clone())
            .role("group")
            .label(words.look.clone())
            .w_full()
            .gap(draw.layout.space.group)
            .children(locked)
            .children(colors)
            .children(part("strokes", strokes))
            .children(part("letters", letters))
            .children(opacity)
            .children(acts.and_then(|acts| part("acts", acts)))
    }

    fn opacity(&self, draw: &Draw<'_>, link: &Link<S>, opacity: Common<f32>) -> El {
        let words = draw.words;
        let mixed = opacity.one().is_none() && draw.state.dragged.is_none();
        let own = opacity.one().unwrap_or(1.0) * 100.0;
        let value = draw.state.dragged.unwrap_or(own);
        let shown = if mixed {
            words.mixed.clone()
        } else {
            let value = format!("{}", value.round());
            fill(&words.percent, &[("value", &value)])
        };
        let size = if draw.layout.target > 0.0 {
            ControlSize::ExtraLarge
        } else {
            ControlSize::Regular
        };
        let (moves, gives_up) = (link.clone(), Rc::clone(&link.get_mut));
        let (preview, ends) = (self.preview.clone(), self.preview.clone());
        let slider = Slider::new(draw.key("opacity"), value)
            .label(words.opacity.clone())
            .hide_label()
            .range(0.0..=100.0)
            .step(5.0)
            .value_text(shown.clone())
            .mixed(mixed)
            .control_size(size)
            .fill()
            .on_change_tx(move |s: &mut S, value, done, tx: &mut Tx| {
                let change = LookChange::Opacity(value / 100.0);
                (moves.get_mut)(s).dragged = (!done).then_some(value);
                if done {
                    (moves.change)(s, change, tx);
                } else if let Some(preview) = &preview {
                    preview(s, Some(change), tx);
                }
            })
            .on_cancel_tx(move |s: &mut S, tx: &mut Tx| {
                gives_up(s).dragged = None;
                if let Some(ends) = &ends {
                    ends(s, None, tx);
                }
            })
            .build(draw.kit);
        let name = row()
            .w_full()
            .gap(draw.layout.space.related)
            .child(draw.name(&words.opacity, None).grow(1.0))
            .child(draw.quiet(shown));
        col()
            .key(draw.key("opacity/line"))
            .w_full()
            .gap(draw.layout.space.control)
            .child(name)
            .child(slider)
    }
}
