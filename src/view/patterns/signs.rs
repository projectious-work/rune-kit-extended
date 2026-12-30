//! Signs that several views show and Rune Kit does not have.

use rune::Icon;

/// An arrow back.
#[cfg(any(feature = "canvas", feature = "editors", feature = "viewers"))]
pub(in crate::view) static UNDO: Icon = Icon {
    name: "undo",
    view: 16.0,
    body: r#"<path d="M5.5 3L2.5 6L5.5 9M2.8 6H9.5A3.7 3.7 0 0 1 9.5 13H6.5" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// An arrow forth.
#[cfg(any(feature = "canvas", feature = "editors", feature = "viewers"))]
pub(in crate::view) static REDO: Icon = Icon {
    name: "redo",
    view: 16.0,
    body: r#"<path d="M10.5 3L13.5 6L10.5 9M13.2 6H6.5A3.7 3.7 0 0 0 6.5 13H9.5" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// An arrow upwards, to go one place up.
#[cfg(feature = "data-grid")]
pub(in crate::view) static UP: Icon = Icon {
    name: "arrow-up",
    view: 16.0,
    body: r#"<path d="M8 13V3.5M4.3 7L8 3.3L11.7 7" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// An arrow downwards, to go one place down.
#[cfg(feature = "data-grid")]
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

/// The sign of a sum.
#[cfg(feature = "data-grid")]
pub(in crate::view) static SUM: Icon = Icon {
    name: "sum",
    view: 16.0,
    body: r#"<path d="M11.8 4.7V3.2H4.2L8.4 8L4.2 12.8H11.8V11.3" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};
