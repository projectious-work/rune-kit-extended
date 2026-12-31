//! Drawings of lines and areas, which stay sharp at every size, as SVG and for a PDF
//! (`chart-export`).

use std::fmt::Write;

use super::{Picture, crc32};
use crate::model::base::ModelError;

/// The most points of all paths of a drawing.
const MOST_POINTS: usize = 4_000_000;
/// The most pixels of all pieces of a drawing that have no shapes.
const MOST_PIXELS: u64 = 100_000_000;
/// The longest side of a drawing in points.
const MOST_SIDE: f32 = 10_000.0;

/// A part of a path. Positions are in points from the upper left corner of the drawing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Way {
    /// Begins a new line here.
    Move([f32; 2]),
    /// A straight line.
    Line([f32; 2]),
    /// A curve with one point that pulls it.
    Quad([f32; 2], [f32; 2]),
    /// A curve with two points that pull it.
    Cubic([f32; 2], [f32; 2], [f32; 2]),
    /// Back to where the line began.
    Close,
}

/// Red, green, blue and opacity, each from 0 to 1, in the color space sRGB.
pub(crate) type Ink = [f32; 4];

/// How a line ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum End {
    #[default]
    Flat,
    Round,
    Square,
}

/// How a line is drawn.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Stroke {
    pub(crate) width: f32,
    /// Its ends; corners are round when the ends are.
    pub(crate) end: End,
    /// Lengths of dashes and gaps in turn; empty for a whole line.
    pub(crate) dashes: Vec<f32>,
}

/// One thing of a drawing.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Item {
    /// An area. What `says` is the text whose letters it draws.
    Fill {
        path: Vec<Way>,
        /// Whether a hole is where an even number of its lines is around a place.
        even_odd: bool,
        ink: Ink,
        says: Option<String>,
    },
    /// A line.
    Stroke {
        path: Vec<Way>,
        stroke: Stroke,
        ink: Ink,
    },
    /// Pixels in the rectangle `[left, top, width, height]`.
    Pixels { rect: [f32; 4], picture: Picture },
    /// What follows shows only inside this path, up to the `Release` that belongs to it.
    Clip(Vec<Way>),
    /// Ends the last `Clip`.
    Release,
}

/// A drawing in memory. [`Drawing::svg`] gives it as a file, and [`PdfWriter`] takes it as a page.
///
/// [`PdfWriter`]: super::PdfWriter
#[derive(Clone, PartialEq)]
pub struct Drawing {
    size: [f32; 2],
    items: Vec<Item>,
}

impl std::fmt::Debug for Drawing {
    /// The size alone: a drawing shows data of the host (`RKA-060`).
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Drawing({} × {})", self.size[0], self.size[1])
    }
}

impl Drawing {
    /// The drawing of `items` in their order.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] for a side of no length or above 10,000 points and beyond four
    /// million points of paths or 100 million pixels.
    pub(crate) fn new(size: [f32; 2], items: Vec<Item>) -> Result<Drawing, ModelError> {
        let points = |item: &Item| match item {
            Item::Fill { path, .. } | Item::Stroke { path, .. } | Item::Clip(path) => path.len(),
            Item::Pixels { .. } | Item::Release => 1,
        };
        let pixels = |item: &Item| match item {
            Item::Pixels { picture, .. } => {
                u64::from(picture.width()) * u64::from(picture.height())
            }
            _ => 0,
        };
        let sides = size.iter().all(|s| (1.0..=MOST_SIDE).contains(s));
        let pixels = items.iter().map(pixels).sum::<u64>();
        if !sides || pixels > MOST_PIXELS || items.iter().map(points).sum::<usize>() > MOST_POINTS {
            return Err(ModelError::LimitExceeded {
                limit: "drawing_points",
            });
        }
        Ok(Drawing { size, items })
    }

    /// Width and height in points of the screen.
    pub fn size(&self) -> [f32; 2] {
        self.size
    }

    pub(super) fn items(&self) -> &[Item] {
        &self.items
    }

    /// The bytes of an SVG file with this name, which a reader for blind people says. Letters are
    /// areas, so the file needs no font and looks the same everywhere; each text also stands beside
    /// its letters as a label.
    pub fn svg(&self, name: &str) -> Vec<u8> {
        let [width, height] = self.size.map(short);
        let mut body = String::new();
        let mut clips = 0;
        for item in &self.items {
            draw(&mut body, item, &mut clips);
        }
        // Two drawings in one page must not take each other's edges.
        let mark = format!("k{:08x}", crc32(&[body.as_bytes()]));
        let body = body.replace(MARK, &mark);
        let mut out = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" \
             viewBox=\"0 0 {width} {height}\" role=\"graphics-document document\">\n<title>"
        );
        escape(&mut out, name);
        out.push_str("</title>\n");
        out.push_str(&body);
        out.push_str("</svg>\n");
        out.into_bytes()
    }
}

/// Stands for the mark of the drawing, which is not known before its body. No text of a host can
/// have it, because `escape` leaves out control characters.
const MARK: &str = "\u{1}";

/// A number with two digits after the point and none that say nothing.
pub(super) fn short(value: f32) -> String {
    let mut text = format!("{:.2}", if value.is_finite() { value } else { 0.0 });
    let kept = text.trim_end_matches('0').trim_end_matches('.').len();
    text.truncate(kept);
    if text == "-0" { "0".into() } else { text }
}

/// Adds text for XML, without the characters that XML does not know.
fn escape(out: &mut String, text: &str) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\n' | '\t' | '\r' => out.push(' '),
            c if c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}') => {}
            c => out.push(c),
        }
    }
}

fn path_of(out: &mut String, path: &[Way]) {
    let mut put = |letter: char, points: &[[f32; 2]]| {
        out.push(letter);
        for (i, [x, y]) in points.iter().enumerate() {
            let gap = if i > 0 { " " } else { "" };
            let _ = write!(out, "{gap}{} {}", short(*x), short(*y));
        }
    };
    for way in path {
        match *way {
            Way::Move(to) => put('M', &[to]),
            Way::Line(to) => put('L', &[to]),
            Way::Quad(a, to) => put('Q', &[a, to]),
            Way::Cubic(a, b, to) => put('C', &[a, b, to]),
            Way::Close => put('Z', &[]),
        }
    }
}

/// Adds an attribute with this color, and one for its opacity unless it covers.
fn ink_of(out: &mut String, name: &str, ink: Ink) {
    let [r, g, b] = [ink[0], ink[1], ink[2]].map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8);
    let _ = write!(out, " {name}=\"#{r:02x}{g:02x}{b:02x}\"");
    if ink[3] < 0.999 {
        let _ = write!(out, " {name}-opacity=\"{:.3}\"", ink[3].clamp(0.0, 1.0));
    }
}

fn draw(out: &mut String, item: &Item, clips: &mut usize) {
    match item {
        Item::Fill {
            path,
            even_odd,
            ink,
            says,
        } => {
            out.push_str("<path d=\"");
            path_of(out, path);
            out.push('"');
            ink_of(out, "fill", *ink);
            if *even_odd {
                out.push_str(" fill-rule=\"evenodd\"");
            }
            if let Some(text) = says {
                out.push_str(" role=\"img\" aria-label=\"");
                escape(out, text);
                out.push('"');
            }
            out.push_str("/>\n");
        }
        Item::Stroke { path, stroke, ink } => {
            out.push_str("<path d=\"");
            path_of(out, path);
            out.push_str("\" fill=\"none\"");
            ink_of(out, "stroke", *ink);
            let _ = write!(out, " stroke-width=\"{}\"", short(stroke.width));
            match stroke.end {
                End::Flat => {}
                End::Round => {
                    out.push_str(" stroke-linecap=\"round\" stroke-linejoin=\"round\"");
                }
                End::Square => out.push_str(" stroke-linecap=\"square\""),
            }
            if !stroke.dashes.is_empty() {
                let dashes: Vec<String> = stroke.dashes.iter().map(|d| short(*d)).collect();
                let _ = write!(out, " stroke-dasharray=\"{}\"", dashes.join(" "));
            }
            out.push_str("/>\n");
        }
        Item::Pixels {
            rect: [x, y, w, h],
            picture,
        } => {
            let [x, y, w, h] = [x, y, w, h].map(|v| short(*v));
            let _ = write!(
                out,
                "<image x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" \
                 preserveAspectRatio=\"none\" href=\"data:image/png;base64,"
            );
            base64(out, &picture.png(1.0));
            out.push_str("\"/>\n");
        }
        Item::Clip(path) => {
            *clips += 1;
            let _ = write!(out, "<clipPath id=\"{MARK}-{clips}\"><path d=\"");
            path_of(out, path);
            let _ = writeln!(
                out,
                "\"/></clipPath>\n<g clip-path=\"url(#{MARK}-{clips})\">"
            );
        }
        Item::Release => out.push_str("</g>\n"),
    }
}

/// Adds bytes as letters (RFC 4648).
fn base64(out: &mut String, bytes: &[u8]) {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    for part in bytes.chunks(3) {
        let at = |i: usize| u32::from(part.get(i).copied().unwrap_or(0));
        let all = at(0) << 16 | at(1) << 8 | at(2);
        for i in 0..4 {
            if i <= part.len() {
                let letter = LETTERS[(all >> (18 - 6 * i) & 63) as usize];
                out.push(char::from(letter));
            } else {
                out.push('=');
            }
        }
    }
}

/// The path around a rectangle `[left, top, width, height]` with these radii of its corners, from
/// the upper left one on.
pub(crate) fn rounded([x, y, w, h]: [f32; 4], radii: [f32; 4]) -> Vec<Way> {
    let most = (w.min(h) / 2.0).max(0.0);
    let [a, b, c, d] = radii.map(|r| r.clamp(0.0, most));
    if [a, b, c, d] == [0.0; 4] {
        return vec![
            Way::Move([x, y]),
            Way::Line([x + w, y]),
            Way::Line([x + w, y + h]),
            Way::Line([x, y + h]),
            Way::Close,
        ];
    }
    // How far the points that pull lie from the ends of a quarter of a circle.
    const PULL: f32 = 0.552_284_8;
    let (right, low) = (x + w, y + h);
    let k = |r: f32| r * (1.0 - PULL);
    vec![
        Way::Move([x + a, y]),
        Way::Line([right - b, y]),
        Way::Cubic([right - k(b), y], [right, y + k(b)], [right, y + b]),
        Way::Line([right, low - c]),
        Way::Cubic([right, low - k(c)], [right - k(c), low], [right - c, low]),
        Way::Line([x + d, low]),
        Way::Cubic([x + k(d), low], [x, low - k(d)], [x, low - d]),
        Way::Line([x, y + a]),
        Way::Cubic([x, y + k(a)], [x + k(a), y], [x + a, y]),
        Way::Close,
    ]
}

#[cfg(test)]
pub(super) mod tests {
    use super::{Drawing, End, Item, Stroke, Way, base64, rounded, short};
    use crate::model::export::Picture;

    pub(crate) fn sample() -> Drawing {
        let line = vec![Way::Move([0.0, 1.0]), Way::Line([9.5, 1.0])];
        let items = vec![
            Item::Clip(rounded([0.0, 0.0, 10.0, 10.0], [2.0; 4])),
            Item::Fill {
                path: rounded([1.0, 1.0, 4.0, 4.0], [0.0; 4]),
                even_odd: true,
                ink: [1.0, 0.0, 0.5, 0.25],
                says: Some("a < \"b\" & \u{1}c".into()),
            },
            Item::Release,
            Item::Stroke {
                path: line,
                stroke: Stroke {
                    width: 1.5,
                    end: End::Round,
                    dashes: vec![3.0, 2.0],
                },
                ink: [0.0, 0.0, 0.0, 1.0],
            },
            Item::Pixels {
                rect: [5.0, 5.0, 2.0, 2.0],
                picture: Picture::new(1, 1, vec![9, 9, 9, 128]).unwrap(),
            },
        ];
        Drawing::new([20.0, 10.0], items).unwrap()
    }

    #[test]
    fn che040_svg_keeps_shapes_and_escapes_text() {
        let svg = String::from_utf8(sample().svg("Orders <2026>")).unwrap();
        for part in [
            "width=\"20\" height=\"10\" viewBox=\"0 0 20 10\" role=\"graphics-document document\"",
            "<title>Orders &lt;2026&gt;</title>",
            "d=\"M1 1L5 1L5 5L1 5Z\" fill=\"#ff0080\" fill-opacity=\"0.250\" fill-rule=\"evenodd\"",
            "role=\"img\" aria-label=\"a &lt; &quot;b&quot; &amp; c\"",
            "d=\"M0 1L9.5 1\" fill=\"none\" stroke=\"#000000\" stroke-width=\"1.5\"",
            "stroke-dasharray=\"3 2\"",
            "href=\"data:image/png;base64,iVBORw0KGgo",
        ] {
            assert!(svg.contains(part), "{part}\n{svg}");
        }
        assert!(!svg.contains('\u{1}') && svg.matches("<g ").count() == 1);
        assert_eq!(svg.matches("</g>").count(), 1);
    }

    #[test]
    fn che042_a_drawing_has_limits() {
        assert!(Drawing::new([0.0, 1.0], vec![]).is_err());
        assert!(Drawing::new([f32::NAN, 1.0], vec![]).is_err());
        assert!(Drawing::new([10_001.0, 1.0], vec![]).is_err());
        let long = vec![Way::Close; 4_000_001];
        assert!(Drawing::new([1.0, 1.0], vec![Item::Clip(long)]).is_err());
        let part = Item::Pixels {
            rect: [0.0; 4],
            picture: Picture::new(1000, 1000, vec![0; 4_000_000]).unwrap(),
        };
        assert!(Drawing::new([1.0, 1.0], vec![part; 101]).is_err());
        assert_eq!(format!("{:?}", sample()), "Drawing(20 × 10)");
    }

    #[test]
    fn che040_numbers_and_letters_are_short_and_right() {
        assert_eq!(
            [1.0, 1.5, -0.001, 0.126, f32::NAN, 120.0].map(short),
            ["1", "1.5", "0", "0.13", "0", "120"]
        );
        for (bytes, letters) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
        ] {
            let mut out = String::new();
            base64(&mut out, bytes.as_bytes());
            assert_eq!(out, letters);
        }
    }
}
