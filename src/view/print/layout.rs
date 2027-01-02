//! Puts the parts of a document on pages. All texts are broken into lines here, so that a page
//! shows exactly what was counted.

use std::collections::HashMap;

use rune::TextStyle;
use rune_kit::Kit;

use super::document::{Figure, PrintDocument, PrintPart};
#[cfg(feature = "formulas")]
use super::formulas::SetLine;
use crate::model::base::ModelError;
use crate::model::export::{PageSetup, Sheet, SheetCell, lines};
#[cfg(feature = "planning-base")]
use crate::model::plot::Primitive;
use crate::model::time::{DAY_MS, Date};
use crate::view::messages::{PrintMessages, Written};
use crate::view::render::text_width;
use crate::view::tokens::{Measures, measures, text_roles};

/// The most pages.
const MOST_PAGES: usize = 2_000;
/// The width of one character of a column, as in a workbook.
const PER_CHARACTER: f32 = 7.0;
/// How far the columns of a table may shrink before some go to another page.
const SHRINK: f32 = 0.7;
/// The least and largest width of a column.
const COLUMN: [f32; 2] = [40.0, 360.0];
/// The lines that a heading wants below it on its page.
const COMPANY: f32 = 3.0;

/// The style of a text on paper.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Face {
    Heading(u8),
    Body,
    /// Cells, labels and the foot of a page.
    Small,
    /// Titles of columns and summary tasks.
    Strong,
}

pub(super) fn style(kit: &Kit, face: Face) -> TextStyle {
    let roles = text_roles(kit);
    roles.style(match face {
        Face::Heading(0 | 1) => roles.h1,
        Face::Heading(2) => roles.h2,
        Face::Heading(3) => roles.h3,
        Face::Heading(_) => roles.h4,
        Face::Body => roles.body,
        Face::Small => roles.caption,
        Face::Strong => roles.overline,
    })
}

/// One thing on a page, with its place from the upper left corner of the room between the margins.
#[derive(Clone)]
pub(super) enum Piece {
    Line {
        at: [f32; 2],
        width: f32,
        text: String,
        face: Face,
        muted: bool,
        /// Stands at the right end of `width`.
        right: bool,
    },
    /// A thin line; a strong one below titles.
    Rule {
        at: [f32; 2],
        width: f32,
        strong: bool,
    },
    Figure {
        rect: [f32; 4],
        figure: Figure,
    },
    #[cfg(feature = "planning-base")]
    Shapes {
        rect: [f32; 4],
        shapes: Vec<Primitive>,
    },
    /// A line with formulas.
    #[cfg(feature = "formulas")]
    Set {
        at: [f32; 2],
        line: SetLine,
        face: Face,
    },
}

/// One line of a paragraph.
pub(super) struct Row {
    pub(super) text: String,
    pub(super) height: f32,
    /// The line if it has formulas.
    #[cfg(feature = "formulas")]
    pub(super) set: Option<SetLine>,
}

/// The pages of a document.
pub(super) struct Layout {
    pub(super) pages: Vec<Vec<Piece>>,
}

/// Measures words and keeps their widths.
struct Ruler {
    styles: HashMap<Face, TextStyle>,
    words: HashMap<Face, HashMap<String, f32>>,
}

/// How the cells of a table are written.
struct Words {
    written: Written,
    yes: String,
    no: String,
}

impl Words {
    fn of(kit: &Kit) -> Words {
        let texts = kit.ext::<PrintMessages>();
        Words {
            written: Written::of(kit),
            yes: texts.yes.clone(),
            no: texts.no.clone(),
        }
    }

    /// The value of a cell as people read it. A file keeps the plain form.
    fn cell(&self, cell: &SheetCell) -> String {
        match cell {
            SheetCell::Empty | SheetCell::Text(_) => cell.words(),
            SheetCell::Boolean(true) => self.yes.clone(),
            SheetCell::Boolean(false) => self.no.clone(),
            SheetCell::Integer(_) | SheetCell::Decimal { .. } | SheetCell::Float(_) => {
                self.written.number(&cell.words())
            }
            SheetCell::Date(day) => self.day(*day).unwrap_or_else(|| cell.words()),
            SheetCell::Time(wall) => {
                let plain = cell.words();
                let day = self.day(wall.div_euclid(DAY_MS));
                match (day, plain.split_once(' ')) {
                    (Some(day), Some((_, clock))) => format!("{day} {clock}"),
                    _ => plain,
                }
            }
        }
    }

    fn day(&self, number: i64) -> Option<String> {
        let day = Date::from_day_number(number)?;
        let part = |part: i8| part.unsigned_abs();
        Some(
            self.written
                .day(day.year().into(), part(day.month()), part(day.day())),
        )
    }
}

/// The place where the next part goes.
pub(super) struct Flow<'a> {
    pub(super) kit: &'a Kit,
    pub(super) measures: Measures,
    words: Words,
    ruler: Ruler,
    pages: Vec<Vec<Piece>>,
    /// Width and height between the margins.
    pub(super) room: [f32; 2],
    y: f32,
    /// The height of the headings right before the next part, which share its page.
    headed: f32,
    /// How many formulas are set so far.
    #[cfg(feature = "formulas")]
    pub(super) formulas: usize,
    #[cfg(feature = "formulas")]
    /// Whether the document wants those in its texts set.
    sets: bool,
}

/// The height of the foot of a page with the distance above it.
pub(super) fn foot(kit: &Kit) -> f32 {
    style(kit, Face::Small).line_px() + measures(kit).space.section
}

impl<'a> Flow<'a> {
    fn new(kit: &'a Kit, setup: &PageSetup) -> Flow<'a> {
        let [width, height] = setup.points();
        let margin = setup.margin_points();
        Flow {
            kit,
            measures: measures(kit),
            words: Words::of(kit),
            ruler: Ruler {
                styles: HashMap::new(),
                words: HashMap::new(),
            },
            pages: vec![Vec::new()],
            room: [width - 2.0 * margin, height - 2.0 * margin - foot(kit)],
            y: 0.0,
            headed: 0.0,
            #[cfg(feature = "formulas")]
            formulas: 0,
            #[cfg(feature = "formulas")]
            sets: false,
        }
    }

    pub(super) fn line_height(&self, face: Face) -> f32 {
        style(self.kit, face).line_px()
    }

    /// The text in lines of this width.
    pub(super) fn wrap(&mut self, text: &str, width: f32, face: Face) -> Vec<String> {
        self.wrap_with(text, width, face, &|_| None)
    }

    /// The text in lines, where `sign` tells how wide letters are that stand for something else.
    pub(super) fn wrap_with(
        &mut self,
        text: &str,
        width: f32,
        face: Face,
        sign: &dyn Fn(char) -> Option<f32>,
    ) -> Vec<String> {
        let kit = self.kit;
        let font = *self
            .ruler
            .styles
            .entry(face)
            .or_insert_with(|| style(kit, face));
        let words = self.ruler.words.entry(face).or_default();
        let mut measure = |word: &str| match words.get(word) {
            Some(width) => *width,
            None => {
                let signs = word.chars().filter_map(sign).sum::<f32>();
                let width = if signs > 0.0 {
                    let plain = word.split(|c| sign(c).is_some());
                    signs + plain.map(|part| text_width(part, font)).sum::<f32>()
                } else {
                    text_width(word, font)
                };
                if signs > 0.0 {
                    return width;
                }
                words.insert(word.to_owned(), width);
                width
            }
        };
        // Letters that stand closer or wider beside each other need a little room.
        lines(text, width - 1.0, &mut measure)
    }

    /// The lines of running text with their heights, and with formulas where the document wants
    /// them.
    fn rows(&mut self, text: &str, width: f32, face: Face) -> Vec<Row> {
        #[cfg(feature = "formulas")]
        if self.sets
            && let Some(rows) = self.set_rows(text, width, face)
        {
            return rows;
        }
        self.plain_rows(text, width, face)
    }

    pub(super) fn plain_rows(&mut self, text: &str, width: f32, face: Face) -> Vec<Row> {
        let height = self.line_height(face);
        let rows = self.wrap(text, width, face).into_iter().map(|text| Row {
            text,
            height,
            #[cfg(feature = "formulas")]
            set: None,
        });
        rows.collect()
    }

    /// The width of the widest of these texts.
    #[cfg(feature = "planning-base")]
    pub(super) fn widest(&self, texts: impl Iterator<Item = String>, face: Face) -> f32 {
        let font = style(self.kit, face);
        texts.fold(0.0, |most, text| text_width(&text, font).max(most))
    }

    /// The first of the lines, cut if there are more.
    #[cfg(feature = "planning-base")]
    pub(super) fn one_line(&mut self, text: &str, width: f32, face: Face) -> String {
        let all = self.wrap(text, width, face);
        if all.len() < 2 {
            return all.into_iter().next().unwrap_or_default();
        }
        let mut short = self.wrap(text, width - self.line_height(face), face);
        short.truncate(1);
        short.pop().unwrap_or_default() + "…"
    }

    pub(super) fn left(&self) -> f32 {
        self.room[1] - self.y
    }

    pub(super) fn is_fresh(&self) -> bool {
        self.y <= 0.0
    }

    pub(super) fn turn(&mut self) -> Result<(), ModelError> {
        if self.pages.len() >= MOST_PAGES {
            return Err(ModelError::LimitExceeded {
                limit: "print_pages",
            });
        }
        self.pages.push(Vec::new());
        self.y = 0.0;
        Ok(())
    }

    /// Turns the page if there is no room for this height; a fresh page takes everything.
    pub(super) fn need(&mut self, height: f32) -> Result<(), ModelError> {
        if height > self.left() && !self.is_fresh() {
            self.turn()?;
        }
        Ok(())
    }

    /// Adds a piece whose place is told from the next free line.
    pub(super) fn put(&mut self, mut piece: Piece) {
        match &mut piece {
            Piece::Line { at, .. } | Piece::Rule { at, .. } => at[1] += self.y,
            Piece::Figure { rect, .. } => rect[1] += self.y,
            #[cfg(feature = "planning-base")]
            Piece::Shapes { rect, .. } => rect[1] += self.y,
            #[cfg(feature = "formulas")]
            Piece::Set { at, .. } => at[1] += self.y,
        }
        if let Some(page) = self.pages.last_mut() {
            page.push(piece);
        }
    }

    pub(super) fn down(&mut self, height: f32) {
        self.y += height;
    }

    /// Free room between parts, none at the top of a page.
    pub(super) fn gap(&mut self, height: f32) {
        if !self.is_fresh() {
            self.y += height;
        }
    }

    /// The height of a heading with the distances around it.
    fn heading_height(&mut self, level: u8, text: &str) -> f32 {
        let face = Face::Heading(level);
        #[cfg(feature = "formulas")]
        let formulas = self.formulas;
        let rows = self.rows(text, self.room[0], face);
        // They are counted where the heading is put.
        #[cfg(feature = "formulas")]
        {
            self.formulas = formulas;
        }
        let space = &self.measures.space;
        space.section + rows.iter().map(|row| row.height).sum::<f32>() + space.related
    }

    /// The first of `parts` is a heading: it goes to the page where what follows it begins.
    fn heading(&mut self, parts: &[PrintPart], level: u8, text: &str) -> Result<(), ModelError> {
        if self.headed == 0.0 {
            let mut above = 0.0;
            let mut rest = parts.iter();
            let mut next = rest.next();
            // Headings that fill half a page are text of their own.
            while let Some(PrintPart::Heading { level, text }) = next
                && above < self.room[1] / 2.0
            {
                above += self.heading_height(*level, text);
                next = rest.next();
            }
            if above < self.room[1] / 2.0 {
                self.headed = above;
                let company = self.opening(next);
                self.need(above + company)?;
            }
        }
        let face = Face::Heading(level);
        self.gap(self.measures.space.section);
        let all = self.rows(text, self.room[0], face);
        self.paragraph(all, 0.0, face)?;
        self.down(self.measures.space.related);
        Ok(())
    }

    /// The least height of a part on the page where it begins, with the distance above it.
    fn opening(&mut self, part: Option<&PrintPart>) -> f32 {
        let space = self.measures.space.group;
        let height = match part {
            Some(PrintPart::Table(sheet)) => {
                let first = groups(sheet, self.room[0]).into_iter().next();
                first.map_or(0.0, |group| self.table_opening(sheet, &group))
            }
            Some(PrintPart::Figure(figure)) => {
                let (_, [_, height], label) = self.figure_size(figure);
                height + label
            }
            #[cfg(feature = "planning-base")]
            Some(PrintPart::Plan(_)) => super::plan::opening(self),
            _ => return COMPANY * self.line_height(Face::Body),
        };
        space + height
    }

    /// How many of these lines the page still takes.
    fn fitting(&self, rows: &[Row]) -> usize {
        let mut left = self.left();
        let fits = |row: &&Row| {
            // What rounding adds is no reason to turn the page.
            let fits = left >= row.height * 0.99;
            left -= row.height;
            fits
        };
        rows.iter().take_while(fits).count()
    }

    /// Lines over as many pages as they need. No page begins or ends with a single one of them.
    pub(super) fn paragraph(
        &mut self,
        all: Vec<Row>,
        x: f32,
        face: Face,
    ) -> Result<(), ModelError> {
        let mut rest = all.len();
        let mut rows = all.into_iter();
        while rest > 0 {
            let ahead = rows.as_slice();
            if self.fitting(ahead) < rest.min(2) && !self.is_fresh() {
                self.turn()?;
            }
            let mut on_page = self.fitting(ahead).clamp(1, rest);
            if rest - on_page == 1 && on_page > 2 {
                on_page -= 1;
            }
            for row in rows.by_ref().take(on_page) {
                let height = row.height;
                self.line(row, x, face);
                self.down(height);
            }
            rest -= on_page;
            if rest > 0 {
                self.turn()?;
            }
        }
        Ok(())
    }

    fn line(&mut self, row: Row, x: f32, face: Face) {
        #[cfg(feature = "formulas")]
        if let Some(line) = row.set {
            let at = [x, 0.0];
            return self.put(Piece::Set { at, line, face });
        }
        self.put(Piece::Line {
            at: [x, 0.0],
            width: self.room[0] - x,
            text: row.text,
            face,
            muted: false,
            right: false,
        });
    }

    fn points(&mut self, points: &[String]) -> Result<(), ModelError> {
        let indent = self.measures.space.section;
        for point in points {
            let all = self.rows(point, self.room[0] - indent, Face::Body);
            self.need(all.iter().take(2).map(|row| row.height).sum())?;
            self.put(Piece::Line {
                at: [self.measures.space.control, 0.0],
                width: indent,
                text: "•".into(),
                face: Face::Body,
                muted: true,
                right: false,
            });
            self.paragraph(all, indent, Face::Body)?;
            self.down(self.measures.space.control);
        }
        Ok(())
    }

    /// The words of a figure in lines, its size on paper, and the height of its words with the
    /// distance above them.
    fn figure_size(&mut self, figure: &Figure) -> (Vec<String>, [f32; 2], f32) {
        let words = if figure.label.is_empty() {
            Vec::new()
        } else {
            self.wrap(&figure.label, self.room[0], Face::Small)
        };
        let space = self.measures.space.related;
        let label = self.line_height(Face::Small) * words.len() as f32 + space;
        let [width, height] = figure.size.map(|side| side.max(1.0));
        // A figure under a heading leaves room for it.
        let above = if self.headed > 0.0 {
            self.headed + self.measures.space.group
        } else {
            0.0
        };
        let most = (self.room[1] - label - above).max(1.0);
        let scale = (self.room[0] / width).min(most / height).min(1.0);
        (words, [width * scale, height * scale], label)
    }

    fn figure(&mut self, figure: &Figure) -> Result<(), ModelError> {
        let (words, [width, height], label) = self.figure_size(figure);
        let space = self.measures.space.related;
        self.need(height + label)?;
        self.put(Piece::Figure {
            rect: [0.0, 0.0, width, height],
            figure: figure.clone(),
        });
        self.down(height + space);
        for text in words {
            self.put(Piece::Line {
                at: [0.0, 0.0],
                width: self.room[0],
                text,
                face: Face::Small,
                muted: true,
                right: false,
            });
            self.down(self.line_height(Face::Small));
        }
        Ok(())
    }

    fn table(&mut self, sheet: &Sheet) -> Result<(), ModelError> {
        for group in groups(sheet, self.room[0]) {
            self.gap(self.measures.space.group);
            self.group(sheet, &group)?;
        }
        Ok(())
    }

    /// The titles of these columns in lines, and how many of the lines are shown.
    fn titles(&mut self, sheet: &Sheet, group: &[(usize, f32)]) -> (Vec<Vec<String>>, usize) {
        let between = 2.0 * self.measures.space.related;
        let titles = group
            .iter()
            .map(|&(at, width)| self.wrap(&sheet.columns[at].title, width - between, Face::Strong))
            .collect();
        // Titles of many lines are cut, so that rows have room on every page.
        let most = ((self.room[1] / 3.0) / self.line_height(Face::Small)).max(1.0) as usize;
        (titles, most)
    }

    fn row(&mut self, row: &[SheetCell], group: &[(usize, f32)]) -> Vec<Vec<String>> {
        let between = 2.0 * self.measures.space.related;
        let cell = |&(at, width): &(usize, f32)| match row.get(at) {
            Some(cell) => {
                let words = self.words.cell(cell);
                self.wrap(&words, width - between, Face::Small)
            }
            None => Vec::new(),
        };
        group.iter().map(cell).collect()
    }

    /// The titles of a table with its first row, or with one line of a row that takes pages.
    fn table_opening(&mut self, sheet: &Sheet, group: &[(usize, f32)]) -> f32 {
        let pad = 2.0 * self.measures.space.control;
        let line = self.line_height(Face::Small);
        let (titles, most) = self.titles(sheet, group);
        let head = tall(&titles).min(most) as f32 * line + pad;
        let first = sheet
            .rows
            .first()
            .map_or(0, |row| tall(&self.row(row, group)));
        let whole = head + first as f32 * line + pad;
        // As much as a heading leaves of a page.
        if whole <= self.room[1] - self.headed - self.measures.space.group {
            whole
        } else {
            head + line + pad
        }
    }

    /// Some columns of a table with all rows.
    fn group(&mut self, sheet: &Sheet, group: &[(usize, f32)]) -> Result<(), ModelError> {
        let pad = self.measures.space.control;
        let line = self.line_height(Face::Small);
        let (titles, most) = self.titles(sheet, group);
        let right: Vec<bool> = group.iter().map(|&(at, _)| is_figures(sheet, at)).collect();
        let head = tall(&titles).min(most) as f32 * line + 2.0 * pad;
        let opening = self.table_opening(sheet, group);
        self.need(opening)?;
        self.cells(&titles, 0..most, group, &right, Face::Strong);
        for row in &sheet.rows {
            let cells = self.row(row, group);
            let count = tall(&cells);
            let whole = count as f32 * line + 2.0 * pad;
            let page = self.room[1] - head;
            let mut from = 0;
            while from < count {
                // A row that fits on a page is not divided.
                let wanted = if whole <= page {
                    whole
                } else {
                    line + 2.0 * pad
                };
                if wanted > self.left() {
                    self.turn()?;
                    self.cells(&titles, 0..most, group, &right, Face::Strong);
                }
                let fit = ((self.left() - 2.0 * pad) / line + 0.01).floor().max(1.0) as usize;
                let to = (from + fit).min(count);
                self.cells(&cells, from..to, group, &right, Face::Small);
                from = to;
            }
        }
        Ok(())
    }

    /// One row with these lines of its cells, and the rule below it.
    fn cells(
        &mut self,
        cells: &[Vec<String>],
        lines: std::ops::Range<usize>,
        group: &[(usize, f32)],
        right: &[bool],
        face: Face,
    ) {
        let pad = self.measures.space.control;
        // The text of the first and last column stands where the text around the table does.
        let between = 2.0 * self.measures.space.related;
        let line = self.line_height(Face::Small);
        let whole = group.iter().map(|c| c.1).sum::<f32>();
        let mut x = 0.0;
        let mut most = 1;
        for ((cell, &(_, width)), &right) in cells.iter().zip(group).zip(right) {
            let shown = cell.iter().take(lines.end).skip(lines.start);
            for (n, text) in shown.enumerate() {
                most = most.max(n + 1);
                if !text.is_empty() {
                    self.put(Piece::Line {
                        at: [x, pad + n as f32 * line],
                        width: if x + width + 1.0 > whole {
                            width
                        } else {
                            width - between
                        },
                        text: text.clone(),
                        face,
                        muted: false,
                        right,
                    });
                }
            }
            x += width;
        }
        self.down(most as f32 * line + 2.0 * pad);
        self.put(Piece::Rule {
            at: [0.0, 0.0],
            width: x,
            strong: face == Face::Strong,
        });
    }
}

/// The lines of the cell that has most of them, at least one.
fn tall(cells: &[Vec<String>]) -> usize {
    cells.iter().map(Vec::len).max().unwrap_or(0).max(1)
}

/// Whether a column holds numbers or nothing else. Its cells stand at the right.
fn is_figures(sheet: &Sheet, at: usize) -> bool {
    let mut any = false;
    for cell in sheet.rows.iter().filter_map(|row| row.get(at)) {
        match cell {
            SheetCell::Empty => {}
            SheetCell::Integer(_) | SheetCell::Decimal { .. } | SheetCell::Float(_) => any = true,
            _ => return false,
        }
    }
    any
}

/// The columns that stand beside each other, with their widths: all of them if they fit with a
/// little less room each, otherwise several groups that begin with the first column.
fn groups(sheet: &Sheet, room: f32) -> Vec<Vec<(usize, f32)>> {
    let wide = |width: f32| {
        let width = if width.is_finite() { width } else { 0.0 };
        (width * PER_CHARACTER).clamp(COLUMN[0], COLUMN[1].min(room / 2.0))
    };
    let widths: Vec<f32> = sheet.columns.iter().map(|c| wide(c.width)).collect();
    if widths.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    if widths.iter().sum::<f32>() * SHRINK <= room {
        out.push(widths.into_iter().enumerate().collect::<Vec<_>>());
    } else {
        let first = (0, widths[0]);
        let mut group = vec![first];
        let mut used = first.1;
        for (at, &width) in widths.iter().enumerate().skip(1) {
            if used + width > room {
                out.push(std::mem::replace(&mut group, vec![first]));
                used = first.1;
            }
            group.push((at, width));
            used += width;
        }
        out.push(group);
    }
    for group in &mut out {
        // Every table is as wide as the text around it.
        let factor = room / group.iter().map(|c| c.1).sum::<f32>();
        group.iter_mut().for_each(|column| column.1 *= factor);
    }
    out
}

/// The pages of `document` on this paper with the fonts and distances of `kit`.
pub(super) fn layout(
    document: &PrintDocument,
    setup: &PageSetup,
    kit: &Kit,
) -> Result<Layout, ModelError> {
    let mut flow = Flow::new(kit, setup);
    #[cfg(feature = "formulas")]
    {
        flow.sets = document.sets_formulas();
    }
    let mut fresh = false;
    for (at, part) in document.parts().iter().enumerate() {
        if std::mem::take(&mut fresh) {
            flow.turn()?;
        }
        match part {
            PrintPart::Heading { level, text } => {
                flow.heading(&document.parts()[at..], *level, text)?;
                continue;
            }
            PrintPart::Text(text) => {
                let all = flow.rows(text, flow.room[0], Face::Body);
                flow.gap(flow.measures.space.related);
                flow.paragraph(all, 0.0, Face::Body)?;
            }
            PrintPart::Points(points) => {
                flow.gap(flow.measures.space.related);
                flow.points(points)?;
            }
            PrintPart::Table(sheet) => flow.table(sheet)?,
            #[cfg(feature = "formulas")]
            PrintPart::Formula(tex) => {
                flow.gap(flow.measures.space.group);
                flow.formula(tex)?;
                flow.down(flow.measures.space.related);
            }
            #[cfg(feature = "planning-base")]
            PrintPart::Plan(plan) => {
                flow.gap(flow.measures.space.group);
                super::plan::put(&mut flow, plan)?;
            }
            PrintPart::Figure(figure) => {
                flow.gap(flow.measures.space.group);
                flow.figure(figure)?;
            }
            // A break at the end adds no empty page.
            PrintPart::PageBreak => fresh = true,
        }
        flow.headed = 0.0;
    }
    Ok(Layout { pages: flow.pages })
}
