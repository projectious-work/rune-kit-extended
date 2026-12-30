//! `Conversation`: the messages and the field for the next one.

use std::fmt;
use std::rc::Rc;

use rune::{El, GrowthSpec, ScrollPos, ScrollSpec, Tx, col, row};
use rune_kit::{ButtonVariant, Kit};

use super::answer::message;
use super::composer::composer;
use super::message::AttachedFile;
use super::parts::word_button;
use super::state::ConversationState;
use crate::model::base::Id;
use crate::model::base::effort::Room;
use crate::view::document::LinkTarget;
use crate::view::messages::AssistantMessages;
use crate::view::patterns::StatePanel;
use crate::view::tokens::measures;

/// What the user wants. The host does it, or not. Its debug output does not contain what the user
/// wrote or where a link leads.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConversationEvent {
    /// A question to the service. The field is empty again; the host adds the question with
    /// [`ConversationState::ask`] and starts an answer.
    Send {
        /// What the user wrote, without white space around it.
        text: String,
        /// The files that go with it.
        files: Vec<AttachedFile>,
    },
    /// End the running answer. The host tells the service, then calls [`ConversationState::finish`].
    Stop,
    /// Ask for this answer again.
    Retry(Id),
    /// Let the user choose a file, then call [`ConversationState::attach`].
    Attach,
    /// The user activated a link of an answer. The address comes from a stranger: show it, or ask
    /// first.
    Link {
        /// The answer with the link.
        answer: Id,
        /// Where it leads.
        target: LinkTarget,
    },
    /// Show all of a source.
    Source {
        /// The answer that rests on it.
        answer: Id,
        /// The source.
        source: Id,
    },
}

impl fmt::Debug for ConversationEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConversationEvent::Send { text, files } => f
                .debug_struct("Send")
                .field("bytes", &text.len())
                .field("files", &files.len())
                .finish(),
            ConversationEvent::Stop => f.write_str("Stop"),
            ConversationEvent::Retry(id) => f.debug_tuple("Retry").field(id).finish(),
            ConversationEvent::Attach => f.write_str("Attach"),
            ConversationEvent::Link { answer, .. } => f
                .debug_struct("Link")
                .field("answer", answer)
                .finish_non_exhaustive(),
            ConversationEvent::Source { answer, source } => f
                .debug_struct("Source")
                .field("answer", answer)
                .field("source", source)
                .finish(),
        }
    }
}

type Handler<S> = Rc<dyn Fn(&mut S, ConversationEvent, &mut Tx)>;

/// Finds the state in the host and tells the host what the user wants.
pub(super) struct Link<S> {
    pub(super) get: fn(&S) -> &ConversationState,
    pub(super) get_mut: fn(&mut S) -> &mut ConversationState,
    emit: Option<Handler<S>>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Self {
        Link {
            get: self.get,
            get_mut: self.get_mut,
            emit: self.emit.clone(),
        }
    }
}

impl<S: 'static> Link<S> {
    pub(super) fn listens(&self) -> bool {
        self.emit.is_some()
    }

    pub(super) fn tell(&self, s: &mut S, event: ConversationEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }
}

pub(super) fn scroll_key(key: &str) -> String {
    format!("{key}/messages")
}

/// Rows from the end at which the view still counts as being there.
const NEAR: f32 = 1.0;

/// The height of a message before it was drawn once, in rows.
const HEIGHT: f32 = 4.0;

/// A conversation with an AI service of the host. It stays at the newest words until the user looks
/// back. It fills the room that its parent gives it.
///
/// ```
/// # use rune_kit_extended::view::assistant::{AnswerEnd, Conversation, ConversationEvent};
/// # use rune_kit_extended::view::assistant::{ConversationLimits, ConversationState};
/// # use rune_kit_extended::rune_kit::Kit;
/// struct App {
///     chat: ConversationState,
/// }
/// let mut app = App { chat: ConversationState::new("chat", ConversationLimits::default()) };
/// app.chat.ask("1", "Which orders are late?", Vec::new())?;
/// app.chat.begin("2")?;
/// // The host passes on each part as the service sends it.
/// app.chat.append("Two orders are **late**.")?;
/// app.chat.finish(AnswerEnd::Done);
/// let element = Conversation::new(|app: &App| &app.chat, |app: &mut App| &mut app.chat)
///     .on_event(|_app, event, _| {
///         if let ConversationEvent::Send { .. } = event {
///             // Add the question, begin an answer and ask the service.
///         }
///     })
///     .build(&app, &Kit::neutral(false));
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct Conversation<S> {
    link: Link<S>,
    approval: Option<El>,
    attaches: bool,
    still: bool,
}

impl<S: 'static> Conversation<S> {
    /// The view of the conversation that these functions find in the host's state.
    pub fn new(
        state: fn(&S) -> &ConversationState,
        state_mut: fn(&mut S) -> &mut ConversationState,
    ) -> Conversation<S> {
        Conversation {
            link: Link {
                get: state,
                get_mut: state_mut,
                emit: None,
            },
            approval: None,
            attaches: false,
            still: false,
        }
    }

    /// Reports what the user wants.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, ConversationEvent, &mut Tx) + 'static,
    ) -> Conversation<S> {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// Shows actions that wait for the user below the messages, apart from the words of the agent:
    /// the element of an [`ActionApproval`](crate::view::patterns::ActionApproval).
    pub fn approval(mut self, approval: Option<El>) -> Conversation<S> {
        self.approval = approval;
        self
    }

    /// Whether the user can add files.
    pub fn attaches(mut self, on: bool) -> Conversation<S> {
        self.attaches = on;
        self
    }

    /// Builds every message and takes no input, for a story, which has no host.
    #[cfg(feature = "stories")]
    pub(super) fn still(mut self) -> Conversation<S> {
        self.still = true;
        self
    }

    /// The element.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let messages = kit.ext::<AssistantMessages>();
        let layout = measures(kit);
        let state = (self.link.get)(s);
        let empty = state.messages().is_empty() && self.approval.is_none();
        let main = if empty {
            let panel = StatePanel::empty(format!("{}/empty", state.key))
                .title(messages.empty.clone())
                .detail(messages.empty_detail.clone());
            col()
                .key(format!("{}/start", state.key))
                .grow(1.0)
                .min_h(0.0)
                .self_stretch()
                .child(panel.build(kit))
        } else {
            list(&self.link, s, (self.approval, self.still), kit, &messages)
        };
        let newest = (!state.following && !empty).then(|| {
            let scroll = scroll_key(&state.key);
            let button = word_button(
                kit,
                format!("{}/newest", state.key),
                messages.newest.clone(),
                ButtonVariant::Neutral,
                move |_: &mut S, tx: &mut Tx| tx.scroll_to_bottom(scroll.clone()),
            );
            row()
                .key(format!("{}/back", state.key))
                .self_stretch()
                .justify_center()
                .child(button)
        });
        // Its own key: the focus stays in the field when the first message comes.
        let below = col()
            .key(format!("{}/below", state.key))
            .w_full()
            .max_w(layout.size.reading)
            .gap(layout.space.related)
            .children(newest)
            .child(composer(&self.link, state, self.attaches, kit, &messages));
        col()
            .key(state.key.clone())
            .grow(1.0)
            .min_h(0.0)
            .min_w(0.0)
            .self_stretch()
            .items_center()
            .gap(layout.space.group)
            .child(main)
            .child(below)
    }
}

/// The messages, of which only those in view are built, and what waits for the user.
fn list<S: 'static>(
    link: &Link<S>,
    s: &S,
    (approval, still): (Option<El>, bool),
    kit: &Kit,
    messages: &AssistantMessages,
) -> El {
    let layout = measures(kit);
    let state = (link.get)(s);
    let count = state.messages().len();
    let near = layout.size.row * NEAR;
    let (keys, builds, scrolls) = (link.clone(), link.clone(), link.clone());
    let (texts, kit_of_rows) = (messages.clone(), kit.clone());
    let room = Room::new();
    let one = move |s: &S, at: usize| {
        let state = (builds.get)(s);
        let Some(of) = state.messages().get(at) else {
            return col();
        };
        message(&builds, of, (&kit_of_rows, &room), &texts).position_in_set(at + 1, count)
    };
    let rows = col().w_full().gap(layout.space.section);
    let rows = if still {
        rows.children((0..count).map(|at| one(s, at)))
    } else {
        rows.growth(GrowthSpec::default()).virtual_rows(
            count,
            layout.size.row * HEIGHT,
            move |s: &S, at| {
                let state = (keys.get)(s);
                match state.messages().get(at) {
                    Some(message) => message.text_key().into(),
                    None => format!("{}/gone/{at}", state.key).into(),
                }
            },
            one,
        )
    };
    let list = col()
        .key(scroll_key(&state.key))
        .role("feed")
        .label(messages.conversation.clone())
        .focusable(true)
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .scroll(ScrollSpec::stick_bottom())
        .child(
            col().w_full().items_center().child(
                col()
                    .w_full()
                    .max_w(layout.size.reading)
                    .gap(layout.space.section)
                    .padding(layout.ring())
                    .child(rows)
                    .children(approval),
            ),
        );
    if still {
        return list;
    }
    list.on_scroll_offset_state(move |s: &mut S, at: ScrollPos, tx| {
        if !(scrolls.get_mut)(s).scrolled(at, near) {
            tx.live_only();
        }
    })
}
