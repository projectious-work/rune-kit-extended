//! What the user does in a mind map, and what comes of it.

use std::borrow::Cow;

use rune::TextEdit;

use super::SLACK;
use super::face::sign_of;
use super::gauge::Gauge;
use crate::model::base::ModelError;
use crate::model::canvas::{
    CanvasColor, Hue, Mind, MindDrop, MindFlow, MindPlaces, MindStep, TOPIC_TEXT, Topic, without,
};

/// Something to do in a mind map. It ends the writing first.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Act {
    /// Nothing more.
    Done,
    Choose(Vec<usize>),
    /// Goes to the next topic in a direction.
    Go(MindStep),
    /// Writes the text of the chosen topic.
    Write,
    /// The same, beginning anew with this text.
    Type(String),
    /// A new topic below the chosen one.
    Below,
    /// A new topic beside the chosen one.
    Beside,
    Remove,
    /// Hides or shows what follows from the chosen topic.
    Fold,
    /// The same for another topic, which is chosen then.
    Turn(Vec<usize>),
    /// Moves the chosen topic among the others.
    Move(MindStep),
    Drop(Vec<usize>, MindDrop),
    Paint(Option<Hue>),
    Flow(MindFlow),
    /// Puts the topics of an indented text below the chosen one.
    Paste(String),
}

/// A text that is being written.
#[derive(Debug)]
pub(super) struct Writing {
    pub(super) way: Vec<usize>,
    pub(super) edit: TextEdit,
    /// The map with what is written so far.
    draft: Mind,
    /// Where the user was before the topic was added, if it is a new one.
    from: Option<Vec<usize>>,
    /// What is needed to end the writing when the user goes elsewhere.
    gauge: Gauge,
    size: [f32; 2],
}

/// A topic that the pointer holds.
#[derive(Clone, Debug)]
pub(super) struct Held {
    pub(super) way: Vec<usize>,
    /// Where the pointer took it, in points of the object.
    from: [f32; 2],
    /// How far the pointer has moved since, in points of the map, once it is dragged.
    pub(super) by: Option<[f32; 2]>,
    /// Where it would go now.
    pub(super) drop: Option<MindDrop>,
}

/// What the user does in it, beside its content.
#[derive(Debug, Default)]
pub(in crate::view) struct MindState {
    /// The way to the chosen topic.
    pub(super) at: Vec<usize>,
    pub(super) writing: Option<Writing>,
    pub(super) drag: Option<Held>,
    /// Whether the colors show.
    pub(super) colors: bool,
    /// How large the map is drawn, once it has changed. The box fits it exactly then.
    scale: Option<f32>,
    /// How far the left top corner moves with what [`Self::finish`] gives.
    pub(in crate::view) shift: [f32; 2],
}

/// A changed map, the new size of its object, and how far its left top corner moves, so that the topics
/// stay where they are.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Change {
    pub(super) mind: Mind,
    pub(super) size: [f32; 2],
    pub(super) shift: [f32; 2],
}

/// What came of an [`Act`].
#[derive(Debug, Default)]
pub(super) struct Done {
    pub(super) change: Option<Change>,
    /// Whether the limits of a map did not allow it.
    pub(super) refused: bool,
}

/// A map as it shows in the box of its object.
pub(super) struct Shown<'a> {
    pub(super) mind: Cow<'a, Mind>,
    pub(super) places: MindPlaces,
    pub(super) scale: f32,
    /// Where the left top corner of the map is in the object.
    pub(super) off: [f32; 2],
}

impl Shown<'_> {
    /// A point of the object as a point of the map.
    fn point(&self, at: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|i| (at[i] - self.off[i]) / self.scale)
    }

    /// Another map in the place of this one: the topic in the middle stays where it is.
    fn instead<'b>(&self, mind: Cow<'b, Mind>, places: MindPlaces) -> Shown<'b> {
        let middle = |places: &MindPlaces| {
            let [x, y, w, h] = places.spots.first().map_or([0.0; 4], |spot| spot.area);
            [x + w / 2.0, y + h / 2.0]
        };
        let (old, new) = (middle(&self.places), middle(&places));
        Shown {
            mind,
            scale: self.scale,
            off: [0, 1].map(|i| self.off[i] + (old[i] - new[i]) * self.scale),
            places,
        }
    }
}

/// Moves a topic with a key: across among its neighbors, outwards below the one before it, and towards the
/// middle beside the one that it is below.
fn moved(mind: &mut Mind, way: &[usize], step: MindStep) -> Option<Vec<usize>> {
    let on = matches!(step, MindStep::Right | MindStep::Down);
    let sideways = matches!(step, MindStep::Left | MindStep::Right);
    if sideways == (mind.flow == MindFlow::Down) {
        return mind.nudge(way, on);
    }
    let left = way.first().and_then(|at| mind.sides().get(*at).copied());
    if on == left.unwrap_or_default() {
        mind.raise(way)
    } else {
        mind.lower(way)
    }
}

/// The map with the topics of an indented text below a topic.
fn pasted(mind: &Mind, way: &[usize], text: &str) -> Result<Mind, ModelError> {
    let mut new = mind.clone();
    for topic in Topic::from_outline(text)? {
        new.add_below(way, topic)?;
    }
    Ok(new)
}

impl MindState {
    /// The map in its box, before what is being written.
    fn still<'a>(&self, mind: &'a Mind, gauge: &Gauge, size: [f32; 2]) -> Shown<'a> {
        let places = gauge.places(mind);
        let own = places.size.map(|v| v.max(1.0));
        let fits = (size[0] / own[0]).min(size[1] / own[1]).max(0.01);
        let scale = self.scale.unwrap_or(fits);
        let off = match self.scale {
            Some(_) => [0.0; 2],
            None => [0, 1].map(|i| (size[i] - own[i] * scale) / 2.0),
        };
        Shown {
            mind: Cow::Borrowed(mind),
            places,
            scale,
            off,
        }
    }

    /// The map as it shows, with what is written so far.
    pub(super) fn shown<'a>(&'a self, mind: &'a Mind, gauge: &Gauge, size: [f32; 2]) -> Shown<'a> {
        let still = self.still(mind, gauge, size);
        match &self.writing {
            Some(writing) => {
                let draft = Cow::Borrowed(&writing.draft);
                still.instead(draft, gauge.places(&writing.draft))
            }
            None => still,
        }
    }

    fn changed(&mut self, old: &Mind, new: Mind, gauge: &Gauge, size: [f32; 2]) -> Option<Change> {
        if new == *old {
            return None;
        }
        let still = self.still(old, gauge, size);
        let places = gauge.places(&new);
        let shown = still.instead(Cow::Borrowed(&new), places);
        let (scale, off) = (shown.scale, shown.off);
        let size = shown.places.size.map(|v| v * scale);
        self.scale = Some(scale);
        Some(Change {
            mind: new,
            size,
            shift: off,
        })
    }

    /// The map after the writing. A new topic without a text goes away, an old one keeps its text.
    fn written(&mut self, old: &Mind) -> Mind {
        let Some(writing) = self.writing.take() else {
            return old.clone();
        };
        let text = writing.edit.text.trim();
        if text.is_empty() {
            if let Some(from) = writing.from {
                self.at = from;
            }
            return old.clone();
        }
        let mut mind = writing.draft;
        // The field takes no more than the limit; if it did, what was written before stays.
        let _ = mind.write(&writing.way, text);
        mind
    }

    /// What is written and not taken yet, when the user goes elsewhere: the changed object, with a new
    /// size where it needs one.
    pub(in crate::view) fn finish(&mut self, old: &Mind) -> Option<(Mind, Option<[f32; 2]>)> {
        let (gauge, size) = self.writing.as_ref().map(|w| (w.gauge, w.size))?;
        let mind = self.written(old);
        let change = self.changed(old, mind, &gauge, size)?;
        self.shift = change.shift;
        Some((change.mind, Some(change.size)))
    }

    /// Takes over what was typed so far.
    pub(super) fn typed(&mut self) {
        if let Some(writing) = &mut self.writing {
            let _ = writing.draft.write(&writing.way, &writing.edit.text);
        }
    }

    fn begin(
        &mut self,
        mind: &Mind,
        text: Option<String>,
        from: Option<Vec<usize>>,
        (gauge, size): (Gauge, [f32; 2]),
    ) {
        let own = mind.get(&self.at).map_or("", |topic| &topic.text);
        let anew = text.is_some();
        let mut edit = TextEdit::new(text.as_deref().unwrap_or(own));
        // A letter has at most four bytes.
        edit.set_max_len(Some(TOPIC_TEXT / 4));
        let end = edit.text.len();
        edit.set_selection(if anew { end } else { 0 }, end);
        self.writing = Some(Writing {
            way: self.at.clone(),
            edit,
            draft: mind.clone(),
            from,
            gauge,
            size,
        });
        self.typed();
    }

    /// Does something, after the writing has ended. Both together are one change.
    pub(super) fn act(&mut self, old: &Mind, act: Act, gauge: &Gauge, size: [f32; 2]) -> Done {
        let mut mind = self.written(old);
        if mind.get(&self.at).is_none() {
            self.at.clear();
        }
        let at = self.at.clone();
        let mut refused = false;
        // What begins to be written is no change yet.
        let mut fresh = None;
        let mut writes = None;
        match act {
            Act::Done => {}
            Act::Choose(way) => self.go(&mind, Some(way)),
            Act::Go(step) => {
                let places = gauge.places(&mind);
                let next = places.next(&at, step).map(|spot| spot.way.clone());
                self.go(&mind, next);
            }
            Act::Write => writes = Some(None),
            Act::Type(text) => writes = Some(Some(text)),
            Act::Below | Act::Beside => {
                let mut draft = mind.clone();
                let added = if act == Act::Below {
                    draft.add_below(&at, Topic::default())
                } else {
                    draft.add_beside(&at, Topic::default())
                };
                match added {
                    Ok(way) => fresh = Some((way, draft)),
                    Err(_) => refused = true,
                }
            }
            Act::Remove => {
                let next = mind.remove(&at);
                self.go(&mind, next);
            }
            Act::Fold | Act::Turn(_) => {
                if let Act::Turn(way) = act {
                    self.go(&mind, Some(way));
                }
                let at = self.at.clone();
                let folded = mind.get(&at).is_some_and(|topic| topic.folded);
                mind.fold(&at, !folded);
            }
            Act::Move(step) => {
                let next = moved(&mut mind, &at, step);
                self.go(&mind, next);
            }
            Act::Drop(way, drop) => {
                let next = mind.shift(&way, &drop.below, drop.at, drop.left);
                self.go(&mind, next);
            }
            Act::Paint(hue) => mind.paint(&at, hue.map(CanvasColor::Named)),
            Act::Flow(flow) => mind.flow = flow,
            Act::Paste(text) => match pasted(&mind, &at, &text) {
                Ok(new) => mind = new,
                Err(_) => refused = true,
            },
        }
        let change = self.changed(old, mind.clone(), gauge, size);
        let size = change.as_ref().map_or(size, |change| change.size);
        if let Some((way, draft)) = fresh {
            self.at = way;
            self.begin(&draft, None, Some(at), (*gauge, size));
        } else if let Some(text) = writes {
            self.begin(&mind, text, None, (*gauge, size));
        }
        Done { change, refused }
    }

    fn go(&mut self, mind: &Mind, way: Option<Vec<usize>>) {
        if let Some(way) = way.filter(|way| mind.get(way).is_some()) {
            self.at = way;
        }
    }

    /// The box of the chosen topic in the points of the object.
    pub(super) fn area(&self, mind: &Mind, gauge: &Gauge, size: [f32; 2]) -> Option<[f32; 4]> {
        let shown = self.shown(mind, gauge, size);
        let [x, y, w, h] = shown.places.spot(&self.at)?.area;
        let ([left, top], scale) = (shown.off, shown.scale);
        Some([left + x * scale, top + y * scale, w * scale, h * scale])
    }

    /// What a press at a point of the object means: the topic that is held then, and what to do.
    pub(super) fn pressed(
        &self,
        mind: &Mind,
        at: [f32; 2],
        clicks: u32,
        gauge: &Gauge,
        size: [f32; 2],
    ) -> (Option<Vec<usize>>, Act) {
        let shown = self.shown(mind, gauge, size);
        let point = shown.point(at);
        let Some(spot) = shown.places.at(point, 2.0) else {
            return (None, Act::Done);
        };
        // A new topic without a text goes away with the press.
        let gone = self
            .writing
            .as_ref()
            .filter(|writing| writing.from.is_some() && writing.edit.text.trim().is_empty());
        let way = match gone {
            Some(writing) => without(&spot.way, &writing.way),
            None => Some(spot.way.clone()),
        };
        let Some(way) = way else {
            return (None, Act::Done);
        };
        let on = sign_of(spot, shown.mind.flow);
        if spot.hidden > 0 && on.is_some_and(|area| inside(point, area)) {
            return (None, Act::Turn(way));
        }
        if clicks == 2 && way == self.at {
            return (None, Act::Write);
        }
        (Some(way.clone()), Act::Choose(way))
    }

    /// Holds a topic to drag it. That in the middle stays.
    pub(super) fn hold(&mut self, way: Vec<usize>, from: [f32; 2]) {
        self.drag = (!way.is_empty()).then_some(Held {
            way,
            from,
            by: None,
            drop: None,
        });
    }

    /// The pointer moved with the topic that it holds.
    pub(super) fn pull(&mut self, mind: &Mind, at: [f32; 2], gauge: &Gauge, size: [f32; 2]) {
        let Some(mut held) = self.drag.take() else {
            return;
        };
        let shown = self.shown(mind, gauge, size);
        let by = [0, 1].map(|i| (at[i] - held.from[i]) / shown.scale);
        if held.by.is_some() || by[0].hypot(by[1]) > SLACK {
            held.by = Some(by);
            held.drop = shown.places.drop_at(shown.point(at), &held.way);
        }
        self.drag = Some(held);
    }
}

fn inside([px, py]: [f32; 2], [x, y, w, h]: [f32; 4]) -> bool {
    (x..=x + w).contains(&px) && (y..=y + h).contains(&py)
}
