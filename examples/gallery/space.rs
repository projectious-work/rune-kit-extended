//! The distances and the sizes of the gallery (`GAL-010`). Distances come from the design layer of the
//! `Kit`, so that a theme or density of the host changes them; the sizes of areas are the gallery's own.

use rune::TextStyle;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::tokens::{Design, Space, TextRoles, TypeStyle};

/// The distances by what they separate, and the steps for the margins of a page.
pub fn of(k: &Kit) -> Space {
    k.ext::<Design>().spacing()
}

/// The style of a heading, by its role in the design layer.
pub fn heading(k: &Kit, role: impl Fn(&TextRoles) -> TypeStyle) -> TextStyle {
    let text = k.ext::<Design>().text;
    text.style(role(&text))
}

/// The height of the title bar.
pub const BAR: f32 = 56.0;
/// The height of the footer.
pub const FOOT: f32 = 44.0;
/// The width of the navigation, and in a narrow window.
pub const NAV: f32 = 248.0;
pub const NAV_NARROW: f32 = 220.0;
/// The width of the control that chooses a theme, and of its open list.
pub const THEME: f32 = 176.0;
pub const THEMES: f32 = 260.0;
/// Each of the three colors that a theme shows in that list.
pub const SAMPLE: f32 = 12.0;
/// From this width of the window the header has room for that control; below it is a button.
pub const WIDE: f32 = 1000.0;
/// Below this width of the window the header and the pages are compact.
pub const COMPACT: f32 = 900.0;
/// Below this width of the window the navigation starts hidden.
pub const NARROW: f32 = 760.0;
/// The widest a page of examples grows, and the start page.
pub const PAGE: f32 = 960.0;
pub const START: f32 = 1120.0;
/// The narrowest tile of the start page.
pub const TILE: f32 = 260.0;
/// The least height of a component that fills the window of a phone, with its controls, and of a
/// panel of a dashboard there.
pub const USABLE: f32 = 600.0;
pub const PANEL: f32 = 440.0;
/// The same for a picture whose buttons stand below it, near the thumb.
pub const DRAWN: f32 = 400.0;
/// The same for a picture with a long list below it.
pub const LISTED: f32 = 1040.0;
/// The width of a phone, for the parts that are shown as on one.
pub const PHONE: f32 = 390.0;
/// The width of the task names of a plan on a phone, where the time needs the room.
pub const TREE: f32 = 150.0;
/// The size of an icon, and of one that leads a tile.
pub const ICON: f32 = 16.0;
pub const ICON_TILE: f32 = 20.0;
/// The sizes of the whole view, and the one at the start.
pub const ZOOMS: [f32; 7] = [0.8, 0.9, 1.0, 1.15, 1.3, 1.5, 1.75];
pub const ZOOM: f32 = 1.0;
/// The width of the side column of a page (`layout::side`).
pub const SIDE: f32 = 264.0;
/// The least width of the line that says what happened last in a drawing.
pub const SAID: f32 = 230.0;
/// The width of a table of values beside its chart (`layout::with_values`).
pub const VALUES: f32 = 340.0;
/// The widest form.
pub const FORM: f32 = 420.0;
/// The room at the side of that column, inside of what scrolls: the focus rings need it.
pub fn ring(k: &Kit) -> f32 {
    let state = k.ext::<Design>().state;
    state.focus_width + state.focus_offset
}
/// The dot that says that the gallery records.
pub const DOT: f32 = 8.0;
