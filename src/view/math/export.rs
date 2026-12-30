//! A formula as the subject of an export (`chart-export`).

use rune_kit::Kit;

use crate::model::export::{Sheet, SheetCell};
use crate::model::math::Formula;
use crate::model::time::Zone;
use crate::view::export::Exportable;
use crate::view::messages::{ExportMessages, MathMessages};

impl Exportable for Formula {
    fn export_name(&self, kit: &Kit) -> String {
        kit.ext::<MathMessages>().formula.clone()
    }

    /// The text of the formula, which is all the data that it has.
    fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
        let words = kit.ext::<ExportMessages>();
        let mut out = Sheet::titled(&self.export_name(kit), [(&words.column_text, 80.0)]);
        out.rows.push(vec![SheetCell::Text(self.tex().to_owned())]);
        Some(out)
    }
}
