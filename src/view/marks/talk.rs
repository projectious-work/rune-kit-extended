//! The list of comments: one conversation for each mark.

use rune::Tx;
use rune_kit::Kit;

use super::layer::Link;
use super::state::{MarkStanding, MarksState};
use crate::model::base::effort::brief;
use crate::model::marks::{Mark, MarkChange, MarkNote};
use crate::view::comments::{Comment, CommentEvent, CommentThread};
use crate::view::messages::{CommentMessages, MarkMessages, Written, fill};

/// The longest text in the list that says what a mark is on.
const ABOUT: usize = 300;

/// The texts with which the comments are told, as the view was built last.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Told {
    about: String,
    place: String,
    written: Option<Written>,
}

/// The kit for the list, with the words of marks where those of comments do not fit.
pub(super) fn worded(kit: &Kit) -> Kit {
    let own = kit.ext::<MarkMessages>();
    let mut words = kit.ext::<CommentMessages>().into_owned();
    words.lost.clone_from(&own.lost);
    words.none.clone_from(&own.none);
    words.none_open.clone_from(&own.none_open);
    // The mark stays when its first comment goes.
    words.delete_all_question.clone_from(&words.delete_question);
    kit.clone().with_ext(words)
}

/// What a mark is on, in few words.
pub(super) fn about(mark: &Mark, place: &str) -> String {
    let label = mark.label.trim();
    let words = mark.about();
    let words = if label.is_empty() { &words } else { label };
    let mut words: String = words.split_whitespace().collect::<Vec<_>>().join(" ");
    if words.len() > ABOUT {
        words.truncate(words.floor_char_boundary(ABOUT));
        words.push('…');
    }
    if words.is_empty() {
        words.push_str(place);
    }
    brief(words)
}

impl MarksState {
    /// Remembers the texts of the application.
    pub(super) fn hear(&self, kit: &Kit) {
        let own = kit.ext::<MarkMessages>();
        let told = Told {
            about: own.about.clone(),
            place: own.place_only.clone(),
            written: Some(Written::of(kit)),
        };
        if *self.told.borrow() != told {
            self.stale.set(true);
            self.told.replace(told);
        }
    }

    /// Makes the list new from the marks.
    pub(super) fn retell(&mut self) {
        self.stale.set(false);
        let told = self.told.borrow().clone();
        let me = self.writer.as_ref().map(|writer| &writer.id);
        let note = |note: &MarkNote| Comment {
            id: note.id.clone(),
            author: note.name.clone(),
            when: note
                .when
                .zip(told.written.as_ref())
                .map_or_else(String::new, |(when, written)| {
                    written.moment(when, self.now, &self.zone)
                }),
            text: note.text.clone(),
            edited: note.edited,
            own: me == Some(&note.by),
        };
        let thread = |mark: &Mark| CommentThread {
            id: mark.id.clone(),
            about: if told.about.is_empty() {
                about(mark, &told.place)
            } else {
                let number = mark.number.to_string();
                let about = about(mark, &told.place);
                fill(&told.about, &[("number", &number), ("about", &about)])
            },
            lost: self.standing.get(&mark.id) == Some(&MarkStanding::Lost),
            resolved: mark.resolved,
            comments: mark.notes.iter().map(note).collect(),
        };
        let threads = self.book.marks().iter().map(thread).collect();
        // The marks have the same limits as the list.
        let _ = self.list.set_threads(threads);
    }
}

/// Does what the user did in the list.
pub(super) fn heard<S: 'static>(link: &Link<S>, s: &mut S, event: CommentEvent, tx: &mut Tx) {
    let state = link.get_mut(s);
    let (change, request) = match event {
        CommentEvent::Reply {
            request,
            thread,
            text,
        } => {
            let Some(writer) = state.writer.clone() else {
                return;
            };
            let id = state.fresh(&writer.id);
            let note = MarkNote::new(id, writer.id, writer.name, text);
            let note = match state.now {
                Some(now) => note.at(now),
                None => note,
            };
            (MarkChange::Note { mark: thread, note }, request)
        }
        CommentEvent::Edit {
            request,
            thread,
            comment,
            text,
        } => {
            let change = MarkChange::Rewrite {
                mark: thread,
                note: comment,
                text,
            };
            (change, request)
        }
        CommentEvent::Delete {
            request,
            thread,
            comment,
        } => {
            let change = MarkChange::Erase {
                mark: thread,
                note: comment,
            };
            (change, request)
        }
        CommentEvent::Resolve {
            request,
            thread,
            resolved,
        } => {
            let change = MarkChange::Resolve {
                mark: thread,
                resolved,
            };
            (change, request)
        }
        CommentEvent::Opened(id) => {
            state.choose(Some(id.clone()));
            link.reveal(s, &id, tx);
            return;
        }
        CommentEvent::Add { .. } | CommentEvent::Discarded => return,
    };
    link.send(s, change, Some(request), tx);
}
