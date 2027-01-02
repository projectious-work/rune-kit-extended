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

/// An arrow that goes around to its start: as it was at first.
pub(in crate::view) static RESET: Icon = Icon {
    name: "reset",
    view: 16.0,
    body: r#"<path d="M3.2 6.2A5.2 5.2 0 1 1 2.8 8.6M3 2.8V6.3H6.5" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// A question mark in a circle.
pub(in crate::view) static HELP: Icon = Icon {
    name: "help",
    view: 16.0,
    body: r#"<circle cx="8" cy="8" r="5.8" stroke="currentColor" stroke-width="1.3" fill="none"/><path d="M6.4 6.4A1.7 1.7 0 1 1 8.6 8.1C8.2 8.3 8 8.6 8 9.1" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" fill="none"/><circle cx="8" cy="11.2" r="0.8" fill="currentColor"/>"#,
};

/// An arrow upwards, to go one place up.
#[cfg(any(
    feature = "data-grid",
    feature = "form-designer",
    feature = "rule-editor",
    feature = "talks"
))]
pub(in crate::view) static UP: Icon = Icon {
    name: "arrow-up",
    view: 16.0,
    body: r#"<path d="M8 13V3.5M4.3 7L8 3.3L11.7 7" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// An arrow downwards, to go one place down.
#[cfg(any(
    feature = "data-grid",
    feature = "form-designer",
    feature = "rule-editor",
    feature = "talks"
))]
pub(in crate::view) static DOWN: Icon = Icon {
    name: "arrow-down",
    view: 16.0,
    body: r#"<path d="M8 3V12.5M4.3 9L8 12.7L11.7 9" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// An arrow to the left.
#[cfg(feature = "data-grid")]
pub(in crate::view) static LEFT: Icon = Icon {
    name: "arrow-left",
    view: 16.0,
    body: r#"<path d="M13 8H3.5M7 4.3L3.3 8L7 11.7" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// An arrow to the right.
#[cfg(feature = "data-grid")]
pub(in crate::view) static RIGHT: Icon = Icon {
    name: "arrow-right",
    view: 16.0,
    body: r#"<path d="M3 8H12.5M9 4.3L12.7 8L9 11.7" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// Lines that get longer: the order goes up.
#[cfg(feature = "data-grid")]
pub(in crate::view) static ASCENDING: Icon = Icon {
    name: "sort-ascending",
    view: 16.0,
    body: r#"<path d="M3 4H7M3 8H10M3 12H13" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// Lines that get shorter: the order goes down.
#[cfg(feature = "data-grid")]
pub(in crate::view) static DESCENDING: Icon = Icon {
    name: "sort-descending",
    view: 16.0,
    body: r#"<path d="M3 4H13M3 8H10M3 12H7" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// Two arrows: there is no order yet.
#[cfg(feature = "data-grid")]
pub(in crate::view) static UNSORTED: Icon = Icon {
    name: "sort-none",
    view: 16.0,
    body: r#"<path d="M5.5 6L8 3.5L10.5 6M5.5 10L8 12.5L10.5 10" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// Six dots: this can be carried to another place.
#[cfg(any(
    feature = "data-grid",
    feature = "form-designer",
    feature = "rule-editor"
))]
pub(in crate::view) static GRIP: Icon = Icon {
    name: "grip",
    view: 16.0,
    body: r#"<path d="M6 4H6.01M10 4H10.01M6 8H6.01M10 8H10.01M6 12H6.01M10 12H10.01" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" fill="none"/>"#,
};

/// Three dots: there is more to choose.
#[cfg(any(
    feature = "data-grid",
    feature = "form-designer",
    feature = "rule-editor",
    feature = "talks"
))]
pub(in crate::view) static MORE: Icon = Icon {
    name: "more",
    view: 16.0,
    body: r#"<path d="M3.5 8H3.51M8 8H8.01M12.5 8H12.51" stroke="currentColor" stroke-width="2" stroke-linecap="round" fill="none"/>"#,
};

/// A window with a column at its right.
#[cfg(feature = "data-grid")]
pub(in crate::view) static SIDE_PANEL: Icon = Icon {
    name: "side-panel",
    view: 16.0,
    body: r#"<path d="M4 3H12A2 2 0 0 1 14 5V11A2 2 0 0 1 12 13H4A2 2 0 0 1 2 11V5A2 2 0 0 1 4 3ZM10 3.5V12.5" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};
