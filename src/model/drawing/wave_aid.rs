//! What helps to write WaveJSON: what can stand at the caret, how the parts are written, and where a
//! mistake is (`notation-source`).

#[cfg(feature = "bit-fields")]
use super::fields::BitFields;
use super::loose::{WaveError, WaveFault};
#[cfg(feature = "timing-diagrams")]
use super::timing::TimingDiagram;
use crate::model::base::aid::{Aid, Entry, Say, at_place, hints};
use crate::model::base::nested::{Nested, Slot};
use crate::model::base::{ModelError, SourceHint, SourceMistake, SourceOption};

/// The parts of a diagram.
const DIAGRAM: [Entry; 6] = [
    (
        "signal",
        "the signals, from top to bottom",
        "signal: [\n  ‸\n]",
    ),
    ("edge", "arrows between marks", "edge: ['‸']"),
    ("head", "what stands above", "head: { text: '‸' }"),
    ("foot", "what stands below", "foot: { text: '‸' }"),
    ("config", "settings of the drawing", "config: { ‸ }"),
    ("guides", "lines through all signals", "guides: [[1, '‸']]"),
];
const SIGNAL: [Entry; 7] = [
    ("name", "the name of the signal", "name: '‸'"),
    ("wave", "its levels, one sign for each step", "wave: '‸'"),
    ("data", "the words in its values", "data: '‸'"),
    (
        "node",
        "marks for arrows, one sign for each step",
        "node: '‸'",
    ),
    ("period", "how long a step is", "period: 2"),
    ("phase", "moves the signal to the left", "phase: 0.5"),
    ("activeLow", "it acts while it is low", "activeLow: true"),
];
const ROWS: [Entry; 3] = [
    ("{ name, wave }", "a signal", "{ name: '‸', wave: '01.0' }"),
    (
        "['…', …]",
        "a group with a name",
        "['‸',\n  { name: 'a', wave: '01.0' },\n]",
    ),
    ("{}", "an empty row", "{}"),
];
const WAVE: [Entry; 14] = [
    (".", "goes on as before", "."),
    ("0", "low", "0"),
    ("1", "high", "1"),
    ("p", "a clock that begins high", "p"),
    ("n", "a clock that begins low", "n"),
    ("=", "a value with a word from data", "="),
    ("3", "a value in a color, up to 9", "3"),
    ("x", "unknown", "x"),
    ("z", "not driven", "z"),
    ("|", "a gap", "|"),
    ("P", "a clock with arrows", "P"),
    ("h", "high without a slope", "h"),
    ("l", "low without a slope", "l"),
    ("u", "pulled up", "u"),
];
const ARROWS: [Entry; 7] = [
    ("~>", "a curve with an arrow", "~>"),
    ("->", "a line with an arrow", "->"),
    ("-|->", "with a step in the middle", "-|->"),
    ("-|>", "with a step at the end", "-|>"),
    ("|->", "with a step at the begin", "|->"),
    ("<->", "a measure", "<->"),
    ("+", "a measure between two lines", "+"),
];
const TITLES: [Entry; 3] = [
    ("text", "the words", "text: '‸'"),
    ("tick", "numbers for the lines, from this one", "tick: 0"),
    ("tock", "numbers for the steps, from this one", "tock: 0"),
];
const DIAGRAM_SETTINGS: [Entry; 3] = [
    ("hscale", "how wide a step is, up to 4", "hscale: 2"),
    ("step", "how much time a step is", "step: 10"),
    ("unit", "the unit of that time", "unit: 'ns'"),
];

/// The parts of a register or a packet.
const FIELDS: [Entry; 4] = [
    ("reg", "the fields, from bit 0 on", "reg: [\n  ‸\n]"),
    ("head", "what stands above", "head: { text: '‸' }"),
    ("config", "settings of the drawing", "config: { ‸ }"),
    (
        "groups",
        "names beside several fields",
        "groups: [[1, 2, '‸']]",
    ),
];
const FIELD: [Entry; 4] = [
    ("bits", "how many bits it has", "bits: 8"),
    ("name", "its name; without one it is reserved", "name: '‸'"),
    ("attr", "words below it, or its value", "attr: '‸'"),
    ("type", "its color, from 2 to 7", "type: 2"),
];
const FIELD_ROWS: [Entry; 3] = [
    ("{ bits, name }", "a field", "{ bits: 8, name: '‸' }"),
    ("{ bits }", "bits without a use", "{ bits: 8 }"),
    (
        "{ bits: 'open' }",
        "a field of a packet whose length varies",
        "{ bits: 'open', name: '‸' }",
    ),
];
const FIELD_SETTINGS: [Entry; 4] = [
    ("lanes", "in how many rows it stands", "lanes: 2"),
    ("bits", "how many bits all rows have", "bits: 32"),
    (
        "packet",
        "a packet with so many bits in a row",
        "packet: 32",
    ),
    (
        "offsets",
        "counts the bytes before each row",
        "offsets: true",
    ),
];

/// Offers names that the open object does not have yet, and what separates them.
fn names(aid: &mut Aid<'_>, place: &Nested, table: &[Entry]) {
    let free = table.iter().filter(|(name, ..)| !place.has(name));
    let free: Vec<Entry> = free.copied().collect();
    aid.all_apart(&place.typed, &free);
}

/// What follows a value, or stands in an empty text; `true` if the caret is there.
fn between(aid: &mut Aid<'_>, place: &Nested, whole: Entry) -> bool {
    match (place.slot, place.levels.last()) {
        (_, None) => {
            if aid.before.trim().is_empty() {
                aid.all(&place.typed, &[whole]);
            }
        }
        (Slot::After, Some(level)) => {
            let end = if level.object { "}" } else { "]" };
            let here = aid.here();
            aid.add(&here, ",", "and one more", ", ");
            aid.add(&here, end, "the end", end);
        }
        (Slot::Colon, _) => aid.add(&place.typed.clone(), ":", "its value", ": "),
        _ => return false,
    }
    true
}

/// The marks in all texts behind `node`.
fn marks(text: &str) -> Vec<char> {
    let mut out: Vec<char> = Vec::new();
    for part in text.split("node").skip(1) {
        let mut parts = part.splitn(3, ['\'', '"']);
        let sign = parts.next().is_some_and(|s| s.contains(':'));
        for mark in parts.next().filter(|_| sign).unwrap_or_default().chars() {
            if mark.is_alphanumeric() && !out.contains(&mark) {
                out.push(mark);
            }
        }
    }
    out
}

#[cfg(feature = "timing-diagrams")]
impl TimingDiagram {
    /// What can stand at the byte `caret` of a text in WaveJSON, which may have mistakes elsewhere. `say`
    /// gives the details in the language of the user, such as
    /// [`NotationMessages::say`](crate::view::messages::NotationMessages::say).
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        let Some(mut aid) = Aid::at(text, caret, say) else {
            return Vec::new();
        };
        let Some(place) = Nested::read(aid.before) else {
            return Vec::new();
        };
        let whole = (
            "{ signal: […] }",
            "a diagram",
            "{ signal: [\n  { name: 'clk', wave: 'p....' },\n  { name: '‸', wave: '01..0' },\n] }",
        );
        let path = place.path();
        let own = path.last().copied().unwrap_or_default();
        if place.quote.is_some() {
            let here = aid.here();
            match own {
                "wave" => aid.all(&here, &WAVE),
                "node" => {
                    aid.add(&here, ".", "no mark here", ".");
                    let used = marks(text);
                    if let Some(free) = ('a'..='z').find(|c| !used.contains(c)) {
                        aid.add(&here, &free.to_string(), "a new mark", &free.to_string());
                    }
                }
                "edge" => {
                    let written = &aid.before[place.typed.clone()];
                    let ended = written.chars().next_back();
                    let wants_mark = ended.is_none_or(|c| matches!(c, '>' | '-' | '~' | '+' | '|'));
                    if wants_mark {
                        for mark in marks(text) {
                            aid.add(&here, &mark.to_string(), "a mark", &mark.to_string());
                        }
                    } else if written.chars().count() == 1 {
                        aid.all(&here, &ARROWS);
                    }
                }
                _ => {}
            }
            return aid.done();
        }
        if between(&mut aid, &place, whole) {
            return aid.done();
        }
        let object = place.levels.last().is_some_and(|level| level.object);
        match (object, place.levels.len(), place.slot) {
            (true, 1, Slot::Name) => names(&mut aid, &place, &DIAGRAM),
            (true, _, Slot::Name) => match path.first().copied().unwrap_or_default() {
                "head" | "foot" => names(&mut aid, &place, &TITLES),
                "config" => names(&mut aid, &place, &DIAGRAM_SETTINGS),
                _ => names(&mut aid, &place, &SIGNAL),
            },
            (false, _, Slot::Value) => match own {
                "signal" => aid.all_apart(&place.typed, &ROWS),
                "edge" => aid.add(&place.typed, "'…'", "an arrow between two marks", "'‸'"),
                "guides" => {
                    aid.add(&place.typed, "[1, '…']", "a line with words", "[1, '‸']");
                }
                _ => {}
            },
            (true, _, Slot::Value) => value(&mut aid, &place, own),
            _ => {}
        }
        aid.done()
    }

    /// How WaveJSON is written, for the help beside a text.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        hints(&TIMING_HELP, say)
    }
}

/// A value whose name is known.
fn value(aid: &mut Aid<'_>, place: &Nested, name: &str) {
    let flag: [Entry; 2] = [("true", "yes", "true"), ("false", "no", "false")];
    match name {
        "name" | "wave" | "data" | "node" | "text" | "unit" | "attr" => {
            aid.all_apart(&place.typed, &[("'…'", "a text", "'‸'")]);
        }
        "activeLow" | "offsets" => aid.all_apart(&place.typed, &flag),
        "signal" | "edge" | "guides" | "reg" | "groups" => {
            aid.all_apart(&place.typed, &[("[…]", "a list", "[‸]")]);
        }
        "head" | "foot" | "config" => {
            aid.all_apart(&place.typed, &[("{…}", "values with names", "{ ‸ }")]);
        }
        _ => {}
    }
}

#[cfg(feature = "bit-fields")]
impl BitFields {
    /// What can stand at the byte `caret` of a text for [`from_wavejson`](BitFields::from_wavejson), as
    /// [`TimingDiagram::suggest`] says it for signals.
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        let Some(mut aid) = Aid::at(text, caret, say) else {
            return Vec::new();
        };
        let Some(place) = Nested::read(aid.before).filter(|place| place.quote.is_none()) else {
            return Vec::new();
        };
        let whole = (
            "{ reg: […] }",
            "a register",
            "{ reg: [\n  { bits: 1, name: 'EN' },\n  { bits: 7, name: '‸' },\n] }",
        );
        if between(&mut aid, &place, whole) {
            return aid.done();
        }
        let path = place.path();
        let own = path.last().copied().unwrap_or_default();
        let object = place.levels.last().is_some_and(|level| level.object);
        match (object, place.levels.len(), place.slot) {
            (true, 1, Slot::Name) => names(&mut aid, &place, &FIELDS),
            (true, _, Slot::Name) => match path.first().copied().unwrap_or_default() {
                "head" => names(&mut aid, &place, &TITLES[..1]),
                "config" => names(&mut aid, &place, &FIELD_SETTINGS),
                _ => names(&mut aid, &place, &FIELD),
            },
            (false, _, Slot::Value) if own == "reg" => aid.all_apart(&place.typed, &FIELD_ROWS),
            (false, _, Slot::Value) if own == "groups" && place.levels.len() == 2 => {
                let group = ("[1, 2, '…']", "a name for the fields 1 to 2", "[1, 2, '‸']");
                aid.all_apart(&place.typed, &[group]);
            }
            (true, _, Slot::Value) => value(&mut aid, &place, own),
            _ => {}
        }
        aid.done()
    }

    /// How a register and a packet are written, for the help beside a text.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        hints(&FIELDS_HELP, say)
    }
}

const TIMING_HELP: [(&str, &str); 9] = [
    (
        "{ name: 'clk', wave: 'p....' },",
        "a signal: its name and its levels, one sign for each step",
    ),
    ("01.0", "low, high, goes on, low"),
    ("p..P..", "clocks, without and with arrows"),
    (
        "{ name: 'bus', wave: 'x=.x', data: 'D0' },",
        "a value, whose words stand behind data",
    ),
    (
        "['Group', { name: 'a', wave: '01' }],",
        "signals that belong together",
    ),
    ("{},", "an empty row"),
    ("node: '.a.b'", "marks at the steps of a signal"),
    (
        "edge: ['a~>b why', 'a+b 20 ns']",
        "arrows and measures between marks",
    ),
    (
        "head: { text: 'Title', tick: 0 }",
        "a title, and numbers for the steps",
    ),
];

const FIELDS_HELP: [(&str, &str); 7] = [
    (
        "{ bits: 4, name: 'State', attr: 'RW' },",
        "a field: its bits, its name and words below it",
    ),
    ("{ bits: 4 },", "bits without a use"),
    (
        "attr: ['RW', 5]",
        "words below it, and the value that it holds",
    ),
    ("type: 2", "a color, from 2 to 7"),
    ("config: { lanes: 2 }", "in how many rows it stands"),
    (
        "config: { packet: 32, offsets: true }",
        "a packet, whose bit 0 stands at the left",
    ),
    (
        "groups: [[1, 4, 'Head']]",
        "a name beside the fields 1 to 4",
    ),
];

impl WaveError {
    /// The error in words, with the bytes of `text` that it is about. `say` gives the words in the
    /// language of the user.
    pub fn mistake(&self, text: &str, say: Say<'_>) -> SourceMistake {
        let words = match &self.fault {
            WaveFault::Syntax => "This cannot stand here, or something is missing before it.",
            WaveFault::End => {
                "The text ends too early. A bracket or a quotation mark is still open."
            }
            WaveFault::Limit(_) | WaveFault::Refused(ModelError::LimitExceeded { .. }) => {
                "This is too much to draw."
            }
            WaveFault::Missing("signal") => "The list of signals is missing: signal: [ … ]",
            WaveFault::Missing("reg") => "The list of fields is missing: reg: [ … ]",
            WaveFault::Missing("bits") => "A field does not say how many bits it has.",
            WaveFault::Missing(_) => "A wave has to stand in quotation marks.",
            WaveFault::Refused(ModelError::UnknownId { .. }) => {
                "Something is named that is not there."
            }
            WaveFault::Refused(_) => {
                "A number does not fit: a length is 0, or a value has more bits than its field."
            }
        };
        match self.fault {
            WaveFault::Syntax | WaveFault::End => {
                SourceMistake::new(at_place(text, self.line, self.column), say(words))
            }
            _ => SourceMistake::anywhere(say(words)),
        }
    }
}
