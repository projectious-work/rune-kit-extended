//! A control with its label above, help below the label and an error below the control.

use rune::{El, TextStyle, col, text};
use rune_kit::Kit;
use rune_kit::headless::{FieldGroup, TextField};

use super::Readable;
use super::design::caption;

/// Like [`rune_kit::Field`], but help and errors that wrap keep the distance of lines of their text
/// role. The field of Rune sets all their lines 11 points apart, so that the lines run into each
/// other.
pub(in crate::view) struct Labelled {
    pub(in crate::view) label: Option<String>,
    pub(in crate::view) help: Option<String>,
    pub(in crate::view) error: Option<String>,
}

impl Labelled {
    pub(in crate::view) fn around(self, kit: &Kit, mut control: El) -> El {
        let error = self.error.filter(|error| !error.trim().is_empty());
        let style = caption(kit);
        let line = |key: &str, words: String, style: TextStyle| {
            text(words)
                .readable(kit)
                .key(key)
                .w_full()
                .font(style)
                .wrap()
        };
        let mut all = FieldGroup::new(col().gap(8.0).w_full().items_start())
            .label_opt(self.label.clone())
            .description_opt(self.help.as_deref())
            .build();
        if let Some(label) = self.label {
            let style = TextStyle {
                line_height: kit.text_size(16.0),
                ..kit.ty.ui_medium
            };
            let label = line("label", label, style).color(kit.c.text_base);
            all = all.child(label.a11y_hidden());
        }
        if let Some(help) = self.help {
            let help = line("prefix", help, style).color(kit.c.text_muted);
            all = all.child(help.a11y_hidden());
        }
        if let Some(error) = &error {
            control = FieldGroup::attach_error(control, error);
        }
        all = all.child(control);
        if let Some(error) = error {
            let style = TextStyle {
                weight: kit.ty.small_medium.weight,
                ..style
            };
            let error = line("error", error, style).color(kit.c.danger.fg);
            all = all.child(TextField::error_live_region(error));
        }
        all
    }
}
