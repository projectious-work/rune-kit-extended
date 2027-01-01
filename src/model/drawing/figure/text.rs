//! A figure as text: one line for each point, mark and setting (`figure-texts`).

use std::collections::BTreeMap;
use std::ops::Range;

use super::formula::Formula;
use super::mark::Kind;
use super::place::Place;
use super::{
    FARTHEST, Figure, FigureMark, FigurePoint, FigureTone, MOST_CURVE_VALUES, MOST_FIGURE_MARKS,
    MOST_FIGURE_POINTS, SchoolAxes, WIDEST, is_same,
};
use crate::model::base::{Id, ModelError, SourceHint, SourceOption};
use crate::model::drawing::notation::{Kind as WordKind, NotationError, exact, quotes};
use crate::model::drawing::parts::readable;
use crate::model::drawing::phrase::{
    Extra, Form, Read, Say, Scale, Slot, Speech, Start, Value, add_words, all_numbers, listed,
    names, numbers, placed, points, text, texts,
};

const PLACE: Scale = Scale {
    whole: false,
    least: -FARTHEST,
    most: FARTHEST,
    mistake: "Write numbers: how far to the right and how far upwards.",
};
const NUMBER: Scale = Scale {
    whole: false,
    least: f64::MIN,
    most: f64::MAX,
    mistake: "Write a number.",
};
const SCALE: Scale = Scale {
    whole: false,
    least: f32::MIN_POSITIVE as f64,
    most: WIDEST,
    mistake: "Write how many points a step of 1 takes, such as: scale 48",
};
const STROKES: Scale = Scale {
    whole: true,
    least: 1.0,
    most: 4.0,
    mistake: "Write how many strokes, from 1 to 4.",
};
const COLOR: Scale = Scale {
    whole: true,
    least: 1.0,
    most: 256.0,
    mistake: "Write the number of a color, such as: color 1",
};

const POINTS: &str = "There are too many points.";
const MARKS: &str = "There are too many lines and measures.";
const VALUES: &str = "The curves have too many points.";
const FORMULAS: &str = "The formulas are too long together.";
const LATER: &str = "This point needs others that stand above it.";
const NO_PLACE: &str =
    "This point has no place: the lines or circles do not meet, or they need two different points.";
const FAR: &str = "This point is too far away.";
const ONE_PLACE: &str = "Two of these points stand in one place.";
const GAPS: &str = "A curve needs a point.";
const NO_VALUE: &str = "The formula has no value here.";
const WAY: &str = "A curve goes from a smaller to a larger number.";
const AXES: &str = "An axis goes from a smaller to a larger number.";
const TWICE: &str = "There is a line for this already.";
const DISTORTED: &str = "Circles, angles and lengths need the same scale in both directions.";
const WIDE: &str = "This is too wide. A smaller scale helps, such as: scale 10";

/// The most bytes of all formulas together, because each is worked out for many points.
const MOST_FORMULAS: usize = 4_000;

const TONE: u8 = 1;
const DOT: &[Extra] = &[Extra::new("dot", "with a dot")];
const TONES: &[Extra] = &[
    Extra::new("color", "one of the colors, by its number")
        .with(&[Slot::Number(&COLOR, "1")])
        .one_of(TONE),
    Extra::new("help", "quieter, for a line that only helps").one_of(TONE),
    Extra::new("dashed", "with dashes"),
];
const FILLED: &[Extra] = &[Extra::new("filled", "filled lightly")];
const SIDE: &[Extra] = &[Extra::new(
    "other-side",
    "the text stands at the other side",
)];
const STROKE: &[Extra] =
    &[Extra::new("strokes", "how many strokes").with(&[Slot::Number(&STROKES, "2")])];

const NAME: &str = "the name that it shows";
const TEXT: &str = "the text that it shows";
const COMMA: &str = "Write a comma and the next point.";

/// The marks of two and three points.
const PAIR: &[Slot] = &[
    Slot::Name(1),
    Slot::Word(",", "the next point", COMMA),
    Slot::Name(1),
];
const THREE: &[Slot] = &[
    Slot::Name(1),
    Slot::Word(",", "the next point", COMMA),
    Slot::Name(1),
    Slot::Word(",", "the next point", COMMA),
    Slot::Name(1),
];
const fn and(means: &'static str) -> Slot {
    Slot::Word(
        "and",
        means,
        "Write and with two more points, such as: A, B and C, D",
    )
}
const TWO_PAIRS: &[Slot] = &[
    Slot::Name(1),
    Slot::Word(",", "the next point", COMMA),
    Slot::Name(1),
    and("the other two points"),
    Slot::Name(1),
    Slot::Word(",", "the next point", COMMA),
    Slot::Name(1),
];

const fn made(word: &'static str, means: &'static str, args: &'static [Slot]) -> Form {
    Form::new(word, means, Start::New(1))
        .with(args)
        .label(NAME)
        .can(&[DOT])
}

const fn mark(word: &'static str, means: &'static str, args: &'static [Slot]) -> Form {
    Form::new(word, means, Start::Word).with(args).label(TEXT)
}

const TO: Slot = Slot::Word(
    "to",
    "where it ends",
    "Write to and a larger number, such as: -3 to 5",
);

static FORMS: [Form; 22] = [
    made("at", "a point at a place", &[Slot::Point(&PLACE)]),
    made(
        "between",
        "a point on a line; 0.5 is the middle",
        &[
            Slot::Name(1),
            Slot::Word(",", "the next point", COMMA),
            Slot::Name(1),
            Slot::Number(&NUMBER, "0.5"),
        ],
    ),
    made(
        "turned",
        "a point turned about another one, in degrees",
        &[
            Slot::Name(1),
            Slot::Word(
                "about",
                "the point that stays",
                "Write about and the point that stays, such as: A about B 60",
            ),
            Slot::Name(1),
            Slot::Number(&NUMBER, "60"),
        ],
    ),
    made(
        "foot",
        "where a line is nearest to a point",
        &[
            Slot::Name(1),
            Slot::Word(
                "on",
                "the line",
                "Write on and two points of the line, such as: C on A, B",
            ),
            Slot::Name(1),
            Slot::Word(",", "the next point", COMMA),
            Slot::Name(1),
        ],
    ),
    made("crossing", "where two lines cross", TWO_PAIRS),
    made(
        "on-circle",
        "where a line leaves a circle: center and a point on it, and the line",
        TWO_PAIRS,
    ),
    made(
        "circles",
        "where two circles cross: each by center and a point on it",
        TWO_PAIRS,
    ),
    mark("segment", "a line between two points", PAIR).can(&[TONES, SIDE]),
    mark("line", "a line through two points and beyond", PAIR).can(&[TONES, SIDE]),
    mark("arrow", "an arrow", PAIR).can(&[TONES, SIDE]),
    mark("polygon", "a closed line through points", &[Slot::Names(1)]).can(&[TONES, FILLED, SIDE]),
    mark("circle", "a circle: center and a point on it", PAIR).can(&[TONES, FILLED, SIDE]),
    mark(
        "arc",
        "a part of a circle: center, start, direction of the end",
        THREE,
    )
    .can(&[TONES, FILLED, SIDE]),
    mark("angle", "an angle at the second of three points", THREE).can(&[TONES, FILLED, SIDE]),
    mark("equal", "strokes for lines of the same length", PAIR).can(&[STROKE, TONES, SIDE]),
    mark("length", "the length between two points", PAIR).can(&[TONES, SIDE]),
    mark("brace", "a brace with a text", PAIR).can(&[TONES, SIDE]),
    mark(
        "curve",
        "the curve of a formula, such as: x^2 - 1 from -2 to 2",
        &[
            Slot::Formula,
            Slot::Word(
                "from",
                "where the curve begins",
                "Write from and two numbers, such as: from -2 to 2",
            ),
            Slot::Number(&NUMBER, "-2"),
            TO,
            Slot::Number(&NUMBER, "2"),
        ],
    )
    .can(&[TONES, SIDE]),
    mark("path", "a line through places", &[Slot::Curve(&NUMBER)]).can(&[TONES, SIDE]),
    Form::new(
        "axes",
        "axes: from and to, first to the right, then upwards",
        Start::Word,
    )
    .with(&[
        Slot::Number(&NUMBER, "-3"),
        TO,
        Slot::Number(&NUMBER, "3"),
        Slot::Word(
            ",",
            "the axis that goes upwards",
            "Write a comma and the other axis, such as: -3 to 3, -2 to 2",
        ),
        Slot::Number(&NUMBER, "-2"),
        TO,
        Slot::Number(&NUMBER, "2"),
    ])
    .can(&[&[
        Extra::new("grid", "squares behind the figure"),
        Extra::new("names", "the names at the arrows").with(&[
            Slot::Text,
            Slot::Word(
                ",",
                "the name at the other arrow",
                "Write two names, such as: names x, y",
            ),
            Slot::Text,
        ]),
    ]]),
    Form::new("scale", "how many points a step of 1 takes", Start::Word)
        .with(&[Slot::Number(&SCALE, "48")])
        .can(&[&[
            Extra::new("upwards", "another scale upwards").with(&[Slot::Number(&SCALE, "24")])
        ]]),
    Form::new("unit", "what lengths are counted in", Start::Word).with(&[Slot::Text]),
];

pub(super) static SPEECH: Speech = Speech {
    forms: &FORMS,
    name: ("P", "a new point"),
    empty: "Write a point, such as: A at 0, 0",
    kind: "Write where this point is, such as: at 1, 2",
    unknown: "There is no point with this name. Give it a line of its own.",
    joins: false,
};

/// The help: how it is written, and what it means.
pub(super) const HINTS: [(&str, &str); 17] = [
    ("A at 0, 0", "a point: to the right, upwards"),
    ("B at 4, 0 \"B₁\" dot", "with another name and a dot"),
    ("M between A, B 0.5", "a point on a line; 0.5 is the middle"),
    (
        "C turned B about A 60",
        "a point turned about another one, in degrees",
    ),
    ("F foot C on A, B", "where a line is nearest to a point"),
    (
        "S crossing A, C and B, M",
        "where two lines cross; circles and on-circle work alike",
    ),
    (
        "polygon A, B, C filled color 1",
        "a closed line through points",
    ),
    (
        "segment A, C \"b\" dashed",
        "a line; arrow, line and circle are written alike",
    ),
    (
        "angle B, A, C",
        "the angle at the second point, with its size",
    ),
    ("length A, B", "the length between two points"),
    (
        "equal A, M strokes 2",
        "strokes for lines of the same length",
    ),
    ("brace A, B \"c\"", "a brace with a text"),
    (
        "curve 0.5(x - 1)^2 - 1 from -2 to 4 \"f\"",
        "the curve of a formula",
    ),
    (
        "axes -3 to 5, -2 to 4 grid",
        "axes with squares behind the figure",
    ),
    ("scale 48", "how many points a step of 1 takes"),
    ("unit \"cm\"", "what lengths are counted in"),
    ("# note", "only for the reader"),
];

#[cfg(test)]
const SAID: [&str; 15] = [
    POINTS, MARKS, VALUES, FORMULAS, LATER, NO_PLACE, FAR, ONE_PLACE, GAPS, NO_VALUE, WAY, AXES,
    TWICE, DISTORTED, WIDE,
];

impl Figure {
    /// Reads a figure from a text with one line for each point, mark and setting:
    ///
    /// ```
    /// # use rune_kit_extended::model::{base::Id, drawing::Figure};
    /// let text = r#"
    /// A at 0, 0
    /// B at 4, 0
    /// C turned B about A 60
    /// polygon A, B, C
    /// angle B, A, C
    /// curve x^2 / 4 from 0 to 3 "f"
    /// "#;
    /// let figure = Figure::parse(text)?;
    /// let angle = figure.angle(&Id::new("A"), &Id::new("B"), &Id::new("C"));
    /// assert!((angle.unwrap() - 60.0).abs() < 1e-9);
    /// # Ok::<(), rune_kit_extended::model::drawing::NotationError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`NotationError`] with the place and the reason.
    pub fn parse(text: &str) -> Result<Figure, NotationError> {
        let lines = SPEECH.read(text)?;
        let (mut points, mut marks) = (Vec::new(), Vec::new());
        let mut places: BTreeMap<Id, [f64; 2]> = BTreeMap::new();
        for line in lines.iter().filter(|l| l.form.start != Start::Word) {
            if points.len() == MOST_FIGURE_POINTS {
                return Err(line.wrong(POINTS));
            }
            let point = point(line);
            places.insert(point.id().clone(), place(line, &point, &places)?);
            points.push(point);
        }
        let (mut values, mut formulas) = (0, 0);
        let mut settings: BTreeMap<&str, &Read> = BTreeMap::new();
        for line in lines.iter().filter(|l| l.form.start == Start::Word) {
            let word = line.form.word;
            if matches!(word, "axes" | "scale" | "unit") {
                if settings.insert(word, line).is_some() {
                    return Err(line.wrong(TWICE));
                }
                continue;
            }
            if marks.len() == MOST_FIGURE_MARKS {
                return Err(line.wrong(MARKS));
            }
            if let Some(Value::Formula(at)) = line.values.first() {
                formulas += at.len();
            }
            if formulas > MOST_FORMULAS {
                return Err(line.wrong(FORMULAS));
            }
            let mark = mark_of(line, text)?;
            values += mark.values();
            if values > MOST_CURVE_VALUES {
                return Err(line.wrong(VALUES));
            }
            let place = |id: &Id| places.get(id).copied().unwrap_or_default();
            if mark
                .pairs()
                .iter()
                .any(|[a, b]| is_same(place(a), place(b)))
            {
                return Err(line.wrong(ONE_PLACE));
            }
            marks.push(mark);
        }
        // Names, places and limits are checked above.
        let figure = Figure::unfitted(points, marks);
        let figure = figure.map_err(|_| NotationError::new(0..0, "This cannot be drawn."))?;
        set(figure, &settings, text.len())
    }

    /// The figure as text, which [`Figure::parse`] reads as the same one. A curve without a formula is
    /// written with all its values. `parse` refuses the text of a figure without a line, with a scale above
    /// 20,000, with a point
    /// whose identity is empty, or that is longer than
    /// [`MOST_NOTATION_BYTES`](crate::model::drawing::MOST_NOTATION_BYTES).
    pub fn write(&self) -> String {
        let mut out = String::new();
        if self.units != [48.0; 2] {
            let [x, y] = self.units.map(exact);
            out.push_str(&format!("scale {x}"));
            if x != y {
                out.push_str(&format!(" upwards {y}"));
            }
            out.push('\n');
        }
        if !self.unit_name.is_empty() {
            out.push_str(&format!("unit {}\n", quotes(&self.unit_name)));
        }
        if let Some(axes) = &self.axes {
            out.push_str(&written_axes(axes));
        }
        for point in &self.points {
            out.push_str(&written_point(point));
        }
        for mark in &self.marks {
            out.push_str(&written_mark(mark));
        }
        out
    }

    /// The change of a text that moves a point, after the user dragged it: the bytes to replace, and by
    /// what. `part` is the part of the drawing, and `by` is how far it went to the right and down, in the
    /// units of the figure. What is constructed from the point follows it. `None` if its place is
    /// constructed itself, or if something would have no place any more.
    pub fn moved(text: &str, part: &Id, by: [f32; 2]) -> Option<(Range<usize>, String)> {
        let figure = Figure::parse(text).ok()?;
        let at = part
            .as_str()
            .strip_prefix("point/")?
            .parse::<usize>()
            .ok()?;
        let id = figure.points().get(at)?.id();
        // Upwards is more.
        let by = [by[0], -by[1]];
        by.iter().all(|v| v.is_finite()).then_some(())?;
        let own = readable(text).find_map(|words| {
            let [name, at, x, comma, y, ..] = words.as_slice() else {
                return None;
            };
            let own = name.name() == Some(id.as_str()) && at.kind == WordKind::Plain && at.is("at");
            (own && comma.is(",")).then(|| [x.clone(), y.clone()])
        })?;
        let [x, y] = [0, 1].map(|i| sum(&own[i].text, by[i]));
        let change = (own[0].at.start..own[1].at.end, placed([x?, y?]));
        let mut next = text.to_owned();
        next.replace_range(change.0.clone(), &change.1);
        Figure::parse(&next).ok().map(|_| change)
    }

    /// What can stand at the byte `caret` of the text of a figure. `say` gives the details in the
    /// language of the user, such as
    /// [`DrawingMessages::say`](crate::view::messages::DrawingMessages::say).
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        SPEECH.suggest(text, caret, say)
    }

    /// How a figure is written, for the help beside its text.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        SPEECH.hints(&HINTS, say)
    }
}

/// So many names of a line; the reader has seen to it that they are there.
fn some<const N: usize>(line: &Read) -> [&str; N] {
    let names = names(&line.values);
    std::array::from_fn(|at| names.get(at).copied().unwrap_or_default())
}

fn point(line: &Read) -> FigurePoint {
    let id = line.id.name.as_str();
    let number = all_numbers(&line.values);
    let last = number.last().copied().unwrap_or_default();
    let [a, b, c, d] = some(line);
    let point = match line.form.word {
        "at" => FigurePoint::at(id, points(&line.values).next().unwrap_or_default()),
        "between" => FigurePoint::between(id, [a, b], last),
        "turned" => FigurePoint::turned(id, a, b, last),
        "foot" => FigurePoint::foot(id, a, [b, c]),
        "crossing" => FigurePoint::crossing(id, [a, b], [c, d]),
        "on-circle" => FigurePoint::on_circle(id, [a, b], [c, d]),
        _ => FigurePoint::circles(id, [a, b], [c, d]),
    };
    let point = match &line.label {
        Some(name) => point.name(name.as_str()),
        None => point,
    };
    if line.has("dot") { point.dot() } else { point }
}

/// Computes the place of a point from those above it.
fn place(
    line: &Read,
    point: &FigurePoint,
    places: &BTreeMap<Id, [f64; 2]>,
) -> Result<[f64; 2], NotationError> {
    let found = |id: &Id| {
        let place = places.get(id).copied();
        place.ok_or_else(|| ModelError::UnknownId { id: id.clone() })
    };
    let place = point.place(&found).map_err(|error| {
        line.wrong(match error {
            ModelError::UnknownId { .. } => LATER,
            _ => NO_PLACE,
        })
    })?;
    // Also refuses what is no number.
    if place.iter().all(|v| v.abs() <= FARTHEST) {
        Ok(place)
    } else {
        Err(line.wrong(FAR))
    }
}

fn mark_of(line: &Read, source: &str) -> Result<FigureMark, NotationError> {
    let [a, b, c] = some(line);
    let pair = [a, b];
    let mut mark = match line.form.word {
        "segment" => FigureMark::segment(pair),
        "line" => FigureMark::line(pair),
        "arrow" => FigureMark::arrow(pair),
        "polygon" => FigureMark::polygon(&names(&line.values)),
        "circle" => FigureMark::circle(a, b),
        "arc" => FigureMark::arc(a, b, c),
        "angle" => FigureMark::angle([a, b, c]),
        "equal" => {
            let strokes = numbers(line.extra("strokes")).first();
            FigureMark::equal(pair, strokes.map_or(1, |v| *v as u8))
        }
        "length" => FigureMark::length(pair),
        "brace" => FigureMark::brace(pair, ""),
        "curve" => curve(line, source)?,
        _ => {
            let values: Vec<_> = points(&line.values).collect();
            if !values.iter().flatten().any(|v| v.is_finite()) {
                return Err(line.wrong(GAPS));
            }
            FigureMark::curve(values)
        }
    };
    if let Some(text) = &line.label {
        mark = mark.text(text.as_str());
    }
    if let Some(color) = numbers(line.extra("color")).first() {
        mark = mark.tone(FigureTone::Series((color - 1.0) as u8));
    } else if line.has("help") {
        mark = mark.tone(FigureTone::Help);
    }
    for (word, set) in [
        ("dashed", FigureMark::dashed as fn(FigureMark) -> FigureMark),
        ("filled", FigureMark::filled),
        ("other-side", FigureMark::other_side),
    ] {
        if line.has(word) {
            mark = set(mark);
        }
    }
    Ok(mark)
}

fn curve(line: &Read, source: &str) -> Result<FigureMark, NotationError> {
    let at = match line.values.first() {
        Some(Value::Formula(at)) => at.clone(),
        _ => line.at.clone(),
    };
    let text = source.get(at.clone()).unwrap_or_default();
    let formula = Formula::read(text).map_err(|(wrong, words)| {
        NotationError::new(at.start + wrong.start..at.start + wrong.end, words)
    })?;
    let ends = all_numbers(&line.values);
    let [from, to] = [0, 1].map(|n| ends.get(n).copied().unwrap_or_default());
    if from >= to || !(to - from).is_finite() {
        return Err(line.wrong(WAY));
    }
    let mark = FigureMark::function([from, to], |x| formula.at(x));
    if !mark.is_finite() {
        return Err(NotationError::new(at, NO_VALUE));
    }
    Ok(mark.drawn_by(text, [from, to]))
}

/// Gives a figure its scale, its unit and its axes. `end` is where the text ends.
fn set(
    mut figure: Figure,
    settings: &BTreeMap<&str, &Read>,
    end: usize,
) -> Result<Figure, NotationError> {
    let scale = settings.get("scale");
    if let Some(line) = scale {
        let right = numbers(&line.values).first();
        let right = right.map_or(48.0, |v| *v as f32);
        let up = numbers(line.extra("upwards")).first();
        figure.units = [right, up.map_or(right, |v| *v as f32)];
        let distorted = figure.units[0] != figure.units[1];
        if distorted && figure.marks.iter().any(FigureMark::needs_equal) {
            return Err(line.wrong(DISTORTED));
        }
    }
    if let Some(line) = settings.get("unit") {
        text(&line.values).clone_into(&mut figure.unit_name);
    }
    let axes = settings.get("axes");
    if let Some(line) = axes {
        let ends = all_numbers(&line.values);
        let [a, b, c, d] = std::array::from_fn(|n| ends.get(n).copied().unwrap_or_default());
        let mut own = SchoolAxes::new([a, b], [c, d]);
        if let [x, y] = texts(line.extra("names"))[..] {
            own = own.names(x, y);
        }
        if line.has("grid") {
            own = own.grid();
        }
        own.check().map_err(|_| line.wrong(AXES))?;
        figure.axes = Some(own);
    }
    // The line that says how large it is, or a place where one is missing.
    let at = scale.or(axes).map_or(end..end, |line| line.at.clone());
    figure.fits().map_err(|_| NotationError::new(at, WIDE))
}

fn written_axes(axes: &SchoolAxes) -> String {
    let [x, y] = axes.ranges();
    let mut out = format!("axes {} to {}, {} to {}", x[0], x[1], y[0], y[1]);
    add_words(&mut out, &[("grid", axes.has_grid())]);
    if axes.shown_names() != ["x", "y"] {
        out.push_str(&format!(" names {}", listed(axes.shown_names())));
    }
    out.push('\n');
    out
}

/// A number of the text and a way, with no more digits than these two have.
fn sum(number: &str, by: f32) -> Option<f64> {
    let digits = |text: &str| text.split_once('.').map_or(0, |(_, behind)| behind.len());
    let number = number.parse::<f64>().ok()?;
    // Six digits are more than a drag has, and fewer than those that are not exact.
    let by = format!("{by:.5e}").parse::<f64>().ok()?;
    let most = digits(&number.to_string()).max(digits(&by.to_string()));
    format!("{:.most$}", number + by).parse().ok()
}

fn written_point(point: &FigurePoint) -> String {
    let id = point.id().as_str();
    let pair = |ids: &[Id; 2]| listed(ids.iter().map(Id::as_str));
    let one = |id: &Id| listed([id.as_str()]);
    let how = match point.way() {
        Place::At(place) => format!("at {}", placed(*place)),
        Place::Between(ends, part) => format!("between {} {part}", pair(ends)),
        Place::Turned([from, about], degrees) => {
            format!("turned {} about {} {degrees}", one(from), one(about))
        }
        Place::Foot(of, line) => format!("foot {} on {}", one(of), pair(line)),
        Place::Crossing(a, b) => format!("crossing {} and {}", pair(a), pair(b)),
        Place::OnCircle(a, b) => format!("on-circle {} and {}", pair(a), pair(b)),
        Place::Circles(a, b) => format!("circles {} and {}", pair(a), pair(b)),
    };
    let mut out = format!("{} {how}", SPEECH.id(id));
    if point.shown_name() != id {
        out.push_str(&format!(" {}", quotes(point.shown_name())));
    }
    add_words(&mut out, &[("dot", point.has_dot())]);
    out.push('\n');
    out
}

fn written_mark(mark: &FigureMark) -> String {
    let word = match mark.kind() {
        Kind::Segment(_) => "segment",
        Kind::Line(_) => "line",
        Kind::Arrow(_) => "arrow",
        Kind::Polygon(_) => "polygon",
        Kind::Circle(_) => "circle",
        Kind::Arc(_) => "arc",
        Kind::Angle(_) => "angle",
        Kind::Equal(..) => "equal",
        Kind::Length(_) => "length",
        Kind::Brace(_) => "brace",
        Kind::Curve(_) if mark.formula().is_some() => "curve",
        Kind::Curve(_) => "path",
    };
    let mut out = format!("{word} {}", listed(mark.ends().iter().map(Id::as_str)));
    if let Some((formula, [from, to])) = mark.formula() {
        out.push_str(&format!("{formula} from {from} to {to}"));
    } else if let Kind::Curve(values) = mark.kind() {
        let place = |at: &[f64; 2]| {
            let there = at.iter().all(|v| v.is_finite());
            if there { placed(*at) } else { "gap".into() }
        };
        out.push_str(&values.iter().map(place).collect::<Vec<_>>().join(" -> "));
    }
    let usual = matches!(mark.kind(), Kind::Brace(_)).then_some("");
    if mark.own_text() != usual {
        out.push_str(&format!(" {}", quotes(mark.own_text().unwrap_or_default())));
    }
    if let Kind::Equal(_, strokes @ 2..) = mark.kind() {
        out.push_str(&format!(" strokes {strokes}"));
    }
    match mark.drawn_tone() {
        FigureTone::Plain => {}
        FigureTone::Help => out.push_str(" help"),
        FigureTone::Series(at) => out.push_str(&format!(" color {}", u16::from(at) + 1)),
    }
    add_words(
        &mut out,
        &[
            ("dashed", mark.is_dashed()),
            ("filled", mark.is_filled()),
            ("other-side", mark.is_turned()),
        ],
    );
    out.push('\n');
    out
}

#[cfg(test)]
impl Figure {
    /// Every text of the notation that a user can see, for a test of the translations.
    pub(crate) fn said() -> Vec<&'static str> {
        let mut all = SPEECH.said();
        all.extend(SAID);
        all.extend(HINTS.map(|(_, means)| means));
        all.extend(super::formula::SAID);
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::drawing::phrase::tests::{Tried, offered, wrong};

    const TEXT: &str = r#"
scale 54
unit "cm"
axes -3 to 5, -2.5 to 4 grid names t, "v in m"
A at 0, 0
B at 6, -0.25 "B₁" dot
C turned B about A 60
D between A, B 0.5 ""
F foot C on A, B
S crossing A, C and D, C dot
K circles A, B and B, A
"line" on-circle A, B and A, C
polygon A, B, C filled color 1
segment A, C "b" help dashed other-side
line A, B
arrow A, B color 256
circle A, B
arc A, B, C
angle B, A, C "α" filled
equal A, D
equal D, B strokes 3
length A, B
brace A, B "c = 6"
curve 0.5(x - 1)^2 - 1 from -3 to 5 "f"
path 0, 0 -> 1, 0.5 -> gap -> 2, 1e3
"#;

    #[test]
    fn a_figure_is_read_as_it_is_written() {
        let tried = Tried {
            speech: &SPEECH,
            hints: &HINTS,
            parse: Figure::parse,
            write: Figure::write,
            text: TEXT,
        };
        // Lines of the axis would be too long with the path to 1000.
        tried.holds();
        let whole = TEXT.replace(" -> gap", "");
        Tried {
            text: Box::leak(whole.into_boxed_str()),
            ..tried
        }
        .holds();
    }

    #[test]
    fn a_drag_changes_only_the_place_of_a_free_point() {
        let text = "A at 0, 0.25 # here\nB at 3, 0\nM between A, B 0.5\n\"at\" at 1, 1";
        let after = |part: &str, by: [f32; 2]| {
            let (range, with) = Figure::moved(text, &Id::new(part), by)?;
            let mut text = text.to_owned();
            text.replace_range(range, &with);
            Some(text)
        };
        let moved = after("point/0", [0.700_000_05, -0.3]).unwrap();
        assert_eq!(moved, text.replace("0, 0.25", "0.7, 0.55"));
        let moved = after("point/3", [-2.0, 2.0]).unwrap();
        assert_eq!(moved, text.replace("1, 1", "-1, -1"));
        // What is constructed follows, and has no place of its own. A has to stay apart from B.
        assert_eq!(after("point/2", [1.0, 0.0]), None);
        assert_eq!(after("point/9", [1.0, 0.0]), None);
        assert_eq!(after("point/0", [f32::NAN, 0.0]), None);
        assert_eq!(after("point/0", [1e9, 0.0]), None);
    }

    #[test]
    fn a_curve_is_that_of_its_formula() {
        let own = Figure::parse("curve x^2 from 0 to 2").unwrap();
        let host = FigureMark::function([0.0, 2.0], |x| x.powf(2.0));
        assert_eq!(own.marks()[0].curve_values(), host.curve_values());
    }

    #[test]
    fn mistakes_say_where_they_are() {
        let start = "A at 0, 0\nB at 4, 0\n";
        for (line, at, words) in [
            ("P between A, Q 0.5", "Q", SPEECH.unknown),
            ("P between A, Q 0.5\nQ at 1, 1", "P between A, Q 0.5", LATER),
            (
                "P crossing A, B and B, A",
                "P crossing A, B and B, A",
                NO_PLACE,
            ),
            ("P between A, B 1e9", "P between A, B 1e9", FAR),
            ("C at 0, 0\nsegment A, C", "segment A, C", ONE_PLACE),
            ("path gap", "path gap", GAPS),
            ("curve ln(x) from -2 to -1", "ln(x)", NO_VALUE),
            ("curve x from 2 to 1", "curve x from 2 to 1", WAY),
            ("axes 2 to 1, 0 to 1", "axes 2 to 1, 0 to 1", AXES),
            ("unit cm\nunit m", "unit m", TWICE),
            (
                "circle A, B\nscale 40 upwards 20",
                "scale 40 upwards 20",
                DISTORTED,
            ),
            ("scale 9000", "scale 9000", WIDE),
            ("scale 1e9", "1e9", SCALE.mistake),
        ] {
            let text = format!("{start}{line}");
            assert_eq!(wrong(Figure::parse, &text), (at.into(), words), "{line}");
        }
        for (line, at) in [
            ("curve 2 foo(x) from 0 to 1", "foo"),
            ("curve x + from 0 to 1", ""),
            ("curve \"x\" from 0 to 1", "\"x\""),
            ("equal A, B strokes 5", "5"),
            ("segment A B", "B"),
        ] {
            assert_eq!(
                wrong(Figure::parse, &format!("{start}{line}")).0,
                at,
                "{line}"
            );
        }
        // With a scale of its own a large figure has room.
        assert!(Figure::parse("A at 0, 0\nB at 5000, 0").is_err());
        assert!(Figure::parse("scale 1\nA at 0, 0\nB at 5000, 0").is_ok());
    }

    #[test]
    fn many_formulas_are_refused_before_they_take_long() {
        let formula = format!("sin(1e9 x){}", " + sin(99999999 x)".repeat(10));
        let line = format!("curve {formula} from 0 to 1\n");
        assert_eq!(wrong(Figure::parse, &line.repeat(400)).1, FORMULAS);
    }

    #[test]
    fn the_options_follow_the_line() {
        let ask = |marked: &str| offered(&SPEECH, marked);
        let start = "A at 0, 0\nB at 1, 0\n";
        assert_eq!(ask(&format!("{start}segment ¦")), ["A", "B"]);
        assert_eq!(ask(&format!("{start}segment A ¦")), [","]);
        assert_eq!(ask(&format!("{start}P crossing A, B ¦")), ["and"]);
        assert_eq!(ask(&format!("{start}po¦"))[0], "polygon");
        assert_eq!(ask("curve 2si¦"), ["sin()", "from", "asin()"]);
        assert!(ask("curve ¦").contains(&"x".into()));
        assert!(ask("curve x^2 ¦").contains(&"from".into()));
        assert!(ask("curve x^2 from ¦").contains(&"-2".into()));
    }
}
