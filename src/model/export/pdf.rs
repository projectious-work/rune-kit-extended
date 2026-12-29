//! A PDF of pages that are pictures (`print-view`).

use std::fmt::Write;

use super::Picture;
use super::picture::LEVEL;
use crate::model::base::ModelError;

/// The most pages of a document.
const MOST_PAGES: usize = 5_000;
/// The points of a PDF in a millimetre.
const PER_MM: f64 = 72.0 / 25.4;

/// Collects pages and gives the bytes of a PDF file. Each page is one picture on white paper, so
/// the file has no text to search or to read aloud.
///
/// It can move between threads: a host hands each page over as it arrives and lets another thread
/// compress it.
#[derive(Clone)]
pub struct PdfWriter {
    bytes: Vec<u8>,
    /// Where each object starts.
    places: Vec<usize>,
    title: String,
    pages: usize,
}

/// The objects before the pages: the catalog, the list of the pages and the facts.
const FIRST: usize = 3;
/// The objects of a page: itself, its content and its picture.
const OF_PAGE: usize = 3;

impl PdfWriter {
    /// A document with this title and no page.
    pub fn new(title: impl Into<String>) -> PdfWriter {
        PdfWriter {
            bytes: b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n".to_vec(),
            places: vec![0; FIRST],
            title: title.into(),
            pages: 0,
        }
    }

    /// How many pages there are.
    pub fn pages(&self) -> usize {
        self.pages
    }

    /// Adds a page of this size in millimetres, which the picture fills.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] beyond 5,000 pages, and for paper of no size or of more than
    /// five metres; then nothing is added.
    pub fn add(&mut self, page: &Picture, millimetres: [f32; 2]) -> Result<(), ModelError> {
        let sound = |side: f32| (1.0..=5_000.0).contains(&side);
        if self.pages >= MOST_PAGES || !millimetres.into_iter().all(sound) {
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
        self.pages += 1;
        Ok(())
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
        if self.pages == 0 {
            return None;
        }
        let mut kids = String::new();
        for page in 0..self.pages {
            let _ = write!(kids, "{} 0 R ", FIRST + 1 + page * OF_PAGE);
        }
        // Text of the facts: UTF-16 with its mark, in hexadecimal digits.
        let mut title = String::from("FEFF");
        for unit in self.title.encode_utf16() {
            let _ = write!(title, "{unit:04X}");
        }
        let first = [
            "<</Type/Catalog/Pages 2 0 R/ViewerPreferences<</DisplayDocTitle true>>>>".to_string(),
            format!("<</Type/Pages/Count {}/Kids[{kids}]>>", self.pages),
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
        write!(f, "PdfWriter({} pages)", self.pages)
    }
}

#[cfg(test)]
mod tests {
    use super::PdfWriter;
    use crate::model::export::Picture;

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
