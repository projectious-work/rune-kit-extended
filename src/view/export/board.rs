//! A board as the subject of an export (`chart-export`): its cards in the order of the columns.

use rune_kit::Kit;

use super::Exportable;
use crate::model::export::{Sheet, SheetCell};
use crate::model::time::Zone;
use crate::view::messages::ExportMessages;
use crate::view::patterns::BoardState;

impl Exportable for BoardState {
    fn export_name(&self, kit: &Kit) -> String {
        kit.ext::<ExportMessages>().file_board.clone()
    }

    fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
        let words = kit.ext::<ExportMessages>();
        let mut out = Sheet::titled(
            &words.file_board,
            [
                (&words.column_board, 20.0),
                (&words.column_lane, 20.0),
                (&words.column_id, 14.0),
                (&words.column_name, 40.0),
                (&words.column_assignee, 20.0),
                (&words.column_labels, 24.0),
                (&words.column_due, 14.0),
            ],
        );
        let text = |t: &str| SheetCell::Text(t.to_owned());
        let maybe = |t: Option<&str>| t.map_or(SheetCell::Empty, text);
        let board = self.board();
        for column in board.columns() {
            for card in board.cards_in(&column.id) {
                let lane = board.lane_of(&card.id).map(|lane| lane.title.as_str());
                out.rows.push(vec![
                    text(&column.title),
                    maybe(lane),
                    text(card.id.as_str()),
                    text(&card.title),
                    maybe(card.assignee.as_deref()),
                    text(&card.labels.join(", ")),
                    maybe(card.due.as_deref()),
                ]);
            }
        }
        Some(out)
    }
}
