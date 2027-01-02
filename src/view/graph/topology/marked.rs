//! What a topology tells a `MarkLayer`.

use super::{TopologyState, TopologyView};
use crate::model::base::Id;
use crate::view::graph::board::Board;
use crate::view::graph::marked::{OnBoard, way};
use crate::view::marks::{Thing, Way, Zooms};

impl OnBoard for TopologyState {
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
        let boxes = self.boxes.borrow();
        let all = boxes.iter().flat_map(|(_, boxes)| boxes.boxes());
        all.filter_map(|(at, area)| self.part(*at, *area))
            .for_each(tell);
    }

    fn find(&self, id: &Id) -> Option<usize> {
        self.topology.parts().position(id)
    }

    fn one(&self, at: usize) -> Option<Thing> {
        self.part(at, self.box_of(at)?)
    }
}

impl<S: 'static> Zooms<S> for TopologyView<S> {
    fn plane(&self, s: &S) -> Way<S> {
        way(s, &self.get, &self.get_mut)
    }
}

impl TopologyState {
    fn part(&self, at: usize, area: [f32; 4]) -> Option<Thing> {
        let item = self.topology.parts().items().get(at)?;
        Some(Thing::new(Self::KIND, item.id(), item.name(), area))
    }
}
