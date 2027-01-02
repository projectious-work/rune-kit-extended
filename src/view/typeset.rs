//! Module `view.typeset`: pages that the TeX engine of this project set (`latex-engine`).

use std::rc::Rc;
use std::sync::Arc;

use rune::{Color, El, Pixels, Tx, el};
use rune_kit::Kit;

use crate::model::typeset::Sheet;
use crate::model::typeset::engine::drawing::Target;
use crate::view::render::{sheet_drawing, sheet_words};

type OnLink = Rc<dyn Fn(El, Target) -> El>;
type ReadPicture = Rc<dyn Fn(&Arc<[u8]>) -> Option<Pixels>>;

/// A finished page at any size. Its letters are outlines of the fonts that the document names, so
/// they stay sharp. The user can select and copy its text.
///
/// ```
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::model::typeset::{Sheet, engine};
/// # use rune_kit_extended::view::typeset::SheetView;
/// struct NoFiles;
/// impl engine::Host for NoFiles {
///     fn read(&mut self, _: &str) -> Option<Vec<u8>> {
///         None
///     }
///     fn write(&mut self, _: &str, _: &[u8]) {}
/// }
/// let source = br"\catcode`\{=1 \catcode`\}=2 \pdfoutput=1 \shipout\hbox{\vrule width 9pt height 9pt}\end";
/// let outcome = engine::run(&mut NoFiles, &engine::Job::new(source));
/// let sheets = Sheet::all(&outcome.drawing);
/// let _page = SheetView::new(&sheets[0]).scale(1.5).build("page", &Kit::neutral(false));
/// ```
#[must_use = "build gives the element"]
#[derive(Clone)]
pub struct SheetView {
    sheet: Sheet,
    scale: f32,
    label: Option<String>,
    read: Option<ReadPicture>,
    on_link: Option<OnLink>,
}

impl SheetView {
    /// The page in its own size, where 72 points are an inch.
    pub fn new(sheet: &Sheet) -> SheetView {
        SheetView {
            sheet: sheet.clone(),
            scale: 1.0,
            label: None,
            read: None,
            on_link: None,
        }
    }

    /// How much larger than its own size it shows.
    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = if scale.is_nan() {
            1.0
        } else {
            scale.clamp(0.01, 100.0)
        };
        self
    }

    /// What assistive technology calls it.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Reads a picture file of the document, PNG or JPEG. Without this its place stays empty. It is
    /// asked at each drawing, so a host keeps what it has read.
    pub fn pictures(mut self, read: impl Fn(&Arc<[u8]>) -> Option<Pixels> + 'static) -> Self {
        self.read = Some(Rc::new(read));
        self
    }

    /// What a press on a link does.
    pub fn on_link<S: 'static>(mut self, f: impl Fn(&mut S, &Target, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_link = Some(Rc::new(move |place, target| {
            let f = Rc::clone(&f);
            place.on_press(move |s: &mut S, tx: &mut Tx| f(s, &target, tx))
        }));
        self
    }

    /// The element, as large as the page at its scale.
    pub fn build(self, key: impl Into<String>, kit: &Kit) -> El {
        let key = key.into();
        let scale = self.scale;
        #[expect(clippy::cast_possible_truncation, reason = "sizes on a screen")]
        let to = |v: f64| v as f32 * scale;
        let none = |_: &Arc<[u8]>| None;
        let read: &dyn Fn(&Arc<[u8]>) -> Option<Pixels> = match &self.read {
            Some(read) => &**read,
            None => &none,
        };
        let mut page = el()
            .key(key.clone())
            .role("document")
            .size(to(self.sheet.width()), to(self.sheet.height()))
            .fill(Color::WHITE)
            .clip_soft(0.0)
            .children(sheet_drawing(&self.sheet, scale, read))
            .children(sheet_words(&self.sheet, scale, kit));
        if let Some(label) = self.label {
            page = page.label(label);
        }
        let Some(on_link) = self.on_link else {
            return page;
        };
        let links = self.sheet.links().iter().enumerate().map(|(i, link)| {
            let [l, t, r, b] = link.area;
            let place = el()
                .key(format!("{key}/link/{i}"))
                .role("link")
                .label(name(&link.target))
                .absolute(to(l), to(t))
                .size(to(r - l), to(b - t));
            on_link(place, link.target.clone())
        });
        page.children(links.collect::<Vec<_>>())
    }
}

/// What a voice says for a link.
fn name(target: &Target) -> String {
    match target {
        Target::Page(page) => page.to_string(),
        Target::Place(name) | Target::Address(name) | Target::Other(name) => name.clone(),
    }
}
