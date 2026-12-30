//! The overview map of a canvas, and the list of all that stands on it.

mod contents;

use std::cell::RefCell;
use std::rc::Rc;

use rune::{Color, Cursor, Drag, El, Key, KeyEvent, Phase, Tx, el};
use rune_kit::Kit;

use crate::model::canvas::{
    Canvas, CanvasColor, Deck, Element, Form, Hue, Stop, StopKind, Way, bounds, united, way,
};
use crate::view::messages::{CanvasSlidesMessages, fill};
use crate::view::render::{Small, miniature};
use crate::view::tokens::{CanvasTokens, exact, measures};

pub use contents::ContentsList;

/// The most elements that the map draws: the largest ones.
const DRAWN: usize = 2_000;
/// The most points of one line on the map.
const POINTS: usize = 24;
/// The room around the drawing on the map, as a share of it.
const ROOM: f32 = 0.04;
/// How far an arrow key moves the view, as a share of what it shows.
const STEP: f32 = 0.25;
/// The usual size of the map in heights of a finger.
const USUAL: [f32; 2] = [4.0, 3.0];

/// What the map and the list keep from one build to the next. The host stores it.
#[derive(Debug, Default)]
pub struct OverviewState {
    /// While the pointer holds the map: the part of the drawing that the map shows, which stays the
    /// same until it lets go, and how far the middle of the view is from the pointer.
    held: Option<([f32; 4], [f32; 2])>,
    blocks: RefCell<Option<(Canvas, Rc<Blocks>)>>,
    way: RefCell<Option<(Canvas, Deck, Rc<Way>)>>,
}

impl OverviewState {
    /// The way through the canvas. It is made anew only when the canvas or the deck has changed.
    pub fn way(&self, canvas: &Canvas, deck: &Deck) -> Rc<Way> {
        let mut kept = self.way.borrow_mut();
        if let Some((of, by, way)) = &*kept
            && same(of, canvas)
            && by == deck
        {
            return Rc::clone(way);
        }
        let way = Rc::new(Way::of(canvas, deck));
        *kept = Some((canvas.clone(), deck.clone(), Rc::clone(&way)));
        way
    }

    fn blocks(&self, canvas: &Canvas) -> Rc<Blocks> {
        let mut kept = self.blocks.borrow_mut();
        if let Some((of, blocks)) = &*kept
            && same(of, canvas)
        {
            return Rc::clone(blocks);
        }
        let blocks = Rc::new(Blocks::of(canvas));
        *kept = Some((canvas.clone(), Rc::clone(&blocks)));
        blocks
    }
}

/// Whether two canvases share all their elements. The kept one holds them, so that no other element can
/// take their place in the memory.
fn same(a: &Canvas, b: &Canvas) -> bool {
    let (a, b) = (a.shared(), b.shared());
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| Rc::ptr_eq(a, b))
}

/// What the map draws, in points of the drawing.
#[derive(Debug, Default)]
struct Blocks {
    /// The box around all elements; `None` for an empty canvas.
    area: Option<[f32; 4]>,
    all: Vec<Block>,
}

#[derive(Debug)]
struct Block {
    area: [f32; 4],
    shape: BlockShape,
    color: Option<CanvasColor>,
}

#[derive(Debug, PartialEq)]
enum BlockShape {
    /// A filled box.
    Box,
    /// A filled ellipse.
    Oval,
    /// The outline of a shape without a fill.
    Outline,
    /// A line through points.
    Line(Vec<[f32; 2]>),
    /// A text, which is quieter than a filled shape.
    Text,
    /// A frame.
    Frame,
}

impl Blocks {
    fn of(canvas: &Canvas) -> Blocks {
        let areas: Vec<[f32; 4]> = canvas.elements().map(bounds).collect();
        let whole = areas.iter().copied().reduce(united);
        // The smallest ones would be specks.
        let mut large: Vec<usize> = (0..areas.len()).collect();
        let side = |at: usize| areas[at][2].max(areas[at][3]);
        if large.len() > DRAWN {
            large.sort_by(|&a, &b| side(b).total_cmp(&side(a)));
            large.truncate(DRAWN);
            large.sort_unstable();
        }
        let elements: Vec<&Element> = canvas.elements().collect();
        let blocks = large
            .into_iter()
            .map(|at| Block::of(elements[at], areas[at]));
        Blocks {
            area: whole,
            all: blocks.collect(),
        }
    }
}

impl Block {
    fn of(element: &Element, area: [f32; 4]) -> Block {
        let fill = element.look.fill;
        let few = |points: Vec<[f32; 2]>| -> Vec<[f32; 2]> {
            let every = points.len().div_ceil(POINTS).max(1);
            let last = points.last().copied().filter(|_| every > 1);
            points.into_iter().step_by(every).chain(last).collect()
        };
        let (shape, color) = match &element.form {
            Form::Frame(_) => (BlockShape::Frame, None),
            Form::Line(line) => {
                let [x, y, ..] = element.area;
                let points = way(line).into_iter().map(|p| [p[0] + x, p[1] + y]);
                (
                    BlockShape::Line(few(points.collect())),
                    Some(element.look.ink),
                )
            }
            Form::Pen(_) => (
                BlockShape::Line(few(element.points())),
                Some(element.look.ink),
            ),
            Form::Text(_) => (BlockShape::Text, Some(element.look.ink)),
            Form::Image(_) | Form::Object(_) => (BlockShape::Box, fill),
            _ if fill.is_none() => (BlockShape::Outline, Some(element.look.ink)),
            Form::Ellipse => (BlockShape::Oval, fill),
            _ => (BlockShape::Box, fill),
        };
        Block { area, shape, color }
    }

    fn drawn(
        &self,
        place: impl Fn([f32; 2]) -> [f32; 2],
        [line, scale]: [f32; 2],
        tokens: &CanvasTokens,
    ) -> Small {
        let [x, y, w, h] = self.area;
        let [left, top] = place([x, y]);
        let at = [left, top, (w * scale).max(line), (h * scale).max(line)];
        let area = color(self.color, &tokens.area);
        let strong = color(self.color, &tokens.hatch);
        match &self.shape {
            BlockShape::Box => Small::Box(at, strong),
            BlockShape::Oval => Small::Oval(at, strong),
            BlockShape::Text => Small::Box(at, area),
            BlockShape::Outline => Small::Frame(at, line, strong),
            BlockShape::Frame => Small::Frame(at, line, tokens.ink[1]),
            BlockShape::Line(points) => {
                Small::Line(points.iter().map(|p| place(*p)).collect(), line, strong)
            }
        }
    }
}

/// A stop on the way through a canvas in words, as the list of its contents shows it and as a
/// screen reader says it: what it is, its text, and what a line leads from and to.
pub fn say_stop(stop: &Stop, messages: &CanvasSlidesMessages) -> String {
    let at = match stop.kind {
        StopKind::Frame => 0,
        StopKind::Rectangle => 1,
        StopKind::Diamond => 2,
        StopKind::Ellipse => 3,
        StopKind::Outline => 4,
        StopKind::Line => 5,
        StopKind::Arrow => 6,
        StopKind::Pen => 7,
        StopKind::Text => 8,
        StopKind::Picture => 9,
        StopKind::Note => 10,
        StopKind::Card => 11,
        StopKind::Table => 12,
        StopKind::Records => 13,
        StopKind::Mind => 14,
        StopKind::Slot => 15,
    };
    let kind = messages.kinds[at].as_str();
    let what = if stop.ids.len() > 1 {
        fill(
            &messages.pen_lines,
            &[("count", stop.ids.len().to_string().as_str())],
        )
    } else if stop.name.is_empty() {
        kind.to_owned()
    } else {
        fill(&messages.named, &[("kind", kind), ("name", &stop.name)])
    };
    let line = ("line", what.as_str());
    match &stop.ends {
        [Some(from), Some(to)] => fill(&messages.between, &[line, ("from", from), ("to", to)]),
        [Some(from), None] => fill(&messages.from, &[line, ("from", from)]),
        [None, Some(to)] => fill(&messages.to, &[line, ("to", to)]),
        [None, None] => what,
    }
}

/// A color of an element among those of one use; gray without one.
fn color(color: Option<CanvasColor>, among: &[Color; 9]) -> Color {
    match color {
        None => among[1],
        Some(CanvasColor::Rgb(rgb)) => exact(rgb),
        Some(CanvasColor::Named(hue)) => {
            let at = Hue::ALL.iter().position(|other| *other == hue);
            among[at.unwrap_or(0)]
        }
    }
}

type Reach<S> = Rc<dyn Fn(&mut S) -> &mut OverviewState>;
type Center<S> = Rc<dyn Fn(&mut S, [f32; 2], &mut Tx)>;

/// A small map of the whole drawing with a frame around what the canvas shows. A press goes there, a drag of
/// the frame moves the view with it, and so do the arrow keys.
#[must_use = "build gives the element"]
pub struct OverviewMap<'a, S> {
    key: String,
    canvas: &'a Canvas,
    visible: [f32; 4],
    size: Option<[f32; 2]>,
    reach: Reach<S>,
    center: Center<S>,
}

/// How the drawing lies on the map.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Lie {
    /// The part of the drawing that the map shows.
    area: [f32; 4],
    scale: f32,
    size: [f32; 2],
}

impl Lie {
    /// The smallest map that shows all of it within the largest size.
    fn of(area: [f32; 4], most: [f32; 2], least: f32) -> Lie {
        let [w, h] = [area[2].max(1.0), area[3].max(1.0)];
        let scale = (most[0] / w).min(most[1] / h);
        let size = [(w * scale).max(least), (h * scale).max(least)];
        Lie { area, scale, size }
    }

    /// Where a point of the drawing is on the map.
    fn place(&self, at: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|i| {
            (at[i] - self.area[i] - self.area[i + 2] / 2.0) * self.scale + self.size[i] / 2.0
        })
    }

    /// Which point of the drawing is there on the map.
    fn point(&self, at: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|i| {
            (at[i] - self.size[i] / 2.0) / self.scale + self.area[i] + self.area[i + 2] / 2.0
        })
    }
}

impl<'a, S: 'static> OverviewMap<'a, S> {
    /// The map of a canvas of which `visible` (left, top, width and height in points of the drawing) shows;
    /// `reach` finds the state, and `center` brings a point of the drawing to the middle of the canvas.
    pub fn new(
        key: impl Into<String>,
        canvas: &'a Canvas,
        visible: [f32; 4],
        reach: impl Fn(&mut S) -> &mut OverviewState + 'static,
        center: impl Fn(&mut S, [f32; 2], &mut Tx) + 'static,
    ) -> OverviewMap<'a, S> {
        OverviewMap {
            key: key.into(),
            canvas,
            visible,
            size: None,
            reach: Rc::new(reach),
            center: Rc::new(center),
        }
    }

    /// The largest width and height of the map in points. It is smaller in one direction where the
    /// drawing has another shape.
    pub fn size(mut self, size: [f32; 2]) -> OverviewMap<'a, S> {
        self.size = Some(size);
        self
    }

    /// The element. Its parent places it, as in a corner of the canvas.
    pub fn build(self, state: &OverviewState, kit: &Kit) -> El {
        let layout = measures(kit);
        let tokens = kit.ext::<CanvasTokens>();
        let messages = kit.ext::<CanvasSlidesMessages>();
        let blocks = state.blocks(self.canvas);
        let visible = self.visible;
        let area = state.held.map_or_else(
            || {
                let area = blocks.area.map_or(visible, |area| united(area, visible));
                let room = area[2].max(area[3]) * ROOM;
                let [x, y, w, h] = area;
                [x - room, y - room, w + 2.0 * room, h + 2.0 * room]
            },
            |(area, _)| area,
        );
        let most = self.size.unwrap_or(USUAL.map(|v| v * layout.size.touch));
        let lie = Lie::of(area, most, layout.size.row);
        let line = layout.shape.line;
        let mut drawn: Vec<Small> = blocks
            .all
            .iter()
            .map(|block| block.drawn(|at| lie.place(at), [line, lie.scale], &tokens))
            .collect();
        drawn.push(shown(
            &lie,
            visible,
            layout.shape.line_strong,
            tokens.chosen,
        ));
        let (reach, center) = (Rc::clone(&self.reach), Rc::clone(&self.center));
        let goes = Rc::clone(&self.center);
        el().key(self.key.clone())
            .role("group")
            .label(messages.overview.clone())
            .description(messages.overview_keys.clone())
            .size(lie.size[0], lie.size[1])
            .radius(layout.shape.control)
            .clip_soft(0.0)
            .fill(tokens.ground)
            .border(line, kit.c.border_base)
            .focusable(true)
            .cursor(if state.held.is_some() {
                Cursor::Grabbing
            } else {
                Cursor::Pointer
            })
            .on_key(move |s: &mut S, event: &KeyEvent, tx| {
                let Some(to) = stepped(event, visible) else {
                    return false;
                };
                goes(s, to, tx);
                true
            })
            .on_drag(move |s: &mut S, drag: &mut Drag, tx| {
                let state = reach(s);
                if drag.phase == Phase::Up {
                    state.held = None;
                    return;
                }
                let at = lie.point([drag.x, drag.y]);
                if drag.phase == Phase::Down {
                    let [x, y, w, h] = visible;
                    let middle = [x + w / 2.0, y + h / 2.0];
                    let within = at[0] >= x && at[0] <= x + w && at[1] >= y && at[1] <= y + h;
                    // The frame follows the pointer where it was taken; elsewhere its middle jumps there.
                    let off = if within {
                        [middle[0] - at[0], middle[1] - at[1]]
                    } else {
                        [0.0; 2]
                    };
                    state.held = Some((lie.area, off));
                    if within {
                        return;
                    }
                }
                let Some((_, off)) = state.held else {
                    return;
                };
                center(s, [at[0] + off[0], at[1] + off[1]], tx);
            })
            .child(miniature(format!("{}/drawing", self.key), drawn))
    }
}

/// The frame around what the canvas shows; what lies beyond the map stands at its edge.
fn shown(lie: &Lie, [x, y, w, h]: [f32; 4], line: f32, color: Color) -> Small {
    let within = |at: [f32; 2]| {
        let at = lie.place(at);
        [0, 1].map(|i| at[i].clamp(line / 2.0, lie.size[i] - line / 2.0))
    };
    let (low, high) = (within([x, y]), within([x + w, y + h]));
    let size = [0, 1].map(|i| (high[i] - low[i]).max(line));
    Small::Frame([low[0], low[1], size[0], size[1]], line, color)
}

/// The middle of the view after an arrow key.
fn stepped(event: &KeyEvent, [x, y, w, h]: [f32; 4]) -> Option<[f32; 2]> {
    let mods = event.mods;
    if mods.cmd || mods.ctrl || mods.alt || mods.shift {
        return None;
    }
    let by = match event.key {
        Key::Left => [-STEP, 0.0],
        Key::Right => [STEP, 0.0],
        Key::Up => [0.0, -STEP],
        Key::Down => [0.0, STEP],
        _ => return None,
    };
    Some([x + w * (0.5 + by[0]), y + h * (0.5 + by[1])])
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::model::base::Id;

    fn many(count: usize) -> Canvas {
        let mut canvas = Canvas::new();
        let one = |at: usize| {
            let area = [at as f32, 0.0, (at % 100) as f32, 10.0];
            Element::new(Id::new(at.to_string()), Form::Ellipse, area)
        };
        canvas.add_all((0..count).map(one)).unwrap();
        canvas
    }

    #[test]
    fn cnv334_a_point_of_the_map_and_of_the_drawing_belong_together() {
        let lie = Lie::of([-100.0, 50.0, 400.0, 100.0], [200.0, 200.0], 80.0);
        assert_eq!(lie.size, [200.0, 80.0]);
        assert_eq!(lie.place([100.0, 100.0]), [100.0, 40.0]);
        assert_eq!(lie.point(lie.place([-20.0, 60.0])), [-20.0, 60.0]);
    }

    #[test]
    fn cnv335_the_map_draws_the_largest_elements_and_keeps_its_work() {
        let state = OverviewState::default();
        let mut canvas = many(10_000);
        let first = state.blocks(&canvas);
        assert_eq!(first.all.len(), DRAWN);
        assert!(first.all.iter().all(|block| block.area[2] >= 79.0));
        assert!(Rc::ptr_eq(&first, &state.blocks(&canvas.clone())));
        canvas.remove(&[Id::new("5")]);
        assert!(!Rc::ptr_eq(&first, &state.blocks(&canvas)));
    }

    #[test]
    fn cnv329_the_way_is_kept_until_something_changes() {
        let state = OverviewState::default();
        let (mut canvas, mut deck) = (many(20), Deck::new());
        let first = state.way(&canvas, &deck);
        assert!(Rc::ptr_eq(&first, &state.way(&canvas, &deck)));
        deck.set_notes(Id::new("1"), "Hi").unwrap();
        let second = state.way(&canvas, &deck);
        assert!(!Rc::ptr_eq(&first, &second));
        canvas.change(&[Id::new("1")], |e| e.locked = true);
        assert!(!Rc::ptr_eq(&second, &state.way(&canvas, &deck)));
    }
}
