//! What a network map tells a `MarkLayer`.

use super::{NetworkMapState, NetworkMapView};
use crate::model::base::Id;
use crate::view::graph::board::Board;
use crate::view::graph::marked::{OnBoard, way};
use crate::view::marks::{Thing, Way, Zooms};

impl OnBoard for NetworkMapState {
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
        let all = 0..self.network.nodes().len();
        all.filter_map(|at| self.one(at)).for_each(tell);
    }

    fn find(&self, id: &Id) -> Option<usize> {
        self.network.position(id)
    }

    fn one(&self, at: usize) -> Option<Thing> {
        let (node, [x, y]) = (self.network.nodes().get(at)?, self.network.middle(at)?);
        let half = self.network.width(at)?;
        let area = [x - half, y - half, 2.0 * half, 2.0 * half];
        Some(Thing::new(Self::KIND, node.id(), node.name(), area))
    }
}

impl<S: 'static> Zooms<S> for NetworkMapView<S> {
    fn plane(&self, s: &S) -> Way<S> {
        way(s, &self.get, &self.get_mut)
    }
}
