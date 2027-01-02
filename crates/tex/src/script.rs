//! What a page consists of before it is drawn. Drawings name objects that a document may fill only
//! at its end, so that the pages are drawn when the run is over.

use crate::arith::Scaled;
use crate::canvas::{Canvas, Objects};
use crate::drawing::{Drawing, Link, Page, Place, Point, Segment, Target, Transform};
use crate::pdf_file::{Dict, PdfFile, Value, page_box};
use std::collections::HashMap;
use std::rc::Rc;

/// A step of drawing a page.
pub(crate) enum Step {
    Change(Transform),
    Save,
    Restore,
    /// A part whose changes end with it, with the names that it may use and its area.
    Begin(Rc<Dict>, [f64; 4]),
    End,
    Run(String),
    /// The font, the sign, the size in points, and how it is turned and moved.
    Letter(usize, u8, Transform),
    Rule([f64; 4]),
    Picture(usize, Transform),
    /// A page of a PDF file.
    Document(usize, i32, Transform),
    Place(String, Point),
    Link([Point; 4], Target),
}

/// The steps of a page.
pub(crate) struct Script {
    pub width: f64,
    pub height: f64,
    pub resources: Rc<Dict>,
    pub steps: Vec<Step>,
}

impl Script {
    /// Draws the page with this number from 0.
    fn draw(
        &self,
        number: usize,
        objects: &dyn Objects,
        files: &[PdfFile],
        most: usize,
        drawing: &mut Drawing,
    ) -> Page {
        let mut canvas = Canvas::new(self.width, self.height, most);
        let mut open = vec![(self.resources.clone(), 0)];
        let mut links = Vec::new();
        for step in &self.steps {
            if canvas.is_full() {
                break;
            }
            match step {
                Step::Change(t) => canvas.change(t),
                Step::Save => canvas.save(),
                Step::Restore => canvas.restore(),
                Step::Begin(resources, area) => {
                    canvas.save();
                    open.push((resources.clone(), canvas.depth()));
                    canvas.cut_rectangle(*area);
                }
                Step::End => {
                    if let Some((_, depth)) = open.pop() {
                        canvas.restore_to(depth);
                        canvas.restore();
                    }
                }
                Step::Run(text) => {
                    if let Some((resources, _)) = open.last() {
                        canvas.run(&crate::pdf::bytes_of(text), resources, objects);
                    }
                }
                Step::Letter(font, code, at) => canvas.letter(*font, *code, at),
                Step::Rule([x, y, w, h]) => canvas.rule(*x, *y, *w, *h),
                Step::Picture(n, at) => canvas.picture(*n, at),
                Step::Document(n, page, at) => {
                    if let Some(file) = files.get(*n) {
                        draw_document(&mut canvas, file, *page, at);
                    }
                }
                Step::Place(name, [x, y]) => {
                    let place = Place {
                        page: number,
                        at: canvas.place(*x, *y),
                    };
                    drawing.places.entry(name.clone()).or_insert(place);
                }
                Step::Link(corners, target) => {
                    let corners = corners.map(|[x, y]| Segment::Line(canvas.place(x, y)));
                    links.extend(crate::canvas::bounds(&corners).map(|area| Link {
                        area,
                        target: target.clone(),
                    }));
                }
            }
        }
        canvas.page.links = links;
        canvas.page
    }
}

/// Draws a page of a PDF file into the square from 0 to 1 that `at` puts at its place.
fn draw_document(canvas: &mut Canvas, file: &PdfFile, page: i32, at: &Transform) {
    let Some((page, _)) = file.page(page) else {
        return;
    };
    let Some([a, b, c, d]) = page_box(file, &page).filter(|b| b[2] > b[0] && b[3] > b[1]) else {
        return;
    };
    canvas.save();
    let depth = canvas.depth();
    let fit = Transform([
        1.0 / (c - a),
        0.0,
        0.0,
        1.0 / (d - b),
        a / (a - c),
        b / (b - d),
    ]);
    canvas.change(&fit.then(at));
    canvas.cut_rectangle([a, b, c - a, d - b]);
    let resources = file.entry(&page, "Resources");
    let resources = resources.as_ref().and_then(Value::dict).cloned();
    let parts = match page.get("Contents") {
        Some(Value::Array(parts)) => parts.clone(),
        Some(part) => match file.resolve(part) {
            Some(Value::Array(parts)) => parts,
            _ => vec![part.clone()],
        },
        None => Vec::new(),
    };
    let mut data = Vec::new();
    for part in parts {
        if let Value::Ref(n) = part {
            data.extend(file.stream(n).unwrap_or_default());
            data.push(b'\n');
        }
    }
    canvas.run(&data, &resources.unwrap_or_default(), file);
    canvas.restore_to(depth);
    canvas.restore();
}

/// Draws all pages, with at most `most` things on them together.
pub(crate) fn draw_all(
    scripts: &[Script],
    objects: &dyn Objects,
    documents: &[Vec<u8>],
    mut most: usize,
    drawing: &mut Drawing,
) {
    let files: Vec<PdfFile> = documents.iter().map(|d| PdfFile::read(d)).collect();
    for (number, script) in scripts.iter().enumerate() {
        let page = script.draw(number, objects, &files, most, drawing);
        most = most.saturating_sub(page.items.len());
        drawing.pages.push(page);
    }
}

/// The names of picture files that were read.
pub(crate) type Names = HashMap<String, (bool, usize)>;

/// Scaled points as PostScript points.
pub(crate) fn points(n: impl Into<i64>) -> f64 {
    #[expect(
        clippy::cast_precision_loss,
        reason = "sizes are far below 2 to the power of 52"
    )]
    let n = n.into() as f64;
    n / BIG_POINT
}

/// Scaled points in a PostScript point.
pub(crate) const BIG_POINT: f64 = 65_536.0 * 72.27 / 72.0;

/// The largest size as a limit for places.
pub(crate) fn size(n: i64) -> Scaled {
    i32::try_from(n).unwrap_or(crate::arith::MAX_DIMEN)
}

impl Objects for PdfFile<'_> {
    fn value(&self, n: i32) -> Option<Value> {
        self.object(n)
    }

    fn data(&self, n: i32) -> Option<Vec<u8>> {
        self.stream(n)
    }
}
