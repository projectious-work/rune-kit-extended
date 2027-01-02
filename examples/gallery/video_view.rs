//! The page `video` (`GAL-006`).

use super::video::{Control, Video};
use super::{Gallery, space};
use rune::{El, col, row, text};
use rune_kit::{Button, ControlSize, Kit};

/// `clip.failure`.
pub const FAILURE: &str = "This device cannot play the clip.";

fn failure(k: &Kit) -> El {
    text(FAILURE)
        .key("video/failure")
        .font(k.ty.ui)
        .color(k.c.text_base)
        .wrap()
        .role("status")
        .selectable(true)
        .selection_color(k.selection())
}

/// The clip with its controls, or the message where it cannot be played.
pub fn page(state: &Gallery, k: &Kit) -> El {
    let video = state.video();
    if !Video::SUPPORTED || video.failure().is_some() {
        return col().max_w(640.0).child(failure(k));
    }
    let picture = video.surface().unwrap_or_else(|| {
        col().w_full().h_full().center().child(
            text("Press Play to start the clip. It has no sound.")
                .selectable(true)
                .selection_color(k.selection())
                .font(k.ty.ui)
                .color(k.c.text_muted),
        )
    });
    let controls = Control::ALL.map(|control| {
        Button::new(control.label())
            .control_size(ControlSize::Small)
            .on_press(move |s: &mut Gallery| s.video_button(control))
            .build(k)
            .key(format!("video/{}", control.action()))
    });
    col()
        .max_w(720.0)
        .gap(space::of(k).related)
        .child(
            col()
                .h(405.0)
                .radius(k.radius.lg)
                .fill(k.c.bg_deep)
                .border(1.0, k.c.border_muted)
                .child(picture),
        )
        .child(row().gap(space::of(k).related).children(controls))
}
