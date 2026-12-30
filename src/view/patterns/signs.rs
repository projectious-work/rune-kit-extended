//! Signs that several views show and Rune Kit does not have.

use rune::Icon;

/// An arrow back.
pub(in crate::view) static UNDO: Icon = Icon {
    name: "undo",
    view: 16.0,
    body: r#"<path d="M5.5 3L2.5 6L5.5 9M2.8 6H9.5A3.7 3.7 0 0 1 9.5 13H6.5" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// An arrow forth.
pub(in crate::view) static REDO: Icon = Icon {
    name: "redo",
    view: 16.0,
    body: r#"<path d="M10.5 3L13.5 6L10.5 9M13.2 6H6.5A3.7 3.7 0 0 0 6.5 13H9.5" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};
