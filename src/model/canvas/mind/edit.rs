//! Changes of a mind map. Each gives the way to the topic that is meant afterwards.

use super::{CYCLE, Mind, MindFlow, Topic};
use crate::model::base::ModelError;
use crate::model::canvas::CanvasColor;

/// A way after the topic at `gone` was taken out, or `None` where the way led through it.
pub(crate) fn without(way: &[usize], gone: &[usize]) -> Option<Vec<usize>> {
    let mut way = way.to_vec();
    if way.starts_with(gone) {
        return None;
    }
    if let Some((last, before)) = gone.split_last()
        && way.len() >= gone.len()
        && way.starts_with(before)
        && way[before.len()] > *last
    {
        way[before.len()] -= 1;
    }
    Some(way)
}

impl Mind {
    fn get_mut(&mut self, way: &[usize]) -> Option<&mut Topic> {
        way.iter()
            .try_fold(&mut self.root, |topic, at| topic.topics.get_mut(*at))
    }

    /// Writes down the sides and colors that the map has given, so that they stay as topics come and go.
    fn hold(&mut self) {
        let both = self.flow == MindFlow::Both;
        for (at, left) in self.sides().into_iter().enumerate() {
            let color = self.color(&[at]);
            let topic = &mut self.root.topics[at];
            topic.color = topic.color.or(color);
            if both {
                topic.left = Some(left);
            }
        }
    }

    /// The color of the cycle that the fewest topics next to the middle have.
    fn next_color(&self) -> CanvasColor {
        let uses = |hue: &&crate::model::canvas::Hue| {
            let color = Some(CanvasColor::Named(**hue));
            let same = self.root.topics.iter().filter(|t| t.color == color);
            same.count()
        };
        CanvasColor::Named(*CYCLE.iter().min_by_key(uses).unwrap_or(&CYCLE[0]))
    }

    /// Puts a topic below the one at `below`, at a place among those there, and opens that one. Next to
    /// the middle it gets a color and the side that has room, where it has none.
    ///
    /// # Errors
    ///
    /// No topic at `below`, or more than the limits allow. The map is then as it was.
    pub fn add(
        &mut self,
        below: &[usize],
        at: usize,
        mut topic: Topic,
    ) -> Result<Vec<usize>, ModelError> {
        let before = self.clone();
        self.hold();
        if below.is_empty() {
            topic.color = topic.color.or_else(|| Some(self.next_color()));
            if self.flow == MindFlow::Both && topic.left.is_none() {
                let rows = |left: bool| -> usize {
                    let there = self.root.topics.iter().filter(|t| t.left == Some(left));
                    there.map(Topic::rows).sum()
                };
                topic.left = Some(rows(true) < rows(false));
            }
        }
        let Some(parent) = self.get_mut(below) else {
            return Err(super::limit("mind_place"));
        };
        let at = at.min(parent.topics.len());
        parent.topics.insert(at, topic);
        parent.folded = false;
        if let Err(problem) = self.check() {
            *self = before;
            return Err(problem);
        }
        Ok([below, &[at]].concat())
    }

    /// Puts a topic after the last one below this one.
    ///
    /// # Errors
    ///
    /// As [`Mind::add`].
    pub fn add_below(&mut self, way: &[usize], topic: Topic) -> Result<Vec<usize>, ModelError> {
        self.add(way, usize::MAX, topic)
    }

    /// Puts a topic after this one, on the same side. There is none beside the middle, below which it
    /// goes then.
    ///
    /// # Errors
    ///
    /// As [`Mind::add`].
    pub fn add_beside(
        &mut self,
        way: &[usize],
        mut topic: Topic,
    ) -> Result<Vec<usize>, ModelError> {
        let Some((last, before)) = way.split_last() else {
            return self.add_below(way, topic);
        };
        if before.is_empty() && self.flow == MindFlow::Both {
            topic.left = topic.left.or(self.sides().get(*last).copied());
        }
        self.add(before, last + 1, topic)
    }

    /// Takes a topic away with all that follows from it. That in the middle stays. The way is that of the
    /// topic beside it, or of the one before it.
    pub fn remove(&mut self, way: &[usize]) -> Option<Vec<usize>> {
        let (last, before) = way.split_last()?;
        self.get(way)?;
        self.hold();
        let parent = self.get_mut(before)?;
        parent.topics.remove(*last);
        let left = parent.topics.len();
        if left == 0 {
            parent.folded = false;
            return Some(before.to_vec());
        }
        Some([before, &[(*last).min(left - 1)]].concat())
    }

    /// Moves a topic with all that follows from it below another one, before the topic that is at `at`
    /// there now. `left` is its side next to the middle. A topic cannot go below itself, and one that
    /// would then be where it is stays; the answer is `None` for both.
    pub fn shift(
        &mut self,
        way: &[usize],
        below: &[usize],
        at: usize,
        left: Option<bool>,
    ) -> Option<Vec<usize>> {
        let (last, old) = way.split_last()?;
        if below.starts_with(way) {
            return None;
        }
        self.get(way)?;
        let many = self.get(below)?.topics.len();
        let at = at.min(many);
        let same = old == below;
        let at = if same && at > *last { at - 1 } else { at };
        let turns = below.is_empty() && self.flow == MindFlow::Both && {
            let now = self.sides().get(*last).copied();
            !same || (left.is_some() && left != now)
        };
        if same && at == *last && !turns {
            return None;
        }
        let before = self.clone();
        self.hold();
        let parent = self.get_mut(old)?;
        let mut topic = parent.topics.remove(*last);
        if parent.topics.is_empty() {
            parent.folded = false;
        }
        if below.is_empty() {
            topic.left = left.or(topic.left);
        } else {
            topic.left = None;
        }
        if old.is_empty() && !below.is_empty() {
            // It takes the color of its new branch, as if it had been written there.
            topic.color = None;
        }
        let below = without(below, way)?;
        if let Ok(to) = self.add(&below, at, topic) {
            Some(to)
        } else {
            *self = before;
            None
        }
    }

    /// Moves a topic one place towards the start, or the end, among those on its side.
    pub fn nudge(&mut self, way: &[usize], on: bool) -> Option<Vec<usize>> {
        let (last, before) = way.split_last()?;
        let many = self.get(before)?.topics.len();
        let sides = self.sides();
        let same = |at: &usize| !before.is_empty() || sides.get(*at) == sides.get(*last);
        let to = if on {
            (last + 1..many).find(same)? + 1
        } else {
            (0..*last).rev().find(same)?
        };
        let left = before.is_empty().then(|| sides.get(*last).copied());
        self.shift(way, before, to, left.flatten())
    }

    /// Moves a topic beside the one before it.
    pub fn raise(&mut self, way: &[usize]) -> Option<Vec<usize>> {
        let (_, before) = way.split_last()?;
        let (last, above) = before.split_last()?;
        let left = above.is_empty().then(|| self.sides().get(*last).copied());
        self.shift(way, above, last + 1, left.flatten())
    }

    /// Moves a topic below the one that stands before it on its side.
    pub fn lower(&mut self, way: &[usize]) -> Option<Vec<usize>> {
        let (last, before) = way.split_last()?;
        let sides = self.sides();
        let same = |at: &usize| !before.is_empty() || sides.get(*at) == sides.get(*last);
        let to = (0..*last).rev().find(same)?;
        self.shift(way, &[before, &[to]].concat(), usize::MAX, None)
    }

    /// Writes the text of a topic.
    ///
    /// # Errors
    ///
    /// More than the limits allow. The map is then as it was.
    pub fn write(&mut self, way: &[usize], text: &str) -> Result<(), ModelError> {
        if text.len() > super::TOPIC_TEXT {
            return Err(super::limit("mind_text"));
        }
        if let Some(topic) = self.get_mut(way) {
            text.clone_into(&mut topic.text);
        }
        Ok(())
    }

    /// Hides or shows what follows from a topic. The answer is whether anything changed.
    pub fn fold(&mut self, way: &[usize], folded: bool) -> bool {
        let changes = self
            .get(way)
            .is_some_and(|topic| !topic.topics.is_empty() && topic.folded != folded);
        if changes {
            // Before, so that the others stay where they were with more or fewer topics to show.
            self.hold();
            if let Some(topic) = self.get_mut(way) {
                topic.folded = folded;
            }
        }
        changes
    }

    /// Gives a topic and what follows from it a color, or with `None` that of the topic before it.
    pub fn paint(&mut self, way: &[usize], color: Option<CanvasColor>) {
        fn clear(topic: &mut Topic) {
            topic.color = None;
            topic.topics.iter_mut().for_each(clear);
        }
        self.hold();
        if let Some(topic) = self.get_mut(way) {
            if !way.is_empty() {
                clear(topic);
            }
            topic.color = color;
        }
    }
}
