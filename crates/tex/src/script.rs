//! What a page consists of before it is drawn. Drawings name objects that a document may fill only
//! at its end, so that the pages are drawn when the run is over.

use crate::arith::Scaled;
use crate::canvas::{Canvas, Objects};
use crate::drawing::{Border, Drawing, Link, Page, Place, Point, Segment, Target, Transform};
use crate::file_font::Store;
use crate::held::{self, Held};
use crate::host::Limits;
use crate::pdf::{Object, Pdf};
use crate::pdf_file::{Dict, PdfFile, Reader, Value, page_box, read_dict};
use crate::work::Allowed;
use std::collections::HashMap;
use std::rc::Rc;

/// A step of drawing a page.
pub(crate) enum Step {
    Change(Transform),
    Save,
    Restore,
    /// A part whose changes end with it, with the names that it may use, its area, and whether it
    /// shows as one picture.
    Begin(Rc<Dict>, [f64; 4], bool),
    End,
    Run(String),
    /// The font, the sign, the size in points, and how it is turned and moved.
    Letter(usize, u8, Transform),
    Rule([f64; 4]),
    Picture(usize, Transform),
    /// A page of a PDF file.
    Document(usize, i32, Transform),
    Place(String, Point),
    Link([Point; 4], Target, Option<Border>),
}

/// The steps of a page.
pub(crate) struct Script {
    pub width: f64,
    pub height: f64,
    pub resources: Rc<Dict>,
    pub steps: Vec<Step>,
    /// The memory of the steps.
    #[expect(dead_code, reason = "it counts for as long as it exists")]
    pub held: Held,
}

impl Script {
    /// Draws the page with this number from 0.
    fn draw(
        &self,
        number: usize,
        own: &Own,
        most: usize,
        store: &mut Store,
        drawing: &mut Drawing,
    ) -> (Page, usize) {
        let mut canvas = Canvas::new(self.width, self.height, most, store);
        let mut links = Vec::new();
        play(
            &self.steps,
            &self.resources,
            own,
            &mut canvas,
            &mut |canvas, step| match step {
                Step::Place(name, [x, y]) => {
                    let place = Place {
                        page: number,
                        at: canvas.place(*x, *y),
                    };
                    drawing.places.entry(name.clone()).or_insert(place);
                }
                Step::Link(corners, target, border) => {
                    let corners = corners.map(|[x, y]| Segment::Line(canvas.place(x, y)));
                    links.extend(crate::canvas::bounds(&corners).map(|area| Link {
                        area,
                        target: target.clone(),
                        border: border.clone(),
                    }));
                }
                _ => {}
            },
        );
        canvas.page.links = links;
        canvas.finish()
    }
}

/// Carries out steps; `other` gets those that leave nothing to see.
fn play(
    steps: &[Step],
    resources: &Rc<Dict>,
    own: &Own,
    canvas: &mut Canvas,
    other: &mut dyn FnMut(&mut Canvas, &Step),
) {
    let mut open = vec![(resources.clone(), canvas.depth())];
    for step in steps {
        if canvas.is_full() {
            break;
        }
        match step {
            Step::Change(t) => canvas.change(t),
            Step::Save => canvas.save(),
            Step::Restore => canvas.restore(),
            Step::Begin(resources, area, is_group) => {
                canvas.save();
                open.push((resources.clone(), canvas.depth()));
                canvas.state.base = canvas.state.at;
                canvas.cut_rectangle(*area);
                if *is_group {
                    canvas.enter_group();
                }
            }
            Step::End => {
                if open.len() > 1
                    && let Some((_, depth)) = open.pop()
                {
                    canvas.restore_to(depth);
                    canvas.restore();
                }
            }
            Step::Run(text) => {
                if let Some((resources, _)) = open.last() {
                    canvas.run(&crate::pdf::bytes_of(text), resources, own);
                }
            }
            Step::Letter(font, code, at) => canvas.letter(*font, u16::from(*code), at),
            Step::Rule([x, y, w, h]) => canvas.rule(*x, *y, *w, *h),
            Step::Picture(n, at) => canvas.picture(*n, at),
            Step::Document(n, page, at) => {
                if let Some(file) = own.files.get(*n) {
                    draw_document(canvas, *n, file, *page, at);
                }
            }
            Step::Place(..) | Step::Link(..) => other(canvas, step),
        }
    }
}

/// The objects that the document itself made.
struct Own<'a> {
    pdf: &'a Pdf,
    boxes: &'a HashMap<i32, Vec<Step>>,
    files: Vec<PdfFile<'a>>,
}

/// How deep boxes may lie in each other that are drawn by their numbers.
const NESTED: usize = 8;
/// How many steps of the document allow one piece of work for its drawings.
const WORK_PER_STEP: u64 = 10;

impl Objects for Own<'_> {
    fn value(&self, n: i32) -> Option<Value> {
        match self.pdf.object(n)? {
            Object::Text {
                attributes: Some(a),
                ..
            } => Some(Value::Dict(read_dict(a))),
            Object::Text { content, .. } => Reader::new(content.as_bytes(), 0).next(),
            _ => None,
        }
    }

    fn data(&self, n: i32) -> Option<Vec<u8>> {
        let (data, packed) = self.stream(n)?;
        packed.is_none().then_some(data)
    }

    fn stream(&self, n: i32) -> Option<(Vec<u8>, Option<String>)> {
        let Object::Text {
            content,
            attributes,
        } = self.pdf.object(n)?
        else {
            return None;
        };
        let dict = attributes.as_deref().map(read_dict).unwrap_or_default();
        let data = crate::pdf::bytes_of(content);
        crate::filter::unpack(&data, &dict, &|v| self.followed(v))
    }

    fn draw_box(&self, n: i32, canvas: &mut Canvas) -> bool {
        let Some(steps) = self.boxes.get(&n) else {
            return false;
        };
        if canvas.boxes < NESTED {
            canvas.boxes += 1;
            let depth = canvas.depth();
            play(steps, &Rc::default(), self, canvas, &mut |_, _| {});
            canvas.restore_to(depth);
            canvas.boxes -= 1;
        }
        true
    }
}

/// Draws a page of a PDF file into the square from 0 to 1 that `at` puts at its place.
fn draw_document(canvas: &mut Canvas, id: usize, file: &PdfFile, page: i32, at: &Transform) {
    let Some(page) = file.page(page) else {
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
    canvas.begin_document();
    canvas.run(&data, &resources.unwrap_or_default(), &Document(id, file));
    canvas.restore_to(depth);
    canvas.restore();
}

/// Draws all pages; whether nothing was left out because it would be too much.
pub(crate) fn draw_all(
    scripts: &[Script],
    (pdf, boxes): (&Pdf, &HashMap<i32, Vec<Step>>),
    documents: &[Vec<u8>],
    limits: &Limits,
    read: Box<dyn FnMut(&str) -> Option<Vec<u8>> + '_>,
    drawing: &mut Drawing,
) -> bool {
    let most_held = held::bytes().saturating_add(limits.memory);
    let _allowed = Allowed::new(limits.steps / WORK_PER_STEP);
    let mut most = limits.list;
    let mut is_whole = true;
    let mut store = Store::new(read, most_held);
    store.fonts = std::mem::take(&mut drawing.fonts);
    store.pictures = std::mem::take(&mut drawing.pictures);
    let own = Own {
        pdf,
        boxes,
        files: documents.iter().map(|d| PdfFile::read(d)).collect(),
    };
    for (number, script) in scripts.iter().enumerate() {
        let (page, used) = script.draw(number, &own, most, &mut store, drawing);
        most = most.saturating_sub(used);
        is_whole &= most > 0 && !store.is_full();
        drawing.pages.push(page);
    }
    (drawing.fonts, drawing.pictures) = (store.fonts, store.pictures);
    is_whole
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

/// A file that was read as a picture, with its number.
struct Document<'a>(usize, &'a PdfFile<'a>);

impl Objects for Document<'_> {
    fn value(&self, n: i32) -> Option<Value> {
        self.1.object(n)
    }

    fn data(&self, n: i32) -> Option<Vec<u8>> {
        self.1.stream(n)
    }

    fn id(&self) -> usize {
        self.0
    }

    fn stream(&self, n: i32) -> Option<(Vec<u8>, Option<String>)> {
        self.1.packed_stream(n)
    }
}
