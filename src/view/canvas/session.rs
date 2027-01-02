//! What people do together beside drawing: the panel with the timer, the voting and hidden writing, and
//! the line above the drawing that says how it stands.

use crate::view::tokens::Readable;
use std::borrow::Cow;

use rune::{El, Icon, LiveRegion, Tx, col, el, icon, row, text};
use rune_kit::{Button, ButtonVariant, Kit};

use super::paint::named;
use super::panel::CanvasPanel;
use super::state::CanvasState;
use super::view::{CanvasEvent, Link};
use super::{timer, votes};
use crate::model::base::Id;
use crate::model::base::effort::brief;
use crate::model::canvas::{
    Canvas, Element, Form, Note, Object, Session, SessionChange, VeilChange, duplicate_of,
};
use crate::model::canvas::{Stamp, TimerRun, VoteChange};
use crate::model::time::Instant;
use crate::view::messages::{CanvasMessages, CanvasVoteMessages, Written, fill};
use crate::view::tokens::{Design, caption, measures};

/// Digits of one width, so that a time does not move while it runs.
pub(super) const DIGITS: &str = "'tnum' 1";
/// The identity of someone who works alone.
const ALONE: &str = "me";

static VEIL: Icon = Icon {
    name: "canvas-hidden",
    view: 16.0,
    body: r#"<path d="M6.6 4A6.6 6.6 0 0 1 8 3.8C11.4 3.8 13.6 6.6 14.2 8A8.6 8.6 0 0 1 12.4 10.4M9.8 11.9A6 6 0 0 1 8 12.2C4.6 12.2 2.4 9.4 1.8 8A8.8 8.8 0 0 1 4.4 5.1M6.6 6.7A1.9 1.9 0 0 0 9.3 9.4M2.6 2.6L13.4 13.4" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// What happened that is to be said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum News {
    Began,
    Ended,
    Hidden,
    Shown,
}

/// The session and what the user does with it.
#[derive(Debug, Default)]
pub(super) struct Meeting {
    pub(super) session: Session,
    /// What the user did, for the host to send.
    outbox: Vec<SessionChange>,
    news: Vec<News>,
    /// How many times there was something to say.
    count: u64,
    /// The end of the timer that was said.
    rung: Option<i64>,
    /// The setting of the next voting.
    pub(super) setting: votes::Setting,
    /// The voting whose result the user does not want to see any more.
    pub(super) dismissed: Option<Stamp>,
}

impl CanvasState {
    pub(super) fn millis(&self) -> Option<i64> {
        self.now.map(Instant::millis)
    }

    /// The timer, the voting and the hidden notes. Someone who joins gets them by
    /// [`Session::recap`], which goes into [`Self::catch_up_session`].
    pub fn session(&self) -> &Session {
        &self.meeting.session
    }

    /// Takes a change of the session that `who` made, whom the host knows to be the sender. Gives whether
    /// it had an effect. The drawing and its steps to undo stay as they are.
    pub fn apply_session(&mut self, change: &SessionChange, who: &Id) -> bool {
        let done = self.meeting.session.apply(change, who);
        if done && matches!(change, SessionChange::Veil(_)) {
            // The conversations name the notes that they are about.
            self.retell();
        }
        let news = match change {
            SessionChange::Vote(VoteChange::Began(_)) => News::Began,
            SessionChange::Vote(VoteChange::Ended { .. }) => News::Ended,
            SessionChange::Veil(VeilChange::Drawn { .. }) => News::Hidden,
            SessionChange::Veil(VeilChange::Lifted { .. }) => News::Shown,
            _ => return done,
        };
        if done {
            // Of many only the last ones are worth to be said.
            let meeting = &mut self.meeting;
            meeting.news.truncate(3);
            meeting.news.insert(0, news);
            meeting.count += 1;
        }
        done
    }

    /// Brings the user to the state of now, as [`Session::catch_up`] does. Nothing of it is announced.
    pub fn catch_up_session(&mut self, recap: &[(Id, SessionChange)]) -> bool {
        let done = self.meeting.session.catch_up(recap);
        if done {
            self.retell();
        }
        done
    }

    /// What the user has done in the session since the last call, to send to the others. The view reports
    /// the same as [`CanvasEvent::Session`]; only a host that calls methods of this state asks here.
    pub fn take_session_changes(&mut self) -> Vec<SessionChange> {
        std::mem::take(&mut self.meeting.outbox)
    }

    /// Whether the user is writing or dragging something now. A host that changes the drawing with
    /// [`CanvasState::edit`] waits, because that ends it.
    pub fn is_busy(&self) -> bool {
        self.writing.is_some() || self.live.is_some() || self.doing.is_some()
    }

    /// The identity of the user.
    pub(super) fn me(&self) -> Id {
        self.people()
            .me()
            .cloned()
            .unwrap_or_else(|| Id::new(ALONE))
    }

    /// Does something in the session as the user. Gives whether it had an effect.
    pub(super) fn meet(&mut self, change: Option<SessionChange>) -> bool {
        let Some(change) = change else {
            return false;
        };
        let me = self.me();
        let done = self.apply_session(&change, &me);
        if done {
            self.meeting.outbox.push(change);
        }
        done
    }

    /// Whether the user must not read this element yet. A host that shows texts of the drawing elsewhere asks
    /// it, too.
    pub fn hides(&self, element: &Element) -> bool {
        self.meeting.session.veil.is_drawn()
            && note_of(element).is_some()
            && self.meeting.session.veil.hides(&element.id, &self.me())
    }

    /// The drawing without the texts of hidden notes.
    pub(super) fn readable(&self, instead: &str) -> Cow<'_, Canvas> {
        let hidden = self.canvas.elements().filter(|e| self.hides(e));
        let hidden: Vec<Id> = hidden.map(|e| e.id.clone()).collect();
        if hidden.is_empty() {
            return Cow::Borrowed(&self.canvas);
        }
        let mut canvas = self.canvas.clone();
        canvas.change(&hidden, |element| {
            element.link = None;
            if let Form::Object(object) = &mut element.form
                && let Object::Note(note) = &mut **object
            {
                *note = Note {
                    paper: note.paper,
                    ..Note::new(instead)
                };
            }
        });
        Cow::Owned(canvas)
    }

    /// Copies those of these elements that the user may read, with what is in frames, and gives the names of
    /// the copies.
    pub(super) fn double(&mut self, ids: &[Id], by: [f32; 2]) -> Vec<Id> {
        let mut canvas = self.canvas.clone();
        let new = duplicate_of(&mut canvas, ids, by, |e| !self.hides(e));
        self.canvas = canvas;
        new
    }

    /// What an element is called for this user.
    pub(super) fn called(&self, element: &Element, messages: &CanvasMessages) -> String {
        if self.hides(element) {
            messages.hidden_note.clone()
        } else {
            named(element, messages)
        }
    }

    /// Notes that the last step brought are those of the user.
    pub(super) fn claim(&mut self, before: &Canvas) {
        let veil = &self.meeting.session.veil;
        if !veil.is_drawn() {
            return;
        }
        let old: std::collections::HashSet<&Id> = notes(before).collect();
        let new = notes(&self.canvas).filter(|id| !old.contains(id)).cloned();
        let change = veil.write(new).map(SessionChange::Veil);
        self.meet(change);
    }

    fn hide_notes(&mut self, hides: bool) {
        let me = self.me();
        let veil = &self.meeting.session.veil;
        let change = if hides {
            veil.draw(&me, notes(&self.canvas).cloned())
        } else {
            veil.lift(&me)
        };
        self.meet(change.map(SessionChange::Veil));
    }
}

fn note_of(element: &Element) -> Option<&Note> {
    match &element.form {
        Form::Object(object) => match &**object {
            Object::Note(note) => Some(note),
            _ => None,
        },
        _ => None,
    }
}

/// The notes of a drawing.
pub(super) fn notes(canvas: &Canvas) -> impl Iterator<Item = &Id> {
    let notes = canvas.elements().filter(|e| note_of(e).is_some());
    notes.map(|e| &e.id)
}

/// The name of a person, or that they are the user.
pub(super) fn person(state: &CanvasState, who: &Id, messages: &CanvasVoteMessages) -> String {
    if *who == state.me() {
        return messages.me.clone();
    }
    let known = state.people().get(who).map(|p| brief(p.name().to_owned()));
    known.unwrap_or_else(|| messages.someone.clone())
}

impl<S: 'static> Link<S> {
    /// Does something in the session, and puts the focus on a part of the panel: what was pressed may be gone.
    pub(super) fn meets(
        &self,
        s: &mut S,
        tx: &mut Tx,
        focus: Option<&str>,
        f: impl FnOnce(&mut CanvasState),
    ) {
        self.act(s, tx, f);
        if let Some(part) = focus {
            tx.focus_when_shown(format!("{}/session/{part}", self.key), tx.focus_visible());
        }
    }

    /// Tells the host what the user did.
    pub(super) fn send(&self, s: &mut S, tx: &mut Tx) {
        for change in (self.get_mut)(s).take_session_changes() {
            if let Some(emit) = &self.emit {
                emit(s, CanvasEvent::Session(change), tx);
            }
        }
    }

    /// Says what is new, and ends the voting of the user when its time is up.
    fn hear(&self, s: &mut S, messages: &CanvasVoteMessages, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let each = state.session().votes.voting().map_or(0, |v| v.each);
        for news in std::mem::take(&mut state.meeting.news).into_iter().rev() {
            let words = match news {
                News::Began => fill(&messages.began, &[("count", &each.to_string())]),
                News::Ended => messages.over.clone(),
                News::Hidden => messages.now_hidden.clone(),
                News::Shown => messages.now_shown.clone(),
            };
            tx.announce(words, LiveRegion::Polite);
        }
        if let Some(end) = rings(state)
            && state.meeting.rung != Some(end)
        {
            state.meeting.rung = Some(end);
            tx.announce(messages.time_up.clone(), LiveRegion::Assertive);
        }
        if votes::is_late(state) {
            self.act(s, tx, CanvasState::end_voting);
        }
    }
}

/// The end of the timer, once it is over.
fn rings(state: &CanvasState) -> Option<i64> {
    let timer = &state.session().timer;
    match timer.run() {
        TimerRun::Until(end) if timer.left(state.millis()?) == Some(0) => Some(end),
        _ => None,
    }
}

/// An element without a size that is new whenever there is something to say or to end.
fn herald<S: 'static>(link: &Link<S>, state: &CanvasState, messages: &CanvasVoteMessages) -> El {
    let (link, messages) = (link.clone(), messages.clone());
    let key = format!(
        "{}/news/{}/{}/{}",
        link.key,
        state.meeting.count,
        rings(state).unwrap_or_default(),
        votes::is_late(state)
    );
    el().key(key)
        .on_layout_tx(move |s: &mut S, _, tx| link.hear(s, &messages, tx))
}

/// A sign with a word beside it.
fn part(sign: &'static Icon, words: String, strong: bool, kit: &Kit) -> El {
    let layout = measures(kit);
    let ink = if strong {
        kit.c.danger.fg
    } else {
        kit.c.text_base
    };
    row()
        .items_center()
        .gap(layout.space.control)
        .child(icon(sign, layout.icon.small).color(ink))
        .child(
            text(words)
                .readable(kit)
                .font(kit.ty.ui_medium.features(DIGITS))
                .color(ink)
                .single_line(),
        )
}

#[cfg(feature = "canvas-session")]
/// How the session stands, above the drawing. A press opens the panel.
pub(super) fn strip<S: 'static>(link: &Link<S>, state: &CanvasState, kit: &Kit) -> Vec<El> {
    let messages = kit.ext::<CanvasVoteMessages>();
    let mut all = vec![herald(link, state, &messages)];
    let mut parts = Vec::new();
    let mut said = Vec::new();
    let mut add = |sign, words: String, strong| {
        parts.push(part(sign, words.clone(), strong, kit));
        said.push(words);
    };
    if let Some((words, over)) = timer::brief(state, &messages) {
        add(&timer::CLOCK, words, over);
    }
    if let Some(words) = votes::brief(state, &messages) {
        add(&votes::BALLOT, words, false);
    }
    if state.session().veil.is_drawn() {
        add(&VEIL, messages.hidden.clone(), false);
    }
    if parts.is_empty() {
        return all;
    }
    let layout = measures(kit);
    let opens = link.clone();
    let line = row()
        .key(format!("{}/session-line", link.key))
        .role("button")
        .selection_enabled(false)
        .label(format!("{}: {}", messages.session, said.join(", ")))
        .expanded(state.panel_is_open(CanvasPanel::Session))
        .focusable(true)
        .flex_wrap()
        .justify_center()
        .items_center()
        .max_w_full()
        .min_h(layout.target.max(layout.size.row))
        .px(layout.space.panel)
        .py(layout.space.control)
        .gap(layout.space.group)
        .radius(layout.shape.panel)
        .border(layout.shape.line, kit.c.border_strong)
        .fill(kit.ext::<Design>().level[1].surface)
        .hover(kit.c.hover)
        .on_press(move |s: &mut S, tx: &mut Tx| {
            let state = (opens.get_mut)(s);
            let open = !state.panel_is_open(CanvasPanel::Session);
            state.set_panel(CanvasPanel::Session, open);
            if open {
                tx.focus_when_shown(format!("{}/session-panel/close", opens.key), false);
            }
        })
        .children(parts);
    // Not over the drawing, where it would hide elements at the top and their votes.
    all.push(
        row()
            .w_full()
            .justify_center()
            .pb(layout.space.related)
            .child(line),
    );
    all
}

/// A heading with what belongs to it.
pub(super) fn section(name: &str, parts: Vec<El>, kit: &Kit) -> El {
    let layout = measures(kit);
    let heading = text(name.to_owned())
        .readable(kit)
        .role("heading")
        .font(kit.ty.ui_medium)
        .color(kit.c.text_base);
    col()
        .role("group")
        .label(name.to_owned())
        .w_full()
        .gap(layout.space.related)
        .child(heading)
        .children(parts)
}

/// Words that go on below.
pub(super) fn words(words: impl Into<String>, kit: &Kit) -> El {
    text(words.into())
        .readable(kit)
        .font(kit.ty.ui)
        .color(kit.c.text_base)
        .wrap()
        .w_full()
}

/// Words that matter less.
pub(super) fn quiet(words: impl Into<String>, kit: &Kit) -> El {
    text(words.into())
        .readable(kit)
        .font(caption(kit))
        .color(kit.c.text_muted)
        .wrap()
        .w_full()
}

/// A button of the panel. `part` is the end of its key.
pub(super) fn button<S: 'static>(
    link: &Link<S>,
    part: &str,
    name: &str,
    leads: bool,
    kit: &Kit,
    f: impl Fn(&Link<S>, &mut S, &mut Tx) + 'static,
) -> El {
    let own = link.clone();
    Button::new(name.to_owned())
        .variant(if leads {
            ButtonVariant::Contrast
        } else {
            ButtonVariant::Neutral
        })
        .press_on_return(true)
        .on_press(move |s: &mut S, tx: &mut Tx| f(&own, s, tx))
        .build(kit)
        .min_h(measures(kit).target)
        .key(format!("{}/session/{part}", link.key))
}

/// Buttons beside each other, and below where there is no room.
pub(super) fn buttons(all: Vec<El>, kit: &Kit) -> El {
    let space = measures(kit).space.related;
    row().w_full().flex_wrap().gap(space).children(all)
}

/// A person with a number.
pub(super) fn person_line(name: String, number: String, kit: &Kit) -> El {
    row()
        .w_full()
        .justify_between()
        .gap(measures(kit).space.related)
        .child(
            text(name)
                .readable(kit)
                .font(kit.ty.ui)
                .color(kit.c.text_base)
                .truncate()
                .min_w(0.0),
        )
        .child(
            text(number)
                .readable(kit)
                .font(kit.ty.ui)
                .color(kit.c.text_muted)
                .single_line(),
        )
}

fn hidden<S: 'static>(
    link: &Link<S>,
    state: &CanvasState,
    messages: &CanvasVoteMessages,
    kit: &Kit,
) -> El {
    let veil = &state.session().veil;
    let drawn = veil.is_drawn();
    let name = if drawn {
        &messages.show
    } else {
        &messages.hide
    };
    let mut parts = vec![quiet(messages.hidden_help.clone(), kit)];
    if drawn {
        let written = Written::of(kit);
        let people = votes::present(state).into_iter();
        parts.extend(people.map(|who| {
            let count = written.number(&veil.wrote(&who).count().to_string());
            let count = fill(&messages.wrote, &[("count", &count)]);
            person_line(person(state, &who, messages), count, kit)
        }));
    }
    let button = button(link, "veil", name, drawn, kit, move |link, s, tx| {
        link.meets(s, tx, Some("veil"), |state| state.hide_notes(!drawn));
    });
    parts.push(buttons(vec![button], kit));
    section(&messages.hidden, parts, kit)
}

#[cfg(feature = "canvas-session")]
/// The panel.
pub(super) fn panel<S: 'static>(link: &Link<S>, state: &CanvasState, kit: &Kit) -> El {
    let messages = kit.ext::<CanvasVoteMessages>();
    let layout = measures(kit);
    let mut parts = Vec::new();
    parts.extend(timer::section(link, state, &messages, kit));
    parts.push(votes::section(link, state, &messages, kit));
    parts.push(hidden(link, state, &messages, kit));
    // Room for the rings of what has the focus at the edge.
    let ring = layout.ring();
    let all = col()
        .w_full()
        .padding(ring)
        .gap(layout.space.section)
        .children(parts);
    col()
        .key(format!("{}/session", link.key))
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(rune::ScrollSpec::default())
        .child(all)
}
