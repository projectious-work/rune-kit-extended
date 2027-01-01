//! How marks look.

use rune::{Align, Cursor, El, KeyEvent, Tx, el, text};
use rune::{Key, TxHandler};
use rune_kit::Kit;

use super::layer::Link;
use super::place::{Look, Spotted, Told};
use super::scene::Area;
use super::state::{Draft, MarksState, Pick};
use super::talk::about;
use crate::model::base::effort::brief;
use crate::model::marks::{Mark, MarkChange, MarkKind};
use crate::view::messages::{MarkMessages, fill};
use crate::view::render::clipped;
use crate::view::tokens::{MarkTokens, caption, measures};

/// A line around several things is drawn as one while it holds at most this much more than they do.
const LOOSE: f32 = 3.0;
/// How much more the color of the chosen mark covers.
const STRONG: f32 = 1.5;
/// The size of a number sign and the least size of something that is pressed, in shares of the size
/// of a control for a finger.
const SIGN: f32 = 0.45;
/// How far a number sign lies over its point, in shares of its size.
const PINNED: f32 = 0.15;
/// The most signs that show.
const SIGNS: usize = 400;

/// A mark that shows, and the boxes of what is marked.
pub(super) struct Placed {
    at: usize,
    boxes: Vec<Area>,
}

/// Where the marks are that show now.
pub(super) fn placed(state: &MarksState, look: &Look<'_>, map: &dyn Told) -> Vec<Placed> {
    let threads = state.list.threads();
    let marks = state.book.marks().iter().zip(threads).enumerate();
    let shown = marks.filter(|(_, (mark, thread))| {
        state.list.shows(thread) || state.active.as_ref() == Some(&mark.id)
    });
    let found = shown.filter_map(|(at, (mark, _))| {
        let mut boxes = Vec::new();
        for spot in &mark.spots {
            if let Spotted::Here(own) = look.spot(spot, map) {
                boxes.extend(own);
            }
        }
        (!boxes.is_empty()).then_some(Placed { at, boxes })
    });
    found.collect()
}

fn size([_, _, w, h]: Area) -> f32 {
    w * h
}

fn union(boxes: &[Area]) -> Option<Area> {
    let mut all = boxes.iter();
    let first = *all.next()?;
    Some(all.fold(first, |[x, y, w, h], [a, b, c, d]| {
        let (left, top) = (x.min(*a), y.min(*b));
        let (right, bottom) = ((x + w).max(a + c), (y + h).max(b + d));
        [left, top, right - left, bottom - top]
    }))
}

/// What is drawn of a mark.
fn shape(kind: MarkKind, tint: u8, boxes: &[Area], strong: bool, kit: &Kit) -> Vec<El> {
    let tokens = kit.ext::<MarkTokens>();
    let layout = measures(kit);
    let tint = usize::from(tint).min(tokens.line.len() - 1);
    let (line, ground) = (tokens.line[tint], tokens.ground[tint]);
    let width = layout.shape.line_strong * if strong { 2.0 } else { 1.0 };
    let at = |[x, y, w, h]: Area| el().absolute(x, y).size(w, h).a11y_hidden();
    let around =
        |[x, y, w, h]: Area, room: f32| at([x - room, y - room, w + 2.0 * room, h + 2.0 * room]);
    let boxes = boxes.iter().copied();
    match kind {
        MarkKind::Pin => Vec::new(),
        MarkKind::Highlight => boxes
            .map(|area| {
                let ground = around(area, layout.space.hairline);
                let color = tokens.ground[tint];
                let more = if strong { STRONG } else { 1.0 };
                ground
                    .radius(layout.shape.small)
                    .fill(color.alpha(color.a * more))
            })
            .collect(),
        // Below the box, because a small page has no room between its letters and that edge.
        MarkKind::Underline => boxes
            .map(|[x, y, w, h]| at([x, y + h, w, width]).fill(line))
            .collect(),
        MarkKind::Frame => boxes
            .map(|area| {
                let fill = ground.alpha(ground.a * 0.5);
                at(area)
                    .border(width, line)
                    .radius(layout.shape.small)
                    .fill(fill)
            })
            .collect(),
        MarkKind::Circle => {
            let boxes: Vec<Area> = boxes.collect();
            let parts: f32 = boxes.iter().copied().map(size).sum();
            let whole = union(&boxes).filter(|area| size(*area) <= parts * LOOSE);
            let rings = whole.map_or(boxes, |whole| vec![whole]);
            let ring = |area: Area| {
                let room = layout.space.related / 2.0 + width;
                let round = (area[3] / 2.0 + room).min(layout.shape.overlay * 2.0);
                around(area, room).border(width, line).radius(round)
            };
            rings.into_iter().map(ring).collect()
        }
    }
}

/// The marks without their signs.
pub(super) fn marks(state: &MarksState, placed: &[Placed], kit: &Kit) -> Vec<El> {
    let marks = state.book.marks();
    let mut out = Vec::new();
    for own in placed {
        let Some(mark) = marks.get(own.at) else {
            continue;
        };
        let strong = state.active.as_ref() == Some(&mark.id);
        out.extend(shape(mark.kind, mark.tint, &own.boxes, strong, kit));
        if mark.kind == MarkKind::Frame && !mark.label.is_empty() {
            out.extend(own.boxes.first().map(|area| label(mark, *area, kit)));
        }
    }
    out
}

/// The label in a frame.
fn label(mark: &Mark, [x, y, w, h]: Area, kit: &Kit) -> El {
    let layout = measures(kit);
    let tokens = kit.ext::<MarkTokens>();
    let room = layout.space.related;
    let label = about(mark, "");
    let words = el()
        .absolute(x + room, y)
        .size((w - 2.0 * room).max(0.0), h)
        .items_center()
        .justify_center()
        .a11y_hidden()
        .child(
            text(label)
                .font(caption(kit))
                .color(tokens.line[usize::from(mark.tint).min(tokens.line.len() - 1)])
                .align(Align::Center)
                .w_full()
                .wrap()
                .max_lines(2),
        );
    clipped(words, 0.0)
}

/// The boxes of what is chosen for the next mark.
pub(super) fn chosen(pick: &Pick, look: &Look<'_>) -> Vec<Area> {
    let Some(at) = look.places.scene.named(&pick.name) else {
        return Vec::new();
    };
    let part = pick
        .part
        .as_ref()
        .and_then(|anchor| look.parts.find(anchor));
    let Some(whole) = look.area(at, part) else {
        return Vec::new();
    };
    let boxes = match (&pick.range, pick.area) {
        (Some(range), _) => match part.filter(|part| !part.words.is_empty()) {
            Some(part) => look.told(at, part, range),
            None => look.lines(at, range.clone()),
        },
        (None, Some(area)) => {
            let base = look.base(at, part).unwrap_or(whole);
            Some(vec![super::scene::within(base, area)])
        }
        (None, None) => Some(vec![whole]),
    };
    let seen = |area| look.places.seen(at, area);
    boxes
        .unwrap_or_default()
        .into_iter()
        .filter_map(seen)
        .collect()
}

/// What is chosen for the next mark, and what the pointer draws.
pub(super) fn draft(state: &MarksState, look: &Look<'_>, kit: &Kit) -> Vec<El> {
    let Draft { picks, drawn, .. } = &state.draft;
    let Some(tool) = state.tool else {
        return Vec::new();
    };
    let layout = measures(kit);
    let tokens = kit.ext::<MarkTokens>();
    let boxes: Vec<Area> = picks.iter().flat_map(|pick| chosen(pick, look)).collect();
    // A point has no form of its own before it is set.
    let kind = if tool == MarkKind::Pin {
        MarkKind::Frame
    } else {
        tool
    };
    let mut out = shape(kind, state.tint(), &boxes, false, kit);
    out.extend(drawn.map(|[x, y, w, h]| {
        let round = if tool == MarkKind::Circle {
            (h / 2.0).min(layout.shape.overlay * 2.0)
        } else {
            layout.shape.small
        };
        el().absolute(x, y)
            .size(w, h)
            .border(layout.shape.line_strong, tokens.drawing)
            .radius(round)
            .a11y_hidden()
    }));
    out
}

/// The numbers of the marks, each a button that opens its comments.
pub(super) fn signs<S: 'static>(
    link: &Link<S>,
    state: &MarksState,
    placed: &[Placed],
    look: &Look<'_>,
    kit: &Kit,
) -> Vec<El> {
    let layout = measures(kit);
    let side = (layout.size.touch * SIGN).round();
    let room = layout.target.max(side);
    let stage = look.places.area(0).unwrap_or_default();
    let mut taken: Vec<[f32; 2]> = Vec::new();
    let mut out = Vec::new();
    for own in placed.iter().take(SIGNS) {
        let (Some(mark), Some([x, y, ..])) =
            (state.book.marks().get(own.at), own.boxes.first().copied())
        else {
            continue;
        };
        let corner = if mark.kind == MarkKind::Pin {
            // The point is at the lower left corner, so that what it is on can be read.
            [x - side * PINNED, y - side * (1.0 - PINNED)]
        } else {
            [x - side, y - side]
        };
        let most = [stage[0] + stage[2] - side, stage[1] + stage[3] - side];
        let mut at = [0, 1].map(|n| corner[n].min(most[n]).max(stage[n]));
        // Signs at one place stand side by side.
        let near = |at: [f32; 2], [a, b]: [f32; 2]| {
            (at[0] - a).abs() < side * 0.8 && (at[1] - b).abs() < side * 0.8
        };
        for _ in 0..8 {
            if !taken.iter().any(|other| near(at, *other)) {
                break;
            }
            at[0] += side;
        }
        taken.push(at);
        out.push(sign(link, state, mark, at, [side, room], kit));
    }
    out
}

fn sign<S: 'static>(
    link: &Link<S>,
    state: &MarksState,
    mark: &Mark,
    [x, y]: [f32; 2],
    [side, room]: [f32; 2],
    kit: &Kit,
) -> El {
    let layout = measures(kit);
    let tokens = kit.ext::<MarkTokens>();
    let messages = kit.ext::<MarkMessages>();
    let line = tokens.line[usize::from(mark.tint).min(tokens.line.len() - 1)];
    let active = state.active.as_ref() == Some(&mark.id);
    let number = mark.number.to_string();
    let kind = super::bar::named(mark.kind, &messages);
    let on = about(mark, &messages.place_only);
    let name = fill(
        &messages.mark,
        &[("number", &number), ("kind", kind), ("about", &on)],
    );
    let mut style = caption(kit);
    style.weight = kit.ty.ui_medium.weight;
    let (ground, ink) = if active {
        (tokens.number, line)
    } else {
        (line, tokens.number)
    };
    let face = el()
        .min_w(side)
        .h(side)
        .px(layout.space.hairline)
        .radius(layout.shape.full)
        .fill(ground)
        .border(
            layout.shape.line_strong,
            if active { line } else { tokens.number },
        )
        .items_center()
        .justify_center()
        .child(text(number).font(style).color(ink).a11y_hidden());
    let (press, keys) = (link.clone(), link.clone());
    let (id, own) = (mark.id.clone(), mark.id.clone());
    let over = (room - side) / 2.0;
    el().key(format!("{}/mark/{}", link.key, mark.id.key_part()))
        .absolute(x - over, y - over)
        .min_w(room)
        .h(room)
        .items_center()
        .justify_center()
        .role("button")
        .label(brief(name))
        .focusable(true)
        .focus_ring(
            layout.shape.line_strong,
            layout.space.hairline,
            kit.c.border_focus,
        )
        .radius(layout.shape.full)
        .cursor(Cursor::Pointer)
        .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            open(&press, s, &id, tx)
        }))
        .on_key(move |s: &mut S, event: &KeyEvent, tx: &mut Tx| {
            let state = keys.get(s);
            match &event.key {
                Key::Enter => open(&keys, s, &own, tx),
                Key::Text(t) if t == " " => open(&keys, s, &own, tx),
                Key::Delete | Key::Backspace if keys.writes(state) => {
                    tx.focus(keys.stage(), true);
                    keys.send(s, MarkChange::Remove(own.clone()), None, tx);
                }
                _ => return false,
            }
            true
        })
        .child(face)
}

/// Opens the comments of a mark.
fn open<S: 'static>(link: &Link<S>, s: &mut S, mark: &crate::model::base::Id, tx: &mut Tx) {
    let state = link.get_mut(s);
    state.choose(Some(mark.clone()));
    state.listed = true;
    state.list.show(mark, tx);
    link.opened(s, mark, tx);
}
