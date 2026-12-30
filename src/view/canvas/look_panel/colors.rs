//! The colors of lines and areas: those of the theme, and one of the user's own.

use rune::{Color, El, Icon, Key, KeyEvent, Tx, TxHandler, col, icon, row};
use rune_kit::headless::{RadioGroup, RadioItem};
use rune_kit::{Button, ButtonVariant, TextInput};

use super::signs;
use super::{Draw, Link, Open};
use crate::model::canvas::{CanvasColor, Common, Hue, LookChange, Shared};
use crate::view::messages::fill;
use crate::view::tokens::{CanvasTokens, contrast};

/// The color that shows how one is typed.
const EXAMPLE: &str = "#3b82f6";

fn name(draw: &Draw<'_>, hue: Hue) -> String {
    let words = draw.words;
    let name = match hue {
        Hue::Ink => &words.color_ink,
        Hue::Gray => &words.color_gray,
        Hue::Red => &words.color_red,
        Hue::Orange => &words.color_orange,
        Hue::Yellow => &words.color_yellow,
        Hue::Green => &words.color_green,
        Hue::Teal => &words.color_teal,
        Hue::Blue => &words.color_blue,
        Hue::Violet => &words.color_violet,
    };
    name.clone()
}

/// The colors of lines and those of areas, as far as the elements have them.
pub(super) fn section<S: 'static>(draw: &Draw<'_>, link: &Link<S>, shared: &Shared) -> Vec<El> {
    let ink = shared.ink.map(|ink| {
        let ink = match ink {
            Common::One(color) => Common::One(Some(color)),
            Common::Mixed => Common::Mixed,
        };
        palette(draw, link, false, ink)
    });
    let area = shared.fill.map(|area| palette(draw, link, true, area));
    let hatch = super::choices::hatch(draw, link, shared);
    // The pattern belongs to the color of the area.
    let area = area.map(|area| area.children(hatch));
    ink.into_iter().chain(area).collect()
}

/// A square of a color, or with a sign, as large as its target.
fn swatch(draw: &Draw<'_>, color: Option<[Color; 2]>, sign: Option<&'static Icon>) -> El {
    let (kit, layout) = (draw.kit, &draw.layout);
    let [ground, edge] = color.unwrap_or([kit.c.bg_base, kit.c.border_strong]);
    let mut swatch = row()
        .size(draw.side(), draw.side())
        .items_center()
        .justify_center()
        .radius(layout.shape.control)
        .fill(ground)
        .border(layout.shape.line, edge)
        .focus_ring(layout.focus_width, layout.shape.line, kit.c.border_focus);
    if let Some(sign) = sign {
        let ink = [kit.c.black, kit.c.white, kit.c.icon_base];
        let ink = match color {
            Some(_) if contrast(ink[0], ground) >= contrast(ink[1], ground) => ink[0],
            Some(_) => ink[1],
            None => ink[2],
        };
        swatch = swatch.child(icon(sign, layout.icon.regular).color(ink));
    }
    swatch
}

/// The colors to choose from; `area` says that they are for areas, which can be without one.
fn palette<S: 'static>(
    draw: &Draw<'_>,
    link: &Link<S>,
    area: bool,
    now: Common<Option<CanvasColor>>,
) -> El {
    let words = draw.words;
    let tokens = draw.kit.ext::<CanvasTokens>();
    let (part, label) = if area {
        ("fill", &words.fill)
    } else {
        ("ink", &words.ink)
    };
    let key = draw.key(part);
    let grounds = if area { &tokens.area } else { &tokens.ink };
    let mut choices: Vec<Option<CanvasColor>> = area.then_some(None).into_iter().collect();
    choices.extend(Hue::ALL.map(|hue| Some(CanvasColor::Named(hue))));
    let chosen = now
        .one()
        .and_then(|now| choices.iter().position(|c| *c == now));
    let check = |at: usize| (chosen == Some(at)).then_some(draw.kit.glyph.check);
    let mut items = Vec::new();
    if area {
        // A mark shows that it is chosen, because the slanted line is its sign.
        let mut none = swatch(draw, None, Some(&signs::NO_FILL));
        if chosen == Some(0) {
            let layout = &draw.layout;
            none = none.border(layout.shape.line_strong, draw.kit.c.text_base);
        }
        items.push((words.no_fill.clone(), none));
    }
    let first = usize::from(area);
    for (at, hue) in Hue::ALL.into_iter().enumerate() {
        let pair = [grounds[at], tokens.ink[at]];
        items.push((name(draw, hue), swatch(draw, Some(pair), check(at + first))));
    }
    let items = items.into_iter().enumerate().map(|(at, (name, visual))| {
        let visual = visual.key(format!("{key}/{at}")).help(name.clone());
        RadioItem::new(at.to_string(), name).visual(visual)
    });
    let change = link.change.clone();
    let colors = RadioGroup::new(key.clone())
        .label(label.clone())
        .selected_opt(chosen)
        .container(row().w_full().flex_wrap().gap(draw.layout.space.related))
        .items(items)
        .on_select_tx(move |s: &mut S, at, _: &str, tx: &mut Tx| {
            let color = choices.get(at).copied().flatten();
            match color {
                _ if area => change(s, LookChange::Fill(color), tx),
                Some(color) => change(s, LookChange::Ink(color), tx),
                None => {}
            }
        })
        .build()
        .child(own(draw, link, area, now.one().flatten()));
    let opened = draw.state.open == Some(Open::Color { area });
    col()
        .key(format!("{key}/part"))
        .w_full()
        .gap(draw.layout.space.related)
        .child(draw.name(label, draw.mixed(now)))
        .child(colors)
        .children(opened.then(|| field(draw, link, area)))
}

/// The button that opens the field for a color of the user's own, and shows that color.
fn own<S: 'static>(draw: &Draw<'_>, link: &Link<S>, area: bool, now: Option<CanvasColor>) -> El {
    let words = draw.words;
    let (part, about) = parts(area);
    let hex = now.and_then(CanvasColor::hex);
    let name = match &hex {
        Some(hex) => fill(&words.own_color_is, &[("color", hex)]),
        None => words.own_color.clone(),
    };
    let visual = match now {
        Some(CanvasColor::Rgb([r, g, b])) => {
            let color = Color::srgb(u32::from_be_bytes([0, r, g, b]));
            let pair = [color, draw.kit.c.border_strong];
            swatch(draw, Some(pair), Some(draw.kit.glyph.check))
        }
        _ => swatch(draw, None, Some(&signs::OWN)),
    };
    let get_mut = link.get_mut.clone();
    let input = draw.key(&format!("{part}/input"));
    visual
        .key(draw.key(part))
        .role("button")
        .label(name.clone())
        .description(about_of(draw, about))
        .help(name)
        .expanded(draw.state.open == Some(Open::Color { area }))
        .focusable(true)
        .focus_group_item(false)
        .press_on_return()
        .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            let state = get_mut(s);
            if state.toggle(Open::Color { area }) {
                state.typed = rune::TextEdit::new(hex.clone().unwrap_or_default());
                tx.focus(input.clone(), true);
            }
        }))
}

/// The key of the button for an own color, and whether it is for areas.
fn parts(area: bool) -> (&'static str, bool) {
    (if area { "fill-own" } else { "ink-own" }, area)
}

fn about_of(draw: &Draw<'_>, area: bool) -> String {
    let words = draw.words;
    if area { &words.fill } else { &words.ink }.clone()
}

/// The field for a color by its number. Only Enter and the button use it: a field that is left because
/// the user chose something else must not color that.
fn field<S: 'static>(draw: &Draw<'_>, link: &Link<S>, area: bool) -> El {
    let words = draw.words;
    let part = parts(area).0;
    let wrong = draw.state.wrong;
    let button = draw.key(part);
    let uses = {
        let (link, button) = (link.clone(), button.clone());
        move |s: &mut S, tx: &mut Tx| {
            let state = (link.get_mut)(s);
            let Some(color) = CanvasColor::from_hex(&state.typed.text) else {
                state.wrong = true;
                return;
            };
            state.fold();
            tx.focus(button.clone(), true);
            let change = if area {
                LookChange::Fill(Some(color))
            } else {
                LookChange::Ink(color)
            };
            (link.change)(s, change, tx);
        }
    };
    let (edits, leaves) = (link.get_mut.clone(), link.get_mut.clone());
    let error = fill(&words.wrong_color, &[("example", EXAMPLE)]);
    let mut input = TextInput::new(&draw.state.typed)
        .label(words.own_color.clone())
        .placeholder(EXAMPLE)
        .width(None)
        .invalid(wrong)
        .on_edit(move |s: &mut S| &mut edits(s).typed)
        .on_submit(uses.clone())
        .on_key_preview(move |s: &mut S, event: &KeyEvent, tx: &mut Tx| {
            let gives_up = event.key == Key::Escape;
            if gives_up {
                leaves(s).fold();
                tx.focus(button.clone(), true);
            }
            gives_up
        });
    if wrong {
        input = input.description(error.clone());
    }
    let input = input
        .build(draw.kit)
        .key(draw.key(&format!("{part}/input")));
    let button = Button::new(words.use_color.clone())
        .variant(ButtonVariant::Contrast)
        .press_on_return(true)
        .on_press(uses)
        .build(draw.kit)
        .key(draw.key(&format!("{part}/use")));
    let error = wrong.then(|| draw.quiet(error).role("alert").color(draw.kit.c.danger.fg));
    col()
        .w_full()
        .gap(draw.layout.space.related)
        .child(input)
        .children(error)
        .child(button)
}
