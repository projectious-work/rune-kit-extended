//! Choosing what gets a mark with the pointer.

use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;

use rune::{Cursor, Drag, El, LiveRegion, Phase, Tx, el};
use rune_kit::Kit;

use super::keys;
use super::layer::{Link, Sight};
use super::map::MarkPart;
use super::place::{Look, whole_words};
use super::scene::{Area, holds, middle, share, shared, within};
use super::state::{Caret, Draft, MarksState, Pick};
use crate::model::marks::{
    MARK_SPOTS, MARK_TEXT, Mark, MarkAnchor, MarkChange, MarkKind, MarkSpot, MarkWords,
};
use crate::view::messages::{MarkMessages, fill};
use crate::view::tokens::measures;

/// A pointer that moved less than this, in points, pressed.
const STILL: f32 = 5.0;
/// Something is inside a circle as a whole if this much of it is.
const MOST: f32 = 0.85;
/// Two things have the same size if one has this much of the other.
const SAME: f32 = 0.9;
/// A short text is chosen as a whole by a press in it, in bytes.
const SHORT: usize = 60;
/// A place on something with several texts is about them if they are no longer than this, in bytes.
const NEAR: usize = 200;
/// The most lines of texts that one circle looks at.
const LINES: usize = 300;

fn is_words(kind: MarkKind) -> bool {
    matches!(kind, MarkKind::Underline | MarkKind::Highlight)
}

/// Puts the keyboard to the tool that the user took.
pub(super) fn taken<S: 'static>(link: &Link<S>, s: &mut S, tx: &mut Tx) {
    if link.get(s).tool.is_some() {
        tx.focus(link.surface(), tx.by_keys());
    }
}

/// What takes the pointer and the keys while a tool is used.
pub(super) fn surface<S: 'static>(link: &Link<S>, tool: MarkKind, kit: &Kit) -> El {
    let messages = kit.ext::<MarkMessages>();
    let layout = measures(kit);
    let help = match tool {
        MarkKind::Pin => &messages.help_press,
        MarkKind::Circle | MarkKind::Frame => &messages.help_draw,
        MarkKind::Underline | MarkKind::Highlight => &messages.help_words,
    };
    let (drags, typed) = (link.clone(), link.clone());
    let words = Said::new(&messages);
    let (drag_words, key_words) = (words.clone(), words);
    let name = super::bar::named(tool, &messages).to_owned();
    el().key(link.surface())
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .hit()
        // The content scrolls as before.
        .wheel_passes_below()
        .role("application")
        .label(name)
        .description(format!("{help} {}", messages.help_keys))
        .focusable(true)
        .focus_ring(layout.focus_width, -layout.focus_width, kit.c.border_focus)
        .cursor(if is_words(tool) {
            Cursor::Text
        } else {
            Cursor::Crosshair
        })
        .on_drag(move |s: &mut S, drag: &mut Drag, tx: &mut Tx| {
            dragged(&drags, s, tool, drag, &drag_words, tx);
        })
        .on_key(move |s: &mut S, event, tx| keys::pressed(&typed, s, event, &key_words, tx))
}

/// What the layer says aloud.
#[derive(Clone)]
pub(super) struct Said {
    pub(super) nothing: Rc<str>,
    /// A mark was made, with a place for its number.
    pub(super) made: Rc<str>,
}

impl Said {
    fn new(messages: &MarkMessages) -> Said {
        Said {
            nothing: messages.nothing.as_str().into(),
            made: messages.made.as_str().into(),
        }
    }
}

fn dragged<S: 'static>(
    link: &Link<S>,
    s: &mut S,
    tool: MarkKind,
    drag: &Drag,
    said: &Said,
    tx: &mut Tx,
) {
    let state = link.get_mut(s);
    if drag.cancelled() {
        state.draft = Draft::default();
        return;
    }
    if state.draft.ready {
        return;
    }
    let (from, to) = ([drag.start_x, drag.start_y], [drag.x, drag.y]);
    let window = drag.window_point();
    let ends = drag.phase == Phase::Up;
    let still = (to[0] - from[0]).abs().max((to[1] - from[1]).abs()) < STILL;
    if is_words(tool) {
        if drag.phase == Phase::Down {
            state.draft = Draft::default();
        }
        // A press means the word below it, and a longer way also begins beside a text.
        let hit = if still && ends {
            Reach::Exact
        } else {
            Reach::Near
        };
        written(link, [from, to], window, (hit, ends), said, tx);
        return;
    }
    if tool != MarkKind::Pin && !still {
        let drawn = boxed(from, to);
        state.draft = Draft {
            drawn: Some(drawn),
            ..Draft::default()
        };
        if ends {
            drawn_around(link, tool, drawn, said, tx);
        }
    } else if ends {
        pressed(link, tool, to, window, said, tx);
    }
}

/// The part with words of its own at a point, and the byte there.
fn told_at(sight: &Sight, link_stage: &str, at: [f32; 2], near: bool) -> Option<Caret> {
    let places = sight.places(link_stage);
    let parts = sight
        .parts
        .shown()
        .filter(|(_, part)| !part.words.is_empty());
    let mut found = parts.filter_map(|(piece, part)| {
        let whole = places.area(piece)?;
        let whole = part.area.map_or(whole, |area| within(whole, area));
        (holds(whole, at) && places.visible(piece).is_some_and(|seen| holds(seen, at)))
            .then_some((piece, part, whole))
    });
    let (piece, part, whole) = found.next()?;
    let far = |area: Area| {
        let [x, y, w, h] = within(whole, area);
        let out = |v: f32, low: f32, size: f32| (low - v).max(v - low - size).max(0.0);
        // A word in the same line is nearer than one in the line above.
        out(at[0], x, w) + out(at[1], y, h) * 8.0
    };
    let words = part.words.iter();
    let word = words.min_by(|a, b| far(a.1).total_cmp(&far(b.1)))?;
    if !near && far(word.1) > STILL {
        return None;
    }
    let [x, _, w, _] = within(whole, word.1);
    Some(Caret {
        name: Rc::clone(&sight.scene.pieces.get(piece)?.name),
        part: Some(part.anchor.clone()),
        byte: if at[0] > x + w / 2.0 {
            word.0.end
        } else {
            word.0.start
        },
    })
}

/// How far from a text a point still means it.
#[derive(Clone, Copy, PartialEq)]
enum Reach {
    Exact,
    Near,
}

/// The box between two points.
fn boxed([a, b]: [f32; 2], [c, d]: [f32; 2]) -> Area {
    [a.min(c), b.min(d), (c - a).abs(), (d - b).abs()]
}

/// Whether a point is on something in which no words can be chosen, such as a picture or a scanned
/// page. There a place is marked.
fn wordless(sight: &Sight, stage: &str, at: [f32; 2]) -> bool {
    let Some(pick) = under(sight, stage, at) else {
        return false;
    };
    let scene = &sight.scene;
    let piece = scene.named(&pick.name).filter(|at| *at > 0);
    let bare = piece.is_some_and(|at| scene.texts(at).next().is_none());
    let part = pick.part.as_ref().and_then(|own| sight.parts.find(own));
    let scaled = pick.part.is_none() && piece.is_some_and(|at| measured(sight, at).is_some());
    let text = piece.and_then(|at| scene.pieces.get(at)?.writing.as_ref());
    (bare || scaled && text.is_none())
        && part.is_none_or(|part| part.words.is_empty() && !part.flowing)
}

/// The element around one that has parts by whose units places in it are measured.
fn measured(sight: &Sight, at: usize) -> Option<usize> {
    let units = |at: &usize| sight.parts.of(*at).any(|(_, part)| part.unit.is_some());
    sight.scene.around(at).find(units)
}

/// A place in an element, as a place at the nearest part whose unit measures it, if there is one.
fn in_units(sight: &Sight, stage: &str, pick: Pick, drawn: Area) -> Pick {
    let places = sight.places(stage);
    let at = sight.scene.named(&pick.name);
    let at = at.and_then(|at| measured(sight, at));
    let Some((at, whole)) = at.and_then(|at| Some((at, places.area(at)?))) else {
        return pick;
    };
    let [x, y] = middle(drawn);
    let units = sight.parts.of(at).filter_map(|(_, part)| {
        let unit = within(whole, part.unit?);
        let [left, top, w, h] = part.area.map_or(unit, |area| within(whole, area));
        let out = |v: f32, low: f32, size: f32| (low - v).max(v - low - size).max(0.0);
        let far = out(x, left, w).hypot(out(y, top, h));
        Some(((far, w * h), unit, part))
    });
    let nearer = |a: &(f32, f32), b: &(f32, f32)| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1));
    match units.min_by(|a, b| nearer(&a.0, &b.0)) {
        Some((_, unit, part)) => Pick {
            name: Rc::clone(&sight.scene.pieces[at].name),
            part: Some(part.anchor.clone()),
            area: Some(share(unit, drawn)),
            ..pick
        },
        None => pick,
    }
}

/// Where a view zooms, a place belongs to what the view says is there, and not to an element that may go
/// when the user zooms, such as the name of a country on a map.
fn owned<S: 'static>(link: &Link<S>, s: &S, sight: &Sight, pick: Pick, drawn: Area) -> Pick {
    let places = sight.places(&link.stage());
    let at = sight.scene.named(&pick.name);
    let at = at.and_then(|at| measured(sight, at));
    let Some((at, whole)) = at.and_then(|at| Some((at, places.area(at)?))) else {
        return pick;
    };
    if pick.range.is_some() {
        return pick;
    }
    let point = middle(drawn);
    // A name beside a thing means the thing.
    let name = sight.scene.named(&pick.name);
    let name = name.and_then(|name| sight.scene.pieces.get(name)?.writing.as_ref());
    let named = |part: &&MarkPart| name.is_some_and(|name| name.text == part.text);
    let named = sight.parts.of(at).map(|(_, part)| part).find(named);
    let own = named.or_else(|| owner(link, s, sight, at, point));
    let own = own.or_else(|| {
        let parts = sight.parts.of(at).map(|(_, part)| part);
        let sized = parts.filter_map(|part| {
            let area = part.area.map_or(whole, |area| within(whole, area));
            holds(area, point).then_some((area[2] * area[3], part))
        });
        let own = sized.min_by(|a, b| a.0.total_cmp(&b.0)).map(|own| own.1);
        own.filter(|_| pick.part.is_none())
    });
    let own = own.or_else(|| sight.parts.find(pick.part.as_ref()?));
    let Some(part) = own else {
        return pick;
    };
    let unit = part.unit.or(part.area);
    let unit = unit.map_or(whole, |unit| within(whole, unit));
    Pick {
        name: Rc::clone(&sight.scene.pieces[at].name),
        part: Some(part.anchor.clone()),
        range: None,
        area: pick.area.map(|_| share(unit, drawn)),
    }
}

/// What the view says that a point in one of its elements belongs to.
fn owner<'a, S: 'static>(
    link: &Link<S>,
    s: &S,
    sight: &'a Sight,
    at: usize,
    point: [f32; 2],
) -> Option<&'a MarkPart> {
    let whole = sight.places(&link.stage()).area(at)?;
    let key = sight.parts.of(at).next()?.1.keys.last()?;
    let [x, y, ..] = share(whole, [point[0], point[1], 0.0, 0.0]);
    sight.parts.find(&link.owner(s, key, [x, y])?.anchor)
}

/// Whether the view has a say about what a point belongs to.
fn has_owner<S: 'static>(link: &Link<S>, s: &S, sight: &Sight, point: [f32; 2]) -> bool {
    let at = under(sight, &link.stage(), point);
    let at = at.and_then(|pick| sight.scene.named(&pick.name));
    let at = at.and_then(|at| measured(sight, at));
    at.is_some_and(|at| owner(link, s, sight, at, point).is_some())
}

/// Whether a point is on a text that is laid out anew at each width, where only words have a place.
/// A picture in such a text has places of its own.
fn flows(sight: &Sight, stage: &str, at: [f32; 2]) -> bool {
    let scene = &sight.scene;
    let Some(pick) = under(sight, stage, at) else {
        return false;
    };
    let Some(piece) = scene.named(&pick.name) else {
        return false;
    };
    let own = |at: usize| sight.parts.of(at).any(|(_, part)| part.flowing);
    let text = scene
        .pieces
        .get(piece)
        .is_some_and(|piece| piece.writing.is_some());
    own(piece) || text && scene.around(piece).any(own)
}

/// The pointer chooses words.
fn written<S: 'static>(
    link: &Link<S>,
    [start, at]: [[f32; 2]; 2],
    window: [f32; 2],
    (reach, ends): (Reach, bool),
    said: &Said,
    tx: &mut Tx,
) {
    let own = link.clone();
    let said = said.clone();
    let hit = Rc::new(RefCell::new(None));
    let found = Rc::clone(&hit);
    tx.text_at_in(
        link.content(),
        window[0],
        window[1],
        reach == Reach::Near,
        move |_: &mut S, text, _| {
            found.replace(text);
        },
    );
    own.sighted(tx, move |link, s, sight, tx| {
        if wordless(&sight, &link.stage(), start) {
            let drawn = boxed(start, at);
            let found = (ends && reach == Reach::Near)
                .then(|| around(&sight, &link.stage(), drawn))
                .flatten();
            let found = found.map(|pick| owned(link, s, &sight, pick, drawn));
            let state = link.get_mut(s);
            state.draft.drawn = Some(drawn);
            state.draft.picks = found.into_iter().collect();
            if ends {
                finish_choice(state, &said, tx);
            }
            return;
        }
        let told = told_at(&sight, &link.stage(), at, reach == Reach::Near);
        let caret = told.or_else(|| {
            let hit = hit.take()?;
            let piece = sight.scene.pieces.get(sight.scene.at_path(hit.path())?)?;
            piece.writing.as_ref()?;
            Some(Caret {
                name: Rc::clone(&piece.name),
                part: None,
                byte: hit.offset(),
            })
        });
        let state = link.get_mut(s);
        let Some(caret) = caret else {
            if ends {
                if reach == Reach::Exact {
                    state.draft = Draft::default();
                }
                finish_choice(state, &said, tx);
            }
            return;
        };
        let from = state
            .draft
            .from
            .get_or_insert_with(|| caret.clone())
            .clone();
        state.draft.picks = between(&sight, &from, &caret);
        if ends {
            finish_choice(state, &said, tx);
        }
    });
}

/// The choice is complete, and becomes a mark if there is one.
fn finish_choice(state: &mut MarksState, said: &Said, tx: &mut Tx) {
    if state.draft.picks.is_empty() {
        state.draft = Draft::default();
        tx.announce(said.nothing.to_string(), LiveRegion::Polite);
    } else {
        state.draft.drawn = None;
        state.draft.ready = true;
        state.draft.made = Some(Rc::clone(&said.made));
    }
}

/// Everything with a text, in the order in which it stands: elements, and parts with words.
pub(super) fn texts(sight: &Sight) -> Vec<(Rc<str>, Option<MarkAnchor>, Rc<str>)> {
    let mut out: Vec<(Rc<str>, Option<MarkAnchor>, Rc<str>)> = Vec::new();
    for (n, piece) in sight.scene.pieces.iter().enumerate() {
        let own = sight.parts.of(n);
        let told = own.filter(|(_, part)| !part.words.is_empty());
        let told = told.map(|(_, part)| {
            let text = Rc::clone(&part.text);
            (Rc::clone(&piece.name), Some(part.anchor.clone()), text)
        });
        let before = out.len();
        out.extend(told);
        if out.len() == before
            && let Some(writing) = &piece.writing
        {
            out.push((Rc::clone(&piece.name), None, Rc::clone(&writing.text)));
        }
    }
    out
}

/// The words between two places.
fn between(sight: &Sight, from: &Caret, to: &Caret) -> Vec<Pick> {
    let all = texts(sight);
    let find = |caret: &Caret| {
        let same = |(name, part, _): &(Rc<str>, Option<MarkAnchor>, Rc<str>)| {
            *name == caret.name && *part == caret.part
        };
        all.iter().position(same)
    };
    let (Some(a), Some(b)) = (find(from), find(to)) else {
        return Vec::new();
    };
    let (first, last) = if (a, from.byte) <= (b, to.byte) {
        ((a, from.byte), (b, to.byte))
    } else {
        ((b, to.byte), (a, from.byte))
    };
    let chosen = all.iter().enumerate().take(last.0 + 1).skip(first.0);
    let picks = chosen.filter_map(|(at, (name, part, text))| {
        let start = if at == first.0 { first.1 } else { 0 };
        let end = if at == last.0 { last.1 } else { text.len() };
        if first.0 != last.0 && start >= end {
            return None;
        }
        let range = whole_words(text, start, end);
        (!range.is_empty()).then(|| Pick {
            name: Rc::clone(name),
            part: part.clone(),
            range: Some(range),
            area: None,
        })
    });
    picks.take(MARK_SPOTS).collect()
}

/// The pointer pressed a place.
fn pressed<S: 'static>(
    link: &Link<S>,
    tool: MarkKind,
    at: [f32; 2],
    window: [f32; 2],
    said: &Said,
    tx: &mut Tx,
) {
    let said = said.clone();
    let hit = Rc::new(RefCell::new(None));
    let found = Rc::clone(&hit);
    tx.text_at_in(
        link.content(),
        window[0],
        window[1],
        false,
        move |_: &mut S, text, _| {
            found.replace(text);
        },
    );
    link.sighted(tx, move |link, s, sight, tx| {
        let word = told_at(&sight, &link.stage(), at, false).filter(|_| tool == MarkKind::Circle);
        let pick = word.and_then(|caret| between(&sight, &caret, &caret).pop());
        let pick = pick.or_else(|| {
            let mut pick = under(&sight, &link.stage(), at)?;
            let flows = flows(&sight, &link.stage(), at);
            if tool == MarkKind::Pin && !flows {
                let place = [at[0], at[1], 0.0, 0.0];
                let pick = owned(link, s, &sight, pick, place);
                return Some(if pick.part.is_none() {
                    in_units(&sight, &link.stage(), pick, place)
                } else {
                    pick
                });
            }
            pick.area = None;
            // In a long text a press means the word.
            let hit = hit.take();
            let piece = hit.as_ref().and_then(|hit| sight.scene.at_path(hit.path()));
            let piece = piece.and_then(|at| sight.scene.pieces.get(at));
            let text = piece.and_then(|piece| Some((piece, piece.writing.as_ref()?)));
            if let (Some((piece, writing)), Some(hit)) = (text, hit)
                && (flows || writing.text.len() > SHORT)
            {
                let range = whole_words(&writing.text, hit.offset(), hit.offset());
                let word = (!range.is_empty()).then_some(range);
                pick = Pick {
                    name: Rc::clone(&piece.name),
                    part: None,
                    range: word,
                    area: None,
                };
            }
            Some(owned(link, s, &sight, pick, [at[0], at[1], 0.0, 0.0]))
        });
        let state = link.get_mut(s);
        state.draft = Draft {
            picks: pick.into_iter().collect(),
            ..Draft::default()
        };
        finish_choice(state, &said, tx);
    });
}

/// The smallest thing at a point, and where the point is in it.
fn under(sight: &Sight, stage: &str, at: [f32; 2]) -> Option<Pick> {
    let places = sight.places(stage);
    let point = |area: Area| {
        let [x, y, ..] = share(area, [at[0], at[1], 0.0, 0.0]);
        Some([x, y, 0.0, 0.0])
    };
    let mut best: Option<(f32, Pick)> = None;
    for (n, piece) in sight.scene.pieces.iter().enumerate() {
        let Some(seen) = places.visible(n).filter(|seen| holds(*seen, at)) else {
            continue;
        };
        let whole = places.area(n).unwrap_or(seen);
        let mut offer = |area: Area, part: Option<MarkAnchor>| {
            // Only what shows counts, or a large page is no part of the window in which it is.
            let size = shared(area, seen).map_or(0.0, |own| own[2] * own[3]);
            // What comes later lies above.
            // A thing of the view counts more than the element that shows it.
            let told = |(least, pick): &(f32, Pick)| pick.part.is_some() && size > *least * SAME;
            let over = best.as_ref().filter(|_| part.is_none()).is_some_and(told);
            if !over && best.as_ref().is_none_or(|(least, _)| size <= *least) {
                let name = Rc::clone(&piece.name);
                let area = point(area);
                best = Some((
                    size,
                    Pick {
                        name,
                        part,
                        range: None,
                        area,
                    },
                ));
            }
        };
        if n == 0 || piece.keyed || piece.writing.is_some() {
            offer(whole, None);
        }
        let own = sight.parts.of(n);
        for (_, part) in own {
            let area = part.area.map_or(whole, |area| within(whole, area));
            if holds(area, at) {
                offer(area, Some(part.anchor.clone()));
            }
        }
    }
    best.map(|(_, pick)| pick)
}

/// The pointer drew a line around something.
fn drawn_around<S: 'static>(link: &Link<S>, tool: MarkKind, drawn: Area, said: &Said, tx: &mut Tx) {
    let said = said.clone();
    link.sighted(tx, move |link, s, sight, tx| {
        let stage = link.stage();
        let frames = |sight: &Sight| around(sight, &stage, drawn);
        if tool == MarkKind::Frame {
            let pick = frames(&sight).map(|pick| owned(link, s, &sight, pick, drawn));
            let state = link.get_mut(s);
            state.draft.picks = pick.into_iter().collect();
            finish_choice(state, &said, tx);
            return;
        }
        let (picks, lines) = inside(&sight, &stage, drawn);
        // The ends of the lines that the circle cuts.
        let cuts: Rc<RefCell<Vec<[Option<usize>; 2]>>> =
            Rc::new(RefCell::new(vec![[None; 2]; lines.len()]));
        let corner = sight.spread.get(&*stage).copied().unwrap_or_default();
        for (n, line) in lines.iter().enumerate() {
            for (side, x) in [drawn[0], drawn[0] + drawn[2]].into_iter().enumerate() {
                let cuts = Rc::clone(&cuts);
                let (x, y) = (corner[0] + x, corner[1] + line.y);
                tx.text_offset_at(line.path.to_string(), x, y, move |_: &mut S, byte, _| {
                    if let Some(own) = cuts.borrow_mut().get_mut(n) {
                        own[side] = byte;
                    }
                });
            }
        }
        link.sighted(tx, move |link, s, sight, tx| {
            let mut picks = picks;
            for (line, ends) in lines.iter().zip(cuts.take()) {
                let [Some(a), Some(b)] = ends else {
                    continue;
                };
                let inside = a.min(b)..a.max(b);
                let Some(range) = half_words(&line.text, inside) else {
                    continue;
                };
                // A word that is broken into two lines stays one.
                let last = picks.last_mut().filter(|last| last.name == line.name);
                if let Some(Some(before)) = last.map(|last| &mut last.range)
                    && before.end == range.start
                {
                    before.end = range.end;
                    continue;
                }
                picks.push(Pick {
                    name: Rc::clone(&line.name),
                    part: None,
                    range: Some(range),
                    area: None,
                });
            }
            // The names on a map come and go; the places stay.
            if picks.iter().all(|pick| pick.part.is_none())
                && has_owner(link, s, &sight, middle(drawn))
            {
                picks.clear();
            }
            if picks.is_empty() {
                let found = around(&sight, &link.stage(), drawn);
                picks.extend(found.map(|pick| owned(link, s, &sight, pick, drawn)));
            }
            picks.truncate(MARK_SPOTS);
            let state = link.get_mut(s);
            state.draft.picks = picks;
            finish_choice(state, &said, tx);
        });
    });
}

/// The words of which at least half are between two places.
fn half_words(text: &str, inside: Range<usize>) -> Option<Range<usize>> {
    let all = super::place::words_of(text);
    let mut meant = all.into_iter().filter(|word| {
        let middle = (word.start + word.end) / 2;
        middle >= inside.start && middle < inside.end
    });
    let first = meant.next()?;
    let end = meant.next_back().map_or(first.end, |last| last.end);
    Some(first.start..end)
}

/// A line of a text that a circle cuts.
struct Cut {
    name: Rc<str>,
    path: Rc<str>,
    text: Rc<str>,
    /// The middle of the line, from the corner of the stage.
    y: f32,
}

/// What is inside a drawn line, and the lines of texts that it may cut.
fn inside(sight: &Sight, stage: &str, drawn: Area) -> (Vec<Pick>, Vec<Cut>) {
    let places = sight.places(stage);
    let (mut picks, mut cuts) = (Vec::new(), Vec::new());
    let whole = |area: Area| {
        let part = shared(area, drawn).map_or(0.0, |own| own[2] * own[3]);
        part >= MOST * area[2] * area[3] && part > 0.0
    };
    let pick = |name: &Rc<str>, part: Option<&MarkPart>, range| Pick {
        name: Rc::clone(name),
        part: part.map(|part| part.anchor.clone()),
        range,
        area: None,
    };
    let mut skip = 0;
    for (n, piece) in sight.scene.pieces.iter().enumerate().skip(1) {
        let Some(area) = places.area(n).filter(|_| places.visible(n).is_some()) else {
            continue;
        };
        if n < skip || shared(area, drawn).is_none() {
            continue;
        }
        let mut known = false;
        for (_, part) in sight.parts.of(n) {
            let area = part.area.map_or(area, |own| within(area, own));
            known |= !part.words.is_empty();
            if part.words.is_empty() {
                if whole(area) {
                    picks.push(pick(&piece.name, Some(part), None));
                    // What is in it belongs to it.
                    skip = piece.end.max(skip);
                }
                continue;
            }
            picks.extend(
                words_in(part, area, drawn).map(|range| pick(&piece.name, Some(part), Some(range))),
            );
        }
        if known || n < skip {
            continue;
        }
        let Some(writing) = &piece.writing else {
            // Something without any text, such as a picture.
            let bare = piece.keyed && sight.scene.texts(n).next().is_none();
            let told = sight.parts.of(n).next().is_some();
            if bare && !told && whole(area) {
                picks.push(pick(&piece.name, None, None));
            }
            continue;
        };
        let [left, top, wide, high] = writing.room;
        let room = [area[0] + left, area[1] + top, wide, high];
        // Also where a drawing stands for the letters, as in a formula.
        if shared(room, drawn) == Some(room) {
            let text = &*writing.text;
            let range = half_words(text, 0..text.len());
            picks.extend(range.map(|range| pick(&piece.name, None, Some(range))));
            continue;
        }
        let count = (high / writing.line).round().max(1.0) as usize;
        for line in 0..count {
            let y = room[1] + (line as f32 + 0.5) * writing.line;
            if y >= drawn[1] && y <= drawn[1] + drawn[3] && cuts.len() < LINES {
                cuts.push(Cut {
                    name: Rc::clone(&piece.name),
                    path: Rc::clone(&piece.path),
                    text: Rc::clone(&writing.text),
                    y,
                });
            }
        }
    }
    (picks, cuts)
}

/// The words of a part whose middle is inside a drawn line, each run of them as one.
fn words_in(part: &MarkPart, area: Area, drawn: Area) -> impl Iterator<Item = Range<usize>> {
    let mut runs: Vec<Range<usize>> = Vec::new();
    let mut open = false;
    for (word, own) in part.words.iter() {
        let meant = holds(drawn, middle(within(area, *own)));
        match runs.last_mut() {
            Some(run) if open && meant => run.end = word.end.max(run.end),
            _ if meant => runs.push(word.clone()),
            _ => {}
        }
        open = meant;
    }
    runs.into_iter()
}

/// The smallest thing around a drawn line, such as a picture or a page, and where the line is in it.
fn around(sight: &Sight, stage: &str, drawn: Area) -> Option<Pick> {
    let places = sight.places(stage);
    let point = middle(drawn);
    if flows(sight, stage, point) {
        return None;
    }
    let mut best: Option<(f32, Pick)> = None;
    for (n, piece) in sight.scene.pieces.iter().enumerate() {
        let Some((seen, whole)) = places.visible(n).zip(places.area(n)) else {
            continue;
        };
        let own = sight.parts.of(n);
        let parts = own.map(|(_, part)| {
            let area = part.area.map_or(whole, |area| within(whole, area));
            (area, Some(part.anchor.clone()))
        });
        let bare = (n == 0 || piece.keyed) && piece.writing.is_none();
        let all = bare.then_some((whole, None)).into_iter().chain(parts);
        for (area, part) in all.filter(|(area, _)| holds(*area, point)) {
            let cut = shared(area, drawn).map_or(0.0, |own| own[2] * own[3]);
            // A line that reaches far beyond a thing is not about a place in it.
            if n > 0 && cut < MOST * drawn[2] * drawn[3] {
                continue;
            }
            let size = shared(area, seen).map_or(0.0, |own| own[2] * own[3]);
            if best.as_ref().is_none_or(|(least, _)| size <= *least) {
                let Some(own) = shared(area, drawn) else {
                    continue;
                };
                let pick = Pick {
                    name: Rc::clone(&piece.name),
                    part,
                    range: None,
                    area: Some(share(area, own)),
                };
                best = Some((size, pick));
            }
        }
    }
    let (_, pick) = best?;
    // Around such a text there is no place that stays.
    let at = sight.scene.named(&pick.name)?;
    let end = sight.scene.pieces.get(at)?.end;
    let mut texts = sight.parts.shown().filter(|(_, part)| part.flowing);
    if texts.any(|(text, _)| (at..end).contains(&text)) {
        return None;
    }
    Some(in_units(sight, stage, pick, drawn))
}

/// Makes the mark from what was chosen, now that the places of its words are known.
pub(super) fn finish<S: 'static>(link: &Link<S>, s: &mut S, sight: &Sight, tx: &mut Tx) {
    let state = link.get(s);
    let Some((kind, writer)) = state.tool.zip(state.writer.clone()) else {
        return;
    };
    let spots: Vec<MarkSpot> = {
        let look = Look {
            places: sight.places(&link.stage()),
            parts: &sight.parts,
            known: &state.known,
            wants: RefCell::default(),
            late: std::cell::Cell::default(),
        };
        let picks = state.draft.picks.iter();
        picks.filter_map(|pick| spot(pick, &look)).collect()
    };
    let state = link.get_mut(s);
    let made = std::mem::take(&mut state.draft).made;
    let mut spots = spots.into_iter();
    let Some(first) = spots.next() else {
        return;
    };
    if let Some(mark) = state.moving.take() {
        let spots = std::iter::once(first).chain(spots).collect();
        state.set_tool(None);
        link.send(s, MarkChange::Place { mark, spots }, None, tx);
        return;
    }
    let id = state.fresh(&writer.id);
    let mark = Mark::new(id, kind, first).tinted(state.tint());
    let mark = spots.fold(mark, Mark::also).made(writer.id, state.now);
    let mark = Mark {
        number: state.book.next_number(),
        ..mark
    };
    if !state.adds(&mark) {
        // A point asks for its comment, so the tool has done its work.
        if kind == MarkKind::Pin {
            state.set_tool(None);
        }
        if let Some(made) = made {
            let made = fill(&made, &[("number", &mark.number.to_string())]);
            tx.announce(made, LiveRegion::Polite);
        }
        link.send(s, MarkChange::Add(mark), None, tx);
    }
}

/// What a mark remembers of something that was chosen.
fn spot(pick: &Pick, look: &Look<'_>) -> Option<MarkSpot> {
    let scene = look.places.scene;
    let at = scene.named(&pick.name)?;
    let (anchor, base) = anchor(pick, at, look)?;
    let text = pick.range.as_ref().and_then(|range| {
        let part = pick
            .part
            .as_ref()
            .and_then(|anchor| look.parts.find(anchor));
        let told = part.filter(|part| !part.words.is_empty());
        let text = told.map(|part| &*part.text);
        let text = text.or_else(|| Some(&*scene.pieces.get(at)?.writing.as_ref()?.text))?;
        MarkWords::new(text, range.clone())
    });
    let mut spot = MarkSpot::new(anchor);
    if pick.range.is_some() || pick.area.is_some() || base.1 {
        let boxes = unclipped(pick, at, look);
        spot.areas = boxes
            .into_iter()
            .map(|own| share(base.0, own))
            .take(MARK_SPOTS)
            .collect();
    }
    if look
        .parts
        .find(&spot.anchor)
        .is_some_and(|part| part.flowing)
    {
        spot.areas.clear();
    }
    match text {
        Some(words) => Some(spot.words(words)),
        None => Some(spot.reading(reading(pick, at, look))),
    }
}

/// The boxes of what was chosen, also where something covers them.
fn unclipped(pick: &Pick, at: usize, look: &Look<'_>) -> Vec<Area> {
    let part = pick
        .part
        .as_ref()
        .and_then(|anchor| look.parts.find(anchor));
    let Some(whole) = look.area(at, part) else {
        return Vec::new();
    };
    match (&pick.range, pick.area) {
        (Some(range), _) => match part.filter(|part| !part.words.is_empty()) {
            Some(part) => look.told(at, part, range),
            None => look.lines(at, range.clone()),
        }
        .unwrap_or_default(),
        (None, Some(area)) => vec![within(look.base(at, part).unwrap_or(whole), area)],
        (None, None) => vec![whole],
    }
}

/// The identity of what was chosen, its box, and whether what was chosen is only a part of it: the
/// nearest thing that the view told, or else the element.
fn anchor(pick: &Pick, at: usize, look: &Look<'_>) -> Option<(MarkAnchor, (Area, bool))> {
    if let Some(anchor) = &pick.part {
        let area = look.base(at, look.parts.find(anchor))?;
        return Some((anchor.clone(), (area, false)));
    }
    let scene = look.places.scene;
    for around in scene.around(at) {
        let piece = scene.pieces.get(around)?;
        // A picture in a text has its own place, and not one among the words.
        let meant = |part: &MarkPart| !part.flowing || pick.range.is_some() || around == at;
        let told = look
            .parts
            .of(around)
            .find(|(_, part)| part.area.is_none() && meant(part));
        if let Some((_, part)) = told {
            let area = look.area(around, None)?;
            return Some((part.anchor.clone(), (area, around != at)));
        }
        if piece.keyed && around > 0 && pick.range.is_none() && within_flow(look, around) {
            let area = look.area(around, None)?;
            let anchor = MarkAnchor::Element(piece.name.to_string());
            return Some((anchor, (area, around != at)));
        }
    }
    let piece = scene.pieces.get(at)?;
    let anchor = if at == 0 {
        MarkAnchor::Whole
    } else {
        MarkAnchor::Element(piece.name.to_string())
    };
    Some((anchor, (look.area(at, None)?, false)))
}

/// Whether something is in a text that is laid out anew.
fn within_flow(look: &Look<'_>, at: usize) -> bool {
    let mut around = look.places.scene.around(at);
    around.any(|at| look.parts.of(at).any(|(_, part)| part.flowing))
}

/// What stands where something was chosen.
fn reading(pick: &Pick, at: usize, look: &Look<'_>) -> String {
    let part = pick
        .part
        .as_ref()
        .and_then(|anchor| look.parts.find(anchor));
    if let Some(part) = part.filter(|part| !part.text.is_empty() && part.words.is_empty()) {
        return part.text.to_string();
    }
    // A place on something large, such as the whole page, does not stand for all of its texts.
    if at == 0 || part.is_some_and(|part| !part.words.is_empty()) {
        return String::new();
    }
    let own = look.places.scene.pieces.get(at);
    let most = if pick.area.is_some() && own.is_some_and(|piece| piece.writing.is_none()) {
        NEAR
    } else {
        MARK_TEXT
    };
    let mut out = String::new();
    for (_, writing) in look.places.scene.texts(at) {
        if out.len() + writing.text.len() > most && most == NEAR {
            return String::new();
        }
        if out.len() > most {
            break;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&writing.text);
    }
    out
}
