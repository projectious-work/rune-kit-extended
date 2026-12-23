//! The presets for data that is loading, empty, not found or failed.

use rune::{El, Tx, TxHandler, col, icon, text};
use rune_kit::{Button, Kit, Spinner, glyphs};

use crate::model::base::Loadable;
use crate::view::messages::Messages;
use crate::view::tokens::PatternTokens;

/// The width of the sign, in points.
const SIGN: f32 = 28.0;

#[derive(Clone, Copy, PartialEq)]
enum Preset {
    Loading,
    Empty,
    NoResults,
    Failed,
}

/// What a view shows in place of data that is not there.
#[must_use = "build gives the element"]
pub struct StatePanel {
    key: String,
    preset: Preset,
    title: Option<String>,
    detail: Option<String>,
    action: Option<(String, TxHandler)>,
}

impl StatePanel {
    fn new(key: impl Into<String>, preset: Preset) -> StatePanel {
        StatePanel {
            key: key.into(),
            preset,
            title: None,
            detail: None,
            action: None,
        }
    }

    /// Data is on its way.
    pub fn loading(key: impl Into<String>) -> StatePanel {
        StatePanel::new(key, Preset::Loading)
    }

    /// There is no data.
    pub fn empty(key: impl Into<String>) -> StatePanel {
        StatePanel::new(key, Preset::Empty)
    }

    /// A search or filter finds nothing.
    pub fn no_results(key: impl Into<String>) -> StatePanel {
        StatePanel::new(key, Preset::NoResults)
    }

    /// Getting the data failed.
    pub fn failed(key: impl Into<String>) -> StatePanel {
        StatePanel::new(key, Preset::Failed)
    }

    /// Another title than the one of [`Messages`].
    pub fn title(mut self, title: impl Into<String>) -> StatePanel {
        self.title = Some(title.into());
        self
    }

    /// A sentence below the title, such as the reason or what to do.
    pub fn detail(mut self, detail: impl Into<String>) -> StatePanel {
        self.detail = Some(detail.into());
        self
    }

    /// A button below the text.
    pub fn action<S: 'static>(
        mut self,
        label: impl Into<String>,
        f: impl Fn(&mut S, &mut Tx) + 'static,
    ) -> StatePanel {
        self.action = Some((label.into(), TxHandler::new(f)));
        self
    }

    /// A button that does nothing, for the stories.
    #[cfg(feature = "stories")]
    pub(in crate::view) fn idle(mut self, label: &str) -> StatePanel {
        self.action = Some((label.into(), TxHandler::any(|_| {})));
        self
    }

    /// The element.
    pub fn build(self, kit: &Kit) -> El {
        let messages = kit.ext::<Messages>();
        let tokens = kit.ext::<PatternTokens>();
        let glyph = |glyph, color| icon(glyph, SIGN).color(color);
        let (sign, title, role) = match self.preset {
            Preset::Loading => (
                // The panel says that it loads; the English label of the spinner would say it again.
                Spinner::new()
                    .size(SIGN)
                    .color(tokens.empty_icon)
                    .build(kit)
                    .role("none")
                    .label(""),
                &messages.loading,
                "status",
            ),
            Preset::Empty => (
                glyph(&glyphs::INFO, tokens.empty_icon),
                &messages.empty,
                "status",
            ),
            Preset::NoResults => (
                glyph(&glyphs::SEARCH, tokens.empty_icon),
                &messages.no_results,
                "status",
            ),
            Preset::Failed => (
                glyph(&glyphs::WARNING, tokens.error_icon),
                &messages.failed,
                "alert",
            ),
        };
        let title = self.title.unwrap_or_else(|| title.clone());
        let mut children = vec![
            sign,
            text(title.clone()).font(kit.ty.body).color(kit.c.text_base),
        ];
        children.extend(
            self.detail
                .map(|detail| text(detail).font(kit.ty.small).color(kit.c.text_muted)),
        );
        children.extend(self.action.map(|(label, handler)| {
            Button::new(label)
                .press_on_return(true)
                .on_press(handler)
                .build(kit)
                .key(format!("{}/action", self.key))
        }));
        col()
            .key(self.key)
            .role(role)
            .label(title)
            .busy(self.preset == Preset::Loading)
            .items_center()
            .justify_center()
            .gap(8.0)
            .padding(24.0)
            .children(children)
    }
}

/// The content of data that is there, otherwise the preset for its state.
pub fn loadable<T>(
    key: impl Into<String>,
    data: &Loadable<T>,
    kit: &Kit,
    ready: impl FnOnce(&T) -> El,
) -> El {
    match data {
        Loadable::Ready(data) => ready(data),
        Loadable::Loading => StatePanel::loading(key).build(kit),
        Loadable::Empty => StatePanel::empty(key).build(kit),
        Loadable::Failed(reason) => StatePanel::failed(key).detail(reason).build(kit),
    }
}
