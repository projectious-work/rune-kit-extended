//! The state of an image editor: the edits, the way back, and the picture of both.

use std::fmt;

use rune::Pixels;

use crate::model::base::ModelError;
use crate::model::viewers::{ImageEdits, ImageMark, LEAST, MARKS, MarkForm, POINTS, RasterImage};
use crate::view::patterns::Fold;

/// The longer side of the picture that the editor shows, in pixels. The edits keep their places in
/// shares, so the image that the host makes of them has its full size.
const SHOWN: u32 = 1_600;
/// The most steps to undo.
const STEPS: usize = 100;
/// The least way between two points of a line drawn by hand, as a share.
const NEAR: f32 = 0.002;
/// The size of a mark that the keyboard adds, as a share of what shows.
const ADDED: f32 = 0.3;

/// What the pointer does on the image.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ImageTool {
    /// Choose and move marks.
    #[default]
    Select,
    /// Cut the image.
    Crop,
    /// Draw by hand.
    Pen,
    /// Draw an arrow.
    Arrow,
    /// Draw the edge of a box.
    Rectangle,
    /// Draw the edge of an ellipse.
    Ellipse,
    /// Cover something.
    Cover,
}

impl ImageTool {
    pub(super) const ALL: [ImageTool; 7] = [
        ImageTool::Select,
        ImageTool::Crop,
        ImageTool::Pen,
        ImageTool::Arrow,
        ImageTool::Rectangle,
        ImageTool::Ellipse,
        ImageTool::Cover,
    ];

    /// Whether it draws marks.
    pub(super) fn draws(self) -> bool {
        !matches!(self, ImageTool::Select | ImageTool::Crop)
    }
}

/// Why the last drawing did not go on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Full {
    /// The image has as many marks as it can hold.
    Marks,
    /// The line has as many points as it can hold.
    Line,
}

/// The shape that a cut keeps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum CropShape {
    Free,
    /// Width to height in pixels.
    Fixed(f32),
}

/// The part of the cut under the pointer: which sides move with it.
#[derive(Clone, Copy, PartialEq)]
struct Grab {
    sides: [bool; 4],
    crop: [f32; 4],
}

/// What a drag does.
#[derive(Clone, Default)]
enum Doing {
    #[default]
    Nothing,
    Crop(Grab),
    Draw(MarkForm, [f32; 2]),
    Move(usize, [f32; 4]),
}

/// An image, what the user did to it, and the way back. The host keeps it.
#[derive(Clone)]
pub struct ImageEditorState {
    small: RasterImage,
    edits: ImageEdits,
    undone: Vec<ImageEdits>,
    done: Vec<ImageEdits>,
    /// The turned and cut image without marks, which stays while the user draws.
    ground: RasterImage,
    picture: Pixels,
    tool: ImageTool,
    pub(super) shape: CropShape,
    pub(super) color: usize,
    pub(super) thickness: usize,
    pub(super) chosen: Option<usize>,
    pub(super) full: Option<Full>,
    doing: Doing,
    /// The line of buttons.
    pub(super) tools: Fold,
}

impl fmt::Debug for ImageEditorState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ImageEditorState")
            .field("tool", &self.tool)
            .field("marks", &self.edits.marks().len())
            .field("steps", &self.done.len())
            .finish_non_exhaustive()
    }
}

/// The widths of a line that the editor offers, as shares of the longer side.
const WIDTHS: [f32; 3] = [0.003, 0.006, 0.012];
const WHOLE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

impl ImageEditorState {
    /// The state for an image without edits.
    pub fn new(image: &RasterImage) -> ImageEditorState {
        ImageEditorState::with_edits(image, ImageEdits::default())
    }

    /// The state for an image with earlier edits, which the user can go on with.
    pub fn with_edits(image: &RasterImage, edits: ImageEdits) -> ImageEditorState {
        let small = image.reduced(SHOWN);
        let ground = edits.cut(&small, edits.crop());
        let mut state = ImageEditorState {
            picture: Pixels::new(),
            small,
            edits,
            undone: Vec::new(),
            done: Vec::new(),
            ground,
            tool: ImageTool::default(),
            shape: CropShape::Free,
            color: 0,
            thickness: 1,
            chosen: None,
            full: None,
            doing: Doing::Nothing,
            tools: Fold::default(),
        };
        state.paint(None);
        state
    }

    /// What the user did so far.
    pub fn edits(&self) -> &ImageEdits {
        &self.edits
    }

    /// What the pointer does.
    pub fn tool(&self) -> ImageTool {
        self.tool
    }

    /// Lets the pointer do something else.
    pub fn set_tool(&mut self, tool: ImageTool) {
        let cuts = self.tool == ImageTool::Crop;
        self.tool = tool;
        self.doing = Doing::Nothing;
        self.chosen = None;
        self.full = None;
        if cuts != (tool == ImageTool::Crop) {
            self.renew();
        }
    }

    pub(super) fn picture(&self) -> &Pixels {
        &self.picture
    }

    /// The size of the picture in pixels.
    pub(super) fn size(&self) -> (u32, u32) {
        self.ground.size()
    }

    /// The part of the image that shows: all of it while the user cuts.
    pub(super) fn window(&self) -> [f32; 4] {
        if self.tool == ImageTool::Crop {
            WHOLE
        } else {
            self.edits.crop()
        }
    }

    /// A place on the picture as a place on the whole image.
    fn inside(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        let [left, top, w, h] = self.window();
        [left + x * w, top + y * h]
    }

    /// Makes the ground and the picture again.
    fn renew(&mut self) {
        self.ground = self.edits.cut(&self.small, self.window());
        self.paint(None);
    }

    /// Draws the marks, and `more` on top, which is not a mark yet.
    fn paint(&mut self, more: Option<&ImageMark>) {
        let window = self.window();
        let mut out = self.ground.clone();
        for mark in self.edits.marks().chain(more) {
            self.edits.draw(&mut out, self.small.size(), window, mark);
        }
        let (w, h) = out.size();
        self.picture = Pixels::from_rgba(w, h, out.into_rgba());
    }

    fn remember(&mut self, before: ImageEdits) {
        if before == self.edits {
            return;
        }
        if self.done.len() == STEPS {
            self.done.remove(0);
        }
        self.done.push(before);
        self.undone.clear();
        if self.full == Some(Full::Marks) {
            self.full = None;
        }
    }

    /// Whether there is a step to undo.
    pub fn can_undo(&self) -> bool {
        !self.done.is_empty()
    }

    /// Whether there is an undone step.
    pub fn can_redo(&self) -> bool {
        !self.undone.is_empty()
    }

    /// Takes the last step back.
    pub fn undo(&mut self) {
        if let Some(before) = self.done.pop() {
            self.undone.push(std::mem::replace(&mut self.edits, before));
            self.chosen = None;
            self.full = None;
            self.renew();
        }
    }

    /// Does the last undone step again.
    pub fn redo(&mut self) {
        if let Some(after) = self.undone.pop() {
            self.done.push(std::mem::replace(&mut self.edits, after));
            self.chosen = None;
            self.renew();
        }
    }

    /// Changes the edits as one step.
    pub(super) fn change(&mut self, f: impl FnOnce(&mut ImageEdits)) {
        let before = self.edits.clone();
        f(&mut self.edits);
        self.remember(before);
        self.renew();
    }

    /// The width to the height of the whole turned image, in pixels.
    fn ratio(&self) -> f32 {
        let (w, h) = self.edits.turned_size(self.small.size());
        w as f32 / h as f32
    }

    /// Cuts to a shape: the largest box of it around the middle of the old one.
    pub(super) fn set_shape(&mut self, shape: CropShape) {
        self.shape = shape;
        let CropShape::Fixed(wanted) = shape else {
            return;
        };
        let share = wanted / self.ratio();
        let [x, y, w, h] = self.edits.crop();
        let (new_w, new_h) = if w / h > share {
            (h * share, h)
        } else {
            (w, w / share)
        };
        let crop = [x + (w - new_w) / 2.0, y + (h - new_h) / 2.0, new_w, new_h];
        self.change(|edits| edits.set_crop(crop));
    }

    /// The new mark of a tool in this color.
    fn mark(&self, form: MarkForm, color: [u8; 3]) -> ImageMark {
        let width = WIDTHS.get(self.thickness).copied().unwrap_or(WIDTHS[1]);
        ImageMark { form, color, width }
    }

    fn form(&self, from: [f32; 2], to: [f32; 2]) -> Option<MarkForm> {
        let area = [
            from[0].min(to[0]),
            from[1].min(to[1]),
            (from[0] - to[0]).abs(),
            (from[1] - to[1]).abs(),
        ];
        Some(match self.tool {
            ImageTool::Select | ImageTool::Crop => return None,
            ImageTool::Pen => MarkForm::Pen(vec![from]),
            ImageTool::Arrow => MarkForm::Arrow(from, to),
            ImageTool::Rectangle => MarkForm::Rectangle(area),
            ImageTool::Ellipse => MarkForm::Ellipse(area),
            ImageTool::Cover => MarkForm::Cover(area),
        })
    }

    /// A drag begins at a place on the picture. `reach` says how far around an edge the pointer
    /// still takes it.
    pub(super) fn begin(&mut self, at: [f32; 2], reach: [f32; 2]) {
        let at = self.inside(at);
        let drawn = self.tool.draws() && self.edits.marks().len() >= MARKS;
        self.full = drawn.then_some(Full::Marks);
        self.doing = match self.tool {
            _ if drawn => Doing::Nothing,
            ImageTool::Crop => {
                let crop @ [x, y, w, h] = self.edits.crop();
                let near = |from: f32, to: f32, reach: f32| (from - to).abs() <= reach;
                let mut sides = [
                    near(at[0], x, reach[0]),
                    near(at[1], y, reach[1]),
                    near(at[0], x + w, reach[0]),
                    near(at[1], y + h, reach[1]),
                ];
                // On a very small box both sides are near: the outer one moves it larger.
                for axis in 0..2 {
                    if sides[axis] && sides[axis + 2] {
                        let middle = crop[axis] + crop[axis + 2] / 2.0;
                        sides[axis] = at[axis] < middle;
                        sides[axis + 2] = !sides[axis];
                    }
                }
                Doing::Crop(Grab { sides, crop })
            }
            ImageTool::Select => {
                self.chosen = self.mark_at(at, reach);
                match self.chosen.and_then(|i| self.edits.marks().nth(i)) {
                    Some(mark) => Doing::Move(self.chosen.unwrap_or(0), mark.bounds()),
                    None => Doing::Nothing,
                }
            }
            _ => match self.form(at, at) {
                Some(form) => Doing::Draw(form, at),
                None => Doing::Nothing,
            },
        };
    }

    /// The top mark at a place.
    fn mark_at(&self, [px, py]: [f32; 2], reach: [f32; 2]) -> Option<usize> {
        let marks: Vec<&ImageMark> = self.edits.marks().collect();
        marks.iter().rposition(|mark| {
            let [x, y, w, h] = mark.bounds();
            px >= x - reach[0]
                && px <= x + w + reach[0]
                && py >= y - reach[1]
                && py <= y + h + reach[1]
        })
    }

    /// The pointer is at a place on the picture now, `by` away from where the drag began.
    pub(super) fn drag(&mut self, at: [f32; 2], by: [f32; 2], color: [u8; 3]) {
        let [_, _, wide, high] = self.window();
        let by = [by[0] * wide, by[1] * high];
        let at = self.inside(at.map(|v| v.clamp(0.0, 1.0)));
        match self.doing.clone() {
            Doing::Nothing => {}
            Doing::Crop(grab) => {
                let crop = self.dragged_crop(grab, by);
                // Shown at once; the step to undo is made at the end.
                self.edits.set_crop(crop);
            }
            Doing::Move(i, [x, y, w, h]) => {
                let mark = self.edits.marks().nth(i).cloned();
                if let Some(mark) = mark {
                    let moved = mark.fitted([x + by[0], y + by[1], w, h]);
                    // Points that were finite stay so.
                    let _ = self.edits.replace(i, moved);
                    self.paint(None);
                }
            }
            Doing::Draw(form, from) => {
                let form = match form {
                    MarkForm::Pen(mut points) => {
                        let last = points.last().copied().unwrap_or(from);
                        if points.len() >= POINTS {
                            // The line ends here and stays as it is.
                            self.full = Some(Full::Line);
                        } else if (last[0] - at[0]).hypot(last[1] - at[1]) >= NEAR {
                            points.push(at);
                        }
                        MarkForm::Pen(points)
                    }
                    other => self.form(from, at).unwrap_or(other),
                };
                let mark = self.mark(form.clone(), color);
                self.doing = Doing::Draw(form, from);
                self.paint(Some(&mark));
            }
        }
    }

    fn dragged_crop(&self, grab: Grab, by: [f32; 2]) -> [f32; 4] {
        let [x, y, w, h] = grab.crop;
        if grab.sides == [false; 4] {
            let left = (x + by[0]).clamp(0.0, 1.0 - w);
            let top = (y + by[1]).clamp(0.0, 1.0 - h);
            return [left, top, w, h];
        }
        let mut edges = [x, y, x + w, y + h];
        for axis in 0..2 {
            if grab.sides[axis] {
                edges[axis] = (edges[axis] + by[axis]).clamp(0.0, edges[axis + 2] - LEAST);
            }
            if grab.sides[axis + 2] {
                edges[axis + 2] = (edges[axis + 2] + by[axis]).clamp(edges[axis] + LEAST, 1.0);
            }
        }
        let [left, top, right, bottom] = edges;
        let (mut w, mut h) = (right - left, bottom - top);
        let CropShape::Fixed(wanted) = self.shape else {
            return [left, top, w, h];
        };
        let share = wanted / self.ratio();
        let across = grab.sides[0] || grab.sides[2];
        let along = grab.sides[1] || grab.sides[3];
        // The side that the user pulls leads; at a corner the smaller box wins.
        (w, h) = match (across, along) {
            (true, false) => (w, w / share),
            (false, true) => (h * share, h),
            _ if w / h > share => (h * share, h),
            _ => (w, w / share),
        };
        let shrink = (1.0 / w).min(1.0 / h).min(1.0);
        (w, h) = (w * shrink, h * shrink);
        let left = if grab.sides[0] { right - w } else { left };
        let top = if grab.sides[1] { bottom - h } else { top };
        [left.clamp(0.0, 1.0 - w), top.clamp(0.0, 1.0 - h), w, h]
    }

    /// The drag ends, or is called off.
    pub(super) fn end(&mut self, called_off: bool, color: [u8; 3]) {
        match std::mem::take(&mut self.doing) {
            Doing::Nothing => {}
            Doing::Crop(grab) => {
                let now = self.edits.crop();
                self.edits.set_crop(grab.crop);
                if !called_off {
                    self.change(|edits| edits.set_crop(now));
                }
            }
            Doing::Move(i, from) => {
                let Some(now) = self.edits.marks().nth(i).cloned() else {
                    return;
                };
                // Back and forth again, so that the whole move is one step.
                let _ = self.edits.replace(i, now.fitted(from));
                if called_off || now.bounds() == from {
                    self.paint(None);
                } else {
                    self.change(|edits| {
                        let _ = edits.replace(i, now);
                    });
                }
            }
            Doing::Draw(form, _) => {
                let mark = self.mark(form, color);
                let [_, _, w, h] = mark.bounds();
                // A press without a way draws a dot with the pen and nothing with the others.
                let empty = w.max(h) < NEAR && !matches!(mark.form, MarkForm::Pen(_));
                if called_off || empty || self.add(mark).is_err() {
                    self.paint(None);
                }
            }
        }
    }

    /// Adds a mark as one step.
    fn add(&mut self, mark: ImageMark) -> Result<(), ModelError> {
        let before = self.edits.clone();
        self.edits.add(mark)?;
        self.remember(before);
        self.paint(None);
        Ok(())
    }

    /// Adds a mark of the tool in the middle of what shows, and chooses it.
    pub(super) fn add_in_middle(&mut self, color: [u8; 3]) -> bool {
        let edge = (1.0 - ADDED) / 2.0;
        let (from, to) = (
            self.inside([edge, 1.0 - edge]),
            self.inside([1.0 - edge, edge]),
        );
        let form = match self.form(from, to) {
            Some(MarkForm::Pen(_)) => MarkForm::Pen(vec![from, to]),
            Some(form) => form,
            None => return false,
        };
        if self.add(self.mark(form, color)).is_err() {
            self.full = Some(Full::Marks);
            return false;
        }
        self.chosen = self.edits.marks().len().checked_sub(1);
        true
    }

    /// Moves the chosen mark, or makes it larger. With the tool to cut it is the cut.
    pub(super) fn nudge(&mut self, by: [f32; 2], resize: bool) -> bool {
        if self.tool == ImageTool::Crop {
            let grab = Grab {
                sides: [false, false, resize && by[0] != 0.0, resize && by[1] != 0.0],
                crop: self.edits.crop(),
            };
            let crop = self.dragged_crop(grab, by);
            self.change(|edits| edits.set_crop(crop));
            return true;
        }
        let Some(i) = self.chosen else {
            return false;
        };
        let Some(mark) = self.edits.marks().nth(i) else {
            return false;
        };
        let [x, y, w, h] = mark.bounds();
        let to = if resize {
            // A flat mark, such as a level arrow, cannot get a height.
            [x, y, (w + by[0]).max(NEAR), (h + by[1]).max(NEAR)]
        } else {
            [
                (x + by[0]).clamp(-w / 2.0, 1.0 - w / 2.0),
                (y + by[1]).clamp(-h / 2.0, 1.0 - h / 2.0),
                w,
                h,
            ]
        };
        let mark = mark.fitted(to);
        self.change(|edits| {
            let _ = edits.replace(i, mark);
        });
        true
    }

    /// Takes the chosen mark away.
    pub(super) fn remove(&mut self) -> bool {
        let Some(i) = self.chosen.take() else {
            return false;
        };
        self.change(|edits| edits.remove(i));
        true
    }

    /// Where a box on the whole image lies on the picture, in shares of it.
    pub(super) fn on_picture(&self, [x, y, w, h]: [f32; 4]) -> [f32; 4] {
        let [left, top, wide, high] = self.window();
        [(x - left) / wide, (y - top) / high, w / wide, h / high]
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn ime010_a_long_line_ends_and_stays() {
        let image = RasterImage::new(4, 4, vec![255; 64]).unwrap();
        let mut state = ImageEditorState::new(&image);
        state.set_tool(ImageTool::Pen);
        state.begin([0.0, 0.0], [0.0, 0.0]);
        for i in 0..POINTS + 50 {
            let x = if i % 2 == 0 { 0.9 } else { 0.1 };
            state.drag([x, 0.5], [0.0, 0.0], [0; 3]);
        }
        assert_eq!(state.full, Some(Full::Line));
        state.end(false, [0; 3]);
        let mark = state.edits().marks().next().unwrap();
        assert!(matches!(&mark.form, MarkForm::Pen(points) if points.len() == POINTS));
    }
}
