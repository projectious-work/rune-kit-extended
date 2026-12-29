//! The edits of an image: turning, cutting and marking (`image-editing`).
//!
//! All places are shares of the width and height of the turned, not yet cut image. A turn moves
//! them along, so that a mark stays on what it marks.

use std::fmt;
use std::rc::Rc;

use crate::model::base::ModelError;

/// The most pixels of an image to edit.
const PIXELS: u64 = 64_000_000;
/// The most marks on one image.
pub(crate) const MARKS: usize = 500;
/// The most points of one drawn line.
pub(crate) const POINTS: usize = 5_000;
/// The least share of a side that a cut leaves.
pub(crate) const LEAST: f32 = 0.02;
/// The thinnest and the thickest line, as shares of the longer side.
const WIDTHS: [f32; 2] = [0.0005, 0.1];
/// The straight pieces that an ellipse is drawn with.
const ELLIPSE: usize = 72;

/// An image as red, green, blue and alpha bytes, row by row. Its debug output holds only the size.
#[derive(Clone, PartialEq, Eq)]
pub struct RasterImage {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

impl fmt::Debug for RasterImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RasterImage")
            .field("width", &self.width)
            .field("height", &self.height)
            .finish_non_exhaustive()
    }
}

impl RasterImage {
    /// An image of this size.
    ///
    /// # Errors
    ///
    /// No pixels, more than 64 million, or bytes that do not fit the size.
    pub fn new(width: u32, height: u32, rgba: Vec<u8>) -> Result<RasterImage, ModelError> {
        let pixels = u64::from(width) * u64::from(height);
        if pixels > PIXELS {
            return Err(ModelError::LimitExceeded {
                limit: "image_pixels",
            });
        }
        if pixels == 0 || rgba.len() as u64 != pixels * 4 {
            return Err(ModelError::InvalidDomain);
        }
        Ok(RasterImage {
            width,
            height,
            rgba,
        })
    }

    /// The width and the height in pixels.
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// The bytes.
    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }

    /// The bytes without a copy.
    pub fn into_rgba(self) -> Vec<u8> {
        self.rgba
    }

    fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let at = (y as usize * self.width as usize + x as usize) * 4;
        let bytes = self.rgba.get(at..at + 4);
        bytes
            .and_then(|bytes| bytes.try_into().ok())
            .unwrap_or_default()
    }

    /// The image no larger than `side` on its longer side; each pixel is the mean of those it
    /// stands for.
    #[must_use]
    pub fn reduced(&self, side: u32) -> RasterImage {
        let longer = self.width.max(self.height);
        if longer <= side || side == 0 {
            return self.clone();
        }
        let less = |size: u32| {
            let small = u64::from(size) * u64::from(side) / u64::from(longer);
            (small as u32).max(1)
        };
        let (w, h) = (less(self.width), less(self.height));
        let part = |at: u32, of: u32, size: u32| {
            let edge = |at: u32| (u64::from(at) * u64::from(size) / u64::from(of)) as u32;
            edge(at)..edge(at + 1).max(edge(at) + 1)
        };
        let mut rgba = Vec::with_capacity(w as usize * h as usize * 4);
        for y in 0..h {
            let rows = part(y, h, self.height);
            for x in 0..w {
                let (mut sum, mut count) = ([0_u64; 4], 0_u64);
                for sy in rows.clone() {
                    for sx in part(x, w, self.width) {
                        // Pixels that cannot be seen do not lend their color.
                        let [r, g, b, a] = self.pixel(sx, sy).map(u64::from);
                        sum[0] += r * a;
                        sum[1] += g * a;
                        sum[2] += b * a;
                        sum[3] += a;
                        count += 1;
                    }
                }
                let [r, g, b, a] = sum;
                let color = |sum: u64| (sum + a / 2).checked_div(a).unwrap_or(0) as u8;
                rgba.extend([
                    color(r),
                    color(g),
                    color(b),
                    ((a + count / 2) / count) as u8,
                ]);
            }
        }
        RasterImage {
            width: w,
            height: h,
            rgba,
        }
    }
}

/// The form of a mark. A box is left, top, width and height.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum MarkForm {
    /// A line drawn by hand.
    Pen(Vec<[f32; 2]>),
    /// An arrow from the first to the second point.
    Arrow([f32; 2], [f32; 2]),
    /// The edge of a box.
    Rectangle([f32; 4]),
    /// The edge of an ellipse in a box.
    Ellipse([f32; 4]),
    /// A filled box. What lies below is gone from the image that [`ImageEdits::apply`] gives.
    Cover([f32; 4]),
}

/// Something drawn on the image.
#[derive(Clone, Debug, PartialEq)]
pub struct ImageMark {
    /// Its form and place.
    pub form: MarkForm,
    /// Its color as red, green and blue. A mark lets nothing shine through.
    pub color: [u8; 3],
    /// The width of its line as a share of the longer side of the image.
    pub width: f32,
}

impl ImageMark {
    fn points(&mut self, mut f: impl FnMut([f32; 2]) -> [f32; 2]) {
        let mut boxed = |b: &mut [f32; 4]| {
            let [x, y, w, h] = *b;
            let ([ax, ay], [bx, by]) = (f([x, y]), f([x + w, y + h]));
            *b = [ax.min(bx), ay.min(by), (ax - bx).abs(), (ay - by).abs()];
        };
        match &mut self.form {
            MarkForm::Rectangle(b) | MarkForm::Ellipse(b) | MarkForm::Cover(b) => boxed(b),
            MarkForm::Pen(points) => points.iter_mut().for_each(|p| *p = f(*p)),
            MarkForm::Arrow(from, to) => (*from, *to) = (f(*from), f(*to)),
        }
    }

    /// The box around the mark, without the width of its line.
    pub fn bounds(&self) -> [f32; 4] {
        let around = |points: &[[f32; 2]]| {
            let first = points.first().copied().unwrap_or_default();
            let (mut low, mut high) = (first, first);
            for [x, y] in points {
                low = [low[0].min(*x), low[1].min(*y)];
                high = [high[0].max(*x), high[1].max(*y)];
            }
            [low[0], low[1], high[0] - low[0], high[1] - low[1]]
        };
        match &self.form {
            MarkForm::Rectangle(b) | MarkForm::Ellipse(b) | MarkForm::Cover(b) => *b,
            MarkForm::Pen(points) => around(points),
            MarkForm::Arrow(from, to) => around(&[*from, *to]),
        }
    }

    /// The same mark in another box.
    #[must_use]
    pub fn fitted(&self, to: [f32; 4]) -> ImageMark {
        let [x, y, w, h] = self.bounds();
        let mut mark = self.clone();
        let scale = |at: f32, from: f32, size: f32, to: f32, new: f32| {
            if size > 0.0 {
                to + (at - from) / size * new
            } else {
                to
            }
        };
        mark.points(|[px, py]| [scale(px, x, w, to[0], to[2]), scale(py, y, h, to[1], to[3])]);
        mark
    }

    fn check(&self) -> Result<(), ModelError> {
        let limit = |limit| Err(ModelError::LimitExceeded { limit });
        if let MarkForm::Pen(points) = &self.form {
            if points.len() > POINTS {
                return limit("mark_points");
            }
            if points.is_empty() {
                return Err(ModelError::InvalidDomain);
            }
        }
        // A point that is not finite makes the box so too, or hides behind the others in it.
        let mut finite = self.width.is_finite();
        self.clone().points(|p| {
            finite &= p.iter().all(|v| v.is_finite() && v.abs() <= 10.0);
            p
        });
        if !finite {
            return Err(ModelError::NonFinite { index: 0 });
        }
        Ok(())
    }
}

/// What the user did to an image. The image itself stays as it is until
/// [`ImageEdits::apply`] makes a new one.
#[derive(Clone, Debug, PartialEq)]
pub struct ImageEdits {
    turns: u8,
    mirrored: bool,
    crop: [f32; 4],
    // Shared, so that each step to undo costs little.
    marks: Vec<Rc<ImageMark>>,
}

impl Default for ImageEdits {
    fn default() -> ImageEdits {
        ImageEdits {
            turns: 0,
            mirrored: false,
            crop: [0.0, 0.0, 1.0, 1.0],
            marks: Vec::new(),
        }
    }
}

impl ImageEdits {
    /// Whether nothing was changed.
    pub fn is_empty(&self) -> bool {
        *self == ImageEdits::default()
    }

    /// The quarter turns to the right, from 0 to 3, which follow the mirroring.
    pub fn turns(&self) -> u8 {
        self.turns
    }

    /// Whether left and right are changed, before the turns.
    pub fn mirrored(&self) -> bool {
        self.mirrored
    }

    /// What the cut leaves: left, top, width and height.
    pub fn crop(&self) -> [f32; 4] {
        self.crop
    }

    /// The marks, the last one on top.
    pub fn marks(&self) -> impl ExactSizeIterator<Item = &ImageMark> {
        self.marks.iter().map(|mark| &**mark)
    }

    /// Cuts the image. A box that is too small or reaches out of the image is made to fit.
    pub fn set_crop(&mut self, crop: [f32; 4]) {
        if !crop.iter().all(|v| v.is_finite()) {
            return;
        }
        let [x, y, w, h] = crop;
        let (w, h) = (w.clamp(LEAST, 1.0), h.clamp(LEAST, 1.0));
        self.crop = [x.clamp(0.0, 1.0 - w), y.clamp(0.0, 1.0 - h), w, h];
    }

    /// Draws a mark on top of the others.
    ///
    /// # Errors
    ///
    /// More than 500 marks or 5,000 points of a line, or a place that is not finite.
    pub fn add(&mut self, mark: ImageMark) -> Result<(), ModelError> {
        if self.marks.len() >= MARKS {
            return Err(ModelError::LimitExceeded {
                limit: "image_marks",
            });
        }
        mark.check()?;
        self.marks.push(Rc::new(mark));
        Ok(())
    }

    /// Changes a mark.
    ///
    /// # Errors
    ///
    /// The same as for [`ImageEdits::add`]. Nothing changes then, or if there is no such mark.
    pub fn replace(&mut self, at: usize, mark: ImageMark) -> Result<(), ModelError> {
        mark.check()?;
        if let Some(old) = self.marks.get_mut(at) {
            *old = Rc::new(mark);
        }
        Ok(())
    }

    /// Takes a mark away.
    pub fn remove(&mut self, at: usize) {
        if at < self.marks.len() {
            self.marks.remove(at);
        }
    }

    fn carry(&mut self, f: impl Fn([f32; 2]) -> [f32; 2]) {
        let [x, y, w, h] = self.crop;
        let ([ax, ay], [bx, by]) = (f([x, y]), f([x + w, y + h]));
        self.set_crop([ax.min(bx), ay.min(by), (ax - bx).abs(), (ay - by).abs()]);
        for mark in &mut self.marks {
            Rc::make_mut(mark).points(&f);
        }
    }

    /// Turns the image with all marks by a quarter to the right.
    pub fn turn_right(&mut self) {
        self.turns = (self.turns + 1) % 4;
        self.carry(|[x, y]| [1.0 - y, x]);
    }

    /// Turns the image with all marks by a quarter to the left.
    pub fn turn_left(&mut self) {
        self.turns = (self.turns + 3) % 4;
        self.carry(|[x, y]| [y, 1.0 - x]);
    }

    /// Changes left and right of the image with all marks, as it shows now.
    pub fn mirror(&mut self) {
        self.mirrored = !self.mirrored;
        self.turns = (4 - self.turns) % 4;
        self.carry(|[x, y]| [1.0 - x, y]);
    }

    /// The size of an image after its turns, before the cut.
    pub fn turned_size(&self, (w, h): (u32, u32)) -> (u32, u32) {
        if self.turns.is_multiple_of(2) {
            (w, h)
        } else {
            (h, w)
        }
    }

    /// The new image with all edits in it. This takes a while for a large image, so a host does it
    /// away from the thread of its window.
    pub fn apply(&self, image: &RasterImage) -> RasterImage {
        let mut out = self.cut(image, self.crop);
        for mark in &self.marks {
            self.draw(&mut out, image.size(), self.crop, mark);
        }
        out
    }

    /// The turned image, cut to a box, without marks.
    pub(crate) fn cut(&self, image: &RasterImage, crop: [f32; 4]) -> RasterImage {
        let (w, h) = self.turned_size(image.size());
        let [left, top, width, height] = window((w, h), crop);
        let mut rgba = Vec::with_capacity(width as usize * height as usize * 4);
        for y in top..top + height {
            for x in left..left + width {
                // Back through the turns, then through the mirroring.
                let (sx, sy) = match self.turns {
                    0 => (x, y),
                    1 => (y, w - 1 - x),
                    2 => (w - 1 - x, h - 1 - y),
                    _ => (h - 1 - y, x),
                };
                let sx = if self.mirrored {
                    image.width - 1 - sx
                } else {
                    sx
                };
                rgba.extend(image.pixel(sx, sy));
            }
        }
        RasterImage {
            width,
            height,
            rgba,
        }
    }

    /// Draws one mark on an image that [`ImageEdits::cut`] made from one of the size `size`.
    pub(crate) fn draw(
        &self,
        out: &mut RasterImage,
        size: (u32, u32),
        crop: [f32; 4],
        mark: &ImageMark,
    ) {
        let (w, h) = self.turned_size(size);
        let [left, top, ..] = window((w, h), crop);
        let place = |[x, y]: [f32; 2]| [x * w as f32 - left as f32, y * h as f32 - top as f32];
        let width = mark.width.clamp(WIDTHS[0], WIDTHS[1]) * w.max(h) as f32;
        let radius = (width / 2.0).max(0.5);
        let mut lines = Vec::new();
        let mut path = |points: &[[f32; 2]]| {
            if let [only] = points {
                lines.push([*only, *only]);
            }
            for pair in points.windows(2) {
                if let [a, b] = pair {
                    lines.push([*a, *b]);
                }
            }
        };
        match &mark.form {
            MarkForm::Pen(points) => {
                path(&points.iter().map(|p| place(*p)).collect::<Vec<_>>());
            }
            MarkForm::Arrow(from, to) => {
                let (from, to) = (place(*from), place(*to));
                let [a, b] = head(from, to, width);
                path(&[from, to]);
                path(&[a, to, b]);
            }
            MarkForm::Rectangle([x, y, w, h]) => {
                path(&[[*x, *y], [x + w, *y], [x + w, y + h], [*x, y + h], [*x, *y]].map(place))
            }
            MarkForm::Ellipse([x, y, w, h]) => {
                let points = (0..=ELLIPSE).map(|i| {
                    let angle = i as f32 / ELLIPSE as f32 * std::f32::consts::TAU;
                    let (sin, cos) = angle.sin_cos();
                    place([x + w / 2.0 * (1.0 + cos), y + h / 2.0 * (1.0 + sin)])
                });
                path(&points.collect::<Vec<_>>());
            }
            MarkForm::Cover([x, y, w, h]) => {
                fill(out, place([*x, *y]), place([x + w, y + h]), mark.color);
                return;
            }
        }
        stroke(out, &lines, radius, mark.color);
    }
}

/// The whole pixels of a box, at least one: left, top, width and height.
fn window((w, h): (u32, u32), [x, y, wide, high]: [f32; 4]) -> [u32; 4] {
    let side = |from: f32, size: f32, of: u32| {
        let of_f = f64::from(of);
        let low = ((f64::from(from) * of_f).round() as u32).min(of - 1);
        let high = (((f64::from(from) + f64::from(size)) * of_f).round() as u32).min(of);
        (low, high.max(low + 1) - low)
    };
    let ((left, width), (top, height)) = (side(x, wide, w), side(y, high, h));
    [left, top, width, height]
}

/// The ends of the two short lines at the tip of an arrow.
fn head(from: [f32; 2], to: [f32; 2], width: f32) -> [[f32; 2]; 2] {
    let (dx, dy) = (from[0] - to[0], from[1] - to[1]);
    let length = dx.hypot(dy);
    if length <= f32::EPSILON {
        return [to, to];
    }
    let size = (width * 4.0).min(length);
    let (ux, uy) = (dx / length * size, dy / length * size);
    let (sin, cos) = (std::f32::consts::PI / 6.0).sin_cos();
    [
        [to[0] + ux * cos - uy * sin, to[1] + ux * sin + uy * cos],
        [to[0] + ux * cos + uy * sin, to[1] - ux * sin + uy * cos],
    ]
}

/// Fills all pixels that a box touches, so that nothing below shows at its edge.
fn fill(out: &mut RasterImage, a: [f32; 2], b: [f32; 2], [r, g, b_]: [u8; 3]) {
    let side = |from: f32, to: f32, of: u32| {
        let (low, high) = (from.min(to).floor(), from.max(to).ceil());
        (low.max(0.0) as usize)..(high.clamp(0.0, of as f32) as usize)
    };
    let (columns, rows) = (side(a[0], b[0], out.width), side(a[1], b[1], out.height));
    if columns.is_empty() {
        return;
    }
    for y in rows {
        let start = y * out.width as usize;
        let row = out
            .rgba
            .get_mut((start + columns.start) * 4..(start + columns.end) * 4);
        for pixel in row.unwrap_or_default().as_chunks_mut::<4>().0 {
            *pixel = [r, g, b_, 255];
        }
    }
}

/// Draws straight lines with round ends as one shape, so that they are no darker where they meet.
fn stroke(out: &mut RasterImage, lines: &[[[f32; 2]; 2]], radius: f32, color: [u8; 3]) {
    let (w, h) = (out.width as f32, out.height as f32);
    let reach = radius + 1.0;
    let ends = || lines.iter().flatten();
    let low = |axis: usize| ends().map(|p| p[axis]).fold(f32::INFINITY, f32::min) - reach;
    let high = |axis: usize| ends().map(|p| p[axis]).fold(f32::NEG_INFINITY, f32::max) + reach;
    let (x0, x1) = (low(0).floor().max(0.0), high(0).ceil().min(w));
    let (y0, y1) = (low(1).floor().max(0.0), high(1).ceil().min(h));
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let (left, top) = (x0 as usize, y0 as usize);
    let (wide, high) = ((x1 - x0) as usize, (y1 - y0) as usize);
    let mut cover = vec![0_u8; wide * high];
    for [a, b] in lines {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let length = dx * dx + dy * dy;
        let from = (a[1].min(b[1]) - reach).floor().max(y0);
        let to = (a[1].max(b[1]) + reach).ceil().min(y1);
        for row in from as usize..to.max(from) as usize {
            let y = row as f32 + 0.5;
            // Only the part of the line that comes near this row counts.
            let near = |edge: f32| {
                let t = if dy.abs() > f32::EPSILON {
                    ((edge - a[1]) / dy).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                a[0] + dx * t
            };
            let (p, q) = if dy.abs() > f32::EPSILON {
                (near(y - reach), near(y + reach))
            } else {
                (a[0], b[0])
            };
            let first = (p.min(q) - reach).floor().max(x0);
            let last = (p.max(q) + reach).ceil().min(x1);
            for column in first as usize..last.max(first) as usize {
                let x = column as f32 + 0.5;
                let t = if length > 0.0 {
                    (((x - a[0]) * dx + (y - a[1]) * dy) / length).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let away = (x - a[0] - dx * t).hypot(y - a[1] - dy * t);
                let share = ((radius + 0.5 - away).clamp(0.0, 1.0) * 255.0) as u8;
                if let Some(cell) = cover.get_mut((row - top) * wide + column - left) {
                    *cell = (*cell).max(share);
                }
            }
        }
    }
    for (at, share) in cover.iter().enumerate().filter(|(_, share)| **share > 0) {
        let pixel = ((top + at / wide) * out.width as usize + left + at % wide) * 4;
        let Some(pixel) = out.rgba.get_mut(pixel..pixel + 4) else {
            continue;
        };
        let share = u32::from(*share);
        for (old, new) in pixel.iter_mut().zip([color[0], color[1], color[2], 255]) {
            let mixed = u32::from(*old) * (255 - share) + u32::from(new) * share;
            *old = ((mixed + 127) / 255) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pixels that say where they came from.
    fn image(w: u32, h: u32) -> RasterImage {
        let rgba = (0..h).flat_map(|y| (0..w).flat_map(move |x| [x as u8, y as u8, 7, 255]));
        RasterImage::new(w, h, rgba.collect()).unwrap()
    }

    fn mark(form: MarkForm) -> ImageMark {
        ImageMark {
            form,
            color: [200, 0, 0],
            width: 0.05,
        }
    }

    #[test]
    fn ime001_four_turns_and_two_mirrors_change_nothing() {
        let image = image(5, 3);
        let mut edits = ImageEdits::default();
        edits.set_crop([0.2, 0.0, 0.4, 1.0]);
        let before = edits.apply(&image);
        assert_eq!(before.size(), (2, 3));
        for _ in 0..4 {
            edits.turn_right();
        }
        edits.mirror();
        edits.mirror();
        assert_eq!(edits.apply(&image), before);
        edits.turn_right();
        edits.turn_left();
        assert_eq!(edits.apply(&image), before);
    }

    #[test]
    fn ime002_a_turn_moves_the_corners_as_the_eye_expects() {
        let image = image(5, 3);
        let mut edits = ImageEdits::default();
        edits.turn_right();
        let turned = edits.apply(&image);
        assert_eq!(turned.size(), (3, 5));
        // The lower left corner comes to the upper left.
        assert_eq!(turned.pixel(0, 0), [0, 2, 7, 255]);
        assert_eq!(turned.pixel(2, 0), [0, 0, 7, 255]);
        edits.mirror();
        assert_eq!(edits.apply(&image).pixel(0, 0), [0, 0, 7, 255]);
        edits.turn_left();
        edits.turn_left();
        assert_eq!(edits.apply(&image).pixel(2, 4), [0, 0, 7, 255]);
    }

    #[test]
    fn ime003_a_mark_stays_on_what_it_marks() {
        let image = image(40, 20);
        let mut edits = ImageEdits::default();
        edits
            .add(mark(MarkForm::Cover([0.0, 0.0, 0.25, 0.25])))
            .unwrap();
        let count = |edits: &ImageEdits| {
            let out = edits.apply(&image);
            let all = out.rgba().as_chunks::<4>().0;
            // What the mark leaves of the pixels below it.
            let left = all.iter().filter(|p| p[2] == 7 && p[0] < 10 && p[1] < 5);
            (left.count(), all.iter().filter(|p| p[0] == 200).count())
        };
        assert_eq!(count(&edits), (0, 50));
        edits.turn_right();
        assert_eq!(count(&edits), (0, 50));
        edits.mirror();
        edits.turn_left();
        assert_eq!(count(&edits), (0, 50));
    }

    #[test]
    fn ime004_lines_are_drawn_where_they_belong() {
        let image = RasterImage::new(100, 100, vec![255; 40_000]).unwrap();
        for (form, on, off) in [
            (MarkForm::Arrow([0.1, 0.5], [0.9, 0.5]), [50, 50], [50, 70]),
            (
                MarkForm::Rectangle([0.2, 0.2, 0.6, 0.6]),
                [20, 50],
                [50, 50],
            ),
            (MarkForm::Ellipse([0.2, 0.2, 0.6, 0.6]), [20, 50], [22, 22]),
            (MarkForm::Pen(vec![[0.5, 0.5]]), [50, 50], [60, 60]),
            (
                MarkForm::Pen(vec![[0.1, 0.1], [0.9, 0.9]]),
                [30, 30],
                [30, 50],
            ),
        ] {
            let mut edits = ImageEdits::default();
            edits.add(mark(form.clone())).unwrap();
            let out = edits.apply(&image);
            assert_eq!(out.pixel(on[0], on[1]), [200, 0, 0, 255], "{form:?}");
            assert_eq!(out.pixel(off[0], off[1]), [255; 4], "{form:?}");
        }
    }

    #[test]
    fn ime005_a_smaller_image_keeps_its_colors() {
        let small = image(4, 2).reduced(2);
        assert_eq!(small.size(), (2, 1));
        assert_eq!(small.pixel(0, 0), [1, 1, 7, 255]);
        assert_eq!(image(4, 2).reduced(9).size(), (4, 2));
    }

    #[test]
    fn ime010_what_does_not_fit_is_refused() {
        let code = |error: ModelError| error.code();
        assert_eq!(
            code(RasterImage::new(0, 4, vec![]).unwrap_err()),
            "invalid_domain"
        );
        assert_eq!(
            code(RasterImage::new(2, 2, vec![0; 3]).unwrap_err()),
            "invalid_domain"
        );
        let huge = RasterImage::new(u32::MAX, u32::MAX, vec![]).unwrap_err();
        assert_eq!(code(huge), "limit_exceeded");
        let mut edits = ImageEdits::default();
        edits.set_crop([f32::NAN; 4]);
        assert!(edits.is_empty());
        edits.set_crop([0.9, -3.0, 0.5, 0.0]);
        assert_eq!(edits.crop(), [0.5, 0.0, 0.5, LEAST]);
        let long = mark(MarkForm::Pen(vec![[0.0; 2]; POINTS + 1]));
        assert_eq!(code(edits.add(long).unwrap_err()), "limit_exceeded");
        let lost = mark(MarkForm::Pen(vec![[0.0; 2], [f32::INFINITY, 0.0]]));
        assert_eq!(code(edits.add(lost).unwrap_err()), "non_finite");
        for _ in 0..MARKS {
            edits.add(mark(MarkForm::Cover([0.0; 4]))).unwrap();
        }
        let more = edits.add(mark(MarkForm::Cover([0.0; 4])));
        assert_eq!(code(more.unwrap_err()), "limit_exceeded");
        // Marks far outside of the image are no work and no error.
        assert_eq!(edits.apply(&image(3, 3)).size(), (1, 1));
    }
}
