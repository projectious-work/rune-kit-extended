//! The field of a source text with a number before each line (`edit-beside`).

use rune::{El, ScrollSpec, TxHandler, col, el, row};
use rune_kit::{
    FieldMetrics, GutterLineFill, Kit, LineNumberGutter, ScrollBar, TextArea, TextAreaMetrics,
};

use crate::view::tokens::text_roles;

/// Where the text is within the field.
pub(in crate::view) const INPUT_PATH: &str = "scroll-scroll-area/scroll/input";

/// What a [`TextArea`] becomes: a field whose numbers go along with the text. A line that goes on below
/// has one number, at its start.
pub(in crate::view) struct Numbered<'a> {
    /// The key of the field.
    pub(in crate::view) key: String,
    /// The text that the field shows.
    pub(in crate::view) source: &'a str,
    /// How many lines the field shows, at least and at most.
    pub(in crate::view) rows: (usize, usize),
    pub(in crate::view) focused: bool,
    pub(in crate::view) invalid: bool,
    /// The line with the mistake, counted from one.
    pub(in crate::view) wrong: Option<usize>,
    /// What a press on the numbers does: it goes into the field.
    pub(in crate::view) press: TxHandler,
}

impl Numbered<'_> {
    pub(in crate::view) fn build(self, area: TextArea, kit: &Kit) -> El {
        let roles = text_roles(kit);
        let mut own = kit.clone();
        let metrics = TextAreaMetrics {
            style: roles.style(roles.code),
            ..TextAreaMetrics::kit(kit)
        };
        own.metrics.text_area = Some(metrics);
        own.metrics.text_area_min_height = Some(0.0);
        // A field without a frame turns all of its text red; here only the mistake is.
        own.c.danger.fg = kit.c.text_base;
        let (line, pad) = (metrics.style.line_px(), metrics.padding.max(0.0));
        let [least, most] = [self.rows.0, self.rows.1].map(|rows| rows.max(1) as f32 * line);

        // The width in which the text breaks its lines is that of the last frame.
        let text = format!("{}/{INPUT_PATH}", self.key);
        let width = rune::memo::layout_size(&text).map(|[width, _]| width);
        let mut numbers = LineNumberGutter::new(self.source)
            .style(metrics.style)
            .wrap_width(width)
            .wrap_anywhere(true)
            .pad_y(pad)
            .min_inner_height(least);
        if let Some(at) = self.wrong.and_then(|at| at.checked_sub(1)) {
            let wrong = GutterLineFill::line(at).number_color(kit.c.danger.fg);
            numbers = numbers.gutter_line_fill(wrong);
        }
        let area = area.plain().rows(self.rows.0.max(1)).build(&own);
        let lines = row()
            .w_full()
            .items_stretch()
            .child(
                numbers
                    .build(kit)
                    .preserve_focus_on_press(true)
                    .on_press(self.press)
                    // Only for a pointer: the field beside it is the stop of the Tab key.
                    .focusable(false),
            )
            .child(area.grow(1.0).w(0.0).min_w(0.0));
        let scroll = col()
            .key("scroll")
            .w_full()
            .min_h(least + 2.0 * pad)
            .max_h(most.max(least) + 2.0 * pad)
            .scroll(ScrollSpec::default())
            .child(lines)
            .scroll_bar(kit);
        frame(scroll, self.focused, self.invalid, kit).key(self.key)
    }
}

/// The look of a text field of the kit, which has none for a field with something beside its text.
fn frame(lines: El, focused: bool, invalid: bool, kit: &Kit) -> El {
    let metrics = kit.metrics.field;
    let look = metrics.unwrap_or_else(|| FieldMetrics::kit(kit));
    // The numbers have a ground of their own, which ends at the round corners.
    let lines = col().w_full().clip_rounded(look.radius).child(lines);
    let field = col()
        .self_stretch()
        .radius(look.radius)
        .fill(kit.c.bg_base)
        .child(lines);
    // The ring can lie within the field, so it is drawn above the numbers.
    let ring = el()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .radius(look.radius)
        .inert()
        .a11y_hidden();
    if let Some(highlight) = kit.forced {
        let ring = ring.border(if invalid { 2.0 } else { 1.0 }, kit.c.text_base);
        let ring = if focused {
            ring.outline(2.0, 2.0, highlight)
        } else {
            ring
        };
        return field.child(ring);
    }
    let color = if invalid {
        kit.c.danger.fg
    } else if focused {
        kit.c.border_focus
    } else {
        return field.child(kit.elevate(ring, kit.elevation.input()));
    };
    field.child(ring.outline(look.focus_width, look.focus_offset, color))
}
