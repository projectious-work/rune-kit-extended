//! An element as a drawing of lines and areas (`chart-export`).
//!
//! Rune gives an app the pixels of an element, not its shapes. The element itself holds them,
//! though: its color, border, text and vector shapes, and its layout handler says where it lies.
//! [`Still`] reads the former while the element is built and collects the latter in [`Places`].
//! What has no shape, such as a photo, becomes a piece of the pixels.
//!
//! This is the only place that reads the fields of [`El`]. Rune does not document them; they belong
//! to the pinned revision (`RKA-009`, first exception of `RKA-012`), and `tests/drawings.rs` compares the
//! drawing with the pixels.

mod letters;
mod shapes;

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

use rune::el::virtual_rows::RowSource;
use rune::live::{LiveValue, Property};
use rune::{Color, El, IconSource, Shadow};

use self::letters::Letters;
use crate::model::base::ModelError;
use crate::model::export::{Drawing, Ink, Item, Picture, Way, rounded};

/// Where each element lies in the window by its number, as its layout says.
#[derive(Clone, Debug, Default)]
pub(crate) struct Places(Rc<RefCell<HashMap<usize, [f32; 4]>>>);

impl Places {
    /// Forgets all of them.
    pub(crate) fn clear(&self) {
        self.0.borrow_mut().clear();
    }
}

/// An element that is read: a copy without its children, and where the next one after it stands.
struct Seen {
    el: El,
    end: usize,
}

/// The parts of an element, in the order of the tree.
pub(crate) struct Still(Rc<RefCell<Parts>>);

#[derive(Default)]
struct Parts {
    seen: Vec<Seen>,
    /// Rows that Rune builds while it lays a list out: by the number of the list and that of the row.
    rows: BTreeMap<(usize, usize), usize>,
}

impl Parts {
    /// The numbers of the elements that are directly in this one.
    fn inside(&self, at: usize) -> Vec<usize> {
        let mut out = Vec::new();
        let mut next = at + 1;
        while next < self.seen[at].end {
            out.push(next);
            next = self.seen[next].end;
        }
        out.extend(self.rows.range((at, 0)..=(at, usize::MAX)).map(|(_, n)| *n));
        out
    }
}

impl std::fmt::Debug for Still {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Still({} elements)", self.0.borrow().seen.len())
    }
}

/// Unfolds what Rune would build only when it lays the element out, and hides toolbars and
/// what else only changes the view: a picture has nothing to press. Their room stays, so that
/// nothing else moves.
pub(crate) fn plain(el: &mut El) {
    hide_controls(el);
}

/// Whether nothing of the element is left to see.
fn hide_controls(el: &mut El) -> bool {
    el.expand_memo();
    each_row(el, |_, row| plain(row));
    if is_control(el) {
        el.vis.opacity = 0.0;
        return true;
    }
    let mut bare = !el.children.is_empty() && !has_own(el);
    for child in &mut el.children {
        bare &= hide_controls(child);
    }
    if bare {
        // Only a ground for what is hidden, as the frame around a choice.
        el.vis.opacity = 0.0;
    }
    bare
}

/// Whether the element shows more of its own than a ground.
fn has_own(el: &El) -> bool {
    let cold = el.vis.cold.get();
    el.text.is_some()
        || cold.is_some_and(|c| {
            c.shape.is_some() || c.shape_builder.is_some() || c.icon.is_some() || c.pixels.is_some()
        })
}

const TOOLBAR: &str = "toolbar";
/// Roles of what only changes the view.
const CONTROLS: [&str; 3] = [TOOLBAR, "radiogroup", "tablist"];
/// The ends of the keys of such parts of this library that have no role of their own: the field
/// that searches a network, the choices of the chart builder, and buttons that turn pages or close.
const CONTROL_KEYS: [&str; 3] = ["/query", "/choices", "/view-control"];

fn is_control(el: &El) -> bool {
    let key = el.key.to_string_opt();
    CONTROLS.contains(&el.role_name())
        || key.is_some_and(|key| CONTROL_KEYS.iter().any(|end| key.ends_with(end)))
}

/// Changes the rows of a list that Rune builds only when it knows which of them show.
fn each_row(el: &mut El, change: impl Fn(usize, &mut El) + 'static) {
    if el.cold.rare_get().is_none_or(|r| r.virtual_rows.is_none()) {
        return;
    }
    let rows = &mut el.cold.get_mut().rare.virtual_rows;
    if let Some(own) = rows.take() {
        let source = RowSource::new_erased(
            own.count,
            |_, at| at.to_string().into(),
            move |s, at| {
                let mut row = own.build_row_unrecorded(s.into_inner(), at);
                change(at, &mut row);
                row
            },
        );
        *rows = Some(Rc::new(source));
    }
}

/// A copy of an element that only shows what the element shows.
pub(crate) struct Copied(pub(crate) El);

/// A copy of `el` without anything that acts: no toolbars, no handlers, no focus, no overlays, no transitions.
/// Its keys begin with `prefix`, so that nothing meant for the element reaches the copy.
pub(crate) fn copied(el: &El, prefix: &str) -> Copied {
    let mut copy = el.clone();
    quiet(&mut copy, prefix);
    plain(&mut copy);
    Copied(copy)
}

fn quiet(el: &mut El, prefix: &str) {
    el.expand_memo();
    let own = prefix.to_owned();
    each_row(el, move |_, row| quiet(row, &own));
    el.handlers = Default::default();
    if let Some(key) = el.key.to_string_opt() {
        *el = std::mem::replace(el, rune::el()).key(format!("{prefix}/{key}"));
    }
    if let (Some(text), Some(cold)) = (&mut el.text, el.cold.get())
        && let Some(input) = &cold.input
        && text.is_input_plain_content()
    {
        // The words stand in the field, which goes.
        let words = text.display_str(Some(input)).to_owned();
        text.set_input_plain_content(false);
        text.content = words.into();
    }
    let more = el.cold.rare_get().is_some();
    if el.cold.get().is_some() {
        let cold = el.cold.get_mut();
        cold.focus = Default::default();
        cold.help = None;
        cold.input = None;
        if more {
            let rare = &mut cold.rare;
            rare.on_path = None;
            rare.portal = None;
            rare.matched = None;
            rare.transition = None;
            rare.looping = None;
            rare.retained = None;
            rare.expanded_memo = None;
            rare.memo_identity = None;
        }
    }
    for child in &mut el.children {
        quiet(child, prefix);
    }
}

/// How deep the toolbar of a view is looked for.
const DEEP: usize = 6;

/// Adds `button` at the end of the first toolbar in `el`; without one it stands in the line that
/// `alone` gives, above everything else.
pub(crate) fn into_toolbar(el: &mut El, button: El, alone: impl FnOnce(El) -> El) {
    fn find(el: &mut El, deep: usize) -> Option<&mut El> {
        if el.role_name() == TOOLBAR {
            return Some(el);
        }
        let deep = deep.checked_sub(1)?;
        el.children.iter_mut().find_map(|child| find(child, deep))
    }
    match find(el, DEEP) {
        Some(bar) => bar.children.push(button),
        None => el.children.insert(0, alone(button)),
    }
}

impl Still {
    /// Reads `el` and makes each of its elements tell `places` where it lies.
    pub(crate) fn of<S: 'static>(el: &mut El, places: &Places) -> Still {
        let parts = Rc::default();
        walk::<S>(el, places, &parts);
        Still(parts)
    }

    /// How much wider and higher the content of the lists and tables is than what they show of it.
    pub(crate) fn beyond(&self, places: &Places) -> [f32; 2] {
        let (parts, places) = (self.0.borrow(), places.0.borrow());
        let mut most = [0.0_f32; 2];
        for (at, seen) in parts.seen.iter().enumerate() {
            let Some(&[x, y, w, h]) = places.get(&at).filter(|_| scrolls(&seen.el)) else {
                continue;
            };
            for [cx, cy, cw, ch] in parts.inside(at).iter().filter_map(|n| places.get(n)) {
                most[0] = most[0].max(cx + cw - x - w);
                most[1] = most[1].max(cy + ch - y - h);
            }
        }
        most
    }

    /// The drawing in this rectangle within the first element: left, top, width and height. `scale` is that of the window, by which
    /// Rune breaks lines of text. `pixels` is a picture of the whole; without it
    /// the drawing leaves out what has no shape.
    ///
    /// # Errors
    ///
    /// As [`Drawing::new`]; also when the place of the first element is not known.
    pub(crate) fn drawing(
        &self,
        places: &Places,
        scale: f32,
        pixels: Option<&Picture>,
        frame: [f32; 4],
    ) -> Result<Drawing, ModelError> {
        let (parts, places) = (self.0.borrow(), places.0.borrow());
        let whole = places.get(&0).copied().unwrap_or_default();
        let mut pen = Pen {
            parts: &parts,
            places: &places,
            whole,
            frame,
            seen: [0.0, 0.0, frame[2], frame[3]],
            scale: if scale > 0.0 { scale } else { 1.0 },
            letters: Letters::new(),
            pixels,
            items: Vec::new(),
        };
        let start = Move {
            by: 1.0,
            to: [-whole[0] - frame[0], -whole[1] - frame[1]],
        };
        pen.element(0, start, 1.0);
        Drawing::new([frame[2], frame[3]], pen.items)
    }
}

fn walk<S: 'static>(el: &mut El, places: &Places, out: &Rc<RefCell<Parts>>) {
    let children = std::mem::take(&mut el.children);
    let at = {
        let parts = &mut *out.borrow_mut();
        parts.seen.push(Seen {
            el: el.clone(),
            end: 0,
        });
        parts.seen.len() - 1
    };
    let (all, parts) = (places.clone(), Rc::clone(out));
    each_row(el, move |number, row| {
        let first = parts.borrow().seen.len();
        walk::<S>(row, &all, &parts);
        parts.borrow_mut().rows.insert((at, number), first);
    });
    let map = Rc::clone(&places.0);
    let own = std::mem::replace(el, rune::el());
    *el = own.chain_on_layout_tx(move |_: &mut S, rect, _| {
        map.borrow_mut().insert(at, rect);
    });
    el.children = children;
    for child in &mut el.children {
        walk::<S>(child, places, out);
    }
    let parts = &mut *out.borrow_mut();
    parts.seen[at].end = parts.seen.len();
}

/// How a position of the layout becomes one of the drawing.
#[derive(Clone, Copy)]
struct Move {
    by: f32,
    to: [f32; 2],
}

impl Move {
    fn point(self, [x, y]: [f32; 2]) -> [f32; 2] {
        [x * self.by + self.to[0], y * self.by + self.to[1]]
    }

    fn rect(self, [x, y, w, h]: [f32; 4]) -> [f32; 4] {
        let [x, y] = self.point([x, y]);
        [x, y, w * self.by, h * self.by]
    }
}

/// The color with this share of its opacity, as files write it.
fn ink(color: Color, share: f32) -> Ink {
    let [r, g, b] = [color.r, color.g, color.b].map(rune::color::srgb_encode);
    [r, g, b, color.a * share]
}

struct Pen<'a> {
    parts: &'a Parts,
    places: &'a HashMap<usize, [f32; 4]>,
    whole: [f32; 4],
    frame: [f32; 4],
    /// The part of the drawing that is seen: left, top, right and bottom.
    seen: [f32; 4],
    scale: f32,
    letters: Letters,
    pixels: Option<&'a Picture>,
    items: Vec<Item>,
}

impl Pen<'_> {
    fn fill(&mut self, path: Vec<Way>, color: Color, share: f32) {
        if color.a * share > 0.0 && !path.is_empty() {
            self.items.push(Item::Fill {
                path,
                even_odd: false,
                ink: ink(color, share),
                says: None,
            });
        }
    }

    /// The element with this number and all inside it.
    fn element(&mut self, at: usize, outer: Move, outer_share: f32) {
        let parts = self.parts;
        let el = &parts.seen[at].el;
        let Some(&rect) = self.places.get(&at) else {
            // It has no place, so Rune does not show it.
            return;
        };
        let share = outer_share * opacity(el);
        if share <= 0.0 {
            return;
        }
        let inner = own_move(el, rect, outer);
        let drawn = inner.rect(rect);
        self.own(el, rect, inner, share);
        let clip = clip_of(el, drawn, inner.by);
        let before = self.seen;
        if clip.is_some() {
            let [x, y, w, h] = drawn;
            let [left, top, right, bottom] = before;
            self.seen = [x.max(left), y.max(top), right.min(x + w), bottom.min(y + h)];
        }
        if let Some(path) = &clip {
            self.items.push(Item::Clip(path.clone()));
        }
        let order = |n: usize| parts.seen[n].el.vis.cold.get().map_or(0, |c| c.paint_order);
        let inside = parts.inside(at).into_iter();
        let mut children: Vec<_> = inside.map(|n| (order(n), n)).collect();
        children.sort_by_key(|(order, _)| *order);
        let rows = parts.rows.range((at, 0)..=(at, usize::MAX));
        let rows: HashSet<usize> = rows.map(|(_, n)| *n).collect();
        for (_, child) in children {
            // Rune keeps rows ready before and after those that show.
            if rows.contains(&child) && !self.is_seen(child, inner) {
                continue;
            }
            self.element(child, inner, share);
        }
        if clip.is_some() {
            self.items.push(Item::Release);
        }
        self.seen = before;
    }

    fn is_seen(&self, at: usize, place: Move) -> bool {
        let Some(rect) = self.places.get(&at) else {
            return false;
        };
        let [x, y, w, h] = place.rect(*rect);
        let [left, top, right, bottom] = self.seen;
        x < right && x + w > left && y < bottom && y + h > top
    }

    /// What the element itself shows: its ground, its shapes, its text and its border.
    fn own(&mut self, el: &El, rect: [f32; 4], place: Move, share: f32) {
        let drawn = place.rect(rect);
        let radii = el.vis.radii().map(|r| r * place.by);
        let share = share * el.vis.cold.get().map_or(1.0, |c| c.paint_alpha);
        let mut ground = drawn;
        let rare = el.vis.cold.get();
        if rare.is_some_and(|c| c.hairline) {
            // Half as thick as its layout.
            let thin = usize::from(ground[3] <= ground[2]) + 2;
            ground[thin - 2] += ground[thin] / 4.0;
            ground[thin] /= 2.0;
        }
        if let Some(cold) = rare {
            self.edges(&cold.shadows, drawn, radii, place.by, share);
        }
        self.fill(rounded(ground, radii), el.vis.fill, share);
        if let Some(cold) = rare {
            let origin = Move {
                by: place.by,
                to: [drawn[0], drawn[1]],
            };
            let size = [rect[2], rect[3]];
            let built = cold
                .shape_builder
                .as_ref()
                .and_then(|b| b.resolve(size, self.scale, rune::el::PassiveShapeMode::Peek));
            for shape in [cold.shape.clone(), built].into_iter().flatten() {
                if !shapes::draw(&shape, size, origin, share, &mut self.items) {
                    self.cut(drawn);
                }
            }
            if let Some((icon, color)) = &cold.icon {
                let body = match icon {
                    IconSource::Static(icon) => Some((icon.body, icon.view_box())),
                    IconSource::Dynamic(_) => None,
                };
                let done = body.is_some_and(|(body, view)| {
                    shapes::icon(body, view, drawn, ink(*color, share), &mut self.items)
                });
                if !done {
                    self.cut(drawn);
                }
            }
            if cold.pixels.is_some() || cold.gradient.is_some() || cold.radial.is_some() {
                self.cut(drawn);
            }
        }
        if let Some(spec) = &el.text {
            let inset = shapes::insets(el);
            let done = (self.letters).draw(
                spec,
                rect,
                inset,
                (place, self.scale, share),
                &mut self.items,
            );
            if !done {
                self.cut(drawn);
            }
        }
        self.border(el, drawn, radii, place.by, share);
    }

    /// Shadows without blur, which are edges in truth. Soft ones are left out: a file for print has
    /// none.
    fn edges(&mut self, shadows: &[Shadow], inner: [f32; 4], radii: [f32; 4], by: f32, share: f32) {
        for shadow in shadows.iter().filter(|s| s.blur == 0.0 && !s.inset) {
            let more = shadow.spread * by;
            let [x, y, w, h] = inner;
            let rect = [
                x - more + shadow.x * by,
                y - more + shadow.y * by,
                w + 2.0 * more,
                h + 2.0 * more,
            ];
            if rect[2] <= 0.0 || rect[3] <= 0.0 || shadow.color.a * share <= 0.0 {
                continue;
            }
            let wider = radii.map(|r| if r > 0.0 { (r + more).max(0.0) } else { 0.0 });
            let mut path = rounded(rect, wider);
            path.extend(rounded(inner, radii));
            self.items.push(Item::Fill {
                path,
                even_odd: true,
                ink: ink(shadow.color, share),
                says: None,
            });
        }
    }

    fn border(&mut self, el: &El, [x, y, w, h]: [f32; 4], radii: [f32; 4], by: f32, share: f32) {
        let color = el.vis.border();
        let sides = el.vis.cold.get().and_then(|c| c.border_sides);
        if let Some([top, right, bottom, left]) = sides.map(|s| s.map(|v| v * by)) {
            for rect in [
                [x, y, w, top],
                [x + w - right, y, right, h],
                [x, y + h - bottom, w, bottom],
                [x, y, left, h],
            ] {
                if rect[2] > 0.0 && rect[3] > 0.0 {
                    self.fill(rounded(rect, [0.0; 4]), color, share);
                }
            }
            return;
        }
        let width = el.vis.border_width() * by;
        if width <= 0.0 || color.a * share <= 0.0 {
            return;
        }
        // The line lies inside the edge.
        let half = width / 2.0;
        let rect = [x + half, y + half, w - width, h - width];
        let dashes = el.vis.cold.get().and_then(|c| c.border_dash);
        self.items.push(Item::Stroke {
            path: rounded(rect, radii.map(|r| (r - half).max(0.0))),
            stroke: crate::model::export::Stroke {
                width,
                end: crate::model::export::End::Flat,
                dashes: dashes.map_or_else(Vec::new, |d| d.map(|v| v * by).to_vec()),
            },
            ink: ink(color, share),
        });
    }

    /// Puts in the pixels of a rectangle of the drawing.
    fn cut(&mut self, [x, y, w, h]: [f32; 4]) {
        let Some(pixels) = self.pixels else { return };
        let [left, top, ..] = self.frame;
        let [x, y] = [x + left, y + top];
        let sharp = [
            pixels.width() as f32 / self.whole[2],
            pixels.height() as f32 / self.whole[3],
        ];
        let limit = [pixels.width(), pixels.height()];
        // Whole pixels, so that nothing is blurred.
        let edge = |v: f32, i: usize| (v * sharp[i]).round().clamp(0.0, limit[i] as f32) as u32;
        let (from, to) = ([edge(x, 0), edge(y, 1)], [edge(x + w, 0), edge(y + h, 1)]);
        if let Some(picture) = pixels.part(from, to) {
            let [fx, fy] = [from[0] as f32 / sharp[0], from[1] as f32 / sharp[1]];
            let size = [picture.width() as f32, picture.height() as f32];
            self.items.push(Item::Pixels {
                rect: [fx - left, fy - top, size[0] / sharp[0], size[1] / sharp[1]],
                picture,
            });
        }
    }
}

/// How much of itself the element shows.
fn opacity(el: &El) -> f32 {
    let cold = el.vis.cold.get();
    // What shows only under the pointer rests.
    let group = cold.and_then(|c| c.group_opacity).map_or(1.0, |o| o[0]);
    el.vis.opacity * group * cold.map_or(1.0, |c| c.layer_opacity)
}

/// How the positions inside the element move, by its shift and its scale.
fn own_move(el: &El, [x, y, w, h]: [f32; 4], outer: Move) -> Move {
    let mut shift = [0.0; 2];
    let mut origin = [0.5; 2];
    if let Some(cold) = el.vis.cold.get() {
        shift = cold.offset;
        origin = cold.origin.unwrap_or(origin);
    }
    let mut scale = el.scale;
    for bound in el.cold.rare_get().map_or(&[][..], |rare| &rare.live) {
        let bits = bound.raw_value_bits();
        match bound.property {
            Property::Offset => {
                let more = <[f32; 2]>::decode(bits);
                shift = [shift[0] + more[0], shift[1] + more[1]];
            }
            Property::Scale => scale *= f32::decode(bits),
            _ => {}
        }
    }
    let fixed = [x + w * origin[0], y + h * origin[1]];
    let to = [0, 1].map(|i| fixed[i] * (1.0 - scale) + shift[i]);
    let to = outer.point(to);
    Move {
        by: outer.by * scale,
        to,
    }
}

fn scrolls(el: &El) -> bool {
    el.cold.get().is_some_and(|c| c.scroll.is_some())
}

/// The edge beyond which the element shows nothing of its children.
fn clip_of(el: &El, rect: [f32; 4], by: f32) -> Option<Vec<Way>> {
    let cold = el.vis.cold.get();
    let round = cold.and_then(|c| c.clip_corners.or(c.clip_radius.map(|r| [r; 4])));
    match round {
        Some(radii) => Some(rounded(rect, radii.map(|r| r * by))),
        None if scrolls(el) || cold.is_some_and(|c| c.clip.is_some()) => {
            Some(rounded(rect, [0.0; 4]))
        }
        None => None,
    }
}
