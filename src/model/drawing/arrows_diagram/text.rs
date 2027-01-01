//! A commutative diagram as text: one line for each object and each arrow (`diagram-texts`).

use std::collections::BTreeSet;
use std::ops::Range;

use super::super::links::completed;
use super::super::notation::{NotationError, Word, before_caret, exact, lines, quotes};
use super::super::parts::{
    Aid, FARTHEST, NOT_DRAWN, Reader, Say, apart, free, guide, moved, readable,
};
#[cfg(test)]
use super::super::parts::{helps, offered};
use super::{
    CommutativeDiagram, DiagramArrow, DiagramCell, DiagramObject, Head, LabelSide, Look,
    MOST_ARROWS, MOST_COLUMNS, MOST_OBJECTS, Start, Universal,
};
use crate::model::base::{Id, MOST_AIDED, SourceHint, SourceOption};
use crate::model::drawing::Dash;

/// The sign of an arrow between arrows, which a name needs quotes for.
const MEANT: [&str; 1] = ["=>"];

const NOTHING: &str = "Write an object, such as: A \"$A$\" at 0, 0";
const ARROW: &str = "Write an arrow as: A -> B \"$f$\"";

const SIDES: [(&str, LabelSide, &str); 3] = [
    (
        "left",
        LabelSide::Left,
        "the label stands to the left of the way",
    ),
    (
        "right",
        LabelSide::Right,
        "the label stands to the right of the way",
    ),
    ("on", LabelSide::On, "the label stands on the arrow"),
];

/// How an arrow can look, in the order in which it is written.
const LOOKS: [(&str, &str); 8] = [
    ("mono", "a monomorphism: with a tail"),
    ("inclusion", "an inclusion: with a hook"),
    ("maps", "where an element goes: with a bar"),
    ("equal", "both ends are equal: two lines"),
    ("epi", "an epimorphism: with two heads"),
    ("iso", "an isomorphism: with its sign"),
    ("dashed", "it follows from the others"),
    ("over", "above the arrows that it crosses"),
];

const HINTS: [(&str, &str); 10] = [
    (
        "A \"$A$\" at 0, 0",
        "an object in a column and a row; a formula stands between $ and $",
    ),
    (
        "P \"$P$\" pullback at 1, 1",
        "the pullback of the square that begins here; or pushout",
    ),
    ("A -> B \"$f$\"", "an arrow with its label"),
    (
        "A -> B \"$g$\" epi",
        "how it looks: epi, mono, iso, inclusion, maps, equal, dashed or over",
    ),
    (
        "A -> B \"$h$\" left",
        "where the label stands: left, right or on",
    ),
    (
        "A -> B bend 30",
        "bent to its left by so many degrees; -30 is to its right",
    ),
    (
        "f: A -> B",
        "an arrow with a name, for the arrows between arrows",
    ),
    (
        "g: A -> B bend 40",
        "more than one arrow can lead to an object",
    ),
    ("f => g \"$\\alpha$\"", "an arrow from one arrow to another"),
    ("# note", "only for the reader"),
];

/// An arrow between objects or between arrows while the text is read.
struct Draft<'l> {
    /// The name that the text gives it.
    id: Option<&'l Word>,
    from: &'l Word,
    to: &'l Word,
    arrow: DiagramArrow,
    is_cell: bool,
}

impl CommutativeDiagram {
    /// Reads a diagram from a text with one line for each object and each arrow. What stands between dollar
    /// signs is a formula, as with [`CommutativeDiagram::formulas`]:
    ///
    /// ```
    /// # use rune_kit_extended::model::drawing::CommutativeDiagram;
    /// let text = r#"
    /// A "$A$" at 0, 0
    /// B "$B$" at 1, 0
    /// f: A -> B "$f$" bend 30
    /// g: A -> B "$g$" bend -30
    /// f => g "$\alpha$"
    /// "#;
    /// let diagram = CommutativeDiagram::parse(text)?;
    /// assert_eq!(diagram.arrows().count(), 2);
    /// # Ok::<(), rune_kit_extended::model::drawing::NotationError>(())
    /// ```
    ///
    /// Objects without a place stand in a row below the others. The identity of an arrow without a name is
    /// `A -> B`, with a number behind it where there are several.
    ///
    /// # Errors
    ///
    /// [`NotationError`] with the place and the reason.
    pub fn parse(text: &str) -> Result<CommutativeDiagram, NotationError> {
        let lines = lines(text)?;
        let (mut objects, mut places) = (Vec::new(), Vec::new());
        let mut drafts: Vec<Draft<'_>> = Vec::new();
        let mut taken = BTreeSet::new();
        for line in &lines {
            let reader = Reader::of(line);
            if line.words.iter().any(|w| w.is("->") || w.is("=>")) {
                if drafts.len() == MOST_ARROWS {
                    return Err(NotationError::new(line.at.clone(), "Too many arrows."));
                }
                drafts.push(arrow(reader)?);
                continue;
            }
            if objects.len() == MOST_OBJECTS {
                return Err(NotationError::new(line.at.clone(), "Too many objects."));
            }
            let (name, object, place) = object(reader)?;
            if !taken.insert(name.text.clone()) {
                let words = "There is an object with this name already.";
                return Err(NotationError::new(name.at.clone(), words));
            }
            objects.push(object);
            places.push(place);
        }
        if objects.is_empty() {
            return Err(NotationError::new(text.len()..text.len(), NOTHING));
        }
        for (object, place) in objects.iter_mut().zip(spread(&places)) {
            object.place = place;
        }
        let known = taken.clone();
        for draft in &drafts {
            if let Some(id) = draft.id
                && !taken.insert(id.text.clone())
            {
                let words = "There is an object or an arrow with this name already.";
                return Err(NotationError::new(id.at.clone(), words));
            }
        }
        let unknown = |word: &Word, words| Err(NotationError::new(word.at.clone(), words));
        let (mut arrows, mut cells) = (Vec::new(), Vec::new());
        // Arrows first: those between them may stand before them in the text.
        let (between, own): (Vec<_>, Vec<_>) = drafts.into_iter().partition(|d| d.is_cell);
        for draft in own {
            for end in [draft.from, draft.to] {
                if !known.contains(&end.text) {
                    return unknown(
                        end,
                        "There is no object with this name. Give it a line of its own.",
                    );
                }
            }
            let mut arrow = draft.arrow;
            arrow.id = identity(&mut taken, draft.id, &arrow, "->");
            arrows.push(arrow);
        }
        let known: BTreeSet<_> = arrows.iter().map(|a| a.id.as_str().to_owned()).collect();
        for draft in between {
            for end in [draft.from, draft.to] {
                if !known.contains(&end.text) {
                    return unknown(
                        end,
                        "There is no arrow with this name. Write its name before it, such as: f: A -> B",
                    );
                }
            }
            let arrow = draft.arrow;
            cells.push(DiagramCell {
                id: identity(&mut taken, draft.id, &arrow, "=>"),
                from: arrow.from,
                to: arrow.to,
                label: arrow.label,
                side: arrow.side,
            });
        }
        let diagram = CommutativeDiagram::new(objects, arrows);
        let diagram = diagram.and_then(|diagram| diagram.cells(cells));
        let diagram = diagram.map_err(|_| NotationError::new(0..0, NOT_DRAWN))?;
        Ok(diagram.formulas())
    }

    /// The diagram as text, without the way that stands out. [`CommutativeDiagram::parse`] reads it as the
    /// same one with formulas. It refuses the text of a diagram without objects, with an object, or an arrow
    /// at an end of another one, whose identity is empty, with a bend beyond 1,000 degrees, or that is longer
    /// than [`MOST_NOTATION_BYTES`](crate::model::drawing::MOST_NOTATION_BYTES).
    pub fn write(&self) -> String {
        let mut out = String::new();
        for object in &self.objects {
            let id = object.id.as_str();
            out.push_str(&apart(id, &MEANT));
            if object.name != id {
                out.push_str(&format!(" {}", quotes(&object.name)));
            }
            out.push_str(match object.universal {
                Some(Universal::Pullback) => " pullback",
                Some(Universal::Pushout) => " pushout",
                None => "",
            });
            let [column, row] = object.place.map(exact);
            out.push_str(&format!(" at {column}, {row}\n"));
        }
        if !self.arrows.is_empty() {
            out.push('\n');
        }
        for (arrow, _) in &self.arrows {
            let look = looks(arrow.look);
            let bend = arrow.bend.map(|bend| format!(" bend {}", exact(bend)));
            let looks = look + &bend.unwrap_or_default();
            let way = [&arrow.id, &arrow.from, &arrow.to];
            out.push_str(&line(way, "->", &arrow.label, arrow.side, &looks));
        }
        for (cell, _) in &self.cells {
            let way = [&cell.id, &cell.from, &cell.to];
            out.push_str(&line(way, "=>", &cell.label, cell.side, ""));
        }
        out
    }

    /// The change of a text that moves the object `id` by columns and rows, after the user dragged it: the
    /// bytes to replace, and by what. Objects without a place get the one at which they stand, so that only
    /// this one moves.
    pub fn moved(text: &str, id: &Id, by: [f32; 2]) -> Option<(Range<usize>, String)> {
        let objects = CommutativeDiagram::parse(text).ok()?.objects;
        let shown = |name: &str| {
            let own = objects.iter().find(|o| o.id.as_str() == name);
            own.map(|object| object.place)
        };
        let arrow = |words: &[Word]| words.iter().any(|w| w.is("->") || w.is("=>"));
        let lines = readable(text).filter(|words| !arrow(words));
        let lines = lines.map(|words| (words, 1));
        moved(text, lines, shown, id, by, [[0.0, MOST_COLUMNS]; 2])
    }

    /// What can stand at the byte `caret` of the text of a diagram. `say` gives the details in the language
    /// of the user, such as [`DrawingMessages::say`](crate::view::messages::DrawingMessages::say).
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        if text.len() > MOST_AIDED {
            return Vec::new();
        }
        let Some((words, typed)) = before_caret(text, caret) else {
            return Vec::new();
        };
        let known = Known::of(text, typed.start);
        let mut aid = Aid::new(text, typed, caret, say);
        let sign = words.iter().position(|w| w.is("->") || w.is("=>"));
        match (words.as_slice(), sign) {
            ([], _) => {
                for (names, sign, detail) in [
                    (&known.objects, "->", "an arrow from this object"),
                    (
                        &known.arrows,
                        "=>",
                        "an arrow from this arrow to another one",
                    ),
                ] {
                    for name in names {
                        aid.put(
                            &format!("{name} {sign}"),
                            detail,
                            &format!("{name} {sign} "),
                            0,
                        );
                    }
                }
                if aid.is_typing() {
                    aid.behind = true;
                    object_looks(&[], &mut aid);
                    aid.add("->", "an arrow to another object", "-> ", 0);
                    aid.add(":", "the name of an arrow", ": ", 0);
                } else {
                    let letters = ('A'..='Z').map(|c| c.to_string());
                    let more = (1..).map(|n| format!("A{n}"));
                    let mut all = letters.chain(more);
                    let free = all.find(|name| !known.has(name));
                    aid.names(free.iter(), "a new object");
                }
            }
            ([_, colon], None) if colon.is(":") => {
                aid.names(&known.objects, "the object where it begins");
            }
            ([_, colon, _], None) if colon.is(":") => {
                aid.put("->", "an arrow to another object", "-> ", 0);
            }
            ([first], None) => {
                let name = first.name().map(|name| apart(name, &MEANT));
                if name.is_some_and(|name| known.arrows.contains(&name)) {
                    aid.put("=>", "an arrow to another arrow", "=> ", 0);
                } else {
                    object_looks(&[], &mut aid);
                    aid.put("->", "an arrow to another object", "-> ", 0);
                }
            }
            ([_, rest @ ..], None) => object_looks(rest, &mut aid),
            (words, Some(at)) => {
                let is_cell = words[at].is("=>");
                let rest = &words[at + 1..];
                if let [_, rest @ ..] = rest {
                    arrow_looks(rest, is_cell, &mut aid);
                } else {
                    let names = if is_cell {
                        &known.arrows
                    } else {
                        &known.objects
                    };
                    aid.names(names, "where it leads");
                    if aid.is_typing() {
                        aid.behind = true;
                        arrow_looks(&[], is_cell, &mut aid);
                    }
                }
            }
        }
        aid.out
    }

    /// How a diagram is written, for the help beside its text.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        guide(&HINTS, say)
    }
}

/// What an object can still have.
fn object_looks(rest: &[Word], aid: &mut Aid<'_>) {
    let has = |name: &str| rest.iter().any(|w| w.is(name));
    if has("at") {
        return;
    }
    labels(rest, aid);
    if !has("pullback") && !has("pushout") {
        aid.more(
            "pullback",
            "the pullback of the square that begins here",
            "pullback",
            0,
        );
        aid.more(
            "pushout",
            "the pushout of the square that ends here",
            "pushout",
            0,
        );
    }
    aid.more("at", "its column and row", "at 0, 0", 0);
}

fn labels(rest: &[Word], aid: &mut Aid<'_>) {
    if rest.is_empty() {
        aid.more("\"$…$\"", "the formula that it shows", "\"$$\"", 2);
        aid.more("\"…\"", "the text that it shows", "\"\"", 1);
    }
}

/// What an arrow can still have.
fn arrow_looks(rest: &[Word], is_cell: bool, aid: &mut Aid<'_>) {
    let has = |name: &str| rest.iter().any(|w| w.is(name));
    if rest.last().is_some_and(|w| w.is("bend")) {
        return;
    }
    labels(rest, aid);
    if !is_cell {
        for (word, detail) in LOOKS {
            let begins = ["mono", "inclusion", "maps"];
            let other = begins.contains(&word) && begins.iter().any(|word| has(word));
            if !has(word) && !other {
                aid.more(word, detail, word, 0);
            }
        }
        if !has("bend") {
            aid.more("bend", "bent to its left by so many degrees", "bend 30", 0);
        }
    }
    if !SIDES.iter().any(|(word, ..)| has(word)) {
        for (word, _, detail) in SIDES {
            aid.more(word, detail, word, 0);
        }
    }
}

/// The names of a text besides the word that is being typed, as they are written.
struct Known {
    objects: Vec<String>,
    arrows: Vec<String>,
}

impl Known {
    fn of(text: &str, typed: usize) -> Known {
        let mut known = Known {
            objects: Vec::new(),
            arrows: Vec::new(),
        };
        for words in readable(text) {
            let Some(name) = words[0].name().filter(|_| words[0].at.start != typed) else {
                continue;
            };
            let name = apart(name, &MEANT);
            if words.get(1).is_some_and(|w| w.is(":")) {
                if !words.iter().any(|w| w.is("=>")) {
                    known.arrows.push(name);
                }
            } else if !words.iter().any(|w| w.is("->") || w.is("=>")) {
                known.objects.push(name);
            }
        }
        known
    }

    fn has(&self, name: &str) -> bool {
        self.objects
            .iter()
            .chain(&self.arrows)
            .any(|known| known == name)
    }
}

/// The places of all objects: those without one stand in rows below the others.
fn spread(given: &[Option<[f32; 2]>]) -> Vec<[f32; 2]> {
    if given.iter().all(Option::is_none) {
        // Fewer objects than columns and rows together, so that they always have room.
        let place = |at: usize| [(at % 10) as f32, (at / 10) as f32];
        return (0..given.len()).map(place).collect();
    }
    let places = completed(given.iter().copied()).into_iter().flatten();
    places
        .map(|place| place.map(|v| v.min(MOST_COLUMNS)))
        .collect()
}

/// The identity that an arrow without a name has.
fn unnamed(from: &Id, to: &Id, sign: &str) -> String {
    format!("{from} {sign} {to}")
}

fn identity(
    taken: &mut BTreeSet<String>,
    given: Option<&Word>,
    arrow: &DiagramArrow,
    sign: &str,
) -> Id {
    match given {
        Some(word) => Id::new(&word.text),
        None => Id::new(free(taken, &unnamed(&arrow.from, &arrow.to, sign))),
    }
}

/// The look of an arrow in words, each with a space before it.
fn looks(look: Look) -> String {
    let start = match look.start {
        Start::Plain => "",
        Start::Tail => " mono",
        Start::Hook => " inclusion",
        Start::Bar => " maps",
    };
    let mut out = start.to_owned();
    for (word, set) in [
        // Without a head it has two lines.
        (" equal", look.double),
        (" epi", look.head == Head::Two),
        (" iso", look.same),
        (" dashed", look.dash == Dash::Dashed),
        (" over", look.over),
    ] {
        if set {
            out.push_str(word);
        }
    }
    out
}

/// The line of an arrow with its identity and its ends.
fn line([id, from, to]: [&Id; 3], sign: &str, label: &str, side: LabelSide, looks: &str) -> String {
    let mut out = String::new();
    if id.as_str() != unnamed(from, to, sign) {
        out.push_str(&format!("{}: ", apart(id.as_str(), &MEANT)));
    }
    let [from, to] = [from, to].map(|id| apart(id.as_str(), &MEANT));
    out.push_str(&format!("{from} {sign} {to}"));
    if !label.is_empty() {
        out.push_str(&format!(" {}", quotes(label)));
    }
    out.push_str(looks);
    if let Some((word, ..)) = SIDES.iter().find(|(_, one, _)| *one == side) {
        out.push_str(&format!(" {word}"));
    }
    out.push('\n');
    out
}

type Placed<'l> = (&'l Word, DiagramObject, Option<[f32; 2]>);

fn object<'l>(mut reader: Reader<'l>) -> Result<Placed<'l>, NotationError> {
    let name = reader.name(NOTHING)?;
    let label = reader.quoted().unwrap_or(&name.text);
    let mut object = DiagramObject::new(&name.text, label, 0.0, 0.0);
    let mut place = None;
    while let Some(word) = reader.peek() {
        let universal = if word.is("pullback") {
            Some(Universal::Pullback)
        } else if word.is("pushout") {
            Some(Universal::Pushout)
        } else {
            None
        };
        if universal.is_some() {
            if object.universal.is_some() {
                return Err(reader.fail("This stands in the line already."));
            }
            object.universal = universal;
            reader.take();
        } else if reader.once("at")? {
            let range = 0.0..=MOST_COLUMNS;
            place = Some(reader.place(range, "Write a number from 0 to 100.")?);
        } else {
            return Err(
                reader.fail("An object can have a text in quotes, pullback, pushout and at.")
            );
        }
    }
    Ok((name, object, place))
}

fn arrow<'l>(mut reader: Reader<'l>) -> Result<Draft<'l>, NotationError> {
    let mut from = reader.name(ARROW)?;
    let mut id = None;
    if reader.takes(":") {
        id = Some(from);
        from = reader.name(ARROW)?;
    }
    let is_cell = reader.takes("=>");
    if !is_cell && !reader.takes("->") {
        return Err(reader.fail(ARROW));
    }
    let to = reader.name(ARROW)?;
    let mut arrow = DiagramArrow::new("", &from.text, &to.text);
    if let Some(label) = reader.quoted() {
        label.clone_into(&mut arrow.label);
    }
    while let Some(word) = reader.peek() {
        if let Some((_, side, _)) = SIDES.iter().find(|(name, ..)| word.is(name)) {
            if arrow.side != LabelSide::Auto {
                return Err(reader.fail("The label has a side already."));
            }
            arrow.side = *side;
            reader.take();
        } else if is_cell {
            return Err(reader
                .fail("An arrow between arrows can have a text in quotes, left, right and on."));
        } else if reader.once("bend")? {
            let words = "Write a number from -1000 to 1000.";
            arrow.bend = Some(reader.number(|v: &f32| v.abs() <= FARTHEST, words)?);
        } else {
            arrow = look(arrow, &mut reader)?;
        }
    }
    Ok(Draft {
        id,
        from,
        to,
        arrow,
        is_cell,
    })
}

/// Reads one word for the look of an arrow.
fn look(arrow: DiagramArrow, reader: &mut Reader<'_>) -> Result<DiagramArrow, NotationError> {
    let begins = arrow.look.start != Start::Plain;
    for (word, change) in [
        (
            "mono",
            DiagramArrow::mono as fn(DiagramArrow) -> DiagramArrow,
        ),
        ("inclusion", DiagramArrow::inclusion),
        ("maps", DiagramArrow::maps_to),
    ] {
        if reader.peek().is_some_and(|w| w.is(word)) {
            if begins {
                return Err(reader.fail("An arrow is only one of mono, inclusion and maps."));
            }
            reader.take();
            return Ok(change(arrow));
        }
    }
    for (word, change) in [
        (
            "equal",
            DiagramArrow::equal as fn(DiagramArrow) -> DiagramArrow,
        ),
        ("epi", DiagramArrow::epi),
        ("iso", DiagramArrow::iso),
        ("dashed", DiagramArrow::dashed),
        ("over", DiagramArrow::over),
    ] {
        if reader.once(word)? {
            return Ok(change(arrow));
        }
    }
    Err(reader.fail("An arrow can have a text in quotes, a look such as epi, a side and bend."))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "A \"$A$\" at 0, 0\nB pullback at 2, 0.5\nC\n\nf: A -> B \"$\\bar f$\" epi dashed bend -30 left # up\nA -> B \"g\" inclusion\nA -> B\nC -> C equal\nf => \"A -> B 2\" \"$\\alpha$\" on\n";

    #[test]
    fn a_drag_changes_only_a_place() {
        let after = |text: &str, id: &str, by: [f32; 2]| {
            let (range, with) = CommutativeDiagram::moved(text, &Id::new(id), by)?;
            let mut text = text.to_owned();
            text.replace_range(range, &with);
            Some(text)
        };
        let text = "A at 0, 0\nB at 1, 0 # right\nC\nf: A -> B\nB -> C";
        let moved = after(text, "B", [0.5, 1.0]).unwrap();
        let first = CommutativeDiagram::parse(text).unwrap();
        let now = CommutativeDiagram::parse(&moved).unwrap();
        assert!(moved.contains("B at 1.5, 1 # right\n"), "{moved}");
        assert_eq!(first.objects[2].place, now.objects[2].place);
        // No object stands before the first column.
        let back = after(text, "B", [-3.0, -3.0]).unwrap();
        assert!(back.contains("B at 0, 0 #"), "{back}");
    }

    #[test]
    fn a_text_reads_the_same_after_it_was_written() {
        let diagram = CommutativeDiagram::parse(TEXT).unwrap();
        assert_eq!(diagram.objects[2].place, [0.0, 1.5]);
        let ids: Vec<_> = diagram.arrows().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, ["f", "A -> B", "A -> B 2", "C -> C"]);
        assert_eq!(diagram.cells[0].0.id.as_str(), "f => A -> B 2");
        assert_eq!(
            CommutativeDiagram::parse(&diagram.write()).unwrap(),
            diagram,
            "{}",
            diagram.write()
        );
        let names = ["=>", "->", "a:b", "at", "a\nb"];
        let objects = names.map(|id| DiagramObject::new(id, "", 1.0 / 3.0, 100.0).pushout());
        let arrow = |id: &str| DiagramArrow::new(id, "=>", "->").label("\\ $\\n$");
        let arrows = vec![
            arrow("")
                .epi()
                .equal()
                .over()
                .iso()
                .maps_to()
                .bend(0.1)
                .side(LabelSide::Right),
            arrow("x").equal().epi().mono(),
            arrow("on").side(LabelSide::On),
        ];
        let cells = vec![
            DiagramCell::new("c", "x", "on"),
            DiagramCell::new("on => on", "on", "on"),
        ];
        let diagram = CommutativeDiagram::new(objects.to_vec(), arrows).unwrap();
        let diagram = diagram.cells(cells).unwrap().formulas();
        let text = diagram.write();
        assert!(
            CommutativeDiagram::parse(&text).is_err(),
            "an arrow needs a name"
        );
        let text = text.replacen("\"\": ", "e: ", 1);
        let again = CommutativeDiagram::parse(&text).unwrap();
        assert_eq!(again.arrows[0].0.look, diagram.arrows[0].0.look);
        assert_eq!(
            (&again.objects, &again.cells),
            (&diagram.objects, &diagram.cells)
        );
        assert_eq!(again.arrows[1..], diagram.arrows[1..]);
    }

    #[test]
    fn mistakes_say_where_they_are() {
        for (text, wrong) in [
            ("", ""),
            ("A\nA", "A"),
            ("A at 1", ""),
            ("A at -1, 0", "-1"),
            ("A at 0, 101", "101"),
            ("A pullback pushout", "pushout"),
            ("A big", "big"),
            ("A\nA -> B", "B"),
            ("A\nA ->", ""),
            ("A\nA -> A mono maps", "maps"),
            ("A\nA -> A iso iso", "iso"),
            ("A\nA -> A left on", "on"),
            ("A\nA -> A thick", "thick"),
            ("A\nA -> A bend x", "x"),
            ("A\nA: A -> A", "A"),
            ("A\nA => A", "A"),
            ("A\nf: A -> A\nf => f epi", "epi"),
            ("-> A", "->"),
        ] {
            let error = CommutativeDiagram::parse(text).unwrap_err();
            assert_eq!(&text[error.at.clone()], wrong, "{text}: {error}");
        }
        let many: String = (0..=MOST_OBJECTS).map(|n| format!("o{n}\n")).collect();
        assert_eq!(
            CommutativeDiagram::parse(&many).unwrap_err().words,
            "Too many objects."
        );
        let some: String = (0..MOST_OBJECTS).map(|n| format!("o{n}\n")).collect();
        assert!(CommutativeDiagram::parse(&some).is_ok());
        assert!(
            CommutativeDiagram::parse(&format!("p at 100, 100\n{}", some.replace("o199\n", "")))
                .is_ok()
        );
        let many = format!("A\n{}", "A -> A\n".repeat(MOST_ARROWS + 1));
        assert_eq!(
            CommutativeDiagram::parse(&many).unwrap_err().words,
            "Too many arrows."
        );
    }

    #[test]
    fn the_options_follow_the_line() {
        let at = |marked: &str| offered(marked, CommutativeDiagram::suggest);
        assert_eq!(at("¦"), ["A"]);
        assert_eq!(at("A\nf: A -> A\n¦"), ["A ->", "f =>", "B"]);
        assert_eq!(at("A\nB\nA -> ¦"), ["A", "B"]);
        assert_eq!(at("A\nf: ¦"), ["A"]);
        assert_eq!(at("A\nf: A -> A\nf => ¦"), ["f"]);
        assert_eq!(at("A \"x\" ¦"), ["pullback", "pushout", "at"]);
        assert_eq!(
            at("A -> A \"x\" mono left bend 3 ¦"),
            ["equal", "epi", "iso", "dashed", "over"]
        );
        assert!(at("A at 1, ¦").is_empty() && at("A -> A bend ¦").is_empty());
    }

    #[test]
    fn every_option_and_line_of_the_help_can_be_read() {
        let around = |line: &str| match line.chars().next() {
            Some('A' | 'P') if !line.contains("->") => line.to_owned(),
            _ if line.contains("=>") => format!("A\nB\nf: A -> B\ng: B -> A\n{line}"),
            _ => format!("A\nB\n{line}"),
        };
        helps(
            TEXT,
            around,
            CommutativeDiagram::suggest,
            CommutativeDiagram::hints,
            |text| CommutativeDiagram::parse(text).map(drop),
        );
    }
}
