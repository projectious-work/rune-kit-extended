//! Parts of a page as pixels. Rune has no masks, no layers that show through as one and no colours that
//! mix with those below. Such a part is calculated place by place, as the PDF reference tells.

use std::collections::HashMap;
use std::sync::Arc;

use rune_kit_extended_tex::drawing::{
    Face, Figure, Group, Item, Mixing, Page, Paint, Picture, Shading, Transform, transformed,
};

use super::cut::{Region, bounds};
use super::mixing::{light, mix};
use super::outline::{area, covered};
use super::sheet::reach as outline_reach;

/// The most pixels of one part. A larger one is calculated coarser.
const MOST_PIXELS: f64 = 8_000_000.0;
/// How many lines are looked at for each row of pixels.
const LINES: u32 = 8;
/// How deep masks and groups may lie in each other.
const MOST_DEEP: usize = 16;
/// The most bytes of areas that are kept for the items to come.
const MOST_KEPT: usize = 64 * 1024 * 1024;
/// The most pixels that all items of a part may cover together, and how many places where an edge
/// crosses a line. Beyond that the part is calculated coarser, or ends.
const MOST_WORK: f64 = 100_000_000.0;
/// The thinnest line in pixels.
const THINNEST: f64 = 0.5;

/// A picture file as red, green, blue and density of its pixels, row by row from the top.
pub(crate) struct Raster {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// What all pages of a document share.
pub(super) struct Shared {
    pub fonts: Vec<Face>,
    pub pictures: Vec<Picture>,
}

/// A part of a page that is calculated place by place, with all that lies there so far.
pub(crate) struct Exact {
    pub(super) shared: Arc<Shared>,
    pub(super) page: Arc<Page>,
    /// How many items belong to it, from the first one.
    pub(super) count: usize,
    /// Left, top, right and bottom edge in points.
    pub(super) bounds: [f64; 4],
}

impl std::fmt::Debug for Exact {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Exact({:?}, {} items)", self.bounds, self.count)
    }
}

/// A rectangle of pixels: left, top, right and bottom.
type Rect = [i32; 4];

fn common(a: Rect, b: Rect) -> Rect {
    [
        a[0].max(b[0]),
        a[1].max(b[1]),
        a[2].min(b[2]),
        a[3].min(b[3]),
    ]
}

#[expect(clippy::cast_sign_loss, reason = "it is not below zero")]
fn size([l, t, r, b]: Rect) -> [usize; 2] {
    [(r - l).max(0) as usize, (b - t).max(0) as usize]
}

/// How much of each pixel in a rectangle is covered, from 0 to 1.
struct Cover {
    rect: Rect,
    shares: Vec<f32>,
}

impl Cover {
    /// What is covered of the pixels from `l` to `r` in a row; those outside are not.
    fn row(&self, l: i32, r: i32, y: i32) -> impl Iterator<Item = f32> {
        let [left, top, right, bottom] = self.rect;
        let (from, to) = (l.clamp(left, right), r.clamp(left, right));
        let [wide, _] = size(self.rect);
        let [skip, down] = size([left, top, from, y]);
        let [count, _] = size([from, 0, to, 1]);
        let first = down * wide + skip;
        let inside = y >= top && y < bottom && to > from;
        let row = inside.then(|| self.shares.get(first..first + count));
        let [before, all] = [size([l, 0, from, 1])[0], size([l, 0, r, 1])[0]];
        let known = row.flatten().unwrap_or(&[]).iter().copied();
        let gap = std::iter::repeat_n(0.0, before);
        gap.chain(known).chain(std::iter::repeat(0.0)).take(all)
    }

    fn at(&self, x: i32, y: i32) -> f32 {
        let [l, t, r, b] = self.rect;
        if x < l || x >= r || y < t || y >= b {
            return 0.0;
        }
        let [wide, _] = size(self.rect);
        let [across, down] = size([l, t, x, y]);
        self.shares
            .get(down * wide + across)
            .copied()
            .unwrap_or(0.0)
    }
}

/// Colours times their density, and the density.
struct Layer {
    rect: Rect,
    pixels: Vec<[f32; 4]>,
}

impl Layer {
    fn new(rect: Rect, fill: [f32; 4]) -> Layer {
        let [w, h] = size(rect);
        Layer {
            rect,
            pixels: vec![fill; w * h],
        }
    }

    /// Puts a colour over a pixel.
    fn put(&mut self, x: i32, y: i32, color: [f32; 3], density: f32, mixing: Mixing) {
        if density <= 0.0 {
            return;
        }
        let [l, t, ..] = self.rect;
        let [wide, _] = size(self.rect);
        let [across, down] = size([l, t, x, y]);
        let Some(pixel) = self.pixels.get_mut(down * wide + across) else {
            return;
        };
        let under = pixel[3];
        let color = if mixing == Mixing::Normal || under <= 0.0 {
            color
        } else {
            let below = [0, 1, 2].map(|i| (pixel[i] / under).clamp(0.0, 1.0));
            let mixed = mix(mixing, below, color);
            [0, 1, 2].map(|i| color[i] + under * (mixed[i] - color[i]))
        };
        for (old, new) in pixel.iter_mut().zip([color[0], color[1], color[2], 1.0]) {
            *old += density * (new - *old);
        }
    }
}

/// How a place on the page becomes a pixel.
#[expect(clippy::cast_possible_truncation, reason = "places on a page")]
fn around([l, t, r, b]: [f64; 4], scale: f64) -> Rect {
    [
        (l * scale).floor() as i32,
        (t * scale).floor() as i32,
        (r * scale).ceil() as i32,
        (b * scale).ceil() as i32,
    ]
}

/// The covered share of each pixel of an area whose places are pixels.
#[expect(clippy::cast_possible_truncation, reason = "places on a page")]
fn cover(region: &Region, within: Rect, work: &mut f64) -> Option<Cover> {
    let rect = common(around(region.bounds()?, 1.0), within);
    let tall = f64::from(rect[3] - rect[1]);
    let parts = region.parts.iter();
    let edges = parts.flat_map(|p| p.iter().zip(p.iter().cycle().skip(1)));
    let crossings: f64 = edges.map(|(a, b)| (a[1] - b[1]).abs().min(tall)).sum();
    *work -= crossings * f64::from(LINES);
    if *work < 0.0 {
        return None;
    }
    let [wide, high] = size(rect);
    if wide == 0 || high == 0 {
        return None;
    }
    let mut shares = vec![0.0_f32; wide * high];
    // For each line the places where an edge crosses it, and whether it goes down.
    let mut lines: Vec<Vec<(f32, i32)>> = vec![Vec::new(); high * LINES as usize];
    let fine = f64::from(LINES);
    let top = f64::from(rect[1]);
    for part in &region.parts {
        for (i, a) in part.iter().enumerate() {
            let b = part[(i + 1) % part.len()];
            let (from, to, turn) = if a[1] < b[1] { (*a, b, 1) } else { (b, *a, -1) };
            let row = |y: f64| {
                ((y - top) * fine - 0.5)
                    .ceil()
                    .clamp(0.0, lines.len() as f64)
            };
            let steep = (to[0] - from[0]) / (to[1] - from[1]);
            #[expect(clippy::cast_sign_loss, reason = "it is not below zero")]
            let (first, last) = (row(from[1]) as usize, row(to[1]) as usize);
            for (n, line) in lines.iter_mut().enumerate().take(last).skip(first) {
                #[expect(clippy::cast_precision_loss, reason = "there are few lines")]
                let y = top + (n as f64 + 0.5) / fine;
                let x = from[0] + (y - from[1]) * steep - f64::from(rect[0]);
                line.push((x as f32, turn));
            }
        }
    }
    #[expect(clippy::cast_precision_loss, reason = "sizes of a screen")]
    let (edge, share) = (wide as f32, 1.0 / LINES as f32);
    for (n, line) in lines.iter_mut().enumerate() {
        line.sort_by(|a, b| a.0.total_cmp(&b.0));
        let row = n / LINES as usize * wide;
        let row = &mut shares[row..row + wide];
        let mut turns = 0;
        for pair in line.windows(2) {
            turns += pair[0].1;
            let inside = if region.even_odd {
                turns % 2 != 0
            } else {
                turns != 0
            };
            let (from, to) = (pair[0].0.clamp(0.0, edge), pair[1].0.clamp(0.0, edge));
            if inside && to > from {
                span(row, from, to, share);
            }
        }
    }
    Some(Cover { rect, shares })
}

/// Adds a piece of a line to the pixels that it covers.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "places in a row"
)]
fn span(row: &mut [f32], from: f32, to: f32, share: f32) {
    let (first, last) = (from as usize, to as usize);
    if first == last {
        if let Some(pixel) = row.get_mut(first) {
            *pixel += (to - from) * share;
        }
        return;
    }
    if let Some(pixel) = row.get_mut(first) {
        *pixel += (first as f32 + 1.0 - from) * share;
    }
    for pixel in &mut row[first + 1..last] {
        *pixel += share;
    }
    if let Some(pixel) = row.get_mut(last) {
        *pixel += (to - last as f32) * share;
    }
}

/// Where the colour of a pixel comes from.
enum Source<'a> {
    Color([f32; 3]),
    Shading(&'a Shading, Transform),
    Picture(&'a Raster, Transform, u32),
}

impl Source<'_> {
    /// The colour and how dense it is at the middle of a pixel.
    fn at(&self, x: i32, y: i32) -> ([f32; 3], f32) {
        let middle = [f64::from(x) + 0.5, f64::from(y) + 0.5];
        match self {
            Source::Color(color) => (*color, 1.0),
            Source::Shading(shading, back) => match place_in(shading, back.apply(middle)) {
                Some(t) => (color_at(&shading.stops, t), 1.0),
                None => ([0.0; 3], 0.0),
            },
            Source::Picture(raster, back, fine) => {
                let mut sum = [0.0; 4];
                for i in 0..fine * fine {
                    let part = |n: u32| (f64::from(n) + 0.5) / f64::from(*fine) - 0.5;
                    let at = [middle[0] + part(i % fine), middle[1] + part(i / fine)];
                    let [r, g, b, a] = pixel_at(raster, back.apply(at), *fine == 1);
                    for (s, n) in sum.iter_mut().zip([r * a, g * a, b * a, a]) {
                        *s += n;
                    }
                }
                #[expect(clippy::cast_precision_loss, reason = "at most 64")]
                let count = (fine * fine) as f32;
                let [r, g, b, a] = sum;
                let whole = a.max(1e-6);
                ([r / whole, g / whole, b / whole], a / count)
            }
        }
    }
}

/// How far on its way from 0 to 1 a shading is at a place; nothing where it has no colour.
fn place_in(shading: &Shading, [x, y]: [f64; 2]) -> Option<f64> {
    let (from, to) = (shading.from, shading.to);
    let along = [to[0] - from[0], to[1] - from[1]];
    let to_place = [x - from[0], y - from[1]];
    let dot = |a: [f64; 2], b: [f64; 2]| a[0] * b[0] + a[1] * b[1];
    let allowed = |t: f64| (t >= 0.0 || shading.extend[0]) && (t <= 1.0 || shading.extend[1]);
    let Some([first, last]) = shading.circles else {
        let t = dot(to_place, along) / dot(along, along).max(1e-18);
        return allowed(t).then_some(t.clamp(0.0, 1.0));
    };
    // The largest circle that goes through the place: a quadratic equation.
    let grows = last - first;
    let a = dot(along, along) - grows * grows;
    let b = dot(to_place, along) + first * grows;
    let c = dot(to_place, to_place) - first * first;
    let fits = |t: f64| allowed(t) && first + t * grows >= 0.0;
    let found = if a.abs() < 1e-12 {
        [c / (2.0 * b), f64::NAN]
    } else {
        let root = (b * b - a * c).sqrt();
        let both = [(b + root) / a, (b - root) / a];
        [both[0].max(both[1]), both[0].min(both[1])]
    };
    let t = found.into_iter().find(|t| t.is_finite() && fits(*t))?;
    Some(t.clamp(0.0, 1.0))
}

fn color_at(stops: &[(f64, [f32; 3])], t: f64) -> [f32; 3] {
    let Some(next) = stops.iter().position(|s| t <= s.0) else {
        return stops.last().map_or([0.0; 3], |s| s.1);
    };
    let Some(before) = next.checked_sub(1).and_then(|n| stops.get(n)) else {
        return stops[next].1;
    };
    let long = stops[next].0 - before.0;
    #[expect(clippy::cast_possible_truncation, reason = "a share from 0 to 1")]
    let share = if long > 1e-9 {
        ((t - before.0) / long) as f32
    } else {
        1.0
    };
    [0, 1, 2].map(|i| before.1[i] + share * (stops[next].1[i] - before.1[i]))
}

/// A picture at a place in the square from 0 to 1 with `y` upwards.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "places in a picture"
)]
fn pixel_at(raster: &Raster, [x, y]: [f64; 2], smooth: bool) -> [f32; 4] {
    let (w, h) = (f64::from(raster.width), f64::from(raster.height));
    let (x, y) = (x * w, (1.0 - y) * h);
    let one = |x: f64, y: f64| {
        let (x, y) = (
            x.clamp(0.0, w - 1.0) as usize,
            y.clamp(0.0, h - 1.0) as usize,
        );
        let at = 4 * (y * raster.width as usize + x);
        let found = raster.pixels.get(at..at + 4);
        found.map_or([0.0; 4], |p| [0, 1, 2, 3].map(|i| f32::from(p[i]) / 255.0))
    };
    if !smooth {
        return one(x, y);
    }
    let (left, top) = ((x - 0.5).floor(), (y - 0.5).floor());
    let (dx, dy) = ((x - 0.5 - left) as f32, (y - 0.5 - top) as f32);
    let (a, b) = (one(left, top), one(left + 1.0, top));
    let (c, d) = (one(left, top + 1.0), one(left + 1.0, top + 1.0));
    [0, 1, 2, 3].map(|i| {
        let upper = a[i] + dx * (b[i] - a[i]);
        let lower = c[i] + dx * (d[i] - c[i]);
        upper + dy * (lower - upper)
    })
}

/// An item that does something and has places in pixels.
struct Painter<'a> {
    exact: &'a Exact,
    scale: f64,
    rect: Rect,
    pictures: &'a dyn Fn(&Picture) -> Option<Raster>,
    read: HashMap<usize, Option<Raster>>,
    clips: HashMap<usize, Option<Arc<Cover>>>,
    masks: HashMap<usize, Arc<Cover>>,
    kept: usize,
    /// How much may still be done.
    work: f64,
}

impl Exact {
    /// Whether the item with this number lies within the part, so that nothing else has to draw it.
    pub(super) fn hides(&self, number: usize, item: &Item) -> bool {
        let inside = |[l, t, r, b]: [f64; 4]| {
            l >= self.bounds[0] && t >= self.bounds[1] && r <= self.bounds[2] && b <= self.bounds[3]
        };
        number < self.count && reach(item, &self.shared).is_none_or(inside)
    }

    /// The picture files that lie in the part.
    pub(crate) fn pictures(&self) -> impl Iterator<Item = &Picture> {
        let items = self.page.items.iter().take(self.count);
        items.filter_map(|item| match &item.shape {
            Figure::Picture { picture, .. } => self.shared.pictures.get(*picture),
            _ => None,
        })
    }

    /// The largest scale at which the items do not need too much time.
    fn coarseness(&self) -> f64 {
        let masks = self.page.masks.iter().flat_map(|mask| &mask.items);
        let items = self.page.items.iter().take(self.count).chain(masks);
        let own = items.filter_map(|item| cut(reach(item, &self.shared)?, self.bounds));
        let sizes: f64 = own.map(|[l, t, r, b]| (r - l) * (b - t)).sum();
        (MOST_WORK / sizes.max(1e-6)).sqrt()
    }

    /// Where the pixels lie on the page, in points, how many there are across and down, and their
    /// colours. `pictures` reads a picture file.
    pub(crate) fn render(
        &self,
        scale: f64,
        pictures: &dyn Fn(&Picture) -> Option<Raster>,
    ) -> ([f64; 4], [u32; 2], Vec<u8>) {
        let [l, t, r, b] = self.bounds;
        let most = (MOST_PIXELS / ((r - l) * (b - t)).max(1e-6)).sqrt();
        let scale = scale.min(most).min(self.coarseness());
        // Two of these pixels are one of the view, and the part begins and ends with a whole one.
        let rect = around(self.bounds, scale / 2.0).map(|n| 2 * n);
        let mut painter = Painter {
            exact: self,
            scale,
            rect,
            pictures,
            read: HashMap::new(),
            clips: HashMap::new(),
            masks: HashMap::new(),
            kept: 0,
            work: MOST_WORK,
        };
        let mut layer = Layer::new(rect, [1.0; 4]);
        let items = self.page.items.get(..self.count).unwrap_or(&[]);
        painter.items(items, &mut layer, 0);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "0 to 255"
        )]
        let byte = |n: f32| (n.clamp(0.0, 1.0) * 255.0).round() as u8;
        let pixels = layer.pixels.iter().flat_map(|p| p.map(byte)).collect();
        let size = size(rect).map(|n| u32::try_from(n).unwrap_or(0));
        (rect.map(|n| f64::from(n) / scale), size, pixels)
    }
}

impl<'a> Painter<'a> {
    fn items(&mut self, items: &'a [Item], base: &mut Layer, deep: usize) {
        // The groups that are open, each with what it holds so far.
        let mut open: Vec<(usize, Layer)> = Vec::new();
        for (i, item) in items.iter().enumerate() {
            let groups = self.groups(item);
            let same = open.iter().zip(&groups).take_while(|(a, b)| a.0 == **b);
            let same = same.count();
            while open.len() > same {
                self.close(&mut open, base, deep);
            }
            for group in groups.get(same..).unwrap_or(&[]) {
                let own = items[i..].iter().take_while(|n| self.is_in(n, *group));
                let rect = self.around(own, base.rect);
                open.push((*group, Layer::new(rect, [0.0; 4])));
            }
            let layer = open.last_mut().map_or(&mut *base, |(_, layer)| layer);
            self.item(item, layer, deep);
        }
        while !open.is_empty() {
            self.close(&mut open, base, deep);
        }
    }

    /// Whether an item belongs to a group or to one within it.
    fn is_in(&self, item: &Item, group: usize) -> bool {
        let mut next = item.group;
        while let Some(n) = next {
            if n == group {
                return true;
            }
            let all = &self.exact.page.groups;
            next = all.get(n).and_then(|g| g.within).filter(|w| *w < n);
        }
        false
    }

    /// The pixels that some items can cover.
    fn around<'i>(&self, items: impl Iterator<Item = &'i Item>, within: Rect) -> Rect {
        let all = items.filter_map(|item| reach(item, &self.exact.shared));
        let all = bounds(all.flat_map(|[l, t, r, b]| [[l, t], [r, b]]));
        let rect = all.map_or([0; 4], |all| common(around(all, self.scale), within));
        let [w, h] = size(rect);
        if w == 0 || h == 0 { [0; 4] } else { rect }
    }

    /// The groups of an item that change something, the outermost first.
    fn groups(&self, item: &Item) -> Vec<usize> {
        let all = &self.exact.page.groups;
        let mut out = Vec::new();
        let mut next = item.group;
        while let Some((n, group)) = next.and_then(|n| Some((n, all.get(n)?))) {
            if is_layer(group) {
                out.push(n);
            }
            // An outer group stands before the ones in it, so that this comes to an end.
            next = group.within.filter(|w| *w < n);
        }
        // So many layers in each other would need too much memory.
        out.truncate(MOST_DEEP);
        out.reverse();
        out
    }

    /// Puts a finished group over what lies below it.
    fn close(&mut self, open: &mut Vec<(usize, Layer)>, base: &mut Layer, deep: usize) {
        let Some((number, done)) = open.pop() else {
            return;
        };
        let group = &self.exact.page.groups[number];
        let mask = group.mask.and_then(|m| self.mask(m, deep));
        let below = open.last_mut().map_or(base, |(_, layer)| layer);
        let [l, t, r, b] = done.rect;
        let mut pixels = done.pixels.iter();
        for y in t..b {
            for x in l..r {
                let Some([red, green, blue, density]) = pixels.next().copied() else {
                    return;
                };
                if density > 0.0 {
                    let color = [red / density, green / density, blue / density];
                    let share = mask.as_ref().map_or(1.0, |m| m.at(x, y));
                    below.put(x, y, color, density * group.alpha * share, group.mixing);
                }
            }
        }
    }

    /// The area of an item in pixels.
    fn region(&self, item: &Item) -> Option<Region> {
        let scale = self.scale;
        let to = Transform([scale, 0.0, 0.0, scale, 0.0, 0.0]);
        Some(match &item.shape {
            Figure::Letter { font, code, at } => {
                let glyph = self.exact.shared.fonts.get(*font)?.glyphs.get(code)?;
                area(&glyph.outline, &at.then(&to), false)
            }
            Figure::Fill { path, even_odd } => area(path, &to, *even_odd),
            Figure::Stroke { path, pen } => {
                let mut pen = pen.clone();
                pen.width = pen.width.max(THINNEST / scale);
                let mut region = covered(path, &pen);
                for p in region.parts.iter_mut().flatten() {
                    *p = to.apply(*p);
                }
                region
            }
            Figure::Picture { at, .. } => {
                let corners = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
                Region {
                    parts: vec![corners.map(|p| to.apply(at.apply(p))).to_vec()],
                    even_odd: false,
                }
            }
        })
    }

    fn item(&mut self, item: &'a Item, layer: &mut Layer, deep: usize) {
        if item.alpha <= 0.0 {
            return;
        }
        // Most items lie elsewhere on the page.
        let Some(near) = reach(item, &self.exact.shared) else {
            return;
        };
        let [w, h] = size(common(around(near, self.scale), layer.rect));
        if w == 0 || h == 0 {
            return;
        }
        let clip = match item.clip {
            Some(n) => match self.clip(n) {
                Some(clip) => Some(clip),
                None => return,
            },
            None => None,
        };
        let within = clip
            .as_ref()
            .map_or(layer.rect, |c| common(c.rect, layer.rect));
        let Some(shape) = self
            .region(item)
            .and_then(|r| cover(&r, within, &mut self.work))
        else {
            return;
        };
        let mask = item.mask.and_then(|m| self.mask(m, deep));
        if let Figure::Picture { picture, .. } = &item.shape {
            let known = self.exact.shared.pictures.get(*picture);
            let read = self.pictures;
            self.read
                .entry(*picture)
                .or_insert_with(|| known.and_then(read));
        }
        let Some(source) = self.source(item) else {
            return;
        };
        let [l, t, r, b] = shape.rect;
        let mut shares = shape.shares.iter();
        let mut row = vec![1.0_f32; size(shape.rect)[0]];
        for y in t..b {
            // How much the clip and the mask let through.
            row.fill(1.0);
            for cover in [&clip, &mask].into_iter().flatten() {
                for (through, own) in row.iter_mut().zip(cover.row(l, r, y)) {
                    *through *= own;
                }
            }
            for (x, through) in (l..r).zip(&row) {
                let share = shares.next().copied().unwrap_or(0.0).min(1.0);
                if share <= 0.0 {
                    continue;
                }
                let share = share * *through * item.alpha;
                if share <= 0.0 {
                    continue;
                }
                let (color, density) = source.at(x, y);
                let density = density * share;
                layer.put(x, y, color, density, item.mixing);
            }
        }
    }

    fn source(&self, item: &'a Item) -> Option<Source<'_>> {
        let scale = self.scale;
        let to = Transform([scale, 0.0, 0.0, scale, 0.0, 0.0]);
        if let Figure::Picture { picture, at } = &item.shape {
            let raster = self.read.get(picture)?.as_ref()?;
            let at = at.then(&to);
            let [a, b, c, d, ..] = at.0;
            // How many of its pixels lie in one of the page.
            let many = (f64::from(raster.width) / a.hypot(b).max(1e-6))
                .max(f64::from(raster.height) / c.hypot(d).max(1e-6));
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "1 to 8"
            )]
            let fine = many.ceil().clamp(1.0, 8.0) as u32;
            return Some(Source::Picture(raster, at.inverse()?, fine));
        }
        Some(match &item.paint {
            Paint::Color(color) => Source::Color(*color),
            Paint::Shading(s) => Source::Shading(s, s.at.then(&to).inverse()?),
        })
    }

    /// What a clip lets through; nothing if that is nothing at all.
    fn clip(&mut self, number: usize) -> Option<Arc<Cover>> {
        if let Some(found) = self.clips.get(&number) {
            return found.clone();
        }
        // The clips that lie around it, down to one that is known. An outer one stands before.
        let clips = &self.exact.page.clips;
        let mut chain = vec![number];
        let mut outer = None;
        while let Some(next) =
            (clips.get(*chain.last()?)?.within).filter(|w| w < &chain[chain.len() - 1])
        {
            if let Some(found) = self.clips.get(&next) {
                outer = Some(found.clone());
                break;
            }
            chain.push(next);
        }
        let to = Transform([self.scale, 0.0, 0.0, self.scale, 0.0, 0.0]);
        for n in chain.into_iter().rev() {
            let clip = &clips[n];
            let region = area(&clip.path, &to, clip.even_odd);
            let made = match &outer {
                None => cover(&region, self.rect, &mut self.work),
                Some(None) => None,
                Some(Some(around)) => cover(&region, around.rect, &mut self.work).map(|mut own| {
                    let [l, t, r, b] = own.rect;
                    let places = (t..b).flat_map(|y| (l..r).map(move |x| (x, y)));
                    for (share, (x, y)) in own.shares.iter_mut().zip(places) {
                        *share *= around.at(x, y);
                    }
                    own
                }),
            };
            let made = made.map(Arc::new);
            self.kept += made.as_ref().map_or(0, |m| 4 * m.shares.len());
            if self.kept > MOST_KEPT {
                self.clips.clear();
                self.kept = 0;
            }
            self.clips.insert(n, made.clone());
            outer = Some(made);
        }
        outer?
    }

    /// How much a mask lets through; nothing if there is no such mask.
    fn mask(&mut self, number: usize, deep: usize) -> Option<Arc<Cover>> {
        if let Some(found) = self.masks.get(&number) {
            return Some(Arc::clone(found));
        }
        let mask = self.exact.page.masks.get(number)?;
        if deep >= MOST_DEEP {
            return None;
        }
        let rect = self.around(mask.items.iter(), self.rect);
        let mut layer = Layer::new(rect, [0.0; 4]);
        self.items(&mask.items, &mut layer, deep + 1);
        let share = |[r, g, b, a]: &[f32; 4]| {
            if mask.by_light {
                light([*r, *g, *b])
            } else {
                *a
            }
        };
        let made = Arc::new(Cover {
            rect,
            shares: layer.pixels.iter().map(share).collect(),
        });
        // Each is as large as the whole part, and few items in a row use more than one.
        if self.masks.len() > 4 {
            self.masks.clear();
        }
        self.masks.insert(number, Arc::clone(&made));
        Some(made)
    }
}

/// The rectangle around an item, without what cuts it.
pub(super) fn reach(item: &Item, shared: &Shared) -> Option<[f64; 4]> {
    match &item.shape {
        Figure::Letter { font, code, at } => {
            let glyph = shared.fonts.get(*font)?.glyphs.get(code)?;
            outline_reach(&transformed(&glyph.outline, at))
        }
        Figure::Fill { path, .. } => outline_reach(path),
        Figure::Stroke { path, pen } => {
            let air = pen.width.max(THINNEST) * pen.miter.max(1.5) / 2.0;
            outline_reach(path).map(|[l, t, r, b]| [l - air, t - air, r + air, b + air])
        }
        Figure::Picture { at, .. } => {
            let corners = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
            bounds(corners.iter().map(|p| at.apply(*p)))
        }
    }
}

/// Whether an item has to be calculated place by place. `clip` gives the rectangle around a clip and
/// whether it is one.
pub(super) fn is_hard(page: &Page, item: &Item, clip: &ClipOf) -> bool {
    let first = item.group.and_then(|g| Some((g, page.groups.get(g)?)));
    let mut groups = std::iter::successors(first, |(n, group)| {
        let outer = group.within.filter(|w| w < n)?;
        Some((outer, page.groups.get(outer)?))
    });
    let is_picture = matches!(item.shape, Figure::Picture { .. });
    item.mixing != Mixing::Normal
        || item.mask.is_some()
        || is_picture && item.clip.and_then(clip).is_some_and(|c| !c.1)
        || groups.any(|(_, g)| is_layer(g))
}

/// The rectangle around a clip and whether it is one.
type ClipOf<'a> = dyn Fn(usize) -> Option<([f64; 4], bool)> + 'a;

/// Whether the items of a group look different from the same ones without it.
fn is_layer(group: &Group) -> bool {
    group.alpha < 1.0 || group.mask.is_some() || group.mixing != Mixing::Normal
}

/// Which parts of a page have to be calculated place by place, and how many of its items, from the
/// first one, belong to them.
pub(super) fn parts(page: &Page, shared: &Shared, clip: &ClipOf) -> (Vec<[f64; 4]>, usize) {
    let paper = [0.0, 0.0, page.width, page.height];
    let mut parts: Vec<[f64; 4]> = Vec::new();
    let mut count = 0;
    for (i, item) in page.items.iter().enumerate() {
        if !is_hard(page, item, clip) {
            continue;
        }
        let own = reach(item, shared).and_then(|own| cut(own, paper));
        let own = match item.clip.and_then(clip) {
            Some((around, _)) => own.and_then(|own| cut(own, around)),
            None => own,
        };
        if let Some(own) = own {
            count = i + 1;
            join(&mut parts, own);
        }
    }
    (parts, count)
}

/// What two rectangles have in common, if that is more than nothing.
fn cut(a: [f64; 4], b: [f64; 4]) -> Option<[f64; 4]> {
    let both = [
        a[0].max(b[0]),
        a[1].max(b[1]),
        a[2].min(b[2]),
        a[3].min(b[3]),
    ];
    (both[0] < both[2] && both[1] < both[3]).then_some(both)
}

/// Adds a rectangle to some that lie apart, so that they still do.
fn join(parts: &mut Vec<[f64; 4]>, mut new: [f64; 4]) {
    while let Some(i) = parts.iter().position(|p| cut(*p, new).is_some()) {
        let old = parts.swap_remove(i);
        new = [
            old[0].min(new[0]),
            old[1].min(new[1]),
            old[2].max(new[2]),
            old[3].max(new[3]),
        ];
    }
    parts.push(new);
}
