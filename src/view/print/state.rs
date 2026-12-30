//! What the host keeps of a print.

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use rune::TextStyle;
use rune_kit::Kit;

use super::document::PrintDocument;
use super::layout::{Face, Layout, layout, style};
use crate::model::base::{Applied, ModelError};
use crate::model::export::{PageSetup, Picture};
use crate::view::export::{PictureEvent, PictureState};
use crate::view::patterns::Fold;

/// What happened in a [`PrintView`](super::PrintView).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum PrintEvent {
    /// The user chose other paper; the pages follow already.
    SetupChanged(PageSetup),
    /// Printing began.
    Started {
        /// How many pages will come.
        pages: usize,
    },
    /// The picture of the next page.
    Page {
        /// Its number, counted from 1.
        number: usize,
        /// How many there are.
        pages: usize,
        /// What stands on it.
        picture: Picture,
        /// Width and height of the paper in millimetres, as `PdfWriter::add` takes them.
        millimetres: [f32; 2],
    },
    /// All pages came.
    Finished,
    /// Printing stopped before its end.
    Cancelled,
    /// Rune could not draw this page, and printing stopped.
    Failed {
        /// Its number, counted from 1.
        number: usize,
    },
}

/// What the pages were laid out for: the styles of the texts stand for the whole `Kit`.
type Key = [TextStyle; 3];

/// The last pages with what they were laid out for.
type Laid = (Key, Result<Rc<Layout>, ModelError>);

/// The document, its paper, the page that is shown and the print that is running. The host keeps
/// it.
#[derive(Clone)]
pub struct PrintState {
    pub(super) key: String,
    pub(super) document: Rc<PrintDocument>,
    setup: PageSetup,
    /// The page that is shown, counted from 0.
    page: usize,
    pub(super) picture: PictureState,
    /// The page that is being drawn, counted from 0.
    printing: Option<usize>,
    sharp: f32,
    /// The width of the room of the preview, as far as it is known.
    pub(super) room: f32,
    laid: RefCell<Option<Laid>>,
    /// The buttons of a narrow view.
    pub(super) tools: Fold,
}

impl fmt::Debug for PrintState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PrintState")
            .field("document", &self.document)
            .field("setup", &self.setup)
            .field("page", &self.page)
            .field("printing", &self.printing)
            .finish_non_exhaustive()
    }
}

impl PrintState {
    /// The state of a preview under the element key `key`.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] for a document with more than 10,000 parts, 100,000 cells of
    /// tables, 10,000 tasks or two million bytes of text.
    pub fn new(key: impl Into<String>, document: PrintDocument) -> Result<PrintState, ModelError> {
        document.check()?;
        let key = key.into();
        Ok(PrintState {
            picture: PictureState::new(format!("{key}/picture")),
            key,
            document: Rc::new(document),
            setup: PageSetup::default(),
            page: 0,
            printing: None,
            sharp: 3.0,
            room: 0.0,
            laid: RefCell::new(None),
            tools: Fold::default(),
        })
    }

    /// Shows another document from its first page. A print that is running stops; its host gets
    /// no event for that.
    ///
    /// # Errors
    ///
    /// As [`PrintState::new`]; then nothing changes.
    pub fn set_document(&mut self, document: PrintDocument) -> Result<(), ModelError> {
        document.check()?;
        self.document = Rc::new(document);
        self.page = 0;
        self.reset();
        Ok(())
    }

    /// The document.
    pub fn document(&self) -> &PrintDocument {
        &self.document
    }

    /// The paper.
    pub fn setup(&self) -> PageSetup {
        self.setup
    }

    /// Takes other paper. A print that is running stops, as with [`PrintState::set_document`].
    pub fn set_setup(&mut self, setup: PageSetup) {
        if self.setup != setup {
            self.setup = setup;
            self.reset();
        }
    }

    fn reset(&mut self) {
        self.stop();
        *self.laid.borrow_mut() = None;
    }

    /// How sharp the printed pages are, in dots per inch: 288 unless set, at least 72 and at most
    /// 600. Large paper is less sharp, so that a page keeps below 50 million dots.
    pub fn set_dots_per_inch(&mut self, dots: f32) {
        if dots.is_finite() {
            self.sharp = dots.clamp(72.0, 600.0) / 96.0;
        }
    }

    /// How many pages there are, once the view was drawn.
    pub fn pages(&self) -> Option<usize> {
        let laid = self.laid.borrow();
        let (_, layout) = laid.as_ref()?;
        layout.as_ref().ok().map(|l| l.pages.len())
    }

    /// The page that is shown, counted from 1.
    pub fn page(&self) -> usize {
        self.shown() + 1
    }

    /// Shows a page, counted from 1; one after the last shows the last.
    pub fn show(&mut self, page: usize) {
        self.page = page.saturating_sub(1);
        self.page = self.shown();
    }

    pub(super) fn shown(&self) -> usize {
        let last = self.pages().map_or(usize::MAX, |n| n.saturating_sub(1));
        self.page.min(last)
    }

    /// The number of the page that is being drawn, counted from 1, while a print is running.
    pub fn printing(&self) -> Option<usize> {
        self.printing.map(|at| at + 1)
    }

    pub(super) fn drawn(&self) -> Option<usize> {
        self.printing
    }

    /// Begins to draw all pages; the view reports them one by one. Nothing happens while a print
    /// is running and before the view was drawn. Gives the event that says so.
    pub fn print(&mut self) -> Option<PrintEvent> {
        if self.printing.is_some() {
            return None;
        }
        let pages = self.pages()?;
        self.ask(0).then_some(PrintEvent::Started { pages })
    }

    /// Stops a running print.
    pub fn cancel(&mut self) -> Applied {
        if self.stop() {
            Applied::Accepted
        } else {
            Applied::Stale
        }
    }

    fn stop(&mut self) -> bool {
        let _ = self.picture.cancel();
        self.printing.take().is_some()
    }

    fn ask(&mut self, page: usize) -> bool {
        let size = self.setup.points();
        // A little below the limit of a picture.
        let most = (49_000_000.0 / (size[0] * size[1])).sqrt();
        let asked = self.picture.request_still(size, self.sharp.min(most));
        self.printing = asked.is_ok().then_some(page);
        self.printing.is_some()
    }

    /// Takes the picture of a page and asks for the next one.
    pub(super) fn drew(&mut self, event: PictureEvent) -> Vec<PrintEvent> {
        let (Some(at), Some(pages)) = (self.printing, self.pages()) else {
            return Vec::new();
        };
        let number = at + 1;
        let PictureEvent::Ready { picture, .. } = event else {
            self.printing = None;
            return vec![PrintEvent::Failed { number }];
        };
        let mut out = vec![PrintEvent::Page {
            number,
            pages,
            picture,
            millimetres: self.setup.millimetres(),
        }];
        if number >= pages {
            self.printing = None;
            out.push(PrintEvent::Finished);
        } else if !self.ask(number) {
            out.push(PrintEvent::Failed { number: number + 1 });
        }
        out
    }

    /// The pages with the fonts of `kit`, laid out again only when something changed.
    pub(super) fn layout(&self, kit: &Kit) -> Result<Rc<Layout>, ModelError> {
        let key = [Face::Body, Face::Small, Face::Heading(1)].map(|face| style(kit, face));
        let mut laid = self.laid.borrow_mut();
        if let Some((for_key, layout)) = laid.as_ref()
            && *for_key == key
        {
            return layout.clone();
        }
        let made = layout(&self.document, &self.setup, kit).map(Rc::new);
        *laid = Some((key, made.clone()));
        made
    }
}
