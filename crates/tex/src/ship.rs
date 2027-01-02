//! Gives out finished pages: puts every letter, line and drawing at its place.

use crate::arith::{MAX_DIMEN, Scaled};
use crate::drawing::{Border, Entry, Picture, Target, Transform};
use crate::engine::Machine;
use crate::held::Held;
use crate::host::Run;
use crate::node::{BoxNode, GlueKind, LeaderKind, Node, RUNNING, Rule, Sign, Whatsit};
use crate::param::at;
use crate::pdf::{Action, ColorStep, Literal, Object, PdfNode, PlaceName};
use crate::pdf_file::{Dict, Reader, Value, read_dict};
use crate::script::{Script, Step, points, size};
use std::collections::HashMap;
use std::rc::Rc;

/// A link that was begun and not ended.
struct OpenLink {
    size: Rule,
    target: Target,
    border: Option<Border>,
    /// How deep the box lies in which it was begun.
    level: u32,
    left: i64,
}

/// A page, or a box that is kept for later, while it is filled.
struct Sheet {
    steps: Vec<Step>,
    /// The height from which places are counted upwards.
    height: i64,
    /// The place to which drawings refer, `y` upwards.
    origin: (i64, i64),
    /// Where the next thing goes, `y` downwards.
    h: i64,
    v: i64,
    saved: Vec<(i64, i64)>,
    link: Option<OpenLink>,
    /// Nothing is written while it is filled.
    quiet: bool,
    level: u32,
}

/// How deep boxes that are kept for later may use each other.
const NESTED: u32 = 200;

impl Sheet {
    /// A place from the origin of the drawings, in points.
    fn place_from_origin(&self, h: i64, v: i64) -> [f64; 2] {
        [
            points(h - self.origin.0),
            points(self.height - v - self.origin.1),
        ]
    }

    /// Moves the system of the drawings to where the next thing goes.
    fn move_origin(&mut self) {
        let [x, y] = self.place_from_origin(self.h, self.v);
        self.steps.push(Step::Change(Transform::moved(x, y)));
        self.origin = (self.h, self.height - self.v);
    }
}

fn place_text(name: &PlaceName) -> String {
    match name {
        PlaceName::Number(n) => format!("#{n}"),
        PlaceName::Name(n) => n.clone(),
    }
}

/// Where an action leads.
fn target(action: &Action) -> Target {
    match action {
        Action::Page(n, _) => Target::Page(*n),
        Action::Goto(None, place) => Target::Place(place_text(place)),
        Action::Goto(Some(file), _) => Target::Other(file.clone()),
        Action::Thread(place) => Target::Other(place_text(place)),
        Action::User(text) => {
            let dict = read_dict(text);
            let action = dict.get("A").and_then(Value::dict).unwrap_or(&dict);
            let text_of = |name: &str| match action.get(name) {
                Some(Value::Text(t)) => Some(String::from_utf8_lossy(t).into_owned()),
                _ => None,
            };
            let kind = action.get("S").and_then(Value::name);
            match (kind, text_of("URI"), text_of("D")) {
                (Some("URI"), Some(address), _) => Target::Address(address),
                (Some("GoTo"), _, Some(place)) => Target::Place(place),
                _ => Target::Other(text.clone()),
            }
        }
    }
}

/// The frame of a link by its settings; without any, PDF gives it a thin black one.
fn border(about: &str) -> Option<Border> {
    let dict = read_dict(about);
    let (mut width, mut dashes) = (1.0, Vec::new());
    if let Some(Value::Array(list)) = dict.get("Border") {
        width = list.get(2).and_then(Value::number).unwrap_or(0.0);
        dashes = list.get(3).and_then(Value::numbers).unwrap_or_default();
    }
    if let Some(style) = dict.get("BS").and_then(Value::dict) {
        width = style.get("W").and_then(Value::number).unwrap_or(1.0);
        if style.get("S").and_then(Value::name) == Some("D") {
            dashes = style.get("D").and_then(Value::numbers).unwrap_or(vec![3.0]);
        }
    }
    let color = match dict.get("C").and_then(Value::numbers) {
        Some(parts) => crate::space::rgb(&parts)?,
        None => [0.0; 3],
    };
    dashes.retain(|d| *d > 0.0);
    (width > 0.0).then_some(Border {
        width,
        color,
        dashes,
    })
}

fn draw_literal(s: &mut Sheet, mode: Literal, text: String) {
    if mode == Literal::Here {
        s.move_origin();
    }
    s.steps.push(Step::Run(text));
}

/// `\special{pdf:...}` is another way to write `\pdfliteral`; the others are for other programs.
fn draw_special(s: &mut Sheet, text: &str) {
    let Some(rest) = text.strip_prefix("pdf:").or(text.strip_prefix("PDF:")) else {
        return;
    };
    let (mode, text) = if let Some(text) = rest.strip_prefix("direct:") {
        (Literal::Direct, text)
    } else if let Some(text) = rest.strip_prefix("page:") {
        (Literal::Page, text)
    } else {
        (Literal::Here, rest)
    };
    draw_literal(s, mode, text.into());
}

impl Machine<'_> {
    /// `\shipout`: carries out what waited for the page and draws it.
    pub fn ship_out(&mut self, page: &Rc<BoxNode>) -> Run<()> {
        let tracing = self.values.int(at::TRACINGOUTPUT) > 0;
        if tracing {
            self.log_line("\nCompleted box being shipped out")?;
        }
        let last = (1..10)
            .rev()
            .find(|n| self.values.int(*n) != 0)
            .unwrap_or(0);
        let counts: Vec<String> = (0..=last).map(|n| self.values.int(n).to_string()).collect();
        let space = if self.streams.log.ends_with('\n') || self.streams.log.is_empty() {
            ""
        } else {
            " "
        };
        self.log(&format!("{space}[{}", counts.join(".")))?;
        if tracing {
            let text = self.box_text(&Node::Box(page.clone()));
            self.log(&format!("]{text}\n\n"))?;
        }
        let (h, v) = (
            i64::from(self.values.dimen(at::HOFFSET)),
            i64::from(self.values.dimen(at::VOFFSET)),
        );
        let (height, depth) = (i64::from(page.height), i64::from(page.depth));
        let most = i64::from(MAX_DIMEN);
        if height > most
            || depth > most
            || height + depth + v > most
            || i64::from(page.width) + h > most
        {
            self.error("Huge page cannot be shipped out")?;
            if !tracing {
                let text = self.box_text(&Node::Box(page.clone()));
                self.log_line(&format!("The following box has been deleted:{text}\n\n"))?;
            }
        } else {
            self.draw_page(page, h, v)?;
        }
        if !tracing {
            self.log("]")?;
        }
        self.page.dead_cycles = 0;
        Ok(())
    }

    fn draw_page(&mut self, page: &BoxNode, h: i64, v: i64) -> Run<()> {
        let left = h + i64::from(self.values.dimen(at::PDFHORIGIN));
        let top = v + i64::from(self.values.dimen(at::PDFVORIGIN));
        let given = |given: Scaled, own: i64| if given == 0 { own } else { i64::from(given) };
        let width = given(
            self.values.dimen(at::PDFPAGEWIDTH),
            i64::from(page.width) + 2 * left,
        );
        let height = given(
            self.values.dimen(at::PDFPAGEHEIGHT),
            i64::from(page.height) + i64::from(page.depth) + 2 * top,
        );
        let steps: usize = self.scripts.iter().map(|s| s.steps.len()).sum();
        self.check_length(steps)?;
        let mut sheet = Sheet {
            steps: Vec::new(),
            height,
            origin: (0, 0),
            h: left,
            v: top + i64::from(page.height),
            saved: Vec::new(),
            link: None,
            level: 0,
            quiet: false,
        };
        for stack in self.pdf.colors.iter().filter(|s| s.page) {
            sheet.steps.push(Step::Run(stack.now.clone()));
        }
        self.draw_box(&mut sheet, page)?;
        self.scripts.push(Script {
            width: points(width),
            height: points(height),
            resources: Rc::new(self.resources()),
            held: Held::new(sheet.steps.len() * (size_of::<Step>() + 50)),
            steps: sheet.steps,
        });
        Ok(())
    }

    /// The boxes that a drawing may use by their numbers: as masks, or those that were not drawn
    /// in another way.
    pub fn kept_boxes(&mut self) -> HashMap<i32, Vec<Step>> {
        let mut boxes = HashMap::new();
        for n in (1..).take(self.pdf.objects.len()) {
            let Some(Object::Form {
                content,
                attributes,
                ..
            }) = self.pdf.object(n)
            else {
                continue;
            };
            let size = Rule {
                width: content.width,
                height: content.height,
                depth: content.depth,
            };
            if attributes.get("Group").is_none() && self.pdf.drawn.contains(&n) {
                continue;
            }
            let mut sheet = Sheet {
                steps: Vec::new(),
                height: i64::from(size.height) + i64::from(size.depth),
                origin: (0, 0),
                h: 0,
                v: i64::from(size.height),
                saved: Vec::new(),
                link: None,
                level: 0,
                quiet: true,
            };
            if self.draw_form(&mut sheet, n, size).is_err() {
                break;
            }
            boxes.insert(n, sheet.steps);
        }
        boxes
    }

    /// Draws a box whose reference point is where the next thing goes.
    fn draw_box(&mut self, s: &mut Sheet, b: &BoxNode) -> Run<()> {
        s.level += 1;
        self.check_length(s.steps.len())?;
        let (h, v) = (s.h, s.v);
        if b.vertical {
            self.draw_column(s, b)?;
        } else {
            self.draw_row(s, b)?;
        }
        (s.h, s.v) = (h, v);
        s.level -= 1;
        Ok(())
    }

    fn draw_row(&mut self, s: &mut Sheet, b: &BoxNode) -> Run<()> {
        let (left, line) = (s.h, s.v);
        if let Some(link) = s.link.as_mut().filter(|l| l.level == s.level) {
            link.left = left;
        }
        let mut glue = Setter::new(b, left);
        self.draw_row_nodes(s, b, &b.list, &mut glue, line)?;
        if s.link.as_ref().is_some_and(|l| l.level == s.level) {
            self.add_link(s, b);
        }
        Ok(())
    }

    fn draw_row_nodes(
        &mut self,
        s: &mut Sheet,
        b: &BoxNode,
        list: &[Node],
        glue: &mut Setter,
        line: i64,
    ) -> Run<()> {
        for node in list {
            self.step()?;
            match node {
                Node::Char(font, sign) => self.draw_sign(s, *font, *sign),
                Node::Ligature(l) => self.draw_sign(s, l.font, l.sign),
                Node::Discretionary(d) => self.draw_row_nodes(s, b, &d.whole, glue, line)?,
                Node::Box(inner) => {
                    s.v = line + i64::from(inner.shift);
                    self.draw_box(s, inner)?;
                    s.v = line;
                    s.h += i64::from(inner.width);
                }
                Node::Rule(r) => {
                    let r = Rule {
                        height: or(r.height, b.height),
                        depth: or(r.depth, b.depth),
                        ..*r
                    };
                    draw_rule(s, r);
                    s.h += i64::from(r.width);
                }
                Node::Glue(g, kind) => {
                    let width = glue.width(g);
                    if let GlueKind::Leaders(kind, what) = kind {
                        self.draw_leaders(s, b, (*kind, glue.start), what, width)?;
                        s.v = line;
                    }
                    s.h += width;
                }
                Node::Kern(w, _) | Node::Math(w, _) => s.h += i64::from(*w),
                Node::Whatsit(what) => self.draw_whatsit(s, what)?,
                Node::Pdf(what) => {
                    self.draw_pdf(s, b, what)?;
                    s.h += what.size().map_or(0, |r| i64::from(r.width));
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn draw_column(&mut self, s: &mut Sheet, b: &BoxNode) -> Run<()> {
        let left = s.h;
        s.v -= i64::from(b.height);
        let mut glue = Setter::new(b, s.v);
        for node in &b.list {
            self.step()?;
            match node {
                Node::Box(inner) => {
                    s.v += i64::from(inner.height);
                    s.h = left + i64::from(inner.shift);
                    self.draw_box(s, inner)?;
                    s.h = left;
                    s.v += i64::from(inner.depth);
                }
                Node::Rule(r) => {
                    let r = Rule {
                        width: or(r.width, b.width),
                        ..*r
                    };
                    s.v += i64::from(r.height) + i64::from(r.depth);
                    let whole = Rule {
                        height: r.height.saturating_add(r.depth),
                        depth: 0,
                        ..r
                    };
                    draw_rule(s, whole);
                }
                Node::Glue(g, kind) => {
                    let height = glue.width(g);
                    if let GlueKind::Leaders(kind, what) = kind {
                        self.draw_leaders_down(s, b, (*kind, glue.start), what, height)?;
                        s.h = left;
                    }
                    s.v += height;
                }
                Node::Kern(w, _) => s.v += i64::from(*w),
                Node::Whatsit(what) => self.draw_whatsit(s, what)?,
                Node::Pdf(what) => {
                    let size = what.size();
                    s.v += size.map_or(0, |r| i64::from(r.height));
                    self.draw_pdf(s, b, what)?;
                    s.v += size.map_or(0, |r| i64::from(r.depth));
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn draw_sign(&mut self, s: &mut Sheet, font: u16, sign: char) {
        let Some(extent) = self.font(font).extent(sign) else {
            return;
        };
        if let Ok(code) = u8::try_from(u32::from(sign)) {
            let at = s.place_from_origin(s.h, s.v);
            self.draw_letter(&mut s.steps, font, code, at);
        }
        s.h += i64::from(extent.width);
    }

    /// Repeats a box or a rule in a row, in the given width.
    fn draw_leaders(
        &mut self,
        s: &mut Sheet,
        b: &BoxNode,
        (kind, zero): (LeaderKind, i64),
        what: &Node,
        width: i64,
    ) -> Run<()> {
        let start = s.h;
        match what {
            Node::Rule(r) => draw_rule(
                s,
                Rule {
                    width: i32::try_from(width).unwrap_or(0),
                    height: or(r.height, b.height),
                    depth: or(r.depth, b.depth),
                },
            ),
            Node::Box(inner) if inner.width > 0 && width > 0 => {
                let own = i64::from(inner.width);
                // A small difference makes up for mistakes of rounding.
                let width = width + 10;
                let end = start + width;
                let line = s.v;
                let (first, step) = leader_places(kind, start, zero, width, own);
                s.h = first;
                while s.h + own <= end {
                    self.step()?;
                    s.v = line + i64::from(inner.shift);
                    self.draw_box(s, inner)?;
                    s.v = line;
                    s.h += step;
                }
            }
            _ => {}
        }
        s.h = start;
        Ok(())
    }

    /// The same downwards.
    fn draw_leaders_down(
        &mut self,
        s: &mut Sheet,
        b: &BoxNode,
        (kind, zero): (LeaderKind, i64),
        what: &Node,
        height: i64,
    ) -> Run<()> {
        let (left, start) = (s.h, s.v);
        match what {
            Node::Rule(r) => {
                s.v += height;
                let rule = Rule {
                    width: or(r.width, b.width),
                    height: i32::try_from(height).unwrap_or(0),
                    depth: 0,
                };
                draw_rule(s, rule);
            }
            Node::Box(inner) => {
                let own = i64::from(inner.height) + i64::from(inner.depth);
                if own > 0 && height > 0 {
                    let height = height + 10;
                    let end = start + height;
                    let (first, step) = leader_places(kind, start, zero, height, own);
                    let mut top = first;
                    while top + own <= end {
                        self.step()?;
                        s.v = top + i64::from(inner.height);
                        s.h = left + i64::from(inner.shift);
                        self.draw_box(s, inner)?;
                        top += step;
                    }
                }
            }
            _ => {}
        }
        (s.h, s.v) = (left, start);
        Ok(())
    }

    fn draw_whatsit(&mut self, s: &mut Sheet, what: &Whatsit) -> Run<()> {
        match what {
            Whatsit::Special(text) => draw_special(s, text),
            Whatsit::Later(place, tokens) => {
                let tokens = self.expanded(tokens)?;
                let text = self.list_text(&tokens);
                match place {
                    Some(mode) => draw_literal(s, *mode, text),
                    None => draw_special(s, &text),
                }
            }
            _ if s.quiet => {}
            _ => self.write_out(what)?,
        }
        Ok(())
    }

    fn resources(&self) -> Dict {
        let text = self.values.toks(at::PDFPAGERESOURCES);
        text.map_or(Dict::default(), |t| read_dict(&self.list_text(&t)))
    }

    /// Carries out a whatsit of pdfTeX; `b` is the box around it.
    fn draw_pdf(&mut self, s: &mut Sheet, b: &BoxNode, what: &PdfNode) -> Run<()> {
        match what {
            PdfNode::Literal(mode, text) => draw_literal(s, *mode, text.clone()),
            PdfNode::Color(n, step, text) => self.draw_color(s, *n, *step, text),
            PdfNode::Matrix(text) => {
                s.move_origin();
                s.steps.push(Step::Run(format!("{text} 0 0 cm")));
            }
            PdfNode::Save => {
                s.move_origin();
                s.saved.push(s.origin);
                s.steps.push(Step::Save);
            }
            PdfNode::Restore => {
                if let Some(origin) = s.saved.pop() {
                    s.steps.push(Step::Restore);
                    s.origin = origin;
                }
            }
            PdfNode::SavePos => {
                self.pdf.saved = (size(s.h), size(s.height - s.v));
            }
            PdfNode::Form(n, size) => self.draw_form(s, *n, *size)?,
            PdfNode::Image(n, size) => self.draw_image(s, *n, *size),
            PdfNode::StartLink(size, about, action) => {
                s.link = Some(OpenLink {
                    size: *size,
                    target: target(action),
                    border: border(about.as_deref().unwrap_or_default()),
                    level: s.level,
                    left: s.h,
                });
            }
            PdfNode::EndLink => {
                self.add_link(s, b);
                s.link = None;
            }
            PdfNode::Place(name, ..) if !self.pdf.places.insert(name.clone()) => {
                self.place_again(name)?;
            }
            PdfNode::Place(name, ..) => {
                let at = s.place_from_origin(s.h, s.v);
                s.steps.push(Step::Place(place_text(name), at));
            }
            PdfNode::RefObject(_) | PdfNode::Annotation(..) | PdfNode::Other(_) => {}
        }
        Ok(())
    }

    fn draw_color(&mut self, s: &mut Sheet, n: i32, step: ColorStep, text: &str) {
        let stack = usize::try_from(n)
            .ok()
            .and_then(|n| self.pdf.colors.get_mut(n));
        let Some(stack) = stack else {
            return;
        };
        match step {
            ColorStep::Set => stack.now = text.to_string(),
            ColorStep::Push => {
                let below = std::mem::replace(&mut stack.now, text.to_string());
                stack.below.push(below);
            }
            ColorStep::Pop => {
                if let Some(below) = stack.below.pop() {
                    stack.now = below;
                }
            }
            ColorStep::Current => {}
        }
        s.steps.push(Step::Run(stack.now.clone()));
    }

    /// Draws a box of `\pdfxform`.
    fn draw_form(&mut self, s: &mut Sheet, n: i32, size: Rule) -> Run<()> {
        let Some(Object::Form {
            content,
            resources,
            attributes,
        }) = self.pdf.object(n)
        else {
            return Ok(());
        };
        let (content, resources) = (content.clone(), resources.clone());
        let attributes = attributes.clone();
        if s.level > NESTED {
            return Ok(());
        }
        self.pdf.drawn.insert(n);
        let [x, y] = s.place_from_origin(s.h, s.v + i64::from(size.depth));
        let whole = i64::from(size.height) + i64::from(size.depth);
        let old = (s.h, s.v, s.origin, s.height, std::mem::take(&mut s.saved));
        let link = s.link.take();
        // The move belongs to the part, so that its end takes it back.
        s.steps.push(Step::Save);
        s.steps.push(Step::Change(Transform::moved(x, y)));
        let area = [0.0, 0.0, points(size.width), points(whole)];
        if let Some(matrix) = attributes.get("Matrix") {
            let matrix = crate::canvas::matrix(Some(matrix.clone()));
            s.steps.push(Step::Change(matrix));
        }
        let is_group = attributes.get("Group").is_some();
        s.steps.push(Step::Begin(resources, area, is_group));
        s.origin = (0, 0);
        s.height = whole;
        s.h = 0;
        s.v = i64::from(size.height);
        s.level += NESTED / 20;
        self.draw_box(s, &content)?;
        s.level -= NESTED / 20;
        s.steps.push(Step::End);
        s.steps.push(Step::Restore);
        (s.h, s.v, s.origin, s.height, s.saved) = old;
        s.link = link;
        Ok(())
    }

    fn draw_image(&mut self, s: &mut Sheet, n: i32, size: Rule) {
        let Some(Object::Image(image)) = self.pdf.object(n) else {
            return;
        };
        let (name, page) = (image.name.clone(), image.page);
        let [x, y] = s.place_from_origin(s.h, s.v + i64::from(size.depth));
        let width = points(size.width);
        let height = points(i64::from(size.height) + i64::from(size.depth));
        let at = Transform([width, 0.0, 0.0, height, x, y]);
        let (is_document, place) = match self.pictures.get(&name) {
            Some(found) => *found,
            None => {
                let Some(content) = self.host.read(&name) else {
                    return;
                };
                let found = if content.starts_with(b"%PDF") {
                    self.documents.push(content);
                    (true, self.documents.len() - 1)
                } else {
                    self.drawing.pictures.push(Picture {
                        name: name.clone(),
                        content: std::sync::Arc::from(content),
                    });
                    (false, self.drawing.pictures.len() - 1)
                };
                self.pictures.insert(name, found);
                found
            }
        };
        s.steps.push(if is_document {
            Step::Document(place, page, at)
        } else {
            Step::Picture(place, at)
        });
    }

    /// The area of the open link up to here.
    fn add_link(&mut self, s: &mut Sheet, b: &BoxNode) {
        let Some(link) = &s.link else {
            return;
        };
        let more = i64::from(self.values.dimen(at::PDFLINKMARGIN));
        let (height, depth) = (or(link.size.height, b.height), or(link.size.depth, b.depth));
        let right = if link.size.width == RUNNING {
            s.h
        } else {
            link.left + i64::from(link.size.width)
        };
        let corner = |h: i64, v: i64| s.place_from_origin(h, v);
        let (left, top) = (link.left - more, s.v - i64::from(height) - more);
        let (right, bottom) = (right + more, s.v + i64::from(depth) + more);
        let corners = [
            corner(left, top),
            corner(right, top),
            corner(left, bottom),
            corner(right, bottom),
        ];
        let (target, border) = (link.target.clone(), link.border.clone());
        s.steps.push(Step::Link(corners, target, border));
    }

    /// Puts the entries of the table of contents into the drawing, with how deep they lie.
    pub fn finish_outline(&mut self) {
        let mut open: Vec<i64> = Vec::new();
        for entry in &self.pdf.outline {
            while open.last() == Some(&0) {
                open.pop();
            }
            self.drawing.outline.push(Entry {
                title: outline_text(&entry.title),
                target: target(&entry.action),
                level: open.len(),
            });
            if let Some(rest) = open.last_mut() {
                *rest -= 1;
            }
            if entry.count != 0 {
                open.push(i64::from(entry.count).abs());
            }
        }
    }
}

/// The words of a title, which may stand in the signs of a string of a PDF file.
fn outline_text(title: &str) -> String {
    let text = format!("({title})");
    let Some(Value::Text(bytes)) = Reader::new(&crate::pdf::bytes_of(&text), 0).next() else {
        return title.to_string();
    };
    match bytes.strip_prefix(&[0xFE, 0xFF]) {
        Some(rest) => {
            let pairs: Vec<u16> = rest
                .as_chunks::<2>()
                .0
                .iter()
                .map(|p| u16::from_be_bytes([p[0], p[1]]))
                .collect();
            String::from_utf16_lossy(&pairs)
        }
        None => String::from_utf8_lossy(&bytes).into_owned(),
    }
}

/// A size, or that of the box if the rule reaches to its edge.
fn or(size: Scaled, of_box: Scaled) -> Scaled {
    if size == RUNNING { of_box } else { size }
}

fn draw_rule(s: &mut Sheet, r: Rule) {
    let height = i64::from(r.height) + i64::from(r.depth);
    if height > 0 && r.width > 0 {
        let [x, y] = s.place_from_origin(s.h, s.v + i64::from(r.depth));
        let size = [x, y, points(r.width), points(height)];
        s.steps.push(Step::Rule(size));
    }
}

/// Where the first of several boxes begins, and how far the next one is.
fn leader_places(kind: LeaderKind, start: i64, zero: i64, room: i64, own: i64) -> (i64, i64) {
    let (count, rest) = (room / own, room % own);
    match kind {
        LeaderKind::Aligned => {
            let first = zero + own * ((start - zero) / own);
            (if first < start { first + own } else { first }, own)
        }
        LeaderKind::Centered => (start + rest / 2, own),
        LeaderKind::Expanded => {
            let gap = (2 * rest + count + 1) / (2 * count + 2);
            (start + (rest - (count - 1) * gap) / 2, own + gap)
        }
    }
}

/// Gives the spaces of a box the size that they were set to.
struct Setter {
    /// The edge of the box, from which aligned boxes are counted.
    start: i64,
    sign: Sign,
    order: u8,
    ratio: f64,
    sum: f64,
    given: i64,
}

impl Setter {
    fn new(b: &BoxNode, start: i64) -> Setter {
        Setter {
            start,
            sign: b.sign,
            order: b.order,
            ratio: b.ratio,
            sum: 0.0,
            given: 0,
        }
    }

    fn width(&mut self, g: &crate::arith::Glue) -> i64 {
        let before = self.given;
        match self.sign {
            Sign::Stretching if g.stretch_order == self.order => {
                self.sum += f64::from(g.stretch);
            }
            Sign::Shrinking if g.shrink_order == self.order => self.sum -= f64::from(g.shrink),
            _ => return i64::from(g.width),
        }
        let value = (self.ratio * self.sum).clamp(-1e9, 1e9).round();
        #[expect(clippy::cast_possible_truncation, reason = "it is below 1e9")]
        let value = value as i64;
        self.given = value;
        i64::from(g.width) + value - before
    }
}
