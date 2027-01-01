//! What a drawing tells a `MarkLayer`.

use super::{DrawingState, DrawingView, Part, say};
use crate::model::base::Id;
use crate::view::graph::board::Board;
use crate::view::graph::marked::{OnBoard, way};
use crate::view::marks::{Thing, Way, Zooms};

impl OnBoard for DrawingState {
    const KIND: &'static str = "part";

    fn key(&self) -> &str {
        &self.key
    }

    fn board(&self) -> &Board {
        &self.board
    }

    fn board_mut(&mut self) -> &mut Board {
        &mut self.board
    }

    fn all(&self, tell: &mut dyn FnMut(Thing)) {
        let made = self.made.borrow();
        let parts = made.iter().flat_map(|(_, _, drawing)| drawing.parts());
        parts.map(thing).for_each(tell);
    }

    fn find(&self, id: &Id) -> Option<usize> {
        let made = self.made.borrow();
        let (_, _, drawing) = made.as_ref()?;
        drawing.parts().iter().position(|part| part.id == *id)
    }

    fn one(&self, at: usize) -> Option<Thing> {
        let made = self.made.borrow();
        let (_, _, drawing) = made.as_ref()?;
        drawing.parts().get(at).map(thing)
    }
}

impl<S: 'static> Zooms<S> for DrawingView<S> {
    fn plane(&self, s: &S) -> Way<S> {
        way(s, &self.get, &self.get_mut)
    }
}

fn thing(part: &Part) -> Thing {
    let area = part.area.bounds();
    Thing::new(DrawingState::KIND, &part.id, say(part), area)
}
