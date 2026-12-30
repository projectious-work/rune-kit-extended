//! The button beside a record or field that leads to its comments.

use crate::view::messages::{CommentMessages, fill};
use crate::view::tokens::measures;
use rune::{El, Icon, Tx, TxHandler, icon};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};

/// A bubble with two lines.
pub(in crate::view) static COMMENT: Icon = Icon {
    name: "comments-comment",
    view: 16.0,
    body: r#"<path d="M2.5 3.5H13.5V11H8L5 13.5V11H2.5ZM5.5 6.2H10.5M5.5 8.4H8.5" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// The button of a record or field with the number of its comments. A press starts or opens the
/// conversation; the host decides which.
///
/// ```
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::comments::CommentBadge;
/// struct App {
///     opened: bool,
/// }
/// let button = CommentBadge::new(2)
///     .on_press(|app: &mut App, _| app.opened = true)
///     .build(&Kit::neutral(false));
/// ```
#[must_use = "build gives the element"]
pub struct CommentBadge {
    count: usize,
    press: Option<TxHandler>,
}

impl CommentBadge {
    /// A button for a place with `count` comments.
    pub fn new(count: usize) -> CommentBadge {
        CommentBadge { count, press: None }
    }

    /// What a press does.
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> CommentBadge {
        self.press = Some(TxHandler::new(f));
        self
    }

    /// The element. A host with several of them gives each its own `key`.
    pub fn build(self, kit: &Kit) -> El {
        let messages = kit.ext::<CommentMessages>();
        let size = measures(kit).icon.small;
        let count = self.count.to_string();
        let shown = if self.count == 0 { "+" } else { &count };
        let mut button = Button::new(shown)
            .variant(ButtonVariant::Ghost)
            .control_size(ControlSize::Small)
            .press_on_return(true)
            .leading_with(move |color| icon(&COMMENT, size).color(color));
        if let Some(press) = self.press {
            button = button.on_press(press);
        }
        button
            .build(kit)
            .min_h(measures(kit).target)
            .label(fill(&messages.count, &[("count", &count)]))
    }
}
