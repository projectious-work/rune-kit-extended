//! `CanvasTableMessages`: the texts of tables on a canvas.

use rune_kit::{Kit, KitExt};

/// Every text that a table on a canvas supplies, in English by default. The `Kit` carries it, as it does
/// [`CanvasMessages`](super::CanvasMessages).
#[derive(Clone, Debug, PartialEq)]
pub struct CanvasTableMessages {
    /// The name of the line of tools of a table.
    pub bar: String,
    /// A cell: `{text}`, `{row}` and `{column}`.
    pub cell: String,
    /// What an empty cell is called.
    pub empty: String,
    /// The field in which a cell is written.
    pub write: String,
    /// How a table is used, for those who do not see it.
    pub help: String,
    /// Said when a table has no room for more.
    pub full: String,
    /// Adds a row above.
    pub row_before: String,
    /// Adds a row below.
    pub row_after: String,
    /// Adds a column to the left.
    pub column_before: String,
    /// Adds a column to the right.
    pub column_after: String,
    /// Removes the chosen rows.
    pub remove_row: String,
    /// Removes the chosen columns.
    pub remove_column: String,
    /// Moves the chosen rows up.
    pub row_up: String,
    /// Moves the chosen rows down.
    pub row_down: String,
    /// Moves the chosen columns to the left.
    pub column_left: String,
    /// Moves the chosen columns to the right.
    pub column_right: String,
    /// Makes rows higher.
    pub higher: String,
    /// Makes rows lower.
    pub lower: String,
    /// Makes columns wider.
    pub wider: String,
    /// Makes columns narrower.
    pub narrower: String,
    /// Names in the first row.
    pub head_row: String,
    /// Names in the first column.
    pub head_column: String,
    /// Merges cells.
    pub merge: String,
    /// Takes merged cells apart.
    pub split: String,
    /// Bold letters.
    pub bold: String,
    /// Lines begin at the left.
    pub left: String,
    /// Lines stand in the middle.
    pub center: String,
    /// Lines end at the right.
    pub right: String,
    /// Shows the colors for cells.
    pub fill: String,
    /// No color.
    pub no_fill: String,
    /// Shows more tools.
    pub more: String,
    /// A color: text color.
    pub ink: String,
    /// A color: gray.
    pub gray: String,
    /// A color: red.
    pub red: String,
    /// A color: orange.
    pub orange: String,
    /// A color: yellow.
    pub yellow: String,
    /// A color: green.
    pub green: String,
    /// A color: teal.
    pub teal: String,
    /// A color: blue.
    pub blue: String,
    /// A color: violet.
    pub violet: String,
}

impl Default for CanvasTableMessages {
    fn default() -> CanvasTableMessages {
        CanvasTableMessages {
            bar: "Table tools".into(),
            cell: "{text}, row {row}, column {column}".into(),
            empty: "Empty".into(),
            write: "Text of the cell".into(),
            help: "The arrow keys go from cell to cell, Enter writes, Tab goes on, Escape leaves the table.".into(),
            full: "The table has no room for that.".into(),
            row_before: "Insert row above".into(),
            row_after: "Insert row below".into(),
            column_before: "Insert column to the left".into(),
            column_after: "Insert column to the right".into(),
            remove_row: "Delete rows".into(),
            remove_column: "Delete columns".into(),
            row_up: "Move rows up".into(),
            row_down: "Move rows down".into(),
            column_left: "Move columns to the left".into(),
            column_right: "Move columns to the right".into(),
            higher: "Make rows higher".into(),
            lower: "Make rows lower".into(),
            wider: "Make columns wider".into(),
            narrower: "Make columns narrower".into(),
            head_row: "Header row".into(),
            head_column: "Header column".into(),
            merge: "Merge cells".into(),
            split: "Split cells".into(),
            bold: "Bold".into(),
            left: "Align left".into(),
            center: "Center".into(),
            right: "Align right".into(),
            fill: "Cell color".into(),
            no_fill: "No color".into(),
            more: "More table tools".into(),
            ink: "Text color".into(),
            gray: "Gray".into(),
            red: "Red".into(),
            orange: "Orange".into(),
            yellow: "Yellow".into(),
            green: "Green".into(),
            teal: "Teal".into(),
            blue: "Blue".into(),
            violet: "Violet".into(),
        }
    }
}

impl KitExt for CanvasTableMessages {
    fn derive(_: &Kit) -> CanvasTableMessages {
        CanvasTableMessages::default()
    }
}
