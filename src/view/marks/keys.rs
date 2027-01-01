//! Choosing what gets a mark with the keyboard.

use std::rc::Rc;

use rune::{Key, KeyEvent, LiveRegion, Tx};

use super::layer::{Link, Sight};
use super::place::words_of;
use super::state::{Draft, MarksState, Pick};
use super::tools::{Said, texts};
use crate::model::base::effort::brief;
use crate::model::marks::MarkAnchor;

/// The longest text that is read out as the user comes to a part.
const SPOKEN: usize = 300;

/// A part that the keys can choose.
struct Stop {
    name: Rc<str>,
    part: Option<MarkAnchor>,
    text: Rc<str>,
}

/// Everything that the keys can choose, in the order in which it stands: texts, and what has a key
/// and no text, such as a picture.
fn stops(sight: &Sight) -> Vec<Stop> {
    let mut out: Vec<Stop> = Vec::new();
    let mut texts = texts(sight).into_iter().peekable();
    let scene = &sight.scene;
    for (n, piece) in scene.pieces.iter().enumerate().skip(1) {
        let before = out.len();
        while let Some((name, part, text)) = texts.next_if(|(name, ..)| *name == piece.name) {
            out.push(Stop { name, part, text });
        }
        if !piece.keyed || piece.size[0] < 1.0 || piece.size[1] < 1.0 {
            continue;
        }
        let parts = sight
            .parts
            .of(&piece.name)
            .filter(|(_, part)| part.words.is_empty());
        out.extend(parts.map(|(_, part)| Stop {
            name: Rc::clone(&piece.name),
            part: Some(part.anchor.clone()),
            text: part.text.as_str().into(),
        }));
        let bare = scene.texts(n).next().is_none() && piece.end == n + 1;
        if out.len() == before && bare {
            out.push(Stop {
                name: Rc::clone(&piece.name),
                part: None,
                text: "".into(),
            });
        }
    }
    out
}

/// Whether the key belongs to the tool.
pub(super) fn pressed<S: 'static>(
    link: &Link<S>,
    s: &mut S,
    event: &KeyEvent,
    said: &Said,
    tx: &mut Tx,
) -> bool {
    let mods = event.mods;
    if mods.cmd || mods.ctrl || mods.alt {
        return false;
    }
    let shift = mods.shift;
    let step: fn(&mut MarksState, &[Stop], bool) -> bool = match &event.key {
        Key::Down => |state, stops, _| go(state, stops, Way::Next),
        Key::Up => |state, stops, _| go(state, stops, Way::Before),
        Key::Home => |state, stops, _| go(state, stops, Way::First),
        Key::End => |state, stops, _| go(state, stops, Way::Last),
        Key::Right => |state, stops, shift| word(state, stops, true, shift),
        Key::Left => |state, stops, shift| word(state, stops, false, shift),
        Key::Escape => {
            let state = link.get_mut(s);
            if state.draft == Draft::default() {
                state.set_tool(None);
                tx.focus(link.stage(), true);
            } else {
                state.draft = Draft::default();
            }
            return true;
        }
        Key::Enter => {
            mark(link.get_mut(s), said, tx);
            return true;
        }
        Key::Text(text) if text == " " => {
            mark(link.get_mut(s), said, tx);
            return true;
        }
        _ => return false,
    };
    link.sighted(tx, move |link, s, sight, tx| {
        let stops = stops(&sight);
        let content = link.content();
        let state = link.get_mut(s);
        if state.draft.ready || !step(state, &stops, shift) {
            return;
        }
        let Some(pick) = state.draft.picks.first() else {
            return;
        };
        let stop = stops.iter().find(|stop| stop.is(pick));
        if let Some(stop) = stop {
            let text = pick.range.clone().and_then(|range| stop.text.get(range));
            let text = text.unwrap_or(&stop.text);
            let end = text.floor_char_boundary(SPOKEN);
            tx.announce(brief(text[..end].to_owned()), LiveRegion::Polite);
        }
        let scene = &sight.scene;
        let around = scene
            .named(&pick.name)
            .into_iter()
            .flat_map(|at| scene.around(at));
        let mut keyed = around
            .filter_map(|at| scene.pieces.get(at))
            .filter(|piece| piece.keyed);
        if let Some(piece) = keyed.next().filter(|piece| !piece.name.is_empty()) {
            tx.scroll_into_view_in(content, piece.name.to_string());
        }
    });
    true
}

fn mark(state: &mut MarksState, said: &Said, tx: &mut Tx) {
    if state.draft.picks.is_empty() {
        tx.announce(said.nothing.to_string(), LiveRegion::Polite);
    } else {
        state.draft.ready = true;
    }
}

enum Way {
    First,
    Before,
    Next,
    Last,
}

impl Stop {
    fn is(&self, pick: &Pick) -> bool {
        self.name == pick.name && self.part == pick.part
    }

    fn pick(&self, range: Option<std::ops::Range<usize>>) -> Pick {
        Pick {
            name: Rc::clone(&self.name),
            part: self.part.clone(),
            range,
            area: None,
        }
    }
}

/// Goes to another part.
fn go(state: &mut MarksState, stops: &[Stop], way: Way) -> bool {
    let now = state.draft.picks.first();
    let now = now.and_then(|pick| stops.iter().position(|stop| stop.is(pick)));
    let Some(last) = stops.len().checked_sub(1) else {
        return false;
    };
    let at = match (way, now) {
        (Way::First, _) | (Way::Next | Way::Before, None) => 0,
        (Way::Last, _) => last,
        (Way::Next, Some(at)) => (at + 1).min(last),
        (Way::Before, Some(at)) => at.saturating_sub(1),
    };
    let stop = &stops[at];
    let words = !stop.text.trim().is_empty();
    state.draft = Draft {
        // All words of a text, so that a line under it follows them.
        picks: vec![
            stop.pick(
                words
                    .then(|| 0..stop.text.len())
                    .filter(|_| stop.has_words()),
            ),
        ],
        ..Draft::default()
    };
    true
}

impl Stop {
    /// Whether the places of its words can be known.
    fn has_words(&self) -> bool {
        !self.text.trim().is_empty() && !self.is_told_only()
    }

    /// A part of a drawing, whose text is only a name.
    fn is_told_only(&self) -> bool {
        false
    }
}

/// Goes to another word, or takes one more with Shift.
fn word(state: &mut MarksState, stops: &[Stop], forth: bool, more: bool) -> bool {
    let Some(stop) = state
        .draft
        .picks
        .first()
        .and_then(|pick| stops.iter().find(|stop| stop.is(pick)))
    else {
        return go(state, stops, Way::First);
    };
    let words = words_of(&stop.text);
    let Some(last) = words.len().checked_sub(1).filter(|_| stop.has_words()) else {
        return false;
    };
    let [from, to] = match state.draft.words {
        None if forth => [0, 0],
        None => [last, last],
        Some([from, to]) => {
            let to = if forth {
                (to + 1).min(last)
            } else {
                to.saturating_sub(1)
            };
            [if more { from.min(last) } else { to }, to]
        }
    };
    let range = words[from.min(to)].start..words[from.max(to)].end;
    state.draft = Draft {
        picks: vec![stop.pick(Some(range))],
        words: Some([from, to]),
        ..Draft::default()
    };
    true
}
