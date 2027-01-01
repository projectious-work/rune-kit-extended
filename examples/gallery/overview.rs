//! The values of the page `overview` (`GAL-003`).

use super::{phone, platform, space};
use rune::{El, col, row, text};
use rune_kit::Kit;

fn value(k: &Kit, name: &'static str, value: String) -> El {
    row()
        .selection_group(true)
        .py(space::of(k).related)
        .gap(space::of(k).group)
        .border_sides([0.0, 0.0, 1.0, 0.0], k.c.border_muted)
        .child(
            text(name)
                .font(k.ty.ui)
                .color(k.c.text_muted)
                .selectable(true)
                .selection_color(k.selection())
                .w(if phone::compact(k).on { 120.0 } else { 240.0 }),
        )
        .child(
            text(value)
                .font(k.ty.ui_medium)
                .color(k.c.text_base)
                .wrap_anywhere()
                .selectable(true)
                .selection_color(k.selection())
                .w(0.0)
                .min_w(0.0)
                .grow(1.0),
        )
}

/// The values of `overview`; `drawing` is how the current frame is drawn.
pub fn values(k: &Kit, drawing: &'static str) -> El {
    let system = if platform::BROWSER {
        "Browser".to_owned()
    } else {
        platform::platform()
    };
    col()
        .self_stretch()
        .child(value(
            k,
            "Crate version",
            platform::CRATE_VERSION.to_owned(),
        ))
        .child(value(k, "Rune revision", platform::RUNE_REV.to_owned()))
        .child(value(k, "Platform", system))
        .child(value(k, "Drawing", drawing.to_owned()))
        .child(value(k, "Build", platform::PROFILE.to_owned()))
}
