//! Pages one below the other, without their pictures (`page-view`).

use std::ops::Range;

use crate::model::base::ModelError;

/// The most pages of one document.
const PAGES: usize = 20_000;
/// The most named parts of one document.
const PARTS: usize = 5_000;
/// The most matches of one search.
const MATCHES: usize = 10_000;
/// The longest side of a page, in points: 200 inches, the most that a PDF allows by default.
const SIDE: f32 = 14_400.0;

/// The size of a page at 100 percent, in points, and its own name.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PageSize {
    /// The width.
    pub width: f32,
    /// The height.
    pub height: f32,
    /// What the document calls the page, such as "iv", where that is not its number.
    pub label: Option<String>,
}

impl PageSize {
    /// A page of this size.
    pub fn new(width: f32, height: f32) -> PageSize {
        PageSize {
            width,
            height,
            label: None,
        }
    }

    /// What the document calls the page.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> PageSize {
        self.label = Some(label.into());
        self
    }
}

/// A named part of a document: a chapter, a sheet or a section of slides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PagePart {
    /// Its name.
    pub name: String,
    /// The place of its first page, from 0.
    pub first: usize,
}

/// How large the pages show.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
pub enum PageZoom {
    /// The widest page fills the width.
    #[default]
    Width,
    /// The current page shows whole.
    Page,
    /// This share of the size at 100 percent, where 1 is 100 percent.
    Share(f32),
}

/// Where a search found something: a page and a place on it in shares of its width and height,
/// as left, top, width and height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageMatch {
    /// The place of the page, from 0.
    pub page: usize,
    /// The place on it.
    pub area: [f32; 4],
}

/// The least and the greatest share that a document shows at.
pub(crate) const SHARES: [f32; 2] = [0.1, 8.0];

/// The pages of a document in their order, with their sizes and parts.
#[derive(Clone, Debug, PartialEq)]
pub struct PageDocument {
    pages: Vec<PageSize>,
    /// The top of each page at 100 percent without gaps, and the end of the last one. A long
    /// document exceeds what 32 bits tell apart.
    tops: Vec<f64>,
    widest: f32,
    parts: Vec<PagePart>,
}

impl PageDocument {
    /// A document with these pages.
    ///
    /// # Errors
    ///
    /// No page, more than 20,000 pages, or a side that is not between 1 and 14,400 points.
    pub fn new(pages: Vec<PageSize>) -> Result<PageDocument, ModelError> {
        if pages.is_empty() {
            return Err(ModelError::InvalidDomain);
        }
        if pages.len() > PAGES {
            return Err(ModelError::LimitExceeded { limit: "pages" });
        }
        let mut tops = Vec::with_capacity(pages.len() + 1);
        let (mut top, mut widest) = (0.0, 0.0_f32);
        for (index, page) in pages.iter().enumerate() {
            if !page.width.is_finite() || !page.height.is_finite() {
                return Err(ModelError::NonFinite { index });
            }
            let side = 1.0..=SIDE;
            if !side.contains(&page.width) || !side.contains(&page.height) {
                return Err(ModelError::LimitExceeded { limit: "page_side" });
            }
            tops.push(top);
            top += f64::from(page.height);
            widest = widest.max(page.width);
        }
        tops.push(top);
        Ok(PageDocument {
            pages,
            tops,
            widest,
            parts: Vec::new(),
        })
    }

    /// The same document with named parts in their order.
    ///
    /// # Errors
    ///
    /// More than 5,000 parts, a part before the one ahead of it, or one after the last page.
    pub fn with_parts(mut self, parts: Vec<PagePart>) -> Result<PageDocument, ModelError> {
        if parts.len() > PARTS {
            return Err(ModelError::LimitExceeded {
                limit: "page_parts",
            });
        }
        let mut least = 0;
        for (index, part) in parts.iter().enumerate() {
            if part.first < least || part.first >= self.pages.len() {
                return Err(ModelError::OutOfOrder { index });
            }
            least = part.first;
        }
        self.parts = parts;
        Ok(self)
    }

    /// The pages.
    pub fn pages(&self) -> &[PageSize] {
        &self.pages
    }

    /// The named parts.
    pub fn parts(&self) -> &[PagePart] {
        &self.parts
    }

    /// The part that a page is in: the last one that begins at it or before it.
    pub fn part_of(&self, page: usize) -> Option<usize> {
        self.parts
            .partition_point(|part| part.first <= page)
            .checked_sub(1)
    }

    /// What the document calls a page: its own name or its number from 1.
    pub fn label_of(&self, page: usize) -> String {
        let own = self.pages.get(page).and_then(|p| p.label.clone());
        own.unwrap_or_else(|| (page + 1).to_string())
    }

    /// The page that the user means: by its own name, or else by its number from 1.
    pub fn find(&self, words: &str) -> Option<usize> {
        let words = words.trim();
        let named = |page: &PageSize| page.label.as_deref() == Some(words);
        self.pages.iter().position(named).or_else(|| {
            let number: usize = words.parse().ok()?;
            number.checked_sub(1).filter(|at| *at < self.pages.len())
        })
    }

    /// The share at which the pages show in a room of `width` and `height`.
    pub fn share(&self, zoom: PageZoom, page: usize, [width, height]: [f32; 2]) -> f32 {
        let of_width = width / self.widest;
        let share = match zoom {
            PageZoom::Width => of_width,
            PageZoom::Page => match self.pages.get(page) {
                Some(page) => (width / page.width).min(height / page.height),
                None => of_width,
            },
            PageZoom::Share(share) => share,
        };
        let [least, most] = SHARES;
        if share.is_finite() {
            share.clamp(least, most)
        } else {
            1.0
        }
    }

    /// The distance of a page from the top at `share`, with `gap` before each page.
    pub fn top(&self, page: usize, share: f32, gap: f32) -> f64 {
        let page = page.min(self.pages.len());
        let top = self.tops.get(page).copied().unwrap_or(0.0);
        top * f64::from(share) + page as f64 * f64::from(gap)
    }

    /// The page at a distance from the top.
    pub fn at(&self, y: f64, share: f32, gap: f32) -> usize {
        let (mut low, mut high) = (0, self.pages.len() - 1);
        while low < high {
            let middle = (low + high).div_ceil(2);
            if self.top(middle, share, gap) <= y {
                low = middle;
            } else {
                high = middle - 1;
            }
        }
        low
    }

    /// The pages that a window of `height` at `y` shows.
    pub fn visible(&self, y: f64, height: f32, share: f32, gap: f32) -> Range<usize> {
        let first = self.at(y, share, gap);
        first..self.at(y + f64::from(height), share, gap) + 1
    }

    /// The matches in the order of the pages, without those that lie on no page.
    ///
    /// # Errors
    ///
    /// More than 10,000 matches, or a place that is not finite.
    pub fn matches(&self, mut matches: Vec<PageMatch>) -> Result<Vec<PageMatch>, ModelError> {
        if matches.len() > MATCHES {
            return Err(ModelError::LimitExceeded {
                limit: "page_matches",
            });
        }
        let lost = |m: &PageMatch| m.area.iter().any(|side| !side.is_finite());
        if let Some(index) = matches.iter().position(lost) {
            return Err(ModelError::NonFinite { index });
        }
        matches.retain(|m| m.page < self.pages.len());
        for found in &mut matches {
            let [x, y, w, h] = found.area;
            let (x, y) = (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0));
            found.area = [x, y, w.clamp(0.0, 1.0 - x), h.clamp(0.0, 1.0 - y)];
        }
        matches.sort_by_key(|m| m.page);
        Ok(matches)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn document() -> PageDocument {
        let pages = vec![
            PageSize::new(600.0, 800.0).label("i"),
            PageSize::new(600.0, 800.0),
            PageSize::new(1200.0, 400.0),
        ];
        let parts = [("Preface", 0), ("Plans", 2)].map(|(name, first)| PagePart {
            name: name.into(),
            first,
        });
        PageDocument::new(pages)
            .unwrap()
            .with_parts(parts.into())
            .unwrap()
    }

    #[test]
    fn pgv001_a_place_leads_to_its_page_and_back() {
        let document = document();
        assert_eq!(document.top(2, 0.5, 10.0), 820.0);
        assert_eq!(document.at(819.0, 0.5, 10.0), 1);
        assert_eq!(document.at(820.0, 0.5, 10.0), 2);
        assert_eq!(document.at(1e9, 0.5, 10.0), 2);
        assert_eq!(document.at(-5.0, 0.5, 10.0), 0);
        assert_eq!(document.visible(300.0, 200.0, 0.5, 10.0), 0..2);
    }

    #[test]
    fn pgv002_a_page_is_found_by_its_name_or_number() {
        let document = document();
        assert_eq!(document.find(" i "), Some(0));
        assert_eq!(document.find("3"), Some(2));
        for wrong in ["", "0", "4", "-1", "ii"] {
            assert_eq!(document.find(wrong), None, "{wrong}");
        }
        assert_eq!(document.part_of(1), Some(0));
        assert_eq!(document.part_of(2), Some(1));
        assert_eq!(document.label_of(1), "2");
    }

    #[test]
    fn pgv003_the_pages_fit_the_room() {
        let document = document();
        let room = [600.0, 400.0];
        assert_eq!(document.share(PageZoom::Width, 0, room), 0.5);
        assert_eq!(document.share(PageZoom::Page, 0, room), 0.5);
        assert_eq!(document.share(PageZoom::Page, 2, room), 0.5);
        assert_eq!(document.share(PageZoom::Share(99.0), 0, room), 8.0);
        assert_eq!(document.share(PageZoom::Share(f32::NAN), 0, room), 1.0);
        assert_eq!(document.share(PageZoom::Width, 0, [0.0, 0.0]), 0.1);
    }

    #[test]
    fn pgv010_a_document_of_a_stranger_is_checked() {
        let code = |pages| PageDocument::new(pages).unwrap_err().code();
        assert_eq!(code(vec![]), "invalid_domain");
        assert_eq!(code(vec![PageSize::new(f32::NAN, 1.0)]), "non_finite");
        assert_eq!(code(vec![PageSize::new(0.0, 1.0)]), "limit_exceeded");
        assert_eq!(code(vec![PageSize::new(1.0, 1e9)]), "limit_exceeded");
        let many = vec![PageSize::new(1.0, 1.0); PAGES + 1];
        assert_eq!(code(many), "limit_exceeded");
        let part = |first| PagePart {
            name: String::new(),
            first,
        };
        let wrong = document().with_parts(vec![part(1), part(0)]);
        assert_eq!(wrong.unwrap_err().code(), "out_of_order");
        assert!(document().with_parts(vec![part(3)]).is_err());
    }

    #[test]
    fn pgv011_matches_stay_on_their_pages() {
        let found = |page, area| PageMatch { page, area };
        let matches = document()
            .matches(vec![
                found(2, [0.9, 0.5, 0.5, 0.1]),
                found(7, [0.0; 4]),
                found(0, [-1.0, 0.0, 0.2, 0.1]),
            ])
            .unwrap();
        assert_eq!(matches.len(), 2);
        assert_eq!(matches[0].page, 0);
        assert!(matches[1].area[2] <= 0.1 + f32::EPSILON);
        let lost = document().matches(vec![found(0, [f32::NAN; 4])]);
        assert_eq!(lost.unwrap_err().code(), "non_finite");
    }
}
