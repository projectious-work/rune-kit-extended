//! Draws a [`Mind`] of a canvas, and lets the user write and arrange it.

use std::rc::Rc;

use rune::{Anim, Drag, El, Key, KeyEvent, LiveRegion, Phase, Tx, el};
use rune_kit::Kit;

use super::{ObjectLink, Setting};
use crate::model::canvas::{Mind, MindStep, Object};
use crate::view::messages::CanvasMindMessages;

mod act;
mod bar;
mod face;
mod gauge;
#[cfg(test)]
mod tests;

use act::Act;
pub(in crate::view) use act::MindState;
use gauge::Gauge;

/// How far a pointer moves before it drags a topic, in points of the map.
const SLACK: f32 = 5.0;

/// What the handlers of a live map share.
struct Link<S> {
    object: ObjectLink<S>,
    key: Rc<str>,
    gauge: Gauge,
    size: [f32; 2],
    messages: Rc<CanvasMindMessages>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            object: self.object.clone(),
            key: Rc::clone(&self.key),
            gauge: self.gauge,
            size: self.size,
            messages: Rc::clone(&self.messages),
        }
    }
}

impl<S: 'static> Link<S> {
    /// The part that has the focus while no text is written.
    fn tree(&self) -> String {
        self.key.to_string()
    }

    fn field(&self) -> String {
        format!("{}/write", self.key)
    }

    fn topic(&self, way: &[usize]) -> String {
        way.iter().fold(format!("{}/topic", self.key), |key, at| {
            format!("{key}/{at}")
        })
    }

    fn mind(&self, s: &S) -> Option<Mind> {
        match (self.object.object)(s)? {
            Object::Mind(mind) => Some(mind),
            _ => None,
        }
    }

    /// Does something in the map. The answer is how far its left top corner moved.
    fn run(&self, s: &mut S, act: Act, tx: &mut Tx) -> [f32; 2] {
        let Some(mind) = self.mind(s) else {
            return [0.0; 2];
        };
        let state = &mut (self.object.state_mut)(s).mind;
        let wrote = state.writing.is_some();
        // What a press means is seen already, and must not move away under the pointer.
        let pressed = matches!(
            act,
            Act::Done | Act::Choose(_) | Act::Turn(_) | Act::Drop(..)
        );
        let done = state.act(&mind, act, &self.gauge, self.size);
        let writes = state.writing.is_some();
        if done.refused {
            tx.announce(self.messages.full.clone(), LiveRegion::Polite);
        }
        let size = done.change.as_ref().map_or(self.size, |c| c.size);
        let by = self.take(s, done.change, tx);
        if !pressed && let Some(mind) = self.mind(s) {
            let state = &(self.object.state_mut)(s).mind;
            if let Some(area) = state.area(&mind, &self.gauge, size) {
                (self.object.show)(s, area);
            }
        }
        if writes {
            tx.focus(self.field(), true);
        } else if wrote {
            tx.focus(self.tree(), false);
        }
        by
    }

    /// Ends the writing, and leaves the focus where it is.
    fn settle(&self, s: &mut S, tx: &mut Tx) {
        if let Some(mind) = self.mind(s) {
            let state = &mut (self.object.state_mut)(s).mind;
            let done = state.act(&mind, Act::Done, &self.gauge, self.size);
            self.take(s, done.change, tx);
        }
    }

    /// Gives a changed map to the canvas.
    fn take(&self, s: &mut S, change: Option<act::Change>, tx: &mut Tx) -> [f32; 2] {
        let mut by = [0.0; 2];
        if let Some(change) = change {
            by = change.shift;
            (self.object.state_mut)(s).shift = by;
            (self.object.change)(s, Object::Mind(change.mind), Some(change.size), tx);
        }
        by
    }

    fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        // The field has its own keys, and those that it leaves mean nothing here.
        if (self.object.state_mut)(s).mind.writing.is_some() {
            return false;
        }
        if event.key == Key::Escape {
            let state = &mut (self.object.state_mut)(s).mind;
            if state.drag.take().is_none() {
                (self.object.leave)(s, tx);
            }
            return true;
        }
        if event.is_command('c') || event.is_command('x') {
            let Some(mind) = self.mind(s) else {
                return false;
            };
            let way = (self.object.state_mut)(s).mind.at.clone();
            if let Some(topic) = mind.get(&way) {
                tx.copy(topic.outline());
                if event.is_command('x') {
                    self.run(s, Act::Remove, tx);
                }
            }
            return true;
        }
        if event.is_command('v') {
            let link = self.clone();
            tx.read_clipboard(move |s: &mut S, content, tx| {
                link.run(s, Act::Paste(content.text().to_owned()), tx);
            });
            return true;
        }
        if event.key == Key::Function(10) && event.mods.alt {
            tx.focus(bar::first(&self.key), true);
            return true;
        }
        match act_of(event) {
            Some(act) => {
                self.run(s, act, tx);
                true
            }
            None => false,
        }
    }

    fn drag(&self, s: &mut S, drag: &Drag, tx: &mut Tx) {
        let at = [drag.x, drag.y];
        match drag.phase {
            _ if drag.cancelled() => {
                (self.object.state_mut)(s).mind.drag = None;
            }
            Phase::Down => {
                tx.focus(self.tree(), false);
                let Some(mind) = self.mind(s) else {
                    return;
                };
                let state = &mut (self.object.state_mut)(s).mind;
                let (press, act) = state.pressed(&mind, at, drag.clicks, &self.gauge, self.size);
                let by = self.run(s, act, tx);
                if let Some(way) = press {
                    let state = &mut (self.object.state_mut)(s).mind;
                    state.hold(way, [at[0] - by[0], at[1] - by[1]]);
                }
            }
            Phase::Move => {
                let Some(mind) = self.mind(s) else {
                    return;
                };
                let state = &mut (self.object.state_mut)(s).mind;
                state.pull(&mind, at, &self.gauge, self.size);
            }
            Phase::Up => {
                let held = (self.object.state_mut)(s).mind.drag.take();
                if let Some((way, drop)) = held.and_then(|held| Some((held.way, held.drop?))) {
                    self.run(s, Act::Drop(way, drop), tx);
                }
            }
        }
    }
}

/// What a key does while no text is written.
fn act_of(event: &KeyEvent) -> Option<Act> {
    let mods = event.mods;
    if mods.cmd || mods.ctrl {
        return None;
    }
    let step = match event.key {
        Key::Left => Some(MindStep::Left),
        Key::Right => Some(MindStep::Right),
        Key::Up => Some(MindStep::Up),
        Key::Down => Some(MindStep::Down),
        _ => None,
    };
    if let Some(step) = step {
        return Some(if mods.alt {
            Act::Move(step)
        } else {
            Act::Go(step)
        });
    }
    match &event.key {
        _ if mods.alt => None,
        Key::Tab if !mods.shift => Some(Act::Below),
        Key::Enter => Some(Act::Beside),
        Key::Function(2) => Some(Act::Write),
        Key::Backspace | Key::Delete => Some(Act::Remove),
        Key::Text(text) if text == " " => Some(Act::Fold),
        Key::Text(text) => Some(Act::Type(text.clone())),
        _ => None,
    }
}

/// The object at its own size. Only what is `live` in the setting takes input.
pub(in crate::view) fn view<S: 'static>(
    object: &Mind,
    setting: &Setting<'_>,
    link: &ObjectLink<S>,
) -> El {
    let kit = setting.kit;
    let link = Link {
        object: link.clone(),
        key: setting.key.into(),
        gauge: Gauge::new(kit),
        size: setting.size,
        messages: Rc::new(kit.ext::<CanvasMindMessages>().into_owned()),
    };
    let state = &setting.state.mind;
    let shown = state.shown(object, &link.gauge, setting.size);
    let map = el()
        .absolute(shown.off[0], shown.off[1])
        .size(shown.places.size[0], shown.places.size[1])
        .origin(0.0, 0.0)
        .scale(shown.scale)
        .scale_motion(Anim::INSTANT)
        .children(face::parts(&shown, setting, &link));
    let [wide, high] = setting.size;
    if !setting.live {
        return el().size(wide, high).child(map).a11y_hidden();
    }
    let [tabs, keys, drags] = std::array::from_fn(|_| link.clone());
    let tree = el()
        .key(link.tree())
        .absolute(0.0, 0.0)
        .size(wide, high)
        .role("tree")
        .label(link.messages.name.clone())
        .description(link.messages.help.clone())
        .focusable(true)
        .no_focus_ring()
        .active_descendant(link.topic(&state.at))
        .hit()
        // Before the focus goes on with the Tab key.
        .on_key_preview(move |s: &mut S, event, tx| {
            event.key == Key::Tab && !event.mods.shift && tabs.key(s, event, tx)
        })
        .on_key(move |s: &mut S, event, tx| keys.key(s, event, tx))
        .on_drag(move |s: &mut S, drag: &mut Drag, tx| drags.drag(s, drag, tx))
        .child(map);
    el().size(wide, high)
        .child(tree)
        .child(bar::bar(object, setting, &link))
}

/// The colors and sizes of `kit` that the parts share.
fn line(kit: &Kit) -> f32 {
    crate::view::tokens::measures(kit).shape.line_strong
}
