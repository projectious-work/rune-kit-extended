//! `MailComposer`: the message that the user writes.

use std::rc::Rc;

use rune::{El, ScrollSpec, Tx, col, row, text};
use rune_kit::{Button, ButtonVariant, IconButton, IconButtonVariant, Kit, TextInput, glyphs};

use super::draft::{MailDraft, MailDraftState, MailDraftStatus, MailField, Missing, line};
use super::parts::{quiet, said, sign, word_button};
use super::recipients;
use crate::model::base::effort::Room;
use crate::model::base::target::LinkTarget;
use crate::model::base::{Id, RequestId};
use crate::model::mailbox::MailList;
use crate::view::document;
use crate::view::editor::{BlockEditor, BlockEditorEvent, BlockEditorState};
use crate::view::messages::{MailMessages, fill};
use crate::view::patterns::{AttachmentEvent, AttachmentStrip};
use crate::view::tokens::{Readable, measures};

/// The height of the files and of the quoted text at most, in rows.
const FILES: f32 = 3.0;
const QUOTE: f32 = 5.0;

/// The least height of the text with its tools, in rows. With less room the whole form scrolls.
const BODY: f32 = 7.0;

/// The width of the word before a field, in rows.
pub(super) const WORD: f32 = 2.0;

/// What the user wants with the message that they write.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub enum MailDraftEvent {
    /// Changed something. This is the number of the draft as it is now. The host saves it when it
    /// likes, and says so with [`MailDraftState::saved`].
    Changed(RequestId),
    /// Wants the draft with this number saved now.
    Save(RequestId),
    /// Looks for a recipient. The host answers with [`MailDraftState::suggest`].
    SuggestionsWanted {
        /// What the answer names.
        request: RequestId,
        /// What the user typed.
        query: String,
    },
    /// Wants to choose a file. The host answers with [`MailDraftState::attach`].
    Attach,
    /// Wants a file taken away. The host answers with [`MailDraftState::detach`].
    FileRemoved(Id),
    /// Wants a file that failed tried again.
    FileRetried(Id),
    /// Wants the message sent. It has recipients with addresses that can be right, and its files are
    /// ready.
    Send(Box<MailDraft>),
    /// Wants the draft thrown away. The host asks again if it likes.
    Discard,
    /// Wants to open the address of a link. Nothing opens by itself.
    Link(LinkTarget),
}

impl std::fmt::Debug for MailDraftEvent {
    /// Without what the user wrote, which may be confidential.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MailDraftEvent::Changed(version) => write!(f, "Changed({version:?})"),
            MailDraftEvent::Save(version) => write!(f, "Save({version:?})"),
            MailDraftEvent::SuggestionsWanted { request, .. } => {
                write!(f, "SuggestionsWanted({request:?})")
            }
            MailDraftEvent::Attach => f.write_str("Attach"),
            MailDraftEvent::FileRemoved(file) => write!(f, "FileRemoved({file:?})"),
            MailDraftEvent::FileRetried(file) => write!(f, "FileRetried({file:?})"),
            MailDraftEvent::Send(draft) => write!(f, "Send({draft:?})"),
            MailDraftEvent::Discard => f.write_str("Discard"),
            MailDraftEvent::Link(_) => f.write_str("Link"),
        }
    }
}

type Handler<S> = Rc<dyn Fn(&mut S, MailDraftEvent, &mut Tx)>;

/// Finds the draft in the host and tells the host what the user wants.
pub(super) struct Wire<S> {
    pub(super) get: fn(&S) -> &MailDraftState,
    pub(super) get_mut: fn(&mut S) -> &mut MailDraftState,
    emit: Option<Handler<S>>,
}

impl<S> Clone for Wire<S> {
    fn clone(&self) -> Self {
        Wire {
            get: self.get,
            get_mut: self.get_mut,
            emit: self.emit.clone(),
        }
    }
}

impl<S: 'static> Wire<S> {
    pub(super) fn tell(&self, s: &mut S, event: MailDraftEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    pub(super) fn changed(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        state.changed();
        let version = state.version();
        self.tell(s, MailDraftEvent::Changed(version), tx);
    }

    fn send(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if state.sends() {
            return;
        }
        if state.ready() {
            let draft = Box::new(state.draft());
            self.tell(s, MailDraftEvent::Send(draft), tx);
            return;
        }
        // To the place where something is missing.
        let place = match state.missing {
            Some(Missing::Recipient | Missing::Addresses) => "to/input",
            Some(Missing::Subject) => "subject",
            _ => return,
        };
        tx.focus(format!("{}/{place}", state.key), true);
    }
}

type Text<S> = fn(&S) -> &BlockEditorState;
type TextMut<S> = fn(&mut S) -> &mut BlockEditorState;

/// A message that the user writes: the recipients with suggestions of the host, the subject, the text
/// with its form, the files, the text that it answers, and how the draft stands. It fills the room that
/// its parent gives it.
///
/// ```
/// # use rune_kit_extended::model::time::Zone;
/// # use rune_kit_extended::view::mailbox::{MailComposer, MailDraftEvent, MailDraftState, MailDraftStatus};
/// # use rune_kit_extended::rune_kit::Kit;
/// struct App {
///     draft: MailDraftState,
/// }
/// let app = App { draft: MailDraftState::new("draft", Zone::utc()) };
/// let element = MailComposer::new(
///     |app: &App| &app.draft,
///     |app: &mut App| &mut app.draft,
///     |app: &App| app.draft.text(),
///     |app: &mut App| app.draft.text_mut(),
/// )
///     .on_event(|app: &mut App, event, _| {
///         if let MailDraftEvent::Send(message) = event {
///             // The host passes the message to its server, and says how it went.
///             assert!(!message.to.is_empty());
///             app.draft.set_status(MailDraftStatus::Sending);
///         }
///     })
///     .build(&app, &Kit::neutral(false), &mut Vec::new());
/// ```
#[must_use = "build gives the element"]
pub struct MailComposer<S> {
    wire: Wire<S>,
    text: (Text<S>, TextMut<S>),
    attaches: bool,
    still: bool,
}

impl<S: 'static> MailComposer<S> {
    /// The view of the draft that these functions find in the host's state. The last two find its text
    /// with [`MailDraftState::text`] and [`MailDraftState::text_mut`], because the editor of the text
    /// is a view of its own.
    pub fn new(
        state: fn(&S) -> &MailDraftState,
        state_mut: fn(&mut S) -> &mut MailDraftState,
        text: fn(&S) -> &BlockEditorState,
        text_mut: fn(&mut S) -> &mut BlockEditorState,
    ) -> MailComposer<S> {
        MailComposer {
            text: (text, text_mut),
            wire: Wire {
                get: state,
                get_mut: state_mut,
                emit: None,
            },
            attaches: false,
            still: false,
        }
    }

    /// Reports what the user wants.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, MailDraftEvent, &mut Tx) + 'static,
    ) -> MailComposer<S> {
        self.wire.emit = Some(Rc::new(f));
        self
    }

    /// Whether there is a button that adds a file.
    pub fn attaches(mut self, on: bool) -> MailComposer<S> {
        self.attaches = on;
        self
    }

    /// Leaves out what needs a host, for a story, which has none.
    #[cfg(feature = "stories")]
    pub(super) fn still(mut self) -> MailComposer<S> {
        self.still = true;
        self
    }

    /// The element. The suggestions and menus go into `layer`.
    pub fn build(self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let state = (self.wire.get)(s);
        let words = kit.ext::<MailMessages>().into_owned();
        let (layout, room) = (measures(kit), Room::new());
        let mut fields = col()
            .key(format!("{}/fields", state.key))
            .self_stretch()
            .min_w(0.0)
            .gap(layout.space.control)
            .px(layout.space.related);
        for field in MailField::ALL {
            if state.field(field).shown {
                let line = recipients::field(&self.wire, state, field, kit, &words, layer);
                fields = fields.child(line);
            }
        }
        fields = fields
            .children(self.hidden(state, kit, &words))
            .child(self.subject(state, kit, &words));
        let mut all = vec![fields, self.body(s, state, kit, layer)];
        all.extend(self.quote(state, kit, &words));
        if !state.files.is_empty() {
            all.push(self.files(state, kit, &room));
        }
        let all = col()
            .key(format!("{}/all", state.key))
            .grow(1.0)
            .min_h(0.0)
            .self_stretch()
            .gap(layout.space.related)
            .scroll(ScrollSpec::default())
            .children(all.into_iter().map(|part| part.shrink_by(0.0)));
        // What is on its way does not change any more.
        let all = if state.sends() { all.inert() } else { all };
        col()
            .key(state.key.clone())
            .role("form")
            .label(words.draft.clone())
            .grow(1.0)
            .min_h(0.0)
            .min_w(0.0)
            .self_stretch()
            .gap(layout.space.related)
            .pb(layout.space.related)
            .radius(layout.shape.panel)
            .border(layout.shape.line, kit.c.border_base)
            .fill(kit.c.bg_base)
            .child(self.bar(state, kit, &words))
            .children(self.missing(state, kit, &words))
            .child(all)
    }

    /// Sending, a file, how the draft stands, and throwing it away.
    fn bar(&self, state: &MailDraftState, kit: &Kit, words: &MailMessages) -> El {
        let layout = measures(kit);
        let key = |part: &str| format!("{}/{part}", state.key);
        let name = if state.missing == Some(Missing::Subject) {
            &words.send_anyway
        } else {
            &words.send
        };
        let sends = self.wire.clone();
        let send = Button::new(name.clone())
            .variant(ButtonVariant::Contrast)
            .press_on_return(true)
            .disabled(state.sends())
            .on_press(move |s: &mut S, tx: &mut Tx| sends.send(s, tx))
            .build(kit)
            .min_h(layout.target)
            .key(key("send"));
        let small = |part: &str, glyph, name: &str, event: MailDraftEvent| {
            let wire = self.wire.clone();
            IconButton::new(glyph)
                .variant(IconButtonVariant::Ghost)
                .help(name.to_owned())
                .press_on_return(true)
                .disabled(state.sends())
                .on_press(move |s: &mut S, tx: &mut Tx| wire.tell(s, event.clone(), tx))
                .build(kit)
                .min_h(layout.target)
                .min_w(layout.target)
                .label(name.to_owned())
                .key(key(part))
        };
        let attach = self.attaches.then(|| {
            let clip = &super::parts::CLIP;
            small("attach", clip, &words.attach, MailDraftEvent::Attach)
        });
        row()
            .key(key("bar"))
            .self_stretch()
            .items_center()
            .gap(layout.space.related)
            .padding(layout.space.related)
            .pb(0.0)
            .child(send)
            .children(attach)
            .child(
                quiet(kit, standing(state, words))
                    .key(key("status"))
                    .role("status")
                    .grow(1.0)
                    .min_w(0.0)
                    .wrap_anywhere(),
            )
            .child(small(
                "discard",
                &super::parts::TRASH,
                &words.discard,
                MailDraftEvent::Discard,
            ))
    }

    /// What the user has to do first, since they tried to send.
    fn missing(&self, state: &MailDraftState, kit: &Kit, words: &MailMessages) -> Option<El> {
        let said = match state.missing? {
            Missing::Recipient => &words.needs_recipient,
            Missing::Addresses => &words.needs_addresses,
            Missing::Files => &words.needs_files,
            Missing::Subject => &words.needs_subject,
        };
        let layout = measures(kit);
        Some(
            row()
                .key(format!("{}/missing", state.key))
                .role("alert")
                .self_stretch()
                .items_center()
                .gap(layout.space.control)
                .px(layout.space.related)
                .child(sign(kit, &glyphs::WARNING).color(kit.c.warning.icon))
                .child(quiet(kit, said.clone()).color(kit.c.text_base)),
        )
    }

    /// The buttons for the fields that few messages need.
    fn hidden(&self, state: &MailDraftState, kit: &Kit, words: &MailMessages) -> Option<El> {
        let add = |field: MailField, name: &str| {
            let get_mut = self.wire.get_mut;
            (!state.field(field).shown).then(|| {
                word_button(
                    kit,
                    format!("{}/{}/add", state.key, field.part()),
                    name.to_owned(),
                    ButtonVariant::Ghost,
                    move |s: &mut S, tx: &mut Tx| {
                        let state = get_mut(s);
                        state.field_mut(field).shown = true;
                        tx.focus(format!("{}/{}/input", state.key, field.part()), true);
                    },
                )
            })
        };
        let all = [
            add(MailField::Cc, &words.add_cc),
            add(MailField::Bcc, &words.add_bcc),
        ];
        let all: Vec<El> = all.into_iter().flatten().collect();
        let layout = measures(kit);
        // The buttons stand below the fields, behind the words before them.
        let words = layout.size.row * WORD;
        (!all.is_empty()).then(|| {
            row()
                .key(format!("{}/more", state.key))
                .pl(words)
                .gap(layout.space.related)
                .children(all)
        })
    }

    fn subject(&self, state: &MailDraftState, kit: &Kit, words: &MailMessages) -> El {
        let (edits, wire) = (self.wire.get_mut, self.wire.clone());
        let field = TextInput::new(&state.subject)
            .label(words.subject.clone())
            .width(None)
            .on_edit(move |s: &mut S| &mut edits(s).subject)
            .on_change(move |s: &mut S, tx: &mut Tx| {
                let subject = &mut (wire.get_mut)(s).subject;
                let kept = line(&subject.text);
                if kept != subject.text {
                    let end = kept.len();
                    subject.replace_text(kept);
                    subject.set_selection(end, end);
                }
                wire.changed(s, tx);
            })
            .build(kit)
            .key(format!("{}/subject", state.key));
        labelled(kit, &words.subject, field)
    }

    fn body(&self, s: &S, state: &MailDraftState, kit: &Kit, layer: &mut Vec<El>) -> El {
        let layout = measures(kit);
        if self.still {
            return col().grow(1.0);
        }
        let wire = self.wire.clone();
        let (text, text_mut) = self.text;
        let editor = BlockEditor::new(text, text_mut)
            .save_button(false)
            .image_button(false)
            // Lines of tools would leave a phone no room for the text.
            .stacked(kit.touch_controls())
            .on_event(move |s: &mut S, event, tx| match event {
                BlockEditorEvent::Changed => wire.changed(s, tx),
                BlockEditorEvent::Save { request, .. } => {
                    // Saving is for the whole draft.
                    let state = (wire.get_mut)(s);
                    let _ = state.body.saved(request);
                    let version = state.version();
                    wire.tell(s, MailDraftEvent::Save(version), tx);
                }
                BlockEditorEvent::Link(target) => wire.tell(s, MailDraftEvent::Link(target), tx),
                _ => {}
            })
            .build(s, kit, layer);
        col()
            .key(format!("{}/body", state.key))
            .grow(1.0)
            .shrink_by(0.0)
            .min_h(layout.size.row * BODY)
            .self_stretch()
            // The editor is filled and would cover the edge.
            .px(layout.shape.line)
            .child(editor)
    }

    /// The text that the message answers, folded.
    fn quote(&self, state: &MailDraftState, kit: &Kit, words: &MailMessages) -> Option<El> {
        let quote = state.quote.as_ref()?;
        let layout = measures(kit);
        let key = |part: &str| format!("{}/quoted/{part}", state.key);
        let name = if quote.shown {
            &words.quote_hide
        } else {
            &words.quote_show
        };
        let (folds, leaves) = (self.wire.get_mut, self.wire.clone());
        let buttons = (!self.still).then(|| {
            let fold = word_button(
                kit,
                key("fold"),
                name.clone(),
                ButtonVariant::Ghost,
                move |s: &mut S, _| {
                    if let Some(quote) = &mut folds(s).quote {
                        quote.shown = !quote.shown;
                    }
                },
            );
            let leave = word_button(
                kit,
                key("leave"),
                words.quote_remove.clone(),
                ButtonVariant::Ghost,
                move |s: &mut S, tx: &mut Tx| {
                    (leaves.get_mut)(s).quote = None;
                    leaves.changed(s, tx);
                },
            );
            row()
                .flex_wrap()
                .gap(layout.space.related)
                .child(fold.expanded(quote.shown))
                .child(leave)
        });
        let text = quote.shown.then(|| {
            let wire = self.wire.clone();
            // A picture in an old message is as foreign as in a new one.
            let none = |_: &str| None;
            let open = move |s: &mut S, target: LinkTarget, tx: &mut Tx| {
                wire.tell(s, MailDraftEvent::Link(target), tx);
            };
            col()
                .key(key("scroll"))
                .self_stretch()
                .max_h(layout.size.row * QUOTE)
                .scroll(ScrollSpec::default())
                .px(layout.space.panel)
                .child(document::letter(&quote.text, kit, none, open).w_full())
        });
        Some(
            col()
                .key(format!("{}/quoted", state.key))
                .self_stretch()
                .gap(layout.space.control)
                .px(layout.space.related)
                .children(buttons)
                .children(text),
        )
    }

    fn files(&self, state: &MailDraftState, kit: &Kit, room: &Room) -> El {
        let layout = measures(kit);
        let mut strip = AttachmentStrip::new(format!("{}/files", state.key), &state.files);
        if !self.still {
            let wire = self.wire.clone();
            strip = strip
                .removes(true)
                .retries(true)
                .on_event(move |s: &mut S, event, tx| match event {
                    AttachmentEvent::Removed(file) => {
                        wire.tell(s, MailDraftEvent::FileRemoved(file), tx);
                    }
                    AttachmentEvent::Retried(file) => {
                        wire.tell(s, MailDraftEvent::FileRetried(file), tx);
                    }
                    _ => {}
                });
        }
        col()
            .key(format!("{}/files/scroll", state.key))
            .self_stretch()
            .max_h(layout.size.row * FILES)
            .scroll(ScrollSpec::default())
            .px(layout.space.related)
            .child(strip.build_within(kit, room))
    }
}

/// How the draft stands, in words.
fn standing(state: &MailDraftState, words: &MailMessages) -> String {
    let failed = |template: &str, reason: &str| fill(template, &[("reason", &said(reason))]);
    match &state.status {
        MailDraftStatus::New => String::new(),
        MailDraftStatus::Unsaved => words.unsaved.clone(),
        MailDraftStatus::Saving => words.saving.clone(),
        MailDraftStatus::Saved(None) => words.saved.clone(),
        MailDraftStatus::Saved(Some(at)) => {
            let times = MailList::new(state.zone.clone());
            let time = super::parts::Times::time(words, &times, *at);
            fill(&words.saved_at, &[("time", &time)])
        }
        MailDraftStatus::SaveFailed(reason) => failed(&words.save_failed, reason),
        MailDraftStatus::Sending => words.sending.clone(),
        MailDraftStatus::SendFailed(reason) => failed(&words.send_failed, reason),
    }
}

/// A field with its word before it.
pub(super) fn labelled(kit: &Kit, word: &str, field: El) -> El {
    let layout = measures(kit);
    row()
        .self_stretch()
        .min_w(0.0)
        .items_start()
        .gap(layout.space.control)
        .child(
            row()
                .w(layout.size.row * WORD - layout.space.control)
                .h(layout.target.max(layout.size.row))
                .items_center()
                .child(
                    text(word.to_owned())
                        .readable(kit)
                        .font(kit.ty.small)
                        .color(kit.c.text_muted)
                        .single_line()
                        .truncate()
                        .a11y_hidden(),
                ),
        )
        .child(field.grow(1.0).w(0.0).min_w(0.0))
}
