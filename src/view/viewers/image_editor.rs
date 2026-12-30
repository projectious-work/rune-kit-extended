//! `ImageEditor`: cut, turn and mark an image (`image-editing`).

use std::rc::Rc;

use rune::{
    Color, Drag, El, Key, KeyEvent, LiveRegion, Phase, SurfaceFit, Tx, TxHandler, col, el, icon,
    row, text,
};
use rune_kit::{Button, ButtonVariant, Kit, SegmentedControl};

use super::image_state::{CropShape, Full, ImageEditorState, ImageTool};
use crate::model::base::Id;
use crate::model::viewers::{ImageEdits, ImageMark, MarkForm};
use crate::view::messages::{ViewerMessages, fill};
use crate::view::patterns::signs::{REDO, UNDO};
use crate::view::patterns::{Act, FoldedLine, ToolItem};
use crate::view::tokens::{Design, Measures, ViewerTokens, caption, measures, segments};

/// The share of the image that one arrow key moves.
const STEP: f32 = 0.01;
/// The size of the picture before its room is known, in points.
const FIRST: [f32; 2] = [480.0, 320.0];
/// The shapes that a cut can keep: width to height, with its name.
const SHAPES: [(f32, &str); 4] = [
    (1.0, "1:1"),
    (4.0 / 3.0, "4:3"),
    (3.0 / 2.0, "3:2"),
    (16.0 / 9.0, "16:9"),
];

/// How the user left the editor.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum ImageEditorEvent {
    /// The user keeps these edits. The host makes the new image with [`ImageEdits::apply`].
    Saved(ImageEdits),
    /// The user wants the image as it was.
    Cancelled,
}

type Handler<S> = Rc<dyn Fn(&mut S, ImageEditorEvent, &mut Tx)>;

struct Link<S> {
    key: Rc<str>,
    get: fn(&S) -> &ImageEditorState,
    get_mut: fn(&mut S) -> &mut ImageEditorState,
    emit: Option<Handler<S>>,
    colors: [[u8; 3]; 5],
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            key: Rc::clone(&self.key),
            emit: self.emit.clone(),
            ..*self
        }
    }
}

/// A color as the bytes of an image.
fn bytes(color: Color) -> [u8; 3] {
    [color.r, color.g, color.b].map(|v| {
        let v = v.clamp(0.0, 1.0);
        let v = if v <= 0.003_130_8 {
            v * 12.92
        } else {
            1.055 * v.powf(1.0 / 2.4) - 0.055
        };
        (v * 255.0).round() as u8
    })
}

impl<S: 'static> Link<S> {
    fn color(&self, s: &S) -> [u8; 3] {
        let at = (self.get)(s).color;
        self.colors.get(at).copied().unwrap_or_default()
    }

    fn drag(&self, s: &mut S, drag: &Drag, reach: f32) {
        if drag.w <= 0.0 || drag.h <= 0.0 {
            return;
        }
        let color = self.color(s);
        let state = (self.get_mut)(s);
        let at = [drag.x / drag.w, drag.y / drag.h];
        match drag.phase {
            _ if drag.cancelled() => state.end(true, color),
            Phase::Down => {
                let [_, _, w, h] = state.window();
                state.begin(at, [reach / drag.w * w, reach / drag.h * h]);
            }
            Phase::Move => state.drag(at, [drag.dx / drag.w, drag.dy / drag.h], color),
            Phase::Up => state.end(false, color),
        }
    }

    fn add(&self, s: &mut S, words: &str, tx: &mut Tx) -> bool {
        let color = self.color(s);
        let added = (self.get_mut)(s).add_in_middle(color);
        if added {
            tx.announce(words.to_owned(), LiveRegion::Polite);
        }
        added
    }

    fn key(&self, s: &mut S, event: &KeyEvent, words: &str, tx: &mut Tx) -> bool {
        let mods = event.mods;
        let state = (self.get_mut)(s);
        if event.is_command('z') {
            if mods.shift {
                state.redo();
            } else {
                state.undo();
            }
            return true;
        }
        if event.is_command('y') {
            state.redo();
            return true;
        }
        if mods.cmd || mods.ctrl || mods.alt {
            return false;
        }
        let by = match event.key {
            Key::Left => [-STEP, 0.0],
            Key::Right => [STEP, 0.0],
            Key::Up => [0.0, -STEP],
            Key::Down => [0.0, STEP],
            Key::Enter => return self.add(s, words, tx),
            Key::Delete | Key::Backspace => return state.remove(),
            Key::Escape => return state.chosen.take().is_some(),
            _ => return false,
        };
        state.nudge(by, mods.shift)
    }
}

/// An editor that turns, cuts and marks an image. It changes nothing itself: the user gets a
/// picture of the edits, and the host makes the new image of them. What a cover hides is not in
/// that image any more.
///
/// ```
/// # use rune_kit_extended::model::viewers::RasterImage;
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::viewers::{ImageEditor, ImageEditorEvent, ImageEditorState};
/// struct App {
///     photo: RasterImage,
///     editor: ImageEditorState,
/// }
/// let photo = RasterImage::new(2, 1, vec![255; 8])?;
/// let app = App { editor: ImageEditorState::new(&photo), photo };
/// let element = ImageEditor::new(
///     "photo",
///     "The roof in May",
///     |app: &App| &app.editor,
///     |app: &mut App| &mut app.editor,
/// )
/// .on_event(|app, event, _| {
///     if let ImageEditorEvent::Saved(edits) = event {
///         // For a large image an application does this in the background.
///         app.photo = edits.apply(&app.photo);
///     }
/// })
/// .build(&app, &Kit::neutral(false));
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct ImageEditor<S> {
    key: Rc<str>,
    label: String,
    get: fn(&S) -> &ImageEditorState,
    get_mut: fn(&mut S) -> &mut ImageEditorState,
    emit: Option<Handler<S>>,
}

impl<S: 'static> ImageEditor<S> {
    /// The editor of the host's state. `label` says what the image shows.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        state: fn(&S) -> &ImageEditorState,
        state_mut: fn(&mut S) -> &mut ImageEditorState,
    ) -> ImageEditor<S> {
        ImageEditor {
            key: key.into().into(),
            label: label.into(),
            get: state,
            get_mut: state_mut,
            emit: None,
        }
    }

    /// Reports how the user leaves the editor. Without it the editor has no buttons to save and
    /// cancel, and the host reads [`ImageEditorState::edits`].
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, ImageEditorEvent, &mut Tx) + 'static,
    ) -> ImageEditor<S> {
        self.emit = Some(Rc::new(f));
        self
    }

    /// The element, which takes the size its parent gives it. An open menu of its buttons is part of
    /// it, which a page that scrolls may cut off; [`Self::build_in`] puts it above all.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let mut layer = Vec::new();
        let view = self.build_in(s, kit, &mut layer);
        view.children(layer)
    }

    /// Like [`Self::build`], with an open menu in `layer`, which the host draws last.
    pub fn build_in(self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let link = Link {
            key: self.key,
            get: self.get,
            get_mut: self.get_mut,
            emit: self.emit,
            colors: kit.ext::<ViewerTokens>().marks.map(bytes),
        };
        let messages = kit.ext::<ViewerMessages>().into_owned();
        let layout = measures(kit);
        let state = (link.get)(s);
        let mut parts = vec![
            actions(&link, state, (kit, layer), &messages),
            tools(&link, state, kit, &messages),
        ];
        // On a phone the picture comes before the words on how to use the tool.
        let width = rune::memo::layout_size(&link.key).map_or(0.0, |[w, _]| w);
        let narrow = width > 0.0 && width < layout.size.touch * 12.0;
        let (options, help) = options(&link, state, kit, &messages);
        let mut options = options;
        let below = if narrow {
            Some(help)
        } else {
            options.push(help);
            None
        };
        if !options.is_empty() {
            parts.push(line(format!("{}/options", link.key), &layout, options));
        }
        parts.push(stage(&link, state, kit, &messages, self.label));
        parts.extend(below);
        if state.edits().marks().len() > 0 && state.tool() != ImageTool::Crop {
            parts.push(marks(&link, state, kit, &messages));
        }
        col()
            .key(link.key.to_string())
            .grow(1.0)
            .min_w(0.0)
            .min_h(0.0)
            .self_stretch()
            .gap(layout.space.related)
            .children(parts)
    }
}

fn line(key: String, layout: &Measures, items: Vec<El>) -> El {
    row()
        .key(key)
        .w_full()
        .flex_wrap()
        .items_center()
        .gap(layout.space.related)
        .children(items)
}

/// What acts on the whole image, and the ways out.
fn actions<S: 'static>(
    link: &Link<S>,
    state: &ImageEditorState,
    (kit, layer): (&Kit, &mut Vec<El>),
    messages: &ViewerMessages,
) -> El {
    let layout = measures(kit);
    let get_mut = link.get_mut;
    let mut line = FoldedLine::actions(&link.key, kit, move |s: &mut S| &mut get_mut(s).tools);
    let mut add = |part: &str, name: &str, rank, on: bool, press: fn(&mut ImageEditorState)| {
        let item = ToolItem::action(Id::new(part), name).keep(rank);
        // The way back has to stay in the line, in every language.
        let item = match part {
            "undo" => item.icon_only(&UNDO),
            "redo" => item.icon_only(&REDO),
            _ => item,
        };
        let act: Act<S> = Rc::new(move |s, _| press(get_mut(s)));
        line.add(item.ended(!on), act);
    };
    add("undo", &messages.image_undo, 2, state.can_undo(), |state| {
        state.undo();
    });
    add("redo", &messages.image_redo, 1, state.can_redo(), |state| {
        state.redo();
    });
    add("left", &messages.image_left, 0, true, |state| {
        state.change(ImageEdits::turn_left);
    });
    add("right", &messages.image_right, 0, true, |state| {
        state.change(ImageEdits::turn_right);
    });
    add("mirror", &messages.image_mirror, 0, true, |state| {
        state.change(ImageEdits::mirror);
    });
    // The ways out stand at the end of the line.
    let mut items = vec![line.beside(&state.tools, kit, layer)];
    if let Some(emit) = &link.emit {
        let (saves, get) = (Rc::clone(emit), link.get);
        let cancels = Rc::clone(emit);
        items.push(
            Button::new(messages.image_cancel.clone())
                .press_on_return(true)
                .on_press(move |s: &mut S, tx: &mut Tx| {
                    cancels(s, ImageEditorEvent::Cancelled, tx);
                })
                .build(kit)
                .key(format!("{}/cancel", link.key)),
        );
        items.push(
            Button::new(messages.image_save.clone())
                .variant(ButtonVariant::Submit)
                .press_on_return(true)
                .on_press(move |s: &mut S, tx: &mut Tx| {
                    let edits = get(s).edits().clone();
                    saves(s, ImageEditorEvent::Saved(edits), tx);
                })
                .build(kit)
                .key(format!("{}/save", link.key)),
        );
    }
    row()
        .key(format!("{}/actions", link.key))
        .w_full()
        .items_center()
        .gap(layout.space.related)
        .children(items)
}

fn tool_name(messages: &ViewerMessages, tool: ImageTool) -> &String {
    match tool {
        ImageTool::Select => &messages.image_select,
        ImageTool::Crop => &messages.image_crop,
        ImageTool::Pen => &messages.image_pen,
        ImageTool::Arrow => &messages.image_arrow,
        ImageTool::Rectangle => &messages.image_rectangle,
        ImageTool::Ellipse => &messages.image_ellipse,
        ImageTool::Cover => &messages.image_cover,
    }
}

/// A choice in one line, which scrolls sideways where it does not fit.
fn choice<S: 'static, N: AsRef<str>>(
    link: &Link<S>,
    kit: &Kit,
    (part, label): (&str, &str),
    names: &[N],
    now: Option<usize>,
    pick: impl Fn(&mut ImageEditorState, usize) + Clone + 'static,
) -> El {
    let get_mut = link.get_mut;
    let key = format!("{}/{part}", link.key);
    let mut control = SegmentedControl::new(names, now)
        .key(key.clone())
        .label(label.to_owned())
        .fit()
        // Where it does not fit, signs at its ends say that there is more.
        .scrolls(true)
        .on_pick(move |s: &mut S, at, _| pick(get_mut(s), at));
    for at in 0..names.len() {
        control = control.segment_key(at, format!("{key}/{at}"));
    }
    row()
        .key(format!("{key}/line"))
        .self_start()
        .max_w_full()
        .child(control.build(&segments(kit)))
}

fn tools<S: 'static>(
    link: &Link<S>,
    state: &ImageEditorState,
    kit: &Kit,
    messages: &ViewerMessages,
) -> El {
    let names = ImageTool::ALL.map(|tool| tool_name(messages, tool));
    let now = ImageTool::ALL.iter().position(|t| *t == state.tool());
    choice(
        link,
        kit,
        ("tool", &messages.image_tool),
        &names,
        now,
        |state, at| {
            if let Some(tool) = ImageTool::ALL.get(at) {
                state.set_tool(*tool);
            }
        },
    )
}

/// What the tool can be set to, and how it is used.
fn options<S: 'static>(
    link: &Link<S>,
    state: &ImageEditorState,
    kit: &Kit,
    messages: &ViewerMessages,
) -> (Vec<El>, El) {
    let tool = state.tool();
    let mut items = Vec::new();
    if tool == ImageTool::Crop {
        items.push(shapes(link, state, kit, messages));
    }
    if tool.draws() {
        items.push(colors(link, state, kit, messages));
        if tool != ImageTool::Cover {
            let widths = [
                &messages.image_thin,
                &messages.image_medium,
                &messages.image_thick,
            ];
            let label = ("width", messages.image_width.as_str());
            let now = Some(state.thickness);
            items.push(choice(link, kit, label, &widths, now, |state, at| {
                state.thickness = at;
            }));
        }
    }
    if state.chosen.is_some() {
        let get_mut = link.get_mut;
        items.push(
            Button::new(messages.image_remove.clone())
                .press_on_return(true)
                .on_press(move |s: &mut S, _: &mut Tx| {
                    get_mut(s).remove();
                })
                .build(kit)
                .key(format!("{}/remove", link.key)),
        );
    }
    let words = match state.full {
        Some(Full::Marks) => fill(
            &messages.image_full,
            &[("count", &state.edits().marks().len().to_string())],
        ),
        Some(Full::Line) => messages.image_long.clone(),
        None => help(messages, tool).clone(),
    };
    let help = text(words)
        .key(format!("{}/help", link.key))
        .role("status")
        .live_region(LiveRegion::Polite)
        .font(caption(kit))
        .color(kit.c.text_muted)
        .wrap()
        .max_w_full();
    (items, help)
}

fn help(messages: &ViewerMessages, tool: ImageTool) -> &String {
    match tool {
        ImageTool::Select => &messages.image_help_select,
        ImageTool::Crop => &messages.image_help_crop,
        _ => &messages.image_help_draw,
    }
}

fn shapes<S: 'static>(
    link: &Link<S>,
    state: &ImageEditorState,
    kit: &Kit,
    messages: &ViewerMessages,
) -> El {
    let mut names = vec![messages.image_free.clone()];
    names.extend(SHAPES.iter().map(|(_, name)| (*name).to_owned()));
    let now = match state.shape {
        CropShape::Free => Some(0),
        CropShape::Fixed(ratio) => SHAPES
            .iter()
            .position(|(shape, _)| *shape == ratio)
            .map(|at| at + 1),
    };
    let label = ("shape", messages.image_shape.as_str());
    choice(link, kit, label, &names, now, |state, at| {
        let shape = at.checked_sub(1).and_then(|at| SHAPES.get(at));
        state.set_shape(shape.map_or(CropShape::Free, |(ratio, _)| CropShape::Fixed(*ratio)));
    })
}

/// The colors to mark with, as a group of round buttons of which one is on.
fn colors<S: 'static>(
    link: &Link<S>,
    state: &ImageEditorState,
    kit: &Kit,
    messages: &ViewerMessages,
) -> El {
    let layout = measures(kit);
    let names = [
        &messages.image_red,
        &messages.image_orange,
        &messages.image_blue,
        &messages.image_black,
        &messages.image_white,
    ];
    let tokens = kit.ext::<ViewerTokens>();
    let count = names.len();
    let swatches = names.into_iter().zip(tokens.marks).enumerate();
    let swatches = swatches.map(|(at, (name, color))| {
        let get_mut = link.get_mut;
        let chosen = at == state.color;
        let size = layout.icon.sign.max(layout.target);
        let mut swatch = row()
            .key(format!("{}/color/{at}", link.key))
            .role("radio")
            .label(name.clone())
            .checked(chosen)
            .position_in_set(at + 1, count)
            .size(size, size)
            .items_center()
            .justify_center()
            .radius(layout.shape.full)
            .fill(color)
            .border(layout.shape.line, kit.c.border_strong)
            .focusable(true)
            .on_press(TxHandler::new(move |s: &mut S, _: &mut Tx| {
                get_mut(s).color = at;
            }));
        if chosen {
            // The check says it, not the color alone.
            let ink = if luminance(color) > 0.35 {
                kit.c.black
            } else {
                kit.c.white
            };
            swatch = swatch.child(icon(kit.glyph.check, layout.icon.small).color(ink));
        }
        swatch
    });
    row()
        .key(format!("{}/colors", link.key))
        .role("radiogroup")
        .label(messages.image_color.clone())
        .gap(layout.space.related)
        .children(swatches)
}

fn luminance(color: Color) -> f32 {
    0.2126 * color.r + 0.7152 * color.g + 0.0722 * color.b
}

/// The picture of the edits in the middle of its room.
fn stage<S: 'static>(
    link: &Link<S>,
    state: &ImageEditorState,
    kit: &Kit,
    messages: &ViewerMessages,
    label: String,
) -> El {
    let layout = measures(kit);
    let tokens = kit.ext::<ViewerTokens>();
    let key = format!("{}/stage", link.key);
    let pad = layout.space.group;
    let [room_w, room_h] = rune::memo::layout_size(&key)
        .map(|size| size.map(|side| side - 2.0 * pad))
        .filter(|[w, h]| *w > 1.0 && *h > 1.0)
        .unwrap_or(FIRST);
    let (pixels_w, pixels_h) = state.size();
    let (pixels_w, pixels_h) = (pixels_w as f32, pixels_h as f32);
    let scale = (room_w / pixels_w).min(room_h / pixels_h);
    let size = [pixels_w * scale, pixels_h * scale];
    let (drags, keys) = (link.clone(), link.clone());
    // A finger needs a larger edge to take than a pointer.
    let reach = (layout.size.touch / 2.0).min(size[0].min(size[1]) / 4.0);
    let words = fill(
        &messages.image_mark,
        &[
            ("kind", tool_name(messages, state.tool())),
            ("number", &(state.edits().marks().len() + 1).to_string()),
        ],
    );
    let picture = el()
        .key(format!("{}/picture", link.key))
        .role("application")
        .label(label)
        .description(help(messages, state.tool()).clone())
        .focusable(true)
        .size(size[0], size[1])
        .pixels_fit(state.picture(), SurfaceFit::Fill)
        .hit()
        .on_drag(move |s: &mut S, drag: &mut Drag, _| drags.drag(s, drag, reach))
        .on_key(move |s: &mut S, event, tx| keys.key(s, event, &words, tx))
        .children(over(state, size, kit, &layout, &tokens));
    row()
        .key(key)
        .grow(1.0)
        .min_h(0.0)
        .min_w(0.0)
        .self_stretch()
        .items_center()
        .justify_center()
        .radius(layout.shape.panel)
        .fill(tokens.stage)
        .clip_soft(0.0)
        .child(picture)
}

/// The frame of the cut, or the frame around the chosen mark.
fn over(
    state: &ImageEditorState,
    [w, h]: [f32; 2],
    kit: &Kit,
    layout: &Measures,
    tokens: &ViewerTokens,
) -> Vec<El> {
    let at = |[x, y, wide, high]: [f32; 4]| {
        el().absolute(x * w, y * h)
            .size((wide * w).max(0.0), (high * h).max(0.0))
    };
    if state.tool() == ImageTool::Crop {
        let [x, y, wide, high] = state.edits().crop();
        let cover = kit.ext::<Design>().scrim.dialog;
        let mut all: Vec<El> = [
            [0.0, 0.0, 1.0, y],
            [0.0, y + high, 1.0, 1.0 - y - high],
            [0.0, y, x, high],
            [x + wide, y, 1.0 - x - wide, high],
        ]
        .map(|part| at(part).fill(cover))
        .into();
        all.push(at([x, y, wide, high]).border(layout.shape.line_strong, tokens.paper));
        let side = layout.icon.small;
        for (px, py) in [(x, y), (x + wide, y), (x, y + high), (x + wide, y + high)] {
            // Inside the picture, so that the clip of the stage does not cut a corner.
            let place = |p: f32, of: f32| (p * of - side / 2.0).clamp(0.0, of - side);
            all.push(
                el().absolute(place(px, w), place(py, h))
                    .size(side, side)
                    .fill(tokens.paper)
                    .border(layout.shape.line, tokens.paper_text),
            );
        }
        return all;
    }
    let chosen = state.chosen.and_then(|i| state.edits().marks().nth(i));
    chosen
        .map(|mark: &ImageMark| {
            let [x, y, wide, high] = state.on_picture(mark.bounds());
            let room = layout.space.related;
            el().absolute(x * w - room, y * h - room)
                .size(wide * w + 2.0 * room, high * h + 2.0 * room)
                .radius(layout.shape.small)
                .border(layout.shape.line_strong, kit.c.border_focus)
        })
        .into_iter()
        .collect()
}

/// The marks by name, to choose one without a pointer.
fn marks<S: 'static>(
    link: &Link<S>,
    state: &ImageEditorState,
    kit: &Kit,
    messages: &ViewerMessages,
) -> El {
    let layout = measures(kit);
    let buttons = state.edits().marks().enumerate().map(|(at, mark)| {
        let kind = match mark.form {
            MarkForm::Pen(_) => &messages.image_pen,
            MarkForm::Arrow(..) => &messages.image_arrow,
            MarkForm::Rectangle(_) => &messages.image_rectangle,
            MarkForm::Ellipse(_) => &messages.image_ellipse,
            MarkForm::Cover(_) => &messages.image_cover,
        };
        let name = fill(
            &messages.image_mark,
            &[("kind", kind), ("number", &(at + 1).to_string())],
        );
        let chosen = state.chosen == Some(at);
        let (get_mut, picture) = (link.get_mut, format!("{}/picture", link.key));
        let variant = if chosen {
            ButtonVariant::Neutral
        } else {
            ButtonVariant::Ghost
        };
        Button::new(name)
            .variant(variant)
            .press_on_return(true)
            .on_press(move |s: &mut S, tx: &mut Tx| {
                let state = get_mut(s);
                state.set_tool(ImageTool::Select);
                state.chosen = Some(at);
                // The arrow keys act on the mark at once.
                tx.focus(picture.clone(), true);
            })
            .build(kit)
            .key(format!("{}/mark/{at}", link.key))
    });
    row()
        .key(format!("{}/marks", link.key))
        .role("group")
        .label(messages.image_marks.clone())
        .w_full()
        .gap(layout.space.related)
        // The edges of the buttons lie inside the clip of the line.
        .padding(layout.space.hairline)
        .scroll_x()
        .children(buttons)
}

/// The story: the frame of a cut over an image.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_editor(kit: &Kit) -> El {
    use crate::model::viewers::RasterImage;

    let layout = measures(kit);
    let tokens = kit.ext::<ViewerTokens>();
    let colors = [kit.c.info.icon, kit.c.info.bg].map(bytes);
    let [w, h] = STORY;
    let rgba = (0..h as usize).flat_map(|y| {
        (0..w as usize).flat_map(move |x| {
            let [r, g, b] = colors[(x + y) / 24 % 2];
            [r, g, b, 255]
        })
    });
    let Ok(image) = RasterImage::new(w as u32, h as u32, rgba.collect()) else {
        return col();
    };
    let mut state = ImageEditorState::new(&image);
    state.change(|edits| {
        edits.set_crop([0.2, 0.15, 0.6, 0.7]);
        let _ = edits.add(ImageMark {
            form: MarkForm::Arrow([0.3, 0.7], [0.6, 0.4]),
            color: bytes(tokens.marks[0]),
            width: 0.02,
        });
    });
    state.set_tool(ImageTool::Crop);
    el().role("image")
        .label("Stripes with an arrow, cut at all sides")
        .size(w, h)
        .pixels_fit(state.picture(), SurfaceFit::Fill)
        .children(over(&state, STORY, kit, &layout, &tokens))
        .inert()
}

#[cfg(feature = "stories")]
const STORY: [f32; 2] = [360.0, 240.0];
