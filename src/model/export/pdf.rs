//! A PDF of pages that are pictures (`print-view`) or drawings (`chart-export`).

use std::fmt::Write;

use super::drawing::{End, Item, Way, short};
use super::picture::LEVEL;
use super::{Drawing, Picture};
use crate::model::base::ModelError;

/// The most pages of a document.
const MOST_PAGES: usize = 5_000;
/// The points of a PDF in a millimetre.
const PER_MM: f64 = 72.0 / 25.4;

/// The points of a PDF in a point of the screen, of which an inch has 96.
const PER_POINT: f64 = 72.0 / 96.0;

/// Collects pages and gives the bytes of a PDF file. A page is one picture on white paper or a
/// drawing of lines and areas. Letters are areas too, so the file has no text to search or to read
/// aloud.
///
/// It can move between threads: a host hands each page over as it arrives and lets another thread
/// compress it.
#[derive(Clone)]
pub struct PdfWriter {
    bytes: Vec<u8>,
    /// Where each object starts.
    places: Vec<usize>,
    title: String,
    /// The number of the object of each page.
    pages: Vec<usize>,
}

/// The objects before the pages: the catalog, the list of the pages and the facts.
const FIRST: usize = 3;

impl PdfWriter {
    /// A document with this title and no page.
    pub fn new(title: impl Into<String>) -> PdfWriter {
        PdfWriter {
            bytes: b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n".to_vec(),
            places: vec![0; FIRST],
            title: title.into(),
            pages: Vec::new(),
        }
    }

    /// How many pages there are.
    pub fn pages(&self) -> usize {
        self.pages.len()
    }

    /// Adds a page of this size in millimetres, which the picture fills.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] beyond 5,000 pages, and for paper of no size or of more than
    /// five metres; then nothing is added.
    pub fn add(&mut self, page: &Picture, millimetres: [f32; 2]) -> Result<(), ModelError> {
        let sound = |side: f32| (1.0..=5_000.0).contains(&side);
        if self.pages.len() >= MOST_PAGES || !millimetres.into_iter().all(sound) {
            return Err(ModelError::LimitExceeded { limit: "pdf_pages" });
        }
        let [width, height] = millimetres.map(|side| f64::from(side) * PER_MM);
        let own = self.places.len() + 1;
        let (content, image) = (own + 1, own + 2);
        self.object(
            &format!(
                "<</Type/Page/Parent 2 0 R/MediaBox[0 0 {width:.2} {height:.2}]\
                 /Resources<</XObject<</P {image} 0 R>>>>/Contents {content} 0 R>>"
            ),
            None,
        );
        let draw = format!("{width:.2} 0 0 {height:.2} 0 0 cm /P Do");
        self.object("", Some(draw.as_bytes()));
        let (gray, pixels) = page.on_paper();
        let packed = miniz_oxide::deflate::compress_to_vec_zlib(&pixels, LEVEL);
        let space = if gray { "Gray" } else { "RGB" };
        self.object(
            &format!(
                "/Type/XObject/Subtype/Image/Width {}/Height {}/ColorSpace/Device{space}\
                 /BitsPerComponent 8/Filter/FlateDecode",
                page.width(),
                page.height()
            ),
            Some(&packed),
        );
        self.pages.push(own);
        Ok(())
    }

    /// Adds a page of the size of `drawing`, which stays sharp at every size.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] beyond 5,000 pages; then nothing is added.
    pub fn add_drawing(&mut self, drawing: &Drawing) -> Result<(), ModelError> {
        if self.pages.len() >= MOST_PAGES {
            return Err(ModelError::LimitExceeded { limit: "pdf_pages" });
        }
        let own = self.places.len() + 1;
        let content = Content::of(drawing);
        let [width, height] = drawing.size().map(|side| f64::from(side) * PER_POINT);
        // The pixels and their opacity follow the content.
        let mut images = String::new();
        for at in 0..content.pictures.len() {
            let _ = write!(images, "/P{at} {} 0 R", own + 2 + 2 * at);
        }
        let mut veils = String::new();
        for alpha in &content.veils {
            let share = f64::from(*alpha) / 255.0;
            let _ = write!(veils, "/V{alpha}<</ca {share:.3}/CA {share:.3}>>");
        }
        self.object(
            &format!(
                "<</Type/Page/Parent 2 0 R/MediaBox[0 0 {width:.2} {height:.2}]\
                 /Group<</S/Transparency/CS/DeviceRGB>>\
                 /Resources<</XObject<<{images}>>/ExtGState<<{veils}>>>>/Contents {} 0 R>>",
                own + 1
            ),
            None,
        );
        let packed = miniz_oxide::deflate::compress_to_vec_zlib(content.text.as_bytes(), LEVEL);
        self.object("/Filter/FlateDecode", Some(&packed));
        for picture in &content.pictures {
            self.pixels(picture);
        }
        self.pages.push(own);
        Ok(())
    }

    /// Writes the colors of a picture and then its opacity.
    fn pixels(&mut self, picture: &Picture) {
        let facts = |space: &str, more: &str| {
            let (width, height) = (picture.width(), picture.height());
            format!(
                "/Type/XObject/Subtype/Image/Width {width}/Height {height}/ColorSpace/Device{space}\
                 /BitsPerComponent 8/Filter/FlateDecode{more}"
            )
        };
        let pack = |bytes: Vec<u8>| miniz_oxide::deflate::compress_to_vec_zlib(&bytes, LEVEL);
        let (pixels, _) = picture.pixels().as_chunks::<4>();
        let colors = pack(
            pixels
                .iter()
                .flat_map(|[r, g, b, _]| [*r, *g, *b])
                .collect(),
        );
        let veil = pack(pixels.iter().map(|p| p[3]).collect());
        let mask = format!("/SMask {} 0 R", self.places.len() + 2);
        self.object(&facts("RGB", &mask), Some(&colors));
        self.object(&facts("Gray", ""), Some(&veil));
    }

    /// Writes an object: a text, or a stream with these facts.
    fn object(&mut self, facts: &str, stream: Option<&[u8]>) {
        self.places.push(self.bytes.len());
        let number = self.places.len();
        self.bytes.extend(format!("{number} 0 obj\n").as_bytes());
        match stream {
            None => self.bytes.extend(facts.as_bytes()),
            Some(data) => {
                let head = format!("<<{facts}/Length {}>>\nstream\n", data.len());
                self.bytes.extend(head.as_bytes());
                self.bytes.extend(data);
                self.bytes.extend(b"\nendstream");
            }
        }
        self.bytes.extend(b"\nendobj\n");
    }

    /// The bytes of the file; `None` without a page, which a PDF must have.
    pub fn finish(mut self) -> Option<Vec<u8>> {
        if self.pages.is_empty() {
            return None;
        }
        let mut kids = String::new();
        for page in &self.pages {
            let _ = write!(kids, "{page} 0 R ");
        }
        // Text of the facts: UTF-16 with its mark, in hexadecimal digits.
        let mut title = String::from("FEFF");
        for unit in self.title.encode_utf16() {
            let _ = write!(title, "{unit:04X}");
        }
        let first = [
            "<</Type/Catalog/Pages 2 0 R/ViewerPreferences<</DisplayDocTitle true>>>>".to_string(),
            format!("<</Type/Pages/Count {}/Kids[{kids}]>>", self.pages.len()),
            format!("<</Title<{title}>/Producer(rune-kit-extended)>>"),
        ];
        for (at, text) in first.iter().enumerate() {
            self.places[at] = self.bytes.len();
            let object = format!("{} 0 obj\n{text}\nendobj\n", at + 1);
            self.bytes.extend(object.as_bytes());
        }
        let start = self.bytes.len();
        let count = self.places.len() + 1;
        let mut end = format!("xref\n0 {count}\n0000000000 65535 f \n");
        for place in &self.places {
            let _ = writeln!(end, "{place:010} 00000 n ");
        }
        let _ = write!(
            end,
            "trailer\n<</Size {count}/Root 1 0 R/Info 3 0 R>>\nstartxref\n{start}\n%%EOF\n"
        );
        self.bytes.extend(end.as_bytes());
        Some(self.bytes)
    }
}

impl std::fmt::Debug for PdfWriter {
    /// The number of pages alone (`RKA-060`).
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "PdfWriter({} pages)", self.pages.len())
    }
}

/// The words that draw a page, with the opacities and pictures they name.
#[derive(Default)]
struct Content<'a> {
    text: String,
    veils: std::collections::BTreeSet<u8>,
    pictures: Vec<&'a Picture>,
}

impl<'a> Content<'a> {
    fn of(drawing: &'a Drawing) -> Content<'a> {
        let mut out = Content::default();
        // A PDF counts from the lower edge and in its own points.
        let height = f64::from(drawing.size()[1]) * PER_POINT;
        let _ = writeln!(out.text, "{PER_POINT} 0 0 -{PER_POINT} 0 {height:.3} cm");
        for item in drawing.items() {
            out.item(item);
        }
        out
    }

    /// Sets a color, for areas or for lines, and its opacity.
    fn ink(&mut self, [r, g, b, a]: [f32; 4], word: &str) {
        let alpha = (a.clamp(0.0, 1.0) * 255.0).round() as u8;
        self.veils.insert(alpha);
        let [r, g, b] = [r, g, b].map(|c| c.clamp(0.0, 1.0));
        let _ = writeln!(self.text, "/V{alpha} gs {r:.3} {g:.3} {b:.3} {word}");
    }

    fn path(&mut self, path: &[Way]) {
        let mut last = [0.0; 2];
        let mut put = |points: &[[f32; 2]], word: &str| {
            for [x, y] in points {
                let _ = write!(self.text, "{} {} ", short(*x), short(*y));
            }
            self.text.push_str(word);
            self.text.push('\n');
        };
        for way in path {
            match *way {
                Way::Move(to) => put(&[to], "m"),
                Way::Line(to) => put(&[to], "l"),
                Way::Quad(pull, to) => {
                    // A PDF knows only curves with two points that pull.
                    let near =
                        |end: [f32; 2]| [0, 1].map(|i| end[i] + (pull[i] - end[i]) * 2.0 / 3.0);
                    put(&[near(last), near(to), to], "c");
                }
                Way::Cubic(a, b, to) => put(&[a, b, to], "c"),
                Way::Close => put(&[], "h"),
            }
            if let Way::Move(to) | Way::Line(to) | Way::Quad(_, to) | Way::Cubic(_, _, to) = *way {
                last = to;
            }
        }
    }

    fn item(&mut self, item: &'a Item) {
        match item {
            Item::Fill {
                path,
                even_odd,
                ink,
                ..
            } => {
                self.ink(*ink, "rg");
                self.path(path);
                self.text.push_str(if *even_odd { "f*\n" } else { "f\n" });
            }
            Item::Stroke { path, stroke, ink } => {
                self.ink(*ink, "RG");
                let end = match stroke.end {
                    End::Flat => "0 J 0 j",
                    End::Round => "1 J 1 j",
                    End::Square => "2 J 0 j",
                };
                let dashes: Vec<String> = stroke.dashes.iter().map(|d| short(*d)).collect();
                let _ = writeln!(
                    self.text,
                    "{} w {end} [{}] 0 d",
                    short(stroke.width),
                    dashes.join(" ")
                );
                self.path(path);
                self.text.push_str("S\n");
            }
            Item::Pixels {
                rect: [x, y, w, h],
                picture,
            } => {
                self.veils.insert(255);
                // A picture stands on its feet only if the page is turned back.
                let low = short(y + h);
                let [x, w, h] = [x, w, h].map(|v| short(*v));
                let at = self.pictures.len();
                let _ = writeln!(
                    self.text,
                    "q /V255 gs {w} 0 0 -{h} {x} {low} cm /P{at} Do Q"
                );
                self.pictures.push(picture);
            }
            Item::Clip(path) => {
                self.text.push_str("q\n");
                self.path(path);
                self.text.push_str("W n\n");
            }
            Item::Release => self.text.push_str("Q\n"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Content, PdfWriter};
    use crate::model::export::Picture;
    use crate::model::export::drawing::tests::sample;

    #[test]
    fn che040_a_drawing_is_a_page_of_lines_and_areas() {
        let drawing = sample();
        let content = Content::of(&drawing).text;
        for part in [
            "0.75 0 0 -0.75 0 7.500 cm",
            "/V64 gs 1.000 0.000 0.500 rg\n1 1 m\n5 1 l\n5 5 l\n1 5 l\nh\nf*",
            "1.5 w 1 J 1 j [3 2] 0 d\n0 1 m\n9.5 1 l\nS",
            "2 0 0 -2 5 7 cm /P0 Do",
        ] {
            assert!(content.contains(part), "{part}\n{content}");
        }
        assert_eq!(content.matches("q\n").count(), 1);
        let mut pdf = PdfWriter::new("Plan");
        pdf.add_drawing(&drawing).unwrap();
        pdf.add(&Picture::new(1, 1, vec![0; 4]).unwrap(), [10.0, 10.0])
            .unwrap();
        pdf.add_drawing(&drawing).unwrap();
        let shown = text(&pdf.finish().unwrap());
        assert!(shown.contains("/Kids[4 0 R 8 0 R 11 0 R ]"));
        assert!(shown.contains("/MediaBox[0 0 15.00 7.50]") && shown.contains("/SMask 7 0 R"));
        assert!(!shown.contains("/Font"));
    }

    fn text(bytes: &[u8]) -> String {
        bytes.iter().map(|b| char::from(*b)).collect()
    }

    #[test]
    fn prt031_each_object_is_where_the_table_says() {
        let page = Picture::new(1, 1, vec![9, 9, 9, 255]).unwrap();
        let mut pdf = PdfWriter::new("Plan ü");
        assert!(pdf.clone().finish().is_none());
        pdf.add(&page, [210.0, 297.0]).unwrap();
        pdf.add(&page, [297.0, 210.0]).unwrap();
        assert_eq!(
            (pdf.pages(), format!("{pdf:?}")),
            (2, "PdfWriter(2 pages)".into())
        );
        let bytes = pdf.finish().unwrap();
        let shown = text(&bytes);
        assert!(shown.contains("/MediaBox[0 0 595.28 841.89]"));
        assert!(
            shown.contains("/Kids[4 0 R 7 0 R ]")
                && shown.contains("<FEFF0050006C0061006E002000FC>")
        );
        let last = shown.rsplit("startxref\n").next().unwrap();
        let start: usize = last.lines().next().unwrap().parse().unwrap();
        // The places count bytes.
        let table = text(&bytes[start..]);
        assert!(table.starts_with("xref\n0 10\n"));
        for (number, line) in table.lines().skip(3).take(9).enumerate() {
            let place: usize = line[..10].parse().unwrap();
            let object = format!("{} 0 obj", number + 1);
            assert!(bytes[place..].starts_with(object.as_bytes()), "{line}");
        }
    }

    #[test]
    fn prt032_paper_without_size_and_too_many_pages_are_refused() {
        let page = Picture::new(1, 1, vec![0; 4]).unwrap();
        let mut pdf = PdfWriter::new("");
        for bad in [[0.0, 10.0], [10.0, f32::NAN], [f32::INFINITY, 10.0]] {
            assert!(pdf.add(&page, bad).is_err());
        }
        assert_eq!(pdf.pages(), 0);
        for _ in 0..5_000 {
            pdf.add(&page, [10.0, 10.0]).unwrap();
        }
        assert!(pdf.add(&page, [10.0, 10.0]).is_err());
    }
}
