//! The signs of the panel for the look of elements on a canvas.

use rune::Icon;

const fn sign(name: &'static str, body: &'static str) -> Icon {
    Icon {
        name,
        view: 16.0,
        body,
    }
}

/// A sign for the end of a line, and the same mirrored for its start.
macro_rules! ends {
    ($name:literal, $body:literal) => {
        [
            sign(
                concat!("canvas-start-", $name),
                concat!(r#"<g transform="matrix(-1 0 0 1 16 0)">"#, $body, "</g>"),
            ),
            sign(concat!("canvas-end-", $name), $body),
        ]
    };
}

/// A slanted line: no color.
pub(super) static NO_FILL: Icon = sign(
    "canvas-no-fill",
    r#"<path d="M3 13L13 3" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// A number sign: a color by its number.
pub(super) static OWN: Icon = sign(
    "canvas-own-color",
    r#"<path d="M6.5 2.5L5 13.5M11 2.5L9.5 13.5M3 6H13.5M2.5 10H13" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// Slanted lines.
pub(super) static LINES: Icon = sign(
    "canvas-hatch-lines",
    r#"<path d="M2.5 2.5H13.5V13.5H2.5Z" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M2.5 8L8 2.5M2.5 13.5L13.5 2.5M8 13.5L13.5 8" stroke="currentColor" stroke-width="1" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// Crossed lines.
pub(super) static CROSSED: Icon = sign(
    "canvas-hatch-crossed",
    r#"<path d="M2.5 2.5H13.5V13.5H2.5Z" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M2.5 8L8 2.5M2.5 13.5L13.5 2.5M8 13.5L13.5 8M8 2.5L13.5 8M2.5 2.5L13.5 13.5M2.5 8L8 13.5" stroke="currentColor" stroke-width="1" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// One line to and fro.
pub(super) static ZIGZAG: Icon = sign(
    "canvas-hatch-zigzag",
    r#"<path d="M2.5 2.5H13.5V13.5H2.5Z" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M4.5 5L11.5 4.5L4.5 8L11.5 8L4.5 11.5L11.5 11.5" stroke="currentColor" stroke-width="1" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// A filled box.
pub(super) static SOLID: Icon = sign(
    "canvas-hatch-solid",
    r#"<path d="M2 2H14V14H2Z" fill="currentColor"/>"#,
);

/// A thin line.
pub(super) static THIN: Icon = sign(
    "canvas-width-thin",
    r#"<path d="M3 8H13" stroke="currentColor" stroke-width="1" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// A line.
pub(super) static MEDIUM: Icon = sign(
    "canvas-width-medium",
    r#"<path d="M3 8H13" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// A thick line.
pub(super) static BOLD: Icon = sign(
    "canvas-width-bold",
    r#"<path d="M3 8H13" stroke="currentColor" stroke-width="3.5" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// A very thick line.
pub(super) static HEAVY: Icon = sign(
    "canvas-width-heavy",
    r#"<path d="M4 8H12" stroke="currentColor" stroke-width="5.5" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// A line of dashes.
pub(super) static DASHED: Icon = sign(
    "canvas-dashes-dashed",
    r#"<path d="M2 8H4.5M7 8H9.5M12 8H14" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// A line of dots.
pub(super) static DOTTED: Icon = sign(
    "canvas-dashes-dotted",
    r#"<path d="M2.5 8H2.51M6.2 8H6.21M9.8 8H9.81M13.5 8H13.51" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// A straight line.
pub(super) static RULER: Icon = sign(
    "canvas-hand-ruler",
    r#"<path d="M2 11L14 5" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// A line that wavers a little.
pub(super) static CALM: Icon = sign(
    "canvas-hand-calm",
    r#"<path d="M2 10.5C4.5 8 6 7.5 8 8.5C10 9.5 11.5 8 14 5.5" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// A line that wavers a lot.
pub(super) static QUICK: Icon = sign(
    "canvas-hand-quick",
    r#"<path d="M2 9C3.5 4 5 4 5.5 8C6 12.5 7.5 12 8.5 8C9.5 4 11 4.5 11 8C11 11.5 12.5 11.5 14 7" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// A sharp corner.
pub(super) static SHARP: Icon = sign(
    "canvas-corner-sharp",
    r#"<path d="M3 13V3H13" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// A round corner.
pub(super) static ROUND: Icon = sign(
    "canvas-corner-round",
    r#"<path d="M3 13V9A6 6 0 0 1 9 3H13" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// A line with a corner.
pub(super) static STRAIGHT: Icon = sign(
    "canvas-course-straight",
    r#"<path d="M2.5 12L6.5 4L9.5 11L13.5 4" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// A curve.
pub(super) static CURVED: Icon = sign(
    "canvas-course-curved",
    r#"<path d="M2.5 12C5 1 9 16 13.5 4" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// A line with right angles.
pub(super) static ELBOW: Icon = sign(
    "canvas-course-elbow",
    r#"<path d="M2.5 12H8V4H13.5" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// A pencil.
pub(super) static WRITTEN: Icon = sign(
    "canvas-font-hand",
    r#"<path d="M3 13L4 9.8L10.8 3A1.5 1.5 0 0 1 13 5.2L6.2 12L3 13ZM9.5 4.3L11.7 6.5" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// A letter.
pub(super) static PLAIN: Icon = sign(
    "canvas-font-plain",
    r#"<path d="M3.5 13L8 3L12.5 13M5.1 9.5H10.9" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// Angle brackets.
pub(super) static CODE: Icon = sign(
    "canvas-font-code",
    r#"<path d="M5.5 4.5L2 8L5.5 11.5M10.5 4.5L14 8L10.5 11.5" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// Lines that begin at the left.
pub(super) static TEXT_LEFT: Icon = sign(
    "canvas-text-left",
    r#"<path d="M2.5 4H13.5M2.5 8H9M2.5 12H11.5" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// Lines in the middle.
pub(super) static TEXT_CENTER: Icon = sign(
    "canvas-text-center",
    r#"<path d="M2.5 4H13.5M4.7 8H11.3M3.5 12H12.5" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// Lines that end at the right.
pub(super) static TEXT_RIGHT: Icon = sign(
    "canvas-text-right",
    r#"<path d="M2.5 4H13.5M7 8H13.5M4.5 12H13.5" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// An arrow up to a line.
pub(super) static TO_FRONT: Icon = sign(
    "canvas-to-front",
    r#"<path d="M3 2.5H13M8 13.5V5.5M4.8 8.5L8 5.3L11.2 8.5" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// An arrow up.
pub(super) static FORWARD: Icon = sign(
    "canvas-forward",
    r#"<path d="M8 13V3.5M4.5 7L8 3.5L11.5 7" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// An arrow down.
pub(super) static BACKWARD: Icon = sign(
    "canvas-backward",
    r#"<path d="M8 3V12.5M4.5 9L8 12.5L11.5 9" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// An arrow down to a line.
pub(super) static TO_BACK: Icon = sign(
    "canvas-to-back",
    r#"<path d="M3 13.5H13M8 2.5V10.5M4.8 7.5L8 10.7L11.2 7.5" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// Boxes at a line on the left.
pub(super) static AT_LEFT: Icon = sign(
    "canvas-at-left",
    r#"<path d="M2.5 2V14M5 4H13V6.5H5ZM5 9.5H10V12H5Z" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// Boxes on a line from top to bottom.
pub(super) static AT_CENTER: Icon = sign(
    "canvas-at-center",
    r#"<path d="M8 2V4M8 6.5V9.5M8 12V14M3.5 4H12.5V6.5H3.5ZM5.5 9.5H10.5V12H5.5Z" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// Boxes at a line on the right.
pub(super) static AT_RIGHT: Icon = sign(
    "canvas-at-right",
    r#"<path d="M13.5 2V14M3 4H11V6.5H3ZM6 9.5H11V12H6Z" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// Boxes at a line above.
pub(super) static AT_TOP: Icon = sign(
    "canvas-at-top",
    r#"<path d="M2 2.5H14M4 5H6.5V13H4ZM9.5 5H12V10H9.5Z" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// Boxes on a line from left to right.
pub(super) static AT_MIDDLE: Icon = sign(
    "canvas-at-middle",
    r#"<path d="M2 8H4M6.5 8H9.5M12 8H14M4 3.5H6.5V12.5H4ZM9.5 5.5H12V10.5H9.5Z" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// Boxes at a line below.
pub(super) static AT_BOTTOM: Icon = sign(
    "canvas-at-bottom",
    r#"<path d="M2 13.5H14M4 3H6.5V11H4ZM9.5 6H12V11H9.5Z" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// A box between two upright lines.
pub(super) static SPREAD_ACROSS: Icon = sign(
    "canvas-spread-across",
    r#"<path d="M2.5 2.5V13.5M13.5 2.5V13.5M6.5 5H9.5V11H6.5Z" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// A box between two level lines.
pub(super) static SPREAD_DOWN: Icon = sign(
    "canvas-spread-down",
    r#"<path d="M2.5 2.5H13.5M2.5 13.5H13.5M5 6.5H11V9.5H5Z" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// Two triangles beside a line.
pub(super) static FLIP_ACROSS: Icon = sign(
    "canvas-flip-across",
    r#"<path d="M8 2V14M5.5 4V12H1.8ZM10.5 4V12H14.2Z" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// Two triangles above and below a line.
pub(super) static FLIP_DOWN: Icon = sign(
    "canvas-flip-down",
    r#"<path d="M2 8H14M4 5.5H12V1.8ZM4 10.5H12V14.2Z" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// Two boxes in a frame.
pub(super) static GROUP: Icon = sign(
    "canvas-group",
    r#"<path d="M2 4V2H4M12 2H14V4M14 12V14H12M4 14H2V12M4.5 4.5H9V9H4.5ZM9 7H11.5V11.5H7V9" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// Two boxes apart.
pub(super) static UNGROUP: Icon = sign(
    "canvas-ungroup",
    r#"<path d="M2.5 2.5H7.5V7.5H2.5ZM8.5 8.5H13.5V13.5H8.5Z" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// An open lock.
pub(super) static UNLOCK: Icon = sign(
    "canvas-unlock",
    r#"<path d="M3.5 7.5H12.5V13.5H3.5ZM5.5 7.5V5A2.5 2.5 0 0 1 10.2 3.8" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// A bin.
pub(super) static DELETE: Icon = sign(
    "canvas-delete",
    r#"<path d="M2.5 4.5H13.5M6 4.5V2.5H10V4.5M4 4.5L4.7 13.5H11.3L12 4.5M6.8 7V11M9.2 7V11" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// A line.
pub(super) static NOTHING: [Icon; 2] = ends!(
    "none",
    r#"<path d="M1.5 8H14.5" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#
);

/// An open arrow.
pub(super) static ARROW: [Icon; 2] = ends!(
    "arrow",
    r#"<path d="M1.5 8H14" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M10 4L14 8L10 12" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#
);

/// A filled triangle.
pub(super) static TRIANGLE: [Icon; 2] = ends!(
    "triangle",
    r#"<path d="M1.5 8H9" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M8 3.8L14.7 8L8 12.2Z" fill="currentColor"/>"#
);

/// An empty triangle.
pub(super) static TRIANGLE_EDGE: [Icon; 2] = ends!(
    "triangle-edge",
    r#"<path d="M1.5 8H8" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M8.5 4.2L14.3 8L8.5 11.8Z" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#
);

/// A line across.
pub(super) static BAR: [Icon; 2] = ends!(
    "bar",
    r#"<path d="M1.5 8H13.5" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M13.5 4V12" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#
);

/// A filled circle.
pub(super) static DOT: [Icon; 2] = ends!(
    "dot",
    r#"<path d="M1.5 8H9" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/><circle cx="11.5" cy="8" r="3" fill="currentColor"/>"#
);

/// An empty circle.
pub(super) static CIRCLE: [Icon; 2] = ends!(
    "circle",
    r#"<path d="M1.5 8H8.5" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/><circle cx="11.5" cy="8" r="2.7" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#
);

/// A filled diamond.
pub(super) static DIAMOND: [Icon; 2] = ends!(
    "diamond",
    r#"<path d="M1.5 8H8" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M7 8L11 4.8L15 8L11 11.2Z" fill="currentColor"/>"#
);

/// An empty diamond.
pub(super) static DIAMOND_EDGE: [Icon; 2] = ends!(
    "diamond-edge",
    r#"<path d="M1.5 8H7.3" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M7.5 8L11 5.2L14.5 8L11 10.8Z" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#
);

/// Two lines across.
pub(super) static ONE: [Icon; 2] = ends!(
    "one",
    r#"<path d="M1.5 8H14.5" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M10 4.5V11.5M12.5 4.5V11.5" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#
);

/// Three toes.
pub(super) static MANY: [Icon; 2] = ends!(
    "many",
    r#"<path d="M1.5 8H14.5" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M9.5 8L14.5 4M9.5 8L14.5 12" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#
);

/// Three toes and a line across.
pub(super) static ONE_OR_MANY: [Icon; 2] = ends!(
    "one-or-many",
    r#"<path d="M1.5 8H14.5" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M9.5 8L14.5 4M9.5 8L14.5 12M7 4.5V11.5" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#
);

/// The letter A, small.
pub(super) static LETTER_S: Icon = sign(
    "canvas-letter-small",
    r#"<path d="M5.90 10.5L8 5.5L10.10 10.5M6.57 8.90H9.43" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// The letter A, medium.
pub(super) static LETTER_M: Icon = sign(
    "canvas-letter-medium",
    r#"<path d="M5.06 11.5L8 4.5L10.94 11.5M6.00 9.26H10.00" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// The letter A, large.
pub(super) static LETTER_L: Icon = sign(
    "canvas-letter-large",
    r#"<path d="M4.22 12.5L8 3.5L11.78 12.5M5.43 9.62H10.57" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// The letter A, huge.
pub(super) static LETTER_XL: Icon = sign(
    "canvas-letter-huge",
    r#"<path d="M2.96 14.0L8 2.0L13.04 14.0M4.57 10.16H11.43" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);
