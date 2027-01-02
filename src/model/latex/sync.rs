//! Which line of the source made which place on a page (SyncTeX).

use std::collections::HashMap;

use super::{LATEX_PLACES, LATEX_SYNC, plain};
use crate::model::base::ModelError;

/// Places on a page.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PagePlace {
    /// The page, from 0.
    pub page: usize,
    /// Left, top, width and height in shares of the page.
    pub areas: Vec<[f32; 4]>,
}

/// A line of a source file.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SourceLine {
    /// The file, as the SyncTeX file names it.
    pub file: String,
    /// The line, from 1.
    pub line: usize,
}

/// A box with a line of text, in TeX's units: its left and right edge, its top and its bottom.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Line {
    page: u32,
    sides: [i32; 4],
    of: Origin,
}

/// The file by its position, and the line in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Origin {
    file: u32,
    line: u32,
}

/// A place in a box where a line of the source is known.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Point {
    of: Origin,
    x: i32,
    row: u32,
}

/// The links between the lines of a source and the places on the pages, which TeX writes with
/// `-synctex=-1` or, packed with gzip, with `-synctex=1`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PageSync {
    files: Vec<String>,
    rows: Vec<Line>,
    /// In the order of the rows.
    points: Vec<Point>,
    /// How many points of a page one unit is, and where the page begins.
    scale: f64,
    start: [f64; 2],
}

/// Units of TeX in a point of a page.
const UNITS: f64 = 65_781.76;

/// The numbers of a record such as `12,34:567,=:1,2,3`. `=` is the `v` of the record before.
fn numbers(text: &str, before: i32) -> Option<([i32; 7], usize)> {
    let mut out = [0; 7];
    let mut parts = text.split(':');
    let (from, at) = (parts.next()?, parts.next()?);
    let mut from = from.split(',');
    out[0] = from.next()?.trim().parse().ok()?;
    out[1] = from.next()?.trim().parse().ok()?;
    let mut count = 2;
    let mut add = |text: &str| -> Option<()> {
        *out.get_mut(count)? = match text.trim() {
            "=" if count == 3 => before,
            number => number.parse().ok()?,
        };
        count += 1;
        Some(())
    };
    for part in at.split(',') {
        add(part)?;
    }
    for part in parts.next().into_iter().flat_map(|sizes| sizes.split(',')) {
        add(part)?;
    }
    Some((out, count))
}

/// Everything after the head of the file.
#[derive(Default)]
struct Reading {
    rows: Vec<Line>,
    points: Vec<Point>,
    /// The boxes that are open: the position of a line of text, or nothing for another box.
    open: Vec<Option<u32>>,
    page: Option<u32>,
    last: i32,
    /// How deep within a form, whose places are not on a page.
    form: usize,
}

impl Reading {
    fn is_full(&self) -> bool {
        self.rows.len() + self.points.len() >= LATEX_PLACES || self.open.len() >= LATEX_PLACES
    }

    fn row(&mut self, n: [i32; 7]) -> Option<u32> {
        let [file, line, x, y, w, h, d] = n;
        let of = Origin {
            file: u32::try_from(file).ok()?,
            line: u32::try_from(line).ok()?,
        };
        let right = x.saturating_add(w);
        let sides = [
            x.min(right),
            x.max(right),
            y.saturating_sub(h.max(0)),
            y.saturating_add(d.max(0)),
        ];
        self.rows.push(Line {
            page: self.page?,
            sides,
            of,
        });
        u32::try_from(self.rows.len() - 1).ok()
    }

    fn record(&mut self, line: &str) {
        let Some(sign) = line.chars().next() else {
            return;
        };
        let rest = &line[sign.len_utf8()..];
        match sign {
            '<' => self.form += 1,
            '>' => self.form = self.form.saturating_sub(1),
            _ if self.form > 0 => {}
            '{' => {
                self.page = rest
                    .trim()
                    .parse::<u32>()
                    .ok()
                    .and_then(|n| n.checked_sub(1));
                self.open.clear();
            }
            '}' => self.page = None,
            ']' | ')' => {
                self.open.pop();
            }
            _ if self.page.is_none() => {}
            '[' => {
                if let Some((n, _)) = numbers(rest, self.last) {
                    self.last = n[3];
                }
                self.open.push(None);
            }
            '(' => {
                let found = numbers(rest, self.last);
                let row = found.and_then(|(n, _)| {
                    self.last = n[3];
                    self.row(n)
                });
                self.open.push(row);
            }
            'v' | 'h' | 'x' | 'k' | 'g' | '$' | 'r' | 'f' => {
                let Some((n, _)) = numbers(rest, self.last) else {
                    return;
                };
                self.last = n[3];
                let row = self.open.iter().rev().find_map(|row| *row);
                let of = (u32::try_from(n[0]).ok(), u32::try_from(n[1]).ok());
                if let (Some(row), (Some(file), Some(line))) = (row, of) {
                    self.points.push(Point {
                        of: Origin { file, line },
                        x: n[2],
                        row,
                    });
                }
            }
            _ => {}
        }
    }
}

impl PageSync {
    /// Reads a SyncTeX file that is not packed any more.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] above [`LATEX_SYNC`] or [`LATEX_PLACES`], and
    /// [`ModelError::InvalidDomain`] for another kind of file. Single lines that cannot be read are
    /// left out.
    pub fn parse(text: &str) -> Result<PageSync, ModelError> {
        if text.len() > LATEX_SYNC {
            return Err(ModelError::LimitExceeded {
                limit: "latex_sync",
            });
        }
        if !text.starts_with("SyncTeX Version:") {
            return Err(ModelError::InvalidDomain);
        }
        let mut files: HashMap<u32, usize> = HashMap::new();
        let (mut unit, mut large) = (1.0, 1_000.0);
        let (mut names, mut start) = (Vec::new(), [0.0; 2]);
        let mut reading = Reading::default();
        let mut inside = false;
        for line in text.lines() {
            let head = line.split_once(':');
            if let Some(("Input", rest)) = head {
                let input = rest.split_once(':');
                if let Some((tag, name)) = input.and_then(|(t, n)| Some((t.parse().ok()?, n))) {
                    files.insert(tag, names.len());
                    let name: String = plain(name).chars().take(4_096).collect();
                    // A name such as `/home/ada/./letter.tex`.
                    names.push(name.replace("/./", "/"));
                }
                continue;
            }
            if inside {
                if line.starts_with("Postamble:") {
                    inside = false;
                } else if reading.is_full() {
                    return Err(ModelError::LimitExceeded {
                        limit: "latex_places",
                    });
                } else {
                    reading.record(line);
                }
                continue;
            }
            let number = |text: &str| text.trim().parse::<f64>().ok().filter(|n| n.is_finite());
            match head {
                Some(("Content", _)) => inside = true,
                Some(("Unit", n)) => unit = number(n).filter(|n| *n > 0.0).unwrap_or(1.0),
                Some(("Magnification", n)) => {
                    large = number(n).filter(|n| *n > 0.0).unwrap_or(1_000.0);
                }
                Some(("X Offset", n)) => start[0] = number(n).unwrap_or(0.0),
                Some(("Y Offset", n)) => start[1] = number(n).unwrap_or(0.0),
                _ => {}
            }
        }
        // The files by their position instead of their number.
        let known = |of: &mut Origin| match files.get(&of.file) {
            Some(at) => {
                of.file = u32::try_from(*at).unwrap_or(u32::MAX);
            }
            None => of.file = u32::MAX,
        };
        reading.rows.iter_mut().for_each(|row| known(&mut row.of));
        reading.points.iter_mut().for_each(|p| known(&mut p.of));
        let scale = unit * large / 1_000.0 / UNITS;
        Ok(PageSync {
            files: names,
            rows: reading.rows,
            points: reading.points,
            scale,
            start: start.map(|from| from * unit / UNITS),
        })
    }

    /// The files of the source.
    pub fn files(&self) -> &[String] {
        &self.files
    }

    /// The files that a name can mean: the same path, or one that ends with it.
    fn named(&self, file: &str) -> Vec<u32> {
        let file = plain(file).replace('\\', "/");
        let ends = |own: &str, with: &str| {
            let rest = own.strip_suffix(with);
            rest.is_some_and(|rest| rest.is_empty() || rest.ends_with('/'))
        };
        let same = |own: &&String| {
            let own = own.replace('\\', "/");
            ends(&own, &file) || ends(&file, &own)
        };
        let all = self.files.iter().enumerate().filter(|(_, own)| same(own));
        all.filter_map(|(at, _)| u32::try_from(at).ok()).collect()
    }

    /// Where a line of the source is on the pages, whose sizes are in points of 1/72 inch: the first page
    /// with it, and the lines of text there. A line that made nothing, such as a comment, gives the place
    /// of the next one that did, and after all of those that of the last one. `None` for another file, or
    /// where `sizes` has no size for that page.
    pub fn place(&self, file: &str, line: usize, sizes: &[[f32; 2]]) -> Option<PagePlace> {
        let (files, line) = (self.named(file), u32::try_from(line).ok()?);
        let own = |of: Origin| files.contains(&of.file).then_some(of.line);
        let points = self.points.iter().map(|point| (point.of, point.row));
        let rows = self.rows.iter().zip(0..).map(|(row, at)| (row.of, at));
        // How far a line is away; any later one is better than an earlier one.
        let far = |own: u32| match own.checked_sub(line) {
            Some(after) => (false, after),
            None => (true, line - own),
        };
        // All that is as near as the nearest one.
        fn nearest(all: impl Iterator<Item = ((bool, u32), u32)> + Clone) -> Option<Vec<u32>> {
            let least = all.clone().map(|(far, _)| far).min()?;
            let all = all.filter(|(far, _)| *far == least);
            Some(all.map(|(_, row)| row).collect())
        }
        let inner = points.filter_map(|(of, row)| Some((far(own(of)?), row)));
        let outer = rows.filter_map(|(of, row)| Some((far(own(of)?), row)));
        let found = nearest(inner).or_else(|| nearest(outer))?;
        let page = found.iter().map(|at| self.rows[*at as usize].page).min()?;
        let mut areas: Vec<[f32; 4]> = Vec::new();
        for at in found {
            let row = self.rows[at as usize];
            let area =
                (row.page == page).then(|| self.share(row.sides, *sizes.get(page as usize)?));
            if let Some(area) = area.flatten().filter(|area| !areas.contains(area)) {
                areas.push(area);
            }
            if areas.len() == 100 {
                break;
            }
        }
        (!areas.is_empty()).then_some(PagePlace {
            page: page as usize,
            areas,
        })
    }

    fn share(&self, sides: [i32; 4], [wide, high]: [f32; 2]) -> Option<[f32; 4]> {
        let on = |v: i32, axis: usize| f64::from(v) * self.scale + self.start[axis];
        let [left, right, top, bottom] = sides;
        let (left, right) = (on(left, 0), on(right, 0));
        let (top, bottom) = (on(top, 1), on(bottom, 1));
        let (wide, high) = (f64::from(wide), f64::from(high));
        if wide <= 0.0 || high <= 0.0 {
            return None;
        }
        let cut = |v: f64| v.clamp(0.0, 1.0);
        let (x0, x1) = (cut(left / wide), cut(right / wide));
        let (y0, y1) = (cut(top / high), cut(bottom / high));
        let area = [x0, y0, x1 - x0, y1 - y0].map(|v| v as f32);
        (area[2] > 0.0 && area[3] > 0.0).then_some(area)
    }

    /// The line of the source that made a place of a page, in shares of the page. Beside all text it is
    /// that of the nearest line of text.
    pub fn source(&self, page: usize, at: [f32; 2], size: [f32; 2]) -> Option<SourceLine> {
        let page = u32::try_from(page).ok()?;
        let unit = |axis: usize| {
            let there = f64::from(at[axis]) * f64::from(size[axis]) - self.start[axis];
            there / self.scale
        };
        let (x, y) = (unit(0), unit(1));
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        let out = |v: f64, low: i32, high: i32| {
            let (low, high) = (f64::from(low), f64::from(high));
            (low - v).max(v - high).max(0.0)
        };
        let rows = self
            .rows
            .iter()
            .enumerate()
            .filter(|(_, row)| row.page == page);
        let rows = rows.filter(|(_, row)| (row.of.file as usize) < self.files.len());
        let near = rows.map(|(n, row)| {
            let [left, right, top, bottom] = row.sides;
            // Another line is farther than another place in the same line.
            let far = out(x, left, right) + 4.0 * out(y, top, bottom);
            let wide = f64::from(right) - f64::from(left);
            let size = wide * (f64::from(bottom) - f64::from(top));
            (far, size, n, row)
        });
        let (_, _, n, row) = near.min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)))?;
        let own = self.points.iter().filter(|point| point.row as usize == n);
        let own = own.filter(|point| (point.of.file as usize) < self.files.len());
        // A place in a line belongs to what begins before it.
        let best = own.min_by(|a, b| {
            let far = |point: &Point| {
                let far = x - f64::from(point.x);
                if far < 0.0 { -far * 4.0 } else { far }
            };
            far(a).total_cmp(&far(b))
        });
        let of = best.map_or(row.of, |point| point.of);
        Some(SourceLine {
            file: self.files.get(of.file as usize)?.clone(),
            line: of.line as usize,
        })
    }
}
