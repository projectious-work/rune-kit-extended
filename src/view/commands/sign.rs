//! `CommandSign`: that programs can use the application now.

use rune::{El, Tx, TxHandler, icon, row, text};
use rune_kit::{Button, ButtonVariant, Kit, glyphs};

use super::panel::shown;
use crate::model::command::{CommandDesk, CommandReach};
use crate::view::messages::{CommandMessages, fill};
use crate::view::tokens::{Readable, measures};

/// One line that a window shows for as long as the access for programs is on. Without access it is empty.
#[must_use = "build gives the element"]
pub struct CommandSign<'a> {
    key: String,
    desk: &'a CommandDesk,
    open: Option<TxHandler>,
}

impl<'a> CommandSign<'a> {
    /// The line of this desk.
    pub fn new(key: impl Into<String>, desk: &'a CommandDesk) -> CommandSign<'a> {
        CommandSign {
            key: key.into(),
            desk,
            open: None,
        }
    }

    /// Adds a button that leads to the settings.
    pub fn on_open<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> CommandSign<'a> {
        self.open = Some(TxHandler::new(f));
        self
    }

    /// A button that does nothing, for the stories.
    #[cfg(feature = "stories")]
    pub(super) fn idle(mut self) -> CommandSign<'a> {
        self.open = Some(TxHandler::any(|_| {}));
        self
    }

    /// The element.
    pub fn build(self, kit: &Kit) -> El {
        let all = row().key(self.key.clone()).self_stretch().min_w(0.0);
        if self.desk.reach() == CommandReach::Off {
            return all;
        }
        let layout = measures(kit);
        let texts = kit.ext::<CommandMessages>();
        let on = if self.desk.reach() == CommandReach::Read {
            &texts.on_read
        } else {
            &texts.on_change
        };
        let programs = self.desk.programs();
        let names: Vec<String> = programs.iter().map(|p| shown(&texts, p.name())).collect();
        let who = if names.is_empty() {
            texts.no_program.clone()
        } else {
            fill(&texts.connected, &[("programs", &names.join(", "))])
        };
        let who = match self.desk.waiting() {
            0 => who,
            count => {
                let wait = fill(&texts.wait, &[("count", &count.to_string())]);
                format!("{wait}. {who}")
            }
        };
        let line = row()
            .role("status")
            .label(format!("{on}. {who}"))
            .shrink()
            .min_w(0.0)
            .items_center()
            .gap(layout.space.control)
            .child(icon(&glyphs::INFO, layout.icon.regular).color(kit.c.icon_accent))
            .child(
                text(on.clone())
                    .font(kit.ty.small)
                    .color(kit.c.text_base)
                    .readable(kit),
            )
            .child(
                text(who)
                    .truncate()
                    .shrink()
                    .min_w(0.0)
                    .font(kit.ty.small)
                    .color(kit.c.text_muted)
                    .readable(kit),
            );
        let button = self.open.map(|open| {
            Button::new(texts.show.clone())
                .variant(ButtonVariant::Ghost)
                .press_on_return(true)
                .on_press(open)
                .build(kit)
                .key(format!("{}/show", self.key))
        });
        all.items_center()
            .gap(layout.space.related)
            .child(line)
            .children(button)
    }
}
