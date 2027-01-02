//! What a graph tells a `MarkLayer`.

use super::{GraphState, GraphView};
use crate::model::base::Id;
use crate::view::graph::board::Board;
use crate::view::graph::marked::{OnBoard, way};
use crate::view::marks::{Thing, Way, Zooms};

impl OnBoard for GraphState {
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
        (0..self.graph.nodes.len())
            .filter_map(|at| self.one(at))
            .for_each(tell);
    }

    fn find(&self, id: &Id) -> Option<usize> {
        self.graph.node(id)
    }

    fn one(&self, at: usize) -> Option<Thing> {
        let (node, [w, h]) = (self.graph.nodes.get(at)?, self.node_size.get());
        let [x, y] = node.at();
        Some(Thing::new(Self::KIND, node.id(), node.name(), [x, y, w, h]))
    }
}

impl<S: 'static> Zooms<S> for GraphView<S> {
    fn plane(&self, s: &S) -> Way<S> {
        way(s, &self.get, &self.get_mut)
    }
}
