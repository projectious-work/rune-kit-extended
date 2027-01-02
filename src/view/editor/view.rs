//! The Markdown editor: the toolbar above the source and its preview.

use std::rc::Rc;
use std::sync::Arc;

use rune::image::Image;
use rune::{El, Tx, TxHandler, col, el, row};
use rune_kit::{Button, ButtonVariant, Kit, SegmentedControl};

use super::foot::{Foot, Saving};
use super::state::{EditorLayout, MarkdownEditorState};
use super::{source, together, tools};
use crate::model::base::{Id, RequestId};
use crate::model::editor::{TextChange, TextPlace};
use crate::view::document::{DocumentEvent, DocumentView, LINK_SCHEMES, LinkTarget};
use crate::view::messages::EditorMessages;
use crate::view::patterns::StatePanel;
use crate::view::tokens::{EditorTokens, measures, segments};

/// What the user did.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum MarkdownEditorEvent {
    /// Changed the text; [`MarkdownEditorState::text`] has it.
    Changed,
    /// Wants the text saved. The host answers with [`MarkdownEditorState::saved`] or
    /// [`MarkdownEditorState::save_failed`].
    Save {
        /// What the answer names.
        request: RequestId,
        /// The text at this moment. The user may go on typing.
        text: Arc<str>,
    },
    /// Saved again before this request was answered. The host can stop its work.
    Cancelled(RequestId),
    /// Wants a picture. The host lets the user choose one and answers with
    /// [`MarkdownEditorState::insert_image`] or [`MarkdownEditorState::no_image`].
    ImageWanted(RequestId),
    /// Pressed a link in the preview. Nothing opens by itself.
    Link(LinkTarget),
    /// Wants to comment on the selected words.
    CommentWanted(TextPlace),
    /// Put the caret into the words of this comment.
    PlaceReached(Id),
    /// Put the caret somewhere else in a shared text, or left it; [`MarkdownEditorState::spot`] says
    /// where they are.
    Moved,
}

impl std::fmt::Debug for MarkdownEditorEvent {
    /// Without the text and the address, which may be confidential.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MarkdownEditorEvent::Changed => f.write_str("Changed"),
            MarkdownEditorEvent::Save { request, .. } => {
                f.debug_tuple("Save").field(request).finish()
            }
            MarkdownEditorEvent::Cancelled(request) => {
                f.debug_tuple("Cancelled").field(request).finish()
            }
            MarkdownEditorEvent::ImageWanted(request) => {
                f.debug_tuple("ImageWanted").field(request).finish()
            }
            MarkdownEditorEvent::Link(_) => f.write_str("Link"),
            MarkdownEditorEvent::CommentWanted(place) => {
                f.debug_tuple("CommentWanted").field(place).finish()
            }
            MarkdownEditorEvent::PlaceReached(id) => {
                f.debug_tuple("PlaceReached").field(id).finish()
            }
            MarkdownEditorEvent::Moved => f.write_str("Moved"),
        }
    }
}

type Handler<S> = Rc<dyn Fn(&mut S, MarkdownEditorEvent, &mut Tx)>;
/// Finds the picture of an address.
type Pictures = Rc<dyn Fn(&str) -> Option<Image>>;

/// The functions through which the handlers reach the host.
pub(super) struct Link<S> {
    pub(super) state: fn(&S) -> &MarkdownEditorState,
    pub(super) state_mut: fn(&mut S) -> &mut MarkdownEditorState,
    pub(super) emit: Option<Handler<S>>,
    pub(super) schemes: Rc<[String]>,
    /// A picture for a story: it shows every control, and none does anything.
    pub(super) still: bool,
    /// Whether the user may comment.
    pub(super) comments: bool,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            state: self.state,
            state_mut: self.state_mut,
            emit: self.emit.clone(),
            schemes: Rc::clone(&self.schemes),
            still: self.still,
            comments: self.comments,
        }
    }
}

impl<S: 'static> Link<S> {
    /// Whether the text can be changed, or looks so.
    pub(super) fn writes(&self) -> bool {
        self.still || self.emit.is_some()
    }

    /// What a control does. The gallery of a story has a state of another type, which a handler for
    /// `S` would not take.
    pub(super) fn press(&self, f: impl Fn(&mut S, &mut Tx) + 'static) -> TxHandler {
        if self.still {
            TxHandler::any(|_| {})
        } else {
            TxHandler::new(f)
        }
    }

    pub(super) fn emit(&self, s: &mut S, event: MarkdownEditorEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    /// Applies an action to the text; `false` if there was nothing to do.
    pub(super) fn act(
        &self,
        s: &mut S,
        tx: &mut Tx,
        action: impl FnOnce(&MarkdownEditorState) -> Option<TextChange>,
    ) -> bool {
        let state = (self.state_mut)(s);
        let Some(change) = action(state) else {
            return false;
        };
        if state.apply(&change) {
            state.moved(tx);
            self.emit(s, MarkdownEditorEvent::Changed, tx);
        }
        true
    }

    /// The caret moved: the toolbar and the preview follow, and the host hears of a place.
    pub(super) fn moved(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.state_mut)(s);
        state.moved(tx);
        if let Some(id) = state.reached() {
            self.emit(s, MarkdownEditorEvent::PlaceReached(id), tx);
        }
        if (self.state)(s).shared.is_some() {
            self.emit(s, MarkdownEditorEvent::Moved, tx);
        }
    }

    pub(super) fn comment(&self, s: &mut S, tx: &mut Tx) {
        if let Some(place) = (self.state)(s).selected_place() {
            (self.state_mut)(s).edit.focused = false;
            self.emit(s, MarkdownEditorEvent::CommentWanted(place), tx);
        }
    }

    /// Undoes, or does again.
    pub(super) fn step(&self, s: &mut S, back: bool, tx: &mut Tx) {
        let state = (self.state_mut)(s);
        if back {
            state.undo()
        } else {
            state.redo()
        }
        state.moved(tx);
        self.emit(s, MarkdownEditorEvent::Changed, tx);
    }

    pub(super) fn save(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.state_mut)(s);
        if self.emit.is_none() || !can_save(state) {
            return;
        }
        let (request, text, replaced) = state.save();
        if let Some(replaced) = replaced {
            self.emit(s, MarkdownEditorEvent::Cancelled(replaced), tx);
        }
        self.emit(s, MarkdownEditorEvent::Save { request, text }, tx);
    }
}

/// Whether there is something that the host does not have yet.
fn can_save(state: &MarkdownEditorState) -> bool {
    match &state.saving {
        Saving::Waiting(_, sent) => **sent != *state.text(),
        _ => state.is_changed(),
    }
}

/// An editor for Markdown with a toolbar and a preview that follows every change. The host owns
/// the state and does what a [`MarkdownEditorEvent`] asks for or not.
///
/// ```
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::editor::{
/// #     MarkdownEditor, MarkdownEditorEvent, MarkdownEditorState,
/// # };
/// struct App {
///     notes: MarkdownEditorState,
/// }
/// let mut notes = MarkdownEditorState::new("notes");
/// notes.open("# Delivery\n\nThe parts arrive on **12 May**.\n")?;
/// let app = App { notes };
/// let mut layer = Vec::new();
/// let element = MarkdownEditor::new(|app: &App| &app.notes, |app: &mut App| &mut app.notes)
///     .on_event(|app, event, _| {
///         if let MarkdownEditorEvent::Save { request, text } = event {
///             // Here the host stores `text`.
///             let _ = app.notes.saved(request);
///         }
///     })
///     .build(&app, &Kit::neutral(false), &mut layer);
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct MarkdownEditor<S> {
    link: Link<S>,
    stacked: bool,
    save_button: bool,
    image_button: bool,
    pictures: Option<Pictures>,
}

impl<S: 'static> MarkdownEditor<S> {
    /// An editor of the text in the state that the host keeps.
    pub fn new(
        state: fn(&S) -> &MarkdownEditorState,
        state_mut: fn(&mut S) -> &mut MarkdownEditorState,
    ) -> MarkdownEditor<S> {
        MarkdownEditor {
            link: Link {
                state,
                state_mut,
                emit: None,
                schemes: LINK_SCHEMES.map(String::from).into(),
                still: false,
                comments: false,
            },
            stacked: false,
            save_button: true,
            image_button: false,
            pictures: None,
        }
    }

    /// The editor as a picture.
    #[cfg(feature = "stories")]
    pub(super) fn still(mut self) -> MarkdownEditor<S> {
        self.link.still = true;
        self
    }

    /// Reports what the user did. Without it the text can only be read.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, MarkdownEditorEvent, &mut Tx) + 'static,
    ) -> MarkdownEditor<S> {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// For a narrow place: the source and the preview take turns, and the toolbar is one line that
    /// scrolls.
    pub fn stacked(mut self, on: bool) -> MarkdownEditor<S> {
        self.stacked = on;
        self
    }

    /// Whether there is a button that saves and a line that says what is saved; `true` by default.
    /// A host that stores every change itself turns it off.
    pub fn save_button(mut self, on: bool) -> MarkdownEditor<S> {
        self.save_button = on;
        self
    }

    /// Whether the user may ask for pictures ([`MarkdownEditorEvent::ImageWanted`]); `false` by
    /// default.
    pub fn image_button(mut self, on: bool) -> MarkdownEditor<S> {
        self.image_button = on;
        self
    }

    /// Asks the host for the pictures of the preview. The host decides whether to load them.
    pub fn images(mut self, f: impl Fn(&str) -> Option<Image> + 'static) -> MarkdownEditor<S> {
        self.pictures = Some(Rc::new(f));
        self
    }

    /// Whether the user may comment on words ([`MarkdownEditorEvent::CommentWanted`]); `false` by
    /// default.
    pub fn comment_button(mut self, on: bool) -> MarkdownEditor<S> {
        self.link.comments = on;
        self
    }

    /// The schemes of addresses that a link may have, instead of [`LINK_SCHEMES`].
    pub fn link_schemes(mut self, schemes: impl IntoIterator<Item = String>) -> MarkdownEditor<S> {
        self.link.schemes = schemes.into_iter().collect();
        self
    }

    /// The element, which takes the size its parent gives it. Its menus go to `layer`.
    pub fn build(self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let state = (self.link.state)(s);
        self.draw(state, kit, layer)
    }

    pub(super) fn draw(self, state: &MarkdownEditorState, kit: &Kit, layer: &mut Vec<El>) -> El {
        let messages = kit.ext::<EditorMessages>();
        let layout = match state.layout {
            EditorLayout::Split if self.stacked => EditorLayout::Write,
            other => other,
        };
        let writes = layout != EditorLayout::Read && self.link.writes();
        let tools = writes.then(|| {
            tools::bar(
                &self.link,
                state,
                kit,
                [self.stacked, self.image_button],
                layer,
            )
        });
        let head = self.head(state, kit, layout, tools);
        let line = || el().self_stretch().fill(kit.ext::<EditorTokens>().divider);
        let thin = measures(kit).shape.line;
        let mut body = row().grow(1.0).min_h(0.0).self_stretch();
        if layout != EditorLayout::Read {
            body = body.child(source::pane(&self.link, state, kit));
        }
        if layout == EditorLayout::Split {
            body = body.child(line().w(thin));
        }
        if layout != EditorLayout::Write {
            body = body.child(self.preview(state, kit));
        }
        col()
            .key(state.key.clone())
            .role("group")
            .label(messages.markdown.clone())
            .grow(1.0)
            .min_w(0.0)
            .min_h(0.0)
            .self_stretch()
            .child(head)
            .child(line().h(thin))
            .child(body)
            .child(line().h(thin))
            .child(self.foot(state, kit))
    }

    /// The toolbar, the choice of the layout and the button that saves.
    fn head(
        &self,
        state: &MarkdownEditorState,
        kit: &Kit,
        layout: EditorLayout,
        tools: Option<El>,
    ) -> El {
        let messages = kit.ext::<EditorMessages>();
        let space = measures(kit).space;
        let mut choices = vec![(EditorLayout::Write, &messages.write)];
        if !self.stacked {
            choices.push((EditorLayout::Split, &messages.split));
        }
        choices.push((EditorLayout::Read, &messages.read));
        let names: Vec<&String> = choices.iter().map(|(_, name)| *name).collect();
        let layouts: Vec<EditorLayout> = choices.iter().map(|(layout, _)| *layout).collect();
        let state_mut = self.link.state_mut;
        let mut choice = SegmentedControl::new(&names, layouts.iter().position(|l| *l == layout))
            .key(format!("{}/layout", state.key))
            .label(messages.layout.clone());
        if !self.link.still {
            choice = choice.on_pick(move |s: &mut S, at, tx| {
                if let Some(layout) = layouts.get(at) {
                    let state = state_mut(s);
                    state.layout = *layout;
                    state.show_line(tx);
                }
            });
        }
        let mut end = row()
            .items_center()
            .gap(space.group)
            .child(choice.build(&segments(kit)));
        if self.save_button && self.link.writes() {
            let link = self.link.clone();
            let press = self.link.press(move |s, tx| link.save(s, tx));
            let save = Button::new(messages.save.clone())
                .variant(ButtonVariant::Contrast)
                .press_on_return(true)
                .disabled(!can_save(state))
                .on_press(press);
            end = end.child(save.build(kit).key(format!("{}/save", state.key)));
        }
        let padded = |line: El| line.self_stretch().padding(space.group).gap(space.group);
        if self.stacked {
            let end = end.w_full().justify_between();
            return padded(col()).child(end).children(tools);
        }
        let tools = tools.unwrap_or_else(el).grow(1.0).min_w(0.0);
        // Beside the first line of a toolbar that wraps.
        padded(row()).items_start().child(tools).child(end)
    }

    fn preview(&self, state: &MarkdownEditorState, kit: &Kit) -> El {
        let messages = kit.ext::<EditorMessages>();
        let place = || col().grow(1.0).w(0.0).min_w(0.0).min_h(0.0).self_stretch();
        if !state.shown {
            let key = format!("{}/no-preview", state.key);
            let panel = StatePanel::failed(key).title(messages.no_preview.clone());
            return place().child(panel.build(kit));
        }
        let mut view = DocumentView::new().link_schemes(self.link.schemes.iter().cloned());
        if let Some(pictures) = self.pictures.clone() {
            view = view.images(move |address| pictures(address));
        }
        if self.link.emit.is_some() {
            let link = self.link.clone();
            view = view.on_event(move |s, event, tx| {
                if let DocumentEvent::Link(target) = event {
                    link.emit(s, MarkdownEditorEvent::Link(target), tx);
                }
            });
        }
        let view = view.build(&state.preview, kit);
        place().child(view.label(messages.preview.clone()))
    }

    /// The names of the others. A press on one scrolls to their caret.
    fn people(&self, state: &MarkdownEditorState, kit: &Kit) -> Option<El> {
        together::names(&state.presence, &state.key, kit, |person, _| {
            let [scroll, field] = [format!("{}/source-scroll", state.key), source::key(state)];
            let caret = together::caret_key(&state.key, person.id());
            self.link.press(move |_, tx| {
                tx.scroll_center_highlight_in(scroll.clone(), field.clone(), caret.clone());
            })
        })
    }

    /// The length of the text and how saving stands.
    fn foot(&self, state: &MarkdownEditorState, kit: &Kit) -> El {
        let messages = kit.ext::<EditorMessages>();
        Foot {
            key: &state.key,
            counts: state.counts,
            refused: state.refused.then_some(&messages.too_long),
            saving: (self.save_button && self.link.writes())
                .then(|| state.saving.words(state.changed, &messages)),
            people: self.people(state, kit),
        }
        .build(kit)
    }
}
