//! What a drawing is made of, and the pen that puts it on the sheet.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::Arc;

use super::grip::{Grip, Lane};
use crate::model::base::Id;

/// The most marks and the most parts of one drawing; what comes later is left out, and
/// [`Drawing::is_cut`] tells.
pub const MOST_DRAWN: usize = 40_000;
/// The farthest place of a mark from the origin, in points.
const FARTHEST: f32 = 1_000_000.0;

/// What a color means. The view takes the colors from the tokens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Tone {
    /// The color of text: outlines, connections, arrows.
    #[default]
    Ink,
    /// Less important text and lines, still readable.
    Quiet,
    /// Help lines and grids, which are not needed to understand the drawing.
    Faint,
    /// What lies below the drawing, to cover something or for text on a full color.
    Ground,
    /// One of the colors of the series, counted from 0 and again from the start after the last.
    Series(usize),
    /// A color between one of the series and [`Tone::Ink`], for a passage from one to the other.
    Toward {
        /// The color of the series, as in [`Tone::Series`].
        series: usize,
        /// How much of the ink, in percent; 100 at most.
        ink: u8,
    },
    /// Something good.
    Good,
    /// Something to look at.
    Warning,
    /// Something bad.
    Bad,
}

/// How strong a line is, in steps that the eye tells apart. The widths come from the tokens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Weight {
    /// Help lines and grids.
    Help,
    /// Axes, connections and arrows: as strong as the stems of the letters.
    #[default]
    Line,
    /// The outline of a shape.
    Outline,
    /// Lines that carry data, and wires.
    Data,
    /// What stands out.
    Strong,
}

/// The pattern of a line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Dash {
    /// Without gaps.
    #[default]
    Solid,
    /// Long strokes.
    Dashed,
    /// Dots.
    Dotted,
}

/// The end of a line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Tip {
    /// Nothing.
    #[default]
    None,
    /// A slim arrow head whose back is notched. The line ends a little before its last point, so
    /// that the head does not touch the outline there.
    Arrow,
    /// A dot around the last point, such as a joint of wires.
    Dot,
    /// A short line across, as at the ends of a measure.
    Bar,
    /// A small circle that touches the last point, such as a negation.
    Ring,
}

/// A line's color, strength, pattern and ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Stroke {
    /// Its color.
    pub tone: Tone,
    /// Its strength.
    pub weight: Weight,
    /// Its pattern.
    pub dash: Dash,
    /// The ends at its first and at its last point.
    pub tips: [Tip; 2],
}

impl Stroke {
    /// A line of a color and a strength, without gaps and arrows.
    pub fn new(tone: Tone, weight: Weight) -> Stroke {
        Stroke {
            tone,
            weight,
            ..Stroke::default()
        }
    }

    /// The same with a pattern.
    #[must_use]
    pub fn dash(mut self, dash: Dash) -> Stroke {
        self.dash = dash;
        self
    }

    /// The same with an end at its last point.
    #[must_use]
    pub fn tip(mut self, tip: Tip) -> Stroke {
        self.tips[1] = tip;
        self
    }

    /// The same with an end at its first point.
    #[must_use]
    pub fn tail(mut self, tip: Tip) -> Stroke {
        self.tips[0] = tip;
        self
    }
}

/// A color, thinned out: `share` of it over what lies below.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ink {
    /// The color.
    pub tone: Tone,
    /// How much of it, from 0 to 1.
    pub share: f32,
    /// Whether the ground shines through, so that shapes that lie over each other mix. Else the
    /// color covers what lies below it.
    pub clear: bool,
}

/// How a shape is filled and outlined.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Paint {
    /// Its area.
    pub fill: Option<Ink>,
    /// Its outline.
    pub outline: Option<Stroke>,
}

impl Paint {
    /// How much of its color the area of a node has.
    const SOFT: f32 = 0.18;

    /// A node: an area with little of a color and an outline in all of it. The outline of a node
    /// of the color of text is quiet, so that its name comes first.
    pub fn node(tone: Tone) -> Paint {
        Paint {
            fill: Some(Ink {
                tone,
                share: Paint::SOFT,
                clear: false,
            }),
            outline: Some(Stroke::new(tone, Weight::Outline)),
        }
    }

    /// An area in all of a color, without an outline.
    pub fn full(tone: Tone) -> Paint {
        Paint {
            fill: Some(Ink {
                tone,
                share: 1.0,
                clear: false,
            }),
            outline: None,
        }
    }

    /// An area with a share of a color, through which others show, without an outline.
    pub fn clear(tone: Tone, share: f32) -> Paint {
        Paint {
            fill: Some(Ink {
                tone,
                share: share.clamp(0.0, 1.0),
                clear: true,
            }),
            outline: None,
        }
    }

    /// Only an outline.
    pub fn outline(stroke: Stroke) -> Paint {
        Paint {
            fill: None,
            outline: Some(stroke),
        }
    }

    /// The same with another outline.
    #[must_use]
    pub fn with(mut self, stroke: Stroke) -> Paint {
        self.outline = Some(stroke);
        self
    }

    /// The outline over an area in the color of the ground, which covers what lies below.
    pub fn plain(stroke: Stroke) -> Paint {
        Paint::full(Tone::Ground).with(stroke)
    }
}

/// The style of a text. Two sizes are enough for a drawing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Type {
    /// Names beside lines, numbers at axes and notes.
    #[default]
    Small,
    /// The name of a node.
    Label,
    /// A name that stands out, such as a title or the middle of a mind map.
    Strong,
    /// The small size with letters of one width, for code.
    Code,
}

/// Where a text stands from its point. All but `Middle`, `Start` and `End` keep a distance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Anchor {
    /// The point is the middle of the text.
    #[default]
    Middle,
    /// The text begins at the point, which is halfway up its line, without a distance.
    Start,
    /// The text ends at the point, without a distance.
    End,
    /// Above the point.
    Above,
    /// Below the point.
    Below,
    /// To the left of the point.
    Left,
    /// To the right of the point.
    Right,
    /// Above and to the left.
    AboveLeft,
    /// Above and to the right.
    AboveRight,
    /// Below and to the left.
    BelowLeft,
    /// Below and to the right.
    BelowRight,
}

impl Anchor {
    /// The anchor of a text beside a line that runs in this direction: to its left as one walks it,
    /// or to its right.
    pub fn beside([dx, dy]: [f32; 2], left: bool) -> Anchor {
        let side = if left { [dy, -dx] } else { [-dy, dx] };
        Anchor::toward(side)
    }

    /// The anchor of a text that stands from its point in this direction; y grows downwards.
    pub fn toward([dx, dy]: [f32; 2]) -> Anchor {
        /// Below this share of the length a direction counts as straight.
        const STRAIGHT: f32 = 0.38;
        let long = dx.hypot(dy).max(f32::EPSILON);
        let sign = |v: f32| {
            if v.abs() / long < STRAIGHT {
                0
            } else if v > 0.0 {
                1
            } else {
                -1
            }
        };
        match (sign(dx), sign(dy)) {
            (0, 1) => Anchor::Below,
            (0, _) => Anchor::Above,
            (1, 0) => Anchor::Right,
            (1, -1) => Anchor::AboveRight,
            (1, _) => Anchor::BelowRight,
            (_, 0) => Anchor::Left,
            (_, -1) => Anchor::AboveLeft,
            _ => Anchor::BelowLeft,
        }
    }

    /// The box `[left, top, width, height]` of a text of this size at a point, with a distance.
    pub fn rect(self, at: [f32; 2], size: [f32; 2], gap: f32) -> [f32; 4] {
        let [x, y] = self.corner(at, size, gap);
        [x, y, size[0], size[1]]
    }

    /// The upper left corner of a text of this size at a point.
    fn corner(self, at: [f32; 2], [w, h]: [f32; 2], gap: f32) -> [f32; 2] {
        // On a slant the corner of the text is near, so the distance counts in both directions less.
        let slant = gap * 0.6;
        let [x, y] = at;
        let (left, center, right) = (x - w, x - w / 2.0, x);
        let (above, half, below) = (y - h, y - h / 2.0, y);
        match self {
            Anchor::Middle => [center, half],
            Anchor::Start => [right, half],
            Anchor::End => [left, half],
            Anchor::Above => [center, above - gap],
            Anchor::Below => [center, below + gap],
            Anchor::Left => [left - gap, half],
            Anchor::Right => [right + gap, half],
            Anchor::AboveLeft => [left - slant, above - slant],
            Anchor::AboveRight => [right + slant, above - slant],
            Anchor::BelowLeft => [left - slant, below + slant],
            Anchor::BelowRight => [right + slant, below + slant],
        }
    }
}

/// One thing on the sheet, in points.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Mark {
    /// A line through points.
    Line {
        /// Its points.
        points: Vec<[f32; 2]>,
        /// Its look.
        stroke: Stroke,
    },
    /// A closed shape.
    Outline {
        /// Its corners in order.
        points: Vec<[f32; 2]>,
        /// Its look.
        paint: Paint,
    },
    /// An area within several closed lines. What lies within two of them is a hole, within three it
    /// is filled again.
    Region {
        /// The corners of each line in order.
        rings: Vec<Vec<[f32; 2]>>,
        /// Its look.
        paint: Paint,
    },
    /// A rectangle with rounded corners, also a circle.
    Box {
        /// Left, top, width and height.
        rect: [f32; 4],
        /// The radius of its corners.
        radius: f32,
        /// Its look.
        paint: Paint,
    },
    /// A text on one line.
    Text {
        /// Left, top, width and height.
        rect: [f32; 4],
        /// What it says.
        words: String,
        /// Its style.
        style: Type,
        /// Its color.
        tone: Tone,
    },
    /// A text on one line with formulas between dollar signs.
    Formula {
        /// Left, top, width and height.
        rect: [f32; 4],
        /// What it says, with the dollar signs.
        words: String,
        /// Its style.
        style: Type,
        /// Its color.
        tone: Tone,
    },
}

/// Where a part can be hit.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Area {
    /// Left, top, width and height.
    Rect([f32; 4]),
    /// A middle and a radius.
    Disc([f32; 2], f32),
    /// Within closed lines, as in [`Mark::Region`].
    Region(Vec<Vec<[f32; 2]>>),
    /// Near a line.
    Along(Vec<[f32; 2]>),
}

impl Area {
    /// The same area at another place.
    pub(crate) fn moved(&self, by: [f32; 2]) -> Area {
        let shift = |[x, y]: [f32; 2]| [x + by[0], y + by[1]];
        let line = |points: &Vec<[f32; 2]>| points.iter().copied().map(shift).collect();
        match self {
            Area::Rect([x, y, w, h]) => Area::Rect([x + by[0], y + by[1], *w, *h]),
            Area::Disc(at, radius) => Area::Disc(shift(*at), *radius),
            Area::Region(rings) => Area::Region(rings.iter().map(line).collect()),
            Area::Along(points) => Area::Along(line(points)),
        }
    }

    /// The box around it, as left, top, width and height.
    pub fn bounds(&self) -> [f32; 4] {
        match self {
            Area::Rect(rect) => *rect,
            Area::Disc([x, y], r) => [x - r, y - r, 2.0 * r, 2.0 * r],
            Area::Region(rings) => around(rings.iter().flatten()),
            Area::Along(points) => around(points),
        }
    }

    /// How far a point is from it; 0 within.
    pub fn distance(&self, [x, y]: [f32; 2]) -> f32 {
        match self {
            Area::Rect([left, top, w, h]) => {
                let beyond = |v: f32, low: f32, long: f32| (low - v).max(v - low - long).max(0.0);
                beyond(x, *left, *w).hypot(beyond(y, *top, *h))
            }
            Area::Disc(at, r) => ((x - at[0]).hypot(y - at[1]) - r).max(0.0),
            Area::Region(rings) => {
                if within(rings, [x, y]) {
                    return 0.0;
                }
                let sides = rings.iter().flat_map(|ring| {
                    let next = ring.iter().cycle().skip(1);
                    ring.iter().zip(next)
                });
                let near = sides.map(|(a, b)| from_segment([x, y], *a, *b));
                near.fold(f32::INFINITY, f32::min)
            }
            Area::Along(points) => {
                let near = points.windows(2).map(|p| from_segment([x, y], p[0], p[1]));
                near.fold(f32::INFINITY, f32::min)
            }
        }
    }
}

/// Whether a point is within an odd number of closed lines.
fn within(rings: &[Vec<[f32; 2]>], [x, y]: [f32; 2]) -> bool {
    let mut inside = false;
    for ring in rings {
        for (a, b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
            if (a[1] > y) != (b[1] > y) && x < a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
                inside = !inside;
            }
        }
    }
    inside
}

/// How far a point is from the straight line between two others.
pub(super) fn from_segment([x, y]: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let [dx, dy] = [b[0] - a[0], b[1] - a[1]];
    let long = dx * dx + dy * dy;
    let share = if long > 0.0 {
        (((x - a[0]) * dx + (y - a[1]) * dy) / long).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (x - a[0] - dx * share).hypot(y - a[1] - dy * share)
}

fn around<'p>(points: impl IntoIterator<Item = &'p [f32; 2]>) -> [f32; 4] {
    let mut points = points.into_iter();
    let Some(&[x, y]) = points.next() else {
        return [0.0; 4];
    };
    let whole = points.fold([x, y, x, y], |b, p| {
        [
            b[0].min(p[0]),
            b[1].min(p[1]),
            b[2].max(p[0]),
            b[3].max(p[1]),
        ]
    });
    [whole[0], whole[1], whole[2] - whole[0], whole[3] - whole[1]]
}

/// Something that the user can select and that assistive technology names.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    /// Its identity, unique in the drawing.
    pub id: Id,
    /// Its name.
    pub name: String,
    /// What else there is to say about it, as a sentence or a few words; may be empty.
    pub detail: String,
    /// Where it is hit.
    pub area: Area,
}

/// The distances of a drawing, from the tokens of the view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spacing {
    /// Between a line and its text.
    pub control: f32,
    /// Between the edge of a node and its name.
    pub related: f32,
    /// Between things that stand beside each other.
    pub group: f32,
    /// Between nodes that lines connect.
    pub section: f32,
    /// The least height of a node with a name.
    pub node: f32,
}

impl Default for Spacing {
    /// The neutral distances of `Design`.
    fn default() -> Spacing {
        Spacing {
            control: 4.0,
            related: 8.0,
            group: 16.0,
            section: 48.0,
            node: 32.0,
        }
    }
}

/// How large a text is, in a style.
type Measure<'a> = &'a dyn Fn(&str, Type) -> [f32; 2];
/// How a text of the library is said in the language of the user, from its English form.
type Say<'a> = &'a dyn Fn(&str) -> String;
/// How a number is written, with at most so many decimals.
type Number<'a> = &'a dyn Fn(f64, usize) -> String;

/// The width of a text with formulas, and how far it reaches above and below its baseline.
type MeasureFormula<'a> = &'a dyn Fn(&str, Type) -> [f32; 3];

/// Data that can be drawn.
pub trait Picture {
    /// Puts the drawing on the sheet. The origin is free; the view finds the bounds. The same data
    /// give the same drawing.
    fn sketch(&self, pen: &mut Sketch<'_>);
}

/// The pen for one drawing. What is drawn later lies above.
pub struct Sketch<'a> {
    measure: Measure<'a>,
    number: Number<'a>,
    say: Option<Say<'a>>,
    formulas: Option<MeasureFormula<'a>>,
    named: bool,
    spacing: Spacing,
    marks: Vec<Mark>,
    parts: Vec<Part>,
    summary: String,
    room: Option<f32>,
    /// Whether the kind asked for the room, so that it draws anew when this changes.
    follows: Cell<bool>,
    cut: bool,
    grips: BTreeMap<Id, Grip>,
    lands: BTreeMap<Id, Area>,
}

impl<'a> Sketch<'a> {
    /// An empty sheet; `measure` tells how large a text is, `number` writes a number with at most so
    /// many decimals in the language of the user.
    pub fn new(measure: Measure<'a>, number: Number<'a>, spacing: Spacing) -> Sketch<'a> {
        Sketch {
            measure,
            number,
            say: None,
            formulas: None,
            named: false,
            spacing,
            marks: Vec::new(),
            parts: Vec::new(),
            summary: String::new(),
            room: None,
            follows: Cell::new(false),
            cut: false,
            grips: BTreeMap::new(),
            lands: BTreeMap::new(),
        }
    }

    /// The same for a pane with room for a drawing of this width.
    #[must_use]
    pub fn within(mut self, width: f32) -> Sketch<'a> {
        self.room = Some(width);
        self
    }

    /// The width that the pane has room for, for kinds that can continue in further rows. Such a
    /// drawing is made anew when the pane changes its width.
    pub fn room(&self) -> Option<f32> {
        self.follows.set(true);
        self.room
    }

    /// The same with a way to say the texts of the library in another language.
    #[must_use]
    pub fn say(mut self, say: Say<'a>) -> Sketch<'a> {
        self.say = Some(say);
        self
    }

    /// The same with a way to measure texts with formulas. Without it they are texts as they are
    /// written.
    #[must_use]
    pub fn formulas(mut self, measure: MeasureFormula<'a>) -> Sketch<'a> {
        self.formulas = Some(measure);
        self
    }

    /// A text of the library in the language of the user. `english` is its English form, with places
    /// such as `{name}` that are filled in; `DrawingMessages` has the others. A text of the host does
    /// not go through this.
    pub fn words(&self, english: &str, values: &[(&str, &str)]) -> String {
        let said = self.say.map(|say| say(english));
        let mut rest = said.as_deref().unwrap_or(english);
        let mut out = String::with_capacity(rest.len());
        while let Some(open) = rest.find('{') {
            out.push_str(&rest[..open]);
            rest = &rest[open..];
            let known = values.iter().find_map(|(name, value)| {
                let after = rest[1..].strip_prefix(name)?.strip_prefix('}')?;
                Some((*value, after))
            });
            if let Some((value, after)) = known {
                out.push_str(value);
                rest = after;
            } else {
                out.push('{');
                rest = &rest[1..];
            }
        }
        out.push_str(rest);
        out
    }

    /// Says what the drawing shows, in one sentence, such as the number of its nodes. The view shows
    /// it where nothing is selected.
    pub fn summarize(&mut self, words: impl Into<String>) {
        self.summary = words.into();
    }

    /// The distances to use.
    pub fn spacing(&self) -> Spacing {
        self.spacing
    }

    /// The width and height of a text on one line.
    pub fn measure(&self, words: &str, style: Type) -> [f32; 2] {
        (self.measure)(words, style)
    }

    /// A number with at most so many decimals, as the user writes it.
    pub fn number(&self, value: f64, decimals: usize) -> String {
        (self.number)(value, decimals)
    }

    fn put(&mut self, mark: Mark, places: &[[f32; 2]]) {
        let there = |v: &f32| v.is_finite() && v.abs() <= FARTHEST;
        if self.marks.len() >= MOST_DRAWN || !places.iter().flatten().all(there) {
            self.cut = true;
        } else {
            self.marks.push(mark);
        }
    }

    /// A line through points; fewer than two draw nothing.
    pub fn line(&mut self, points: impl Into<Vec<[f32; 2]>>, stroke: Stroke) {
        let points = points.into();
        if points.len() > 1 {
            let places = points.clone();
            self.put(Mark::Line { points, stroke }, &places);
        }
    }

    /// A closed shape with these corners; fewer than three draw nothing.
    pub fn shape(&mut self, points: impl Into<Vec<[f32; 2]>>, paint: Paint) {
        let points = points.into();
        if points.len() > 2 {
            let places = points.clone();
            self.put(Mark::Outline { points, paint }, &places);
        }
    }

    /// An area within several closed lines, with holes where two of them lie over each other.
    pub fn region(&mut self, rings: Vec<Vec<[f32; 2]>>, paint: Paint) {
        let rings: Vec<_> = rings.into_iter().filter(|ring| ring.len() > 2).collect();
        if !rings.is_empty() {
            let places: Vec<_> = rings.iter().flatten().copied().collect();
            self.put(Mark::Region { rings, paint }, &places);
        }
    }

    /// A rectangle `[left, top, width, height]` with rounded corners.
    pub fn rect(&mut self, rect: [f32; 4], radius: f32, paint: Paint) {
        let [x, y, w, h] = rect;
        if w >= 0.0 && h >= 0.0 {
            let radius = radius.clamp(0.0, w.min(h) / 2.0);
            let mark = Mark::Box {
                rect,
                radius,
                paint,
            };
            self.put(mark, &[[x, y], [x + w, y + h]]);
        }
    }

    /// A circle.
    pub fn circle(&mut self, [x, y]: [f32; 2], radius: f32, paint: Paint) {
        let side = 2.0 * radius;
        self.rect([x - radius, y - radius, side, side], radius, paint);
    }

    /// A text on one line, and the box `[left, top, width, height]` that it takes.
    pub fn text(
        &mut self,
        at: [f32; 2],
        anchor: Anchor,
        words: &str,
        style: Type,
        tone: Tone,
    ) -> [f32; 4] {
        let size = self.measure(words, style);
        let [x, y] = anchor.corner(at, size, self.spacing.control);
        let rect = [x, y, size[0], size[1]];
        if !words.is_empty() {
            let mark = Mark::Text {
                rect,
                words: words.to_owned(),
                style,
                tone,
            };
            self.put(mark, &[[x, y], [x + size[0], y + size[1]]]);
        }
        rect
    }

    /// The width of a text without formulas, and how far it reaches above and below its baseline.
    pub fn measure_line(&self, words: &str, style: Type) -> [f32; 3] {
        /// Where the baseline of a line of text is, as a share of its height.
        const BASELINE: f32 = 0.74;
        let [w, h] = self.measure(words, style);
        [w, h * BASELINE, h * (1.0 - BASELINE)]
    }

    /// The same for a text with formulas between dollar signs, so that texts beside each other can
    /// stand on one line.
    pub fn measure_formula(&self, words: &str, style: Type) -> [f32; 3] {
        match self.formulas {
            Some(measure) => measure(words, style),
            None => self.measure_line(words, style),
        }
    }

    /// Like [`Self::text`] for a text with formulas between dollar signs. A kind of drawing uses it
    /// only where its host asks for formulas, because a name may hold amounts in dollars.
    pub fn formula(
        &mut self,
        at: [f32; 2],
        anchor: Anchor,
        words: &str,
        style: Type,
        tone: Tone,
    ) -> [f32; 4] {
        let [w, above, below] = self.measure_formula(words, style);
        let [x, y] = anchor.corner(at, [w, above + below], self.spacing.control);
        self.formula_on_line([x, y + above], words, style, tone)
    }

    /// The same where the text begins at a point of its baseline.
    pub fn formula_on_line(
        &mut self,
        [x, baseline]: [f32; 2],
        words: &str,
        style: Type,
        tone: Tone,
    ) -> [f32; 4] {
        let [w, above, below] = self.measure_formula(words, style);
        let rect = [x, baseline - above, w, above + below];
        if !words.is_empty() {
            let mark = Mark::Formula {
                rect,
                words: words.to_owned(),
                style,
                tone,
            };
            self.put(mark, &[[x, baseline - above], [x + w, baseline + below]]);
        }
        rect
    }

    /// Says that the names and details of the parts and the summary have formulas between dollar
    /// signs. The view then shows them as formulas, and a voice reads them in words.
    pub fn formulas_in_names(&mut self) {
        self.named = true;
    }

    /// Names a part of the drawing that the user can select. Parts are read in the order in which
    /// they come. Of several under the pointer the smallest one is hit, but a line only where no
    /// other is.
    pub fn part(
        &mut self,
        id: &Id,
        name: impl Into<String>,
        detail: impl Into<String>,
        area: Area,
    ) {
        if self.parts.len() >= MOST_DRAWN {
            self.cut = true;
            return;
        }
        self.parts.push(Part {
            id: id.clone(),
            name: name.into(),
            detail: detail.into(),
            area,
        });
    }

    /// Says that the user can drag this part where the view allows it (`edit-beside`). `unit` is how
    /// many points one unit of its place has across and down, such as the width of a column, and
    /// `step` the part of a unit in which it moves. The view tells the host how far it went, in units.
    /// A size that is no number above 0 leaves it where it is.
    pub fn movable(&mut self, id: &Id, unit: [f32; 2], step: f32) {
        self.movable_by(id, unit, [step; 2]);
    }

    /// The same with steps of another size up and down than to the side.
    pub(super) fn movable_by(&mut self, id: &Id, unit: [f32; 2], step: [f32; 2]) {
        let good = |v: f32| v.is_finite() && v > 0.0;
        if unit.into_iter().chain(step).all(good) {
            self.grips.insert(id.clone(), Grip::Even { unit, step });
        }
    }

    /// The same for a part at a column and a row that do not stand equally far apart.
    pub(super) fn movable_between(&mut self, id: &Id, from: [f32; 2], lines: &Arc<[Lane; 2]>) {
        let lines = Arc::clone(lines);
        self.grips.insert(id.clone(), Grip::Lines { from, lines });
    }

    /// Says that the user can drag this part onto one of some others where the view allows it, such as an
    /// entry into another set (`drag-parts`). The view tells the host which one it was. Without another
    /// part it stays where it is.
    pub fn movable_onto(&mut self, id: &Id, others: impl Into<Arc<[Id]>>) {
        self.movable_onto_most(id, &others.into(), Vec::new());
    }

    /// The same for many parts that share their list, each without those that `but` holds.
    pub(super) fn movable_onto_most(
        &mut self,
        id: &Id,
        others: &Arc<[Id]>,
        but: Vec<Range<usize>>,
    ) {
        let grip = Grip::Onto(Arc::clone(others), but);
        if grip.targets().next().is_some() {
            self.grips.insert(id.clone(), grip);
        }
    }

    /// Where what is dropped lands on a part, if that is more than the part itself.
    pub(super) fn lands(&mut self, id: &Id, area: Area) {
        self.lands.insert(id.clone(), area);
    }

    /// The finished drawing, moved so that it begins at 0 in both directions.
    pub fn finish(mut self) -> Drawing {
        let mut bounds: Option<[f32; 4]> = None;
        for mark in &self.marks {
            let [x, y, w, h] = match mark {
                Mark::Line { points, .. } | Mark::Outline { points, .. } => around(points),
                Mark::Region { rings, .. } => around(rings.iter().flatten()),
                Mark::Box { rect, .. } | Mark::Text { rect, .. } | Mark::Formula { rect, .. } => {
                    *rect
                }
            };
            let own = [x, y, x + w, y + h];
            bounds = Some(bounds.map_or(own, |b| {
                [
                    b[0].min(own[0]),
                    b[1].min(own[1]),
                    b[2].max(own[2]),
                    b[3].max(own[3]),
                ]
            }));
        }
        let [x0, y0, x1, y1] = bounds.unwrap_or_default();
        let shift = |p: &mut [f32; 2]| *p = [p[0] - x0, p[1] - y0];
        let slide = |r: &mut [f32; 4]| *r = [r[0] - x0, r[1] - y0, r[2], r[3]];
        for mark in &mut self.marks {
            match mark {
                Mark::Line { points, .. } | Mark::Outline { points, .. } => {
                    points.iter_mut().for_each(shift);
                }
                Mark::Region { rings, .. } => rings.iter_mut().flatten().for_each(shift),
                Mark::Box { rect, .. } | Mark::Text { rect, .. } | Mark::Formula { rect, .. } => {
                    slide(rect)
                }
            }
        }
        for part in &mut self.parts {
            match &mut part.area {
                Area::Rect(rect) => slide(rect),
                Area::Disc(at, _) => shift(at),
                Area::Region(rings) => rings.iter_mut().flatten().for_each(shift),
                Area::Along(points) => points.iter_mut().for_each(shift),
            }
        }
        Drawing {
            marks: self.marks,
            parts: self.parts,
            summary: self.summary,
            follows: self.follows.get(),
            size: [x1 - x0, y1 - y0],
            origin: [x0, y0],
            grips: self.grips,
            lands: {
                let moved = |(id, area): (Id, Area)| (id, area.moved([-x0, -y0]));
                self.lands.into_iter().map(moved).collect()
            },
            cut: self.cut,
            named: self.named,
        }
    }
}

/// A finished drawing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drawing {
    marks: Vec<Mark>,
    parts: Vec<Part>,
    summary: String,
    follows: bool,
    size: [f32; 2],
    /// Where the pen had the point that is 0 now.
    origin: [f32; 2],
    grips: BTreeMap<Id, Grip>,
    lands: BTreeMap<Id, Area>,
    cut: bool,
    named: bool,
}

impl Drawing {
    /// What is drawn, from below to above.
    pub fn marks(&self) -> &[Mark] {
        &self.marks
    }

    /// What can be selected, in the order in which it is read.
    pub fn parts(&self) -> &[Part] {
        &self.parts
    }

    /// What it shows, in one sentence.
    pub fn summary(&self) -> &str {
        &self.summary
    }

    /// Whether it depends on the room that the pane has.
    pub fn follows_room(&self) -> bool {
        self.follows
    }

    /// Its width and height.
    pub fn size(&self) -> [f32; 2] {
        self.size
    }

    /// Whether the user can drag this part.
    pub fn is_movable(&self, id: &Id) -> bool {
        self.grips.contains_key(id)
    }

    /// How a part moves, if it does.
    pub(crate) fn grip(&self, id: &Id) -> Option<&Grip> {
        self.grips.get(id)
    }

    /// The parts onto which the user can drag this one.
    pub fn targets(&self, id: &Id) -> impl Iterator<Item = &Id> {
        self.grips.get(id).into_iter().flat_map(Grip::targets)
    }

    /// Where what is dropped lands on a part.
    pub(crate) fn landing<'a>(&'a self, part: &'a Part) -> &'a Area {
        self.lands.get(&part.id).unwrap_or(&part.area)
    }

    /// Where the pen had the point that is 0 in the drawing.
    pub(crate) fn origin(&self) -> [f32; 2] {
        self.origin
    }

    /// Whether something was left out, because there was too much of it or its place was not a
    /// number.
    pub fn is_cut(&self) -> bool {
        self.cut
    }

    /// Whether names, details and the summary have formulas between dollar signs.
    pub fn has_formulas_in_names(&self) -> bool {
        self.named
    }

    /// The part at a point, or the nearest one within `reach`.
    pub fn hit(&self, at: [f32; 2], reach: f32) -> Option<usize> {
        let far = |n: usize| self.parts[n].area.distance(at);
        let line = |n: usize| matches!(self.parts[n].area, Area::Along(_));
        let size = |n: usize| {
            let [_, _, w, h] = self.parts[n].area.bounds();
            w * h
        };
        let within = (0..self.parts.len())
            .rev()
            .filter(|n| !line(*n) && far(*n) <= 0.0);
        if let Some(found) = within.min_by(|a, b| size(*a).total_cmp(&size(*b))) {
            return Some(found);
        }
        let near = (0..self.parts.len()).filter(|n| far(*n) <= reach);
        near.min_by(|a, b| far(*a).total_cmp(&far(*b)))
    }
}
