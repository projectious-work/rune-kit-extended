//! `PermissionNotice`: why an action is not allowed.

use rune::El;
use rune_kit::{Kit, glyphs};

use super::banner::{Banner, Sign};
use crate::view::messages::{Messages, fill};

/// The reason for a disabled action, as visible text: a disabled control cannot explain itself to a
/// keyboard user. The host decides what is allowed and puts the notice next to the control.
#[must_use = "build gives the element"]
pub struct PermissionNotice {
    key: String,
    action: String,
    reason: String,
}

impl PermissionNotice {
    /// The notice that `action`, such as the label of the disabled button, is refused for `reason`.
    pub fn new(
        key: impl Into<String>,
        action: impl Into<String>,
        reason: impl Into<String>,
    ) -> PermissionNotice {
        PermissionNotice {
            key: key.into(),
            action: action.into(),
            reason: reason.into(),
        }
    }

    /// The element.
    pub fn build(self, kit: &Kit) -> El {
        let messages = kit.ext::<Messages>();
        Banner {
            key: self.key,
            sign: Sign::Glyph(&glyphs::LOCK, kit.c.icon_muted),
            title: fill(&messages.permission_denied, &[("action", &self.action)]),
            detail: Some(self.reason),
            alert: false,
            action: None,
        }
        .build(kit)
    }
}
