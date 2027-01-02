//! Draws a picture without a window and answers questions about what lies where. Places are
//! `[left, top, width, height]`, as `interfaces.toml` of `drawings@v1` gives them for the pen.

use std::collections::BTreeSet;
use std::sync::Mutex;

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::drawing::{
    Area, Drawing, Mark, Paint, Part, Picture, Sketch, Spacing, Stroke, Tip, Type,
};
use rune_kit_extended::view::messages::DrawingMessages;

pub type Point = [f32; 2];
pub type Rect = [f32; 4];

/// Fixed letters, so that every width can be worked out by hand. Signs without a width of their own
/// (soft hyphen, line above) take none.
pub fn measure(words: &str, style: Type) -> Point {
    let letters = words.chars().filter(|c| !matches!(c, '\u{ad}' | '\u{305}'));
    let (width, height) = match style {
        Type::Small => (6.0, 13.0),
        Type::Strong => (7.5, 16.0),
        Type::Code => (8.0, 16.0),
        _ => (7.0, 16.0),
    };
    [letters.map(|_| width).sum(), height]
}

/// Formulas are as wide as their signs without the dollars; those with a fraction are higher.
pub fn measure_formula(words: &str, style: Type) -> [f32; 3] {
    let [width, height] = measure(&words.replace('$', ""), style);
    let high = if words.contains("frac") { 9.0 } else { 0.0 };
    [width, height * 0.75 + high, height * 0.25 + high]
}

pub fn number(value: f64, decimals: usize) -> String {
    format!("{value:.decimals$}")
}

pub fn drawn(picture: &dyn Picture) -> Drawing {
    let mut pen = Sketch::new(&measure, &number, Spacing::default());
    picture.sketch(&mut pen);
    pen.finish()
}

/// With a pen that can set formulas.
pub fn drawn_with_formulas(picture: &dyn Picture) -> Drawing {
    let pen = Sketch::new(&measure, &number, Spacing::default());
    let mut pen = pen.formulas(&measure_formula);
    picture.sketch(&mut pen);
    pen.finish()
}

pub fn drawn_saying(picture: &dyn Picture, say: &dyn Fn(&str) -> String) -> Drawing {
    let mut pen = Sketch::new(&measure, &number, Spacing::default()).say(say);
    picture.sketch(&mut pen);
    pen.finish()
}

/// The English names of all texts that a picture asks its messages for.
pub fn asked(picture: &dyn Picture) -> BTreeSet<String> {
    let names = Mutex::new(BTreeSet::new());
    drawn_saying(picture, &|english| {
        names.lock().unwrap().insert(english.to_owned());
        english.to_owned()
    });
    names.into_inner().unwrap()
}

/// Every text that the picture asks for has a German form.
pub fn assert_german(picture: &dyn Picture) {
    let german = DrawingMessages::german();
    let known: BTreeSet<_> = german.texts().map(|(english, _)| english).collect();
    let names = asked(picture);
    assert!(!names.is_empty(), "the library says nothing about it");
    for name in &names {
        assert!(known.contains(name.as_str()), "no German form of {name:?}");
    }
    let said = drawn_saying(picture, &|english| german.say(english).to_owned());
    assert_ne!(
        said.summary(),
        drawn(picture).summary(),
        "the sentence about the drawing is the same in German"
    );
}

/// What the library says by itself comes from the messages: with guillemets around each of their
/// texts, no letter stands outside except in the `own` words of the application.
pub fn assert_all_from_messages(picture: &dyn Picture, own: &[&str]) {
    let said = drawn_saying(picture, &|english| format!("«{english}»"));
    let parts = said.parts().iter().flat_map(|p| [&p.name, &p.detail]);
    let drawn_words = texts(&said);
    let all = parts.chain(drawn_words.iter().map(|(words, _)| words));
    for words in all.map(String::as_str).chain([said.summary()]) {
        let (mut depth, mut outside) = (0, String::new());
        for sign in words.chars() {
            match sign {
                '«' => depth += 1,
                '»' => depth -= 1,
                _ if depth == 0 => outside.push(sign),
                _ => {}
            }
        }
        for name in own {
            outside = outside.replace(name, "");
        }
        assert!(
            !outside.chars().any(char::is_alphabetic),
            "{outside:?} in {words:?} does not come from the messages"
        );
    }
}

pub fn code<T>(result: Result<T, ModelError>) -> &'static str {
    match result {
        Ok(_) => "accepted",
        Err(error) => error.code(),
    }
}

pub fn id(name: &str) -> Id {
    Id::new(name)
}

pub fn part<'a>(drawing: &'a Drawing, name: &str) -> &'a Part {
    let found = drawing.parts().iter().find(|p| p.id.as_str() == name);
    found.unwrap_or_else(|| {
        let all: Vec<_> = drawing.parts().iter().map(|p| p.id.as_str()).collect();
        panic!("no part {name} in {all:?}")
    })
}

pub fn named<'a>(drawing: &'a Drawing, name: &str) -> &'a Part {
    let found = drawing.parts().iter().find(|p| p.name == name);
    found.unwrap_or_else(|| {
        let all: Vec<_> = drawing.parts().iter().map(|p| &p.name).collect();
        panic!("no part is called {name}, only {all:?}")
    })
}

pub fn area(drawing: &Drawing, name: &str) -> Rect {
    part(drawing, name).area.bounds()
}

/// The whole of what a part says.
pub fn said(part: &Part) -> String {
    format!("{} {}", part.name, part.detail)
}

/// The line that a part follows.
pub fn way(drawing: &Drawing, name: &str) -> Vec<Point> {
    match &part(drawing, name).area {
        Area::Along(points) => points.clone(),
        other => panic!("{name} is no line but {other:?}"),
    }
}

pub fn texts(drawing: &Drawing) -> Vec<(String, Rect)> {
    let marks = drawing.marks().iter();
    marks
        .filter_map(|mark| match mark {
            Mark::Text { words, rect, .. } | Mark::Formula { words, rect, .. } => {
                Some((words.clone(), *rect))
            }
            _ => None,
        })
        .collect()
}

pub fn text(drawing: &Drawing, words: &str) -> Rect {
    let all = texts(drawing);
    let found = all.iter().find(|(shown, _)| shown == words);
    found
        .unwrap_or_else(|| panic!("{words:?} is not drawn, only {all:?}"))
        .1
}

pub fn shows(drawing: &Drawing, words: &str) -> bool {
    texts(drawing).iter().any(|(shown, _)| shown == words)
}

pub fn strokes(drawing: &Drawing) -> Vec<(&[Point], &Stroke)> {
    let marks = drawing.marks().iter();
    marks
        .filter_map(|mark| match mark {
            Mark::Line { points, stroke } => Some((points.as_slice(), stroke)),
            _ => None,
        })
        .collect()
}

/// Lines with an arrow head at an end, each from its tail to its head.
pub fn arrows(drawing: &Drawing) -> Vec<Vec<Point>> {
    let mut all = Vec::new();
    for (points, stroke) in strokes(drawing) {
        if matches!(stroke.tips[1], Tip::Arrow) {
            all.push(points.to_vec());
        }
        if matches!(stroke.tips[0], Tip::Arrow) {
            all.push(points.iter().rev().copied().collect());
        }
    }
    all
}

/// The closed marks as polygons with their paint.
pub fn shapes(drawing: &Drawing) -> Vec<(Vec<Point>, Paint)> {
    let mut all = Vec::new();
    for mark in drawing.marks() {
        match mark {
            Mark::Box {
                rect,
                radius,
                paint,
            } => all.push((rounded(*rect, *radius), *paint)),
            Mark::Outline { points, paint } => all.push((points.clone(), *paint)),
            Mark::Region { rings, paint } => {
                all.extend(rings.iter().map(|ring| (ring.clone(), *paint)));
            }
            _ => {}
        }
    }
    all
}

fn rounded([left, top, width, height]: Rect, radius: f32) -> Vec<Point> {
    let r = radius.min(width / 2.0).min(height / 2.0).max(0.0);
    let corners = [
        ([left + width - r, top + height - r], 0.0_f32),
        ([left + r, top + height - r], 90.0),
        ([left + r, top + r], 180.0),
        ([left + width - r, top + r], 270.0),
    ];
    let steps = if r > 0.0 { 12_u8 } else { 0 };
    let ring = corners.iter().flat_map(|(at, start)| {
        (0..=steps).map(move |step| {
            let turn = start + 90.0 * f32::from(step) / f32::from(steps.max(1));
            let (sin, cos) = turn.to_radians().sin_cos();
            [at[0] + r * cos, at[1] + r * sin]
        })
    });
    ring.collect()
}

pub fn bounds(points: &[Point]) -> Rect {
    let fold = |axis: usize| {
        let all = points.iter().map(move |p| p[axis]);
        all.fold((f32::MAX, f32::MIN), |(low, high), v| {
            (low.min(v), high.max(v))
        })
    };
    let ((left, right), (top, bottom)) = (fold(0), fold(1));
    [left, top, right - left, bottom - top]
}

pub fn middle(rect: Rect) -> Point {
    [rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0]
}

pub fn right(rect: Rect) -> f32 {
    rect[0] + rect[2]
}

pub fn bottom(rect: Rect) -> f32 {
    rect[1] + rect[3]
}

/// Larger by `by` at each side.
pub fn grown(rect: Rect, by: f32) -> Rect {
    [
        rect[0] - by,
        rect[1] - by,
        (rect[2] + 2.0 * by).max(0.0),
        (rect[3] + 2.0 * by).max(0.0),
    ]
}

pub fn holds(rect: Rect, [x, y]: Point) -> bool {
    x >= rect[0] && x <= right(rect) && y >= rect[1] && y <= bottom(rect)
}

pub fn encloses(outer: Rect, inner: Rect) -> bool {
    holds(outer, [inner[0], inner[1]]) && holds(outer, [right(inner), bottom(inner)])
}

/// Half a point of contact is none.
pub fn overlap(a: Rect, b: Rect) -> bool {
    let wide = right(a).min(right(b)) - a[0].max(b[0]);
    let high = bottom(a).min(bottom(b)) - a[1].max(b[1]);
    wide > 0.5 && high > 0.5
}

pub fn assert_apart(rects: &[(String, Rect)]) {
    for (at, (name, rect)) in rects.iter().enumerate() {
        for (other, area) in &rects[at + 1..] {
            assert!(
                !overlap(*rect, *area),
                "{name:?} {rect:?} lies on {other:?} {area:?}"
            );
        }
    }
}

pub fn distance(a: Point, b: Point) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// The distance of a point from a line of several pieces.
pub fn away(at: Point, points: &[Point]) -> f32 {
    let pieces = points.windows(2).map(|piece| {
        let (a, b) = (piece[0], piece[1]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let long = dx * dx + dy * dy;
        let part = if long == 0.0 {
            0.0
        } else {
            (((at[0] - a[0]) * dx + (at[1] - a[1]) * dy) / long).clamp(0.0, 1.0)
        };
        distance(at, [a[0] + part * dx, a[1] + part * dy])
    });
    let ends = points.iter().map(|p| distance(at, *p));
    pieces.chain(ends).fold(f32::MAX, f32::min)
}

fn turn(a: Point, b: Point, c: Point) -> f32 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

pub fn pieces_cross(a: [Point; 2], b: [Point; 2]) -> bool {
    turn(a[0], a[1], b[0]) * turn(a[0], a[1], b[1]) < 0.0
        && turn(b[0], b[1], a[0]) * turn(b[0], b[1], a[1]) < 0.0
}

pub fn lines_cross(a: &[Point], b: &[Point]) -> bool {
    a.windows(2).any(|one| {
        b.windows(2)
            .any(|other| pieces_cross([one[0], one[1]], [other[0], other[1]]))
    })
}

/// Whether a line enters a rectangle; touching its edge by half a point does not count.
pub fn enters(points: &[Point], rect: Rect) -> bool {
    let rect = grown(rect, -0.5);
    if rect[2] <= 0.0 || rect[3] <= 0.0 {
        return false;
    }
    let (r, b) = (right(rect), bottom(rect));
    let corners = [
        [rect[0], rect[1]],
        [r, rect[1]],
        [r, b],
        [rect[0], b],
        [rect[0], rect[1]],
    ];
    points.iter().any(|p| holds(rect, *p)) || lines_cross(points, &corners)
}

/// Whether a point lies in a polygon.
pub fn inside(at: Point, polygon: &[Point]) -> bool {
    let mut odd = false;
    for (n, a) in polygon.iter().enumerate() {
        let b = polygon[(n + 1) % polygon.len()];
        if (a[1] > at[1]) != (b[1] > at[1])
            && at[0] < (b[0] - a[0]) * (at[1] - a[1]) / (b[1] - a[1]) + a[0]
        {
            odd = !odd;
        }
    }
    odd
}

pub fn closed(polygon: &[Point]) -> Vec<Point> {
    polygon.iter().chain(polygon.first()).copied().collect()
}

/// The polygon, smaller or larger around the middle of its bounds.
pub fn scaled(polygon: &[Point], by: f32) -> Vec<Point> {
    let [x, y] = middle(bounds(polygon));
    let all = polygon.iter();
    all.map(|p| [x + (p[0] - x) * by, y + (p[1] - y) * by])
        .collect()
}

pub fn polygons_meet(a: &[Point], b: &[Point]) -> bool {
    lines_cross(&closed(a), &closed(b))
        || a.iter().any(|p| inside(*p, b))
        || b.iter().any(|p| inside(*p, a))
}

/// Whether a line that belongs neither begins nor ends at the polygon but runs through it.
pub fn runs_through(points: &[Point], polygon: &[Point]) -> bool {
    let wide = scaled(polygon, 1.1);
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return false;
    };
    let small = scaled(polygon, 0.9);
    !inside(*first, &wide)
        && !inside(*last, &wide)
        && (lines_cross(points, &closed(&small)) || points.iter().any(|p| inside(*p, &small)))
}

/// The smallest closed mark around a place.
pub fn shape_around(drawing: &Drawing, at: Point) -> Vec<Point> {
    let all = shapes(drawing).into_iter().map(|(points, _)| points);
    let found = all.filter(|points| inside(at, points)).min_by(|a, b| {
        let size = |p: &[Point]| bounds(p)[2] * bounds(p)[3];
        size(a).total_cmp(&size(b))
    });
    found.unwrap_or_else(|| panic!("nothing is drawn around {at:?}"))
}

/// The marks that lie in an area, without texts.
pub fn marks_in(drawing: &Drawing, rect: Rect) -> Vec<&Mark> {
    let wide = grown(rect, 1.5);
    let marks = drawing.marks().iter();
    marks
        .filter(|mark| match mark {
            Mark::Line { points, .. } | Mark::Outline { points, .. } => {
                encloses(wide, bounds(points))
            }
            Mark::Region { rings, .. } => encloses(wide, bounds(&rings.concat())),
            Mark::Box { rect, .. } => encloses(wide, *rect),
            _ => false,
        })
        .collect()
}

/// Form, line and fill of the marks in an area, without their colors and places.
pub fn form(drawing: &Drawing, rect: Rect) -> Vec<String> {
    let line = |s: &Stroke| format!("{:?} {:?} {:?}", s.weight, s.dash, s.tips);
    let paint = |p: &Paint| {
        let outline = p.outline.as_ref().map(line);
        format!("{outline:?} {}", p.fill.is_some())
    };
    let place = |points: &[Point]| {
        let at = points
            .iter()
            .map(|p| format!("{:.0},{:.0}", p[0] - rect[0], p[1] - rect[1]));
        at.collect::<Vec<_>>().join(" ")
    };
    let marks = marks_in(drawing, rect).into_iter();
    marks
        .map(|mark| match mark {
            Mark::Line { points, stroke } => format!("line {} {}", place(points), line(stroke)),
            Mark::Outline { points, paint: p } => format!("outline {} {}", place(points), paint(p)),
            Mark::Region { rings, paint: p } => {
                format!("region {} {}", place(&rings.concat()), paint(p))
            }
            Mark::Box {
                rect: area,
                radius,
                paint: p,
            } => {
                let corner = place(&[[area[0], area[1]], [right(*area), bottom(*area)]]);
                format!("box {corner} {radius:.0} {}", paint(p))
            }
            _ => String::new(),
        })
        .collect()
}

/// As [`form`], with the colors and how full they are.
pub fn look(drawing: &Drawing, rect: Rect) -> String {
    let marks = marks_in(drawing, rect).into_iter();
    let paints = marks.map(|mark| match mark {
        Mark::Line { stroke, .. } => format!("{stroke:?}"),
        Mark::Outline { paint, .. } | Mark::Region { paint, .. } | Mark::Box { paint, .. } => {
            format!("{paint:?}")
        }
        _ => String::new(),
    });
    paints.collect::<Vec<_>>().join("; ")
}

/// The drawing is there as a whole.
pub fn assert_whole(drawing: &Drawing, parts: usize) {
    assert!(!drawing.is_cut(), "the pen left something out");
    assert!(
        drawing.parts().len() >= parts,
        "only {} of {parts} parts",
        drawing.parts().len()
    );
}
