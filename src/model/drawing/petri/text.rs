//! A Petri net as text: one line for each place, transition and arc (`diagram-texts`).

use std::collections::BTreeMap;
use std::ops::Range;

use super::super::links::completed;
use super::super::notation::{NotationError, Word, before_caret, exact, lines, quotes};
use super::super::parts::{Aid, FARTHEST, NOT_DRAWN, Reader, Say, apart, guide, moved, readable};
#[cfg(test)]
use super::super::parts::{helps, offered};
use super::{MOST_ARCS, MOST_PLACES, NetArc, NetPlace, NetTransition, PetriNet};
use crate::model::base::{Id, MOST_AIDED, SourceHint, SourceOption};

/// The words that begin a line.
const MEANT: [&str; 2] = ["place", "transition"];

const NOTHING: &str = "Write a place, such as: place p1 tokens 1";
const BEGIN: &str = "Begin the line with place or transition, or write an arc, such as: p1 -> t1";
const ARC: &str = "Write an arc as: p1 -> t1";
const COUNT: &str = "Write a whole number, such as: 2";

const HINTS: [(&str, &str); 9] = [
    ("place p1", "a place that holds tokens"),
    (
        "place p2 \"Key\" tokens 1",
        "a place with one token at first",
    ),
    ("place p3 room 2", "a place that takes at most two tokens"),
    ("transition t1 \"Take\"", "takes tokens and gives others"),
    (
        "place p4 at 1, 0.5",
        "its column and row; or drag it in the drawing",
    ),
    ("p1 -> t1", "the transition takes a token from here"),
    ("t1 -> p2: 2", "the transition gives two tokens"),
    ("p3 -> t1 blocks", "it fires only while this place is empty"),
    ("# note", "only for the reader"),
];

impl PetriNet {
    /// Reads a net from a text with one line for each place, transition and arc:
    ///
    /// ```
    /// # use rune_kit_extended::model::drawing::PetriNet;
    /// let text = r#"
    /// place full "Full" tokens 3 at 0, 0
    /// place empty "Empty" room 3 at 2, 0
    /// transition pour "Pour" at 1, 0
    /// full -> pour
    /// pour -> empty: 1
    /// "#;
    /// let net = PetriNet::parse(text)?;
    /// assert_eq!(net.transitions()[0].name(), "Pour");
    /// # Ok::<(), rune_kit_extended::model::drawing::NotationError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`NotationError`] with the place and the reason.
    pub fn parse(text: &str) -> Result<PetriNet, NotationError> {
        let (mut places, mut gates, mut arcs) = (Vec::new(), Vec::new(), Vec::new());
        // What each name is: a place or a transition.
        let mut known = BTreeMap::new();
        let lines = lines(text)?;
        for line in &lines {
            let first = &line.words[0];
            let kind = MEANT.into_iter().find(|word| first.is(word));
            if kind.is_none() {
                if !line.words.iter().any(|w| w.is("->")) {
                    return Err(NotationError::new(first.at.clone(), BEGIN));
                }
                if arcs.len() == MOST_ARCS {
                    return Err(NotationError::new(line.at.clone(), "Too many arcs."));
                }
                arcs.push(arc(Reader::of(line))?);
                continue;
            }
            if known.len() == MOST_PLACES {
                let words = "Too many places and transitions.";
                return Err(NotationError::new(line.at.clone(), words));
            }
            let mut reader = Reader::of(line);
            reader.take();
            let form = if kind == Some("place") {
                NOTHING
            } else {
                "Write a transition, such as: transition t1"
            };
            let name = reader.name(form)?;
            if known.insert(name.text.as_str(), kind).is_some() {
                let words = "There is a place or a transition with this name already.";
                return Err(NotationError::new(name.at.clone(), words));
            }
            if kind == Some("place") {
                places.push(place(name, reader)?);
            } else {
                gates.push(gate(name, reader)?);
            }
        }
        if known.is_empty() {
            return Err(NotationError::new(text.len()..text.len(), NOTHING));
        }
        for (from, to, _) in &arcs {
            for end in [from, to] {
                if !known.contains_key(end.text.as_str()) {
                    let words = "There is no place or transition with this name.";
                    return Err(NotationError::new(end.at.clone(), words));
                }
            }
            if known[from.text.as_str()] == known[to.text.as_str()] {
                let words =
                    "An arc leads from a place to a transition, or from a transition to a place.";
                return Err(NotationError::new(to.at.clone(), words));
            }
        }
        for (_, to, arc) in &arcs {
            if arc.blocks && known[to.text.as_str()] == Some("place") {
                let words = "Only an arc from a place to a transition can block.";
                return Err(NotationError::new(to.at.clone(), words));
            }
        }
        let arcs: Vec<_> = arcs.into_iter().map(|(.., arc)| arc).collect();
        PetriNet::new(places, gates, &arcs).map_err(|_| NotationError::new(0..0, NOT_DRAWN))
    }

    /// The net as text, with the tokens as they were at first. [`PetriNet::parse`] reads it as the same net
    /// again. It refuses the text of a net without places and transitions, with an empty name of one,
    /// with a place farther out than 1,000, or that is longer than
    /// [`MOST_NOTATION_BYTES`](crate::model::drawing::MOST_NOTATION_BYTES).
    pub fn write(&self) -> String {
        let mut out = String::new();
        let label = |id: &str, name: &str| {
            if name == id {
                String::new()
            } else {
                format!(" {}", quotes(name))
            }
        };
        let at = |place: Option<[f32; 2]>| {
            place.map_or_else(String::new, |[column, row]| {
                format!(" at {}, {}", exact(column), exact(row))
            })
        };
        for place in &self.places {
            let id = place.id.as_str();
            out.push_str(&format!(
                "place {}{}",
                apart(id, &MEANT),
                label(id, &place.name)
            ));
            if place.tokens > 0 {
                out.push_str(&format!(" tokens {}", place.tokens));
            }
            if let Some(room) = place.room {
                out.push_str(&format!(" room {room}"));
            }
            out.push_str(&at(place.place));
            out.push('\n');
        }
        for gate in &self.gates {
            let id = gate.id.as_str();
            let (name, label) = (apart(id, &MEANT), label(id, &gate.name));
            out.push_str(&format!("transition {name}{label}{}\n", at(gate.place)));
        }
        if !self.ways.is_empty() {
            out.push('\n');
        }
        for way in &self.ways {
            let place = apart(self.places[way.place].id.as_str(), &MEANT);
            let gate = apart(self.gates[way.gate].id.as_str(), &MEANT);
            let [from, to] = if way.takes {
                [place, gate]
            } else {
                [gate, place]
            };
            out.push_str(&format!("{from} -> {to}"));
            if way.tokens != 1 {
                out.push_str(&format!(": {}", way.tokens));
            }
            if way.blocks {
                out.push_str(" blocks");
            }
            out.push('\n');
        }
        out
    }

    /// The change of a text that moves the place or the transition `id` by columns and rows, after the
    /// user dragged it: the bytes to replace, and by what. Those without a place get theirs if others have
    /// one. `None` if the library arranges all of them.
    pub fn moved(text: &str, id: &Id, by: [f32; 2]) -> Option<(Range<usize>, String)> {
        let net = PetriNet::parse(text).ok()?;
        let all = net.places.iter().map(|p| (&p.id, p.place));
        let all: BTreeMap<_, _> = {
            let all: Vec<_> = all
                .chain(net.gates.iter().map(|g| (&g.id, g.place)))
                .collect();
            let places = completed(all.iter().map(|(_, place)| *place));
            all.iter().map(|(id, _)| id.as_str()).zip(places).collect()
        };
        let lines = readable(text).filter(|words| {
            let arc = words.iter().any(|w| w.is("->"));
            !arc && MEANT.iter().any(|word| words[0].is(word))
        });
        let lines = lines.map(|words| (words, 2));
        let shown = |name: &str| *all.get(name)?;
        moved(text, lines, shown, id, by, [[-FARTHEST, FARTHEST]; 2])
    }

    /// What can stand at the byte `caret` of the text of a net. `say` gives the details in the language of
    /// the user, such as [`DrawingMessages::say`](crate::view::messages::DrawingMessages::say).
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        if text.len() > MOST_AIDED {
            return Vec::new();
        }
        let Some((words, typed)) = before_caret(text, caret) else {
            return Vec::new();
        };
        let [places, gates] = MEANT.map(|kind| names(text, kind, typed.start));
        let mut aid = Aid::new(text, typed, caret, say);
        let arrow = words.iter().position(|w| w.is("->"));
        match (words.as_slice(), arrow) {
            ([], _) => {
                aid.put("place", "a place that holds tokens", "place ", 0);
                aid.put(
                    "transition",
                    "takes tokens and gives others",
                    "transition ",
                    0,
                );
                if aid.is_typing() {
                    aid.add("->", "an arc", "-> ", 0);
                }
                for (names, detail) in [
                    (&places, "an arc from this place"),
                    (&gates, "an arc from this transition"),
                ] {
                    for name in names {
                        aid.put(&format!("{name} ->"), detail, &format!("{name} -> "), 0);
                    }
                }
            }
            (words, Some(at)) if at + 1 == words.len() => {
                let from = at.checked_sub(1).and_then(|at| words[at].name());
                let from = from.map(|name| apart(name, &MEANT));
                if from.is_some_and(|from| gates.contains(&from)) {
                    aid.names(&places, "a place");
                } else {
                    aid.names(&gates, "a transition");
                }
                if aid.is_typing() {
                    aid.add(":", "more than one token", ": 2", 0);
                }
            }
            (words, Some(at)) => {
                let counted = words[at..].iter().any(|w| w.is(":"));
                let first = words[0].name().map(|name| apart(name, &MEANT));
                if words.last().is_some_and(|w| w.is(":") || w.is("blocks")) {
                    return Vec::new();
                }
                if !counted {
                    aid.put(":", "more than one token", ": 2", 0);
                }
                if first.is_some_and(|name| places.contains(&name)) {
                    let detail = "it fires only while this place is empty";
                    aid.put("blocks", detail, "blocks", 0);
                }
            }
            ([kind], None) if MEANT.iter().any(|word| kind.is(word)) => {
                if aid.is_typing() {
                    aid.behind = true;
                    looks(kind, &[], &mut aid);
                } else {
                    let (letter, detail) = if kind.is("place") {
                        ("p", "a new place")
                    } else {
                        ("t", "a new transition")
                    };
                    let mut all = (1..).map(|n| format!("{letter}{n}"));
                    let free = all.find(|name| !places.contains(name) && !gates.contains(name));
                    aid.names(free.iter(), detail);
                }
            }
            ([one], None) => {
                if one.name().is_some() {
                    aid.put("->", "an arc", "-> ", 0);
                }
            }
            ([kind, _, rest @ ..], None) => looks(kind, rest, &mut aid),
        }
        aid.out
    }

    /// How a net is written, for the help beside its text.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        guide(&HINTS, say)
    }
}

/// What a place or a transition can still have.
fn looks(kind: &Word, rest: &[Word], aid: &mut Aid<'_>) {
    let has = |name: &str| rest.iter().any(|w| w.is(name));
    let open = |name: &str| rest.last().is_some_and(|w| w.is(name));
    if has("at") || open("tokens") || open("room") {
        return;
    }
    if rest.is_empty() {
        aid.more("\"…\"", "the name that it shows", "\"\"", 1);
    }
    if kind.is("place") {
        if !has("tokens") {
            aid.more("tokens", "how many it has at first", "tokens 1", 0);
        }
        if !has("room") {
            aid.more("room", "how many it takes at most", "room 1", 0);
        }
    }
    aid.more("at", "its column and row", "at 0, 0", 0);
}

/// The names of the places or the transitions, as they are written, without the one that is being typed.
fn names(text: &str, kind: &str, typed: usize) -> Vec<String> {
    let own = readable(text).filter(|words| words[0].is(kind));
    let name = own.filter_map(|words| words.into_iter().nth(1));
    let name = name.filter(|word| word.at.start != typed);
    name.filter_map(|word| Some(apart(word.name()?, &MEANT)))
        .collect()
}

fn count(reader: &mut Reader<'_>, least: u32) -> Result<u32, NotationError> {
    reader.number(|n| *n >= least, COUNT)
}

const FAR: &str = "Write a number from -1000 to 1000.";

fn place(name: &Word, mut reader: Reader<'_>) -> Result<NetPlace, NotationError> {
    let label = reader.quoted().unwrap_or(&name.text);
    let mut place = NetPlace::new(&name.text, label);
    while !reader.is_done() {
        if reader.once("tokens")? {
            place.tokens = count(&mut reader, 0)?;
        } else if reader.once("room")? {
            place.room = Some(count(&mut reader, 0)?);
        } else if reader.once("at")? {
            place.place = Some(reader.place(-FARTHEST..=FARTHEST, FAR)?);
        } else {
            return Err(reader.fail("A place can have a text in quotes, tokens, room and at."));
        }
    }
    if place.room.is_some_and(|room| room < place.tokens) {
        let words = "It has more tokens than there is room for.";
        return Err(NotationError::new(name.at.clone(), words));
    }
    Ok(place)
}

fn gate(name: &Word, mut reader: Reader<'_>) -> Result<NetTransition, NotationError> {
    let label = reader.quoted().unwrap_or(&name.text);
    let mut gate = NetTransition::new(&name.text, label);
    while !reader.is_done() {
        if !reader.once("at")? {
            return Err(reader.fail("A transition can have a text in quotes and at."));
        }
        gate.place = Some(reader.place(-FARTHEST..=FARTHEST, FAR)?);
    }
    Ok(gate)
}

fn arc<'l>(mut reader: Reader<'l>) -> Result<(&'l Word, &'l Word, NetArc), NotationError> {
    let from = reader.name(ARC)?;
    if !reader.takes("->") {
        return Err(reader.fail(ARC));
    }
    let to = reader.name(ARC)?;
    let mut arc = NetArc::new(&from.text, &to.text);
    if reader.takes(":") {
        arc.tokens = count(&mut reader, 1)?;
    }
    arc.blocks = reader.takes("blocks");
    if reader.is_done() {
        Ok((from, to, arc))
    } else {
        Err(reader.fail("Behind an arc stand only : with a number, and blocks."))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "place full \"Full\" tokens 3 at 0, 0\nplace empty room 3 at 2, 0.5\ntransition pour \"Pour it\" at 1, 0 # over\n\nfull -> pour: 2\npour -> empty\nempty -> pour blocks\n";

    #[test]
    fn a_drag_changes_only_a_place() {
        let after = |text: &str, id: &str, by: [f32; 2]| {
            let (range, with) = PetriNet::moved(text, &Id::new(id), by)?;
            let mut text = text.to_owned();
            text.replace_range(range, &with);
            Some(text)
        };
        let text = "place p at 0, 0 # one\ntransition \"at\" at 1, 0\nplace q\np -> \"at\"";
        let moved = after(text, "at", [0.25, -1.0]).unwrap();
        // The one without a place stands below the others, and stays there.
        let placed = text.replace("place q", "place q at 0, 1");
        assert_eq!(moved, placed.replace("at 1, 0", "at 1.25, -1"));
        // Where none has a place, the library arranges them.
        assert_eq!(after("place p\nplace q", "p", [1.0, 0.0]), None);
        assert_eq!(after(text, "r", [1.0, 0.0]), None);
    }

    #[test]
    fn a_text_reads_the_same_after_it_was_written() {
        let net = PetriNet::parse(TEXT).unwrap();
        assert_eq!(
            (net.places.len(), net.gates.len(), net.ways.len()),
            (2, 1, 3)
        );
        assert!(net.ways[2].blocks && net.ways[0].tokens == 2);
        assert_eq!(
            PetriNet::parse(&net.write()).unwrap(),
            net,
            "{}",
            net.write()
        );
        let places = vec![
            NetPlace::new("place", "").at(1.0 / 3.0, -0.1),
            NetPlace::new("a\n\"b", "->").tokens(4_000_000_000),
        ];
        let gates = vec![NetTransition::new("transition", "transition")];
        let arcs = [NetArc::new("place", "transition").tokens(7).blocks()];
        let net = PetriNet::new(places, gates, &arcs).unwrap();
        assert_eq!(
            PetriNet::parse(&net.write()).unwrap(),
            net,
            "{}",
            net.write()
        );
    }

    #[test]
    fn mistakes_say_where_they_are() {
        for (text, wrong) in [
            ("", ""),
            ("p", "p"),
            ("place", ""),
            ("place p\ntransition p", "p"),
            ("place p tokens", ""),
            ("place p tokens -1", "-1"),
            ("place p tokens 1 tokens 2", "tokens"),
            ("place p tokens 3 room 2", "p"),
            ("place p at 1 2", "2"),
            ("place p at 1, 2000", "2000"),
            ("place p at 1,", ""),
            ("transition t tokens 1", "tokens"),
            ("place p\np -> t", "t"),
            ("place p\nplace q\np -> q", "q"),
            ("place p\ntransition t\nt -> p blocks", "p"),
            ("place p\ntransition t\nt -> p: 0", "0"),
            ("place p\ntransition t\nt -> p p", "p"),
            ("-> p", "->"),
        ] {
            let error = PetriNet::parse(text).unwrap_err();
            assert_eq!(&text[error.at.clone()], wrong, "{text}: {error}");
        }
        let many: String = (0..=MOST_PLACES).map(|n| format!("place p{n}\n")).collect();
        assert!(PetriNet::parse(&many).is_err());
        let many = format!(
            "place p\ntransition t\n{}",
            "p -> t\n".repeat(MOST_ARCS + 1)
        );
        assert_eq!(PetriNet::parse(&many).unwrap_err().words, "Too many arcs.");
    }

    #[test]
    fn the_options_follow_the_line() {
        let at = |marked: &str| offered(marked, PetriNet::suggest);
        assert_eq!(at("¦"), ["place", "transition"]);
        assert_eq!(at("place p1\ntransition t\nplace ¦"), ["p2"]);
        assert_eq!(at("place p ¦"), ["\"…\"", "tokens", "room", "at"]);
        assert_eq!(at("place p¦"), ["\"…\"", "tokens", "room", "at"]);
        assert_eq!(at("transition t \"T\" ¦"), ["at"]);
        assert_eq!(at("place p\ntransition t\np -> ¦"), ["t"]);
        assert_eq!(at("place p\ntransition t\np -> t ¦"), [":", "blocks"]);
        assert_eq!(at("place p\ntransition t\nt -> p ¦"), [":"]);
        assert!(at("place p tokens ¦").is_empty());
    }

    #[test]
    fn every_option_and_line_of_the_help_can_be_read() {
        let around = |line: &str| {
            if line.contains("->") {
                format!("place p1\nplace p2\nplace p3\ntransition t1\n{line}")
            } else {
                format!("{line}place last")
            }
        };
        helps(TEXT, around, PetriNet::suggest, PetriNet::hints, |text| {
            PetriNet::parse(text).map(drop)
        });
    }
}
