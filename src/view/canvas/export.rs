//! A canvas as the subject of an export (`chart-export`): its elements with their texts and places.

use rune_kit::Kit;

use super::state::CanvasState;
use crate::model::canvas::bounds;
use crate::model::export::{Sheet, SheetCell};
use crate::model::time::Zone;
use crate::view::export::Exportable;
use crate::view::messages::{CanvasMessages, ExportMessages};

impl Exportable for CanvasState {
    fn export_name(&self, kit: &Kit) -> String {
        kit.ext::<CanvasMessages>().file.clone()
    }

    fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
        let (own, words) = (kit.ext::<CanvasMessages>(), kit.ext::<ExportMessages>());
        let mut sheet = Sheet::titled(
            &own.file,
            [
                (&words.column_id, 14.0),
                (&words.column_name, 40.0),
                (&own.left, 10.0),
                (&own.top, 10.0),
                (&own.width, 10.0),
                (&own.height, 10.0),
            ],
        );
        for element in self.canvas().elements() {
            let text = |text: &str| SheetCell::Text(text.to_owned());
            let place = bounds(element).map(|v| SheetCell::Integer(v.round() as i64));
            let mut row = vec![
                text(element.id.as_str()),
                text(&self.name_of(element, &own)),
            ];
            row.extend(place);
            sheet.rows.push(row);
        }
        Some(sheet)
    }

    fn export_whole(&self, whole: bool) {
        self.whole.set(whole);
    }
}
