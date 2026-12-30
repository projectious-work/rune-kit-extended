//! A game as the subject of an export (`chart-export`): the board or the whole view as a picture, and the
//! moves as rows.

use rune_kit::Kit;

use super::ChessState;
use super::spoken;
use crate::model::chess::ChessSide;
use crate::model::export::{Sheet, SheetCell};
use crate::model::time::Zone;
use crate::view::export::Exportable;
use crate::view::messages::ChessMessages;

impl Exportable for ChessState {
    fn export_name(&self, kit: &Kit) -> String {
        spoken::title(kit, self.game())
    }

    /// The moves of the game itself, two in a row; side lines are in the PGN.
    fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
        let messages = kit.ext::<ChessMessages>();
        let game = self.game();
        let mut out = Sheet::titled(
            &spoken::title(kit, game),
            [
                (&messages.column_number, 8.0),
                (&messages.white, 12.0),
                (&messages.black, 12.0),
                (&messages.column_comment, 48.0),
                (&messages.column_position, 64.0),
            ],
        );
        let cell = |t: &str| match t {
            "" => SheetCell::Empty,
            t => SheetCell::Text(t.to_owned()),
        };
        let mut row: Option<(u32, [String; 3])> = None;
        let mut rows = Vec::new();
        for at in game.main_line() {
            let before = game.before(at).map(|before| game.position(before));
            let Some(before) = before else {
                continue;
            };
            let black = before.turn() == ChessSide::Black;
            let (_, texts) = row.get_or_insert_with(|| (before.number(), Default::default()));
            texts[usize::from(black)] = game.san(at).to_owned();
            if !game.comment(at).is_empty() {
                if !texts[2].is_empty() {
                    texts[2].push(' ');
                }
                texts[2].push_str(game.comment(at));
            }
            if black || game.after(at).is_empty() {
                rows.extend(row.take().map(|(number, [white, black, comment])| {
                    vec![
                        SheetCell::Text(number.to_string()),
                        cell(&white),
                        cell(&black),
                        cell(&comment),
                        SheetCell::Text(game.position(at).fen()),
                    ]
                }));
            }
        }
        out.rows = rows;
        Some(out)
    }
}
