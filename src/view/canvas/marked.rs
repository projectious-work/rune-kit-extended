//! What a canvas tells a `MarkLayer` about its elements.

use std::rc::Rc;

use rune::Tx;

use super::state::CanvasState;
use crate::model::base::Id;
use crate::model::canvas::{Element, bounds};
use crate::view::marks::{Glance, Plane, Thing, Way, box_at};

/// What an element is among the things with an identity.
const KIND: &str = "element";

fn thing(element: &Element) -> Thing {
    let words = element.words().map_or("", |words| &words.text);
    Thing::new(KIND, &element.id, words, bounds(element))
}

impl Plane for CanvasState {
    fn glance(&self) -> Option<Glance> {
        let (size, camera) = (self.view.get(), self.look_at());
        (size[0] > 0.0 && size[1] > 0.0).then(|| Glance {
            origin: camera.place([0.0; 2]),
            scale: camera.scale,
            size,
        })
    }

    fn each(&self, tell: &mut dyn FnMut(Thing)) {
        self.canvas().elements().map(thing).for_each(tell);
    }

    fn thing(&self, kind: &str, id: &Id) -> Option<Thing> {
        self.canvas().get(id).filter(|_| kind == KIND).map(thing)
    }

    fn has(&self, kind: &str, id: &Id) -> bool {
        kind == KIND && self.canvas().get(id).is_some()
    }

    fn show(&mut self, kind: &str, id: &Id, area: Option<[f32; 4]>, _tx: &mut Tx) -> bool {
        let Some(thing) = self.thing(kind, id) else {
            return false;
        };
        self.reveal_box(box_at(&thing, area));
        true
    }
}

pub(super) fn way<S: 'static>(
    key: String,
    get: fn(&S) -> &CanvasState,
    get_mut: fn(&mut S) -> &mut CanvasState,
) -> Way<S> {
    Way {
        key,
        get: Rc::new(move |s: &S| get(s) as &dyn Plane),
        get_mut: Rc::new(move |s: &mut S| get_mut(s) as &mut dyn Plane),
    }
}
