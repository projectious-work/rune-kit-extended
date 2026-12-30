//! What the objects of a canvas share: how they are drawn, and how they change.

use std::rc::Rc;

use rune::{El, Tx};
use rune_kit::Kit;

use crate::model::canvas::{Look, Object};

mod card;
mod mind;
mod note;
mod records;
mod table;

pub(super) use table::roomy as table_roomy;

/// What an object is drawn with.
#[allow(dead_code, reason = "each object reads its own part")]
pub(in crate::view) struct Setting<'a> {
    /// The key of its element; the keys of its parts begin with it.
    pub(in crate::view) key: &'a str,
    /// The theme. The canvas scales the finished element, so that sizes are those of life size.
    pub(in crate::view) kit: &'a Kit,
    /// The colors and lines of its element.
    pub(in crate::view) look: Look,
    /// Its size.
    pub(in crate::view) size: [f32; 2],
    /// By how much the canvas makes the finished element larger. What must keep its size in the view,
    /// such as a line of tools, divides by it.
    pub(in crate::view) scale: f32,
    /// The part of the canvas that shows, from the corner of the object and in its points. A turned
    /// object does not know it.
    pub(in crate::view) shown: Option<[f32; 4]>,
    /// Whether the user went into it, with a double click or the Enter key. Only then its parts take
    /// input; until then a press chooses and moves the object as a whole.
    pub(in crate::view) live: bool,
    /// The day of the host, in days since 1970-01-01, if it told one.
    pub(in crate::view) today: Option<i64>,
    /// What the user does in it, if it is live.
    pub(in crate::view) state: &'a ObjectState,
}

/// What the user does in the live object, beside its content. There is one live object at most; the
/// state begins anew with each.
#[allow(dead_code, reason = "each object reads its own part")]
#[derive(Debug, Default)]
pub(in crate::view) struct ObjectState {
    pub(in crate::view) note: note::NoteState,
    pub(in crate::view) card: card::CardState,
    pub(in crate::view) table: table::TableState,
    pub(in crate::view) records: records::RecordsState,
    pub(in crate::view) mind: mind::MindState,
}

impl ObjectState {
    /// What the user has written in the object and not finished, before the object is left.
    pub(super) fn finish(&mut self, object: &Object) -> Option<(Object, Option<[f32; 2]>)> {
        match object {
            Object::Note(old) => {
                (self.note.finish(old)).map(|(new, size)| (Object::Note(new), size))
            }
            Object::Card(old) => {
                (self.card.finish(old)).map(|(new, size)| (Object::Card(new), size))
            }
            Object::Table(old) => {
                (self.table.finish(old)).map(|(new, size)| (Object::Table(new), size))
            }
            Object::Records(old) => {
                (self.records.finish(old)).map(|(new, size)| (Object::Records(new), size))
            }
            Object::Mind(old) => {
                (self.mind.finish(old)).map(|(new, size)| (Object::Mind(new), size))
            }
            Object::Slot(_) => None,
        }
    }
}

type Change<S> = Rc<dyn Fn(&mut S, Object, Option<[f32; 2]>, &mut Tx)>;
type Now<S> = Rc<dyn Fn(&S) -> Option<Object>>;
type Show<S> = Rc<dyn Fn(&mut S, [f32; 4])>;
type Leave<S> = Rc<dyn Fn(&mut S, &mut Tx)>;
type StateMut<S> = Rc<dyn Fn(&mut S) -> &mut ObjectState>;

/// How a live object reaches the canvas.
pub(in crate::view) struct ObjectLink<S> {
    /// Takes the changed object, with a new size where it needs one, as one step to undo.
    pub(in crate::view) change: Change<S>,
    /// The object as it is now.
    pub(in crate::view) object: Now<S>,
    /// What the user does in it.
    pub(in crate::view) state_mut: StateMut<S>,
    /// Moves the drawing so that this box of the object shows, in the points of the object.
    pub(in crate::view) show: Show<S>,
    /// Leaves the object, as the Escape key does.
    pub(in crate::view) leave: Leave<S>,
}

impl<S> Clone for ObjectLink<S> {
    fn clone(&self) -> ObjectLink<S> {
        ObjectLink {
            change: Rc::clone(&self.change),
            object: Rc::clone(&self.object),
            state_mut: Rc::clone(&self.state_mut),
            show: Rc::clone(&self.show),
            leave: Rc::clone(&self.leave),
        }
    }
}

/// The element of an object at life size, or `None` for a view of the host.
pub(in crate::view) fn view<S: 'static>(
    object: &Object,
    setting: &Setting<'_>,
    link: &ObjectLink<S>,
) -> Option<El> {
    Some(match object {
        Object::Note(object) => note::view(object, setting, link),
        Object::Card(object) => card::view(object, setting, link),
        Object::Table(object) => table::view(object, setting, link),
        Object::Records(object) => records::view(object, setting, link),
        Object::Mind(object) => mind::view(object, setting, link),
        Object::Slot(_) => return None,
    })
}
