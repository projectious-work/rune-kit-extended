//! The pages `json-tree`, `images`, `image-editing` and `page-view`. The gallery is the host: it
//! draws the pictures and the pages of a made-up offer from the vector files in `assets`, as an
//! application does with a library for PDF, and makes the edited image.

use std::cell::LazyCell;
use std::ops::Range;

use rune::{El, Pixels, SvgRasterOptions, col, svg_rgba_with_options};
use rune_kit_extended::model::base::{Loadable, ModelError, RequestId};
use rune_kit_extended::model::viewers::{
    ImageEdits, JsonDocument, JsonLimits, PageDocument, PageMatch, PagePart, PageSize, RasterImage,
};
use rune_kit_extended::rune_kit::{Callout, Kit, SegmentedControl};
use rune_kit_extended::view::viewers::{
    Carousel, CarouselState, CompareState, ImageCompare, ImageEditor, ImageEditorEvent,
    ImageEditorState, JsonTreeState, JsonTreeView, MediaItem, PageContent, PageView, PageViewEvent,
    PageViewState,
};

use super::patterns::{button, words};
use super::written::{self, COLUMN_ROWS, EDIT, Kind, Written};
use super::{Gallery, layout, space};

const BEFORE: &[u8] = include_bytes!("assets/house-before.svg");
const AFTER: &[u8] = include_bytes!("assets/house-after.svg");
const HALL: &[u8] = include_bytes!("assets/house-hall.svg");
const GARDEN: &[u8] = include_bytes!("assets/house-garden.svg");
/// The pages of the offer, and the size and the words of each with their places in points.
const PAGES: [&[u8]; 4] = [
    include_bytes!("assets/offer-1.svgz"),
    include_bytes!("assets/offer-2.svgz"),
    include_bytes!("assets/offer-3.svgz"),
    include_bytes!("assets/offer-4.svgz"),
];
const WORDS: &str = include_str!("assets/offer.txt");
const ORDER: &str = include_str!("assets/order.json");

/// The longer side of the pictures, and the most pixels of the longer side of a page.
const PICTURE: u32 = 960;
const PAGE: f32 = 4_096.0;

/// The width of the choice at the top of a page: three names have room on a phone.
const CHOICE: f32 = 320.0;

/// The names of the data that the page `json-tree` can show.
const DATA: [(&str, &str); 3] = [
    ("order", "An order"),
    ("log", "Long list"),
    ("broken", "Broken text"),
];
/// The place of the text that is broken on purpose.
const BROKEN: usize = 2;
/// The names of the documents of the page `page-view`.
const DOCUMENTS: [(&str, &str); 2] = [("pdf", "Offer.pdf"), ("office", "Offer.docx")];

fn drawn(svg: &[u8], side: u32) -> Option<(u32, u32, Vec<u8>)> {
    svg_rgba_with_options(svg, &SvgRasterOptions::new(side)).ok()
}

/// A picture with its words, or the reason why it is missing.
fn item(id: &str, alt: &str, svg: &[u8]) -> MediaItem {
    let item = MediaItem::new(id, alt);
    match drawn(svg, PICTURE) {
        Some((w, h, rgba)) => item.image(Pixels::from_rgba(w, h, rgba)),
        None => item.failed("The picture cannot be drawn."),
    }
}

/// The pictures of the house. They are drawn when the first page needs them.
struct Pictures {
    tour: Vec<MediaItem>,
    small: Vec<(&'static str, Pixels)>,
}

impl Pictures {
    fn new() -> Pictures {
        let tour = vec![
            item("after", "A white house with a red roof and flowers", AFTER)
                .caption("The front after the repair"),
            item("hall", "A hall with a blue door and a lamp", HALL)
                .caption("The hall, with the old floor"),
            item("garden", "A garden with a fence and an apple tree", GARDEN)
                .caption("The garden behind the house"),
            MediaItem::new("cellar", "The cellar").failed("The file is damaged."),
        ];
        let files = [
            ("before", BEFORE),
            ("after", AFTER),
            ("hall", HALL),
            ("garden", GARDEN),
        ];
        let small = files.into_iter().filter_map(|(id, svg)| {
            let (w, h, rgba) = drawn(svg, 320)?;
            Some((id, Pixels::from_rgba(w, h, rgba)))
        });
        Pictures {
            tour,
            small: small.collect(),
        }
    }
}

/// The two pictures of the comparison.
fn fronts() -> [MediaItem; 2] {
    [
        item(
            "front-before",
            "The front with cracks and a gray wall",
            BEFORE,
        )
        .caption("May"),
        item(
            "front-after",
            "The front with a white wall and flowers",
            AFTER,
        )
        .caption("July"),
    ]
}

/// The photo of the page `image-editing`.
struct Photo {
    original: RasterImage,
    /// What the user saved, for the size in the status line.
    saved: Option<(u32, u32)>,
    editor: ImageEditorState,
}

impl Photo {
    fn new() -> Photo {
        let drawn = drawn(BEFORE, PICTURE);
        let photo = drawn.and_then(|(w, h, rgba)| RasterImage::new(w, h, rgba).ok());
        // One white pixel stands for a picture that cannot be drawn.
        let white = || RasterImage::new(1, 1, vec![255; 4]);
        let photo = photo.map_or_else(white, Ok);
        let original = photo.unwrap_or_else(|_| unreachable!());
        Photo {
            editor: ImageEditorState::new(&original),
            original,
            saved: None,
        }
    }

    fn event(&mut self, event: ImageEditorEvent) {
        match event {
            ImageEditorEvent::Saved(edits) => {
                let image = edits.apply(&self.original);
                self.saved = Some(image.size());
                // The user goes on with the new image.
                self.editor = ImageEditorState::new(&image);
                self.original = image;
            }
            ImageEditorEvent::Cancelled => {
                self.editor = ImageEditorState::with_edits(&self.original, ImageEdits::default());
            }
            _ => {}
        }
    }

    fn said(&self) -> String {
        match self.saved {
            Some((w, h)) => format!("Saved a new image of {w} × {h} pixels"),
            None => "Nothing saved yet".into(),
        }
    }
}

/// A word of the offer: its page, its place in points and its text.
struct Word {
    page: usize,
    area: [f32; 4],
    text: &'static str,
}

/// The sizes of the pages and the words from a text such as `assets/offer.txt`.
fn offer(text: &'static str) -> (Vec<PageSize>, Vec<Word>) {
    let (mut sizes, mut words) = (Vec::new(), Vec::new());
    for line in text.lines() {
        let mut parts = line.splitn(5, ' ');
        let mut number = || parts.next().and_then(|n| n.parse::<f32>().ok());
        match (number(), number(), number(), number()) {
            (Some(x), Some(y), Some(w), Some(h)) => words.push(Word {
                page: sizes.len().saturating_sub(1),
                area: [x, y, w, h],
                text: parts.next().unwrap_or(""),
            }),
            // The first word of such a line is `page`.
            (None, Some(w), Some(h), None) => sizes.push(PageSize::new(w, h)),
            _ => {}
        }
    }
    (sizes, words)
}

/// The text of a page, a line for each of its lines, and where each word is in shares of the page.
type Read = (String, Vec<(Range<usize>, [f32; 4])>);

fn read(words: &[Word], page: usize, size: &PageSize) -> Read {
    let (mut text, mut places) = (String::new(), Vec::new());
    let mut last = f32::MIN;
    for word in words.iter().filter(|w| w.page == page) {
        let [x, y, w, h] = word.area;
        let bottom = y + h;
        if !text.is_empty() {
            text.push(if (bottom - last).abs() > 6.0 {
                '\n'
            } else {
                ' '
            });
        }
        let from = text.len();
        text.push_str(word.text);
        let (wide, high) = (size.width, size.height);
        places.push((from..text.len(), [x / wide, y / high, w / wide, h / high]));
        last = bottom;
    }
    (text, places)
}

/// A page on white paper, with its text and the places of its words.
fn sheet(svg: &[u8], size: &PageSize, (text, places): Read, scale: f32) -> Loadable<PageContent> {
    let side = (size.width.max(size.height) * scale).ceil().min(PAGE);
    let Some((w, h, mut rgba)) = drawn(svg, side as u32) else {
        return Loadable::Failed("The page cannot be drawn.".into());
    };
    // The files hold no paper.
    for pixel in rgba.as_chunks_mut::<4>().0 {
        let alpha = u16::from(pixel[3]);
        for part in &mut pixel[..3] {
            let mixed = (u16::from(*part) * alpha + 255 * (255 - alpha)) / 255;
            *part = u8::try_from(mixed).unwrap_or(255);
        }
        pixel[3] = 255;
    }
    let picture = Pixels::from_rgba(w, h, rgba);
    Loadable::Ready(PageContent::new(picture, text).with_words(places))
}

/// One page of a document, whose words stand in `words` as in `assets/offer.txt`.
pub(super) struct Leaf {
    svg: &'static [u8],
    size: PageSize,
    words: Vec<Word>,
}

impl Leaf {
    pub(super) fn new(svg: &'static [u8], words: &'static str) -> Option<Leaf> {
        let (sizes, words) = offer(words);
        let size = sizes.into_iter().next()?;
        Some(Leaf { svg, size, words })
    }

    /// The third page of the offer, with its prices.
    pub(super) fn prices() -> Option<Leaf> {
        let (sizes, mut words) = offer(WORDS);
        words.retain(|word| word.page == 2);
        for word in &mut words {
            word.page = 0;
        }
        let size = sizes.into_iter().nth(2)?;
        let svg = PAGES[2];
        Some(Leaf { svg, size, words })
    }

    /// The state of a page view with only this page.
    pub(super) fn open(&self) -> Option<PageViewState> {
        let document = PageDocument::new(vec![self.size.clone()]).ok()?;
        Some(PageViewState::new(document))
    }

    /// Its text, with a line for each of its lines.
    pub(super) fn text(&self) -> String {
        read(&self.words, 0, &self.size).0
    }

    /// Its width and height in points.
    pub(super) fn size(&self) -> [f32; 2] {
        [self.size.width, self.size.height]
    }

    /// Draws it for the page view that asked.
    pub(super) fn answer(&self, state: &mut PageViewState, event: PageViewEvent) {
        if let PageViewEvent::PagesNeeded {
            request,
            pages,
            scale,
        } = event
        {
            for page in pages {
                let read = read(&self.words, page, &self.size);
                let content = sheet(self.svg, &self.size, read, scale);
                let _ = state.set_page(request, page, content);
            }
        }
    }
}

/// The offer of a made-up roofer, once as a PDF and once as a converted office document.
struct Offer {
    words: Vec<Word>,
    office: bool,
    state: PageViewState,
}

fn opened(sizes: Vec<PageSize>) -> Result<PageViewState, ModelError> {
    let parts = [
        ("Letter", 0),
        ("Drawing", 1),
        ("Prices", 2),
        ("Promises", 3),
    ];
    let parts = parts.map(|(name, first)| PagePart {
        name: name.into(),
        first,
    });
    PageDocument::new(sizes)?
        .with_parts(parts.into())
        .map(PageViewState::new)
}

impl Offer {
    fn new(office: bool) -> Offer {
        let (sizes, words) = offer(WORDS);
        Offer {
            words,
            office,
            // The file is part of the gallery, and a test reads it.
            state: opened(sizes).unwrap_or_else(|_| unreachable!()),
        }
    }

    fn content(&self, page: usize, scale: f32) -> Loadable<PageContent> {
        let size = &self.state.document().pages()[page];
        match PAGES.get(page) {
            Some(svg) => sheet(svg, size, read(&self.words, page, size), scale),
            None => Loadable::Failed("The page cannot be drawn.".into()),
        }
    }

    fn search(&mut self, request: RequestId, text: &str) {
        let text = text.to_lowercase();
        let pages = self.state.document().pages();
        let found = self
            .words
            .iter()
            .filter(|w| w.text.to_lowercase().contains(&text));
        let matches = found.map(|word| {
            let (size, [x, y, w, h]) = (&pages[word.page], word.area);
            PageMatch {
                page: word.page,
                area: [
                    x / size.width,
                    y / size.height,
                    w / size.width,
                    h / size.height,
                ],
            }
        });
        let matches = matches.collect();
        let _ = self.state.set_matches(request, matches);
    }

    fn event(&mut self, event: PageViewEvent) {
        match event {
            PageViewEvent::PagesNeeded {
                request,
                pages,
                scale,
            } => {
                for page in pages {
                    let content = self.content(page, scale);
                    let _ = self.state.set_page(request, page, content);
                }
            }
            PageViewEvent::Search { request, text } => self.search(request, &text),
            _ => {}
        }
    }
}

static JSON: Kind<JsonTreeState> = Kind {
    label: "Data in JSON",
    read: |text| {
        let read = JsonDocument::parse(text.to_owned(), &JsonLimits::default());
        let mut tree = match read {
            Ok(document) => JsonTreeState::new(document),
            Err(error) => return Err(error.mistake(text, &str::to_owned)),
        };
        tree.tree_mut().open_levels(2);
        Ok(tree)
    },
    suggest: |text, caret| JsonDocument::suggest(text, caret, &str::to_owned),
    hints: |_| JsonDocument::hints(&str::to_owned),
};

/// Data of the page `json-tree`.
struct Data {
    /// The text beside the tree; the long list has none.
    text: Option<Written<JsonTreeState>>,
    /// The last text that was JSON.
    tree: Option<JsonTreeState>,
}

impl Data {
    fn new(shown: usize) -> Data {
        let text = match shown {
            0 => Written::new(&JSON, ORDER).with_help(),
            1 => {
                return Data {
                    text: None,
                    tree: JsonDocument::parse(list(), &JsonLimits::default())
                        .ok()
                        .map(JsonTreeState::new),
                };
            }
            // The end is missing on purpose, as after a broken connection.
            _ => Written::new(&JSON, ORDER.chars().take(300).collect::<String>()),
        };
        let mut data = Data {
            text: Some(text),
            // What was there before the connection broke.
            tree: (shown == BROKEN).then(|| (JSON.read)(ORDER).ok()).flatten(),
        };
        data.draw();
        data
    }

    fn draw(&mut self) {
        if let Some(tree) = self.text.as_mut().and_then(Written::read) {
            self.tree = Some(tree);
        }
    }
}

/// 20,000 entries.
fn list() -> String {
    let entry = |i: u32| {
        let level = ["info", "info", "warning", "info", "error"][i as usize % 5];
        format!(
            "{{\"id\": {i}, \"level\": \"{level}\", \"seconds\": {}}}",
            i % 97
        )
    };
    let entries: Vec<String> = (1..=20_000).map(entry).collect();
    format!("[{}]", entries.join(",\n"))
}

/// The state of the four pages.
pub struct Viewers {
    pictures: LazyCell<Pictures>,
    fronts: LazyCell<[MediaItem; 2]>,
    shown: CarouselState,
    divider: CompareState,
    photo: LazyCell<Photo>,
    offer: Offer,
    /// What the page `json-tree` can show. Each is made when it is shown first.
    data: [LazyCell<Data>; 3],
    shown_data: usize,
}

impl Viewers {
    pub fn new() -> Viewers {
        Viewers {
            pictures: LazyCell::new(Pictures::new),
            fronts: LazyCell::new(fronts),
            shown: CarouselState::default(),
            divider: CompareState::default(),
            photo: LazyCell::new(Photo::new),
            offer: Offer::new(false),
            data: [
                LazyCell::new(|| Data::new(0)),
                LazyCell::new(|| Data::new(1)),
                LazyCell::new(|| Data::new(2)),
            ],
            shown_data: 0,
        }
    }

    /// The small picture of a file of the page `file-manager`.
    pub fn picture(&self, file: &str) -> Option<&Pixels> {
        let found = self.pictures.small.iter().find(|(id, _)| *id == file);
        found.map(|(_, picture)| picture)
    }
}

/// A choice between the named things of a page.
pub(super) fn choice(
    k: &Kit,
    key: &'static str,
    label: &str,
    names: &[(&str, &str)],
    chosen: usize,
    pick: fn(&mut Gallery, usize),
) -> El {
    let titles: Vec<&str> = names.iter().map(|(_, title)| *title).collect();
    let mut control = SegmentedControl::new(&titles, Some(chosen))
        .label(label)
        .key(key)
        .width(Some(CHOICE));
    for (i, (id, _)) in names.iter().enumerate() {
        control = control.segment_key(i, format!("{key}/{id}"));
    }
    control
        .on_pick(move |s: &mut Gallery, i, _| pick(s, i))
        .build(k)
}

fn data(s: &Gallery) -> &Data {
    &s.viewers.data[s.viewers.shown_data]
}

fn data_mut(s: &mut Gallery) -> &mut Data {
    let shown = s.viewers.shown_data;
    &mut s.viewers.data[shown]
}

/// The page `json-tree`.
pub fn json_page(state: &Gallery, k: &Kit) -> El {
    let (data, shown) = (self::data(state), state.viewers.shown_data);
    let choice = choice(k, "json-data", "Data", &DATA, shown, |s, i| {
        s.viewers.shown_data = i.min(DATA.len() - 1);
    });
    // The accessors run only while there is a tree.
    let main = match &data.tree {
        Some(_) => JsonTreeView::new(
            "json",
            DATA[shown].1,
            |s: &Gallery| {
                let tree = self::data(s).tree.as_ref();
                tree.unwrap_or_else(|| unreachable!())
            },
            |s: &mut Gallery| {
                let tree = data_mut(s).tree.as_mut();
                tree.unwrap_or_else(|| unreachable!())
            },
        )
        .build_in(state, k, &mut state.layers.borrow_mut()),
        None => col(),
    };
    let broken = |text: &Written<_>| shown == BROKEN && text.draft.mistake().is_some();
    let main = if data.text.as_ref().is_some_and(broken) {
        let why = Callout::warning()
            .title("This text is broken on purpose")
            .description(
                "It stops in the middle, as after a lost connection. The tree keeps the data from \
                 before. Complete the text, and the tree follows it again.",
            )
            .build(k);
        let gap = space::of(k).group;
        col()
            .grow(1.0)
            .min_w(0.0)
            .min_h(0.0)
            .self_stretch()
            .gap(gap)
            .children([why, main])
    } else {
        main
    };
    let side = data.text.as_ref().map(|text| {
        let editor = written::editor(
            state,
            k,
            (&format!("json-{}", DATA[shown].0), COLUMN_ROWS),
            text,
            |g| data_mut(g).text.as_mut(),
            |g| data_mut(g).draw(),
        );
        written::column(k, "json/side", [editor])
    });
    layout::work_with(k, EDIT, Some(layout::controls(k, [choice])), main, side)
}

/// The example `carousel`.
pub fn carousel(state: &Gallery, k: &Kit) -> El {
    let lead = "Pictures of a made-up house. The last file is damaged on purpose.";
    let carousel = Carousel::new(
        "carousel",
        "The house",
        |s: &Gallery| &s.viewers.shown,
        |s: &mut Gallery| &mut s.viewers.shown,
        |s: &Gallery| &s.viewers.pictures.tour,
    );
    section(k, lead, carousel.build(state, k))
}

/// The example `compare`.
pub fn compare(state: &Gallery, k: &Kit) -> El {
    let lead =
        "The front before and after the repair. Drag the line, or move it with the arrow keys.";
    let [before, after] = (*state.viewers.fronts).clone();
    let compare = ImageCompare::new(
        "compare",
        before,
        after,
        |s: &Gallery| &s.viewers.divider,
        |s: &mut Gallery| &mut s.viewers.divider,
    );
    section(k, lead, compare.build(state, k))
}

fn section(k: &Kit, lead: &str, body: El) -> El {
    col()
        .w_full()
        .gap(space::of(k).group)
        .child(words(k, lead))
        .child(body)
}

/// The page `image-editing`.
pub fn editor_page(state: &Gallery, k: &Kit) -> El {
    let photo = &state.viewers.photo;
    let items = [
        button(k, "photo-original", "Start over", |s| {
            s.viewers.photo = LazyCell::new(Photo::new);
        }),
        layout::status(k, "photo/said", &photo.said()),
    ];
    let editor = ImageEditor::new(
        "photo",
        "The front in May",
        |s: &Gallery| &s.viewers.photo.editor,
        |s: &mut Gallery| &mut s.viewers.photo.editor,
    )
    .on_event(|s, event, _| s.viewers.photo.event(event));
    let main = editor.build_in(state, k, &mut state.layers.borrow_mut());
    layout::work(
        k,
        Some(layout::controls(k, items)),
        layout::panel(k, main),
        None,
    )
}

/// The page `page-view`.
pub fn offer_page(state: &Gallery, k: &Kit) -> El {
    let offer = &state.viewers.offer;
    let chosen = usize::from(offer.office);
    let choice = choice(k, "offer-file", "File", &DOCUMENTS, chosen, |s, i| {
        s.viewers.offer = Offer::new(i == 1);
    });
    let view = PageView::new(
        "offer",
        DOCUMENTS[chosen].1,
        |s: &Gallery| &s.viewers.offer.state,
        |s: &mut Gallery| &mut s.viewers.offer.state,
    )
    .on_event(|s, event, _| s.viewers.offer.event(event))
    .searches();
    let view = if offer.office {
        view.notice(
            "Converted by the application. Lines may break in other places than in the original.",
        )
    } else {
        view
    };
    let main = view.build_in(state, k, &mut state.layers.borrow_mut());
    layout::work(k, Some(layout::controls(k, [choice])), main, None)
}
