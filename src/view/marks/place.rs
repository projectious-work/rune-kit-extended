//! Where the spots of the marks are in what shows now.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

use super::map::MarkPart;
use super::measure::{Lines, Want};
use super::scene::{Area, Inside, Places, Scene, scoped, shared, within};
use crate::model::marks::{MarkAnchor, MarkSpot, MarkWords};

/// The parts that the view told, and how to find them.
#[derive(Debug, Default)]
pub(super) struct Parts {
    pub(super) all: Vec<MarkPart>,
    /// The elements that show them, and which each element shows.
    places: Vec<Option<usize>>,
    own: HashMap<usize, Vec<usize>>,
    seen: RefCell<Inside>,
    anchors: HashMap<String, usize>,
}

/// An anchor as a name in a list.
fn called(anchor: &MarkAnchor) -> String {
    match anchor {
        MarkAnchor::Whole => "w".to_owned(),
        MarkAnchor::Element(key) => format!("e{key}"),
        MarkAnchor::Page(page) => format!("p{page}"),
        MarkAnchor::Cell { row, column } => {
            format!(
                "c{}:{}{}",
                row.as_str().len(),
                row.as_str(),
                column.as_str()
            )
        }
        MarkAnchor::Item { kind, id } => format!("i{}:{kind}{}", kind.len(), id.as_str()),
        MarkAnchor::Value { series, at, nth } => format!("v{at}:{nth}:{}", series.as_str()),
    }
}

impl Parts {
    /// The parts, and where they are in a scene.
    pub(super) fn new(all: Vec<MarkPart>, scene: &Scene) -> Parts {
        let (mut places, mut own, mut seen) = (Vec::new(), HashMap::new(), Inside::new());
        let mut anchors = HashMap::new();
        for (at, part) in all.iter().enumerate() {
            let place = scene.inside(&part.keys, &mut seen);
            places.push(place);
            if let Some(place) = place {
                own.entry(place).or_insert_with(Vec::new).push(at);
            }
            anchors.entry(called(&part.anchor)).or_insert(at);
        }
        Parts {
            all,
            places,
            own,
            anchors,
            seen: RefCell::new(seen),
        }
    }

    /// All parts that show, each with its element.
    pub(super) fn shown(&self) -> impl Iterator<Item = (usize, &MarkPart)> {
        let all = self.places.iter().zip(&self.all);
        all.filter_map(|(place, part)| Some(((*place)?, part)))
    }

    /// The parts that an element shows.
    pub(super) fn of(&self, element: usize) -> impl Iterator<Item = (usize, &MarkPart)> {
        let all = self.own.get(&element).into_iter().flatten();
        all.filter_map(|at| Some((*at, self.all.get(*at)?)))
    }

    pub(super) fn find(&self, anchor: &MarkAnchor) -> Option<&MarkPart> {
        self.all.get(*self.anchors.get(&called(anchor))?)
    }

    /// The element that shows a part which the view did not tell with the others.
    pub(super) fn other(&self, part: &MarkPart, scene: &Scene) -> Option<usize> {
        scene.inside(&part.keys, &mut self.seen.borrow_mut())
    }

    /// The element that shows a part.
    pub(super) fn place(&self, anchor: &MarkAnchor) -> Option<usize> {
        *self.places.get(*self.anchors.get(&called(anchor))?)?
    }
}

/// What the view knows about what does not show now.
pub(super) trait Told {
    fn part(&self, anchor: &MarkAnchor) -> Option<MarkPart>;
    fn has(&self, anchor: &MarkAnchor) -> Option<bool>;
    fn has_words(&self, anchor: &MarkAnchor, words: &MarkWords) -> Option<bool>;
}

/// What was measured, and what must be.
pub(super) type Known = HashMap<(Rc<str>, usize, usize), Lines>;

/// Where a spot is.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Spotted {
    /// It is in the content: the boxes of what shows of it, from the corner of the stage.
    Here(Vec<Area>),
    /// It is not in the content now.
    Away,
    /// What was marked is gone.
    Lost,
}

/// The places of everything, as the view is built.
pub(super) struct Look<'a> {
    pub(super) places: Places<'a>,
    pub(super) parts: &'a Parts,
    pub(super) known: &'a Known,
    /// Words whose places are not known yet.
    pub(super) wants: RefCell<Vec<Want>>,
    /// Whether something came after the scene was read, such as the rows of a list that scrolled.
    pub(super) late: Cell<bool>,
}

/// The boxes of some words as one box for each line.
pub(super) fn joined(words: impl Iterator<Item = Area>) -> Vec<Area> {
    let mut lines: Vec<Area> = Vec::new();
    for [x, y, w, h] in words {
        let same = lines.last_mut().filter(|[_, top, _, high]| {
            let middle = y + h / 2.0;
            middle > *top && middle < top + high
        });
        match same {
            Some(line) => {
                let (left, top) = (line[0].min(x), line[1].min(y));
                let right = (line[0] + line[2]).max(x + w);
                let bottom = (line[1] + line[3]).max(y + h);
                *line = [left, top, right - left, bottom - top];
            }
            None => lines.push([x, y, w, h]),
        }
    }
    lines
}

impl Look<'_> {
    /// The element of an anchor, and which part of it.
    fn element<'b>(
        &'b self,
        anchor: &MarkAnchor,
        other: Option<&'b MarkPart>,
    ) -> Option<(usize, Option<&'b MarkPart>)> {
        let scene = self.places.scene;
        if let Some(part) = self.parts.find(anchor) {
            return Some((self.parts.place(anchor)?, Some(part)));
        }
        if let Some(part) = other {
            return Some((self.parts.other(part, scene)?, Some(part)));
        }
        match anchor {
            MarkAnchor::Whole => (!scene.pieces.is_empty()).then_some((0, None)),
            MarkAnchor::Element(name) => Some((scene.named(name)?, None)),
            _ => None,
        }
    }

    /// The box of a part.
    pub(super) fn area(&self, at: usize, part: Option<&MarkPart>) -> Option<Area> {
        let whole = self.places.area(at)?;
        let area = part.and_then(|part| part.area);
        Some(area.map_or(whole, |area| within(whole, area)))
    }

    /// The box in which places in a part are measured.
    pub(super) fn base(&self, at: usize, part: Option<&MarkPart>) -> Option<Area> {
        match part.and_then(|part| part.unit) {
            Some(unit) => Some(within(self.places.area(at)?, unit)),
            None => self.area(at, part),
        }
    }

    /// Where a spot is. `has` says whether the view has something that does not show.
    pub(super) fn spot(&self, spot: &MarkSpot, map: &dyn Told) -> Spotted {
        let told = self.parts.find(&spot.anchor);
        let other = if told.is_none() {
            map.part(&spot.anchor)
        } else {
            None
        };
        let Some((at, part)) = self.element(&spot.anchor, other.as_ref()) else {
            let told = told.or(other.as_ref());
            let key = match (told.map(|part| &*part.keys), &spot.anchor) {
                (Some([.., scope, key]), _) => Some(scoped(scope, key)),
                (Some([key]), _) => Some(key.clone()),
                (_, MarkAnchor::Element(name)) => name.split("/#").next().map(Into::into),
                _ => None,
            };
            if key.is_some_and(|key| self.places.expect(&key)) {
                self.late.set(true);
            }
            let hidden = || match &spot.anchor {
                MarkAnchor::Whole => true,
                // An element may be a row of a list that holds only the rows that show, or a name that
                // shows only from some scale on.
                MarkAnchor::Element(_) => {
                    self.places.scene.is_part() || self.parts.all.iter().any(|p| p.unit.is_some())
                }
                // The view told its parts, but not this one.
                _ => self.parts.all.is_empty() || self.places.scene.is_part(),
            };
            return if map.has(&spot.anchor).unwrap_or_else(hidden) {
                Spotted::Away
            } else {
                Spotted::Lost
            };
        };
        let Some(whole) = self.area(at, part) else {
            return Spotted::Away;
        };
        if part.is_some_and(|part| part.flowing) && spot.words.is_none() {
            // The place is on the page itself and not in its text.
            return if spot.areas.is_empty() {
                Spotted::Here(self.places.visible(at).into_iter().collect())
            } else {
                Spotted::Away
            };
        }
        let base = self.base(at, part).unwrap_or(whole);
        let shares = || spot.areas.iter().map(|area| within(base, *area)).collect();
        let boxes = match &spot.words {
            Some(words) => match self.words(at, part, words) {
                Words::At(boxes) => boxes,
                Words::Unknown if part.is_some_and(|part| part.flowing) => Vec::new(),
                // The place from when the mark was made is right until something changed.
                Words::Unknown => shares(),
                Words::Gone => {
                    let flows = part.is_some_and(|part| part.flowing);
                    let there = flows && map.has_words(&spot.anchor, words) == Some(true);
                    return if there { Spotted::Away } else { Spotted::Lost };
                }
            },
            None if spot.areas.is_empty() => vec![whole],
            None => shares(),
        };
        let seen = |area: Area| {
            let area = self.places.seen(at, area)?;
            shared(area, self.places.area(0)?)
        };
        Spotted::Here(boxes.into_iter().filter_map(seen).collect())
    }

    fn words(&self, at: usize, part: Option<&MarkPart>, words: &MarkWords) -> Words {
        if let Some(part) = part.filter(|part| !part.words.is_empty()) {
            return match words.find(&part.text) {
                Some(range) => self
                    .told(at, part, &range)
                    .map_or(Words::Unknown, Words::At),
                None => Words::Gone,
            };
        }
        let around = format!("{}{}{}", words.before, words.quote, words.after);
        let texts = self.places.scene.texts(at);
        let found = texts.filter_map(|(n, writing)| Some((n, words.find(&writing.text)?, writing)));
        let mut found: Vec<_> = found.take(64).collect();
        found.sort_by_key(|(_, _, writing)| !writing.text.contains(&around));
        match found.first() {
            Some((n, range, _)) => self
                .lines(*n, range.clone())
                .map_or(Words::Unknown, Words::At),
            None => Words::Gone,
        }
    }

    /// The boxes of words whose places the view told.
    pub(super) fn told(
        &self,
        at: usize,
        part: &MarkPart,
        range: &Range<usize>,
    ) -> Option<Vec<Area>> {
        let whole = self.area(at, Some(part))?;
        let meant = part
            .words
            .iter()
            .filter(|(word, _)| word.start < range.end && word.end > range.start);
        Some(joined(meant.map(|(_, area)| within(whole, *area))))
    }

    /// The boxes of words in the text of an element. `None` until they are measured.
    pub(super) fn lines(&self, at: usize, range: Range<usize>) -> Option<Vec<Area>> {
        let piece = self.places.scene.pieces.get(at)?;
        let writing = piece.writing.as_ref()?;
        let key = (Rc::clone(&piece.name), range.start, range.end);
        let known = self.known.get(&key);
        if known.is_none_or(|known| known.writing != *writing) {
            self.wants.borrow_mut().push(Want {
                name: Rc::clone(&piece.name),
                path: Rc::clone(&piece.path),
                writing: writing.clone(),
                range,
            });
        }
        // While the view grows or shrinks, the old places are nearly right until the new ones are known.
        let known = known.filter(|known| known.writing.is_like(writing))?;
        let [x, y, ..] = self.places.area(at)?;
        let placed = known
            .boxes
            .iter()
            .map(|[a, b, c, d]| [x + a, y + b, *c, *d]);
        (!known.boxes.is_empty()).then(|| placed.collect())
    }
}

/// Where words are in an element.
enum Words {
    At(Vec<Area>),
    Unknown,
    Gone,
}

/// The bytes of the words of a text. What is no letter or digit stands alone, and so do the signs
/// of languages that are written without spaces.
pub(super) fn words_of(text: &str) -> Vec<Range<usize>> {
    let wide = |c: char| matches!(u32::from(c), 0x0E00..=0x0EFF | 0x2E80..=0x9FFF | 0xF900..=0xFAFF | 0x2_0000..=0x3_FFFF);
    let joins = |c: char| !wide(c) && (c.is_alphanumeric() || matches!(c, '\'' | '’' | '_' | '-'));
    let mut out: Vec<Range<usize>> = Vec::new();
    let mut open = false;
    for (at, c) in text.char_indices() {
        let end = at + c.len_utf8();
        let letter = joins(c);
        match out.last_mut() {
            Some(last) if open && letter => last.end = end,
            _ if !c.is_whitespace() => out.push(at..end),
            _ => {}
        }
        open = letter;
    }
    out
}

/// The bytes between two places, made larger to whole words. Both on one word choose that word.
pub(super) fn whole_words(text: &str, a: usize, b: usize) -> Range<usize> {
    let (low, high) = (a.min(b), a.max(b));
    let all = words_of(text);
    let first = all
        .iter()
        .find(|word| word.end > low || (low == high && word.end == low));
    let last = all
        .iter()
        .rev()
        .find(|word| word.start < high || (low == high && word.start == low));
    match (first, last) {
        (Some(first), Some(last)) if first.start < last.end => first.start..last.end,
        (Some(only), _) | (None, Some(only)) if low == high => only.clone(),
        _ => low..low,
    }
}
