//! `QuestionPage`: a question with answers, votes and the best answer.

use std::fmt;
use std::rc::Rc;

use rune::{El, GrowthSpec, ScrollSpec, Tx, TxHandler, col, icon, row, text};
use rune_kit::{ButtonVariant, Kit, SegmentedControl, glyphs};

use super::act::{Picture, Press, Pressed};
use super::composer::{Labels, Pen, field_key};
use super::draft::DraftEvent;
use super::message::{Tools, content};
use super::parts::{Clock, named, portrait, quiet, sign_button, word_button};
use super::question_state::QuestionState;
use crate::model::base::effort::Room;
use crate::model::base::{Id, Person};
use crate::model::form::Attachment;
use crate::model::talk::{Answer, AnswerOrder, TalkMessage, TalkText};
use crate::view::messages::{TalkMessages, Written, fill};
use crate::view::patterns::{AttachmentEvent, signs};
use crate::view::tokens::{Readable, caption, measures, segments, text_roles};

/// The height of an answer before it was drawn once, in rows of a table.
const HEIGHT: f32 = 5.0;
/// The most short words at a question.
const TAGS: usize = 20;

/// What the user wants on the page of a question. The host does it, or not. Its debug output
/// contains neither what someone wrote nor where a link leads.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub enum QuestionEvent {
    /// Vote for a question or an answer (`true`), against it, or not at all any more.
    Vote {
        /// The question or the answer.
        message: Id,
        /// The vote.
        vote: Option<bool>,
    },
    /// Mark an answer as the best one, or take the mark away.
    Best {
        /// The answer.
        message: Id,
        /// Whether it is the best one.
        on: bool,
    },
    /// A new answer. The field is empty again; the host adds the answer.
    Answer {
        /// The words without white space around them.
        text: TalkText,
        /// The files that go with it, all of them ready.
        files: Vec<Attachment>,
    },
    /// The user pressed a web address. It comes from a stranger: show it, or ask first.
    Link {
        /// The question or the answer with the address.
        message: Id,
        /// Where it leads.
        address: String,
    },
    /// The user pressed the name of a person or a thing.
    Mention {
        /// The question or the answer with the name.
        message: Id,
        /// Whom or what it means.
        target: Id,
    },
    /// What the user wants with a file.
    File {
        /// The question or the answer with the file.
        message: Id,
        /// Which file and what.
        event: AttachmentEvent,
    },
    /// What the user does in the field.
    Draft(DraftEvent),
}

impl fmt::Debug for QuestionEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let of = |f: &mut fmt::Formatter<'_>, name: &str, id: &Id| {
            f.debug_tuple(name).field(id).finish()
        };
        match self {
            QuestionEvent::Vote { message, vote } => f
                .debug_struct("Vote")
                .field("message", message)
                .field("vote", vote)
                .finish(),
            QuestionEvent::Best { message, on } => f
                .debug_struct("Best")
                .field("message", message)
                .field("on", on)
                .finish(),
            QuestionEvent::Answer { text, files } => f
                .debug_struct("Answer")
                .field("bytes", &text.text.len())
                .field("files", &files.len())
                .finish(),
            QuestionEvent::Link { message, .. } => of(f, "Link", message),
            QuestionEvent::Mention { message, .. } => of(f, "Mention", message),
            QuestionEvent::File { message, event } => f
                .debug_struct("File")
                .field("message", message)
                .field("event", event)
                .finish(),
            QuestionEvent::Draft(event) => f.debug_tuple("Draft").field(event).finish(),
        }
    }
}

type Handler<S> = Rc<dyn Fn(&mut S, QuestionEvent, &mut Tx)>;

/// A question of a forum: its title, its words, the answers with their votes, and the field for
/// another one. It fills the room that its parent gives it.
///
/// ```
/// # use rune_kit_extended::model::base::{Id, Person};
/// # use rune_kit_extended::model::talk::{Answer, Question, TalkMessage};
/// # use rune_kit_extended::model::time::{Instant, Zone};
/// # use rune_kit_extended::view::talk::{QuestionPage, QuestionState, TalkLimits};
/// # use rune_kit_extended::rune_kit::Kit;
/// struct App {
///     page: QuestionState,
/// }
/// let ann = Person::new(Id::new("ann"), "Ann Lee");
/// let asked = TalkMessage::new("q", ann.clone(), Instant::EPOCH, "The label is cut off.");
/// let question = Question::new("How do I print on A5?", asked).votes(4, None);
/// let (me, limits) = (Id::new("me"), TalkLimits::default());
/// let mut app = App { page: QuestionState::new("page", me, Zone::utc(), question, limits) };
/// let answer = TalkMessage::new("a", ann, Instant::EPOCH, "Choose the tray first.");
/// app.page.set_answers(vec![Answer::new(answer).votes(7, Some(true)).best(true)])?;
/// let mut layer = Vec::new();
/// let element = QuestionPage::new(|app: &App| &app.page, |app: &mut App| &mut app.page)
///     .on_event(|_app, _event, _| { /* Tell the service, then change the state. */ })
///     .build(&app, &Kit::neutral(false), &mut layer);
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct QuestionPage<S> {
    get: fn(&S) -> &QuestionState,
    get_mut: fn(&mut S) -> &mut QuestionState,
    emit: Option<Handler<S>>,
    picture: Option<Picture>,
    names: Rc<[char]>,
    attaches: bool,
    marks: bool,
    writes: bool,
    still: bool,
}

impl<S> Clone for QuestionPage<S> {
    fn clone(&self) -> Self {
        QuestionPage {
            get: self.get,
            get_mut: self.get_mut,
            emit: self.emit.clone(),
            picture: self.picture.clone(),
            names: Rc::clone(&self.names),
            attaches: self.attaches,
            marks: self.marks,
            writes: self.writes,
            still: self.still,
        }
    }
}

impl<S: 'static> QuestionPage<S> {
    /// The page of the question that these functions find in the host's state.
    pub fn new(
        state: fn(&S) -> &QuestionState,
        state_mut: fn(&mut S) -> &mut QuestionState,
    ) -> QuestionPage<S> {
        QuestionPage {
            get: state,
            get_mut: state_mut,
            emit: None,
            picture: None,
            names: Rc::new([]),
            attaches: false,
            marks: false,
            writes: true,
            still: false,
        }
    }

    /// Reports what the user wants. Without it the page only shows.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, QuestionEvent, &mut Tx) + 'static,
    ) -> QuestionPage<S> {
        self.emit = Some(Rc::new(f));
        self
    }

    /// Whether the user may say which answer is the best one: who asked, as a rule.
    pub fn marks_best(mut self, on: bool) -> QuestionPage<S> {
        self.marks = on;
        self
    }

    /// Whether there is a field for an answer.
    pub fn writes(mut self, on: bool) -> QuestionPage<S> {
        self.writes = on;
        self
    }

    /// Whether the user can add files.
    pub fn attaches(mut self, on: bool) -> QuestionPage<S> {
        self.attaches = on;
        self
    }

    /// Behind which signs the host suggests people and things, such as `@` and `#`.
    pub fn suggests(mut self, signs: impl IntoIterator<Item = char>) -> QuestionPage<S> {
        self.names = signs.into_iter().collect();
        self
    }

    /// The picture of a person, as wide and high as the number says. The host makes it round.
    pub fn picture(
        mut self,
        picture: impl Fn(&Person, f32) -> Option<El> + 'static,
    ) -> QuestionPage<S> {
        self.picture = Some(Rc::new(picture));
        self
    }

    /// Builds every answer and takes no input, for a story, which has no host.
    #[cfg(feature = "stories")]
    pub(super) fn still(mut self) -> QuestionPage<S> {
        self.still = true;
        self
    }

    fn listens(&self) -> bool {
        self.still || self.emit.is_some()
    }

    fn tells(&self, event: QuestionEvent) -> TxHandler {
        let Some(emit) = self.emit.clone().filter(|_| !self.still) else {
            return TxHandler::any(|_| {});
        };
        TxHandler::new(move |s: &mut S, tx: &mut Tx| emit(s, event.clone(), tx))
    }

    fn press_of(&self, message: &Id) -> Option<Press<S>> {
        let (emit, message) = (self.emit.clone()?, message.clone());
        Some(Rc::new(move |s: &mut S, pressed, tx: &mut Tx| {
            let message = message.clone();
            let event = match pressed {
                Pressed::Address(address) => QuestionEvent::Link { message, address },
                Pressed::Mention(target) => QuestionEvent::Mention { message, target },
                Pressed::File(event) => QuestionEvent::File { message, event },
            };
            emit(s, event, tx);
        }))
    }

    /// The element. Suggestions go into `layer`, which the host mounts over its view.
    pub fn build(self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let messages = kit.ext::<TalkMessages>();
        let layout = measures(kit);
        let state = (self.get)(s);
        let field = self.writes.then(|| {
            let labels = Labels {
                field: messages.your_answer.clone(),
                send: messages.post_answer.clone(),
                above: None,
            };
            let room = Room::new();
            self.pen(state)
                .build(&state.draft, labels, (kit, &room, &messages), layer)
        });
        col()
            .key(state.key.clone())
            .grow(1.0)
            .min_h(0.0)
            .min_w(0.0)
            .self_stretch()
            .gap(layout.space.related)
            .child(self.list(s, kit, &messages))
            .children(field)
    }

    fn pen(&self, state: &QuestionState) -> Pen<S> {
        let (draft, sends) = (self.get_mut, self.clone());
        let emit = self.emit.clone();
        Pen {
            key: state.key.clone(),
            draft: Rc::new(move |s: &mut S| &mut draft(s).draft),
            tell: Rc::new(move |s: &mut S, event, tx: &mut Tx| {
                if let Some(emit) = &emit {
                    emit(s, QuestionEvent::Draft(event), tx);
                }
            }),
            send: Rc::new(move |s: &mut S, tx: &mut Tx| {
                // Without a host that listens the answer would be lost.
                let Some(emit) = &sends.emit else {
                    return;
                };
                let state = (sends.get_mut)(s);
                if let Some((text, files)) = state.draft.take() {
                    tx.focus(field_key(&state.key), false);
                    emit(s, QuestionEvent::Answer { text, files }, tx);
                }
            }),
            leave: Rc::new(|_| false),
            above: Rc::new(|_| false),
            names: Rc::clone(&self.names),
            attaches: self.attaches,
            listens: self.listens(),
            still: self.still,
        }
    }

    /// The question, a line with the number of answers, and the answers.
    fn list(&self, s: &S, kit: &Kit, messages: &TalkMessages) -> El {
        let layout = measures(kit);
        let state = (self.get)(s);
        let count = state.places.len() + 2;
        let (keys, builds) = (self.get, self.clone());
        let (texts, kit_of_rows) = (messages.clone(), kit.clone());
        let room = Room::new();
        let one = move |s: &S, at: usize| {
            let state = (builds.get)(s);
            let (kit, messages) = (&kit_of_rows, &texts);
            let clock = Clock {
                zone: &state.zone,
                now: state.now,
                messages,
                written: Written::of(kit),
            };
            let tools = Tools {
                kit,
                room: &room,
                messages,
            };
            match at {
                0 => builds.question(state, &clock, &tools),
                1 => builds.line(state, kit, messages),
                _ => {
                    let place = state.places.get(at - 2);
                    let answer = place.and_then(|&at| Some((at, state.answers().get(at)?)));
                    match answer {
                        Some((at, answer)) => builds.answer(state, (answer, at), &clock, &tools),
                        None => col(),
                    }
                }
            }
        };
        let rows = col().w_full();
        let rows = if self.still {
            rows.children((0..count).map(|at| one(s, at)))
        } else {
            rows.growth(GrowthSpec::default()).virtual_rows(
                count,
                layout.size.row * HEIGHT,
                move |s: &S, at| row_key(keys(s), at).into(),
                one,
            )
        };
        col()
            .key(format!("{}/page", state.key))
            .grow(1.0)
            .min_h(0.0)
            .self_stretch()
            .scroll(ScrollSpec::default())
            .child(rows)
    }

    /// The number of the answers and their order.
    fn line(&self, state: &QuestionState, kit: &Kit, messages: &TalkMessages) -> El {
        let layout = measures(kit);
        let words = if state.places.is_empty() {
            messages.no_answers.clone()
        } else {
            let count = Written::of(kit).number(&state.places.len().to_string());
            fill(&messages.answers, &[("count", &count)])
        };
        let title = text(words)
            .readable(kit)
            .role("heading")
            .font(kit.ty.ui_medium)
            .color(kit.c.text_base);
        const ORDERS: [AnswerOrder; 3] =
            [AnswerOrder::Votes, AnswerOrder::Newest, AnswerOrder::Oldest];
        let order = (state.places.len() > 1).then(|| {
            let names = [
                &messages.order_votes,
                &messages.order_newest,
                &messages.order_oldest,
            ];
            let at = ORDERS.iter().position(|order| *order == state.order);
            let get_mut = self.get_mut;
            let mut control = SegmentedControl::new(&names, at)
                .key(format!("{}/order", state.key))
                .label(messages.order.clone())
                .width(None);
            if !self.still {
                control = control.on_pick(move |s: &mut S, at, _| {
                    if let Some(order) = ORDERS.get(at) {
                        get_mut(s).set_order(*order);
                    }
                });
            }
            control.build(&segments(kit))
        });
        row()
            .key(row_key(state, 1))
            .self_stretch()
            .items_center()
            .justify_between()
            .flex_wrap()
            .gap(layout.space.related)
            .px(layout.space.related)
            .py(layout.space.group)
            .child(title)
            .children(order)
    }

    /// The votes with a button above and below.
    fn votes(
        &self,
        key: &str,
        (message, votes, mine): (&TalkMessage, i64, Option<bool>),
        kit: &Kit,
        messages: &TalkMessages,
    ) -> El {
        let layout = measures(kit);
        let number = Written::of(kit).number(&votes.to_string());
        let label = fill(&messages.votes, &[("count", &number)]);
        let button = |part: &str, sign, name: &String, side: bool| {
            let on = mine == Some(side);
            let press = self.tells(QuestionEvent::Vote {
                message: message.id.clone(),
                vote: (!on).then_some(side),
            });
            let button = sign_button(
                kit,
                format!("{key}/{part}"),
                (sign, name.clone()),
                Some(press),
            );
            let button = button.role("switch").checked(on);
            if on {
                button.fill(kit.c.info.bg)
            } else {
                button
            }
        };
        let listens = self.listens() && !message.deleted;
        let up = listens.then(|| button("up", &signs::UP, &messages.vote_up, true));
        let down = listens.then(|| button("down", &signs::DOWN, &messages.vote_down, false));
        let ink = if mine.is_some() {
            kit.c.text_accent
        } else {
            kit.c.text_base
        };
        col()
            .key(format!("{key}/votes"))
            .role("group")
            .label(label)
            .items_center()
            .min_w(layout.target.max(layout.size.row))
            .children(up)
            .child(
                text(number)
                    .readable(kit)
                    .font(kit.ty.ui_medium)
                    .color(ink)
                    .single_line(),
            )
            .children(down)
    }

    /// Who wrote it and when, below the words.
    fn author(&self, message: &TalkMessage, clock: &Clock<'_>, kit: &Kit) -> El {
        let layout = measures(kit);
        let size = layout.icon.large;
        let edited = (message.edited && !message.deleted)
            .then(|| quiet(kit, clock.messages.edited.clone()).single_line());
        let name = quiet(kit, named(message.author.name(), false))
            .color(kit.c.text_base)
            .single_line()
            .truncate()
            .min_w(0.0)
            .shrink();
        row()
            .max_w_full()
            .items_center()
            .gap(layout.space.related)
            .child(portrait(kit, &message.author, size, self.picture.as_ref()))
            .child(name)
            .child(quiet(kit, clock.when(message.sent)).single_line())
            .children(edited)
    }

    fn question(&self, state: &QuestionState, clock: &Clock<'_>, tools: &Tools<'_>) -> El {
        let kit = tools.kit;
        let layout = measures(kit);
        let question = state.question();
        let message = &question.message;
        let key = state.message_key(&message.id);
        let title = named(&question.title, false);
        let roles = text_roles(kit);
        let heading = text(title.clone())
            .readable(kit)
            .role("heading")
            .font(roles.style(roles.h4))
            .color(kit.c.text_base)
            .wrap_anywhere()
            .min_w(0.0);
        let tags = question.tags.iter().take(TAGS).map(|tag| {
            row()
                .px(layout.space.related)
                .radius(layout.shape.small)
                .fill(kit.c.hover)
                .child(quiet(kit, named(tag, false)).single_line())
        });
        let tags = (!question.tags.is_empty()).then(|| {
            row()
                .max_w_full()
                .flex_wrap()
                .gap(layout.space.control)
                .children(tags.collect::<Vec<_>>())
        });
        let press = self.press_of(&message.id).filter(|_| !self.still);
        let look = state.look(message, 0);
        let body = col()
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .items_start()
            .gap(layout.space.related)
            .child(heading)
            .children(content((&key, message), look, (&state.me, press), tools))
            .children(tags)
            .child(self.author(message, clock, kit));
        let votes = (message, question.votes, question.mine);
        row()
            .key(key.clone())
            .role("article")
            .label(title)
            .self_stretch()
            .min_w(0.0)
            .items_start()
            .gap(layout.space.group)
            .padding(layout.space.related)
            .child(self.votes(&key, votes, kit, tools.messages))
            .child(body)
    }

    /// The mark of the best answer, or the button that sets it.
    fn best(&self, key: &str, answer: &Answer, kit: &Kit, messages: &TalkMessages) -> Vec<El> {
        let layout = measures(kit);
        let mark = answer.best.then(|| {
            row()
                .key(format!("{key}/best"))
                .items_center()
                .gap(layout.space.control)
                .child(icon(&glyphs::CIRCLE_CHECK, layout.icon.regular).color(kit.c.success.icon))
                .child(
                    text(messages.best.clone())
                        .readable(kit)
                        .font(caption(kit))
                        .color(kit.c.success.fg)
                        .single_line(),
                )
        });
        let may = self.marks && self.listens() && !answer.message.deleted;
        let button = may.then(|| {
            let words = if answer.best {
                &messages.not_best
            } else {
                &messages.make_best
            };
            let press = self.tells(QuestionEvent::Best {
                message: answer.id().clone(),
                on: !answer.best,
            });
            let key = format!("{key}/mark");
            word_button(kit, key, words.clone(), ButtonVariant::Neutral, press)
        });
        mark.into_iter().chain(button).collect()
    }

    fn answer(
        &self,
        state: &QuestionState,
        (answer, at): (&Answer, usize),
        clock: &Clock<'_>,
        tools: &Tools<'_>,
    ) -> El {
        let (kit, messages) = (tools.kit, tools.messages);
        let layout = measures(kit);
        let message = &answer.message;
        let key = state.message_key(&message.id);
        let press = self.press_of(&message.id).filter(|_| !self.still);
        let look = state.look(message, at + 1);
        let foot = row()
            .max_w_full()
            .items_center()
            .flex_wrap()
            .gap(layout.space.group)
            .child(self.author(message, clock, kit))
            .children(self.best(&key, answer, kit, messages));
        let body = col()
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .items_start()
            .gap(layout.space.related)
            .children(content((&key, message), look, (&state.me, press), tools))
            .child(foot);
        let label = [
            ("name", &*named(message.author.name(), false)),
            ("time", &clock.when(message.sent)),
        ];
        let label = fill(&messages.message, &label);
        let votes = (message, answer.votes, answer.mine);
        let line = if answer.best {
            kit.c.success.icon
        } else {
            kit.c.border_muted
        };
        let card = row()
            .key(key.clone())
            .role("article")
            .label(label)
            .self_stretch()
            .min_w(0.0)
            .items_start()
            .gap(layout.space.group)
            .padding(layout.space.related)
            .radius(layout.shape.panel)
            .border(layout.shape.line, line)
            .child(self.votes(&key, votes, kit, messages))
            .child(body);
        col()
            .key(format!("{key}/row"))
            .self_stretch()
            .pb(layout.space.related)
            .child(card)
    }
}

fn row_key(state: &QuestionState, at: usize) -> String {
    match at {
        0 => state.message_key(&state.question().message.id),
        1 => format!("{}/answers", state.key),
        _ => {
            let place = state.places.get(at - 2);
            let answer = place.and_then(|&at| state.answers().get(at));
            answer.map_or_else(
                || format!("{}/gone/{at}", state.key),
                |answer| format!("{}/row", state.message_key(answer.id())),
            )
        }
    }
}
