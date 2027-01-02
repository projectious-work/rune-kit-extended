//! The signs that people give to a message, and the other drawings of a conversation.

use rune::{El, Icon, icon, text};
use rune_kit::Kit;

use crate::model::base::Id;
use crate::model::base::effort::name as short;
use crate::model::base::unseen::revealed_name;
use crate::view::messages::TalkMessages;
use crate::view::tokens::{caption, measures};

/// A sign that people can give to a message. The host keeps its identity; the view draws an icon, or
/// letters such as an emoji, if the fonts of the window have it.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct TalkSign {
    /// Its identity, as in [`Reaction::sign`](crate::model::talk::Reaction::sign).
    pub id: Id,
    /// Its name for the menu and for a screen reader.
    pub name: String,
    /// How it is drawn; without an icon, `letters` are.
    pub icon: Option<&'static Icon>,
    /// One or a few letters.
    pub letters: String,
}

impl TalkSign {
    /// A sign that is drawn.
    pub fn icon(id: impl Into<String>, name: impl Into<String>, icon: &'static Icon) -> TalkSign {
        TalkSign {
            id: Id::new(id),
            name: name.into(),
            icon: Some(icon),
            letters: String::new(),
        }
    }

    /// A sign of letters, such as an emoji.
    pub fn letters(
        id: impl Into<String>,
        name: impl Into<String>,
        letters: impl Into<String>,
    ) -> TalkSign {
        TalkSign {
            id: Id::new(id),
            name: name.into(),
            icon: None,
            letters: letters.into(),
        }
    }

    /// The six signs that the library draws: `like`, `heart`, `laugh`, `wow`, `sad` and `done`.
    pub fn standard(kit: &Kit) -> Vec<TalkSign> {
        let messages = kit.ext::<TalkMessages>();
        vec![
            TalkSign::icon("like", &messages.sign_like, &LIKE),
            TalkSign::icon("heart", &messages.sign_heart, &HEART),
            TalkSign::icon("laugh", &messages.sign_laugh, &LAUGH),
            TalkSign::icon("wow", &messages.sign_wow, &WOW),
            TalkSign::icon("sad", &messages.sign_sad, &SAD),
            TalkSign::icon("done", &messages.sign_done, &DONE),
        ]
    }

    /// One that the host did not name to the view.
    pub(super) fn unknown(id: &Id) -> TalkSign {
        let name = short(&revealed_name(id.as_str())).into_owned();
        let letters = name.chars().take(6).collect();
        TalkSign {
            id: id.clone(),
            name,
            icon: None,
            letters,
        }
    }

    pub(super) fn draw(&self, kit: &Kit, color: rune::Color) -> El {
        match self.icon {
            Some(sign) => icon(sign, measures(kit).icon.regular).color(color),
            None => text(revealed_name(&self.letters).into_owned())
                .font(caption(kit))
                .color(color)
                .single_line()
                .a11y_hidden(),
        }
    }
}

macro_rules! signs {
    ($($(#[$doc:meta])+ $name:ident = $key:literal, $path:literal;)+) => {
        $($(#[$doc])+ pub(super) static $name: Icon = Icon {
            name: $key,
            view: 16.0,
            body: concat!(
                r#"<path d=""#, $path,
                r#"" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
            ),
        };)+
    };
}

signs! {
    /// A hand with the thumb up.
    LIKE = "talk-like", "M5.2 7.2L7.6 2.4C8.6 2.4 9.3 3.1 9.3 4.1V6.3H12.4C13.3 6.3 13.9 7.1 13.7 8L12.8 12.1C12.6 12.8 12 13.3 11.3 13.3H5.2ZM5.2 7.2H2.6V13.3H5.2";
    /// A heart.
    HEART = "talk-heart", "M8 13.2C4.4 10.6 2.3 8.5 2.3 6.1C2.3 4.4 3.6 3.1 5.2 3.1C6.3 3.1 7.4 3.7 8 4.8C8.6 3.7 9.7 3.1 10.8 3.1C12.4 3.1 13.7 4.4 13.7 6.1C13.7 8.5 11.6 10.6 8 13.2Z";
    /// A face that laughs.
    LAUGH = "talk-laugh", "M8 2.2A5.8 5.8 0 1 0 8 13.8A5.8 5.8 0 1 0 8 2.2ZM4.9 8.6H11.1C10.9 10.4 9.7 11.5 8 11.5C6.3 11.5 5.1 10.4 4.9 8.6ZM5.2 6.4L6 5.6L6.8 6.4M9.2 6.4L10 5.6L10.8 6.4";
    /// A face with an open mouth.
    WOW = "talk-wow", "M8 2.2A5.8 5.8 0 1 0 8 13.8A5.8 5.8 0 1 0 8 2.2ZM8 8.6A1.4 1.6 0 1 0 8 11.8A1.4 1.6 0 1 0 8 8.6ZM5.9 5.8V6.4M10.1 5.8V6.4";
    /// A face that is sad.
    SAD = "talk-sad", "M8 2.2A5.8 5.8 0 1 0 8 13.8A5.8 5.8 0 1 0 8 2.2ZM5.5 11.1C6.1 10.1 7 9.6 8 9.6C9 9.6 9.9 10.1 10.5 11.1M5.9 6.2V6.8M10.1 6.2V6.8";
    /// A check mark in a circle.
    DONE = "talk-done", "M8 2.2A5.8 5.8 0 1 0 8 13.8A5.8 5.8 0 1 0 8 2.2ZM5.4 8.2L7.2 10L10.7 6.3";
    /// A face with a plus: give a sign.
    REACT = "talk-react", "M9.6 2.6A5.6 5.6 0 1 0 13.4 6.6M5.5 9.2C6 10.3 6.9 10.8 7.9 10.8C8.9 10.8 9.8 10.3 10.3 9.2M6 6V6.6M9.8 6V6.6M12.9 1.6V5M11.2 3.3H14.6";
    /// An arrow back: answer.
    REPLY = "talk-reply", "M6.2 3.6L2.6 7.2L6.2 10.8M2.8 7.2H9.4C11.8 7.2 13.4 8.8 13.4 11.2V12.4";
    /// A line with a branch: a thread.
    THREAD = "talk-thread", "M2.6 3.2H13.4V10.2H8.4L5.4 12.9V10.2H2.6ZM5.3 5.6H10.7M5.3 7.8H8.8";
    /// Two check marks: someone read it.
    READ = "talk-read", "M1.8 8.4L4.6 11.2L10.2 5M7.6 10.6L8.2 11.2L13.8 5";
    /// One check mark: the service has it.
    SENT = "talk-sent", "M3.6 8.4L6.4 11.2L12.2 5";
    /// A clock: on its way.
    SENDING = "talk-sending", "M8 2.4A5.6 5.6 0 1 0 8 13.6A5.6 5.6 0 1 0 8 2.4ZM8 5V8.2L10 9.6";
    /// The sign of a channel.
    CHANNEL = "talk-channel", "M6.2 2.8L5 13.2M11 2.8L9.8 13.2M3 6H13.4M2.6 10H13";
    /// Several people.
    GROUP = "talk-group", "M6 3.4A2.2 2.2 0 1 0 6 7.8A2.2 2.2 0 1 0 6 3.4ZM2 13C2 10.8 3.7 9.6 6 9.6C8.3 9.6 10 10.8 10 13M10.4 3.7C11.7 3.8 12.6 4.6 12.6 5.7C12.6 6.7 11.8 7.5 10.7 7.6M11.4 9.8C13.1 10 14.2 11.1 14.2 13";
}
