//! What the views on a board tell a `MarkLayer` about their nodes and parts.

use std::rc::Rc;

use rune::Tx;

use super::board::Board;
use crate::model::base::Id;
use crate::view::marks::{Glance, Plane, Thing, Way, box_at};

/// A state whose things lie on a board.
pub(super) trait OnBoard {
    /// What the things are, such as `node`.
    const KIND: &'static str;

    fn key(&self) -> &str;
    fn board(&self) -> &Board;
    fn board_mut(&mut self) -> &mut Board;

    /// All things that have a place, from below to above.
    fn all(&self, tell: &mut dyn FnMut(Thing));

    /// The position of a thing in the data.
    fn find(&self, id: &Id) -> Option<usize>;

    /// The thing at a position, if it has a place now.
    fn one(&self, at: usize) -> Option<Thing>;
}

impl<T: OnBoard> Plane for T {
    fn glance(&self) -> Option<Glance> {
        let board = self.board();
        let size = board.viewport();
        // Before the first layout nothing has a place.
        (size[0] > 0.0 && size[1] > 0.0).then(|| Glance {
            origin: board.place([0.0; 2]),
            scale: board.scale(),
            size,
        })
    }

    fn each(&self, tell: &mut dyn FnMut(Thing)) {
        self.all(tell);
    }

    fn thing(&self, kind: &str, id: &Id) -> Option<Thing> {
        self.one(self.find(id).filter(|_| kind == T::KIND)?)
    }

    fn has(&self, kind: &str, id: &Id) -> bool {
        kind == T::KIND && self.find(id).is_some()
    }

    fn show(&mut self, kind: &str, id: &Id, area: Option<[f32; 4]>, tx: &mut Tx) -> bool {
        let Some(thing) = self.thing(kind, id) else {
            return false;
        };
        tx.instant();
        self.board_mut().reveal(box_at(&thing, area), tx);
        true
    }
}

/// The way of a view whose state lies on a board.
pub(super) fn way<S: 'static, T: OnBoard + 'static>(
    s: &S,
    get: &Rc<dyn Fn(&S) -> &T>,
    get_mut: &Rc<dyn Fn(&mut S) -> &mut T>,
) -> Way<S> {
    let key = format!("{}/pane", get(s).key());
    let (get, get_mut) = (Rc::clone(get), Rc::clone(get_mut));
    Way {
        key,
        get: Rc::new(move |s: &S| get(s) as &dyn Plane),
        get_mut: Rc::new(move |s: &mut S| get_mut(s) as &mut dyn Plane),
    }
}
