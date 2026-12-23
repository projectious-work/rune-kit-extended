//! `SessionExpired`: the user has to sign in again.

use rune::{El, Tx, TxHandler};
use rune_kit::{Kit, glyphs};

use super::banner::{Action, Banner, Sign};
use crate::view::messages::Messages;

/// Says that the session has expired and offers to sign in. The host does the sign-in.
#[must_use = "build gives the element"]
pub struct SessionExpired {
    key: String,
    detail: Option<String>,
    sign_in: Option<TxHandler>,
}

impl SessionExpired {
    /// The notice.
    pub fn new(key: impl Into<String>) -> SessionExpired {
        SessionExpired {
            key: key.into(),
            detail: None,
            sign_in: None,
        }
    }

    /// A sentence below the title, such as what happens to unsaved changes.
    pub fn detail(mut self, detail: impl Into<String>) -> SessionExpired {
        self.detail = Some(detail.into());
        self
    }

    /// Reports that the user wants to sign in. Without it the button is disabled.
    pub fn on_sign_in<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &mut Tx) + 'static,
    ) -> SessionExpired {
        self.sign_in = Some(TxHandler::new(f));
        self
    }

    /// An enabled button that does nothing, for the stories.
    #[cfg(feature = "stories")]
    pub(in crate::view) fn idle(mut self) -> SessionExpired {
        self.sign_in = Some(TxHandler::any(|_| {}));
        self
    }

    /// The element.
    pub fn build(self, kit: &Kit) -> El {
        let messages = kit.ext::<Messages>();
        Banner {
            key: self.key,
            sign: Sign::Glyph(&glyphs::LOCK, kit.c.danger.icon),
            title: messages.session_expired.clone(),
            detail: self.detail,
            alert: true,
            action: Some(Action {
                id: "sign-in",
                label: &messages.sign_in,
                handler: self.sign_in,
            }),
        }
        .build(kit)
    }
}
