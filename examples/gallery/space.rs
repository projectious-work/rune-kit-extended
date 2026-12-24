//! The gallery's own distances and sizes (`GAL-010`). A `Kit` has no distance scale, so the frame
//! and the pages take theirs from here.

pub const XS: f32 = 4.0;
pub const S: f32 = 8.0;
pub const M: f32 = 12.0;
pub const L: f32 = 16.0;
pub const XL: f32 = 24.0;
pub const XXL: f32 = 32.0;

/// The height of the title bar.
pub const BAR: f32 = 48.0;
/// The height of the footer.
pub const FOOT: f32 = 44.0;
/// The width of the navigation, and in a narrow window.
pub const NAV: f32 = 232.0;
pub const NAV_NARROW: f32 = 200.0;
/// Below this width of the window the header and the pages are compact.
pub const COMPACT: f32 = 900.0;
/// Below this width of the window the navigation starts hidden.
pub const NARROW: f32 = 760.0;
/// The widest a page of examples grows, and the start page.
pub const PAGE: f32 = 880.0;
pub const START: f32 = 960.0;
/// The narrowest tile of the start page.
pub const TILE: f32 = 220.0;
/// The size of an icon, and of one that leads a tile.
pub const ICON: f32 = 16.0;
pub const ICON_TILE: f32 = 20.0;
/// The sizes of the whole view, and the one at the start.
pub const ZOOMS: [f32; 7] = [0.8, 0.9, 1.0, 1.15, 1.3, 1.5, 1.75];
pub const ZOOM: f32 = 1.0;
