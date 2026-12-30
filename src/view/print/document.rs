//! What is printed.

use std::fmt;

use rune::Pixels;

#[cfg(feature = "planning")]
use super::plan::PrintPlan;
use crate::model::base::ModelError;
use crate::model::export::{Picture, Sheet, SheetCell};

/// The most parts, cells of tables, tasks of plans and bytes of text of a document.
const MOST_PARTS: usize = 10_000;
const MOST_CELLS: usize = 100_000;
const MOST_TASKS: usize = 10_000;
const MOST_TEXT: usize = 2_000_000;

/// A picture that Rune can draw, with its size in points and its words.
#[derive(Clone)]
pub struct Figure {
    pub(super) pixels: Pixels,
    pub(super) size: [f32; 2],
    pub(super) label: String,
}

/// One part of a document, from top to bottom.
#[derive(Clone)]
#[non_exhaustive]
pub enum PrintPart {
    /// A heading, which stays on the page of what follows it.
    Heading {
        /// 1 for the largest up to 4.
        level: u8,
        /// Its text.
        text: String,
    },
    /// A paragraph. A line break in it stays one.
    Text(String),
    /// The points of a list.
    Points(Vec<String>),
    /// A table. Its titles stand on every page; columns that do not fit follow on further pages,
    /// each time beside the first column. Numbers stand to the right. A host that wants values
    /// written in its own way gives them as text.
    Table(Sheet),
    /// The tasks of a plan with their bars.
    #[cfg(feature = "planning")]
    Plan(Box<PrintPlan>),
    /// A picture, such as that of a chart.
    Figure(Figure),
    /// A formula on a line of its own, as TeX without dollar signs. One that cannot be read
    /// stands there as it is written.
    #[cfg(feature = "math")]
    Formula(String),
    /// What follows begins on a new page.
    PageBreak,
}

impl PrintPart {
    /// A picture with `per_point` pixels for a point of the screen, as [`Picture::png`] takes it.
    /// One that is larger than a page is made smaller. `label` says what it shows; it stands
    /// below the picture.
    pub fn figure(picture: &Picture, per_point: f32, label: impl Into<String>) -> PrintPart {
        let sharp = if per_point.is_finite() && per_point > 0.0 {
            per_point
        } else {
            1.0
        };
        let size = [picture.width(), picture.height()];
        PrintPart::Figure(Figure {
            pixels: Pixels::from_rgba(size[0], size[1], picture.pixels().to_vec()),
            size: size.map(|side| side as f32 / sharp),
            label: label.into(),
        })
    }

    /// The cells, tasks and bytes of text of the part.
    fn weight(&self) -> [usize; 3] {
        match self {
            PrintPart::Heading { text, .. } | PrintPart::Text(text) => [0, 0, text.len()],
            #[cfg(feature = "math")]
            PrintPart::Formula(tex) => [0, 0, tex.len()],
            PrintPart::Points(points) => [0, 0, points.iter().map(String::len).sum()],
            PrintPart::Table(sheet) => {
                let cells = sheet.rows.iter().map(Vec::len).sum::<usize>();
                let long = |cell: &SheetCell| match cell {
                    SheetCell::Text(text) => text.len(),
                    _ => 0,
                };
                let titles = sheet.columns.iter().map(|c| c.title.len());
                let text = titles.chain(sheet.rows.iter().flatten().map(long)).sum();
                // An empty row takes room too.
                [cells.max(sheet.rows.len()) + sheet.columns.len(), 0, text]
            }
            #[cfg(feature = "planning")]
            PrintPart::Plan(plan) => {
                let tasks = plan.plan.tasks();
                [0, tasks.len(), tasks.iter().map(|t| t.title().len()).sum()]
            }
            PrintPart::Figure(figure) => [0, 0, figure.label.len()],
            PrintPart::PageBreak => [0; 3],
        }
    }
}

/// What is printed: a title, which stands at the foot of every page, and the parts.
#[derive(Clone)]
pub struct PrintDocument {
    title: String,
    parts: Vec<PrintPart>,
    #[cfg(feature = "math")]
    formulas: bool,
}

impl fmt::Debug for PrintDocument {
    /// How much there is, without the content (`RKA-060`).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PrintDocument({} parts)", self.parts.len())
    }
}

impl PrintDocument {
    /// A document without parts.
    pub fn new(title: impl Into<String>) -> PrintDocument {
        PrintDocument {
            title: title.into(),
            parts: Vec::new(),
            #[cfg(feature = "math")]
            formulas: false,
        }
    }

    /// The same with one more part at the end.
    #[must_use]
    pub fn part(mut self, part: PrintPart) -> PrintDocument {
        self.parts.push(part);
        self
    }

    /// The same with a heading at the end.
    #[must_use]
    pub fn heading(self, level: u8, text: impl Into<String>) -> PrintDocument {
        let text = text.into();
        self.part(PrintPart::Heading { level, text })
    }

    /// The same with a paragraph at the end.
    #[must_use]
    pub fn text(self, text: impl Into<String>) -> PrintDocument {
        self.part(PrintPart::Text(text.into()))
    }

    /// The same with a formula on a line of its own at the end, as TeX without dollar signs.
    #[cfg(feature = "math")]
    #[must_use]
    pub fn formula(self, tex: impl Into<String>) -> PrintDocument {
        self.part(PrintPart::Formula(tex.into()))
    }

    /// Whether `$…$` in headings, paragraphs and points is set as a formula. It is not unless a
    /// host asks for it, because the texts may hold amounts in dollars; `\$` is one in any case.
    #[cfg(feature = "math")]
    #[must_use]
    pub fn with_formulas(mut self, on: bool) -> PrintDocument {
        self.formulas = on;
        self
    }

    #[cfg(feature = "math")]
    pub(super) fn sets_formulas(&self) -> bool {
        self.formulas
    }

    /// The title.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The parts in their order.
    pub fn parts(&self) -> &[PrintPart] {
        &self.parts
    }

    /// Whether it can be laid out without a wait that the user feels.
    pub(super) fn check(&self) -> Result<(), ModelError> {
        let refuse = |limit| Err(ModelError::LimitExceeded { limit });
        if self.parts.len() > MOST_PARTS {
            return refuse("print_parts");
        }
        let mut sum = [0; 3];
        for part in &self.parts {
            let weight = part.weight();
            for (sum, own) in sum.iter_mut().zip(weight) {
                *sum += own;
            }
            if sum[0] > MOST_CELLS {
                return refuse("print_cells");
            }
            if sum[1] > MOST_TASKS {
                return refuse("print_tasks");
            }
            if sum[2] > MOST_TEXT {
                return refuse("print_text");
            }
        }
        Ok(())
    }
}
