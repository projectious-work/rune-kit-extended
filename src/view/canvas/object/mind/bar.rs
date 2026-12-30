//! The buttons above a mind map while the user is in it. They keep their size at every scale.

use rune::{Anim, Drag, El, Icon, Key, KeyEvent, Tx, col, el, row};
use rune_kit::headless::{RadioGroup, RadioItem};
use rune_kit::{IconButton, IconButtonVariant};

use super::Link;
use super::act::Act;
use crate::model::canvas::{CanvasColor, Hue, Mind, MindFlow};
use crate::view::canvas::object::Setting;
use crate::view::canvas::paint::Colors;
use crate::view::messages::CanvasLookMessages;
use crate::view::tokens::measures;

/// The least size of a button.
const SIDE: f32 = 32.0;

macro_rules! sign {
    ($id:ident, $name:literal, $path:literal) => {
        static $id: Icon = Icon {
            name: $name,
            view: 16.0,
            body: concat!(
                r#"<path d=""#,
                $path,
                r#"" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#
            ),
        };
    };
}

sign!(
    BELOW,
    "mind-below",
    "M1.5 5.5H7V10.5H1.5ZM7 8H9.5M12 5.5V10.5M9.5 8H14.5"
);
sign!(
    BESIDE,
    "mind-beside",
    "M3 2.5H13V6.5H3ZM8 9V14M5.5 11.5H10.5"
);
sign!(
    FOLD,
    "mind-fold",
    "M1.5 6H6V10H1.5ZM6 8H9M12 5.8A2.2 2.2 0 1 1 11.99 5.8M11 8H13"
);
sign!(
    REMOVE,
    "mind-remove",
    "M3 4.5H13M6.5 4.5V3H9.5V4.5M4.3 4.5L5 13H11L11.7 4.5M6.8 7V10.6M9.2 7V10.6"
);
sign!(
    RIGHT,
    "mind-right",
    "M1.5 6H5.5V10H1.5ZM5.5 8H8M8 3.5V12.5M8 3.5H10M8 12.5H10M10.5 2H14.5V5H10.5ZM10.5 11H14.5V14H10.5Z"
);
sign!(
    BOTH,
    "mind-both",
    "M6 6H10V10H6ZM10 8H12.5M6 8H3.5M12.5 5.5V10.5M3.5 5.5V10.5M12.5 5.5H14.5M12.5 10.5H14.5M3.5 5.5H1.5M3.5 10.5H1.5"
);
sign!(
    DOWN,
    "mind-down",
    "M6 1.5H10V5.5H6ZM8 5.5V8M3.5 8H12.5M3.5 8V10M12.5 8V10M2 10.5H5V14.5H2ZM11 10.5H14V14.5H11Z"
);
sign!(CHECK, "mind-check", "M3.5 8.5L6.5 11.5L12.5 4.8");
sign!(
    COLOR,
    "mind-color",
    "M8 2C5.6 5 4 7 4 9.5A4 4 0 0 0 12 9.5C12 7 10.4 5 8 2ZM6.2 9.6A1.9 1.9 0 0 0 8 11.5"
);
sign!(NONE, "mind-no-color", "M3 13L13 3");

/// The key of the first button.
pub(super) fn first(key: &str) -> String {
    format!("{key}/bar/below")
}

struct Bar<'a, S> {
    setting: &'a Setting<'a>,
    link: &'a Link<S>,
    side: f32,
}

impl<S: 'static> Bar<'_, S> {
    fn button(
        &self,
        part: &str,
        sign: &'static Icon,
        name: &str,
        (on, off): (Option<bool>, bool),
        press: impl Fn(&mut S, &mut Tx) + 'static,
    ) -> El {
        let kit = self.setting.kit;
        let mut button = IconButton::new(sign)
            .variant(IconButtonVariant::Ghost)
            .help(name.to_owned())
            .press_on_return(true)
            .aria_disabled(off);
        if let Some(on) = on {
            button = button.pressed(on);
        }
        let button = button
            .on_press(press)
            .build(kit)
            .size(self.side, self.side)
            .key(format!("{}/bar/{part}", self.link.key))
            .label(name.to_owned());
        if on == Some(true) {
            // The kit alone hardly shows that a switch is on.
            button.border(measures(kit).shape.line_strong, kit.c.border_focus)
        } else {
            button
        }
    }

    fn act(&self, part: &str, sign: &'static Icon, name: &str, off: bool, press: Act) -> El {
        let link = self.link.clone();
        self.button(part, sign, name, (None, off), move |s, tx| {
            link.run(s, press.clone(), tx);
        })
    }

    fn colors(&self, mind: &Mind) -> El {
        let (kit, link) = (self.setting.kit, self.link);
        let names = kit.ext::<CanvasLookMessages>();
        let colors = Colors::new(kit, None);
        let at = &self.setting.state.mind.at;
        let now = mind.get(at).and_then(|topic| topic.color);
        let shape = measures(kit).shape;
        let all: Vec<Option<Hue>> = std::iter::once(None)
            .chain(Hue::ALL.into_iter().map(Some))
            .collect();
        let chosen = all
            .iter()
            .position(|hue| hue.map(CanvasColor::Named) == now);
        let items: Vec<RadioItem> = all
            .iter()
            .enumerate()
            .map(|(at, hue)| {
                let name = match hue {
                    None => &link.messages.no_color,
                    Some(Hue::Ink) => &names.color_ink,
                    Some(Hue::Gray) => &names.color_gray,
                    Some(Hue::Red) => &names.color_red,
                    Some(Hue::Orange) => &names.color_orange,
                    Some(Hue::Yellow) => &names.color_yellow,
                    Some(Hue::Green) => &names.color_green,
                    Some(Hue::Teal) => &names.color_teal,
                    Some(Hue::Blue) => &names.color_blue,
                    Some(Hue::Violet) => &names.color_violet,
                };
                let ink = hue.map(|hue| colors.ink(CanvasColor::Named(hue)));
                let on = hue.map(CanvasColor::Named) == now;
                let sign = match (on, hue) {
                    (true, Some(_)) => Some(&CHECK),
                    (_, None) => Some(&NONE),
                    _ => None,
                };
                let mut dot = row()
                    .size(20.0, 20.0)
                    .items_center()
                    .justify_center()
                    .radius(shape.full)
                    .border(shape.line, ink.unwrap_or(kit.c.border_strong));
                if let Some(ink) = ink {
                    dot = dot.fill(ink);
                }
                if let Some(sign) = sign {
                    let color = if ink.is_some() {
                        colors.ground
                    } else {
                        kit.c.icon_base
                    };
                    dot = dot.child(rune::icon(sign, 14.0).color(color));
                }
                let face = row()
                    .key(format!("{}/bar/colors/{at}", link.key))
                    .size(self.side, self.side)
                    .items_center()
                    .justify_center()
                    .radius(shape.control)
                    .focus_ring(measures(kit).focus_width, shape.line, kit.c.border_focus)
                    .child(dot);
                RadioItem::new(at.to_string(), name.clone()).visual(face.help(name.clone()))
            })
            .collect();
        let takes = link.clone();
        let hues = all.clone();
        RadioGroup::new(format!("{}/bar/colors", link.key))
            .container(row().w_full().flex_wrap().gap(measures(kit).space.hairline))
            .items(items)
            .label(link.messages.color.clone())
            .selected_opt(chosen)
            .on_select_tx(move |s: &mut S, at, _: &str, tx: &mut Tx| {
                takes.run(s, Act::Paint(hues.get(at).copied().flatten()), tx);
            })
            .build()
    }
}

/// The buttons for the chosen topic and for the map.
fn buttons<S: 'static>(bar: &Bar<'_, S>, mind: &Mind) -> Vec<El> {
    let link = bar.link;
    let state = &bar.setting.state.mind;
    let messages = &link.messages;
    let topic = mind.get(&state.at);
    let leaf = topic.is_none_or(|topic| topic.topics.is_empty());
    let folded = topic.is_some_and(|topic| topic.folded);
    let fold = if folded {
        &messages.unfold
    } else {
        &messages.fold
    };
    let shows = link.clone();
    let mut buttons = vec![
        bar.act("below", &BELOW, &messages.add_below, false, Act::Below),
        bar.act(
            "beside",
            &BESIDE,
            &messages.add_beside,
            state.at.is_empty(),
            Act::Beside,
        ),
        bar.act("fold", &FOLD, fold, leaf, Act::Fold),
        bar.act(
            "remove",
            &REMOVE,
            &messages.remove,
            state.at.is_empty(),
            Act::Remove,
        ),
        bar.button(
            "color",
            &COLOR,
            &messages.color,
            (Some(state.colors), false),
            move |s, _| {
                let state = &mut (shows.object.state_mut)(s).mind;
                state.colors = !state.colors;
            },
        ),
    ];
    for (flow, sign, name) in [
        (MindFlow::Right, &RIGHT, &messages.flow_right),
        (MindFlow::Both, &BOTH, &messages.flow_both),
        (MindFlow::Down, &DOWN, &messages.flow_down),
    ] {
        let takes = link.clone();
        let part = format!("flow-{}", name_of(flow));
        let on = Some(mind.flow == flow);
        buttons.push(bar.button(&part, sign, name, (on, false), move |s, tx| {
            takes.run(s, Act::Flow(flow), tx);
        }));
    }
    buttons
}

/// The number of buttons in a row of the bar, where it is all in one row.
const ACTS: u8 = 8;
/// The number of colors.
const COLORS: u8 = 10;

/// The buttons, in the view above the map, or at its upper edge where there is no room above.
pub(super) fn bar<S: 'static>(mind: &Mind, setting: &Setting<'_>, link: &Link<S>) -> El {
    let kit = setting.kit;
    let layout = measures(kit);
    let state = &setting.state.mind;
    let bar = Bar {
        setting,
        link,
        side: layout.target.max(SIDE),
    };
    let stand = setting.state.stand.get();
    let gap = layout.space.hairline;
    let pad = layout.space.control;
    let margin = layout.space.related;
    // A narrow view gets two even rows in place of one.
    let room = stand.view[0] - 2.0 * (margin + pad);
    let width = |many: f32| many * (bar.side + gap) - gap;
    let split = |many: u8| match f32::from(many) {
        all if width(all) <= room => [all, 1.0],
        all => [all / 2.0, 2.0],
    };
    let ([acts, mut rows], [hues, more]) = (split(ACTS), split(COLORS));
    let mut lines = vec![
        row()
            .key(format!("{}/bar/acts", link.key))
            .gap(gap)
            .flex_wrap()
            .w(width(acts))
            .children(buttons(&bar, mind)),
    ];
    let mut wide = width(acts);
    if state.colors {
        let line = row().key(format!("{}/bar/hues", link.key)).w(width(hues));
        lines.push(line.child(bar.colors(mind)));
        rows += more;
        wide = wide.max(width(hues));
    }
    let size = [wide + 2.0 * pad, width(rows) + 2.0 * pad];
    let most = (stand.view[0] - size[0] - margin).max(margin);
    let above = stand.at[1] - size[1] - 2.0 * margin;
    let place = [stand.at[0].clamp(margin, most), above.max(margin)];
    let [left, top] = [0, 1].map(|i| (place[i] - stand.at[i]) / stand.zoom);
    let back = link.clone();
    let panel = col()
        .key(format!("{}/bar", link.key))
        .role("toolbar")
        .label(link.messages.toolbar.clone())
        .size(size[0], size[1])
        .px(pad)
        .py(pad)
        .gap(gap)
        .radius(layout.shape.panel)
        .fill(kit.c.bg_base)
        .border(layout.shape.line, kit.c.border_base)
        // A press between the buttons is none on the canvas.
        .on_drag(|_: &mut S, _: &mut Drag, _| {})
        .on_key(move |s: &mut S, event: &KeyEvent, tx| {
            let ends = event.key == Key::Escape;
            if ends {
                (back.object.state_mut)(s).mind.colors = false;
                tx.focus(back.tree(), false);
            }
            ends
        })
        .children(lines);
    el().absolute(left, top)
        .size(size[0], size[1])
        .origin(0.0, 0.0)
        .scale(1.0 / stand.zoom)
        .scale_motion(Anim::INSTANT)
        .child(panel)
}

fn name_of(flow: MindFlow) -> &'static str {
    match flow {
        MindFlow::Right => "right",
        MindFlow::Both => "both",
        MindFlow::Down => "down",
    }
}
