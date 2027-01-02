//! Finished pages as plain data: letters, lines, areas and pictures with their places.
//!
//! All lengths are PostScript points (72 to the inch), `x` goes right and `y` goes down from the
//! upper left corner of the page.

use std::collections::BTreeMap;
use std::sync::Arc;

/// A point of a page.
pub type Point = [f64; 2];

/// How a place in a drawing becomes a place on the page: `x' = a x + c y + e`, `y' = b x + d y + f`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform(pub [f64; 6]);

impl Transform {
    /// Leaves everything where it is.
    pub const SAME: Transform = Transform([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);

    /// Moves by the given lengths.
    #[must_use]
    pub fn moved(x: f64, y: f64) -> Transform {
        Transform([1.0, 0.0, 0.0, 1.0, x, y])
    }

    /// First `self`, then `after`.
    #[must_use]
    pub fn then(&self, after: &Transform) -> Transform {
        let [a, b, c, d, e, f] = self.0;
        let [m, n, o, p, q, r] = after.0;
        Transform([
            a * m + b * o,
            a * n + b * p,
            c * m + d * o,
            c * n + d * p,
            e * m + f * o + q,
            e * n + f * p + r,
        ])
    }

    /// Where a point goes.
    #[must_use]
    pub fn apply(&self, p: Point) -> Point {
        let [a, b, c, d, e, f] = self.0;
        [a * p[0] + c * p[1] + e, b * p[0] + d * p[1] + f]
    }

    /// How much lengths grow, on average of all directions.
    #[must_use]
    pub fn scale(&self) -> f64 {
        let [a, b, c, d, ..] = self.0;
        (a * d - b * c).abs().sqrt()
    }

    /// What takes this back; nothing if it makes everything flat.
    #[must_use]
    pub fn inverse(&self) -> Option<Transform> {
        let [a, b, c, d, e, f] = self.0;
        let size = a * d - b * c;
        if size.abs() < 1e-12 || !size.is_finite() {
            return None;
        }
        let (m, n, o, p) = (d / size, -b / size, -c / size, a / size);
        Some(Transform([m, n, o, p, -(e * m + f * o), -(e * n + f * p)]))
    }
}

/// A part of an outline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Segment {
    /// Begins a new part.
    Move(Point),
    /// A straight line.
    Line(Point),
    /// A curve with two points that pull it, and its end.
    Curve(Point, Point, Point),
    /// Back to where the part began.
    Close,
}

/// An outline of one or more parts.
pub type Path = Vec<Segment>;

/// Moves every point of an outline.
#[must_use]
pub fn transformed(path: &[Segment], by: &Transform) -> Path {
    path.iter()
        .map(|s| match s {
            Segment::Move(p) => Segment::Move(by.apply(*p)),
            Segment::Line(p) => Segment::Line(by.apply(*p)),
            Segment::Curve(a, b, c) => Segment::Curve(by.apply(*a), by.apply(*b), by.apply(*c)),
            Segment::Close => Segment::Close,
        })
        .collect()
}

/// The pen of a line.
#[derive(Clone, Debug, PartialEq)]
pub struct Pen {
    /// How wide it is; 0 is the thinnest line that can be seen.
    pub width: f64,
    /// The ends: 0 cut, 1 round, 2 square.
    pub cap: u8,
    /// The corners: 0 sharp, 1 round, 2 cut.
    pub join: u8,
    /// How long a sharp corner may be, in widths of the line.
    pub miter: f64,
    /// Lengths of dashes and gaps in turn; empty for a whole line.
    pub dashes: Vec<f64>,
    /// Where in the dashes the line begins.
    pub offset: f64,
}

/// Colours that go over into each other.
#[derive(Clone, Debug, PartialEq)]
pub struct Shading {
    /// Along a line from the first point to the second, or between two circles with these centres.
    pub from: Point,
    /// The second point.
    pub to: Point,
    /// The sizes of the two circles; nothing for a line.
    pub circles: Option<[f64; 2]>,
    /// The colours with their places from 0 to 1.
    pub stops: Vec<(f64, [f32; 3])>,
    /// Whether the first and the last colour go on beyond the ends.
    pub extend: [bool; 2],
    /// How its places become places on the page.
    pub at: Transform,
}

/// What an area is filled with.
#[derive(Clone, Debug, PartialEq)]
pub enum Paint {
    /// Red, green and blue from 0 to 1.
    Color([f32; 3]),
    /// Several colours.
    Shading(Arc<Shading>),
}

/// What is drawn.
#[derive(Clone, Debug, PartialEq)]
pub enum Figure {
    /// A letter: the place of its font in [`Drawing::fonts`] and its number there.
    Letter {
        /// The place of the font in [`Drawing::fonts`].
        font: usize,
        /// The number of the letter in the font.
        code: u16,
        /// How its outline, which has the size 1 and `y` upwards, comes to the page.
        at: Transform,
    },
    /// A filled area.
    Fill {
        /// Its outline.
        path: Path,
        /// Whether parts within parts are holes, whatever their direction.
        even_odd: bool,
    },
    /// A line.
    Stroke {
        /// Its course.
        path: Path,
        /// How it is drawn.
        pen: Pen,
    },
    /// A picture file: its place in [`Drawing::pictures`]. It fills the square from 0 to 1 with `y`
    /// upwards.
    Picture {
        /// The place of the file in [`Drawing::pictures`].
        picture: usize,
        /// How the square comes to the page.
        at: Transform,
    },
}

/// A thing on a page; later ones cover earlier ones.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// What is drawn.
    pub shape: Figure,
    /// Its colour.
    pub paint: Paint,
    /// How dense it is, from 0 to 1.
    pub alpha: f32,
    /// The place in [`Page::clips`] of what cuts it.
    pub clip: Option<usize>,
    /// The mask in [`Page::masks`] that tells how much of it shows at each place.
    pub mask: Option<usize>,
    /// How its colours mix with those below it.
    pub mixing: Mixing,
    /// The group in [`Page::groups`] to which it belongs.
    pub group: Option<usize>,
}

/// Items that are drawn together as one picture, which then shows only in part. They follow each
/// other on the page, and only what covers the others counts where they overlap.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    /// How much of the whole shows, from 0 to 1.
    pub alpha: f32,
    /// The mask of the whole.
    pub mask: Option<usize>,
    /// How the whole mixes with what lies below it.
    pub mixing: Mixing,
    /// An earlier group to which this one belongs.
    pub within: Option<usize>,
}

/// How colours mix with what lies below, named and calculated as in PDF files and in CSS.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mixing {
    /// They cover it.
    #[default]
    Normal,
    /// The product of both: as inks on paper.
    Multiply,
    /// As lights on a wall.
    Screen,
    /// `Multiply` or `Screen` by what lies below.
    Overlay,
    /// The darker one.
    Darken,
    /// The lighter one.
    Lighten,
    /// What lies below becomes lighter.
    ColorDodge,
    /// What lies below becomes darker.
    ColorBurn,
    /// `Multiply` or `Screen` by the colour itself.
    HardLight,
    /// The same, but gentler.
    SoftLight,
    /// How far both are from each other.
    Difference,
    /// The same with less contrast.
    Exclusion,
    /// Only the hue changes.
    Hue,
    /// Only the saturation changes.
    Saturation,
    /// Hue and saturation change.
    Color,
    /// Only the lightness changes.
    Luminosity,
}

impl Mixing {
    /// All of them with their names in PDF files.
    pub(crate) const NAMES: [(&'static str, Mixing); 16] = [
        ("Normal", Mixing::Normal),
        ("Multiply", Mixing::Multiply),
        ("Screen", Mixing::Screen),
        ("Overlay", Mixing::Overlay),
        ("Darken", Mixing::Darken),
        ("Lighten", Mixing::Lighten),
        ("ColorDodge", Mixing::ColorDodge),
        ("ColorBurn", Mixing::ColorBurn),
        ("HardLight", Mixing::HardLight),
        ("SoftLight", Mixing::SoftLight),
        ("Difference", Mixing::Difference),
        ("Exclusion", Mixing::Exclusion),
        ("Hue", Mixing::Hue),
        ("Saturation", Mixing::Saturation),
        ("Color", Mixing::Color),
        ("Luminosity", Mixing::Luminosity),
    ];
}

/// How much shows of the items that it covers: where it has nothing, they do not show.
#[derive(Clone, Debug, PartialEq)]
pub struct Mask {
    /// What it consists of, with areas that cut it from [`Page::clips`].
    pub items: Vec<Item>,
    /// Whether its light tells how much shows, white all and black nothing; otherwise it is how
    /// little its items let through.
    pub by_light: bool,
}

/// An area that cuts what is drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct Clip {
    /// Its outline.
    pub path: Path,
    /// Whether parts within parts are holes, whatever their direction.
    pub even_odd: bool,
    /// An earlier area that cuts as well.
    pub within: Option<usize>,
}

/// Where a link leads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// A page from 1, and how far down.
    Page(i32),
    /// A name in [`Drawing::places`].
    Place(String),
    /// An address on the web.
    Address(String),
    /// Something else, in the words of a PDF file.
    Other(String),
}

/// The frame around a link.
#[derive(Clone, Debug, PartialEq)]
pub struct Border {
    /// How wide its line is.
    pub width: f64,
    /// Its colour.
    pub color: [f32; 3],
    /// How long the parts of its line and the gaps are, if it has any.
    pub dashes: Vec<f64>,
}

/// An area that leads elsewhere.
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    /// The frame around it, if the document wants one.
    pub border: Option<Border>,
    /// Left, top, right and bottom edge.
    pub area: [f64; 4],
    /// Where it leads.
    pub target: Target,
}

/// A finished page.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Page {
    /// Its width.
    pub width: f64,
    /// Its height.
    pub height: f64,
    /// What stands on it.
    pub items: Vec<Item>,
    /// The areas that cut items.
    pub clips: Vec<Clip>,
    /// What lets items show only in part.
    pub masks: Vec<Mask>,
    /// Items that show only in part as a whole.
    pub groups: Vec<Group>,
    /// The links.
    pub links: Vec<Link>,
}

/// A letter of a font.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Glyph {
    /// Its outline with the size 1 and `y` upwards.
    pub outline: Path,
    /// What it means when the text is copied; empty if that is not known.
    pub text: String,
    /// How wide it is, in sizes of the font.
    pub width: f64,
}

/// A font with the letters that the pages use.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Face {
    /// The name that the document knows it by.
    pub name: String,
    /// Its letters by their numbers.
    pub glyphs: BTreeMap<u16, Glyph>,
}

/// A picture file that the pages show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    /// The name of the file.
    pub name: String,
    /// Its content: PNG or JPEG.
    pub content: Arc<[u8]>,
}

/// A place that links lead to.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    /// The page, counted from 0.
    pub page: usize,
    /// Where on the page.
    pub at: Point,
}

/// An entry of the table of contents beside the document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// Its words.
    pub title: String,
    /// Where it leads.
    pub target: Target,
    /// How deep it lies, from 0.
    pub level: usize,
}

/// All pages of a document with what they need.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drawing {
    /// The pages in their order.
    pub pages: Vec<Page>,
    /// The fonts.
    pub fonts: Vec<Face>,
    /// The picture files.
    pub pictures: Vec<Picture>,
    /// The places that have names.
    pub places: BTreeMap<String, Place>,
    /// The table of contents beside the document.
    pub outline: Vec<Entry>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_transform_and_its_inverse_cancel() {
        let t = Transform([2.0, 1.0, -1.0, 3.0, 5.0, 7.0]);
        let p = t.inverse().unwrap().apply(t.apply([3.0, 4.0]));
        assert!((p[0] - 3.0).abs() < 1e-9 && (p[1] - 4.0).abs() < 1e-9);
        assert_eq!(
            t.then(&Transform::moved(1.0, 2.0)).apply([0.0, 0.0]),
            [6.0, 9.0]
        );
        assert!(
            Transform([1.0, 1.0, 1.0, 1.0, 0.0, 0.0])
                .inverse()
                .is_none()
        );
    }
}
