//! `MapState`: what the host keeps of a map, and what each action does to it.

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

use crate::model::base::Id;
use crate::model::map::{
    Camera, Classes, Coarse, Frame, Layout, MapError, MapItem, MapLink, MapSpec, MapViewport,
    RegionShape, Stretch, Toward, nearest,
};
use crate::view::patterns::columns::Widths;
use crate::view::render::MapArea;

use super::moving::{Carried, PlaceMove};

/// How near the pointer has to be to a circle to mean it, in points from its middle.
const NEAR: f32 = 12.0;
/// The room that a selected item keeps to the edge of the view, in points.
pub(super) const ROOM: f32 = 48.0;
/// A region smaller than this is drawn as a dot, in points.
pub(super) const TINY: f32 = 5.0;
/// How far a press may move and still be a click, in points.
const CLICK: f32 = 4.0;
/// How far a border in a drawing may be from where it is, in points.
const FINEST: f64 = 0.8;
/// The same while the user drags the map: nobody sees more then, and each move is drawn anew.
const DRAGGED: f64 = 2.0;

/// The map as fine as a view can show it, ready to be drawn.
#[derive(Debug)]
pub(super) struct Detail {
    coarse: Coarse,
    /// By position, made when a view first shows the region.
    areas: Vec<OnceCell<MapArea>>,
    /// Each border once.
    pub(super) lines: Vec<Vec<Stretch>>,
}

/// What was made so far, by level and whether it is for a drag. Clones share it.
type Details = Rc<RefCell<HashMap<(i32, bool), Rc<Detail>>>>;

/// What the user did with a map. The change is in the [`MapState`] already when it is reported.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum MapEvent {
    /// Another region, place or connection is selected, or none.
    Selected(Option<MapItem>),
    /// The user chose what is selected.
    Activated(MapItem),
    /// The map shows another part.
    ViewChanged(MapViewport),
    /// The table took the place of the map, or gave it back.
    TableToggled(bool),
}

/// A region, a place or a connection by its position.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Target {
    Region(usize),
    Place(usize),
    Link(usize),
}

#[derive(Clone, Copy, Debug)]
struct Drag {
    start: [f32; 2],
    last: [f32; 2],
    moved: bool,
    before: Camera,
    /// The place that the mouse holds, and where it was in the view.
    held: Option<(usize, [f32; 2])>,
}

/// What a gesture has come to.
pub(super) enum Ended {
    /// A press and a release at one place.
    Click([f32; 2]),
    /// The map was moved.
    Moved,
    /// A place was moved.
    Placed(PlaceMove),
    Nothing,
}

/// The state of one map. The host keeps it and passes it to [`MapView`](super::MapView).
#[derive(Clone, Debug)]
pub struct MapState {
    pub(super) key: String,
    spec: MapSpec,
    pub(super) layout: Rc<Layout>,
    details: Details,
    pub(super) classes: Classes,
    /// The value of each region, by position: `None` for one that the host did not name.
    pub(super) values: Rc<[Option<Option<f64>>]>,
    /// The places on the map, `None` for one on the other side of the earth.
    pub(super) places: Rc<[Option<[f32; 2]>]>,
    /// The lines of each connection; none for one that is not on the map.
    pub(super) ways: Rc<[Vec<Vec<[f32; 2]>>]>,
    /// The boxes around those lines, by connection and line.
    pub(super) boxes: Rc<[Vec<[f32; 4]>]>,
    /// The places at the ends of each connection.
    pub(super) ends: Rc<[[usize; 2]]>,
    /// Whether any region, place and connection has a value, and how many items lack one where
    /// others of their kind have it.
    pub(super) valued: [bool; 3],
    pub(super) missing: usize,
    /// The largest value of a place and of a connection.
    pub(super) largest: [f64; 2],
    /// What the table lists: regions, then places, each from the highest value to the lowest.
    pub(super) rows: Rc<[Target]>,
    /// The rows that are on the map: what the keyboard walks through.
    walk: Rc<[Target]>,
    /// What a drawing depends on besides the view and the colors: the shapes, and the values.
    ground: u64,
    pub(super) print: u64,
    pub(super) frame: Frame,
    selected: Option<Target>,
    pub(super) pointer: Option<[f32; 2]>,
    drag: Option<Drag>,
    /// The place that the user moves right now.
    pub(super) carried: Option<Carried>,
    /// Whether a finger pressed last, which needs a larger handle than a mouse.
    pub(super) finger: bool,
    /// Whether that finger is on the handle of the current value, which it pulls or taps.
    pub(super) gripped: bool,
    table_shown: bool,
    /// How wide the columns of the table are.
    pub(super) widths: Widths,
    /// The size of the map with its head and legend, and of the box around the drawing.
    pub(super) size: [f32; 2],
    /// Whether the tools that have no room beside the title are shown.
    pub(super) tools: bool,
    pub(super) plot_box: [f32; 2],
}

/// Positions from the highest value to the lowest, those without one last, equal ones by name.
fn sorted<'a, N: Ord + 'a>(
    mut all: Vec<usize>,
    of: impl Fn(usize) -> (Option<f64>, &'a N),
) -> Vec<usize> {
    let size = |at: usize| of(at).0.unwrap_or(f64::NEG_INFINITY);
    all.sort_by(|&a, &b| {
        size(b)
            .total_cmp(&size(a))
            .then_with(|| of(a).1.cmp(of(b).1))
    });
    all
}

/// How far a place is from lines, in units of the map.
fn far_from(lines: &[Vec<[f32; 2]>], [x, y]: [f32; 2]) -> f32 {
    let pairs = lines.iter().flat_map(|line| line.windows(2));
    let far = pairs.map(|pair| {
        let ([ax, ay], [bx, by]) = (pair[0], pair[1]);
        let (dx, dy) = (bx - ax, by - ay);
        let along = ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy).max(1e-12);
        let along = along.clamp(0.0, 1.0);
        (ax + dx * along - x).hypot(ay + dy * along - y)
    });
    far.fold(f32::INFINITY, f32::min)
}

/// `[left, top, right, bottom]` of a line.
fn box_of(line: &[[f32; 2]]) -> [f32; 4] {
    let none = [
        f32::INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    ];
    line.iter()
        .fold(none, |[left, top, right, bottom], &[x, y]| {
            [left.min(x), top.min(y), right.max(x), bottom.max(y)]
        })
}

/// A number for the shapes, the grid and the edge of a map.
fn ground(layout: &Layout) -> u64 {
    let mut hasher = DefaultHasher::new();
    let mut add = |line: &Vec<[f32; 2]>| {
        line.len().hash(&mut hasher);
        for at in line {
            at.map(f32::to_bits).hash(&mut hasher);
        }
    };
    layout.edge.iter().chain(&layout.grid).for_each(&mut add);
    for region in &layout.regions {
        // An empty line stands between regions, so that a ring cannot change from one to the next.
        add(&Vec::new());
        region.iter().flat_map(|r| &r.rings).for_each(&mut add);
    }
    hasher.finish()
}

fn print(ground: u64, spec: &MapSpec) -> u64 {
    let mut hasher = DefaultHasher::new();
    ground.hash(&mut hasher);
    for (id, value) in &spec.values {
        (id, value.map(f64::to_bits)).hash(&mut hasher);
    }
    for place in &spec.places {
        let value = place.value.map(f64::to_bits);
        (&place.id, place.at.map(f64::to_bits), value).hash(&mut hasher);
    }
    for link in &spec.links {
        (&link.id, &link.from, &link.to, link.value.map(f64::to_bits)).hash(&mut hasher);
    }
    format!("{:?}", spec.scale).hash(&mut hasher);
    hasher.finish()
}

impl MapState {
    /// The state of a map under the element key `key`.
    ///
    /// # Errors
    ///
    /// What [`MapSpec::check`] refuses, and regions whose edges cross each other too often.
    pub fn new(key: impl Into<String>, spec: MapSpec) -> Result<MapState, MapError> {
        spec.check()?;
        let layout = Layout::new(&spec)?;
        let mut state = MapState {
            key: key.into(),
            frame: layout.frame(),
            ground: ground(&layout),
            spec,
            layout: Rc::new(layout),
            details: Details::default(),
            classes: Classes {
                breaks: Vec::new(),
                diverging: false,
            },
            values: Rc::from([]),
            places: Rc::from([]),
            ways: Rc::from([]),
            boxes: Rc::from([]),
            ends: Rc::from([]),
            valued: [false; 3],
            missing: 0,
            largest: [0.0, 0.0],
            rows: Rc::from([]),
            walk: Rc::from([]),
            print: 0,
            selected: None,
            pointer: None,
            drag: None,
            carried: None,
            finger: false,
            gripped: false,
            table_shown: false,
            widths: Widths::default(),
            size: [0.0, 0.0],
            tools: false,
            plot_box: [0.0, 0.0],
        };
        state.read();
        Ok(state)
    }

    /// Computes what follows from values and places.
    fn read(&mut self) {
        let spec = &self.spec;
        let mut values = vec![None; spec.shapes.regions().len()];
        for (id, value) in &spec.values {
            if let Some(at) = spec.shapes.find(id) {
                values[at] = Some(*value);
            }
        }
        self.classes = Classes::of(&spec.scale, spec.values.iter().filter_map(|v| v.1));
        self.places = spec
            .places
            .iter()
            .map(|p| self.layout.place(p.at))
            .collect();
        let at: HashMap<&Id, usize> = spec
            .places
            .iter()
            .zip(0..)
            .map(|(p, i)| (&p.id, i))
            .collect();
        // The check of the map has found both ends.
        let end = |id: &Id| at.get(id).copied().unwrap_or(0);
        let ends = |link: &MapLink| [end(&link.from), end(&link.to)];
        self.ends = spec.links.iter().map(ends).collect();
        let way =
            |&[from, to]: &[usize; 2]| self.layout.way(spec.places[from].at, spec.places[to].at);
        self.ways = self.ends.iter().map(way).collect();
        let boxes = |lines: &Vec<Vec<[f32; 2]>>| lines.iter().map(|line| box_of(line)).collect();
        self.boxes = self.ways.iter().map(boxes).collect();
        self.largest = [
            spec.places
                .iter()
                .filter_map(|p| p.value)
                .fold(0.0, f64::max),
            spec.links
                .iter()
                .filter_map(|l| l.value)
                .fold(0.0, f64::max),
        ];
        let names = spec.shapes.regions();
        let plain = spec.values.is_empty() && spec.places.is_empty();
        let regions = (0..values.len()).filter(|&at| plain || values[at].is_some());
        let regions = sorted(regions.collect(), |at| {
            (values[at].flatten(), &names[at].title)
        });
        let places = &spec.places;
        let of_place = |at: usize| (places[at].value, &places[at].title);
        let of_link = |at: usize| (spec.links[at].value, &spec.links[at].id);
        let links = sorted((0..spec.links.len()).collect(), of_link);
        let places = sorted((0..places.len()).collect(), of_place);
        let regions = regions.into_iter().map(Target::Region);
        let rows: Vec<Target> = regions
            .chain(places.into_iter().map(Target::Place))
            .chain(links.into_iter().map(Target::Link))
            .collect();
        let shown = rows.iter().copied().filter(|&t| match t {
            Target::Region(at) => self.layout.regions[at].is_some(),
            Target::Place(at) => self.places[at].is_some(),
            Target::Link(at) => !self.ways[at].is_empty(),
        });
        self.walk = shown.collect();
        self.valued = [
            !spec.values.is_empty(),
            spec.places.iter().any(|p| p.value.is_some()),
            spec.links.iter().any(|l| l.value.is_some()),
        ];
        let missing = rows.iter().filter(|&&t| match t {
            Target::Region(at) => self.valued[0] && values[at].flatten().is_none(),
            Target::Place(at) => self.valued[1] && spec.places[at].value.is_none(),
            Target::Link(at) => self.valued[2] && spec.links[at].value.is_none(),
        });
        self.missing = missing.count();
        self.rows = rows.into();
        self.values = values.into();
        self.print = print(self.ground, spec);
    }

    /// The map.
    pub fn spec(&self) -> &MapSpec {
        &self.spec
    }

    /// Shows another map, such as new values. While regions and extent stay the same, so does the
    /// part that is shown; the selection stays where the new map has it. This gives no event.
    ///
    /// # Errors
    ///
    /// What [`MapState::new`] refuses; then the old map stays.
    pub fn set_spec(&mut self, spec: MapSpec) -> Result<(), MapError> {
        if spec.same_ground(&self.spec) {
            spec.check()?;
            let selected = self.selected();
            // Another place may stand at its position now.
            self.carried = None;
            self.drag = self.drag.filter(|drag| drag.held.is_none());
            self.spec = spec;
            self.read();
            self.selected = selected.and_then(|item| self.target(&item));
            return Ok(());
        }
        let mut next = MapState::new(self.key.clone(), spec)?;
        next.table_shown = self.table_shown;
        (next.size, next.plot_box) = (self.size, self.plot_box);
        next.frame.resize(self.frame.size);
        next.selected = self.selected().and_then(|item| next.target(&item));
        *self = next;
        Ok(())
    }

    fn item(&self, target: Target) -> MapItem {
        match target {
            Target::Region(at) => MapItem::Region(self.spec.shapes.regions()[at].id.clone()),
            Target::Place(at) => MapItem::Place(self.spec.places[at].id.clone()),
            Target::Link(at) => MapItem::Link(self.spec.links[at].id.clone()),
        }
    }

    /// The row with this item.
    fn target(&self, item: &MapItem) -> Option<Target> {
        let spec = &self.spec;
        let target = match item {
            MapItem::Region(id) => Target::Region(spec.shapes.find(id)?),
            MapItem::Place(id) => Target::Place(spec.places.iter().position(|p| p.id == *id)?),
            MapItem::Link(id) => Target::Link(spec.links.iter().position(|l| l.id == *id)?),
        };
        self.rows.contains(&target).then_some(target)
    }

    /// The selected region or place.
    pub fn selected(&self) -> Option<MapItem> {
        self.selected.map(|target| self.item(target))
    }

    /// Selects a region or place, or nothing, without an event. Whether the map has it: a region
    /// has to have a value, or none of the regions and places may have been named.
    pub fn select(&mut self, item: Option<&MapItem>) -> bool {
        let target = item.and_then(|item| self.target(item));
        if item.is_some() && target.is_none() {
            return false;
        }
        self.selected = target;
        true
    }

    /// The part of the map that is shown.
    pub fn viewport(&self) -> MapViewport {
        MapViewport {
            center: self.layout.to_earth(self.frame.camera.center),
            zoom: self.frame.camera.zoom,
        }
    }

    /// Shows this part of the map, as far as it has it, without an event. Whether that changed
    /// anything.
    pub fn set_viewport(&mut self, view: MapViewport) -> bool {
        let on_earth = crate::model::map::on_earth(view.center);
        let center = on_earth.then(|| self.layout.center(view.center)).flatten();
        center.is_some_and(|center| {
            let zoom = view.zoom;
            self.frame.look(Camera { center, zoom })
        })
    }

    /// Shows the whole extent, without an event. Whether that changed anything.
    pub fn show_all(&mut self) -> bool {
        self.frame.go_home()
    }

    /// Whether the table takes the place of the map.
    pub fn shows_table(&self) -> bool {
        self.table_shown
    }

    /// Shows the table or the map.
    pub fn set_table(&mut self, on: bool) {
        self.table_shown = on;
        self.pointer = None;
        self.drag = None;
        self.carried = None;
    }

    pub(super) fn current(&self) -> Option<Target> {
        self.selected
    }

    /// The regions and places that the keyboard walks through.
    pub(super) fn walk(&self) -> &[Target] {
        &self.walk
    }

    /// The radius of the circle of a place, in points, where the largest one has `most`.
    pub(super) fn radius(&self, value: Option<f64>, most: f32, plain: f32) -> f32 {
        match value {
            // The area is the value, so twice the value is not twice as wide.
            Some(v) if self.largest[0] > 0.0 => {
                ((v / self.largest[0]).sqrt() as f32 * most).max(plain / 2.0)
            }
            _ => plain,
        }
    }

    /// The width of the line of a connection, in points, between the least and the most.
    pub(super) fn width(&self, value: Option<f64>, [least, most]: [f32; 2]) -> f32 {
        match value {
            Some(v) if self.largest[1] > 0.0 => ((v / self.largest[1]) as f32 * most).max(least),
            _ => least,
        }
    }

    /// The map as fine as this view can show it. It is made when a view first needs it, and once more
    /// only where the map gets twice or half as large.
    pub(super) fn detail(&self) -> Rc<Detail> {
        let level = self.frame.scale().max(1e-6).log2().ceil() as i32;
        let dragged = self.is_dragged();
        let finest = if dragged { DRAGGED } else { FINEST };
        let make = || {
            let borders = &self.layout.borders;
            let coarse = borders.coarse((finest * 2f64.powi(-level)) as f32);
            Rc::new(Detail {
                areas: vec![OnceCell::new(); self.layout.regions.len()],
                lines: borders.lines(&coarse),
                coarse,
            })
        };
        let mut made = self.details.borrow_mut();
        Rc::clone(made.entry((level, dragged)).or_insert_with(make))
    }

    /// The area of a region.
    pub(super) fn area(&self, detail: &Detail, at: usize) -> MapArea {
        let make = || MapArea::of(self.layout.borders.rings(&detail.coarse, at));
        detail.areas[at].get_or_init(make).clone()
    }

    /// Whether a region is so small in this view that a dot stands for it.
    pub(super) fn is_tiny(&self, region: &RegionShape) -> bool {
        f64::from(region.extent()) * self.frame.scale() < f64::from(TINY)
    }

    /// What is at a place of the view: a circle, then the dot of a small region, then a region.
    pub(super) fn under(&self, at: [f32; 2], most: f32, plain: f32) -> Option<Target> {
        let away = |place: [f32; 2]| {
            let [x, y] = self.frame.to_view(place);
            (x - at[0]).hypot(y - at[1])
        };
        let places = self.spec.places.iter().zip(self.places.iter()).enumerate();
        let circles = places.filter_map(|(i, (place, &there))| {
            let radius = self.radius(place.value, most, plain);
            let far = away(there?);
            // The smallest one wins, because it is drawn on top of the others.
            (far <= radius.max(NEAR)).then_some((Target::Place(i), (far - radius).max(0.0), radius))
        });
        let circle = circles.min_by(|a, b| a.1.total_cmp(&b.1).then(a.2.total_cmp(&b.2)));
        if let Some((target, ..)) = circle {
            return Some(target);
        }
        let there = self.frame.to_map(at);
        let near = NEAR / 2.0 / self.frame.scale().max(1e-9) as f32;
        let ways = self.ways.iter().enumerate();
        let ways = ways.map(|(i, lines)| (i, far_from(lines, there.map(|v| v as f32))));
        let way = ways
            .filter(|w| w.1 <= near)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((link, _)) = way {
            return Some(Target::Link(link));
        }
        let region = self.layout.region_at(there).filter(|&i| {
            let region = self.layout.regions[i].as_ref();
            region.is_some_and(|r| !self.is_tiny(r))
        });
        let dots = self.walk.iter().filter_map(|&target| match target {
            Target::Region(i) => {
                let region = self.layout.regions[i].as_ref()?;
                let far = self.is_tiny(region).then(|| away(region.middle))?;
                // On land only the dot itself counts, on the sea what is near it, too.
                let most = if region_named(self, there) {
                    plain
                } else {
                    NEAR
                };
                (far <= most).then_some((target, far))
            }
            Target::Place(_) | Target::Link(_) => None,
        });
        let dot = dots.min_by(|a, b| a.1.total_cmp(&b.1)).map(|(t, _)| t);
        dot.or(region.map(Target::Region))
    }

    /// Selects what a click means. Whether it was selected before, or `None` where nothing changed.
    pub(super) fn choose(&mut self, target: Option<Target>) -> Option<bool> {
        let target = target.filter(|t| self.walk.contains(t));
        if target.is_some() && target == self.selected {
            return Some(true);
        }
        let changed = target != self.selected;
        self.selected = target;
        changed.then_some(false)
    }

    pub(super) fn middle(&self, target: Target) -> Option<[f32; 2]> {
        match target {
            Target::Region(at) => self.layout.regions[at].as_ref().map(|r| r.middle),
            Target::Place(at) => self.places[at],
            Target::Link(at) => {
                let line = self.ways[at].iter().max_by_key(|line| line.len())?;
                line.get(line.len() / 2).copied()
            }
        }
    }

    /// Where an item is in the view.
    pub(super) fn anchor(&self, target: Target) -> Option<[f32; 2]> {
        self.middle(target).map(|at| self.frame.to_view(at))
    }

    /// Selects an item and moves the map so that it is seen. Whether the map moved; `None` where
    /// the selection stays.
    fn go(&mut self, target: Option<Target>) -> Option<bool> {
        let target = target.filter(|&t| Some(t) != self.selected)?;
        self.selected = Some(target);
        self.pointer = None;
        let middle = self.middle(target)?;
        Some(self.frame.reveal(middle, ROOM))
    }

    /// Selects the nearest item in a direction; the first one where none is selected.
    pub(super) fn walk_toward(&mut self, toward: Toward) -> Option<bool> {
        let Some(from) = self.selected.and_then(|t| self.middle(t)) else {
            return self.walk_by(0);
        };
        let places: Vec<([f32; 2], Target)> = self
            .walk
            .iter()
            .filter(|&&t| Some(t) != self.selected)
            .filter_map(|&t| Some((self.middle(t)?, t)))
            .collect();
        let middles: Vec<[f32; 2]> = places.iter().map(|p| p.0).collect();
        let next = nearest(from, toward, &middles).map(|i| places[i].1);
        self.go(next)
    }

    /// Selects the item that many steps further in the order of the values.
    pub(super) fn walk_by(&mut self, by: isize) -> Option<bool> {
        let last = self.walk.len().checked_sub(1)?;
        let at = self.walk.iter().position(|&t| Some(t) == self.selected);
        let next = match (at, by) {
            (_, isize::MAX) => last,
            (_, isize::MIN) => 0,
            (Some(at), by) => at.saturating_add_signed(by).min(last),
            (None, _) => 0,
        };
        self.go(self.walk.get(next).copied())
    }

    /// Begins a drag of the map, or of the place that the mouse holds.
    pub(super) fn press(&mut self, at: [f32; 2], held: Option<usize>) {
        self.pointer = None;
        let held = held.and_then(|place| Some((place, self.anchor(Target::Place(place))?)));
        self.drag = Some(Drag {
            start: at,
            last: at,
            moved: false,
            before: self.frame.camera,
            held,
        });
    }

    pub(super) fn drag_to(&mut self, at: [f32; 2]) {
        let Some(drag) = &mut self.drag else { return };
        let far = (at[0] - drag.start[0]).hypot(at[1] - drag.start[1]);
        if !drag.moved && far < CLICK {
            return;
        }
        drag.moved = true;
        if let Some((place, [x, y])) = drag.held {
            let to = [x + at[0] - drag.start[0], y + at[1] - drag.start[1]];
            self.selected = Some(Target::Place(place));
            self.carry(place, to);
            return;
        }
        let [x, y] = std::mem::replace(&mut drag.last, at);
        self.frame.pan(at[0] - x, at[1] - y);
    }

    pub(super) fn release(&mut self, at: [f32; 2]) -> Ended {
        match self.drag.take() {
            Some(drag) if !drag.moved => Ended::Click(at),
            Some(Drag { held: Some(_), .. }) => {
                self.put_down().map_or(Ended::Nothing, Ended::Placed)
            }
            Some(drag) if drag.before != self.frame.camera => Ended::Moved,
            _ => Ended::Nothing,
        }
    }

    /// Ends a drag as if it had never begun (`RKA-017`).
    pub(super) fn cancel(&mut self) {
        self.carried = None;
        if let Some(drag) = self.drag.take() {
            self.frame.look(drag.before);
        }
    }

    pub(super) fn is_dragged(&self) -> bool {
        self.drag.is_some_and(|d| d.moved && d.held.is_none())
    }
}

/// Whether there is a region that can be selected at a place of the map.
fn region_named(state: &MapState, at: [f64; 2]) -> bool {
    let found = state.layout.region_at(at);
    found.is_some_and(|i| state.walk.contains(&Target::Region(i)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::map::{MapPlace, MapShapes};

    #[test]
    fn the_area_of_a_circle_and_the_width_of_a_line_follow_the_value() -> Result<(), MapError> {
        let place = |id: &str, value| MapPlace::new(id, id, [0.0, 0.0]).value(value);
        let links = vec![MapLink::new("l", "a", "b").value(10.0)];
        let spec = MapSpec::new("Test", MapShapes::world())
            .places("Size", vec![place("a", 100.0), place("b", 25.0)])
            .links("Amount", links);
        let state = MapState::new("map", spec)?;
        let near = |a: f32, b: f32| (a - b).abs() < 1e-4;
        assert!(near(state.radius(Some(100.0), 20.0, 4.0), 20.0));
        assert!(near(state.radius(Some(25.0), 20.0, 4.0), 10.0));
        assert!(near(state.radius(Some(0.0), 20.0, 4.0), 2.0));
        assert!(near(state.width(Some(5.0), [1.0, 6.0]), 3.0));
        assert!(near(state.width(Some(0.1), [1.0, 6.0]), 1.0));
        Ok(())
    }
}
