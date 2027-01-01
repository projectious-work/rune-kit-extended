//! What a tree diagram tells a `MarkLayer`.

use super::{TreeDiagramState, TreeDiagramView};
use crate::model::base::Id;
use crate::view::graph::board::Board;
use crate::view::graph::marked::{OnBoard, way};
use crate::view::marks::{Thing, Way, Zooms};

impl OnBoard for TreeDiagramState {
    const KIND: &'static str = "node";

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
        let places = self.places.borrow();
        let Some((card, places)) = places.as_ref() else {
            return;
        };
        let cards = places.cards().iter();
        cards
            .filter_map(|(at, place)| self.card(*at, *place, *card))
            .for_each(tell);
    }

    fn find(&self, id: &Id) -> Option<usize> {
        self.tree.position(id)
    }

    fn one(&self, at: usize) -> Option<Thing> {
        let (place, card) = self.place_of(at)?;
        self.card(at, place, card)
    }
}

impl<S: 'static> Zooms<S> for TreeDiagramView<S> {
    fn plane(&self, s: &S) -> Way<S> {
        way(s, &self.get, &self.get_mut)
    }
}

impl TreeDiagramState {
    fn card(&self, at: usize, [x, y]: [f32; 2], [w, h]: [f32; 2]) -> Option<Thing> {
        let item = self.tree.items().get(at)?;
        let area = [x, y, w, h];
        Some(Thing::new(Self::KIND, item.id(), item.name(), area))
    }
}
