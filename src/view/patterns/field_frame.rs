//! The frame that the advanced inputs share with the fields of a form (`ADV-001`): label, mark of
//! a required field, hint, error and disabled.

use rune::{El, col};
use rune_kit::{Field, Kit};

use crate::view::messages::{Messages, fill};

/// What every advanced input says about itself.
pub(super) struct Frame {
    pub(super) key: String,
    pub(super) label: String,
    pub(super) hint: Option<String>,
    pub(super) required: bool,
    pub(super) disabled: bool,
    pub(super) error: Option<String>,
}

impl Frame {
    pub(super) fn new(key: impl Into<String>, label: impl Into<String>) -> Frame {
        Frame {
            key: key.into(),
            label: label.into(),
            hint: None,
            required: false,
            disabled: false,
            error: None,
        }
    }

    /// The label as it shows, marked by text if the field is required.
    pub(super) fn shown_label(&self, messages: &Messages) -> String {
        if self.required {
            fill(&messages.form_required_label, &[("label", &self.label)])
        } else {
            self.label.clone()
        }
    }

    /// The control under its label and hint, with the error of the host or else `own`.
    pub(super) fn wrap(
        self,
        kit: &Kit,
        messages: &Messages,
        own: Option<String>,
        control: El,
    ) -> El {
        let mut field = Field::new()
            .label(self.shown_label(messages))
            .error_opt(self.error.or(own));
        if let Some(hint) = self.hint {
            field = field.prefix(hint);
        }
        col()
            .key(self.key)
            .w_full()
            .items_start()
            .child(field.control(control).build(kit))
    }
}

/// The builder methods of the frame, the same for every input.
macro_rules! frame_setters {
    () => {
        /// A line of help under the label.
        pub fn hint(mut self, text: impl Into<String>) -> Self {
            self.frame.hint = Some(text.into());
            self
        }

        /// Marks the field as required. The host judges an empty one.
        pub fn required(mut self) -> Self {
            self.frame.required = true;
            self
        }

        /// Takes every action away.
        pub fn disabled(mut self, disabled: bool) -> Self {
            self.frame.disabled = disabled;
            self
        }

        /// The error of the host, such as that of its form. It is shown instead of the input's own.
        pub fn error(mut self, text: Option<impl Into<String>>) -> Self {
            self.frame.error = text.map(Into::into);
            self
        }
    };
}
pub(super) use frame_setters;
