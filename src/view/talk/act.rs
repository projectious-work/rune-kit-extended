//! How the parts of a conversation reach the state in the host, and what they report.

use std::rc::Rc;

use rune::{El, Tx, TxHandler};

use super::signs::TalkSign;
use super::state::TalkState;
use super::view::TalkEvent;
use crate::model::base::{Id, Person};
use crate::view::patterns::AttachmentEvent;

type Handler<S> = Rc<dyn Fn(&mut S, TalkEvent, &mut Tx)>;

/// Gives the picture of a person, as wide as the number says.
pub(super) type Picture = Rc<dyn Fn(&Person, f32) -> Option<El>>;

/// What can be pressed in the words and files of a message.
pub(super) enum Pressed {
    Address(String),
    Mention(Id),
    File(AttachmentEvent),
}

/// Takes what was pressed.
pub(super) type Press<S> = Rc<dyn Fn(&mut S, Pressed, &mut Tx)>;

/// Finds the state in the host and tells the host what the user wants.
pub(super) struct Link<S> {
    pub(super) get: fn(&S) -> &TalkState,
    pub(super) get_mut: fn(&mut S) -> &mut TalkState,
    pub(super) emit: Option<Handler<S>>,
    pub(super) signs: Rc<[TalkSign]>,
    /// Behind which signs names are suggested.
    pub(super) names: Rc<[char]>,
    pub(super) picture: Option<Picture>,
    pub(super) threads: bool,
    pub(super) attaches: bool,
    /// A picture for a story: it shows every control, and none does anything.
    pub(super) still: bool,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Self {
        Link {
            get: self.get,
            get_mut: self.get_mut,
            emit: self.emit.clone(),
            signs: Rc::clone(&self.signs),
            names: Rc::clone(&self.names),
            picture: self.picture.clone(),
            threads: self.threads,
            attaches: self.attaches,
            still: self.still,
        }
    }
}

impl<S: 'static> Link<S> {
    /// Whether the host hears what the user wants, or it looks so.
    pub(super) fn listens(&self) -> bool {
        self.still || self.emit.is_some()
    }

    pub(super) fn tell(&self, s: &mut S, event: TalkEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    /// A handler, or one that does nothing in a story, which has no host.
    pub(super) fn does(&self, f: impl Fn(&Link<S>, &mut S, &mut Tx) + 'static) -> TxHandler {
        if self.still {
            return TxHandler::any(|_| {});
        }
        let link = self.clone();
        TxHandler::new(move |s: &mut S, tx: &mut Tx| f(&link, s, tx))
    }

    /// A handler that only tells the host.
    pub(super) fn tells(&self, event: TalkEvent) -> TxHandler {
        self.does(move |link, s, tx| link.tell(s, event.clone(), tx))
    }
}
