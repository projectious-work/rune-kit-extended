//! `CanvasLookMessages`: the texts of the panel that changes the look of what is chosen on a canvas.

use rune_kit::{Kit, KitExt};

/// The texts of the panel for the look of elements on a canvas, in English by default. The `Kit`
/// carries them, so a host replaces them once with `Kit::with_ext`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CanvasLookMessages {
    /// The name of the panel.
    pub look: String,
    /// Beside a property that is not the same in all chosen elements.
    pub mixed: String,
    /// Shown where all chosen elements are locked.
    pub all_locked: String,
    /// The color of lines and texts.
    pub ink: String,
    /// The color of areas.
    pub fill: String,
    /// The choice of areas without a color.
    pub no_fill: String,
    /// The color of text, which is dark on light and light on dark.
    pub color_ink: String,
    /// A color: gray.
    pub color_gray: String,
    /// A color: red.
    pub color_red: String,
    /// A color: orange.
    pub color_orange: String,
    /// A color: yellow.
    pub color_yellow: String,
    /// A color: green.
    pub color_green: String,
    /// A color: teal.
    pub color_teal: String,
    /// A color: blue.
    pub color_blue: String,
    /// A color: violet.
    pub color_violet: String,
    /// The button and the field for a color of the user's own.
    pub own_color: String,
    /// The same button while such a color is in use; knows `{color}`.
    pub own_color_is: String,
    /// The button that takes the typed color.
    pub use_color: String,
    /// The error of a text that is no color; knows `{example}`.
    pub wrong_color: String,
    /// How areas are filled.
    pub hatch: String,
    /// A pattern: slanted lines.
    pub hatch_lines: String,
    /// A pattern: crossed lines.
    pub hatch_crossed: String,
    /// A pattern: zigzag.
    pub hatch_zigzag: String,
    /// A pattern: solid.
    pub hatch_solid: String,
    /// The width of lines.
    pub width: String,
    /// A width: thin.
    pub width_thin: String,
    /// A width: medium.
    pub width_medium: String,
    /// A width: bold.
    pub width_bold: String,
    /// A width: very bold.
    pub width_heavy: String,
    /// The dashes of lines.
    pub dashes: String,
    /// A line without dashes.
    pub dashes_solid: String,
    /// A line of dashes.
    pub dashes_dashed: String,
    /// A line of dots.
    pub dashes_dotted: String,
    /// How much it looks drawn by hand.
    pub hand: String,
    /// Straight lines.
    pub hand_ruler: String,
    /// Lines that waver a little.
    pub hand_calm: String,
    /// Lines that waver a lot.
    pub hand_quick: String,
    /// The corners of shapes.
    pub corners: String,
    /// Sharp corners.
    pub corners_sharp: String,
    /// Round corners.
    pub corners_round: String,
    /// How a line goes from point to point.
    pub course: String,
    /// A line with corners.
    pub course_sharp: String,
    /// A line in curves.
    pub course_curved: String,
    /// A line along the axes.
    pub course_elbow: String,
    /// What stands at the start of a line.
    pub start: String,
    /// What stands at the end of a line.
    pub end: String,
    /// An end of a line: nothing.
    pub head_none: String,
    /// An end of a line: arrow.
    pub head_arrow: String,
    /// An end of a line: triangle.
    pub head_triangle: String,
    /// An end of a line: empty triangle.
    pub head_triangle_edge: String,
    /// An end of a line: bar.
    pub head_bar: String,
    /// An end of a line: dot.
    pub head_dot: String,
    /// An end of a line: circle.
    pub head_circle: String,
    /// An end of a line: diamond.
    pub head_diamond: String,
    /// An end of a line: empty diamond.
    pub head_diamond_edge: String,
    /// An end of a line in a diagram of tables.
    pub head_one: String,
    /// An end of a line in a diagram of tables.
    pub head_many: String,
    /// An end of a line in a diagram of tables.
    pub head_one_or_many: String,
    /// The font of texts.
    pub font: String,
    /// Letters as if written by hand.
    pub font_hand: String,
    /// The font of the application.
    pub font_plain: String,
    /// The font for code.
    pub font_code: String,
    /// The size of letters.
    pub size: String,
    /// A size: small.
    pub size_small: String,
    /// A size: medium.
    pub size_medium: String,
    /// A size: large.
    pub size_large: String,
    /// A size: very large.
    pub size_huge: String,
    /// Where the lines of a text begin.
    pub align: String,
    /// Lines begin at the left.
    pub align_left: String,
    /// Lines stand in the middle.
    pub align_center: String,
    /// Lines end at the right.
    pub align_right: String,
    /// How much an element hides what is below it.
    pub opacity: String,
    /// A share; knows `{value}`.
    pub percent: String,
    /// The buttons that change what lies above what.
    pub order: String,
    /// A button: bring to front.
    pub to_front: String,
    /// A button: bring forward.
    pub forward: String,
    /// A button: send backward.
    pub backward: String,
    /// A button: send to back.
    pub to_back: String,
    /// The buttons that align, spread and mirror.
    pub arrange: String,
    /// A button: align left sides.
    pub at_left: String,
    /// A button: center side by side.
    pub at_center: String,
    /// A button: align right sides.
    pub at_right: String,
    /// A button: align upper sides.
    pub at_top: String,
    /// A button: center above each other.
    pub at_middle: String,
    /// A button: align lower sides.
    pub at_bottom: String,
    /// A button: same distances from left to right.
    pub spread_across: String,
    /// A button: same distances from top to bottom.
    pub spread_down: String,
    /// A button: mirror left to right.
    pub flip_across: String,
    /// A button: mirror top to bottom.
    pub flip_down: String,
    /// The buttons that act on all that is chosen.
    pub actions: String,
    /// A button: group.
    pub group: String,
    /// A button: ungroup.
    pub ungroup: String,
    /// A button: duplicate.
    pub duplicate: String,
    /// A button: lock.
    pub lock: String,
    /// A button: unlock.
    pub unlock: String,
    /// A button: delete.
    pub delete: String,
    /// The button that closes the sheet on a phone.
    pub close: String,
    /// The handle that makes the sheet on a phone higher or lower.
    pub resize: String,
}

impl Default for CanvasLookMessages {
    fn default() -> CanvasLookMessages {
        CanvasLookMessages {
            look: "Look".into(),
            mixed: "Mixed".into(),
            all_locked: "What is chosen is locked.".into(),
            ink: "Stroke".into(),
            fill: "Fill".into(),
            no_fill: "No fill".into(),
            color_ink: "Ink".into(),
            color_gray: "Gray".into(),
            color_red: "Red".into(),
            color_orange: "Orange".into(),
            color_yellow: "Yellow".into(),
            color_green: "Green".into(),
            color_teal: "Teal".into(),
            color_blue: "Blue".into(),
            color_violet: "Violet".into(),
            own_color: "Own color".into(),
            own_color_is: "Own color {color}".into(),
            use_color: "Use this color".into(),
            wrong_color: "Type a color such as {example}.".into(),
            hatch: "Pattern".into(),
            hatch_lines: "Slanted lines".into(),
            hatch_crossed: "Crossed lines".into(),
            hatch_zigzag: "Zigzag".into(),
            hatch_solid: "Solid".into(),
            width: "Width".into(),
            width_thin: "Thin".into(),
            width_medium: "Medium".into(),
            width_bold: "Bold".into(),
            width_heavy: "Very bold".into(),
            dashes: "Dashes".into(),
            dashes_solid: "Solid line".into(),
            dashes_dashed: "Dashed".into(),
            dashes_dotted: "Dotted".into(),
            hand: "Style".into(),
            hand_ruler: "With a ruler".into(),
            hand_calm: "Calm hand".into(),
            hand_quick: "Quick hand".into(),
            corners: "Corners".into(),
            corners_sharp: "Sharp".into(),
            corners_round: "Round".into(),
            course: "Line".into(),
            course_sharp: "Straight".into(),
            course_curved: "Curved".into(),
            course_elbow: "With right angles".into(),
            start: "Start".into(),
            end: "End".into(),
            head_none: "Nothing".into(),
            head_arrow: "Arrow".into(),
            head_triangle: "Triangle".into(),
            head_triangle_edge: "Empty triangle".into(),
            head_bar: "Bar".into(),
            head_dot: "Dot".into(),
            head_circle: "Circle".into(),
            head_diamond: "Diamond".into(),
            head_diamond_edge: "Empty diamond".into(),
            head_one: "One".into(),
            head_many: "Many".into(),
            head_one_or_many: "One or many".into(),
            font: "Font".into(),
            font_hand: "Handwriting".into(),
            font_plain: "Plain".into(),
            font_code: "Code".into(),
            size: "Text size".into(),
            size_small: "Small".into(),
            size_medium: "Medium".into(),
            size_large: "Large".into(),
            size_huge: "Very large".into(),
            align: "Text align".into(),
            align_left: "Left".into(),
            align_center: "Centered".into(),
            align_right: "Right".into(),
            opacity: "Opacity".into(),
            percent: "{value}%".into(),
            order: "Layers".into(),
            to_front: "Bring to front".into(),
            forward: "Bring forward".into(),
            backward: "Send backward".into(),
            to_back: "Send to back".into(),
            arrange: "Arrange".into(),
            at_left: "Align left sides".into(),
            at_center: "Center side by side".into(),
            at_right: "Align right sides".into(),
            at_top: "Align upper sides".into(),
            at_middle: "Center above each other".into(),
            at_bottom: "Align lower sides".into(),
            spread_across: "Same distances from left to right".into(),
            spread_down: "Same distances from top to bottom".into(),
            flip_across: "Mirror left to right".into(),
            flip_down: "Mirror top to bottom".into(),
            actions: "Actions".into(),
            group: "Group".into(),
            ungroup: "Ungroup".into(),
            duplicate: "Duplicate".into(),
            lock: "Lock".into(),
            unlock: "Unlock".into(),
            delete: "Delete".into(),
            close: "Close".into(),
            resize: "Resize".into(),
        }
    }
}

impl KitExt for CanvasLookMessages {
    fn derive(_: &Kit) -> CanvasLookMessages {
        CanvasLookMessages::default()
    }
}
