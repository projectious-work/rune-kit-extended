//! The buttons that ask for a file.

use crate::view::tokens::Readable;
use rune::{El, Tx, row, text};
use rune_kit::{Button, ControlSize, Kit};

use crate::view::messages::{ExportMessages, fill};
use crate::view::patterns::Emit;
use crate::view::tokens::{caption, measures};

/// A kind of file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ExportFormat {
    /// Rows as text, separated by commas.
    Csv,
    /// Rows as text, separated by tabs.
    Tsv,
    /// Rows as an Excel workbook.
    Excel,
    /// A picture.
    Png,
    /// A drawing of areas and lines, which stays sharp at every size.
    Svg,
    /// Pages.
    Pdf,
}

impl ExportFormat {
    /// The end of the name of such a file, without a point.
    pub fn extension(self) -> &'static str {
        match self {
            ExportFormat::Csv => "csv",
            ExportFormat::Tsv => "tsv",
            ExportFormat::Excel => "xlsx",
            ExportFormat::Png => "png",
            ExportFormat::Svg => "svg",
            ExportFormat::Pdf => "pdf",
        }
    }

    /// The type of its content, for a download in a browser or an answer of a server.
    pub fn media_type(self) -> &'static str {
        match self {
            ExportFormat::Csv => "text/csv;charset=utf-8",
            ExportFormat::Tsv => "text/tab-separated-values;charset=utf-8",
            ExportFormat::Excel => {
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
            }
            ExportFormat::Png => "image/png",
            ExportFormat::Svg => "image/svg+xml",
            ExportFormat::Pdf => "application/pdf",
        }
    }

    pub(super) fn name(self, messages: &ExportMessages) -> &str {
        match self {
            ExportFormat::Csv => &messages.csv,
            ExportFormat::Tsv => &messages.tsv,
            ExportFormat::Excel => &messages.excel,
            ExportFormat::Png => &messages.png,
            ExportFormat::Svg => &messages.svg,
            ExportFormat::Pdf => &messages.pdf,
        }
    }
}

/// A button for each kind of file that the host can make. A press reports the kind; the host makes
/// the bytes, asks where they go and writes them.
#[must_use = "build gives the element"]
pub struct ExportBar<'a> {
    key: String,
    formats: &'a [ExportFormat],
    busy: bool,
    emit: Option<Emit<ExportFormat>>,
}

impl<'a> ExportBar<'a> {
    /// The buttons for these formats, in this order.
    pub fn new(key: impl Into<String>, formats: &'a [ExportFormat]) -> ExportBar<'a> {
        ExportBar {
            key: key.into(),
            formats,
            busy: false,
            emit: None,
        }
    }

    /// Whether a file is being made: the buttons wait, and a word says so.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Reports the format of each pressed button. Without it the buttons are disabled.
    pub fn on_export<S: 'static>(
        mut self,
        f: impl Fn(&mut S, ExportFormat, &mut Tx) + 'static,
    ) -> Self {
        self.emit = Some(Emit::new(f));
        self
    }

    /// The element.
    pub fn build(self, kit: &Kit) -> El {
        let messages = kit.ext::<ExportMessages>();
        let quiet = |words: &str| {
            text(words.to_owned())
                .readable(kit)
                .font(caption(kit))
                .color(kit.c.text_muted)
                .single_line()
        };
        let buttons = self.formats.iter().map(|format| {
            let name = format.name(&messages);
            let button = Button::new(name)
                .control_size(ControlSize::Small)
                .press_on_return(true);
            let button = match &self.emit {
                Some(emit) if !self.busy => button.on_press(emit.handler(Some(*format))),
                _ => button.disabled(true),
            };
            button
                .build(kit)
                .key(format!("{}/{}", self.key, format.extension()))
                .label(fill(&messages.export_as, &[("format", name)]))
        });
        let word = if self.busy {
            quiet(&messages.exporting)
                .key(format!("{}/busy", self.key))
                .role("status")
        } else {
            // The group has this name already.
            quiet(&messages.export).a11y_hidden()
        };
        row()
            .key(self.key.clone())
            .role("group")
            .label(messages.export.clone())
            .flex_wrap()
            .items_center()
            .gap(measures(kit).space.related)
            .child(word)
            .children(buttons.collect::<Vec<_>>())
    }
}
