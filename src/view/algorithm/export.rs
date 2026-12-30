//! An algorithm as the subject of an export (`chart-export`): its lines.

use rune_kit::Kit;

use super::compose::plain;
use crate::model::algorithm::{Algorithm, AlgorithmLine, StepKind};
use crate::model::export::{Sheet, SheetCell};
use crate::model::time::Zone;
use crate::view::export::Exportable;
use crate::view::messages::AlgorithmMessages;

fn step(line: &AlgorithmLine, words: &AlgorithmMessages) -> String {
    let (before, after) = words.words(line.kind());
    let mut text = plain(line.text(), &words.hand_back);
    if matches!(line.kind(), StepKind::Procedure | StepKind::Function) {
        text = format!("{}({text})", plain(line.name(), &words.hand_back));
    }
    let parts = [before, &text, after];
    let parts: Vec<_> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    parts.join(" ")
}

fn number(value: usize) -> SheetCell {
    i64::try_from(value).map_or(SheetCell::Empty, SheetCell::Integer)
}

impl Exportable for Algorithm {
    fn export_name(&self, kit: &Kit) -> String {
        let words = kit.ext::<AlgorithmMessages>();
        let title = plain(self.title(), &words.hand_back);
        if title.is_empty() {
            words.algorithm.clone()
        } else {
            title
        }
    }

    /// Every line with its number and its level, also those that only close a block.
    fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
        let words = kit.ext::<AlgorithmMessages>();
        let columns = [
            (words.column_line.as_str(), 8.0),
            (words.column_level.as_str(), 8.0),
            (words.column_step.as_str(), 60.0),
            (words.column_remark.as_str(), 40.0),
        ];
        let mut out = Sheet::titled(&self.export_name(kit), columns);
        for (at, counted) in self.numbered(true) {
            let line = &self.lines()[at];
            let remark = plain(line.comment(), &words.hand_back);
            out.rows.push(vec![
                counted.map_or(SheetCell::Empty, number),
                number(line.depth()),
                SheetCell::Text(step(line, &words)),
                SheetCell::Text(remark),
            ]);
        }
        Some(out)
    }
}
