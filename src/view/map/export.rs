//! A map as the subject of an export (`chart-export`): its regions, places and connections.

use rune_kit::Kit;

use super::MapState;
use crate::model::export::{Sheet, SheetCell};
use crate::model::time::Zone;
use crate::view::export::Exportable;
use crate::view::messages::ExportMessages;

fn number(value: Option<f64>) -> SheetCell {
    value
        .filter(|v| v.is_finite())
        .map_or(SheetCell::Empty, SheetCell::Float)
}

impl Exportable for MapState {
    fn export_name(&self, _: &Kit) -> String {
        self.spec().title().to_owned()
    }

    /// Regions without a value are left out: the shapes hold those of the whole world.
    fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
        let words = kit.ext::<ExportMessages>();
        let spec = self.spec();
        let mut out = Sheet::titled(
            spec.title(),
            [
                (&words.column_kind, 14.0),
                (&words.column_id, 14.0),
                (&words.column_name, 28.0),
                (&words.column_value, 14.0),
                (&words.column_longitude, 14.0),
                (&words.column_latitude, 14.0),
                (&words.link_from, 14.0),
                (&words.link_to, 14.0),
            ],
        );
        let text = |t: &str| SheetCell::Text(t.to_owned());
        let empty = || SheetCell::Empty;
        for (id, value) in &spec.values {
            let name = spec
                .shapes()
                .find(id)
                .map(|at| &spec.shapes().regions()[at].title);
            let name = name.map_or(id.as_str(), String::as_str);
            out.rows.push(vec![
                text(&words.region),
                text(id.as_str()),
                text(name),
                number(*value),
            ]);
        }
        for place in &spec.places {
            out.rows.push(vec![
                text(&words.place),
                text(place.id.as_str()),
                text(&place.title),
                number(place.value),
                number(Some(place.at[0])),
                number(Some(place.at[1])),
            ]);
        }
        for link in &spec.links {
            out.rows.push(vec![
                text(&words.link),
                text(link.id.as_str()),
                empty(),
                number(link.value),
                empty(),
                empty(),
                text(link.from.as_str()),
                text(link.to.as_str()),
            ]);
        }
        Some(out)
    }
}
