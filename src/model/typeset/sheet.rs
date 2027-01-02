//! A finished page as what a view draws: cut areas, letters with their outlines and lines of text
//! to select.

use std::sync::Arc;

use rune_kit_extended_tex::drawing::{
    Drawing, Item, Link, Mixing, Page, Paint, Path, Pen, Segment, Shading, Shape, Transform,
    transformed,
};

use super::cut::{Point, Region, bounds};
use super::mask::{Masks, Piece, light};
use super::mixing::mixed;
use super::outline::{area, covered, disc, path_of};

/// How many circles stand for colours that go over into each other between two circles.
const RINGS: u32 = 64;
/// How many steps stand for the way from one colour to the next.
const COLOR_STEPS: u32 = 8;
/// How many steps stand for a mask over an area that goes from colour to colour.
const BANDS: u32 = 32;
/// Places that lie beside an edge by less are within it, in points.
const AIR: f64 = 0.05;

/// The outline of a letter, with the size 1 and `y` downwards.
pub(crate) type Letter = Arc<[Segment]>;

/// A thing to draw; later ones cover earlier ones.
#[derive(Clone, Debug)]
pub(crate) enum Mark {
    Letter {
        outline: Letter,
        /// The font and the letter, and how the outline lies: the same for letters that look alike.
        key: (usize, u16),
        shape: [f64; 4],
        at: Point,
        color: [f32; 4],
    },
    Area {
        path: Arc<[Segment]>,
        even_odd: bool,
        color: [f32; 4],
    },
    /// Colours along a line from the first point to the second.
    Blend {
        path: Arc<[Segment]>,
        even_odd: bool,
        from: Point,
        to: Point,
        stops: Arc<[(f32, [f32; 4])]>,
    },
    Line {
        path: Arc<[Segment]>,
        pen: Pen,
        color: [f32; 4],
    },
    Picture {
        content: Arc<[u8]>,
        name: String,
        at: Transform,
        alpha: f32,
        /// Left, top, right and bottom of what shows of it.
        cut: Option<[f64; 4]>,
    },
}

/// Text in one line, to select and to read out.
#[derive(Clone, Debug, PartialEq)]
pub struct SheetLine {
    /// Its words.
    pub text: String,
    /// Left, top, right and bottom edge in points.
    pub area: [f64; 4],
}

/// A finished page, ready to draw at any size.
#[derive(Clone, Debug)]
pub struct Sheet {
    width: f64,
    height: f64,
    pub(crate) marks: Arc<[Mark]>,
    lines: Arc<[SheetLine]>,
    links: Arc<[Link]>,
}

impl Sheet {
    /// The pages of a document.
    #[must_use]
    pub fn all(drawing: &Drawing) -> Vec<Sheet> {
        super::cut::begin();
        let mut maker = Maker {
            drawing,
            letters: std::collections::HashMap::new(),
        };
        drawing.pages.iter().map(|page| maker.sheet(page)).collect()
    }

    /// Its width in points.
    #[must_use]
    pub fn width(&self) -> f64 {
        self.width
    }

    /// Its height in points.
    #[must_use]
    pub fn height(&self) -> f64 {
        self.height
    }

    /// Its lines of text in the order in which they were set.
    #[must_use]
    pub fn lines(&self) -> &[SheetLine] {
        &self.lines
    }

    /// Its links.
    #[must_use]
    pub fn links(&self) -> &[Link] {
        &self.links
    }

    /// All of its text, each line on one of its own.
    #[must_use]
    pub fn text(&self) -> String {
        let lines: Vec<&str> = self.lines.iter().map(|l| l.text.as_str()).collect();
        lines.join("\n")
    }

    /// Whether both are the same page of the same run.
    pub(crate) fn same(&self, other: &Sheet) -> bool {
        Arc::ptr_eq(&self.marks, &other.marks)
    }
}

/// What cuts a thing: the area and, if it is one, the rectangle.
struct Cut {
    region: Region,
    bounds: [f64; 4],
    is_rect: bool,
}

struct Maker<'a> {
    drawing: &'a Drawing,
    letters: std::collections::HashMap<(usize, u16), Option<Letter>>,
}

fn contains(outer: [f64; 4], inner: [f64; 4]) -> bool {
    inner[0] >= outer[0] - AIR
        && inner[1] >= outer[1] - AIR
        && inner[2] <= outer[2] + AIR
        && inner[3] <= outer[3] + AIR
}

fn apart(a: [f64; 4], b: [f64; 4]) -> bool {
    a[0] > b[2] || b[0] > a[2] || a[1] > b[3] || b[1] > a[3]
}

/// The bounds of an outline with the points that pull its curves.
fn reach(path: &[Segment]) -> Option<[f64; 4]> {
    bounds(path.iter().flat_map(|s| match s {
        Segment::Move(p) | Segment::Line(p) => [*p; 3],
        Segment::Curve(a, b, c) => [*a, *b, *c],
        Segment::Close => [[f64::NAN; 2]; 3],
    }))
}

fn with_alpha([r, g, b]: [f32; 3], a: f32) -> [f32; 4] {
    [r, g, b, a]
}

impl Maker<'_> {
    fn sheet(&mut self, page: &Page) -> Sheet {
        let paper = [0.0, 0.0, page.width, page.height];
        let cuts = self.cuts(page, paper);
        let mut marks = Vec::with_capacity(page.items.len());
        let mut text = Text::default();
        let masks = Masks::new(page);
        // How many marks lay below each group when it began.
        let mut begins = vec![None; page.groups.len()];
        for (i, item) in page.items.iter().enumerate() {
            if masks.is_plain(item) {
                let cut = item.clip.and_then(|i| cuts.get(i));
                self.item(item, cut, &mut marks, &mut text);
            } else {
                for (n, _) in masks.groups(item) {
                    begins[n].get_or_insert(marks.len());
                }
                let begin = |n: usize| begins[n].unwrap_or(0);
                self.partly(i, page, (&masks, &cuts, &begin), &mut marks, &mut text);
            }
        }
        text.end();
        marks.extend(page.links.iter().filter_map(frame));
        Sheet {
            width: page.width,
            height: page.height,
            marks: marks.into(),
            lines: text.lines.into(),
            links: page.links.clone().into(),
        }
    }

    fn cuts(&self, page: &Page, paper: [f64; 4]) -> Vec<Cut> {
        let mut cuts: Vec<Cut> = Vec::with_capacity(page.clips.len());
        for clip in &page.clips {
            let mut region = area(&clip.path, &Transform::SAME, clip.even_odd);
            if let Some(outer) = clip.within.and_then(|i| cuts.get(i)) {
                let inside = (region.bounds()).is_some_and(|b| contains(outer.bounds, b));
                if !(outer.is_rect && inside) {
                    region = region.within(&outer.region);
                }
            }
            let bounds = region.bounds().unwrap_or([0.0; 4]);
            cuts.push(Cut {
                is_rect: region.rect().is_some(),
                bounds: [
                    bounds[0].max(paper[0]),
                    bounds[1].max(paper[1]),
                    bounds[2].min(paper[2]),
                    bounds[3].min(paper[3]),
                ],
                region,
            });
        }
        cuts
    }

    fn letter(&mut self, font: usize, code: u16) -> Option<Letter> {
        let drawing = self.drawing;
        let letter = self.letters.entry((font, code)).or_insert_with(|| {
            let glyph = drawing.fonts.get(font)?.glyphs.get(&code)?;
            let down = Transform([1.0, 0.0, 0.0, -1.0, 0.0, 0.0]);
            Some(transformed(&glyph.outline, &down).into())
        });
        letter.clone()
    }

    /// The area of an item, cut by its clip. A picture has none.
    fn area(&self, item: &Item, cuts: &[Cut]) -> Option<Region> {
        let region = match &item.shape {
            Shape::Letter { font, code, at } => {
                let glyph = self.drawing.fonts.get(*font)?.glyphs.get(code)?;
                area(&glyph.outline, at, false)
            }
            Shape::Fill { path, even_odd } => area(path, &Transform::SAME, *even_odd),
            Shape::Stroke { path, pen } => {
                let mut pen = pen.clone();
                pen.width = pen.width.max(0.2);
                covered(path, &pen)
            }
            Shape::Picture { .. } => return None,
        };
        let cut = item.clip.and_then(|i| cuts.get(i));
        Some(cut.map_or(region.clone(), |cut| region.within(&cut.region)))
    }

    /// An item that has a mask, belongs to a group or mixes with what lies below it.
    fn partly(
        &mut self,
        number: usize,
        page: &Page,
        (masks, cuts, begin): (&Masks, &[Cut], &dyn Fn(usize) -> usize),
        marks: &mut Vec<Mark>,
        text: &mut Text,
    ) {
        let item = &page.items[number];
        let cut = item.clip.and_then(|i| cuts.get(i));
        if let Shape::Picture { at, .. } = &item.shape {
            // A picture shows alike everywhere, as much as its middle.
            let share = masks.share_at(item, at.apply([0.5, 0.5]), &|i| self.area(i, cuts));
            let item = Item {
                alpha: masks.alpha(item) * share,
                ..item.clone()
            };
            self.item(&item, cut, marks, text);
            return;
        }
        if let Shape::Letter { font, code, at } = &item.shape
            && let Some(glyph) = (self.drawing.fonts.get(*font)).and_then(|f| f.glyphs.get(code))
        {
            text.add(&glyph.text, glyph.width, at);
        }
        let (mixing, group) = masks.mixing(item);
        for piece in masks.pieces(number, &|i| self.area(i, cuts)) {
            let Paint::Color(color) = &item.paint else {
                paint(&piece, &item.paint, marks);
                continue;
            };
            if mixing == Mixing::Normal {
                paint(&piece, &item.paint, marks);
                continue;
            }
            let count = group.map_or(marks.len(), begin);
            for (region, color) in mixed(&piece.region, *color, mixing, &marks[..count]) {
                let piece = Piece {
                    region,
                    ..piece.clone()
                };
                paint(&piece, &Paint::Color(color), marks);
            }
        }
    }

    fn item(&mut self, item: &Item, cut: Option<&Cut>, marks: &mut Vec<Mark>, text: &mut Text) {
        let plain = match &item.paint {
            Paint::Color(c) => Some(with_alpha(*c, item.alpha)),
            Paint::Shading(_) => None,
        };
        match &item.shape {
            Shape::Letter { font, code, at } => {
                let Some(outline) = self.letter(*font, *code) else {
                    return;
                };
                let glyph = self.drawing.fonts[*font].glyphs.get(code);
                if let Some(glyph) = glyph {
                    text.add(&glyph.text, glyph.width, at);
                }
                if item.alpha <= 0.0 || outline.is_empty() {
                    return;
                }
                // The outline has `y` downwards here.
                let [a, b, c, d, x, y] = at.0;
                let upright = Transform([a, b, -c, -d, x, y]);
                let within = cut.is_none_or(|cut| {
                    let own = reach(&transformed(&outline, &upright));
                    own.is_none_or(|own| cut.is_rect && contains(cut.bounds, own))
                });
                match plain {
                    Some(color) if within => marks.push(Mark::Letter {
                        outline,
                        key: (*font, *code),
                        shape: [a, b, -c, -d],
                        at: [x, y],
                        color,
                    }),
                    _ => self.fill(&transformed(&outline, &upright), false, item, cut, marks),
                }
            }
            Shape::Fill { path, even_odd } => self.fill(path, *even_odd, item, cut, marks),
            Shape::Stroke { path, pen } => {
                let air = pen.width * pen.miter.max(1.0) / 2.0;
                let own = reach(path).map(|[l, t, r, b]| [l - air, t - air, r + air, b + air]);
                let Some(own) = own else { return };
                if cut.is_some_and(|cut| apart(cut.bounds, own)) {
                    return;
                }
                let within = cut.is_none_or(|cut| cut.is_rect && contains(cut.bounds, own));
                if let (Some(color), true) = (plain, within) {
                    marks.push(Mark::Line {
                        path: path.clone().into(),
                        pen: pen.clone(),
                        color,
                    });
                    return;
                }
                // The thinnest line has a width of its own once it is an area.
                let mut pen = pen.clone();
                pen.width = pen.width.max(0.2);
                self.paint(&covered(path, &pen), item, cut, marks);
            }
            Shape::Picture { picture, at } => {
                let Some(picture) = self.drawing.pictures.get(*picture) else {
                    return;
                };
                marks.push(Mark::Picture {
                    content: Arc::clone(&picture.content),
                    name: picture.name.clone(),
                    at: *at,
                    alpha: item.alpha,
                    cut: cut.map(|cut| cut.bounds),
                });
            }
        }
    }

    fn fill(
        &self,
        path: &Path,
        even_odd: bool,
        item: &Item,
        cut: Option<&Cut>,
        marks: &mut Vec<Mark>,
    ) {
        let Some(own) = reach(path) else { return };
        if cut.is_some_and(|cut| apart(cut.bounds, own)) {
            return;
        }
        let within = cut.is_none_or(|cut| cut.is_rect && contains(cut.bounds, own));
        match &item.paint {
            Paint::Color(c) if within => marks.push(Mark::Area {
                path: path.clone().into(),
                even_odd,
                color: with_alpha(*c, item.alpha),
            }),
            _ => {
                let region = area(path, &Transform::SAME, even_odd);
                self.paint(&region, item, if within { None } else { cut }, marks);
            }
        }
    }

    /// Paints an area with straight edges.
    fn paint(&self, region: &Region, item: &Item, cut: Option<&Cut>, marks: &mut Vec<Mark>) {
        let region = match cut {
            Some(cut) => region.within(&cut.region),
            None => region.clone(),
        };
        if region.parts.is_empty() {
            return;
        }
        let piece = Piece {
            region,
            share: item.alpha,
            shade: None,
        };
        paint(&piece, &item.paint, marks);
    }
}

/// The frame that a document wants around a link.
fn frame(link: &Link) -> Option<Mark> {
    let border = link.border.as_ref()?;
    let [l, t, r, b] = link.area;
    Some(Mark::Line {
        path: vec![
            Segment::Move([l, t]),
            Segment::Line([r, t]),
            Segment::Line([r, b]),
            Segment::Line([l, b]),
            Segment::Close,
        ]
        .into(),
        pen: Pen {
            width: border.width,
            cap: 0,
            join: 0,
            miter: 10.0,
            dashes: border.dashes.clone(),
            offset: 0.0,
        },
        color: with_alpha(border.color, 1.0),
    })
}

/// Colours with how much shows of them, at their places from 0 to 1.
type Stops = Vec<(f64, [f32; 4])>;

/// Paints a piece of an area.
fn paint(piece: &Piece, paint: &Paint, marks: &mut Vec<Mark>) {
    let Piece {
        region,
        share,
        shade: mask,
    } = piece;
    match (paint, mask) {
        (Paint::Color(c), None) => marks.push(Mark::Area {
            path: path_of(region).into(),
            even_odd: region.even_odd,
            color: with_alpha(*c, *share),
        }),
        (Paint::Color(c), Some(mask)) => {
            let stops = mask.stops.iter();
            let stops = stops.map(|(t, m)| (*t, with_alpha(*c, share * light(*m))));
            shade(region, mask, &stops.collect(), marks);
        }
        (Paint::Shading(s), None) => shade(region, s, &with_share(s, *share), marks),
        (Paint::Shading(s), Some(mask)) => {
            // One of both goes in steps.
            for (part, light) in bands(region, mask) {
                shade(&part, s, &with_share(s, share * light), marks);
            }
        }
    }
}

fn with_share(shading: &Shading, share: f32) -> Stops {
    let stops = shading.stops.iter();
    stops.map(|(t, c)| (*t, with_alpha(*c, share))).collect()
}

/// An area in parts, each with how light a shading is there.
fn bands(region: &Region, shading: &Shading) -> Vec<(Region, f32)> {
    let stops = with_share(shading, 1.0);
    let light_of = |[r, g, b, _]: [f32; 4]| light([r, g, b]);
    let mut marks = Vec::new();
    if let Some(sizes) = shading.circles {
        // Rings that do not cover each other.
        let clear = stops
            .iter()
            .map(|(t, [r, g, b, _])| (*t, [*r, *g, *b, 0.5]));
        rings(region, shading, sizes, &clear.collect(), &mut marks);
        let parts = marks.into_iter().filter_map(|m| match m {
            Mark::Area {
                path,
                even_odd,
                color,
            } => Some((area(&path, &Transform::SAME, even_odd), light_of(color))),
            _ => None,
        });
        return parts.collect();
    }
    let (from, to) = (shading.at.apply(shading.from), shading.at.apply(shading.to));
    let along = [to[0] - from[0], to[1] - from[1]];
    let long = along[0].hypot(along[1]);
    if long < 1e-9 {
        return Vec::new();
    }
    let (first, last) = (stops[0].0, stops[stops.len() - 1].0);
    let far = region.bounds().map_or(0.0, |[l, t, r, b]| {
        (r - l) + (b - t) + (from[0] - l).abs() + (from[1] - t).abs() + long
    });
    let corner = |t: f64, side: f64| {
        [
            from[0] + t * along[0] - side * along[1] / long,
            from[1] + t * along[1] + side * along[0] / long,
        ]
    };
    let band = |a: f64, b: f64| Region {
        parts: vec![vec![
            corner(a, -far),
            corner(b, -far),
            corner(b, far),
            corner(a, far),
        ]],
        even_odd: false,
    };
    let steps = f64::from(BANDS);
    let mut out = Vec::new();
    let mut put = |a: f64, b: f64, t: f64| {
        let part = region.within(&band(a, b));
        if !part.parts.is_empty() {
            out.push((part, light_of(color_at(&stops, first + t * (last - first)))));
        }
    };
    if shading.extend[0] {
        put(-far / long, 0.0, 0.0);
    }
    for i in 0..BANDS {
        let t = f64::from(i) / steps;
        put(t, t + 1.0 / steps, t + 0.5 / steps);
    }
    if shading.extend[1] {
        put(1.0, 1.0 + far / long, 1.0);
    }
    out
}

fn mix(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    [0, 1, 2, 3].map(|i| a[i] + (b[i] - a[i]) * t)
}

fn color_at(stops: &[(f64, [f32; 4])], t: f64) -> [f32; 4] {
    let Some(first) = stops.first() else {
        return [0.0; 4];
    };
    let mut before = first;
    for stop in stops {
        if t <= stop.0 {
            let long = stop.0 - before.0;
            #[expect(clippy::cast_possible_truncation, reason = "a share from 0 to 1")]
            let share = if long > 1e-9 {
                ((t - before.0) / long) as f32
            } else {
                1.0
            };
            return mix(before.1, stop.1, share.clamp(0.0, 1.0));
        }
        before = stop;
    }
    before.1
}

fn shade(region: &Region, shading: &Shading, stops: &Stops, marks: &mut Vec<Mark>) {
    if stops.is_empty() {
        return;
    }
    match shading.circles {
        None => blend(region, shading, stops, marks),
        Some(sizes) => rings(region, shading, sizes, stops, marks),
    }
}

/// Colours along a line. The places of equal colour stay straight lines on the page, but where the
/// drawing was made oblique they no longer stand upright on the line between its ends.
fn blend(region: &Region, shading: &Shading, colors: &Stops, marks: &mut Vec<Mark>) {
    let (from, to) = (shading.at.apply(shading.from), shading.at.apply(shading.to));
    let along = [
        shading.to[0] - shading.from[0],
        shading.to[1] - shading.from[1],
    ];
    let across = Transform([
        shading.at.0[0],
        shading.at.0[1],
        shading.at.0[2],
        shading.at.0[3],
        0.0,
        0.0,
    ])
    .apply([-along[1], along[0]]);
    let long = across[0].hypot(across[1]);
    if long < 1e-9 {
        return;
    }
    let upright = [-across[1] / long, across[0] / long];
    let reach = (to[0] - from[0]) * upright[0] + (to[1] - from[1]) * upright[1];
    let to = [from[0] + reach * upright[0], from[1] + reach * upright[1]];
    let mut region = region.clone();
    if !(shading.extend[0] && shading.extend[1]) {
        // Only what lies between both ends gets a colour.
        let Some([l, t, r, b]) = region.bounds() else {
            return;
        };
        let far = (r - l) + (b - t) + reach.abs() + (from[0] - l).abs() + (from[1] - t).abs();
        let sign = reach.signum();
        let begin = if shading.extend[0] { -far } else { 0.0 } * sign;
        let end = reach + if shading.extend[1] { far * sign } else { 0.0 };
        let corner = |along: f64, side: f64| {
            [
                from[0] + along * upright[0] + side * across[0] / long,
                from[1] + along * upright[1] + side * across[1] / long,
            ]
        };
        let band = vec![
            corner(begin, -far),
            corner(end, -far),
            corner(end, far),
            corner(begin, far),
        ];
        region = region.within(&Region {
            parts: vec![band],
            even_odd: false,
        });
    }
    let (first, last) = (colors[0].0, colors[colors.len() - 1].0);
    let mut stops = Vec::new();
    // Rune mixes colours as light, PDF mixes their numbers; small steps make both alike.
    let steps = COLOR_STEPS * u32::try_from(colors.len()).unwrap_or(1).clamp(1, 7);
    for i in 0..=steps {
        let t = f64::from(i) / f64::from(steps);
        let color = color_at(colors, first + t * (last - first));
        #[expect(clippy::cast_possible_truncation, reason = "a share from 0 to 1")]
        stops.push((t as f32, color));
    }
    if !region.parts.is_empty() {
        marks.push(Mark::Blend {
            path: path_of(&region).into(),
            even_odd: region.even_odd,
            from,
            to,
            stops: stops.into(),
        });
    }
}

/// Colours between two circles, as circles that cover each other from the outer one inwards.
fn rings(
    region: &Region,
    shading: &Shading,
    [first, last]: [f64; 2],
    stops: &Stops,
    marks: &mut Vec<Mark>,
) {
    let (from, to) = (shading.from, shading.to);
    let grows = last >= first;
    let (low, high) = (stops[0].0, stops[stops.len() - 1].0);
    let circle = |t: f64| {
        let size = first + t * (last - first);
        let middle = [
            from[0] + t * (to[0] - from[0]),
            from[1] + t * (to[1] - from[1]),
        ];
        let scale = shading.at.scale().max(1e-9);
        let part = disc([0.0, 0.0], size.max(0.0) * scale);
        let back = Transform([1.0 / scale, 0.0, 0.0, 1.0 / scale, middle[0], middle[1]]);
        let at = back.then(&shading.at);
        Region {
            parts: vec![part.into_iter().map(|p| at.apply(p)).collect()],
            even_odd: false,
        }
    };
    // Where what shows through would add up, each ring leaves out the next smaller circle.
    let clear = stops.iter().any(|(_, c)| c[3] < 1.0);
    let way = |i: u32| {
        let share = f64::from(i) / f64::from(RINGS);
        if grows { 1.0 - share } else { share }
    };
    let ring = |region: Region, inner: Option<u32>| match inner {
        Some(i) if clear => {
            let mut hole = circle(way(i));
            if let Some([l, t, r, b]) = region.bounds() {
                hole.parts.push(vec![
                    [l - 1.0, t - 1.0],
                    [r + 1.0, t - 1.0],
                    [r + 1.0, b + 1.0],
                    [l - 1.0, b + 1.0],
                ]);
            }
            hole.even_odd = true;
            region.within(&hole)
        }
        _ => region,
    };
    let (outer, inner) = if grows {
        (shading.extend[1], shading.extend[0])
    } else {
        (shading.extend[0], shading.extend[1])
    };
    // One colour that shows more and more from the outside in needs no gaps: each smaller circle adds
    // what is missing.
    let colors: Vec<[f32; 4]> = (0..=RINGS)
        .map(|i| color_at(stops, low + way(i) * (high - low)))
        .collect();
    let adds = clear
        && colors.windows(2).all(|c| {
            let same = (0..3).all(|i| (c[0][i] - c[1][i]).abs() < 1e-4);
            same && c[1][3] >= c[0][3] - 1e-5
        });
    let smallest = if inner { RINGS } else { RINGS - 1 };
    // Edges of equal areas on top of each other would look rough: what is covered whole is left out.
    let whole = region.within(region).size();
    let covers = |i: u32| region.within(&circle(way(i))).size() > whole * (1.0 - 1e-6);
    let first = (0..=smallest).take_while(|i| covers(*i)).last();
    let mut put = |region: Region, color: [f32; 4]| {
        if !region.parts.is_empty() {
            marks.push(Mark::Area {
                path: path_of(&region).into(),
                even_odd: region.even_odd,
                color,
            });
        }
    };
    let index = |i: u32| colors[i.min(RINGS) as usize];
    if adds {
        let mut shown = 0.0;
        let mut add = |region: Region, [r, g, b, a]: [f32; 4]| {
            let more = 1.0 - (1.0 - a) / (1.0_f32 - shown).max(1e-6);
            if more > 0.004 {
                shown = a;
                put(region, [r, g, b, more]);
            }
        };
        if outer && first.is_none() {
            add(region.clone(), index(0));
        }
        for i in first.unwrap_or(0)..=smallest {
            add(region.within(&circle(way(i))), index(i));
        }
        return;
    }
    if outer && first.is_none() {
        put(ring(region.clone(), Some(0)), index(0));
    }
    let mut i = first.unwrap_or(0);
    while i <= smallest {
        // Rings of the same colour are one.
        let mut next = i + 1;
        while next <= smallest && index(next) == index(i) {
            next += 1;
        }
        let part = region.within(&circle(way(i)));
        put(ring(part, (next <= RINGS).then_some(next)), index(i));
        i = next;
    }
}

/// Puts letters together to lines of text.
#[derive(Default)]
struct Text {
    lines: Vec<SheetLine>,
    now: Option<Now>,
}

struct Now {
    line: SheetLine,
    /// Where the next letter stands if nothing lies between.
    end: Point,
    /// The way along the line, of length 1.
    way: Point,
    size: f64,
    /// How far down the line lies at its beginning.
    base: f64,
}

impl Text {
    fn end(&mut self) {
        if let Some(now) = self.now.take() {
            if !now.line.text.trim().is_empty() {
                self.lines.push(now.line);
            }
        }
    }

    fn add(&mut self, text: &str, width: f64, at: &Transform) {
        let [a, b, c, d, x, y] = at.0;
        let long = a.hypot(b);
        let size = c.hypot(d);
        if text.is_empty() || long < 1e-6 || size < 1e-6 {
            return;
        }
        let way = [a / long, b / long];
        let end = at.apply([width, 0.0]);
        // From the foot of the letters to their head.
        let corners = [[0.0, -0.22], [width, -0.22], [0.0, 0.75], [width, 0.75]];
        let own = bounds(corners.iter().map(|p| at.apply(*p))).unwrap_or([x, y, x, y]);
        if let Some(now) = &mut self.now {
            let gap = [x - now.end[0], y - now.end[1]];
            let along = gap[0] * now.way[0] + gap[1] * now.way[1];
            let across = gap[1] * now.way[0] - gap[0] * now.way[1];
            let largest = now.size.max(size);
            let same_way = way[0] * now.way[0] + way[1] * now.way[1] > 0.99;
            let fits = same_way
                && across.abs() < 0.6 * largest
                && (y - now.base).abs() < 1.2 * largest
                && along > -0.5 * largest
                && along < 2.5 * largest;
            if fits {
                if along > 0.14 * largest && !now.line.text.ends_with(' ') {
                    now.line.text.push(' ');
                }
                now.line.text.push_str(text);
                let all = now.line.area;
                now.line.area = [
                    all[0].min(own[0]),
                    all[1].min(own[1]),
                    all[2].max(own[2]),
                    all[3].max(own[3]),
                ];
                now.end = end;
                now.size = largest;
                return;
            }
        }
        self.end();
        self.now = Some(Now {
            line: SheetLine {
                text: text.to_owned(),
                area: own,
            },
            end,
            way,
            size,
            base: y,
        });
    }
}
