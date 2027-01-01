//! A Feynman diagram as text: one line for each point and each particle (`figure-texts`).

use std::collections::BTreeMap;
use std::ops::Range;

use super::{
    FARTHEST_VERTEX, FeynmanDiagram, FeynmanLine, FeynmanVertex, MOST_PARTICLES, MOST_VERTICES,
    Particle, Role, VertexLook,
};
use crate::model::base::{Id, SourceHint, SourceOption};
use crate::model::drawing::notation::{NotationError, exact, quotes, written};
use crate::model::drawing::parts::{moved, readable};
use crate::model::drawing::phrase::{
    Extra, Form, Read, Say, Scale, Slot, Speech, Start, TONES, add_words, names, numbers, point,
    text, tone, written_tone,
};

const PLACE: Scale = Scale {
    whole: false,
    least: -FARTHEST_VERTEX as f64,
    most: FARTHEST_VERTEX as f64,
    mistake: "Write numbers from -100 to 100: a column and a row.",
};
const DEGREES: Scale = Scale {
    whole: false,
    least: f32::MIN as f64,
    most: f32::MAX as f64,
    mistake: "Write degrees, such as: bend 40",
};

const VERTICES: &str = "There are too many points.";
const LINES: &str = "There are too many particles.";
const ALONE: &str = "What comes in or goes out needs exactly one line with an arrow.";
const TAKEN: &str = "There is a line with this name already.";

const KIND: u8 = 1;
const LOOK: u8 = 2;
const MOMENTUM: u8 = 3;

const POINT: &[Extra] = &[Extra::new("at", "its column and row").with(&[Slot::Point(&PLACE)])];

/// The words of the looks, in the order of [`LOOKS`].
const LOOK_WORDS: &[Extra] = &[
    Extra::new("dot", "a dot").one_of(LOOK),
    Extra::new("bare", "nothing but the lines").one_of(LOOK),
    Extra::new("square", "a small square").one_of(LOOK),
    Extra::new("crossed", "a circle with a cross").one_of(LOOK),
    Extra::new("blob", "a large circle for what is not drawn in detail").one_of(LOOK),
];
const LOOKS: [VertexLook; 5] = [
    VertexLook::Dot,
    VertexLook::Bare,
    VertexLook::Square,
    VertexLook::Crossed,
    VertexLook::Blob,
];

const fn kind(word: &'static str, means: &'static str) -> Extra {
    Extra::new(word, means).one_of(KIND)
}

/// The words of the particles, in the order of [`Particle::ALL`].
const PARTICLES: &[Extra] = &[
    kind("fermion", "matter, such as an electron: an arrow"),
    kind("majorana", "its own antiparticle: two arrows"),
    kind("photon", "light: a wave"),
    kind("boson", "a boson without a charge: a wave"),
    kind(
        "charged-boson",
        "a boson with a charge: a wave with an arrow",
    ),
    kind("gluon", "a gluon: a coil"),
    kind("scalar", "a particle without spin: a dashed line"),
    kind(
        "charged-scalar",
        "one with a charge: a dashed line with an arrow",
    ),
    kind("ghost", "a ghost: a dotted line with an arrow"),
    kind("graviton", "a graviton: a double wave"),
    kind("gaugino", "the partner of a boson: a wave with a line"),
    kind("gluino", "the partner of a gluon: a coil with a line"),
    kind("plain", "a line that says nothing about its kind"),
];

const LINE: &[Extra] = &[
    Extra::new("momentum", "an arrow beside it, with its name")
        .with(&[Slot::Text])
        .one_of(MOMENTUM),
    Extra::new("momentum-back", "an arrow the other way, with its name")
        .with(&[Slot::Text])
        .one_of(MOMENTUM),
    Extra::new("bend", "how far it bends to the left, in degrees")
        .with(&[Slot::Number(&DEGREES, "40")]),
    Extra::new("strong", "stronger than the others"),
    Extra::new("as", "a name of its own for the application").with(&[Slot::Text]),
];

const NAME: &str = "the name that it shows";

static FORMS: [Form; 4] = [
    Form::new("in", "a particle that comes in", Start::New(1))
        .label(NAME)
        .can(&[POINT, LOOK_WORDS]),
    Form::new("out", "a particle that goes out", Start::New(1))
        .label(NAME)
        .can(&[POINT, LOOK_WORDS]),
    Form::new("vertex", "a point where particles meet", Start::New(1))
        .label(NAME)
        .can(&[POINT, LOOK_WORDS]),
    Form::new("->", "a particle to another point", Start::Known(1))
        .with(&[Slot::Name(1)])
        .label(NAME)
        .can(&[PARTICLES, LINE, TONES]),
];

pub(super) static SPEECH: Speech = Speech {
    forms: &FORMS,
    name: ("v", "a new point"),
    empty: "Write a point, such as: a vertex",
    kind: "Write in, out or vertex for a new point, or an arrow for a particle.",
    unknown: "There is no point with this name. Give it a line of its own.",
    joins: false,
};

/// The help: how it is written, and what it means.
pub(super) const HINTS: [(&str, &str); 10] = [
    ("e in \"$e^-$\"", "a particle that comes in, with its name"),
    ("m out \"$\\mu^-$\"", "a particle that goes out"),
    ("a vertex", "a point where particles meet"),
    (
        "b vertex blob",
        "a point with another look: bare, square, crossed or blob",
    ),
    (
        "e -> a",
        "a particle from one point to another, with an arrow",
    ),
    (
        "a -> b photon \"$\\gamma$\"",
        "a wave with a name; gluon, scalar and others look different",
    ),
    ("a -> b momentum \"$p$\"", "with an arrow for the momentum"),
    ("a -> b bend 40", "bends to the left; a minus to the right"),
    (
        "a vertex at 1, 0.5",
        "its column and row; or drag it in the drawing",
    ),
    ("# note", "only for the reader"),
];

#[cfg(test)]
const SAID: [&str; 4] = [VERTICES, LINES, ALONE, TAKEN];

impl FeynmanDiagram {
    /// Reads a diagram from a text with one line for each point and each particle:
    ///
    /// ```
    /// # use rune_kit_extended::model::drawing::FeynmanDiagram;
    /// let text = r#"
    /// e in "$e^-$"
    /// p in "$e^+$"
    /// a vertex
    /// light out "$\gamma$"
    ///
    /// e -> a
    /// a -> p
    /// a -> light photon
    /// "#;
    /// let diagram = FeynmanDiagram::parse(text)?;
    /// assert_eq!(diagram.lines().len(), 3);
    /// # Ok::<(), rune_kit_extended::model::drawing::NotationError>(())
    /// ```
    ///
    /// Names with dollar signs are [formulas](FeynmanDiagram::formulas).
    ///
    /// # Errors
    ///
    /// [`NotationError`] with the place and the reason.
    pub fn parse(text: &str) -> Result<FeynmanDiagram, NotationError> {
        let read = SPEECH.read(text)?;
        let (mut vertices, mut lines) = (Vec::new(), Vec::new());
        let mut meet: BTreeMap<&str, usize> = BTreeMap::new();
        let mut same = Same::default();
        for line in &read {
            if line.form.word == "->" {
                if lines.len() == MOST_PARTICLES {
                    return Err(line.wrong(LINES));
                }
                for name in names(&line.values) {
                    *meet.entry(name).or_default() += 1;
                }
                lines.push(particle(line, &mut same));
            } else {
                if vertices.len() == MOST_VERTICES {
                    return Err(line.wrong(VERTICES));
                }
                vertices.push(vertex(line));
            }
        }
        for line in &read {
            let end = matches!(line.form.word, "in" | "out");
            if end && meet.get(line.id.name.as_str()) != Some(&1) {
                return Err(line.wrong(ALONE));
            }
        }
        // Points and particles share their names.
        let mut own: std::collections::BTreeSet<_> =
            vertices.iter().map(|v| v.id.clone()).collect();
        let arrows = read.iter().filter(|line| line.form.word == "->");
        for (line, read) in lines.iter().zip(arrows) {
            if !own.insert(line.id.clone()) {
                return Err(NotationError::new(read.place("as"), TAKEN));
            }
        }
        // Names, ends, places and limits are checked above.
        let diagram = FeynmanDiagram::new(vertices, lines);
        let diagram = diagram.map_err(|_| NotationError::new(0..0, "This cannot be drawn."))?;
        Ok(diagram.formulas(true))
    }

    /// The diagram as text, which [`FeynmanDiagram::parse`] reads as the same one, with formulas.
    /// `parse` refuses the text of a diagram without a point, with an identity that is empty, or that is
    /// longer than [`MOST_NOTATION_BYTES`](crate::model::drawing::MOST_NOTATION_BYTES).
    pub fn write(&self) -> String {
        let mut out = String::new();
        for vertex in &self.vertices {
            let id = vertex.id.as_str();
            let (word, usual) = match vertex.role {
                Role::Incoming => ("in", id),
                Role::Inner => ("vertex", ""),
                Role::Outgoing => ("out", id),
            };
            out.push_str(&format!("{} {word}", SPEECH.id(id)));
            if vertex.name != usual {
                out.push_str(&format!(" {}", quotes(&vertex.name)));
            }
            if vertex.look != VertexLook::Dot {
                let look = LOOKS.iter().zip(LOOK_WORDS);
                let word = look.filter(|(own, _)| **own == vertex.look);
                word.for_each(|(_, extra)| out.push_str(&format!(" {}", extra.word)));
            }
            if let Some([column, row]) = vertex.place {
                out.push_str(&format!(" at {}, {}", exact(column), exact(row)));
            }
            out.push('\n');
        }
        if !self.lines.is_empty() {
            out.push('\n');
        }
        let mut same = Same::default();
        for line in &self.lines {
            out.push_str(&written_line(line, &mut same));
        }
        out
    }

    /// The change of a text that moves the point `id` by columns and rows, after the user dragged it: the
    /// bytes to replace, and by what. While the library arranges the points, all of them get the place at
    /// which they stand, so that only this one moves.
    pub fn moved(text: &str, id: &Id, by: [f32; 2]) -> Option<(Range<usize>, String)> {
        let diagram = FeynmanDiagram::parse(text).ok()?;
        let shown = |name: &str| diagram.place(&Id::new(name));
        let lines = readable(text).filter(|words| !words.get(1).is_some_and(|w| w.is("->")));
        let lines = lines.map(|words| (words, 1));
        moved(
            text,
            lines,
            shown,
            id,
            by,
            [[-FARTHEST_VERTEX, FARTHEST_VERTEX]; 2],
        )
    }

    /// What can stand at the byte `caret` of the text of a diagram. `say` gives the details in the
    /// language of the user, such as
    /// [`DrawingMessages::say`](crate::view::messages::DrawingMessages::say).
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        SPEECH.suggest(text, caret, say)
    }

    /// How a diagram is written, for the help beside its text.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        SPEECH.hints(&HINTS, say)
    }
}

/// How many lines go from one point to another, for the names that lines get by themselves.
#[derive(Default)]
struct Same(BTreeMap<[String; 2], usize>);

impl Same {
    /// The identity of the next line between these: `a>b`, then `a>b 2`.
    fn id(&mut self, from: &str, to: &str) -> String {
        let count = self.0.entry([from.into(), to.into()]).or_default();
        *count += 1;
        if *count == 1 {
            format!("{from}>{to}")
        } else {
            format!("{from}>{to} {count}")
        }
    }
}

fn vertex(line: &Read) -> FeynmanVertex {
    let id = line.id.name.as_str();
    let name = line.label.as_deref();
    let vertex = match line.form.word {
        "in" => FeynmanVertex::incoming(id, name.unwrap_or(id)),
        "out" => FeynmanVertex::outgoing(id, name.unwrap_or(id)),
        _ => FeynmanVertex::new(id).named(name.unwrap_or_default()),
    };
    let mut looks = LOOKS.into_iter().zip(LOOK_WORDS);
    let look = looks.find(|(_, extra)| line.has(extra.word));
    let vertex = vertex.look(look.map_or(VertexLook::Dot, |(look, _)| look));
    match point(line.extra("at")) {
        Some([column, row]) => vertex.at(column as f32, row as f32),
        None => vertex,
    }
}

fn particle(line: &Read, same: &mut Same) -> FeynmanLine {
    let ends = names(&line.values);
    let [from, to] = [0, 1].map(|at| ends.get(at).copied().unwrap_or_default());
    let usual = same.id(from, to);
    let id = if line.has("as") {
        text(line.extra("as")).to_owned()
    } else {
        usual
    };
    let mut kinds = Particle::ALL.into_iter().zip(PARTICLES);
    let kind = kinds.find(|(_, extra)| line.has(extra.word));
    let kind = kind.map_or(Particle::Fermion, |(kind, _)| kind);
    let mut own = FeynmanLine::new(id, kind, from, to).tone(tone(line));
    own.name = line.label.clone().unwrap_or_default();
    for (word, along) in [("momentum", true), ("momentum-back", false)] {
        if line.has(word) {
            own.momentum = Some((text(line.extra(word)).to_owned(), along));
        }
    }
    own.bend = numbers(line.extra("bend")).first().map(|v| *v as f32);
    own.strong = line.has("strong");
    own
}

fn written_line(line: &FeynmanLine, same: &mut Same) -> String {
    let [from, to] = [&line.from, &line.to].map(|id| id.as_str());
    let mut out = format!("{} -> {}", written(from), written(to));
    if line.particle != Particle::Fermion {
        let words = Particle::ALL.iter().zip(PARTICLES);
        let word = words.filter(|(own, _)| **own == line.particle);
        word.for_each(|(_, extra)| out.push_str(&format!(" {}", extra.word)));
    }
    if !line.name.is_empty() {
        out.push_str(&format!(" {}", quotes(&line.name)));
    }
    if let Some((name, along)) = &line.momentum {
        let word = if *along { "momentum" } else { "momentum-back" };
        out.push_str(&format!(" {word} {}", quotes(name)));
    }
    if let Some(bend) = line.bend {
        out.push_str(&format!(" bend {}", exact(bend)));
    }
    add_words(&mut out, &[("strong", line.strong)]);
    out.push_str(&written_tone(line.tone));
    if same.id(from, to) != line.id.as_str() {
        out.push_str(&format!(" as {}", written(line.id.as_str())));
    }
    out.push('\n');
    out
}

#[cfg(test)]
impl FeynmanDiagram {
    /// Every text of the notation that a user can see, for a test of the translations.
    pub(crate) fn said() -> Vec<&'static str> {
        let mut all = SPEECH.said();
        all.extend(SAID);
        all.extend(HINTS.map(|(_, means)| means));
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::drawing::phrase::tests::{Tried, offered, wrong};

    const TEXT: &str = r#"
e in "$e^-$" at 0, 0.4
nu in square
a vertex "A" blob
b vertex
out out "" bare

e -> a momentum "$p_1$"
a -> nu photon "$\gamma$" momentum-back "$p_2$" bend -40 strong color 1
a -> b
a -> b gluon as "own name"
b -> a
a -> b quiet
b -> out ghost
"#;

    #[test]
    fn a_drag_gives_each_point_its_place() {
        let after = |text: &str, id: &str, by: [f32; 2]| {
            let (range, with) = FeynmanDiagram::moved(text, &Id::new(id), by)?;
            let mut text = text.to_owned();
            text.replace_range(range, &with);
            Some(text)
        };
        let text = "a in\nb vertex # here\nc out\na -> b\nb -> c";
        let moved = after(text, "b", [0.5, 1.0]).unwrap();
        assert_eq!(moved.matches(" at ").count(), 3, "{moved}");
        assert!(moved.contains(" # here\n"), "{moved}");
        let places = |text: &str| {
            let diagram = FeynmanDiagram::parse(text).unwrap();
            ["a", "b", "c"].map(|id| diagram.place(&Id::new(id)).unwrap())
        };
        let (old, new) = (places(text), places(&moved));
        assert_eq!((old[0], old[2]), (new[0], new[2]));
        assert!((new[1][0] - old[1][0] - 0.5).abs() < 0.01, "{new:?}");
        assert!((new[1][1] - old[1][1] - 1.0).abs() < 0.01, "{new:?}");
        // From then on only its own line changes.
        let again = after(&moved, "b", [-0.5, 0.0]).unwrap();
        let changed = moved.lines().zip(again.lines()).filter(|(a, b)| a != b);
        assert_eq!(changed.count(), 1);
    }

    #[test]
    fn a_diagram_is_read_as_it_is_written() {
        Tried {
            speech: &SPEECH,
            hints: &HINTS,
            parse: FeynmanDiagram::parse,
            write: FeynmanDiagram::write,
            text: TEXT,
        }
        .holds();
        let diagram = FeynmanDiagram::parse(TEXT).unwrap();
        let ids: Vec<_> = diagram
            .lines()
            .iter()
            .map(|line| line.id().as_str())
            .collect();
        assert_eq!(
            ids,
            ["e>a", "a>nu", "a>b", "own name", "b>a", "a>b 3", "b>out"]
        );
        assert_eq!(diagram.vertices()[0].name(), "$e^-$");
        for kind in Particle::ALL {
            let points = vec![
                FeynmanVertex::new("x"),
                FeynmanVertex::new("y").at(0.1, 1.0 / 3.0),
            ];
            let line = FeynmanLine::new("l", kind, "x", "y").momentum("");
            let diagram = FeynmanDiagram::new(points, vec![line])
                .unwrap()
                .formulas(true);
            assert_eq!(FeynmanDiagram::parse(&diagram.write()).unwrap(), diagram);
        }
    }

    #[test]
    fn mistakes_say_where_they_are() {
        for (text, at, words) in [
            ("e in", "e in", ALONE),
            ("a vertex\ne out\na -> e\na -> e", "e out", ALONE),
            ("a vertex\na -> b", "b", SPEECH.unknown),
            ("a vertex\na -> a as a", "as", TAKEN),
            ("a vertex at 101, 0", "101", PLACE.mistake),
            ("a", "", SPEECH.kind),
        ] {
            assert_eq!(
                wrong(FeynmanDiagram::parse, text),
                (at.into(), words),
                "{text}"
            );
        }
        assert_eq!(
            wrong(FeynmanDiagram::parse, "a vertex\na -> a photon gluon").0,
            "gluon"
        );
    }

    #[test]
    fn the_options_follow_the_line() {
        let ask = |marked: &str| offered(&SPEECH, marked);
        assert_eq!(ask("a vertex\nb vertex\n¦"), ["v1", "a ->", "b ->"]);
        // A name that is there leads on, a new one gets a line of its own.
        assert_eq!(ask("a vertex\na ¦"), ["->"]);
        assert_eq!(ask("a vertex\nb ¦"), ["in", "out", "vertex"]);
        assert_eq!(ask("a vertex\nb vertex\na -> ¦"), ["a", "b"]);
        assert_eq!(ask("a vertex\na -> a ph¦"), ["photon"]);
        assert!(!ask("a vertex\na -> a photon ¦").contains(&"gluon".into()));
    }
}
