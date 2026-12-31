//! What the story of a map shows.

use rune::{El, col, text};
use rune_kit::Kit;

use super::chart::picture;
use super::state::MapState;
use crate::model::map::{MapError, MapExtent, MapLink, MapPlace, MapShapes, MapSpec};

/// The size of the story, and of its drawing within.
const MAP: [f32; 2] = [420.0, 420.0];
const DRAWING: [f32; 2] = [410.0, 300.0];

fn sales() -> Result<MapState, MapError> {
    let values = [
        ("DE", 420.0),
        ("FR", 310.0),
        ("ES", 125.0),
        ("PL", 90.0),
        ("IT", 210.0),
    ];
    let place = MapPlace::new;
    let spec = MapSpec::new("Sales by country", MapShapes::world())
        .extent(MapExtent::EUROPE)
        .values("Sales", values)
        .places(
            "Staff",
            vec![
                place("berlin", "Berlin", [13.4, 52.5]).value(40.0),
                place("madrid", "Madrid", [-3.7, 40.4]).value(12.0),
            ],
        )
        .links("Transports", vec![MapLink::new("road", "berlin", "madrid")]);
    MapState::new("map", spec)
}

/// A map of a part of Europe, for the stories.
pub(in crate::view) fn story_map(kit: &Kit) -> El {
    sales().map_or_else(
        |error| text(error.to_string()),
        |mut state| {
            // A story has no input, which would tell the map its size.
            state.frame.resize(DRAWING);
            state.plot_box = DRAWING;
            col().size(MAP[0], MAP[1]).child(picture(&state, kit))
        },
    )
}
