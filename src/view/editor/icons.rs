//! The signs of the toolbar that Rune Kit does not have.

use rune::Icon;

pub(super) use crate::view::patterns::signs::{REDO, UNDO};

macro_rules! icons {
    ($($(#[$doc:meta])+ $name:ident: $id:literal, $path:literal,)+) => {
        $($(#[$doc])+
        pub(super) static $name: Icon = Icon {
            name: concat!("editor-", $id),
            view: 16.0,
            body: concat!(
                r#"<path d=""#, $path,
                r#"" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#
            ),
        };)+
    };
}

icons! {
    /// A thick B.
    BOLD: "bold", "M5 3H8.5A2.4 2.4 0 0 1 8.5 7.8H5ZM5 7.8H9.2A2.6 2.6 0 0 1 9.2 13H5ZM5.9 3V13",
    /// A leaning I.
    ITALIC: "italic", "M7 3H11M5 13H9M9 3L7 13",
    /// An S with a line through it.
    STRIKE: "strike", "M11 4.6C10.4 3.5 9.3 3 8 3C6.2 3 5 3.9 5 5.3C5 6.2 5.5 6.9 6.6 7.4M5 11.2C5.6 12.4 6.7 13 8.1 13C9.9 13 11.2 12 11.2 10.6C11.2 9.9 10.9 9.3 10.4 8.9M3 8H13",
    /// Two pointed brackets.
    CODE: "code", "M5.5 4.5L2 8L5.5 11.5M10.5 4.5L14 8L10.5 11.5",
    /// Three dots with lines.
    BULLETS: "bullets", "M6 4H13.5M6 8H13.5M6 12H13.5M2.8 4H2.9M2.8 8H2.9M2.8 12H2.9",
    /// A one and a two with lines.
    NUMBERS: "numbers", "M7 4H13.5M7 8H13.5M7 12H13.5M2.2 3.2L3.2 2.6V6M2 10.2C2.2 9.5 3.9 9.4 3.9 10.5C3.9 11.4 2 12 2 13H4",
    /// Two boxes, the first with a tick.
    TASKS: "tasks", "M8 4.5H13.5M8 11.5H13.5M2 4.6L3.3 5.9L5.8 3M2.3 9.7H5.7V13.1H2.3Z",
    /// A line beside words.
    QUOTE: "quote", "M3 3.5V12.5M6 4.5H13.5M6 8H13.5M6 11.5H11",
    /// Brackets in a box.
    BLOCK: "block", "M2.5 3H13.5V13H2.5ZM6.5 6L4.7 8L6.5 10M9.5 6L11.3 8L9.5 10",
    /// Two links of a chain.
    LINK: "link", "M6.8 9.2A2.6 2.6 0 0 0 10.5 9.2L12.7 7A2.6 2.6 0 0 0 9 3.3L8.2 4.1M9.2 6.8A2.6 2.6 0 0 0 5.5 6.8L3.3 9A2.6 2.6 0 0 0 7 12.7L7.8 11.9",
    /// A capital sigma, the sign of a sum.
    #[cfg(feature = "formulas")]
    FORMULA: "formula", "M11.5 5V3.5H4.5L8.5 8L4.5 12.5H11.5V11",
    /// A landscape in a frame.
    IMAGE: "image", "M2.5 3H13.5V13H2.5ZM2.5 11L6 7.5L9 10.5L10.5 9L13.5 12M10.3 5.8H10.4",
    /// A table with a header.
    TABLE: "table", "M2.5 3.5H13.5V12.5H2.5ZM2.5 6.5H13.5M2.5 9.5H13.5M8 6.5V12.5",
    /// A line between words.
    RULE: "rule", "M2.5 8H13.5M4.5 4H11.5M4.5 12H11.5",
    /// A capital T.
    TEXT: "text", "M3.5 5V3.5H12.5V5M8 3.5V12.5M6.5 12.5H9.5",
    /// A capital H.
    HEADING: "heading", "M4 3V13M12 3V13M4 8H12",
    /// An at sign.
    MENTION: "mention", "M10.6 8A2.6 2.6 0 1 1 5.4 8A2.6 2.6 0 0 1 10.6 8V9A1.6 1.6 0 0 0 13.6 9V8A5.6 5.6 0 1 0 11 12.7",
}
