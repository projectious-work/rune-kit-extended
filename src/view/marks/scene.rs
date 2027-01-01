//! What the content of the layer consists of, as it was laid out last.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::ElementInfo;

/// The most elements that the layer knows, and the most bytes of their texts.
const MOST: usize = 20_000;
const TEXT: usize = 4_000_000;
/// How far apart the copies of a text are that make its edge, in points.
const EDGE: f32 = 6.0;

/// The text of a piece and how its lines lie in it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Writing {
    pub(super) text: Rc<str>,
    /// The place of the lines in the piece: left, top, width and height in points.
    pub(super) room: [f32; 4],
    pub(super) line: f32,
    pub(super) size: f32,
}

impl Writing {
    /// Whether it is the same text in as many lines, in a room that is only wider or narrower.
    pub(super) fn is_like(&self, other: &Writing) -> bool {
        let sizes = |w: &Writing| (w.room[3], w.line, w.size);
        sizes(self) == sizes(other) && self.text == other.text
    }
}

/// An element of the content.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Piece {
    /// The way from the next element with a key of its own, or that key.
    pub(super) name: Rc<str>,
    pub(super) path: Rc<str>,
    /// Which of the keys it moves with, and where it is from there, in points.
    host: usize,
    at: [f32; 2],
    pub(super) size: [f32; 2],
    pub(super) parent: Option<usize>,
    pub(super) writing: Option<Writing>,
    clips: bool,
    /// Whether it has a key of its own.
    pub(super) keyed: bool,
    key: Option<Rc<str>>,
    /// The element in which its key is its own.
    scope: Option<Rc<str>>,
    /// The place after its last descendant.
    pub(super) end: usize,
    /// Whether it is a list that holds only the rows that show.
    part: bool,
}

/// All elements of the content, each after its parent.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Scene {
    pub(super) pieces: Vec<Piece>,
    keys: Vec<Rc<str>>,
    names: HashMap<Rc<str>, usize>,
}

/// A key in an element with another key, as one name.
pub(super) fn scoped(scope: &str, key: &str) -> String {
    format!("{scope}\0{key}")
}

/// The same in its parts.
pub(super) fn unscoped(name: &str) -> (Option<&str>, &str) {
    match name.split_once('\0') {
        Some((scope, key)) => (Some(scope), key),
        None => (None, name),
    }
}

/// The first element with each key in an element.
pub(super) type Inside = HashMap<usize, HashMap<Rc<str>, usize>>;

/// Where the keys of a scene are in the window.
pub(super) type Spread = HashMap<Rc<str>, Area>;

/// A box: left, top, width and height.
pub(super) type Area = [f32; 4];

/// The part that two boxes share.
pub(super) fn shared([x, y, w, h]: Area, [a, b, c, d]: Area) -> Option<Area> {
    let (left, top) = (x.max(a), y.max(b));
    let (right, bottom) = ((x + w).min(a + c), (y + h).min(b + d));
    (right >= left && bottom >= top).then_some([left, top, right - left, bottom - top])
}

/// The same box with its left top corner first, also where one of its sides went backwards.
fn upright([x, y, w, h]: Area) -> Area {
    [x.min(x + w), y.min(y + h), w.abs(), h.abs()]
}

/// The place of a share of a box.
pub(super) fn within([x, y, w, h]: Area, [a, b, c, d]: Area) -> Area {
    upright([x + a * w, y + b * h, c * w, d * h])
}

/// A box as shares of another one.
pub(super) fn share([x, y, w, h]: Area, [a, b, c, d]: Area) -> Area {
    let part = |v: f32, whole: f32| if whole == 0.0 { 0.0 } else { v / whole };
    upright([part(a - x, w), part(b - y, h), part(c, w), part(d, h)])
}

/// Whether a point is in a box.
pub(super) fn holds([x, y, w, h]: Area, [px, py]: [f32; 2]) -> bool {
    px >= x && px <= x + w && py >= y && py <= y + h
}

/// The middle of a box.
pub(super) fn middle([x, y, w, h]: Area) -> [f32; 2] {
    [x + w / 2.0, y + h / 2.0]
}

/// A scene that is being read.
struct Reading {
    scene: Scene,
    /// Where the elements with the keys of the scene are in the window.
    corners: Vec<[f32; 2]>,
    /// How many bytes of text may still come.
    room: usize,
}

impl Reading {
    /// Takes an element in. `scope` is the key of the element in which its own key stands only once.
    fn add(&mut self, e: &ElementInfo, parent: Option<usize>, scope: Option<&str>) {
        let root = self
            .scene
            .pieces
            .first()
            .and_then(|first| first.key.clone());
        let own = scope.is_some() || parent.is_none();
        let at = self.scene.pieces.len();
        let [x, y, w, h] = e.rect;
        let above = parent.and_then(|p| self.scene.pieces.get(p));
        let (host, name): (usize, Rc<str>) = match (above, e.key.as_deref()) {
            (_, Some(key)) if own => {
                self.scene.keys.push(match scope {
                    Some(scope) => scoped(scope, key).into(),
                    None => key.into(),
                });
                self.corners.push([x, y]);
                // The content itself has no name, so that the key of the layer may change.
                let name: Rc<str> = match scope {
                    None => "".into(),
                    Some(scope) if root.as_deref() == Some(scope) => key.into(),
                    Some(scope) => format!("{scope}/#={key}").into(),
                };
                (self.corners.len() - 1, name)
            }
            (Some(above), _) => {
                let last = e.path.rsplit('/').next().unwrap_or_default();
                let lead = if above.name.is_empty() { "" } else { "/" };
                (above.host, format!("{}{lead}{last}", above.name).into())
            }
            (None, _) => return,
        };
        let corner = self.corners[host];
        let text = e.text.as_deref().filter(|text| !text.trim().is_empty());
        let text = text.filter(|text| text.len() <= self.room);
        let writing = text.zip(e.text_style.as_ref()).map(|(text, style)| {
            self.room -= text.len();
            let [left, top, right, bottom] = e.inset;
            Writing {
                text: text.into(),
                room: [
                    left,
                    top,
                    (w - left - right).max(0.0),
                    (h - top - bottom).max(0.0),
                ],
                line: style.line_height.max(1.0),
                size: style.size,
            }
        });
        // A text is drawn several times on top of itself where it has a light edge. The last one counts.
        if let Some(last) = self.scene.pieces.last_mut() {
            let twin = last.parent == parent && last.host == host && last.size == [w, h];
            let text = |writing: &Option<Writing>| writing.as_ref().map(|w| Rc::clone(&w.text));
            let moved = [x - corner[0] - last.at[0], y - corner[1] - last.at[1]];
            if twin
                && writing.is_some()
                && text(&writing) == text(&last.writing)
                && moved.iter().all(|by| by.abs() < EDGE)
            {
                last.writing = None;
            }
        }
        self.scene.names.entry(Rc::clone(&name)).or_insert(at);
        self.scene.pieces.push(Piece {
            name,
            path: e.path.as_str().into(),
            host,
            at: [x - corner[0], y - corner[1]],
            size: [w, h],
            parent,
            writing,
            clips: e.clips || e.scroll_axes != [false; 2],
            keyed: own,
            key: e.key.as_deref().map(Into::into),
            scope: scope.map(Into::into),
            end: at + 1,
            part: e.virtual_extent,
        });
    }
}

/// The keys of the elements in which the key of each element stands only once: the root, or the next
/// element around it with a key that is its own in all. So are the cells of a row, which have the
/// same keys in every row.
fn scopes<'a>(
    root: &'a str,
    first: usize,
    inside: &[(usize, &'a ElementInfo)],
) -> HashMap<usize, &'a str> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for key in inside.iter().filter_map(|(_, e)| e.key.as_deref()) {
        *counts.entry(key).or_default() += 1;
    }
    let mut out = HashMap::new();
    // For each element, what is the next scope for those in it.
    let mut around: HashMap<usize, &str> = HashMap::from([(first, root)]);
    let mut shared: HashMap<(&str, &str), Option<usize>> = HashMap::new();
    for (index, e) in inside {
        let scope = e.parent.and_then(|parent| around.get(&parent).copied());
        let (Some(scope), Some(key)) = (scope, e.key.as_deref()) else {
            around.insert(*index, scope.unwrap_or(root));
            continue;
        };
        if counts.get(key) == Some(&1) {
            out.insert(*index, root);
            around.insert(*index, key);
        } else {
            around.insert(*index, scope);
            if scope != root {
                // The second one of the same key takes the first one out.
                let only = shared.entry((scope, key));
                only.and_modify(|only| *only = None).or_insert(Some(*index));
            }
        }
    }
    let only = shared.into_iter();
    out.extend(only.filter_map(|((scope, _), index)| Some((index?, scope))));
    out
}

impl Scene {
    /// The elements below the one with the key `root`, and that one as the first. Beside them is
    /// where the keys are in the window now.
    pub(super) fn read(root: &str, all: &[ElementInfo]) -> (Scene, Spread) {
        let Some(first) = all.iter().position(|e| e.key.as_deref() == Some(root)) else {
            return Default::default();
        };
        let head = format!("{}/", all[first].path);
        let drawn = |e: &ElementInfo| {
            // The parts of a text that have a color of their own are no elements.
            let last = e.path.rsplit('/').next().unwrap_or_default();
            e.path.starts_with(&head) && !e.exiting && !last.contains("#mark-")
        };
        let below = all.iter().enumerate().skip(first + 1);
        let inside = below.filter(|(_, e)| drawn(e)).take(MOST);
        let inside: Vec<(usize, &ElementInfo)> = inside.collect();
        let scopes = scopes(root, first, &inside);
        let mut places = HashMap::from([(first, 0)]);
        let mut reading = Reading {
            scene: Scene::default(),
            corners: Vec::new(),
            room: TEXT,
        };
        reading.add(&all[first], None, None);
        for (index, e) in inside {
            let Some(parent) = e.parent.and_then(|p| places.get(&p)).copied() else {
                continue;
            };
            places.insert(index, reading.scene.pieces.len());
            reading.add(e, Some(parent), scopes.get(&index).copied());
        }
        let mut scene = reading.scene;
        for at in (1..scene.pieces.len()).rev() {
            let end = scene.pieces[at].end;
            if let Some(parent) = scene.pieces[at].parent {
                let parent = &mut scene.pieces[parent];
                parent.end = parent.end.max(end);
            }
        }
        let corners = reading.corners.iter().map(|[x, y]| [*x, *y, 0.0, 0.0]);
        let spread = scene.keys.iter().cloned().zip(corners).collect();
        (scene, spread)
    }

    /// The element with this name.
    pub(super) fn named(&self, name: &str) -> Option<usize> {
        self.names.get(name).copied()
    }

    /// The element at the end of a way of keys, each of which is inside the one before.
    pub(super) fn inside(&self, keys: &[String], seen: &mut Inside) -> Option<usize> {
        let (first, rest) = keys.split_first()?;
        let first = self.named(first).filter(|at| self.pieces[*at].keyed)?;
        rest.iter().try_fold(first, |at, key| {
            let own = seen.entry(at).or_insert_with(|| {
                let mut own = HashMap::new();
                for n in at + 1..self.pieces[at].end {
                    if let Some(key) = &self.pieces[n].key {
                        own.entry(Rc::clone(key)).or_insert(n);
                    }
                }
                own
            });
            own.get(key.as_str()).copied()
        })
    }

    /// The keys in an element with a key of its own, in the order in which they stand.
    pub(super) fn keys_in(&self, key: &str) -> impl Iterator<Item = &str> {
        let at = self
            .named(key)
            .and_then(|at| Some(at + 1..self.pieces.get(at)?.end));
        let pieces = at.and_then(|at| self.pieces.get(at)).unwrap_or_default();
        pieces.iter().filter_map(|piece| piece.key.as_deref())
    }

    /// The scope and the key with which the window finds an element, or the next one around it.
    pub(super) fn reach(&self, at: usize) -> Option<(&str, &str)> {
        let mut around = self.around(at).filter_map(|at| self.pieces.get(at));
        around.find_map(|piece| Some((piece.scope.as_deref()?, piece.key.as_deref()?)))
    }

    /// The element with this path in the window.
    pub(super) fn at_path(&self, path: &str) -> Option<usize> {
        self.pieces.iter().position(|piece| &*piece.path == path)
    }

    /// Whether some rows of a list are not there because they do not show.
    pub(super) fn is_part(&self) -> bool {
        self.pieces.iter().any(|piece| piece.part)
    }

    /// The elements with a text in an element, itself included.
    pub(super) fn texts(&self, at: usize) -> impl DoubleEndedIterator<Item = (usize, &Writing)> {
        let end = self.pieces.get(at).map_or(at, |piece| piece.end);
        (at..end).filter_map(|n| Some((n, self.pieces.get(n)?.writing.as_ref()?)))
    }

    /// The elements around one, itself first.
    pub(super) fn around(&self, at: usize) -> impl Iterator<Item = usize> {
        let up = |at: &usize| self.pieces.get(*at).and_then(|piece| piece.parent);
        std::iter::successors(Some(at), up)
    }
}

/// How a key is found in the window.
type Find<'a> = dyn Fn(&str) -> Option<Area> + 'a;

/// Where the pieces are now, from the left top corner of the stage.
pub(super) struct Places<'a> {
    pub(super) scene: &'a Scene,
    corner: [f32; 2],
    /// The places of the keys that were asked for.
    keys: RefCell<HashMap<usize, Option<[f32; 2]>>>,
    /// How a key is found in the window: as the view is built, or in a handler.
    find: Box<Find<'a>>,
}

impl<'a> Places<'a> {
    /// With the way in which the place of a key in the window is found.
    pub(super) fn new(
        scene: &'a Scene,
        stage: &str,
        find: impl Fn(&str) -> Option<Area> + 'a,
    ) -> Places<'a> {
        let corner = find(stage).map_or([0.0; 2], |[x, y, ..]| [x, y]);
        Places {
            scene,
            corner,
            keys: RefCell::default(),
            find: Box::new(find),
        }
    }

    /// Runs the view again once an element with this key appears, such as a row that scrolls in.
    /// Whether it is there already, but was not when the scene was read.
    pub(super) fn expect(&self, key: &str) -> bool {
        (self.find)(key).is_some()
    }

    /// The box of a piece, also where something covers it.
    pub(super) fn area(&self, at: usize) -> Option<Area> {
        let piece = self.scene.pieces.get(at)?;
        let mut keys = self.keys.borrow_mut();
        let host = keys.entry(piece.host).or_insert_with(|| {
            let [x, y, ..] = (self.find)(self.scene.keys.get(piece.host)?)?;
            Some([x - self.corner[0], y - self.corner[1]])
        });
        let [x, y] = (*host)?;
        let [w, h] = piece.size;
        Some([x + piece.at[0], y + piece.at[1], w, h])
    }

    /// What the elements around a piece let see of a box in it.
    pub(super) fn seen(&self, at: usize, area: Area) -> Option<Area> {
        let around = self
            .scene
            .around(at)
            .filter(|at| self.scene.pieces[*at].clips);
        around.filter_map(|at| self.area(at)).try_fold(area, shared)
    }

    /// The box of a piece, as far as it shows.
    pub(super) fn visible(&self, at: usize) -> Option<Area> {
        let area = self.seen(at, self.area(at)?)?;
        let area = shared(area, self.area(0)?)?;
        (area[2] > 0.5 && area[3] > 0.5).then_some(area)
    }
}
