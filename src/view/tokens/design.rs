//! `Design`, the design layer over Rune's `Kit` (`design-layer@v5`): type, spacing, shape, depth,
//! sizes, motion, states, covers and icons. A theme sets what it wants and derives the rest.
//!
//! Components read the values without color through [`measures`], which computes no contrast, so
//! that rows built in a loop stay cheap.

use rune::{Color, Easing, Family, Shadow, TextStyle};
use rune_kit::{CheckboxColors, FieldMetrics, FocusRingMetrics, Kit, KitExt, RadioLook};
#[cfg(feature = "patterns")]
use rune_kit::{SegmentedControl, SegmentedLook, SegmentedMetrics};

/// The design layer. Attach it with [`Design::apply`]; without one, `Kit::ext` derives the
/// neutral layer.
#[derive(Clone, Debug, PartialEq)]
pub struct Design {
    /// Distances by step and by purpose, as at the density `Regular`; [`Design::spacing`] scales
    /// the purposes by the density.
    pub space: Space,
    /// Text styles and their families.
    pub text: TextRoles,
    /// Corners and line widths.
    pub shape: ShapeRoles,
    /// The levels page, card, floating and dialog, in this order.
    pub level: [Level; 4],
    /// Sizes of rows, targets and pages.
    pub size: Size,
    /// Widths at which a layout changes.
    pub breakpoint: Breakpoint,
    /// Durations and curves.
    pub motion: MotionRoles,
    /// Colors and widths of control states.
    pub state: StateRoles,
    /// Covers behind overlays.
    pub scrim: Scrim,
    /// Icon sizes.
    pub icon: IconRoles,
    /// How tight the distances are. Change it with [`Design::with_density`], which sets the row
    /// height too.
    pub density: Density,
}

/// Distances in points: a scale of steps, and purposes that components ask for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Space {
    /// Step 1.
    pub s1: f32,
    /// Step 2.
    pub s2: f32,
    /// Step 3.
    pub s3: f32,
    /// Step 4.
    pub s4: f32,
    /// Step 5.
    pub s5: f32,
    /// Step 6.
    pub s6: f32,
    /// Step 7.
    pub s7: f32,
    /// Step 8.
    pub s8: f32,
    /// Step 9.
    pub s9: f32,
    /// Between a sign and what it marks.
    pub hairline: f32,
    /// Between the parts of one control, a field and its help, a heading and its group.
    pub control: f32,
    /// Between separate controls, beside and below each other.
    pub related: f32,
    /// Between groups of controls with a topic of their own.
    pub group: f32,
    /// Between sections, and around an empty state.
    pub section: f32,
    /// Inside a panel or notice.
    pub panel: f32,
    /// Inside a page.
    pub page: f32,
}

/// The family of a text style, named by purpose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontPurpose {
    /// The family of headings.
    Heading,
    /// The family of running text.
    Body,
    /// The family of code.
    Code,
}

/// One text style.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeStyle {
    /// Size in points.
    pub size: f32,
    /// Weight, such as 400 or 500.
    pub weight: f32,
    /// Line height in points; 0 means 1.25 times the size.
    pub line_height: f32,
    /// Added letter spacing in points.
    pub letter_spacing: f32,
    /// Which of the families.
    pub family: FontPurpose,
}

/// The font family of each purpose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Families {
    /// Headings.
    pub heading: Family,
    /// Running text.
    pub body: Family,
    /// Code.
    pub code: Family,
}

/// The text styles. [`TextRoles::style`] gives Rune's style of one of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextRoles {
    /// The largest title.
    pub display: TypeStyle,
    /// Heading of level 1.
    pub h1: TypeStyle,
    /// Heading of level 2.
    pub h2: TypeStyle,
    /// Heading of level 3.
    pub h3: TypeStyle,
    /// Heading of level 4.
    pub h4: TypeStyle,
    /// Heading of level 5, such as the title of a chart.
    pub h5: TypeStyle,
    /// Large running text.
    pub body_large: TypeStyle,
    /// Running text.
    pub body: TypeStyle,
    /// Captions and small labels.
    pub caption: TypeStyle,
    /// A short line above a heading.
    pub overline: TypeStyle,
    /// Code.
    pub code: TypeStyle,
    /// The family of each purpose.
    pub families: Families,
}

impl TextRoles {
    /// Rune's text style of `style`, with the family of its purpose.
    pub fn style(&self, style: TypeStyle) -> TextStyle {
        let family = match style.family {
            FontPurpose::Heading => self.families.heading,
            FontPurpose::Body => self.families.body,
            FontPurpose::Code => self.families.code,
        };
        TextStyle {
            line_height: style.line_height,
            tracking: style.letter_spacing,
            family,
            ..TextStyle::new(style.size, style.weight)
        }
    }

    /// Body from the control text, caption from the small text but legible, code from the mono text, and
    /// headings that differ clearly and grow with the control text.
    fn derive(kit: &Kit) -> TextRoles {
        let ty = &kit.ty;
        let from = |s: TextStyle, family| TypeStyle {
            size: s.size,
            weight: s.weight,
            line_height: s.line_height,
            letter_spacing: s.tracking,
            family,
        };
        let medium = ty.ui_medium;
        // Large text keeps the line height of the medium text in proportion.
        let ratio = if medium.line_height > 0.0 && medium.size > 0.0 {
            medium.line_height / medium.size
        } else {
            1.25
        };
        let body_large = {
            let size = ty.ui.size + 2.0;
            TypeStyle {
                size,
                line_height: (size * ratio.min(1.4)).round(),
                ..from(ty.ui, FontPurpose::Body)
            }
        };
        let scale = medium.size / CONTROL_TEXT;
        let [display, h1, h2, h3, h4, h5] = HEADINGS.map(|[size, weight, line]| TypeStyle {
            size: size * scale,
            weight,
            line_height: size * line * scale,
            ..from(medium, FontPurpose::Heading)
        });
        // Rune's neutral small text, 11 on 12 points, is too tight to read in lines.
        let legible = |small: TextStyle| TypeStyle {
            size: small.size.max(SMALL_SIZE),
            line_height: small.line_height.max(SMALL_LINE),
            ..from(small, FontPurpose::Body)
        };
        TextRoles {
            display,
            h1,
            h2,
            h3,
            h4,
            h5,
            body_large,
            body: from(ty.ui, FontPurpose::Body),
            caption: legible(ty.small),
            overline: legible(ty.small_medium),
            code: from(ty.mono, FontPurpose::Code),
            families: Families {
                heading: medium.family,
                body: ty.ui.family,
                code: ty.mono.family,
            },
        }
    }
}

/// Corner radii and line widths, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
// Not `Shape` as the specification names it: `render-boundary` keeps that name, Rune's, to
// `view.render`.
pub struct ShapeRoles {
    /// Corners of small marks.
    pub small: f32,
    /// Corners of controls.
    pub control: f32,
    /// Corners of panels.
    pub panel: f32,
    /// Corners of overlays.
    pub overlay: f32,
    /// A radius that rounds fully.
    pub full: f32,
    /// Width of a line.
    pub line: f32,
    /// Width of a line that marks something.
    pub line_strong: f32,
}

/// One level of depth.
#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    /// Its surface.
    pub surface: Color,
    /// Light edge, painted before the shadow.
    pub rim: Vec<Shadow>,
    /// Shadow.
    pub shadow: Vec<Shadow>,
}

/// Sizes in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    /// Row of a grid or list.
    pub row: f32,
    /// Least size of a target for touch.
    pub touch: f32,
    /// Widest running text.
    pub reading: f32,
    /// Widest page content.
    pub content: f32,
    /// Between the columns of a page.
    pub gutter: f32,
}

/// The class of a width.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum WidthClass {
    /// Below `Breakpoint::small`.
    Narrow,
    /// From `Breakpoint::small`.
    Small,
    /// From `Breakpoint::medium`.
    Medium,
    /// From `Breakpoint::large`.
    Large,
    /// From `Breakpoint::wide`.
    Wide,
}

/// The widths at which a layout changes, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Breakpoint {
    /// Where `Small` begins.
    pub small: f32,
    /// Where `Medium` begins.
    pub medium: f32,
    /// Where `Large` begins.
    pub large: f32,
    /// Where `Wide` begins.
    pub wide: f32,
}

impl Breakpoint {
    /// The largest class whose width is not above `width`; `Narrow` below the first.
    pub fn class(&self, width: f32) -> WidthClass {
        [
            (self.wide, WidthClass::Wide),
            (self.large, WidthClass::Large),
            (self.medium, WidthClass::Medium),
            (self.small, WidthClass::Small),
        ]
        .into_iter()
        .find(|(from, _)| *from <= width)
        .map_or(WidthClass::Narrow, |(_, class)| class)
    }
}

/// Durations in seconds and curves. Under reduced motion, components change without movement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionRoles {
    /// A change within a control.
    pub micro: f32,
    /// A usual change.
    pub standard: f32,
    /// Something that unfolds.
    pub expand: f32,
    /// A change of page.
    pub page: f32,
    /// The curve of what comes: it slows down.
    pub enter: Easing,
    /// The curve of what goes: it speeds up.
    pub leave: Easing,
}

/// Colors and widths of the states of controls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StateRoles {
    /// Edge of a field or box; at least 3 to 1.
    pub control_edge: Color,
    /// Quiet text; at least 4.5 to 1.
    pub text_quiet: Color,
    /// Focus ring; at least 3 to 1.
    pub focus: Color,
    /// Width of the focus ring.
    pub focus_width: f32,
    /// Distance of the focus ring outward from the edge.
    pub focus_offset: f32,
    /// Opacity of what is disabled.
    pub disabled_opacity: f32,
    /// Text on the solid success color.
    pub on_success: Color,
    /// Text on the solid warning color.
    pub on_warning: Color,
    /// Text on the solid danger color.
    pub on_danger: Color,
    /// Text on the solid info color.
    pub on_info: Color,
}

/// Covers behind overlays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scrim {
    /// Behind a dialog.
    pub dialog: Color,
    /// Behind the command palette.
    pub palette: Color,
    /// Behind an image view.
    pub image: Color,
}

/// Icon sizes and the stroke width, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconRoles {
    /// Beside small text.
    pub small: f32,
    /// Beside running text.
    pub regular: f32,
    /// A sign of its own.
    pub large: f32,
    /// The sign of an empty or failed state.
    pub sign: f32,
    /// Stroke width of an outline icon.
    pub stroke: f32,
}

/// How tight the distances are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Density {
    /// Three quarters of the distances of `Regular`, rows of 24 points.
    Compact,
    /// The neutral distances, rows of 28 points.
    #[default]
    Regular,
    /// A quarter more, rows of 36 points.
    Comfortable,
}

impl Density {
    /// The factor on the purposes of [`Space`].
    pub fn scale(self) -> f32 {
        match self {
            Density::Compact => 0.75,
            Density::Regular => 1.0,
            Density::Comfortable => 1.25,
        }
    }

    /// The height of a row. 24 points is the least height of a target in WCAG 2.2 (2.5.8).
    pub fn row(self) -> f32 {
        match self {
            Density::Compact => 24.0,
            Density::Regular => 28.0,
            Density::Comfortable => 36.0,
        }
    }
}

const SPACE: Space = Space {
    s1: 4.0,
    s2: 8.0,
    s3: 12.0,
    s4: 16.0,
    s5: 24.0,
    s6: 32.0,
    s7: 48.0,
    s8: 64.0,
    s9: 96.0,
    hairline: 2.0,
    control: 4.0,
    related: 8.0,
    group: 16.0,
    section: 24.0,
    panel: 16.0,
    page: 24.0,
};

const ICON: IconRoles = IconRoles {
    small: 12.0,
    regular: 16.0,
    large: 24.0,
    sign: 28.0,
    stroke: 1.5,
};

/// Size, weight and line height of the headings from `display` to `h5`, for control text of
/// [`CONTROL_TEXT`] points. Steps of a point or two would be too little to see what belongs under what.
const HEADINGS: [[f32; 3]; 6] = [
    [40.0, 700.0, 1.1],
    [32.0, 700.0, 1.2],
    [26.0, 600.0, 1.2],
    [22.0, 600.0, 1.25],
    [18.0, 600.0, 1.3],
    [15.0, 600.0, 1.35],
];
/// The size of the control text in Rune's neutral `Kit`.
const CONTROL_TEXT: f32 = 13.0;

/// The least size and line height of the neutral small text.
const SMALL_SIZE: f32 = 12.0;
const SMALL_LINE: f32 = 16.0;
const FOCUS_WIDTH: f32 = 2.0;
const FOCUS_OFFSET: f32 = 2.0;
const TOUCH: f32 = 44.0;

impl Space {
    /// The purposes scaled by `density`, to whole points and never below 1; the steps stay.
    fn scaled(mut self, density: Density) -> Space {
        let factor = density.scale();
        for purpose in [
            &mut self.hairline,
            &mut self.control,
            &mut self.related,
            &mut self.group,
            &mut self.section,
            &mut self.panel,
            &mut self.page,
        ] {
            *purpose = (*purpose * factor).round().max(1.0);
        }
        self
    }
}

fn shape(kit: &Kit) -> ShapeRoles {
    ShapeRoles {
        small: kit.radius.sm,
        control: kit.radius.md,
        panel: kit.radius.lg,
        overlay: kit.radius.xl,
        full: 9999.0,
        line: 1.0,
        line_strong: 2.0,
    }
}

fn size(density: Density) -> Size {
    Size {
        row: density.row(),
        touch: TOUCH,
        reading: 680.0,
        content: 1200.0,
        gutter: 16.0,
    }
}

/// What components read of the layer: the values without color, with the distances scaled by the
/// density and, on touch, rows as high as a target.
#[cfg(feature = "patterns")]
#[derive(Clone, Copy, Debug)]
#[allow(dead_code, reason = "each feature reads its own part")]
pub(in crate::view) struct Measures {
    pub(in crate::view) space: Space,
    pub(in crate::view) shape: ShapeRoles,
    pub(in crate::view) size: Size,
    pub(in crate::view) icon: IconRoles,
    pub(in crate::view) focus_width: f32,
    /// The least size of a control: the touch target on touch, otherwise 0.
    pub(in crate::view) target: f32,
}

#[cfg(feature = "patterns")]
impl Measures {
    /// The room that a focus ring drawn inside a box needs around what it holds.
    #[allow(dead_code, reason = "only charts draw their own ring")]
    pub(in crate::view) fn ring(&self) -> f32 {
        self.focus_width + self.shape.line
    }

    /// Lets `list`, a child of a column that clips where it scrolls, reach `room` points out on both
    /// sides. What it holds keeps in line with what stands above it, and its focus rings have room.
    #[allow(dead_code, reason = "only some features have lists of controls")]
    pub(in crate::view) fn reach_out(list: rune::El, room: f32) -> rune::El {
        list.self_stretch().px(room).mx(-room)
    }
}

/// The measures of the layer of `kit`.
#[cfg(feature = "patterns")]
pub(in crate::view) fn measures(kit: &Kit) -> Measures {
    let own = kit.ext_override::<Design>();
    let density = own.map_or_else(Density::default, |d| d.density);
    let mut size = own.map_or_else(|| size(density), |d| d.size);
    let target = if kit.touch_controls() {
        size.touch
    } else {
        0.0
    };
    size.row = size.row.max(target);
    Measures {
        space: own.map_or(SPACE, |d| d.space).scaled(density),
        shape: own.map_or_else(|| shape(kit), |d| d.shape),
        size,
        icon: own.map_or(ICON, |d| d.icon),
        focus_width: own.map_or(FOCUS_WIDTH, |d| d.state.focus_width),
        target,
    }
}

/// The kit for a `SegmentedControl`, whose segments are as high as a finger needs on touch. Rune
/// keeps their height there.
#[cfg(feature = "patterns")]
pub(in crate::view) fn segments(kit: &Kit) -> Kit {
    let mut kit = kit.clone();
    let own = kit.metrics.segmented;
    let own = own.unwrap_or_else(|| SegmentedMetrics::kit(&kit));
    let (target, line) = (measures(&kit).target, measures(&kit).shape.line);
    // The segments stand inside the edge of the control, which would cover that of the chosen one.
    let inset = own.inset.max(line);
    let height = if target > 0.0 {
        own.height.max(target + 2.0 * inset)
    } else {
        own.height
    };
    kit.metrics.segmented = Some(SegmentedMetrics {
        height,
        inset,
        ..own
    });
    kit
}

/// How wide a control of [`segments`] is that shows `names` and is as wide as they need.
#[cfg(feature = "charts-special")]
pub(in crate::view) fn segments_width(kit: &Kit, names: &[impl AsRef<str>]) -> f32 {
    let own = segments(kit).metrics.segmented;
    let own = own.unwrap_or_else(|| SegmentedMetrics::kit(kit));
    // The segments are as wide as the widest of them.
    let one = names
        .iter()
        .map(|n| crate::view::render::text_width(n.as_ref(), kit.ty.ui));
    let one = one.fold(0.0, f32::max).ceil() + 2.0 * own.padding_x;
    let count = names.len() as f32;
    one * count + own.gap * (count - 1.0).max(0.0) + 2.0 * own.inset
}

/// `control` as wide as its labels; where that does not fit it scrolls sideways, with signs at its ends.
/// The edge of the chosen segment stands inside it, because the part that scrolls cuts what is outside.
#[cfg(feature = "patterns")]
#[allow(dead_code, reason = "not every feature has segments that scroll")]
pub(in crate::view) fn scrolling(kit: &Kit, control: SegmentedControl) -> SegmentedControl {
    let look = kit.metrics.segmented_look;
    let look = look.unwrap_or_else(|| SegmentedLook::kit(kit));
    control
        .scrolls(true)
        .look(SegmentedLook { flat: true, ..look })
}

/// The text styles of the layer of `kit`.
#[cfg(feature = "patterns")]
#[allow(dead_code, reason = "not every feature draws headings of its own")]
pub(in crate::view) fn text_roles(kit: &Kit) -> TextRoles {
    kit.ext_override::<Design>()
        .map_or_else(|| TextRoles::derive(kit), |d| d.text)
}

/// The style of small text: captions, details and labels.
#[cfg(feature = "patterns")]
pub(in crate::view) fn caption(kit: &Kit) -> TextStyle {
    let roles = text_roles(kit);
    roles.style(roles.caption)
}

/// The style of small text that stands out.
#[cfg(any(
    feature = "canvas",
    feature = "charts-network",
    feature = "charts-special",
    feature = "maps",
    feature = "planning"
))]
pub(in crate::view) fn overline(kit: &Kit) -> TextStyle {
    let roles = text_roles(kit);
    roles.style(roles.overline)
}

fn encode(v: f32) -> f32 {
    if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

fn decode(v: f32) -> f32 {
    if v <= 0.040_45 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

/// `top` over the opaque `below`, blended in encoded sRGB as windows blend by default.
pub(in crate::view) fn blend(top: Color, below: Color) -> Color {
    let channel = |t: f32, b: f32| decode(encode(t) * top.a + encode(b) * (1.0 - top.a));
    Color {
        r: channel(top.r, below.r),
        g: channel(top.g, below.g),
        b: channel(top.b, below.b),
        a: 1.0,
    }
}

/// The contrast of WCAG 2.2 of `color` on the opaque `below`; `Color` is linear light.
pub(in crate::view) fn contrast(color: Color, below: Color) -> f32 {
    let light = |c: Color| c.luminance() + 0.05;
    let (a, b) = (light(blend(color, below)), light(below));
    a.max(b) / a.min(b)
}

/// The surfaces that edges and texts stand on: the page and a card.
fn surfaces(kit: &Kit) -> [Color; 2] {
    let card = blend(kit.c.bg_base, kit.c.white);
    [blend(kit.c.page, card), card]
}

fn reaches(color: Color, on: [Color; 2], least: f32) -> bool {
    on.iter().all(|&below| contrast(color, below) >= least)
}

/// `color`, moved toward `toward` only as far as it takes to reach `least` on both surfaces.
fn readable(color: Color, toward: Color, on: [Color; 2], least: f32) -> Color {
    (0..=20u8)
        .map(|step| color.mix(toward, f32::from(step) / 20.0))
        .find(|&mixed| reaches(mixed, on, least))
        .unwrap_or(toward)
}

/// The edge of controls: the quietest one that still has 3 to 1 on both surfaces, or 4.5 to 1 in a `Kit`
/// with increased contrast.
fn control_edge(kit: &Kit, on: [Color; 2]) -> Color {
    let c = &kit.c;
    let least = if kit.is_increased_contrast() {
        4.5
    } else {
        3.0
    };
    let edge = (0..=16_u8)
        .rev()
        .map(|step| c.icon_muted.mix(c.bg_base, f32::from(step) * 0.05))
        .find(|&edge| reaches(edge, on, least));
    edge.unwrap_or_else(|| readable(c.icon_base, c.text_base, on, least))
}

/// How much lighter each band is than a card where a dark `Kit` has none, in OKLab lightness.
const BAND: f32 = 0.03;
/// How far quiet texts, and the strong line, go toward the text.
const QUIET_TEXT: f32 = 0.5;
const STRONG_LINE: f32 = 1.0 / 3.0;

/// The colors of [`Design::look`].
fn look_colors(kit: &mut Kit) {
    let strong = kit.is_increased_contrast();
    let (dark, on) = (kit.dark, surfaces(kit));
    let c = &mut kit.c;
    // A band as dark as the card or darker would be a hole in it.
    let [lightness, a, b, alpha] = c.bg_base.to_oklab();
    if dark && c.layer_01.to_oklab()[0] <= lightness {
        let step = |by: f32| Color::from_oklab([lightness + by, a, b, alpha]);
        (c.layer_01, c.layer_02) = (step(BAND), step(2.0 * BAND));
    }
    if !strong {
        for text in [&mut c.text_muted, &mut c.text_faint] {
            *text = text.mix(c.text_base, QUIET_TEXT);
        }
        for icon in [&mut c.icon_muted, &mut c.icon_faint] {
            *icon = icon.mix(c.icon_base, QUIET_TEXT);
        }
        c.border_strong = c.border_strong.mix(c.text_base, STRONG_LINE);
    }
    c.text_accent = readable(c.text_accent, c.text_base, on, 4.5);
    // The bars of the window stand out from its ground like a card.
    c.bg_deep = c.bg_base;
}

/// `color`, moved toward the color of text until it can be read as text on the page and on a card.
#[cfg(feature = "chemistry")]
pub(in crate::view) fn readable_text(kit: &Kit, color: Color) -> Color {
    readable(color, kit.c.text_base, surfaces(kit), 4.5)
}

impl StateRoles {
    fn derive(kit: &Kit) -> StateRoles {
        let (c, on) = (&kit.c, surfaces(kit));
        let solid = |fill: Color| {
            let fill = blend(fill, on[1]);
            if contrast(c.white, fill) >= contrast(c.black, fill) {
                c.white
            } else {
                c.black
            }
        };
        StateRoles {
            control_edge: control_edge(kit, on),
            text_quiet: readable(c.text_muted, c.text_base, on, 4.5),
            focus: readable(c.border_focus, c.text_base, on, 3.0),
            focus_width: FOCUS_WIDTH,
            focus_offset: FOCUS_OFFSET,
            disabled_opacity: 0.5,
            on_success: solid(c.success.icon),
            on_warning: solid(c.warning.icon),
            on_danger: solid(c.danger.icon),
            on_info: solid(c.info.icon),
        }
    }
}

fn levels(kit: &Kit) -> [Level; 4] {
    let mut kit = kit.clone();
    settle_rings(&mut kit);
    let level = |surface, shadow: &[Shadow]| Level {
        surface,
        rim: Vec::new(),
        shadow: shadow.to_vec(),
    };
    let e = &kit.elevation;
    [
        level(kit.c.page, &[]),
        level(kit.c.bg_base, &e.raised),
        level(kit.c.bg_base, &e.floating),
        level(kit.c.bg_base, &e.overlay),
    ]
}

/// Gives the rings of `kit` the color that they would be painted in, and leaves them as they are from
/// then on.
fn settle_rings(kit: &mut Kit) {
    let Some(color) = kit.ring.take().map(|ring| ring(&kit.c)) else {
        return;
    };
    let e = &mut kit.elevation;
    let all = [
        &mut e.raised,
        &mut e.floating,
        &mut e.overlay,
        &mut e.button_neutral,
        &mut e.button_contrast,
        &mut e.elements,
        &mut e.switch_off,
        &mut e.switch_on,
        &mut e.md,
        &mut e.knob,
    ];
    for shadow in all.into_iter().flatten().filter(|s| s.blur == 0.0) {
        shadow.color = color;
    }
}

impl KitExt for Design {
    fn derive(kit: &Kit) -> Self {
        let density = Density::default();
        Design {
            space: SPACE,
            text: TextRoles::derive(kit),
            shape: shape(kit),
            level: levels(kit),
            size: size(density),
            breakpoint: Breakpoint {
                small: 640.0,
                medium: 768.0,
                large: 1024.0,
                wide: 1280.0,
            },
            motion: MotionRoles {
                micro: 0.1,
                standard: 0.2,
                expand: 0.3,
                page: 0.4,
                enter: Easing::EASE_OUT,
                leave: Easing::EASE_IN,
            },
            state: StateRoles::derive(kit),
            scrim: Scrim {
                dialog: kit.c.scrim,
                palette: kit.c.scrim,
                image: kit.c.scrim,
            },
            icon: ICON,
            density,
        }
    }
}

impl Design {
    /// The look of this library on `kit`: the layer that `kit` carries or the neutral one, applied, with
    /// clearer quiet texts, filled checked boxes, bars of the window in the color of a card and, in the
    /// dark, bands that are lighter than a card. Lines that only separate or frame stay as quiet as in
    /// `kit`.
    ///
    /// For a system that asks for more contrast, pass `kit.increased_contrast()`; every line then keeps
    /// its strength.
    ///
    /// ```
    /// use rune_kit_extended::rune_kit::Kit;
    /// use rune_kit_extended::view::tokens::Design;
    ///
    /// let kit = Design::look(Kit::neutral(false));
    /// assert!(kit.ext_override::<Design>().is_some());
    /// ```
    #[must_use]
    pub fn look(mut kit: Kit) -> Kit {
        // Marks of charts keep the accent, which as text needs to be darker.
        #[cfg(any(feature = "charts-core", feature = "planning"))]
        let series = kit
            .ext_override::<super::ChartTokens>()
            .is_none()
            .then(|| super::ChartTokens::derive(&kit).series);
        look_colors(&mut kit);
        #[cfg(any(feature = "charts-core", feature = "planning"))]
        if let Some(series) = series {
            let derived = super::ChartTokens::derive(&kit);
            kit = kit.with_ext(super::ChartTokens { series, ..derived });
        }
        // A checked box is as clear as a switch that is on.
        let boxes = kit.metrics.checkbox.unwrap_or(CheckboxColors {
            fill: kit.c.bg_accent,
            border: kit.c.bg_accent,
            mark: kit.c.submit_icon,
            ..CheckboxColors::kit(&kit)
        });
        kit.metrics.checkbox = Some(boxes);
        let own = kit.ext_override::<Design>().cloned();
        own.unwrap_or_else(|| Design::derive(&kit)).apply(kit)
    }

    /// The distances that components use: the purposes scaled by the density.
    pub fn spacing(&self) -> Space {
        self.space.scaled(self.density)
    }

    /// This layer at another density, with its row height.
    pub fn with_density(mut self, density: Density) -> Design {
        self.density = density;
        self.size.row = density.row();
        self
    }

    /// `kit` with this layer attached and with the edges, corners, focus, small and quiet text and dialog
    /// cover that Rune's own controls read. No other field of the `Kit` changes its look.
    ///
    /// A `Kit` with [`Kit::ring`], such as one from a palette, draws every ring in one color of the
    /// palette, which would hide the edge of fields. Its rings get that color here, once, so change
    /// the palette before and not after.
    pub fn apply(self, mut kit: Kit) -> Kit {
        settle_rings(&mut kit);
        let edge = self.state.control_edge;
        kit.c.border_weak = edge;
        let ring = Shadow {
            spread: self.shape.line,
            color: edge,
            ..Shadow::default()
        };
        // Checked boxes and switches, radio buttons, and neutral buttons, which keep their shadow.
        kit.c.std_border = edge;
        let radio = kit.metrics.radio_look;
        kit.metrics.radio_look = Some(RadioLook {
            border_width: self.shape.line,
            unchecked_border: Some(edge),
            checked_border: Some(edge),
            ..radio.unwrap_or_else(|| RadioLook::kit(&kit))
        });
        let button = &mut kit.elevation.button_neutral;
        button.retain(|shadow| shadow.blur > 0.0);
        button.insert(0, ring);
        kit.elevation = std::mem::take(&mut kit.elevation).with_input(vec![ring]);
        kit.c.text_muted = self.state.text_quiet;
        kit.radius.sm = self.shape.small;
        kit.radius.md = self.shape.control;
        kit.radius.lg = self.shape.panel;
        kit.radius.xl = self.shape.overlay;
        kit.c.scrim = self.scrim.dialog;
        kit.ty.small = self.text.style(self.text.caption);
        kit.ty.small_medium = self.text.style(self.text.overline);
        kit.c.border_focus = self.state.focus;
        let (width, offset) = (self.state.focus_width, self.state.focus_offset);
        kit.metrics.focus_ring = Some(FocusRingMetrics { width, offset });
        // After the radii, so that a field without metrics of its own takes the new corners.
        let field = kit.metrics.field.unwrap_or_else(|| FieldMetrics::kit(&kit));
        kit.metrics.field = Some(FieldMetrics {
            focus_width: width,
            focus_offset: offset,
            ..field
        });
        kit.set_ext(self);
        kit
    }
}
