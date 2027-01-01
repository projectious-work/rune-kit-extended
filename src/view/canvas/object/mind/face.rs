//! What a mind map looks like: its lines, its topics, and what the user does with them.

use rune::{Align, Color, El, Key, KeyEvent, Tx, el, text, text_input};

use super::act::{Act, Shown};
use super::gauge::CHIP;
use super::{Link, line};
use crate::model::canvas::{CanvasColor, Hue, MindFlow, MindSpot, Topic, mind_link};
use crate::view::canvas::object::Setting;
use crate::view::canvas::paint::Colors;
use crate::view::render::writable;
use crate::view::render::{Over, over};
use crate::view::tokens::{contrast, measures, overline};

/// The room between a topic and the line that says that it is chosen.
const AROUND: f32 = 3.0;
/// How well one sees the topic that is dragged.
const HELD: f32 = 0.75;
/// The room between the pointer and the topic that is dragged.
const BESIDE: f32 = 6.0;

/// The place of the number of hidden topics, at the outer end of a topic that has some.
pub(super) fn sign_of(spot: &MindSpot, flow: MindFlow) -> Option<[f32; 4]> {
    let [x, y, w, h] = spot.area;
    let left = spot.left && flow == MindFlow::Both;
    let x = if left { x } else { x + w - CHIP };
    (spot.hidden > 0).then_some([x, y, CHIP, h])
}

/// The colors of a topic: its area, if it has one, its letters, and the line that leads to it.
struct Face {
    area: Option<Color>,
    letters: Color,
    line: Color,
}

/// The better one of the colors of the text and the ground on an area.
fn readable(colors: &Colors, area: Color) -> Color {
    let text = colors.ink(CanvasColor::Named(Hue::Ink));
    if contrast(text, area) >= contrast(colors.ground, area) {
        text
    } else {
        colors.ground
    }
}

fn face(spot: &MindSpot, setting: &Setting<'_>, colors: &Colors) -> Face {
    let own = spot.color.unwrap_or(setting.look.ink);
    let line = colors.ink(own);
    let area = match (spot.way.len(), setting.look.fill, spot.color) {
        (0, Some(fill), None) => Some(colors.area(fill)),
        (0, ..) => Some(line),
        (1, ..) => Some(colors.area(own)),
        _ => None,
    };
    let text = colors.ink(CanvasColor::Named(Hue::Ink));
    Face {
        area,
        letters: area.map_or(text, |area| readable(colors, area)),
        line,
    }
}

/// All parts of a map in its own points.
pub(super) fn parts<S: 'static>(
    shown: &Shown<'_>,
    setting: &Setting<'_>,
    link: &Link<S>,
) -> Vec<El> {
    let colors = Colors::new(setting.kit, None);
    let state = &setting.state.mind;
    let held = state.drag.as_ref().filter(|held| held.by.is_some());
    let faces: Vec<Face> = (shown.places.spots.iter())
        .map(|spot| face(spot, setting, &colors))
        .collect();
    let mut lines = Vec::new();
    for (spot, face) in shown.places.spots.iter().zip(&faces) {
        if let Some(before) = spot.before.map(|at| &shown.places.spots[at]) {
            let way = mind_link(before, spot, shown.mind.flow);
            lines.push(Over::Line(way, false, setting.look.width, face.line));
        }
    }
    let mut parts = vec![over(format!("{}/lines", link.key), lines)];
    for (spot, face) in shown.places.spots.iter().zip(&faces) {
        let Some(topic) = shown.mind.get(&spot.way) else {
            continue;
        };
        let writes = state.writing.as_ref().is_some_and(|w| w.way == spot.way);
        let mut one = drawn(topic, spot, face, setting, link, shown.mind.flow, writes);
        if setting.live {
            let chosen = state.at == spot.way;
            one = one
                .key(link.topic(&spot.way))
                .role("treeitem")
                .label(topic.text.clone())
                .level(spot.way.len() as u32 + 1)
                .a11y_selected(chosen);
            if !topic.topics.is_empty() {
                one = one.expanded(!topic.folded);
            }
            if chosen && held.is_none() {
                parts.push(ring(spot, link, colors.tokens.chosen, setting));
            }
        }
        if held.is_some_and(|held| spot.way.starts_with(&held.way)) {
            one = one.opacity(1.0 - HELD);
        }
        parts.push(one);
        if writes && setting.live {
            parts.extend(field(topic, spot, face, setting, link));
        }
    }
    if let Some(held) = held
        && let Some(by) = held.by
    {
        let at = shown.places.spots.iter().zip(&faces);
        if let Some((spot, face)) = at.into_iter().find(|(spot, _)| spot.way == held.way)
            && let Some(topic) = shown.mind.get(&spot.way)
        {
            let mut spot = spot.clone();
            // It hangs below the pointer, so that the place where it goes can be seen.
            spot.area[0] += by[0] + BESIDE;
            spot.area[1] += by[1] + spot.area[3] / 2.0 + BESIDE;
            let ghost = drawn(topic, &spot, face, setting, link, shown.mind.flow, false);
            let ghost = match face.area {
                Some(_) => ghost,
                None => ghost
                    .fill(colors.ground)
                    .border(measures(setting.kit).shape.line, face.line),
            };
            parts.push(ghost.opacity(HELD).a11y_hidden());
        }
        if let Some(drop) = &held.drop {
            let strong = 2.0 * line(setting.kit);
            let color = colors.tokens.chosen;
            match drop.mark {
                Some(ends) => parts.push(over(
                    format!("{}/mark", link.key),
                    vec![Over::Line(ends.to_vec(), false, strong, color)],
                )),
                None => {
                    let below = shown.places.spot(&drop.below);
                    parts.extend(below.map(|spot| ring(spot, link, color, setting)));
                }
            }
        }
    }
    parts
}

/// The line around a topic that is chosen, or that would take what is dragged.
fn ring<S>(spot: &MindSpot, link: &Link<S>, color: Color, setting: &Setting<'_>) -> El {
    let [x, y, w, h] = spot.area;
    let shape = measures(setting.kit).shape;
    el().key(format!("{}/ring", link.key))
        .absolute(x - AROUND, y - AROUND)
        .size(w + 2.0 * AROUND, h + 2.0 * AROUND)
        .radius(shape.panel)
        .border(shape.line_strong, color)
        .a11y_hidden()
}

fn drawn<S>(
    topic: &Topic,
    spot: &MindSpot,
    face: &Face,
    setting: &Setting<'_>,
    link: &Link<S>,
    flow: MindFlow,
    writes: bool,
) -> El {
    let [x, y, w, h] = spot.area;
    let level = spot.way.len();
    let [across, down] = link.gauge.pad(level);
    let shape = measures(setting.kit).shape;
    let mut one = el().absolute(x, y).size(w, h).radius(shape.control);
    if let Some(area) = face.area {
        one = one.fill(area);
    }
    let sign = sign_of(spot, flow);
    let chip = if sign.is_some() { CHIP } else { 0.0 };
    let before = if sign.is_some_and(|area| area[0] <= x) {
        chip
    } else {
        0.0
    };
    if !writes {
        // A topic without a text says what belongs there.
        let (words, color) = if topic.text.is_empty() {
            let quiet = face.letters.alpha(0.7);
            (link.messages.topic.clone(), quiet)
        } else {
            (writable(&topic.text), face.letters)
        };
        one = one.child(
            text(words)
                .font(link.gauge.style(level))
                .color(color)
                .wrap()
                .align(if level == 0 {
                    Align::Center
                } else {
                    Align::Start
                })
                .absolute(before + across, down)
                .size(w - chip - 2.0 * across, h - 2.0 * down)
                .a11y_hidden(),
        );
    }
    if let Some([left, ..]) = sign {
        let style = overline(setting.kit);
        let high = style.line_px();
        one = one.child(
            text(spot.hidden.to_string())
                .font(style)
                .color(face.area.map_or(face.line, |_| face.letters))
                .align(Align::Center)
                .absolute(left - x + 3.0, (h - high) / 2.0 - 1.0)
                .size(CHIP - 8.0, high + 2.0)
                .radius(shape.small)
                .border(shape.line, face.area.map_or(face.line, |_| face.letters))
                .a11y_hidden(),
        );
    }
    one
}

/// The field over the topic that is being written.
fn field<S: 'static>(
    topic: &Topic,
    spot: &MindSpot,
    face: &Face,
    setting: &Setting<'_>,
    link: &Link<S>,
) -> Option<El> {
    let writing = setting.state.mind.writing.as_ref()?;
    let level = spot.way.len();
    let [x, y, w, h] = spot.area;
    let [across, down] = link.gauge.pad(level);
    let chip = if topic.folded { CHIP } else { 0.0 };
    let [edits, types, keys, blurs] = std::array::from_fn(|_| link.clone());
    let own = writing.way.clone();
    Some(
        text_input(&writing.edit, link.gauge.style(level))
            .key(link.field())
            .label(link.messages.topic.clone())
            .placeholder(link.messages.topic.clone(), face.letters.alpha(0.7))
            .color(face.letters)
            .align(if level == 0 {
                Align::Center
            } else {
                Align::Start
            })
            .absolute(x + across, y + down)
            .w(w - chip - 2.0 * across)
            .min_h(h - 2.0 * down)
            .return_inserts_newline(true)
            .indent_with_tab(false)
            .on_edit_opt(move |s: &mut S| {
                let state = &mut (edits.object.state_mut)(s).mind;
                state.writing.as_mut().map(|w| &mut w.edit)
            })
            .on_input_change(move |s: &mut S, _| (types.object.state_mut)(s).mind.typed())
            .on_key_preview(move |s: &mut S, event: &KeyEvent, tx: &mut Tx| {
                let act = match event.key {
                    Key::Escape => Act::Done,
                    Key::Enter if !event.mods.shift => Act::Done,
                    Key::Tab if !event.mods.shift => Act::Below,
                    _ => return false,
                };
                keys.run(s, act, tx);
                true
            })
            .on_focus_change(move |s: &mut S, here, tx: &mut Tx| {
                let state = &(blurs.object.state_mut)(s).mind;
                if !here && state.writing.as_ref().is_some_and(|w| w.way == own) {
                    // The focus is where the user went; it must not come back.
                    blurs.settle(s, tx);
                }
            }),
    )
}
