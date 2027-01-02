//! The head of every chart: its title and, at the end of the same line, quiet buttons that show a
//! sign and say their name to a pointer that rests on them and to a screen reader. On a phone the
//! ones used less often wait behind a button with three points.

use crate::view::tokens::Readable;
use rune::{El, Icon, Tx, TxHandler, col, row, text};
use rune_kit::{ControlSize, IconButton, IconButtonMetrics, IconButtonVariant, Kit, glyphs};

use crate::model::base::effort::brief;
use crate::view::messages::{ChartMessages, Messages, MobileMessages};
use crate::view::patterns::MORE;
use crate::view::render::text_width;
use crate::view::tokens::{measures, text_roles};

/// The least width and height at which a chart shows each part (`small`).
pub(super) const AXIS_TITLES: f32 = 240.0;
pub(super) const LEGEND: f32 = 200.0;
pub(super) const TOOLBAR: f32 = 160.0;
pub(super) const TITLE: f32 = 120.0;

/// A lens with a plus.
static ZOOM_IN: Icon = Icon {
    name: "chart-zoom-in",
    view: 16.0,
    body: r#"<path d="M7 2.5A4.5 4.5 0 1 0 7 11.5A4.5 4.5 0 1 0 7 2.5M10.3 10.3L13.5 13.5M5 7H9M7 5V9" stroke="currentColor" stroke-width="1.2" fill="none"/>"#,
};
/// A lens over a line.
#[cfg(feature = "charts-special-base")]
static MAGNIFIER: Icon = Icon {
    name: "chart-magnifier",
    view: 16.0,
    body: r#"<path d="M7 2.5A4.5 4.5 0 1 0 7 11.5A4.5 4.5 0 1 0 7 2.5M10.3 10.3L13.5 13.5M4.4 8.4L6.2 6.2L7.8 7.8L9.6 5.6" stroke="currentColor" stroke-width="1.2" fill="none"/>"#,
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
#[cfg(feature = "charts-network-base")]
static UP: Icon = Icon {
    name: "chart-up",
    view: 16.0,
    body: r#"<path d="M8 13V3.5M4 7.5L8 3.5L12 7.5" stroke="currentColor" stroke-width="1.2" fill="none"/>"#,
};
/// Two rings, of which the outer one is cut into parts.
#[cfg(feature = "charts-network-base")]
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
    #[cfg(feature = "charts-special-base")]
    Magnifier,
    Select,
    Table,
    Note,
    #[cfg(feature = "charts-network-base")]
    Up,
    #[cfg(feature = "charts-network-base")]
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
            #[cfg(feature = "charts-special-base")]
            Tool::Magnifier => ("magnifier", &MAGNIFIER, &more.magnifier),
            Tool::Select => ("select", &SELECT, &messages.chart_select),
            Tool::Table => ("table", &TABLE, &messages.chart_table),
            Tool::Note => ("note", &NOTE, &more.note_begin),
            #[cfg(feature = "charts-network-base")]
            Tool::Up => ("up", &UP, &messages.net_up),
            #[cfg(feature = "charts-network-base")]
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

/// How wide a button of the toolbar is.
fn side(kit: &Kit) -> f32 {
    let own = kit.metrics.icon_button;
    let own = own.unwrap_or_else(|| IconButtonMetrics::kit(kit));
    own.small.size.max(measures(kit).target)
}

/// Between two buttons: a finger's targets hold room around their signs already.
fn apart(kit: &Kit) -> f32 {
    let layout = measures(kit);
    if layout.target > 0.0 {
        layout.space.hairline
    } else {
        layout.space.related
    }
}

/// What happens to the parts of a toolbar that have no room beside the title.
enum Fold {
    /// They always have room, or nothing to lose.
    Never,
    /// A button with three points shows and hides them in a line of their own.
    Behind(bool, TxHandler),
    /// They stand in a line of their own, with this width.
    #[cfg(feature = "charts-special-base")]
    Below(f32),
}

/// The toolbar of a chart. Where it does not fit beside the title, the buttons that matter most
/// stay there, and the others go into a line below.
pub(in crate::view) struct Bar {
    first: Vec<El>,
    kept: Vec<El>,
    /// How much wider than a button with a sign the kept ones are together.
    wider: f32,
    fold: Fold,
}

impl Bar {
    /// A toolbar whose buttons all stay beside the title.
    pub(in crate::view) fn new(kept: Vec<El>) -> Bar {
        Bar {
            first: Vec::new(),
            kept,
            wider: 0.0,
            fold: Fold::Never,
        }
    }

    /// Buttons before the others that a button with three points shows where they have no room;
    /// `open` says whether it does, and `toggle` changes that. Without `live` it does nothing.
    pub(in crate::view) fn folding<S: 'static>(
        mut self,
        first: Vec<El>,
        open: bool,
        live: bool,
        toggle: impl Fn(&mut S) + 'static,
    ) -> Bar {
        if !first.is_empty() {
            self.first = first;
            let press = if live {
                TxHandler::new(move |s: &mut S, _: &mut Tx| toggle(s))
            } else {
                TxHandler::any(|_| {})
            };
            self.fold = Fold::Behind(open, press);
        }
        self
    }

    #[cfg(feature = "charts-special-base")]
    /// A choice `wide` points wide before the buttons, which goes into a line of its own where it
    /// has no room.
    pub(in crate::view) fn choice(mut self, choice: El, wide: f32) -> Bar {
        self.first = vec![choice];
        self.fold = Fold::Below(wide);
        self
    }

    /// One more button that stays beside the title, with words `wide` points wide.
    pub(in crate::view) fn worded(mut self, button: El, wide: f32, kit: &Kit) -> Bar {
        self.kept.push(button);
        self.wider += wide - side(kit);
        self
    }

    /// How wide the toolbar is with all its parts.
    fn width(&self, kit: &Kit) -> f32 {
        let count = (self.first.len() + self.kept.len()) as f32;
        let wider = match self.fold {
            #[cfg(feature = "charts-special-base")]
            Fold::Below(wide) => wide - side(kit),
            _ => 0.0,
        };
        count * side(kit)
            + (count - 1.0).max(0.0) * apart(kit)
            + 2.0 * measures(kit).ring()
            + self.wider
            + wider
    }
}

/// A row of buttons with a name.
fn buttons(kit: &Kit, key: String, name: String, parts: Vec<El>) -> El {
    row()
        .key(key)
        .role("toolbar")
        .label(name)
        .max_w_full()
        .shrink()
        .items_center()
        // The chart clips at its edge; the focus rings of the buttons need room.
        .padding(measures(kit).ring())
        .gap(apart(kit))
        .children(parts)
}

/// Title and toolbar in one line of a chart `width` points wide (0 before its first layout), and
/// below it what has no room there. A title too long for its room wraps; where not even a
/// word of it fits beside the buttons, it has a line of its own above them.
pub(in crate::view) fn head(
    kit: &Kit,
    chart: &str,
    width: f32,
    title: Option<&str>,
    bar: Option<Bar>,
) -> Vec<El> {
    let title = title.filter(|t| !t.is_empty());
    let title = title.map(|t| brief(t.to_owned()));
    let font = heading_font(kit);
    let room = title.as_ref().map_or(0.0, |t| text_width(t, font).ceil());
    let words = title.iter().flat_map(|t| t.split_whitespace());
    let word = words.fold(0.0, |most: f32, w| most.max(text_width(w, font).ceil()));
    let title = title.map(|title| {
        text(title)
            .readable(kit)
            .key(format!("{chart}/title"))
            .font(font)
            .color(kit.c.text_base)
            .wrap()
            .self_stretch()
            .min_w(0.0)
    });
    let Some(bar) = bar else {
        return title.into_iter().collect();
    };
    let space = measures(kit).space;
    let fits = width <= 0.0 || room + space.related + bar.width(kit) <= width;
    let named = || kit.ext::<Messages>().chart_toolbar.clone();
    let Bar {
        first,
        mut kept,
        wider,
        fold,
    } = bar;
    let mut below = None;
    let mut count = kept.len() as f32;
    if fits {
        kept.splice(0..0, first);
    } else {
        match fold {
            Fold::Never => {}
            #[cfg(feature = "charts-special-base")]
            Fold::Below(_) => {
                below = Some(
                    row()
                        .key("rest")
                        .self_stretch()
                        // The chart clips at its edge; the frame and focus ring need room.
                        .padding(measures(kit).ring())
                        .children(first),
                )
            }
            Fold::Behind(open, press) => {
                count += 1.0;
                let name = kit.ext::<MobileMessages>().more.clone();
                let more = IconButton::new(&MORE)
                    .variant(IconButtonVariant::Ghost)
                    .control_size(ControlSize::Small)
                    .help(name.clone())
                    .press_on_return(true)
                    .expanded(open)
                    .on_press(press)
                    .build(kit)
                    .key(format!("{chart}/toolbar/more"))
                    .label(name.clone());
                kept.push(more);
                let line = || {
                    let parts = buttons(kit, format!("{chart}/toolbar/rest"), name, first);
                    row().key("rest").self_stretch().justify_end().child(parts)
                };
                below = open.then(line);
            }
        }
    }
    // A word that is wider than the room beside the buttons cannot wrap and would lie under them.
    // The button that exports the chart may join the others later.
    let taken = (count + 1.0) * (side(kit) + apart(kit)) + 2.0 * measures(kit).ring() + wider;
    let left = width - space.related - taken;
    if !fits && left < word {
        let line = row().key("head").self_stretch().justify_end();
        let line = line.child(buttons(kit, format!("{chart}/toolbar"), named(), kept));
        return title.into_iter().chain([line]).chain(below).collect();
    }
    let line = row()
        .key("head")
        .self_stretch()
        .items_center()
        .gap(space.related)
        .child(col().grow(1.0).flex_basis(0.0).min_w(0.0).children(title))
        .child(buttons(kit, format!("{chart}/toolbar"), named(), kept));
    std::iter::once(line).chain(below).collect()
}

/// The style of a title, a heading of the design layer.
pub(super) fn heading_font(kit: &Kit) -> rune::TextStyle {
    let roles = text_roles(kit);
    roles.style(roles.h5)
}
