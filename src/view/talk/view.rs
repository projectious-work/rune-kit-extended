//! `TalkView`: a conversation with its field.

use std::fmt;
use std::rc::Rc;

use rune::{El, Tx, col, icon, row, text};
use rune_kit::{ButtonVariant, Kit, glyphs};

use super::act::Link;
use super::actions::overlay;
use super::composer::{Labels, Pen, field_key};
use super::draft::DraftEvent;
use super::parts::{joined_names, named, quiet, sign_button, start, word_button};
use super::rows::{list, scroll_key};
use super::signs::{REPLY, TalkSign};
use super::state::TalkState;
use crate::model::base::effort::Room;
use crate::model::base::{Id, Person};
use crate::model::form::Attachment;
use crate::model::talk::TalkText;
use crate::view::messages::{TalkMessages, Written, fill};
use crate::view::patterns::{AttachmentEvent, StatePanel};
use crate::view::tokens::{Readable, measures};

/// What the user wants in a conversation. The host does it, or not. Its debug output contains
/// neither what someone wrote nor where a link leads.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub enum TalkEvent {
    /// A new message. The field is empty again; the host adds the message with
    /// [`TalkState::push`], at first as one that is being sent.
    Send {
        /// The words without white space around them.
        text: TalkText,
        /// The message that it answers.
        reply: Option<Id>,
        /// The files that go with it, all of them ready.
        files: Vec<Attachment>,
    },
    /// Other words for a message that was sent.
    Edit {
        /// The message.
        message: Id,
        /// All of its words.
        text: TalkText,
    },
    /// Send a message again that failed.
    Retry(Id),
    /// Give up a message that failed.
    Discard(Id),
    /// Delete a message. The user has confirmed it.
    Delete(Id),
    /// Give a message a sign, or take it back.
    React {
        /// The message.
        message: Id,
        /// The sign.
        sign: Id,
        /// Whether the user gives it.
        on: bool,
    },
    /// Show the thread of a message.
    Thread(Id),
    /// Show a message that is not loaded: load what is around it, then call [`TalkState::show`].
    Show(Id),
    /// The user pressed a web address. It comes from a stranger: show it, or ask first.
    Link {
        /// The message with the address.
        message: Id,
        /// Where it leads.
        address: String,
    },
    /// The user pressed the name of a person or a thing.
    Mention {
        /// The message with the name.
        message: Id,
        /// Whom or what it means.
        target: Id,
    },
    /// What the user wants with a file of a message.
    File {
        /// The message.
        message: Id,
        /// Which file and what.
        event: AttachmentEvent,
    },
    /// Load the page before the first message, then call [`TalkState::prepend`] or
    /// [`TalkState::older_failed`].
    Older,
    /// This message of someone else is in view for the first time. It comes for the newest one only;
    /// those before it count as read too. Whether the window is in front, the host knows.
    Seen(Id),
    /// What the user does in the field.
    Draft(DraftEvent),
    /// Go back, from a thread to its conversation or from that to the list.
    Back,
}

impl fmt::Debug for TalkEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut of = |name: &str, id: &Id| f.debug_tuple(name).field(id).finish();
        match self {
            TalkEvent::Send { text, reply, files } => f
                .debug_struct("Send")
                .field("bytes", &text.text.len())
                .field("reply", reply)
                .field("files", &files.len())
                .finish(),
            TalkEvent::Edit { message, .. } => of("Edit", message),
            TalkEvent::Retry(id) => of("Retry", id),
            TalkEvent::Discard(id) => of("Discard", id),
            TalkEvent::Delete(id) => of("Delete", id),
            TalkEvent::React { message, sign, on } => f
                .debug_struct("React")
                .field("message", message)
                .field("sign", sign)
                .field("on", on)
                .finish(),
            TalkEvent::Thread(id) => of("Thread", id),
            TalkEvent::Show(id) => of("Show", id),
            TalkEvent::Link { message, .. } => of("Link", message),
            TalkEvent::Mention { message, .. } => of("Mention", message),
            TalkEvent::File { message, event } => f
                .debug_struct("File")
                .field("message", message)
                .field("event", event)
                .finish(),
            TalkEvent::Older => f.write_str("Older"),
            TalkEvent::Seen(id) => of("Seen", id),
            TalkEvent::Draft(event) => f.debug_tuple("Draft").field(event).finish(),
            TalkEvent::Back => f.write_str("Back"),
        }
    }
}

/// A conversation between people: its messages and the field for the next one. It fills the room
/// that its parent gives it and stays at the newest message until the user scrolls up.
///
/// A thread is a second view with a state of its own.
///
/// ```
/// # use rune_kit_extended::model::base::{Id, Person};
/// # use rune_kit_extended::model::talk::{SendState, TalkMessage};
/// # use rune_kit_extended::model::time::{Instant, Zone};
/// # use rune_kit_extended::view::talk::{TalkEvent, TalkLimits, TalkState, TalkView};
/// # use rune_kit_extended::rune_kit::Kit;
/// struct App {
///     talk: TalkState,
/// }
/// let (me, limits) = (Id::new("me"), TalkLimits::default());
/// let mut app = App { talk: TalkState::new("talk", me, Zone::utc(), limits) };
/// let ann = Person::new(Id::new("ann"), "Ann Lee");
/// let first = TalkMessage::new("1", ann, Instant::EPOCH, "Is the offer out?");
/// app.talk.set_messages(vec![first], false)?;
/// let mut layer = Vec::new();
/// let element = TalkView::new(|app: &App| &app.talk, |app: &mut App| &mut app.talk)
///     .on_event(|app, event, _| {
///         if let TalkEvent::Send { text, .. } = event {
///             let me = Person::new(Id::new("me"), "Bob Kim");
///             let own = TalkMessage::new("2", me, Instant::EPOCH, text);
///             // Add it at once, then tell the service and replace it by what came of it.
///             let _ = app.talk.push(own.state(SendState::Sending));
///         }
///     })
///     .build(&app, &Kit::neutral(false), &mut layer);
/// // The host mounts `layer` over its window: menus and suggestions are in it.
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct TalkView<S> {
    link: Link<S>,
    title: Option<(String, String)>,
    back: bool,
    tools: Option<El>,
    standard: bool,
    writes: bool,
}

impl<S: 'static> TalkView<S> {
    /// The view of the conversation that these functions find in the host's state.
    pub fn new(
        state: fn(&S) -> &TalkState,
        state_mut: fn(&mut S) -> &mut TalkState,
    ) -> TalkView<S> {
        TalkView {
            link: Link {
                get: state,
                get_mut: state_mut,
                emit: None,
                signs: Rc::new([]),
                names: Rc::new([]),
                picture: None,
                threads: false,
                attaches: false,
                still: false,
            },
            title: None,
            back: false,
            tools: None,
            standard: true,
            writes: true,
        }
    }

    /// Reports what the user wants. Without it the view only shows.
    pub fn on_event(mut self, f: impl Fn(&mut S, TalkEvent, &mut Tx) + 'static) -> TalkView<S> {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// A line above the messages with the name of the conversation, and what it is about.
    pub fn title(mut self, title: impl Into<String>, detail: impl Into<String>) -> TalkView<S> {
        self.title = Some((title.into(), detail.into()));
        self
    }

    /// Whether the line above has a button that goes back.
    pub fn back(mut self, on: bool) -> TalkView<S> {
        self.back = on;
        self
    }

    /// Own controls at the end of the line above.
    pub fn tools(mut self, tools: El) -> TalkView<S> {
        self.tools = Some(tools);
        self
    }

    /// Whether the menu of a message offers to answer in a thread.
    pub fn threads(mut self, on: bool) -> TalkView<S> {
        self.link.threads = on;
        self
    }

    /// Whether the user can add files.
    pub fn attaches(mut self, on: bool) -> TalkView<S> {
        self.link.attaches = on;
        self
    }

    /// Whether there is a field for a message. Without it the user only reads.
    pub fn writes(mut self, on: bool) -> TalkView<S> {
        self.writes = on;
        self
    }

    /// Behind which signs the host suggests people and things, such as `@` and `#`.
    pub fn suggests(mut self, signs: impl IntoIterator<Item = char>) -> TalkView<S> {
        self.link.names = signs.into_iter().collect();
        self
    }

    /// The signs to choose from, instead of [`TalkSign::standard`]. Without any there are no
    /// reactions to give.
    pub fn signs(mut self, signs: impl IntoIterator<Item = TalkSign>) -> TalkView<S> {
        self.link.signs = signs.into_iter().collect();
        self.standard = false;
        self
    }

    /// The picture of a person, as wide and high as the number says. The host makes it round. For someone without one their
    /// first letters stand on their color.
    pub fn picture(
        mut self,
        picture: impl Fn(&Person, f32) -> Option<El> + 'static,
    ) -> TalkView<S> {
        self.link.picture = Some(Rc::new(picture));
        self
    }

    /// Builds every message and takes no input, for a story, which has no host.
    #[cfg(feature = "stories")]
    pub(super) fn still(mut self) -> TalkView<S> {
        self.link.still = true;
        self
    }

    /// The element. Menus and suggestions go into `layer`, which the host mounts over its view.
    pub fn build(mut self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        if self.standard {
            self.link.signs = TalkSign::standard(kit).into();
        }
        let messages = kit.ext::<TalkMessages>();
        let layout = measures(kit);
        let state = (self.link.get)(s);
        overlay(&self.link, state, (kit, &messages), layer);
        let main = if state.rows.is_empty() {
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
            list(&self.link, s, kit, &messages)
        };
        let head = self.head(state, kit, &messages);
        let newest = (!state.following && !state.rows.is_empty())
            .then(|| newest(&self.link, state, kit, &messages));
        let field = self
            .writes
            .then(|| self.field(state, kit, &messages, layer));
        // Its own key: the focus stays in the field when the first message comes.
        let below = col()
            .key(format!("{}/foot", state.key))
            .self_stretch()
            .gap(layout.space.control)
            .children(newest)
            .child(typing(state, kit, &messages))
            .children(field);
        col()
            .key(state.key.clone())
            .grow(1.0)
            .min_h(0.0)
            .min_w(0.0)
            .self_stretch()
            .gap(layout.space.related)
            .children(head)
            .child(main)
            .child(below)
    }

    fn head(&mut self, state: &TalkState, kit: &Kit, messages: &TalkMessages) -> Option<El> {
        let (title, detail) = self.title.take()?;
        let layout = measures(kit);
        let back = self.back.then(|| {
            let sign = (&glyphs::CHEVRON_LEFT, messages.back.clone());
            let press = self.link.tells(TalkEvent::Back);
            sign_button(kit, format!("{}/back", state.key), sign, Some(press))
        });
        let line = |words: &str| {
            text(named(words, false))
                .readable(kit)
                .single_line()
                .truncate()
                .min_w(0.0)
        };
        let about = (!detail.is_empty()).then(|| {
            line(&detail)
                .font(crate::view::tokens::caption(kit))
                .color(kit.c.text_muted)
        });
        let title = line(&title)
            .role("heading")
            .font(kit.ty.ui_medium)
            .color(kit.c.text_base);
        let words = col()
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .child(title)
            .children(about);
        Some(
            row()
                .key(format!("{}/head", state.key))
                .self_stretch()
                .items_center()
                .gap(layout.space.related)
                .px(layout.space.related)
                .min_h(layout.target)
                .children(back)
                .child(words)
                .children(self.tools.take()),
        )
    }

    fn field(
        &self,
        state: &TalkState,
        kit: &Kit,
        messages: &TalkMessages,
        layer: &mut Vec<El>,
    ) -> El {
        let pen = pen(&self.link, state);
        let room = Room::new();
        let above = state.editing.as_ref().map(|_| {
            let words = messages.editing.clone();
            banner(&pen, (words, None), kit, messages)
        });
        let replied = state.reply.as_ref().and_then(|id| state.message(id));
        let above = above.or_else(|| {
            replied.map(|message| {
                let name = named(message.author.name(), false);
                let words = fill(&messages.replying, &[("name", &name)]);
                let quoted = start(&message.text.text, false);
                banner(&pen, (words, Some(quoted)), kit, messages)
            })
        });
        let send = if state.editing.is_some() {
            &messages.save
        } else {
            &messages.send
        };
        let labels = Labels {
            field: messages.write.clone(),
            send: send.clone(),
            above,
        };
        pen.build(&state.draft, labels, (kit, &room, messages), layer)
    }
}

/// What the field does in a conversation.
fn pen<S: 'static>(link: &Link<S>, state: &TalkState) -> Pen<S> {
    let (get_mut, tells, sends) = (link.get_mut, link.clone(), link.clone());
    Pen {
        key: state.key.clone(),
        draft: Rc::new(move |s: &mut S| &mut get_mut(s).draft),
        tell: Rc::new(move |s: &mut S, event, tx: &mut Tx| {
            tells.tell(s, TalkEvent::Draft(event), tx);
        }),
        send: Rc::new(move |s: &mut S, tx: &mut Tx| send(&sends, s, tx)),
        leave: Rc::new(move |s: &mut S| get_mut(s).leave()),
        above: Rc::new(move |s: &mut S| {
            let state = get_mut(s);
            let own = state.last_own().filter(|_| state.editing.is_none());
            if let Some(id) = &own {
                state.edit(id);
            }
            own.is_some()
        }),
        names: Rc::clone(&link.names),
        attaches: link.attaches && state.editing.is_none(),
        listens: link.listens(),
        still: link.still,
    }
}

fn send<S: 'static>(link: &Link<S>, s: &mut S, tx: &mut Tx) {
    // Without a host that listens the message would be lost.
    if link.emit.is_none() {
        return;
    }
    let state = (link.get_mut)(s);
    let Some((text, files)) = state.draft.take() else {
        return;
    };
    tx.focus(field_key(&state.key), false);
    if let Some(message) = state.editing.clone() {
        state.leave_edit();
        if state.is_changed(&message, &text) {
            link.tell(s, TalkEvent::Edit { message, text }, tx);
        }
        return;
    }
    let reply = state.reply.take();
    // Who writes wants to see the message.
    (state.following, state.unseen) = (true, 0);
    tx.scroll_to_bottom(scroll_key(&state.key));
    link.tell(s, TalkEvent::Send { text, reply, files }, tx);
}

/// What is answered or changed, above the field.
fn banner<S: 'static>(
    pen: &Pen<S>,
    (words, quoted): (String, Option<String>),
    kit: &Kit,
    messages: &TalkMessages,
) -> El {
    let layout = measures(kit);
    let words = quiet(kit, words).color(kit.c.text_base).single_line();
    let quoted = quoted.map(|quoted| quiet(kit, quoted).single_line().truncate().min_w(0.0));
    let about = col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .child(words.truncate().min_w(0.0))
        .children(quoted);
    row()
        .key(format!("{}/about", pen.key))
        .self_stretch()
        .items_center()
        .gap(layout.space.related)
        .px(layout.space.related)
        .radius(layout.shape.control)
        .fill(kit.c.surface_weak)
        .child(icon(&REPLY, layout.icon.small).color(kit.c.icon_muted))
        .child(about)
        .child(pen.cancel(kit, messages))
}

/// The way back to the newest message, with how many came meanwhile.
fn newest<S: 'static>(link: &Link<S>, state: &TalkState, kit: &Kit, messages: &TalkMessages) -> El {
    let words = if state.unseen > 0 {
        let count = Written::of(kit).number(&state.unseen.to_string());
        fill(&messages.newest_count, &[("count", &count)])
    } else {
        messages.newest.clone()
    };
    let press = link.does(|link, s, tx| {
        tx.scroll_to_bottom(scroll_key(&(link.get)(s).key));
    });
    let key = format!("{}/newest", state.key);
    row()
        .key(format!("{}/down", state.key))
        .self_stretch()
        .justify_center()
        .child(word_button(kit, key, words, ButtonVariant::Neutral, press))
}

/// Who is writing. The line is always there, so that nothing moves when someone begins.
fn typing(state: &TalkState, kit: &Kit, messages: &TalkMessages) -> El {
    const NAMED: usize = 3;
    let names = || {
        let all = state.typing.iter().map(Person::name);
        joined_names(all, state.typing.len(), messages)
    };
    let words = match state.typing.len() {
        0 => String::new(),
        1 => fill(&messages.typing, &[("names", &names())]),
        2..=NAMED => fill(&messages.typing_many, &[("names", &names())]),
        _ => messages.typing_crowd.clone(),
    };
    quiet(kit, words)
        .key(format!("{}/typing", state.key))
        .role("status")
        .single_line()
        .truncate()
        .min_w(0.0)
        .min_h(crate::view::tokens::caption(kit).line_height)
        .px(measures(kit).space.related)
}
