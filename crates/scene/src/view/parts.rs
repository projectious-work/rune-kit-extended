//! Pieces that both views are built from.

use rune::{Color, El, Icon, TextStyle, Tx, TxHandler, col, el, row, text};
use rune_kit::{Button, ButtonVariant, IconButton, IconButtonVariant, Kit};
use rune_kit_extended::view::patterns::StatePanel;
use rune_kit_extended::view::tokens::{Design, Space};

use super::base::Ready;
use super::messages::SceneMessages;
use crate::tone::SceneTokens;

/// What the views read of the design layer.
#[derive(Clone, Copy)]
pub(super) struct Measures {
    pub(super) space: Space,
    pub(super) row: f32,
    /// The least size of a control on touch, otherwise 0.
    pub(super) target: f32,
    pub(super) line: f32,
    pub(super) control: f32,
    pub(super) panel: f32,
    pub(super) caption: TextStyle,
    /// Below this width the list stands under the canvas.
    pub(super) narrow: f32,
    /// Room for a focus ring inside its box.
    pub(super) ring: f32,
}

impl Measures {
    /// The radius of what lies within the line of a panel.
    pub(super) fn inner(&self) -> f32 {
        (self.panel - self.line).max(0.0)
    }
}

pub(super) fn measures(kit: &Kit) -> Measures {
    let design = kit.ext::<Design>();
    let target = if kit.touch_controls() {
        design.size.touch
    } else {
        0.0
    };
    Measures {
        space: design.spacing(),
        row: design.size.row.max(target),
        target,
        line: design.shape.line,
        control: design.shape.control,
        panel: design.shape.panel,
        caption: design.text.style(design.text.caption),
        narrow: design.breakpoint.small,
        ring: design.state.focus_width + design.shape.line,
    }
}

/// A button with a sign.
pub(super) fn sign<S: 'static>(
    kit: &Kit,
    icon: &'static Icon,
    name: &str,
    key: String,
    press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    IconButton::new(icon)
        .variant(IconButtonVariant::Ghost)
        .side(measures(kit).row)
        .help(name.to_owned())
        .press_on_return(true)
        .on_press(TxHandler::new(press))
        .build(kit)
        .key(key)
        .label(name.to_owned())
}

/// A button with a word. `on` makes it one that stays pressed.
pub(super) fn word<S: 'static>(
    kit: &Kit,
    name: &str,
    key: String,
    on: Option<bool>,
    press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let variant = match on {
        Some(true) => ButtonVariant::Contrast,
        _ => ButtonVariant::Ghost,
    };
    let mut button = Button::new(name.to_owned())
        .variant(variant)
        .press_on_return(true)
        .on_press(TxHandler::new(press));
    if let Some(on) = on {
        button = button.pressed(on);
    }
    button.build(kit).min_h(measures(kit).row).key(key)
}

/// Controls that belong together.
pub(super) fn group(kit: &Kit, controls: Vec<El>) -> El {
    row()
        .flex_wrap()
        .items_center()
        .gap(measures(kit).space.hairline)
        .children(controls)
}

/// The toolbar: groups that wrap where the view is narrow.
pub(super) fn toolbar(key: &str, name: &str, kit: &Kit, groups: Vec<El>) -> El {
    let space = measures(kit).space;
    row()
        .key(format!("{key}/tools"))
        .role("toolbar")
        .label(name.to_owned())
        .flex_wrap()
        .items_center()
        .gap(space.related)
        .children(groups)
}

/// The whole view: toolbar, canvas and, beside or below it, the list; then the legend.
pub(super) fn frame(
    key: &str,
    kit: &Kit,
    tools: Vec<El>,
    canvas: El,
    list: Option<El>,
    legend: Option<El>,
) -> El {
    let layout = measures(kit);
    // Before the first layout the view counts as wide.
    let width = rune::memo::layout_size(key).map_or(f32::INFINITY, |[width, _]| width);
    let narrow = width > 0.0 && width < layout.narrow;
    // The line is around the canvas and not on it, because a picture covers what lies below.
    let canvas = el()
        .grow(1.0)
        .self_stretch()
        .min_w(0.0)
        .min_h(0.0)
        .border(layout.line, kit.c.border_muted)
        .radius(layout.panel)
        .padding(layout.line)
        .child(canvas);
    let list = list.map(|list| {
        if narrow {
            list.w_full().h(layout.row * 4.5)
        } else {
            list.w(layout.row * 8.0).self_stretch()
        }
    });
    let body = if narrow { col() } else { row() }
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .gap(layout.space.group)
        .child(canvas)
        .children(list);
    col()
        .key(key.to_owned())
        .grow(1.0)
        .self_stretch()
        .min_w(0.0)
        .min_h(0.0)
        .gap(layout.space.related)
        .children(tools)
        .child(body)
        .children(legend)
}

/// The box around what is drawn.
pub(super) fn pane(kit: &Kit, tokens: &SceneTokens) -> El {
    let layout = measures(kit);
    el().w_full()
        .h_full()
        .fill(tokens.background)
        .radius(layout.inner())
        .clip_rounded(layout.inner())
}

/// What stands in for a scene that cannot be drawn.
pub(super) fn missing(key: &str, kit: &Kit, messages: &SceneMessages, why: Ready) -> El {
    let key = format!("{key}/state");
    let panel = match why {
        Ready::Soon | Ready::Yes => StatePanel::loading(key).title(messages.preparing.clone()),
        Ready::NoGpu => StatePanel::failed(key)
            .title(messages.no_gpu.clone())
            .detail(messages.no_gpu_detail.clone()),
        Ready::NoPainter => StatePanel::failed(key)
            .title(messages.no_painter.clone())
            .detail(messages.no_painter_detail.clone()),
    };
    centered(panel.build(kit))
}

/// A box in the middle of the room that there is.
pub(super) fn centered(inner: El) -> El {
    col()
        .w_full()
        .h_full()
        .items_center()
        .justify_center()
        .child(inner)
}

/// The width of the box that centers a name above its place.
const NAME_WIDTH: f32 = 180.0;

/// Where names stand already, so that no two lie on each other.
pub(super) struct Room {
    taken: Vec<[f32; 4]>,
    height: f32,
}

impl Room {
    pub(super) fn new(kit: &Kit) -> Room {
        Room {
            taken: Vec::new(),
            height: measures(kit).caption.line_height,
        }
    }

    /// Takes the room of a name centered below a place, unless another name is there.
    pub(super) fn take(&mut self, words: &str, [x, y]: [f32; 2]) -> bool {
        // About the width of the words with the space around them.
        let half = (words.chars().count() as f32 * self.height * 0.2 + self.height * 0.4)
            .min(NAME_WIDTH / 2.0);
        let own = [x - half, y, x + half, y + self.height];
        let meets = |other: &[f32; 4]| {
            own[0] < other[2] && other[0] < own[2] && own[1] < other[3] && other[1] < own[3]
        };
        let free = !self.taken.iter().any(meets);
        if free {
            self.taken.push(own);
        }
        free
    }
}

/// A name at a point of the canvas, below it.
pub(super) fn name_at(kit: &Kit, tokens: &SceneTokens, words: &str, [x, y]: [f32; 2]) -> El {
    let layout = measures(kit);
    let words = text(words.to_owned())
        .font(layout.caption)
        .color(tokens.label)
        .single_line();
    let words = el()
        .fill(tokens.label_background.alpha(0.88))
        .radius(layout.control)
        .px(layout.space.control)
        .child(words);
    col()
        .w(NAME_WIDTH)
        .items_center()
        .absolute(x - NAME_WIDTH / 2.0, y)
        .a11y_hidden()
        .child(words)
}

/// A number or a word at an axis, without a background.
pub(super) fn note_at(kit: &Kit, color: Color, words: &str, [x, y]: [f32; 2]) -> El {
    let caption = measures(kit).caption;
    let words = text(words.to_owned())
        .font(caption)
        .color(color)
        .single_line();
    col()
        .w(NAME_WIDTH)
        .items_center()
        .absolute(x - NAME_WIDTH / 2.0, y - caption.line_height / 2.0)
        .a11y_hidden()
        .child(words)
}

/// A line of help or a result over the lower edge of the canvas.
pub(super) fn status(key: &str, kit: &Kit, tokens: &SceneTokens, words: &str, width: f32) -> El {
    let layout = measures(kit);
    let words = text(words.to_owned())
        .font(layout.caption)
        .color(tokens.label)
        .max_w((width - 5.0 * layout.space.related).max(0.0))
        .wrap();
    el().key(format!("{key}/status"))
        .role("status")
        .label(String::new())
        .fill(tokens.label_background)
        .border(layout.line, kit.c.border_muted)
        .radius(layout.control)
        .px(layout.space.related)
        .py(layout.space.control)
        .child(words)
}
