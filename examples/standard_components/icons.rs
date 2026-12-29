//! The icons of the copied examples under the names of their source, from the theme and from Rune Kit.

use rune::Icon;
use rune_kit_extended::rune_kit::glyphs;
use rune_kit_extended::view::theme_projectious::rune_theme_projectious::icons as theme;

pub use rune_kit_extended::rune_kit::shell::SIDEBAR;
pub use theme::{
    BOOKMARK as ARCHIVE, CHECK, CHEVRON_RIGHT, CIRCLE_CHECK, CODE, COPY, EDIT, LIST as BULLET_LIST,
    MESSAGE as COMMENT, PLUS, SETTINGS as SETTINGS_GEAR, SHIELD, TERMINAL_2 as TERMINAL,
    UPLOAD as ARROW_UP, WORLD as GLOBE, X as XMARK_SMALL,
};

/// The icon for a name of the source.
pub fn named(name: &str) -> Option<&'static Icon> {
    Some(match name {
        "archive" => &ARCHIVE,
        "arrow-left" => &theme::ARROW_LEFT,
        "arrow-right" => &theme::ARROW_RIGHT,
        "arrow-up-right" | "outline-arrow-to-corner-top-right" => &theme::ARROW_UP_RIGHT,
        "branch" => &theme::GIT_BRANCH,
        "check" => &CHECK,
        "chevron-down" => &theme::CHEVRON_DOWN,
        "close" => &XMARK_SMALL,
        "code-slash" => &CODE,
        "edit" => &EDIT,
        "folder" | "workspace" => &theme::FOLDER,
        "graduation-cap" => &theme::NOTEBOOK,
        "help" => &theme::HELP_CIRCLE,
        "magnifying-glass" => &theme::SEARCH,
        "menu" => &theme::MENU_2,
        "monitor" => &theme::DEVICE_LAPTOP,
        "outline-copy" => &COPY,
        "outline-dots" => &theme::DOTS,
        "outline-eye" => &theme::EYE,
        "outline-eye-slash" => &theme::EYE_OFF,
        "outline-hexagonal-warning" => &theme::ALERT_TRIANGLE,
        "review" => &theme::CHECKS,
        "settings-gear" => &SETTINGS_GEAR,
        "trash" => &theme::TRASH,
        _ => return None,
    })
}

/// Every icon of Rune Kit.
pub static KIT: &[(&str, &Icon)] = &[
    ("check", &glyphs::CHECK),
    ("check small", &glyphs::CHECK_SMALL),
    ("chevron down", &glyphs::CHEVRON_DOWN),
    ("chevron up", &glyphs::CHEVRON_UP),
    ("caret right", &glyphs::CARET_RIGHT),
    ("triangle down", &glyphs::TRIANGLE_DOWN),
    ("close", &glyphs::CLOSE),
    ("copy", &glyphs::COPY),
    ("search", &glyphs::SEARCH),
    ("circle x", &glyphs::CIRCLE_X),
    ("lock", &glyphs::LOCK),
    ("eye", &glyphs::EYE),
    ("eye off", &glyphs::EYE_OFF),
    ("triangle right", &glyphs::TRIANGLE_RIGHT),
    ("dash", &glyphs::DASH),
    ("eyedropper", &glyphs::EYEDROPPER),
    ("mic", &glyphs::MIC),
    ("keyboard", &glyphs::KEYBOARD),
    ("cursor text", &glyphs::CURSOR_TEXT),
    ("arrow right", &glyphs::ARROW_RIGHT),
    ("sparkle", &glyphs::SPARKLE),
    ("star", &glyphs::STAR),
    ("star filled", &glyphs::STAR_FILLED),
    ("minus", &glyphs::MINUS),
    ("plus", &glyphs::PLUS),
    ("clock", &glyphs::CLOCK),
    ("calendar", &glyphs::CALENDAR),
    ("chevron left", &glyphs::CHEVRON_LEFT),
    ("chevron right", &glyphs::CHEVRON_RIGHT),
    ("chevrons left", &glyphs::CHEVRONS_LEFT),
    ("chevrons right", &glyphs::CHEVRONS_RIGHT),
    ("fit", &glyphs::FIT),
    ("info", &glyphs::INFO),
    ("warning", &glyphs::WARNING),
    ("circle check", &glyphs::CIRCLE_CHECK),
    ("resize grip", &glyphs::RESIZE_GRIP),
    ("folder", &glyphs::FOLDER),
    ("folder open", &glyphs::FOLDER_OPEN),
    ("file", &glyphs::FILE),
    ("file code", &glyphs::FILE_CODE),
    ("file text", &glyphs::FILE_TEXT),
    ("file image", &glyphs::FILE_IMAGE),
];

/// Those for files and folders.
pub static FILES: &[(&str, &Icon)] = &[
    ("folder", &glyphs::FOLDER),
    ("folder open", &glyphs::FOLDER_OPEN),
    ("file", &glyphs::FILE),
    ("file code", &glyphs::FILE_CODE),
    ("file text", &glyphs::FILE_TEXT),
    ("file image", &glyphs::FILE_IMAGE),
];
