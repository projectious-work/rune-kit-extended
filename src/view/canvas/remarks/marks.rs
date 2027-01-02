//! The marks of the conversations on the drawing. They keep their size at every scale, and stand
//! together as one where they would cover each other.

use rune::{Align, Anim, Color, Cursor, Drag, El, Key, KeyEvent, Phase, Tx, el, text};
use rune_kit::Kit;

use crate::model::base::Id;
use crate::model::base::effort::brief;
use crate::view::canvas::camera::Camera;
use crate::view::canvas::paint::Colors;
use crate::view::canvas::state::CanvasState;
use crate::view::canvas::view::Link;
use crate::view::messages::fill;
use crate::view::render::{Over, over};
use crate::view::tokens::{caption, measures};

/// The size of a mark, as a share of a target for a finger.
const SIZE: f32 = 0.68;
/// How near two marks stand as one, as a share of the size of a mark.
const NEAR: f32 = 0.8;
/// The most marks in view.
const MOST: usize = 300;
/// The least way of the pointer that moves a mark, in points.
const STILL: f32 = 4.0;
/// How far an arrow key moves a mark, in points of the view.
const STEP: f32 = 10.0;
/// The most characters of a comment that show beside its mark.
const PEEK: usize = 160;
/// How large the drawing gets at most when marks are taken apart.
const APART: f32 = 8.0;

/// Conversations at one place of the view.
struct Group {
    at: [f32; 2],
    /// The box around their places in the drawing.
    area: [f32; 4],
    /// Their places in the list.
    all: Vec<usize>,
}

/// Puts conversations that would cover each other together. The one that is open stands alone.
fn groups(
    places: &[(usize, [f32; 2])],
    camera: &Camera,
    view: [f32; 2],
    size: f32,
    alone: Option<usize>,
) -> Vec<Group> {
    let mut out: Vec<Group> = Vec::new();
    for &(index, at) in places {
        let [x, y] = camera.place(at);
        let seen = x > -size && y > 0.0 && x < view[0] && y < view[1] + size;
        if !seen {
            continue;
        }
        let near = |group: &&mut Group| {
            let own = alone.is_some_and(|own| own == index || group.all.contains(&own));
            let [dx, dy] = [group.at[0] - x, group.at[1] - y];
            !own && dx.abs().max(dy.abs()) < NEAR * size
        };
        if let Some(group) = out.iter_mut().find(near) {
            group.all.push(index);
            let [left, top, w, h] = group.area;
            let [right, low] = [(left + w).max(at[0]), (top + h).max(at[1])];
            let [left, top] = [left.min(at[0]), top.min(at[1])];
            group.area = [left, top, right - left, low - top];
        } else if out.len() < MOST {
            out.push(Group {
                at: [x, y],
                area: [at[0], at[1], 0.0, 0.0],
                all: vec![index],
            });
        }
    }
    out
}

/// The first letters of the first and the last part of a name.
fn initials(name: &str) -> String {
    let first = |word: &str| word.chars().next();
    let mut words = name.split_whitespace();
    let one = words.next().and_then(first);
    let last = words.next_back().and_then(first);
    let letters = one.into_iter().chain(last);
    letters.flat_map(char::to_uppercase).collect()
}

/// What draws the marks.
struct Marks<'a, S> {
    link: &'a Link<S>,
    state: &'a CanvasState,
    kit: &'a Kit,
    colors: &'a Colors,
    camera: Camera,
    /// The size of a mark, and of the room that takes a press.
    size: f32,
    room: f32,
}

/// What a mark says.
struct Face {
    key: String,
    letters: String,
    done: bool,
    active: bool,
    color: Color,
}

/// All marks in view, the open one last and so on top.
pub(in crate::view::canvas) fn marks<S: 'static>(
    link: &Link<S>,
    state: &CanvasState,
    kit: &Kit,
    colors: &Colors,
    camera: Camera,
) -> Vec<El> {
    if state.talk.hidden || !state.hears() {
        return Vec::new();
    }
    let touch = measures(kit).size.touch;
    let size = (SIZE * touch).round();
    let marks = Marks {
        link,
        state,
        kit,
        colors,
        camera,
        size,
        room: measures(kit).target.max(size),
    };
    let places = state.talk.book.places(&state.canvas);
    let list = &state.talk.list;
    let shown = list.threads().enumerate().filter(|(_, t)| list.shows(t));
    let held = state.talk.held.as_ref();
    let shown: Vec<(usize, [f32; 2])> = shown
        .filter_map(|(at, thread)| {
            let held = held.filter(|(id, _)| *id == thread.id).map(|(_, at)| *at);
            Some((at, held.or_else(|| places.get(at).copied())?))
        })
        .collect();
    let active = held.map(|(id, _)| id).or(list.active());
    let active = active.and_then(|id| list.threads().position(|t| t.id == *id));
    let mut groups = groups(&shown, &camera, state.view.get(), size, active);
    groups.sort_by_key(|group| active.is_some_and(|active| group.all.contains(&active)));
    let mut out: Vec<El> = groups
        .iter()
        .filter_map(|group| marks.mark(group))
        .collect();
    out.extend(marks.draft());
    out
}

impl<S: 'static> Marks<'_, S> {
    fn mark(&self, group: &Group) -> Option<El> {
        match group.all.as_slice() {
            [only] => self.single(*only, group.at),
            _ => Some(self.several(group)),
        }
    }

    /// The drop with letters, whose point is at its place.
    fn drop(&self, face: Face, [x, y]: [f32; 2]) -> El {
        let size = self.size;
        let layout = measures(self.kit);
        let (line, strong) = (layout.shape.line_strong, face.color);
        let ground = self.colors.ground;
        let (fill, ink) = if face.active {
            (strong, ground)
        } else {
            (ground, strong)
        };
        let half = size / 2.0;
        let mut lines = vec![
            Over::Area(vec![[0.0, size], [0.0, half], [half, size]], strong),
            Over::Round([half, half], half, fill, line, strong),
        ];
        if face.done {
            let tick = [[0.3, 0.52], [0.45, 0.67], [0.72, 0.36]].map(|p| p.map(|v| v * size));
            lines.push(Over::Line(tick.into(), false, line, ink));
        }
        let letters = (!face.done).then(|| {
            let mut style = caption(self.kit);
            style.weight = self.kit.ty.ui_medium.weight;
            text(face.letters)
                .font(style)
                .color(ink)
                .align(Align::Center)
                .w_full()
                .a11y_hidden()
        });
        let drop = el()
            .absolute(0.0, self.room - size)
            .size(size, size)
            .items_center()
            .justify_center()
            .child(over(format!("{}/drop", face.key), lines))
            .children(letters);
        el().key(face.key)
            .absolute(x, y - self.room)
            // It stays at its place while the drawing moves.
            .frame_motion(Anim::INSTANT)
            .size(self.room, self.room)
            .role("button")
            .selection_enabled(false)
            .focusable(true)
            .focus_ring(line, layout.space.hairline, self.kit.c.border_focus)
            .radius(layout.shape.control)
            .cursor(Cursor::Pointer)
            .hit()
            .child(drop)
    }

    fn single(&self, index: usize, at: [f32; 2]) -> Option<El> {
        let state = self.state;
        let words = state.talk.words.borrow();
        let thread = state.talk.list.threads().nth(index)?;
        let first = state.talk.book.threads().get(index)?.notes().first()?;
        let said = thread.comments.first()?;
        let tint = match state.people().get(&first.author) {
            Some(person) => person.tint(HUES),
            None => crate::model::base::Person::new(first.author.clone(), "").tint(HUES),
        };
        let id = thread.id.clone();
        let face = Face {
            key: format!("{}/remark/{}", self.link.key, id.key_part()),
            letters: initials(&said.author),
            done: thread.resolved,
            active: state.talk.list.active() == Some(&id),
            // The first one is gray, which stands for what is done.
            color: self.colors.tokens.ink[if thread.resolved { 1 } else { 2 + tint }],
        };
        let count = thread.comments.len().to_string();
        let name = [
            ("name", said.author.as_str()),
            ("about", &thread.about),
            ("count", &count),
        ];
        let end = said.text.char_indices().nth(PEEK).map(|(end, _)| end);
        let peek = end.map_or_else(
            || said.text.clone(),
            |end| format!("{}…", &said.text[..end]),
        );
        let mark = self
            .drop(face, at)
            .label(brief(fill(&words.own.mark, &name)))
            .help(brief(format!("{}: {peek}", said.author)));
        let mark = if state.talks() {
            mark.description(words.own.mark_help.clone())
        } else {
            mark
        };
        Some(self.moved(mark, id))
    }

    /// Lets the user open a mark and drag it elsewhere.
    fn moved(&self, mark: El, id: Id) -> El {
        let camera = self.camera;
        let reach = self.size / 2.0 / camera.scale;
        let [keys, drags] = std::array::from_fn(|_| (self.link.clone(), id.clone()));
        mark.on_key(move |s: &mut S, event: &KeyEvent, tx: &mut Tx| {
            let (link, id) = &keys;
            let mods = event.mods;
            if mods.cmd || mods.ctrl || mods.alt || mods.shift {
                return false;
            }
            let by = match &event.key {
                Key::Enter => return opened(link, s, id, tx),
                Key::Text(t) if t == " " => return opened(link, s, id, tx),
                Key::Left => [-STEP, 0.0],
                Key::Right => [STEP, 0.0],
                Key::Up => [0.0, -STEP],
                Key::Down => [0.0, STEP],
                _ => return false,
            };
            let state = (link.get_mut)(s);
            let Some(from) = state.place_of(id).filter(|_| state.talks()) else {
                return false;
            };
            let to = [0, 1].map(|i| from[i] + by[i] / camera.scale);
            let change = state.move_remark(id, to, 0.0);
            link.tell(s, change, tx);
            true
        })
        .on_drag(move |s: &mut S, drag: &mut Drag, tx: &mut Tx| {
            let (link, id) = &drags;
            let state = (link.get_mut)(s);
            let far = drag.dx.hypot(drag.dy) >= STILL;
            match drag.phase {
                Phase::Down => {
                    // The drawing must not move away because it grows.
                    state.camera_mut();
                    // Where the mark was when it was taken.
                    drag.data_xy = state.place_of(id).unwrap_or_default();
                }
                Phase::Move => {
                    if state.talks() && (far || state.talk.held.is_some()) {
                        let by = [drag.dx, drag.dy];
                        let to = [0, 1].map(|i| drag.data_xy[i] + by[i] / camera.scale);
                        state.talk.held = Some((id.clone(), to));
                    }
                }
                Phase::Up => match state.talk.held.take() {
                    Some((_, to)) if !drag.cancelled() => {
                        let change = state.move_remark(id, to, reach / 2.0);
                        link.tell(s, change, tx);
                    }
                    None if !drag.cancelled() => {
                        opened(link, s, id, tx);
                    }
                    _ => {}
                },
            }
        })
    }

    /// Several conversations as one mark. A press shows them larger, or opens the next one where that does
    /// not take them apart.
    fn several(&self, group: &Group) -> El {
        let words = self.state.talk.words.borrow();
        let list = &self.state.talk.list;
        let ids = group.all.iter().filter_map(|at| list.threads().nth(*at));
        let ids: Vec<Id> = ids.map(|thread| thread.id.clone()).collect();
        let count = ids.len().to_string();
        let first = ids.first().map(|id| id.key_part().into_owned());
        let face = Face {
            key: format!(
                "{}/remarks-near/{}",
                self.link.key,
                first.unwrap_or_default()
            ),
            letters: count.clone(),
            done: false,
            active: true,
            color: self.colors.tokens.ink[0],
        };
        let name = fill(&words.own.marks, &[("count", &count)]);
        let wide = group.area[2].max(group.area[3]);
        // As large as it takes to see them side by side, if they stand at even distances.
        let gaps = ids.len().saturating_sub(1) as f32;
        let scale = (gaps * self.size / wide.max(f32::EPSILON)).min(APART);
        let parts = scale > self.camera.scale * 1.05;
        let middle = [0, 1].map(|i| group.area[i] + group.area[i + 2] / 2.0);
        let link = self.link.clone();
        self.drop(face, group.at)
            .label(name.clone())
            .help(name)
            .on_press(move |s: &mut S, tx: &mut Tx| {
                if !parts {
                    let state = (link.get_mut)(s);
                    if let Some(id) = ids.first() {
                        let id = id.clone();
                        state.talk.hidden = false;
                        link.open_mark(s, &id, tx);
                    }
                    return;
                }
                let state = (link.get_mut)(s);
                let view = state.view.get();
                let camera = state.camera_mut();
                camera.scale = scale;
                camera.at = [0, 1].map(|i| middle[i] - view[i] / scale / 2.0);
            })
    }

    /// The place of the comment that is being written.
    fn draft(&self) -> Option<El> {
        let spot = self.state.talk.draft.as_ref()?;
        let element = spot.on.as_ref();
        let element = element.and_then(|(id, _)| self.state.canvas.get(id));
        let at = self.camera.place(spot.place(element));
        let face = Face {
            key: format!("{}/remark-draft", self.link.key),
            letters: "+".into(),
            done: false,
            active: true,
            color: self.colors.tokens.chosen,
        };
        let name = self.state.talk.words.borrow().own.draft.clone();
        Some(
            self.drop(face, at)
                .role("img")
                .label(name)
                .focusable(false)
                .cursor(Cursor::Default),
        )
    }
}

/// How many colors people have here.
const HUES: usize = 7;

fn opened<S: 'static>(link: &Link<S>, s: &mut S, id: &Id, tx: &mut Tx) -> bool {
    link.open_mark(s, id, tx);
    true
}

impl CanvasState {
    /// Where a conversation is on the drawing.
    fn place_of(&self, id: &Id) -> Option<[f32; 2]> {
        let spot = self.talk.book.get(id)?.spot();
        let element = spot.on.as_ref();
        Some(spot.place(element.and_then(|(id, _)| self.canvas.get(id))))
    }
}
