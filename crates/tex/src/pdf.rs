//! The commands that pdfTeX adds for its output: literal drawing commands, colours, objects, images,
//! links and places to jump to. Written after the manual of pdfTeX and by trying the program out.

use crate::arith::Scaled;
use crate::engine::{Machine, Mode};
use crate::held::Held;
use crate::host::Run;
use crate::node::{BoxNode, GlueKind, KernKind, Node, RUNNING, Rule, Whatsit};
use crate::param::at;
use crate::pdf_file::{Dict, read_dict};
use crate::prim::Prim;
use crate::random::Random;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// How a drawing command is put between the letters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Literal {
    /// Its origin is the place where it stands.
    Here,
    Page,
    Direct,
}

impl Literal {
    /// The word for it after `\pdfliteral`.
    pub fn word(self) -> &'static str {
        match self {
            Self::Here => "",
            Self::Page => " page",
            Self::Direct => " direct",
        }
    }
}

/// What `\pdfcolorstack` does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ColorStep {
    Set,
    Push,
    Pop,
    Current,
}

/// The name of a place to jump to.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum PlaceName {
    Number(i32),
    Name(String),
}

/// What happens when a link is chosen.
#[derive(Clone, Debug)]
pub(crate) enum Action {
    /// Text of a PDF file.
    User(String),
    Page(i32, String),
    Goto(Option<String>, PlaceName),
    Thread(PlaceName),
}

/// A whatsit of pdfTeX.
#[derive(Clone, Debug)]
pub(crate) enum PdfNode {
    Literal(Literal, String),
    Color(i32, ColorStep, String),
    Matrix(String),
    Save,
    Restore,
    SavePos,
    RefObject(i32),
    /// A box that is kept (`\pdfxform`) or an image, with its size.
    Form(i32, Rule),
    Image(i32, Rule),
    Annotation(Rule, String),
    StartLink(Rule, Option<String>, Action),
    EndLink,
    Place(PlaceName, String, Rule),
    /// What changes nothing here, as `\showbox` shows it.
    Other(String),
}

impl PdfNode {
    /// Its size, if it takes room.
    pub fn size(&self) -> Option<Rule> {
        match self {
            PdfNode::Form(_, r) | PdfNode::Image(_, r) => Some(*r),
            _ => None,
        }
    }
}

/// Something with a number of its own.
#[derive(Clone, Debug)]
pub(crate) enum Object {
    Reserved,
    Text {
        /// What stands in front of a stream.
        attributes: Option<String>,
        content: String,
    },
    Form {
        content: Rc<BoxNode>,
        resources: Rc<Dict>,
        /// What the document adds to its head.
        attributes: Rc<Dict>,
    },
    Image(Image),
}

impl Object {
    /// How many bytes it takes without a box, roughly.
    fn weight(&self) -> usize {
        100 + match self {
            Object::Text {
                attributes,
                content,
            } => content.len() + attributes.as_ref().map_or(0, String::len),
            Object::Reserved | Object::Form { .. } | Object::Image(_) => 0,
        }
    }
}

/// A picture file with the size it was asked for.
#[derive(Clone, Debug)]
pub(crate) struct Image {
    pub name: String,
    pub size: Rule,
    pub page: i32,
}

/// A stack of colours.
#[derive(Clone, Debug)]
pub(crate) struct ColorStack {
    /// Whether the colour is set anew on each page.
    pub page: bool,
    pub now: String,
    pub below: Vec<String>,
}

/// An entry of the table of contents beside the document.
#[derive(Clone, Debug)]
pub(crate) struct OutlineEntry {
    pub title: String,
    pub action: Action,
    /// How many entries belong below it.
    pub count: i32,
}

pub(crate) struct Pdf {
    /// The object with the number 1 is the first.
    pub objects: Vec<Object>,
    held: Held,
    last: [i32; 7],
    pub colors: Vec<ColorStack>,
    pub outline: Vec<OutlineEntry>,
    pub info: String,
    /// The place that `\pdfsavepos` kept.
    pub saved: (Scaled, Scaled),
    seed: i32,
    random: Random,
    /// The lines of `\pdfmapline` and the files of `\pdfmapfile`.
    pub maps: Vec<String>,
    /// The places of links that pages hold so far.
    pub places: HashSet<PlaceName>,
    /// The boxes that were drawn so far, by their numbers.
    pub drawn: HashSet<i32>,
    /// The place and the text of each group that `\pdfmatch` found last.
    pub matches: Vec<Option<(usize, String)>>,
    /// How large the pages are of the documents that were read as pictures.
    pages: HashMap<String, Vec<Option<(Scaled, Scaled)>>>,
}

const OBJECT: usize = 0;
const FORM: usize = 1;
const IMAGE: usize = 2;
const PAGES: usize = 3;
const ANNOTATION: usize = 4;
const LINK: usize = 5;
const RESULT: usize = 6;

impl Default for Pdf {
    fn default() -> Pdf {
        Pdf {
            objects: Vec::new(),
            held: Held::default(),
            pages: HashMap::new(),
            last: [0; 7],
            colors: vec![ColorStack {
                page: true,
                now: "0 g 0 G".to_string(),
                below: Vec::new(),
            }],
            outline: Vec::new(),
            info: String::new(),
            saved: (0, 0),
            seed: 1,
            random: Random::new(1),
            maps: Vec::new(),
            places: HashSet::new(),
            drawn: HashSet::new(),
            matches: Vec::new(),
        }
    }
}

impl Pdf {
    pub fn object(&self, n: i32) -> Option<&Object> {
        self.objects.get(usize::try_from(n).ok()?.checked_sub(1)?)
    }

    /// The numbers that `\pdflastobj` and its relatives give.
    pub fn number(&self, prim: Prim) -> Option<i32> {
        Some(match prim {
            Prim::PdfLastObj => self.last[OBJECT],
            Prim::PdfLastXForm => self.last[FORM],
            Prim::PdfLastXImage => self.last[IMAGE],
            Prim::PdfLastXImagePages => self.last[PAGES],
            Prim::PdfLastAnnot => self.last[ANNOTATION],
            Prim::PdfLastLink => self.last[LINK],
            Prim::PdfRetVal => self.last[RESULT],
            Prim::PdfLastXImageColorDepth | Prim::PdfElapsedTime => 0,
            Prim::PdfLastXPos => self.saved.0,
            Prim::PdfLastYPos => self.saved.1,
            Prim::PdfRandomSeed => self.seed,
            _ => return None,
        })
    }

    fn start_random(&mut self, seed: i32) {
        self.seed = seed.saturating_abs();
        self.random = Random::new(seed);
    }
}

impl PlaceName {
    fn text(&self) -> String {
        match self {
            PlaceName::Number(n) => format!("num{n}"),
            PlaceName::Name(name) => format!("name{{{name}}}"),
        }
    }
}

fn rule_text(r: &Rule) -> String {
    let size = |n: Scaled| {
        if n == RUNNING {
            "*".to_string()
        } else {
            crate::arith::scaled_text(n)
        }
    };
    format!("({}+{})x{}", size(r.height), size(r.depth), size(r.width))
}

const NO_SIZE: Rule = Rule {
    width: RUNNING,
    height: RUNNING,
    depth: RUNNING,
};

/// A whatsit as `\showbox` shows it.
pub(crate) fn node_text(node: &PdfNode, objects: &[Object]) -> String {
    match node {
        PdfNode::Literal(mode, text) => {
            format!("\\pdfliteral{}{{{text}}}", mode.word())
        }
        PdfNode::Color(n, step, text) => {
            let text = match step {
                ColorStep::Set => format!("set {{{text}}}"),
                ColorStep::Push => format!("push {{{text}}}"),
                ColorStep::Pop => "pop".to_string(),
                ColorStep::Current => "current".to_string(),
            };
            format!("\\pdfcolorstack {n} {text}")
        }
        PdfNode::Matrix(text) => format!("\\pdfsetmatrix{{{text}}}"),
        PdfNode::Save => "\\pdfsave".to_string(),
        PdfNode::Restore => "\\pdfrestore".to_string(),
        PdfNode::SavePos => "\\pdfsavepos".to_string(),
        PdfNode::RefObject(n) => {
            let at = usize::try_from(*n - 1).ok().and_then(|n| objects.get(n));
            let Some(Object::Text {
                attributes,
                content,
            }) = at
            else {
                return "\\pdfrefobj{\\CLOBBERED.}".to_string();
            };
            let stream = attributes.as_ref().map_or(String::new(), |a| {
                let own = if a.is_empty() {
                    String::new()
                } else {
                    format!(" attr{{{a}}}")
                };
                format!("{own} stream")
            });
            format!("\\pdfrefobj{stream}{{{content}}}")
        }
        PdfNode::Form(_, r) => format!("\\pdfrefxform{}", rule_text(r)),
        PdfNode::Image(_, r) => format!("\\pdfrefximage{}", rule_text(r)),
        PdfNode::Annotation(r, text) => format!("\\pdfannot{}{{{text}}}", rule_text(r)),
        PdfNode::StartLink(r, attributes, action) => {
            let attributes = attributes
                .as_ref()
                .map_or(String::new(), |a| format!(" attr{{{a}}}"));
            let action = match action {
                Action::User(text) => format!("user{{{text}}}"),
                Action::Page(n, text) => format!("page{n}{{{text}}}"),
                Action::Goto(None, place) => format!("goto {}", place.text()),
                Action::Goto(Some(file), place) => {
                    format!("goto file{{{file}}} {}", place.text())
                }
                Action::Thread(place) => format!("thread {}", place.text()),
            };
            format!("\\pdfstartlink{}{attributes} action {action}", rule_text(r))
        }
        PdfNode::EndLink => "\\pdfendlink".to_string(),
        PdfNode::Place(name, kind, r) => {
            let size = if kind == "fitr" {
                rule_text(r)
            } else {
                String::new()
            };
            format!("\\pdfdest {} {kind}{size}", name.text())
        }
        PdfNode::Other(text) => text.clone(),
    }
}

impl Machine<'_> {
    /// A text in braces with its macros replaced.
    pub fn scan_string(&mut self) -> Run<String> {
        let tokens = self.scan_text(true)?;
        Ok(self.list_text(&tokens))
    }

    fn string_after(&mut self, word: &str) -> Run<Option<String>> {
        if self.keyword(word)? {
            return self.scan_string().map(Some);
        }
        Ok(None)
    }

    /// The sizes after `width`, `height` and `depth`; what is not given stays open.
    fn scan_open_size(&mut self) -> Run<Rule> {
        self.scan_sizes(NO_SIZE)
    }

    fn scan_place_name(&mut self) -> Run<PlaceName> {
        if self.keyword("num")? {
            return self.scan_int().map(PlaceName::Number);
        }
        if let Some(name) = self.string_after("name")? {
            return Ok(PlaceName::Name(name));
        }
        self.error("pdfTeX error (ext1): identifier type missing")?;
        Ok(PlaceName::Number(0))
    }

    fn scan_action(&mut self) -> Run<Action> {
        if let Some(text) = self.string_after("user")? {
            return Ok(Action::User(text));
        }
        let thread = !self.keyword("goto")? && self.keyword("thread")?;
        let file = self.string_after("file")?;
        if self.keyword("page")? {
            let n = self.scan_int()?;
            return self.scan_string().map(|text| Action::Page(n, text));
        }
        if file.is_some() && !self.is_place_name()? {
            return Ok(Action::Goto(file, PlaceName::Number(0)));
        }
        let place = self.scan_place_name()?;
        if !self.keyword("newwindow")? {
            self.keyword("nonewwindow")?;
        }
        Ok(if thread {
            Action::Thread(place)
        } else {
            Action::Goto(file, place)
        })
    }

    fn is_place_name(&mut self) -> Run<bool> {
        self.next_not_space()?;
        let found = self
            .tok
            .as_sign()
            .is_some_and(|(_, c)| matches!(c, 'n' | 'N'));
        self.back_input()?;
        Ok(found)
    }

    fn new_object(&mut self, object: Object) -> Run<i32> {
        self.pdf.held.add(object.weight());
        self.pdf.objects.push(object);
        self.check_length(self.pdf.objects.len())?;
        Ok(i32::try_from(self.pdf.objects.len()).unwrap_or(i32::MAX))
    }

    fn append_pdf(&mut self, node: PdfNode) -> Run<()> {
        self.append(Node::Pdf(Box::new(node)))
    }

    fn append_other(&mut self, text: String) -> Run<()> {
        self.append_pdf(PdfNode::Other(text))
    }

    /// Carries out a command of pdfTeX. False if it is none.
    pub fn execute_pdf(&mut self, prim: Prim) -> Run<bool> {
        match prim {
            Prim::PdfLiteral => {
                let later = self.keyword("shipout")?;
                let mode = if self.keyword("direct")? {
                    Literal::Direct
                } else if self.keyword("page")? {
                    Literal::Page
                } else {
                    Literal::Here
                };
                if later {
                    let text = self.scan_text(false)?;
                    let what = Whatsit::Later(Some(mode), text);
                    self.append(Node::Whatsit(Box::new(what)))?;
                    return Ok(true);
                }
                let text = self.scan_string()?;
                self.append_pdf(PdfNode::Literal(mode, text))?;
            }
            Prim::PdfColorStack => self.color_step()?,
            Prim::PdfSetMatrix => {
                let text = self.scan_string()?;
                self.append_pdf(PdfNode::Matrix(text))?;
            }
            Prim::PdfSave => self.append_pdf(PdfNode::Save)?,
            Prim::PdfRestore => self.append_pdf(PdfNode::Restore)?,
            Prim::PdfSavePos => self.append_pdf(PdfNode::SavePos)?,
            Prim::PdfObj => self.make_object()?,
            Prim::PdfXForm => self.make_form()?,
            Prim::PdfXImage => self.make_image()?,
            Prim::PdfRefObj => {
                let n = self.scan_int()?;
                self.append_pdf(PdfNode::RefObject(n))?;
            }
            Prim::PdfRefXForm | Prim::PdfRefXImage => self.refer(prim)?,
            Prim::PdfAnnot => self.make_annotation()?,
            Prim::PdfStartLink => {
                let size = self.scan_open_size()?;
                let attributes = self.string_after("attr")?;
                let action = self.scan_action()?;
                self.pdf.last[LINK] = self.new_object(Object::Reserved)?;
                if self.cur.mode == Mode::Vertical {
                    self.error(
                        "pdfTeX error (ext1): \\pdfstartlink cannot be used in vertical mode",
                    )?;
                    return Ok(true);
                }
                self.append_pdf(PdfNode::StartLink(size, attributes, action))?;
            }
            Prim::PdfEndLink => self.append_pdf(PdfNode::EndLink)?,
            Prim::PdfDest => self.make_place()?,
            Prim::PdfOutline => {
                self.string_after("attr")?;
                let action = self.scan_action()?;
                let count = if self.keyword("count")? {
                    self.scan_int()?
                } else {
                    0
                };
                let title = self.scan_string()?;
                self.pdf.outline.push(OutlineEntry {
                    title,
                    action,
                    count,
                });
                self.check_length(self.pdf.outline.len())?;
            }
            _ => return self.execute_pdf_setting(prim),
        }
        Ok(true)
    }

    /// The commands that leave nothing in the text.
    fn execute_pdf_setting(&mut self, prim: Prim) -> Run<bool> {
        match prim {
            Prim::PdfInfo => {
                let text = self.scan_string()?;
                self.pdf.info.push_str(&text);
                self.pdf.info.push('\n');
                self.check_length(self.pdf.info.len())?;
            }
            Prim::PdfCatalog => {
                self.scan_string()?;
                if self.keyword("openaction")? {
                    self.scan_action()?;
                }
            }
            Prim::PdfNames | Prim::PdfTrailer | Prim::PdfTrailerId => {
                self.scan_string()?;
            }
            Prim::PdfFontAttr | Prim::PdfIncludeChars => {
                self.scan_font()?;
                self.scan_string()?;
            }
            Prim::PdfMapFile => {
                let name = self.scan_string()?;
                self.pdf.maps.push(format!("file {name}"));
                self.check_length(self.pdf.maps.len())?;
            }
            Prim::PdfMapLine => {
                let line = self.scan_string()?;
                self.pdf.maps.push(format!("line {line}"));
                self.check_length(self.pdf.maps.len())?;
            }
            Prim::PdfGlyphToUnicode => {
                self.scan_text(true)?;
                self.scan_text(true)?;
            }
            Prim::PdfNoBuiltinToUnicode => {
                self.scan_font()?;
            }
            Prim::PdfResetTimer => {}
            Prim::PdfSetRandomSeed => {
                let seed = self.scan_int()?;
                self.pdf.start_random(seed);
            }
            Prim::PdfSnapRefPoint
            | Prim::PdfInterwordSpaceOn
            | Prim::PdfInterwordSpaceOff
            | Prim::PdfFakeSpace
            | Prim::PdfRunningLinkOn
            | Prim::PdfRunningLinkOff
            | Prim::PdfEndThread => self.append_other(format!("\\{}", prim.name()))?,
            Prim::PdfSnapY => {
                let glue = self.scan_glue(false)?;
                let text = crate::scan::glue_text(glue, "");
                self.append_other(format!("\\pdfsnapy {text}"))?;
            }
            Prim::PdfSnapYComp => {
                let n = self.scan_int()?.clamp(0, 1000);
                self.append_other(format!("\\pdfsnapycomp {n}"))?;
            }
            Prim::PdfThread | Prim::PdfStartThread => {
                let size = self.scan_open_size()?;
                let attributes = self.string_after("attr")?;
                let attributes = attributes.map_or(String::new(), |a| format!("attr{{{a}}} "));
                let place = self.scan_place_name()?;
                self.append_other(format!(
                    "\\{}{} {attributes}{}",
                    prim.name(),
                    rule_text(&size),
                    place.text()
                ))?;
            }
            Prim::QuitVMode => {
                if self.cur.mode == Mode::Vertical {
                    self.begin_paragraph(true)?;
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn color_step(&mut self) -> Run<()> {
        let n = self.scan_int()?;
        let n = if usize::try_from(n).is_ok_and(|n| n < self.pdf.colors.len()) {
            n
        } else {
            self.error(&format!("Unknown color stack number {n}"))?;
            0
        };
        let step = if self.keyword("set")? {
            ColorStep::Set
        } else if self.keyword("push")? {
            ColorStep::Push
        } else if self.keyword("pop")? {
            ColorStep::Pop
        } else if self.keyword("current")? {
            ColorStep::Current
        } else {
            return self.error("Color stack action is missing");
        };
        let text = if matches!(step, ColorStep::Set | ColorStep::Push) {
            self.scan_string()?
        } else {
            String::new()
        };
        self.append_pdf(PdfNode::Color(n, step, text))
    }

    /// The number of a new stack of colours.
    pub fn new_color_stack(&mut self) -> Run<i32> {
        let page = self.keyword("page")?;
        if !self.keyword("direct")? {
            self.keyword("page")?;
        }
        let now = self.scan_string()?;
        self.pdf.colors.push(ColorStack {
            page,
            now,
            below: Vec::new(),
        });
        self.check_length(self.pdf.colors.len())?;
        Ok(i32::try_from(self.pdf.colors.len() - 1).unwrap_or(0))
    }

    fn make_object(&mut self) -> Run<()> {
        if self.keyword("reserveobjnum")? {
            self.optional_space()?;
            self.pdf.last[OBJECT] = self.new_object(Object::Reserved)?;
            return Ok(());
        }
        let place = if self.keyword("useobjnum")? {
            let n = self.scan_int()?;
            if !matches!(self.pdf.object(n), Some(Object::Reserved)) {
                self.error("pdfTeX error (ext1): invalid object number being ignored")?;
            }
            n
        } else {
            self.new_object(Object::Reserved)?
        };
        self.keyword("uncompressed")?;
        let mut attributes = None;
        if self.keyword("stream")? {
            attributes = Some(self.string_after("attr")?.unwrap_or_default());
        }
        let from_file = self.keyword("file")?;
        let mut content = self.scan_string()?;
        if from_file {
            let bytes = self.host.read(&content).unwrap_or_default();
            content = bytes.iter().map(|b| char::from(*b)).collect();
        }
        let index = usize::try_from(place).unwrap_or(0).wrapping_sub(1);
        if let Some(object @ Object::Reserved) = self.pdf.objects.get_mut(index) {
            *object = Object::Text {
                attributes,
                content,
            };
        }
        self.pdf.last[OBJECT] = place;
        Ok(())
    }

    fn make_form(&mut self) -> Run<()> {
        let attributes = self.string_after("attr")?.unwrap_or_default();
        let resources = self.string_after("resources")?.unwrap_or_default();
        let n = self.scan_register()?;
        let Some(content) = self.values.take_box(n) else {
            return self.error("pdfTeX error (ext1): \\pdfxform cannot be used with a void box");
        };
        self.pdf.last[FORM] = self.new_object(Object::Form {
            content,
            resources: Rc::new(read_dict(&resources)),
            attributes: Rc::new(read_dict(&attributes)),
        })?;
        Ok(())
    }

    fn make_image(&mut self) -> Run<()> {
        let size = self.scan_open_size()?;
        self.string_after("attr")?;
        let mut page = 1;
        if self.keyword("named")? {
            self.scan_string()?;
        } else if self.keyword("page")? {
            page = self.scan_int()?;
        }
        if self.keyword("colorspace")? {
            self.scan_int()?;
        }
        for name in ["mediabox", "cropbox", "bleedbox", "trimbox", "artbox"] {
            if self.keyword(name)? {
                break;
            }
        }
        let name = self.scan_string()?;
        let natural = self.picture_size(&name, page);
        let Some(natural) = natural else {
            self.error(&format!("pdfTeX error: cannot find image file {name}"))?;
            return Ok(());
        };
        let size = fitted(size, &natural);
        self.pdf.last[IMAGE] = self.new_object(Object::Image(Image { name, size, page }))?;
        self.pdf.last[PAGES] = natural.pages;
        Ok(())
    }

    /// How large a picture is by itself. A document is read once for all its pages, since some have
    /// thousands of them.
    fn picture_size(&mut self, name: &str, page: i32) -> Option<crate::image::Size> {
        if let Some(sizes) = self.pdf.pages.get(name) {
            return crate::image::page(sizes, page);
        }
        let content = self.read_file(name)?;
        if content.starts_with(b"%PDF") {
            let sizes = crate::pdf_file::page_sizes(&content);
            let size = crate::image::page(&sizes, page);
            self.pdf.pages.insert(name.to_string(), sizes);
            return size;
        }
        let resolution = self.values.int(crate::param::at::PDFIMAGERESOLUTION);
        crate::image::size(&content, resolution)
    }

    /// `\pdfrefxform` and `\pdfrefximage`
    fn refer(&mut self, prim: Prim) -> Run<()> {
        let n = self.scan_int()?;
        let node = match self.pdf.object(n) {
            Some(Object::Form { content, .. }) if prim == Prim::PdfRefXForm => PdfNode::Form(
                n,
                Rule {
                    width: content.width,
                    height: content.height,
                    depth: content.depth,
                },
            ),
            Some(Object::Image(image)) if prim == Prim::PdfRefXImage => {
                PdfNode::Image(n, image.size)
            }
            _ => {
                return self.error("pdfTeX error (ext1): cannot find referenced object");
            }
        };
        self.append_pdf(node)
    }

    fn make_annotation(&mut self) -> Run<()> {
        if self.keyword("reserveobjnum")? {
            self.optional_space()?;
            self.pdf.last[ANNOTATION] = self.new_object(Object::Reserved)?;
            return Ok(());
        }
        let n = if self.keyword("useobjnum")? {
            self.scan_int()?
        } else {
            self.new_object(Object::Reserved)?
        };
        let size = self.scan_open_size()?;
        let text = self.scan_string()?;
        self.pdf.last[ANNOTATION] = n;
        self.append_pdf(PdfNode::Annotation(size, text))
    }

    /// Says that a place is there already; the new one counts for nothing.
    pub fn place_again(&mut self, name: &PlaceName) -> Run<()> {
        let name = match name {
            PlaceName::Number(n) => format!("num{n}"),
            PlaceName::Name(n) => format!("name{{{n}}}"),
        };
        self.log_line(&format!(
            "pdfTeX warning (ext4): destination with the same identifier ({name}) has been already \
             used, duplicate ignored\n"
        ))
    }

    fn make_place(&mut self) -> Run<()> {
        let name = self.scan_place_name()?;
        let mut size = NO_SIZE;
        let mut kind = "xyz".to_string();
        if self.keyword("xyz")? {
            if self.keyword("zoom")? {
                kind = format!("xyz zoom{}", self.scan_int()?);
            }
        } else if self.keyword("fitr")? {
            size = self.scan_open_size()?;
            kind = "fitr".to_string();
        } else {
            // The longer names come first.
            let mut found = None;
            for name in ["fitbh", "fitbv", "fitb", "fith", "fitv", "fit"] {
                if self.keyword(name)? {
                    found = Some(name);
                    break;
                }
            }
            match found {
                Some(name) => kind = name.to_string(),
                None => self.error("pdfTeX error (ext1): destination type missing")?,
            }
        }
        self.optional_space()?;
        if self.pdf.places.contains(&name) {
            return self.place_again(&name);
        }
        self.append_pdf(PdfNode::Place(name, kind, size))
    }

    /// How far the first or the last letter of a line goes into the margin.
    pub fn margin_kern(&self, b: &BoxNode, left: bool) -> Option<Scaled> {
        let skip = if left { at::LEFTSKIP } else { at::RIGHTSKIP };
        let is_other = |n: &&Node| match n {
            Node::Glue(_, GlueKind::Param(i)) if *i == skip => false,
            Node::Kern(_, KernKind::Margin(_)) => true,
            _ => !crate::microtype::is_nothing(n),
        };
        let edge = if left {
            b.list.iter().find(is_other)
        } else {
            b.list.iter().rfind(is_other)
        };
        match edge {
            Some(Node::Kern(size, KernKind::Margin(l))) if *l == left => Some(*size),
            _ => None,
        }
    }

    /// `\pdfuniformdeviate`, from 0 to `n` without `n`.
    pub fn uniform_deviate(&mut self, n: i32) -> i32 {
        self.pdf.random.uniform(n)
    }

    /// `\pdfnormaldeviate`: around 0, where 65536 is the usual distance.
    pub fn normal_deviate(&mut self) -> i32 {
        self.pdf.random.normal()
    }
}

/// The size of a picture: what is not given follows from its own size.
fn fitted(wanted: Rule, natural: &crate::image::Size) -> Rule {
    let (width, height) = (natural.width, natural.height);
    let part = |x: Scaled, (n, d): (i64, i64)| {
        let (n, d) = (i128::from(x) * i128::from(n), i128::from(d.max(1)));
        let value = (2 * n + d).div_euclid(2 * d);
        i32::try_from(value).unwrap_or(crate::arith::MAX_DIMEN)
    };
    let (wide, high) = natural.shape;
    let is_open = |x: Scaled| x == RUNNING;
    let depth = if is_open(wanted.depth) {
        0
    } else {
        wanted.depth
    };
    match (is_open(wanted.width), is_open(wanted.height)) {
        (false, false) => Rule { depth, ..wanted },
        (false, true) => Rule {
            width: wanted.width,
            height: part(wanted.width, (high, wide))
                .saturating_sub(depth)
                .max(0),
            depth,
        },
        (true, false) => Rule {
            width: part(wanted.height.saturating_add(depth), (wide, high)),
            height: wanted.height,
            depth,
        },
        (true, true) => Rule {
            // With a depth, pdfTeX takes the width from the height.
            width: if is_open(wanted.depth) {
                width
            } else {
                part(height, (wide, high))
            },
            height: height.saturating_sub(depth).max(0),
            depth,
        },
    }
}

/// The text of a string in a PDF file, with what means something else there marked.
pub(crate) fn escape_string(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '(' | ')' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            '!'..='~' => out.push(c),
            _ if u32::from(c) < 256 => out.push_str(&format!("\\{:03o}", u32::from(c))),
            _ => out.push(c),
        }
    }
    out
}

pub(crate) fn escape_name(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '#' | '%' | '(' | ')' | '/' | '<' | '>' | '[' | ']' | '{' | '}' => {
                out.push_str(&format!("#{:02X}", u32::from(c)));
            }
            '!'..='~' => out.push(c),
            '\0' => {}
            _ => {
                let mut bytes = [0; 4];
                let bytes: &[u8] = match u8::try_from(u32::from(c)) {
                    Ok(b) => {
                        bytes[0] = b;
                        &bytes[..1]
                    }
                    Err(_) => c.encode_utf8(&mut bytes).as_bytes(),
                };
                for b in bytes {
                    out.push_str(&format!("#{b:02X}"));
                }
            }
        }
    }
    out
}

/// The bytes of a text: each sign below 256 is one, as in pdfTeX.
pub(crate) fn bytes_of(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    for c in text.chars() {
        match u8::try_from(u32::from(c)) {
            Ok(b) => out.push(b),
            Err(_) => out.extend(c.encode_utf8(&mut [0; 4]).as_bytes()),
        }
    }
    out
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(2 * bytes.len());
    for b in bytes {
        // Writing to a string cannot fail.
        let _ = write!(out, "{b:02X}");
    }
    out
}

pub(crate) fn from_hex(text: &str) -> String {
    let digits: Vec<u32> = text.chars().filter_map(|c| c.to_digit(16)).collect();
    digits
        .chunks(2)
        .filter_map(|d| char::from_u32(d[0] * 16 + d.get(1).copied().unwrap_or(0)))
        .collect()
}

/// The MD5 sum after RFC 1321. Documents use it to tell files apart, not to keep secrets.
pub(crate) fn md5(content: &[u8]) -> [u8; 16] {
    const SHIFTS: [[u32; 4]; 4] = [
        [7, 12, 17, 22],
        [5, 9, 14, 20],
        [4, 11, 16, 23],
        [6, 10, 15, 21],
    ];
    let mut data = content.to_vec();
    data.push(0x80);
    while data.len() % 64 != 56 {
        data.push(0);
    }
    data.extend((content.len() as u64).wrapping_mul(8).to_le_bytes());
    let mut state = [0x6745_2301_u32, 0xEFCD_AB89, 0x98BA_DCFE, 0x1032_5476];
    for block in data.as_chunks::<64>().0 {
        let words: Vec<u32> = block
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .collect();
        let [mut a, mut b, mut c, mut d] = state;
        for i in 0..64_usize {
            let (f, at) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let angle = f64::from(u32::try_from(i).unwrap_or(0) + 1).sin().abs();
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "the constant is below 2 to the power of 32 and positive"
            )]
            let constant = (angle * 4_294_967_296.0) as u32;
            let sum = f
                .wrapping_add(a)
                .wrapping_add(constant)
                .wrapping_add(words[at]);
            (a, d, c) = (d, c, b);
            b = b.wrapping_add(sum.rotate_left(SHIFTS[i / 16][i % 4]));
        }
        for (s, x) in state.iter_mut().zip([a, b, c, d]) {
            *s = s.wrapping_add(x);
        }
    }
    let mut out = [0; 16];
    for (i, s) in state.iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(&s.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_are_those_of_the_standard() {
        assert_eq!(hex(&md5(b"abc")), "900150983CD24FB0D6963F7D28E17F72");
        assert_eq!(hex(&md5(b"")), "D41D8CD98F00B204E9800998ECF8427E");
    }

    #[test]
    fn signs_are_marked() {
        assert_eq!(escape_string("a(b)\\ c"), "a\\(b\\)\\\\\\040c");
        assert_eq!(escape_name("a b/#("), "a#20b#2F#23#28");
        assert_eq!(from_hex("616263"), "abc");
    }
}
