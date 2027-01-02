//! The column with the conversations.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, GrowthSpec, ScrollSpec, Tx, TxHandler, col, text};
use rune_kit::{Kit, SegmentedControl};

use super::card::{Cards, Form};
use super::state::{CommentFilter, CommentsState, Work};
use crate::model::base::effort::Room;
use crate::model::base::{Id, RequestId};
use crate::view::messages::CommentMessages;
use crate::view::tokens::{caption, measures, segments, text_roles};

/// What the user did. A request that changes something waits for [`CommentsState::done`] or
/// [`CommentsState::failed`].
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CommentEvent {
    /// Wrote the first comment about the place that [`CommentsState::start`] named.
    Add {
        /// What the answer names.
        request: RequestId,
        /// The words.
        text: String,
    },
    /// Answered in a conversation.
    Reply {
        /// What the answer names.
        request: RequestId,
        /// The conversation.
        thread: Id,
        /// The words.
        text: String,
    },
    /// Changed the text of a comment.
    Edit {
        /// What the answer names.
        request: RequestId,
        /// The conversation.
        thread: Id,
        /// The comment.
        comment: Id,
        /// The new words.
        text: String,
    },
    /// Confirmed that a comment shall go; with the first one the whole conversation.
    Delete {
        /// What the answer names.
        request: RequestId,
        /// The conversation.
        thread: Id,
        /// The comment.
        comment: Id,
    },
    /// Said that a conversation is done, or that it goes on.
    Resolve {
        /// What the answer names.
        request: RequestId,
        /// The conversation.
        thread: Id,
        /// Whether it is done.
        resolved: bool,
    },
    /// Opened a conversation. The host shows its place.
    Opened(Id),
    /// Closed the field for a new comment. The host takes the mark of its place away.
    Discarded,
}

impl std::fmt::Debug for CommentEvent {
    /// Without the words, which may be confidential.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (name, request) = match self {
            CommentEvent::Add { request, .. } => ("Add", request),
            CommentEvent::Reply { request, .. } => ("Reply", request),
            CommentEvent::Edit { request, .. } => ("Edit", request),
            CommentEvent::Delete { request, .. } => ("Delete", request),
            CommentEvent::Resolve { request, .. } => ("Resolve", request),
            CommentEvent::Opened(id) => return f.debug_tuple("Opened").field(id).finish(),
            CommentEvent::Discarded => return f.write_str("Discarded"),
        };
        f.debug_tuple(name).field(request).finish()
    }
}

type Handler<S> = Rc<dyn Fn(&mut S, CommentEvent, &mut Tx)>;

/// The functions through which the handlers reach the host.
pub(super) struct Link<S> {
    pub(super) state: Rc<dyn Fn(&S) -> &CommentsState>,
    pub(super) state_mut: Rc<dyn Fn(&mut S) -> &mut CommentsState>,
    pub(super) emit: Option<Handler<S>>,
    /// A picture for a story: it shows every control, and none does anything.
    pub(super) still: bool,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            state: Rc::clone(&self.state),
            state_mut: Rc::clone(&self.state_mut),
            emit: self.emit.clone(),
            still: self.still,
        }
    }
}

impl<S: 'static> Link<S> {
    /// Whether the user can write, or it looks so.
    pub(super) fn writes(&self) -> bool {
        self.still || self.emit.is_some()
    }

    pub(super) fn press(&self, f: impl Fn(&mut S, &mut Tx) + 'static) -> TxHandler {
        if self.still {
            TxHandler::any(|_| {})
        } else {
            TxHandler::new(f)
        }
    }

    pub(super) fn emit(&self, s: &mut S, event: CommentEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    /// Sends what stands in the field of the work.
    pub(super) fn send(&self, s: &mut S, work: &Work, tx: &mut Tx) {
        let state = (self.state_mut)(s);
        let Some(edit) = state.field(work) else {
            return;
        };
        let text = edit.text.trim().to_owned();
        if self.emit.is_none() || text.is_empty() || state.too_long(edit) {
            return;
        }
        let Some(request) = state.begin(work.clone()) else {
            return;
        };
        // A field that goes away must not leave the focus to another one, such as the document.
        match work {
            Work::Add => tx.focus(state.scroll_key(), tx.by_keys()),
            Work::Edit(thread, _) => tx.focus(state.open_key(thread), tx.by_keys()),
            _ => {}
        }
        let event = match work.clone() {
            Work::Add => CommentEvent::Add { request, text },
            Work::Reply(thread) => CommentEvent::Reply {
                request,
                thread,
                text,
            },
            Work::Edit(thread, comment) => CommentEvent::Edit {
                request,
                thread,
                comment,
                text,
            },
            Work::Delete(..) | Work::Resolve(_) => return,
        };
        self.emit(s, event, tx);
    }

    /// Closes the field of the work, and forgets what stands in it.
    pub(super) fn leave(&self, s: &mut S, work: &Work, tx: &mut Tx) {
        let state = (self.state_mut)(s);
        if state.is_waiting(work) {
            return;
        }
        match work {
            Work::Add => {
                state.draft = None;
                tx.focus(state.scroll_key(), tx.by_keys());
                self.emit(s, CommentEvent::Discarded, tx);
            }
            Work::Edit(thread, comment) => {
                state.close_edit(thread, comment);
                tx.focus(state.open_key(thread), tx.by_keys());
            }
            Work::Reply(_) => {
                if let Some(edit) = state.field_mut(work) {
                    edit.clear();
                }
            }
            Work::Delete(thread, _) => {
                state.asking = None;
                tx.focus(state.open_key(thread), tx.by_keys());
            }
            Work::Resolve(_) => {}
        }
    }

    pub(super) fn open(&self, s: &mut S, id: &Id, tx: &mut Tx) {
        let state = (self.state_mut)(s);
        let failed = state.failed_elsewhere().is_some();
        state.open(id);
        if failed && state.failed_elsewhere().is_none() {
            // The button that led here is gone.
            tx.focus(state.open_key(id), tx.by_keys());
            tx.scroll_into_view_in(state.scroll_key(), state.thread_key(id));
        }
        self.emit(s, CommentEvent::Opened(id.clone()), tx);
    }
}

/// Conversations about places in a document or a record: a column with a card for each. The host
/// stores them and does what a [`CommentEvent`] asks for or not.
///
/// ```
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::comments::{CommentEvent, Comments, CommentsState};
/// struct App {
///     comments: CommentsState,
/// }
/// let app = App {
///     comments: CommentsState::new("comments"),
/// };
/// let element = Comments::new(|app: &App| &app.comments, |app: &mut App| &mut app.comments)
///     .on_event(|app, event, _| {
///         if let CommentEvent::Reply { request, .. } = event {
///             // Here the host stores the answer and shows it with `set_threads`.
///             let _ = app.comments.done(request);
///         }
///     })
///     .build(&app, &Kit::neutral(false));
/// ```
#[must_use = "build gives the element"]
pub struct Comments<S> {
    link: Link<S>,
    titled: bool,
}

impl<S: 'static> Comments<S> {
    /// The conversations in the state that the host keeps.
    pub fn new(
        state: impl Fn(&S) -> &CommentsState + 'static,
        state_mut: impl Fn(&mut S) -> &mut CommentsState + 'static,
    ) -> Comments<S> {
        Comments {
            link: Link {
                state: Rc::new(state),
                state_mut: Rc::new(state_mut),
                emit: None,
                still: false,
            },
            titled: true,
        }
    }

    /// The conversations as a picture.
    #[cfg(all(feature = "editors-base", feature = "stories"))]
    pub(super) fn still(mut self) -> Comments<S> {
        self.link.still = true;
        self
    }

    /// Leaves out the title, for a panel that has one.
    pub fn untitled(mut self) -> Comments<S> {
        self.titled = false;
        self
    }

    /// Reports what the user did. Without it the conversations can only be read.
    pub fn on_event(mut self, f: impl Fn(&mut S, CommentEvent, &mut Tx) + 'static) -> Comments<S> {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// The element, which takes the size its parent gives it.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let state = (self.link.state)(s);
        self.draw(state, kit)
    }

    pub(super) fn draw(self, state: &CommentsState, kit: &Kit) -> El {
        let messages = kit.ext::<CommentMessages>();
        let layout = measures(kit);
        let line = layout.shape.line_strong;
        let cards = Cards {
            link: self.link.clone(),
            kit: kit.clone(),
            room: std::rc::Rc::new(Room::new()),
        };
        let draft = state.draft.as_ref().filter(|_| self.link.writes());
        let draft = draft.map(|draft| {
            let form = Form {
                work: Work::Add,
                key: format!("{}/new", state.key),
                name: &messages.add,
                send: &messages.add,
                leaves: true,
                lead: None,
            };
            cards
                .frame(true)
                .key(format!("{}/draft", state.key))
                .child(cards.about(&draft.about))
                .children(cards.form(state, form))
        });
        let shown = state.shown();
        let empty = (shown.is_empty() && draft.is_none()).then(|| {
            let words = match state.filter {
                CommentFilter::Open => &messages.none_open,
                CommentFilter::Resolved => &messages.none_resolved,
                CommentFilter::All => &messages.none,
            };
            text(words.clone())
                .readable(kit)
                .key(format!("{}/empty", state.key))
                .role("status")
                .label(words.clone())
                .font(caption(kit))
                .color(kit.c.text_muted)
                .wrap()
        });
        col()
            .key(state.key.clone())
            .role("group")
            .label(messages.title.clone())
            .grow(1.0)
            .min_w(0.0)
            .min_h(0.0)
            .self_stretch()
            .child(self.head(state, kit))
            .child(
                col()
                    .key(state.scroll_key())
                    .grow(1.0)
                    .min_h(0.0)
                    .self_stretch()
                    .scroll(ScrollSpec::default())
                    .role("region")
                    .label(messages.title.clone())
                    .focusable(true)
                    .focus_ring(line, -line, kit.c.border_focus)
                    .child(
                        col()
                            .w_full()
                            .px(layout.space.group)
                            .pb(layout.space.group)
                            .gap(layout.space.group)
                            .children(cards.failed(state))
                            .children(draft)
                            .children(empty)
                            .child(self.list(state, cards, shown)),
                    ),
            )
    }

    fn head(&self, state: &CommentsState, kit: &Kit) -> El {
        let messages = kit.ext::<CommentMessages>();
        let layout = measures(kit);
        let roles = text_roles(kit);
        let filters = [
            (CommentFilter::Open, &messages.open),
            (CommentFilter::Resolved, &messages.resolved),
            (CommentFilter::All, &messages.all),
        ];
        let names = filters.map(|(_, name)| name);
        let at = filters.iter().position(|(f, _)| *f == state.filter);
        let state_mut = Rc::clone(&self.link.state_mut);
        let mut choice = SegmentedControl::new(&names, at)
            .key(format!("{}/filter", state.key))
            .label(messages.filter.clone())
            .width(None);
        if !self.link.still {
            let filters = filters.map(|(filter, _)| filter);
            choice = choice.on_pick(move |s: &mut S, at, _| {
                if let Some(filter) = filters.get(at) {
                    state_mut(s).set_filter(*filter);
                }
            });
        }
        // The panel of the title already has room above.
        let above = if self.titled { layout.space.group } else { 0.0 };
        col()
            .self_stretch()
            .padding(layout.space.group)
            .pt(above)
            .gap(layout.space.related)
            .children(self.titled.then(|| {
                text(messages.title.clone())
                    .readable(kit)
                    .role("heading")
                    .label(messages.title.clone())
                    .font(roles.style(roles.h3))
                    .color(kit.c.text_base)
            }))
            .child(choice.build(&segments(kit)))
    }

    /// The cards, of which only those in view are built.
    fn list(&self, state: &CommentsState, cards: Cards<S>, shown: Vec<usize>) -> El {
        let gap = measures(&cards.kit).space.group;
        if self.link.still {
            return col()
                .w_full()
                .gap(gap)
                .children(shown.into_iter().map(|at| cards.card(state, at)));
        }
        let of = Rc::clone(&self.link.state);
        let keys = Rc::clone(&of);
        let count = shown.len();
        let shown = Rc::new(shown);
        let places = Rc::clone(&shown);
        col()
            .key(format!("{}/list", state.key))
            .w_full()
            .gap(gap)
            .growth(GrowthSpec::default())
            .virtual_rows_version(state.version)
            .virtual_rows(
                count,
                gap,
                move |s: &S, at| {
                    let state = keys(s);
                    let thread = places.get(at).and_then(|at| state.threads.get(*at));
                    match thread {
                        Some(thread) => state.thread_key(&thread.id).into(),
                        None => format!("{}/gone/{at}", state.key).into(),
                    }
                },
                move |s: &S, at| cards.card(of(s), shown.get(at).copied().unwrap_or(usize::MAX)),
            )
    }
}
