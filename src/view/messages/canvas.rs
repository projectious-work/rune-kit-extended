//! `CanvasMessages`: the texts of a canvas.

use rune_kit::{Kit, KitExt};

/// Every text that a canvas supplies, in English by default. The `Kit` carries it, as it does
/// [`Messages`](super::Messages).
#[derive(Clone, Debug, PartialEq)]
pub struct CanvasMessages {
    /// The name of the toolbar.
    pub toolbar: String,
    /// The tool to choose elements.
    pub tool_select: String,
    /// The tool to move the drawing.
    pub tool_hand: String,
    /// The tool to remove elements.
    pub tool_eraser: String,
    /// The tool for a comment about a place, and the entry of the menu.
    pub tool_comment: String,
    /// The tool to show something.
    pub tool_laser: String,
    /// A rectangle, and its tool.
    pub rectangle: String,
    /// A diamond, and its tool.
    pub diamond: String,
    /// An ellipse, and its tool.
    pub ellipse: String,
    /// Another shape.
    pub shape: String,
    /// An arrow, and its tool.
    pub arrow: String,
    /// A line, and its tool.
    pub line: String,
    /// A line drawn by hand, and its tool.
    pub pen: String,
    /// A text, and its tool.
    pub text: String,
    /// A picture, and its tool.
    pub image: String,
    /// A frame, and its tool.
    pub frame: String,
    /// A sticky note.
    pub note: String,
    /// A card.
    pub card: String,
    /// A table.
    pub table: String,
    /// A list of records.
    pub records: String,
    /// A mind map.
    pub mind: String,
    /// A view of the application.
    pub slot: String,
    /// An element with its text: `{kind}` and `{text}`.
    pub named: String,
    /// The field in which a text is written.
    pub write: String,
    /// How the canvas is used, for those who do not see it.
    pub help: String,
    /// How many elements there are: `{count}`.
    pub count: String,
    /// How many elements are chosen: `{count}`.
    pub chosen: String,
    /// Said after elements were removed: `{count}`.
    pub removed: String,
    /// The name of the list of keys.
    pub keys: String,
    /// Closes the list of keys.
    pub close: String,
    /// Takes a step back.
    pub undo: String,
    /// Takes a step again.
    pub redo: String,
    /// Chooses all.
    pub choose_all: String,
    /// Cuts what is chosen.
    pub cut: String,
    /// Copies what is chosen.
    pub copy: String,
    /// Inserts what was copied.
    pub paste: String,
    /// Copies beside the original.
    pub duplicate: String,
    /// Removes what is chosen.
    pub remove: String,
    /// Joins to a group.
    pub group: String,
    /// Takes a group apart.
    pub ungroup: String,
    /// Above all others.
    pub to_front: String,
    /// One step up.
    pub forward: String,
    /// One step down.
    pub backward: String,
    /// Below all others.
    pub to_back: String,
    /// Mirrors left to right.
    pub flip_across: String,
    /// Mirrors top to bottom.
    pub flip_down: String,
    /// Locks what is chosen.
    pub lock: String,
    /// Unlocks what is chosen.
    pub unlock: String,
    /// Puts notes and cards into the nearest list.
    pub land: String,
    /// Unlocks all.
    pub unlock_all: String,
    /// Edits the text or the content.
    pub edit: String,
    /// Adds a connected copy at a side.
    pub grow: String,
    /// Goes through the elements.
    pub walk: String,
    /// Moves what is chosen.
    pub nudge: String,
    /// Shows more closely.
    pub zoom_in: String,
    /// Shows from farther away.
    pub zoom_out: String,
    /// Shows life size.
    pub zoom_reset: String,
    /// Shows the whole drawing.
    pub show_all: String,
    /// Shows what is chosen.
    pub show_chosen: String,
    /// Shows the grid.
    pub grid: String,
    /// Snaps to other elements.
    pub snap: String,
    /// The name of a file with the drawing.
    pub file: String,
    /// The distance of an element from the left, in a table.
    pub left: String,
    /// The distance of an element from the top, in a table.
    pub top: String,
    /// The width of an element, in a table.
    pub width: String,
    /// The height of an element, in a table.
    pub height: String,
    /// Keeps the tool after it was used.
    pub keep_tool: String,
    /// Goes along an arrow to the element at its other end.
    pub follow: String,
    /// Said when the drawing has no room for more.
    pub full: String,
    /// Stands for a note that the user must not read yet.
    pub hidden_note: String,
    /// Said when something pasted from elsewhere was simplified.
    pub simplified: String,
    /// The search on the canvas.
    pub find: String,
    /// How many places were found: `{count}`.
    pub found: String,
    /// Nothing on the canvas has the text that the user looks for.
    pub nothing_found: String,
    /// The menu with the kinds that something can become.
    pub turn: String,
    /// Makes one table of notes.
    pub to_table: String,
    /// Makes notes of a table.
    pub to_notes: String,
    /// The menu with the ways to put elements in order.
    pub arrange: String,
    /// Side by side.
    pub in_row: String,
    /// One below the other.
    pub in_column: String,
    /// In rows and columns.
    pub in_grid: String,
    /// One upon the other.
    pub in_pile: String,
    /// Sorts by color.
    pub by_color: String,
    /// Sorts by tag.
    pub by_tag: String,
    /// Sorts by author or person.
    pub by_author: String,
    /// Puts a frame around what is chosen.
    pub frame_around: String,
    /// Makes a note of each line that was copied.
    pub paste_notes: String,
    /// Makes a mind map of the lines that were copied.
    pub paste_mind: String,
    /// Said when the clipboard holds no text for notes or a mind map.
    pub no_lines: String,
}

impl Default for CanvasMessages {
    fn default() -> CanvasMessages {
        CanvasMessages {
            toolbar: "Drawing tools".into(),
            tool_select: "Select".into(),
            tool_hand: "Move the canvas".into(),
            tool_eraser: "Eraser".into(),
            tool_comment: "Comment".into(),
            tool_laser: "Laser pointer".into(),
            rectangle: "Rectangle".into(),
            diamond: "Diamond".into(),
            ellipse: "Ellipse".into(),
            shape: "Shape".into(),
            arrow: "Arrow".into(),
            line: "Line".into(),
            pen: "Drawing".into(),
            text: "Text".into(),
            image: "Picture".into(),
            frame: "Frame".into(),
            note: "Sticky note".into(),
            card: "Card".into(),
            table: "Table".into(),
            records: "List".into(),
            mind: "Mind map".into(),
            slot: "View".into(),
            named: "{kind}: {text}".into(),
            write: "Text of the element".into(),
            help: "Page Up and Page Down go through the elements, the arrow keys move them, Enter edits. A question mark shows all keys.".into(),
            count: "Elements: {count}.".into(),
            chosen: "Selected: {count}".into(),
            removed: "Deleted: {count}".into(),
            keys: "Keyboard shortcuts".into(),
            close: "Close".into(),
            undo: "Undo".into(),
            redo: "Redo".into(),
            choose_all: "Select all".into(),
            cut: "Cut".into(),
            copy: "Copy".into(),
            paste: "Paste".into(),
            duplicate: "Duplicate".into(),
            remove: "Delete".into(),
            group: "Group".into(),
            ungroup: "Ungroup".into(),
            to_front: "Bring to front".into(),
            forward: "Bring forward".into(),
            backward: "Send backward".into(),
            to_back: "Send to back".into(),
            flip_across: "Flip horizontally".into(),
            flip_down: "Flip vertically".into(),
            lock: "Lock".into(),
            unlock: "Unlock".into(),
            land: "Put into the nearest list".into(),
            unlock_all: "Unlock all".into(),
            edit: "Edit".into(),
            grow: "Add a connected shape".into(),
            walk: "Next and previous element".into(),
            nudge: "Move the selection".into(),
            zoom_in: "Zoom in".into(),
            zoom_out: "Zoom out".into(),
            zoom_reset: "Actual size".into(),
            show_all: "Show all".into(),
            show_chosen: "Show selection".into(),
            grid: "Grid".into(),
            snap: "Snap to elements".into(),
            file: "Drawing".into(),
            left: "Left".into(),
            top: "Top".into(),
            width: "Width".into(),
            height: "Height".into(),
            keep_tool: "Keep the tool".into(),
            follow: "Follow an arrow".into(),
            simplified: "Some parts were simplified when pasting.".into(),
            find: "Find on the canvas".into(),
            found: "Found: {count}".into(),
            nothing_found: "Nothing found".into(),
            turn: "Turn into".into(),
            to_table: "One table".into(),
            to_notes: "Notes, one per cell".into(),
            arrange: "Arrange".into(),
            in_row: "In a row".into(),
            in_column: "In a column".into(),
            in_grid: "In a grid".into(),
            in_pile: "As a pile".into(),
            by_color: "Sort by color".into(),
            by_tag: "Sort by tag".into(),
            by_author: "Sort by person".into(),
            frame_around: "Frame the selection".into(),
            paste_notes: "Paste as notes".into(),
            paste_mind: "Paste as mind map".into(),
            no_lines: "There is no text to paste, or too much of it.".into(),
            full: "The drawing has no room for more elements.".into(),
            hidden_note: "Hidden note".into(),
        }
    }
}

impl KitExt for CanvasMessages {
    fn derive(_: &Kit) -> CanvasMessages {
        CanvasMessages::default()
    }
}
