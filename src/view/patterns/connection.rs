//! `ConnectionStatus`: whether the host reaches its server.

use rune::{El, Tx, TxHandler};
use rune_kit::{Kit, glyphs};

use super::banner::{Action, Banner, Sign};
use crate::view::messages::Messages;

/// The connection as the host knows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConnectionState {
    /// The host reaches its server.
    Online,
    /// The host is trying to.
    Connecting,
    /// It cannot.
    Offline,
}

/// One line that tells the connection; offline offers to try again.
#[must_use = "build gives the element"]
pub struct ConnectionStatus {
    key: String,
    state: ConnectionState,
    detail: Option<String>,
    retry: Option<TxHandler>,
}

impl ConnectionStatus {
    /// The line for this state.
    pub fn new(key: impl Into<String>, state: ConnectionState) -> ConnectionStatus {
        ConnectionStatus {
            key: key.into(),
            state,
            detail: None,
            retry: None,
        }
    }

    /// A sentence below the state, such as since when, in the words of the host.
    pub fn detail(mut self, detail: impl Into<String>) -> ConnectionStatus {
        self.detail = Some(detail.into());
        self
    }

    /// Reports that the user wants another try. Without it the button is disabled.
    pub fn on_retry<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &mut Tx) + 'static,
    ) -> ConnectionStatus {
        self.retry = Some(TxHandler::new(f));
        self
    }

    /// An enabled button that does nothing, for the stories.
    #[cfg(feature = "stories")]
    pub(in crate::view) fn idle(mut self) -> ConnectionStatus {
        self.retry = Some(TxHandler::any(|_| {}));
        self
    }

    /// The element.
    pub fn build(self, kit: &Kit) -> El {
        let messages = kit.ext::<Messages>();
        let (sign, title) = match self.state {
            ConnectionState::Online => (
                Sign::Glyph(&glyphs::CIRCLE_CHECK, kit.c.success.icon),
                &messages.connection_online,
            ),
            ConnectionState::Connecting => (Sign::Busy, &messages.connection_connecting),
            ConnectionState::Offline => (
                Sign::Glyph(&glyphs::CIRCLE_X, kit.c.warning.icon),
                &messages.connection_offline,
            ),
        };
        let action = (self.state == ConnectionState::Offline).then(|| Action {
            id: "retry",
            label: &messages.retry,
            handler: self.retry,
        });
        Banner {
            key: self.key,
            sign,
            title: title.clone(),
            detail: self.detail,
            alert: false,
            action,
        }
        .build(kit)
    }
}
