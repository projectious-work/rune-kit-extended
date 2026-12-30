//! The look of the tabs that dockings and ribbons share: the tab that shows has the ground of what
//! it opens and a line in the accent colour, so that both read as one.

use rune::{El, el};
use rune_kit::Kit;

use crate::view::tokens::measures;

/// Changes the element with the key `pill` in `slot`: the part of a tab that takes the pointer.
pub(super) fn with_pill(slot: &mut El, step: impl FnOnce(El) -> El) {
    let at = slot
        .children
        .iter()
        .position(|c| c.key_ref() == Some("pill"));
    if let Some(at) = at {
        let pill = slot.children.remove(at);
        slot.children.insert(at, step(pill));
    }
}

/// The kit that a strip of tabs is built with. Rune Kit lays `pressed` over the tab that shows
/// and below its close button.
pub(super) fn strip_kit(kit: &Kit) -> Kit {
    let mut own = kit.clone();
    own.c.pressed = kit.c.bg_base;
    own
}

/// The corners of a tab, for `TabStrip::tab_radius`.
pub(super) fn corner(kit: &Kit) -> f32 {
    measures(kit).shape.control
}

/// Finishes a tab: no line stands before it, and the one that shows is open at its lower edge and
/// marked at its upper one.
pub(super) fn finish(kit: &Kit, slot: &mut El, shows: bool) {
    slot.children.retain(|c| c.key_ref() != Some("separator"));
    if !shows {
        return;
    }
    // The button that closes the tab gets the colour back that `strip_kit` took away.
    let close = slot
        .children
        .iter_mut()
        .find(|c| c.key_ref() == Some("close"));
    if let Some(close) = close {
        let held = kit.c.pressed;
        close.children = std::mem::take(&mut close.children)
            .into_iter()
            .map(|button| button.press(held))
            .collect();
    }
    let (corner, thick) = (corner(kit), measures(kit).shape.line_strong);
    with_pill(slot, |pill| {
        pill.corners([corner, corner, 0.0, 0.0]).child(
            el().key("mark")
                .pin(Some(corner), Some(0.0), Some(corner), None)
                .h(thick)
                .fill(kit.c.icon_accent)
                .a11y_hidden(),
        )
    });
}
