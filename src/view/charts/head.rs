//! The head of every chart: its title and, at the end of the same line, quiet buttons that show a
//! sign and say their name to a pointer that rests on them and to a screen reader.

use rune::{El, Icon, Tx, TxHandler, el, row, text};
use rune_kit::{ControlSize, IconButton, IconButtonVariant, Kit, glyphs};

use super::chart::heading_font;
use crate::view::messages::{ChartMessages, Messages};
use crate::view::tokens::measures;

/// A lens with a plus.
static ZOOM_IN: Icon = Icon {
    name: "chart-zoom-in",
    view: 16.0,
    body: r#"<path d="M7 2.5A4.5 4.5 0 1 0 7 11.5A4.5 4.5 0 1 0 7 2.5M10.3 10.3L13.5 13.5M5 7H9M7 5V9" stroke="currentColor" stroke-width="1.2" fill="none"/>"#,
};
/// A lens with a minus.
static ZOOM_OUT: Icon = Icon {
    name: "chart-zoom-out",
    view: 16.0,
    body: r#"<path d="M7 2.5A4.5 4.5 0 1 0 7 11.5A4.5 4.5 0 1 0 7 2.5M10.3 10.3L13.5 13.5M5 7H9" stroke="currentColor" stroke-width="1.2" fill="none"/>"#,
};
/// Two ends and the way between them.
static SELECT: Icon = Icon {
    name: "chart-select",
    view: 16.0,
    body: r#"<path d="M3 3V13M13 3V13M5.5 8H10.5M7 6.5L5.5 8L7 9.5M9 6.5L10.5 8L9 9.5" stroke="currentColor" stroke-width="1.2" fill="none"/>"#,
};
/// A table with a header.
static TABLE: Icon = Icon {
    name: "chart-table",
    view: 16.0,
    body: r#"<path d="M2.5 3.5H13.5V12.5H2.5ZM2.5 6.5H13.5M2.5 9.5H13.5M6.5 6.5V12.5" stroke="currentColor" stroke-width="1.2" fill="none"/>"#,
};

/// A sheet with a plus.
static NOTE: Icon = Icon {
    name: "chart-note",
    view: 16.0,
    body: r#"<path d="M2.5 3H13.5V11H8L5 13.5V11H2.5ZM8 5V9M6 7H10" stroke="currentColor" stroke-width="1.2" fill="none"/>"#,
};

/// An arrow to the level above.
#[cfg(feature = "charts-network")]
static UP: Icon = Icon {
    name: "chart-up",
    view: 16.0,
    body: r#"<path d="M8 13V3.5M4 7.5L8 3.5L12 7.5" stroke="currentColor" stroke-width="1.2" fill="none"/>"#,
};
/// Two rings, of which the outer one is cut into parts.
#[cfg(feature = "charts-network")]
static RINGS: Icon = Icon {
    name: "chart-rings",
    view: 16.0,
    body: r#"<path d="M8 2A6 6 0 1 0 8 14A6 6 0 1 0 8 2M8 5.5A2.5 2.5 0 1 0 8 10.5A2.5 2.5 0 1 0 8 5.5M8 2V5.5M2.8 11L5.8 9.3M13.2 11L10.2 9.3" stroke="currentColor" stroke-width="1.2" fill="none"/>"#,
};

/// What a button of the toolbar does.
#[derive(Clone, Copy)]
pub(in crate::view) enum Tool {
    ZoomIn,
    ZoomOut,
    All,
    Select,
    Table,
    Note,
    #[cfg(feature = "charts-network")]
    Up,
    #[cfg(feature = "charts-network")]
    Sunburst,
}

impl Tool {
    /// The last part of its key, its sign and its name.
    fn look<'a>(
        self,
        messages: &'a Messages,
        more: &'a ChartMessages,
    ) -> (&'static str, &'static Icon, &'a str) {
        match self {
            Tool::ZoomIn => ("zoom-in", &ZOOM_IN, &messages.chart_zoom_in),
            Tool::ZoomOut => ("zoom-out", &ZOOM_OUT, &messages.chart_zoom_out),
            Tool::All => ("all", &glyphs::FIT, &messages.chart_show_all),
            Tool::Select => ("select", &SELECT, &messages.chart_select),
            Tool::Table => ("table", &TABLE, &messages.chart_table),
            Tool::Note => ("note", &NOTE, &more.note_begin),
            #[cfg(feature = "charts-network")]
            Tool::Up => ("up", &UP, &messages.net_up),
            #[cfg(feature = "charts-network")]
            Tool::Sunburst => ("sunburst", &RINGS, &messages.net_sunburst),
        }
    }
}

/// A button of the toolbar of the chart `chart`; without `live` it does nothing. A toggle has the
/// state `pressed`.
pub(in crate::view) fn tool<S: 'static>(
    kit: &Kit,
    chart: &str,
    tool: Tool,
    [live, disabled]: [bool; 2],
    pressed: Option<bool>,
    press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let messages = kit.ext::<Messages>();
    let more = kit.ext::<ChartMessages>();
    let (key, icon, name) = tool.look(&messages, &more);
    let mut button = IconButton::new(icon)
        .variant(IconButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .help(name)
        .press_on_return(true)
        .disabled(disabled)
        .on_press(if live {
            TxHandler::new(press)
        } else {
            TxHandler::any(|_| {})
        });
    if let Some(on) = pressed {
        button = button.pressed(on);
    }
    button
        .build(kit)
        .key(format!("{chart}/toolbar/{key}"))
        .label(name.to_owned())
}

/// The toolbar with its buttons.
pub(in crate::view) fn bar(kit: &Kit, chart: &str, buttons: Vec<El>) -> El {
    row()
        .key(format!("{chart}/toolbar"))
        .role("toolbar")
        .label(kit.ext::<Messages>().chart_toolbar.clone())
        .flex_wrap()
        .max_w_full()
        .items_center()
        // The chart clips at its edge; the focus rings of the buttons need room.
        .padding(measures(kit).ring())
        .gap(measures(kit).space.related)
        .children(buttons)
}

/// Title and toolbar in one line; where both do not fit, the toolbar goes below the title.
pub(in crate::view) fn head(
    kit: &Kit,
    chart: &str,
    title: Option<&str>,
    bar: Option<El>,
) -> Option<El> {
    let title = title.filter(|t| !t.is_empty()).map(|title| {
        text(title.to_string())
            .key(format!("{chart}/title"))
            .font(heading_font(kit))
            .color(kit.c.text_base)
            .single_line()
    });
    let Some(bar) = bar else {
        return title;
    };
    let line = row()
        .self_stretch()
        .flex_wrap()
        .items_center()
        .gap(measures(kit).space.related);
    Some(line.child(title.unwrap_or_else(el).grow(1.0)).child(bar))
}
