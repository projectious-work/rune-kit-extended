//! A diagram of sets as text: one line for each set and each region (`figure-texts`).

use super::{MOST_SET_ENTRIES, MOST_SETS, SetItem, SetRegion, Sets, outline};
use crate::model::base::{Id, SourceHint, SourceOption};
use crate::model::drawing::notation::{NotationError, quotes};
use crate::model::drawing::phrase::{
    Extra, Form, Read, Say, Scale, Slot, Speech, Start, add_words, listed, names, numbers, text,
    texts,
};

const VALUE: Scale = Scale {
    whole: false,
    least: f64::MIN,
    most: f64::MAX,
    mistake: "Write how much is in it, such as: value 12",
};

const NO_SET: &str = "Write a set, such as: A set";
const SETS: &str = "There are more than four sets.";
const ENTRIES: &str = "A region lists at most twenty entries.";
const SAME: &str = "This names a set twice.";
const TWICE: &str = "There is a line for this already.";
const AREAS: &str = "Areas in proportion need two sets with a value in each, none below zero, and no region too small to be seen.";

const REGION: &[Extra] = &[
    Extra::new(":", "what is in it").with(&[Slot::Entries]),
    Extra::new("value", "how much is in it").with(&[Slot::Number(&VALUE, "12")]),
    Extra::new("marked", "stands out"),
];

static FORMS: [Form; 5] = [
    Form::new("set", "a set", Start::New(1)).label("the name that it shows"),
    Form::new("in", "what is in these sets and in no other", Start::Word)
        .with(&[Slot::Names(1)])
        .can(&[REGION]),
    Form::new("outside", "what is in none of the sets", Start::Word).can(&[REGION]),
    Form::new(
        "around",
        "a frame around all sets, with a name",
        Start::Word,
    )
    .with(&[Slot::Text]),
    Form::new(
        "in-proportion",
        "areas as large as the values, for two sets",
        Start::Word,
    ),
];

pub(super) static SPEECH: Speech = Speech {
    forms: &FORMS,
    name: ("S", "a new set"),
    empty: NO_SET,
    kind: "Write set behind the name of a new set.",
    unknown: "There is no set with this name. Give it a line of its own.",
    joins: false,
};

/// The help: how it is written, and what it means.
pub(super) const HINTS: [(&str, &str); 9] = [
    ("A set", "a set; there can be four"),
    ("B set \"Birds\"", "a set that shows another name"),
    ("in A: Horse, Red fox", "what is in A and in no other set"),
    ("in A, B: Duck", "what is in both"),
    ("in A, B value 12", "how much is in both"),
    ("in A, B marked", "a region that stands out"),
    ("outside: Stone", "what is in none of the sets"),
    ("around \"Animals\"", "a frame around all sets, with a name"),
    ("# note", "only for the reader"),
];

#[cfg(test)]
const SAID: [&str; 6] = [NO_SET, SETS, ENTRIES, SAME, TWICE, AREAS];

impl Sets {
    /// Reads a diagram from a text with one line for each set and each region:
    ///
    /// ```
    /// # use rune_kit_extended::model::drawing::Sets;
    /// let text = r#"
    /// A set "Mammals"
    /// B set "Swimmers"
    /// in A: Horse, Red fox
    /// in A, B: Dolphin
    /// "#;
    /// let sets = Sets::parse(text)?;
    /// let both = sets.region(&["A", "B"]).unwrap();
    /// assert_eq!(both.shown_entries(), ["Dolphin"]);
    /// # Ok::<(), rune_kit_extended::model::drawing::NotationError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`NotationError`] with the place and the reason.
    pub fn parse(source: &str) -> Result<Sets, NotationError> {
        let lines = SPEECH.read(source)?;
        let (mut items, mut regions) = (Vec::new(), Vec::new());
        let (mut around, mut areas): (Option<&Read>, Option<&Read>) = (None, None);
        for line in &lines {
            match line.form.word {
                "set" if items.len() == MOST_SETS => return Err(line.wrong(SETS)),
                "set" => {
                    let id = line.id.name.as_str();
                    items.push(SetItem::new(id, line.label.as_deref().unwrap_or(id)));
                }
                "around" if around.is_none() => around = Some(line),
                "in-proportion" if areas.is_none() => areas = Some(line),
                "in" | "outside" => regions.push(region(line, &regions)?),
                _ => return Err(line.wrong(TWICE)),
            }
        }
        if items.is_empty() {
            return Err(NotationError::new(source.len()..source.len(), NO_SET));
        }
        let sets = match areas {
            // Names, regions and limits are checked above.
            None => Sets::new(items, regions)
                .map_err(|_| NotationError::new(0..0, "This cannot be drawn."))?,
            Some(line) => Sets::in_proportion(items, regions).map_err(|_| line.wrong(AREAS))?,
        };
        Ok(match around {
            Some(line) => sets.around(text(&line.values)),
            None => sets,
        })
    }

    /// The diagram as text, which [`Sets::parse`] reads as the same one. It refuses the text of a diagram
    /// with a set whose identity is empty, or that is longer than
    /// [`MOST_NOTATION_BYTES`](crate::model::drawing::MOST_NOTATION_BYTES).
    pub fn write(&self) -> String {
        let mut out = String::new();
        if let Some(name) = &self.around {
            out.push_str(&format!("around {}\n", quotes(name)));
        }
        if self.outlines != outline::usual(self.items.len(), super::RADIUS) {
            out.push_str("in-proportion\n");
        }
        for item in &self.items {
            let id = item.id.as_str();
            out.push_str(&format!("{} set", SPEECH.id(id)));
            if item.name != id {
                out.push_str(&format!(" {}", quotes(&item.name)));
            }
            out.push('\n');
        }
        for region in self.content.iter().flatten() {
            if region.sets.is_empty() {
                out.push_str("outside");
            } else {
                let sets = listed(region.sets.iter().map(Id::as_str));
                out.push_str(&format!("in {sets}"));
            }
            if let Some(value) = region.value {
                out.push_str(&format!(" value {value}"));
            }
            add_words(&mut out, &[("marked", region.marked)]);
            if !region.entries.is_empty() {
                let entries = listed(region.entries.iter().map(String::as_str));
                out.push_str(&format!(": {entries}"));
            }
            out.push('\n');
        }
        out
    }

    /// What can stand at the byte `caret` of the text of a diagram of sets. `say` gives the details in
    /// the language of the user, such as
    /// [`DrawingMessages::say`](crate::view::messages::DrawingMessages::say).
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        SPEECH.suggest(text, caret, say)
    }

    /// How a diagram of sets is written, for the help beside its text.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        SPEECH.hints(&HINTS, say)
    }
}

/// Reads a region that none of those before is.
fn region(line: &Read, before: &[SetRegion]) -> Result<SetRegion, NotationError> {
    let sets = names(&line.values);
    let entries = texts(line.extra(":"));
    if entries.len() > MOST_SET_ENTRIES {
        return Err(line.wrong(ENTRIES));
    }
    let mut region = SetRegion::new(&sets).entries(&entries);
    region.value = numbers(line.extra("value")).first().copied();
    region.marked = line.has("marked");
    let sorted = |region: &SetRegion| {
        let mut sets = region.sets.clone();
        sets.sort_unstable();
        sets
    };
    let own = sorted(&region);
    if own.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(line.wrong(SAME));
    }
    if before.iter().any(|other| sorted(other) == own) {
        return Err(line.wrong(TWICE));
    }
    Ok(region)
}

#[cfg(test)]
impl Sets {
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
around "All animals"
A set "Mammals"
B set
"in" set
in A: Horse, Red fox, "a, b" marked
in B, A value 12.5: Duck
in A, B, in value 0.1 marked
outside value -3: Stone
"#;

    #[test]
    fn a_diagram_is_read_as_it_is_written() {
        let tried = Tried {
            speech: &SPEECH,
            hints: &HINTS,
            parse: Sets::parse,
            write: Sets::write,
            text: TEXT,
        };
        tried.holds();
        let sets = Sets::parse(TEXT).unwrap();
        let region = sets.region(&["A"]).unwrap();
        assert_eq!(region.shown_entries(), ["Horse", "Red fox", "a, b"]);
        assert!(region.is_marked());
        Tried {
            text: "in-proportion\nA set\nB set\nin A value 12\nin B value 5\nin A, B value 2",
            ..tried
        }
        .holds();
    }

    #[test]
    fn mistakes_say_where_they_are() {
        for (text, at, words) in [
            ("around x", "", NO_SET),
            ("A set\nin A, A", "in A, A", SAME),
            ("A set\nin C", "C", SPEECH.unknown),
            ("A set\nB set\nin A, B\nin B, A", "in B, A", TWICE),
            ("A set\nin-proportion", "in-proportion", AREAS),
            ("A set\nB set\nC set\nD set\nE set", "E set", SETS),
            ("A set\nin A value x", "x", VALUE.mistake),
        ] {
            assert_eq!(wrong(Sets::parse, text), (at.into(), words), "{text}");
        }
        let long = format!("A set\nin A: x{}", ", x".repeat(MOST_SET_ENTRIES));
        assert_eq!(wrong(Sets::parse, &long).1, ENTRIES);
    }

    #[test]
    fn the_options_follow_the_line() {
        let ask = |marked: &str| offered(&SPEECH, marked);
        assert_eq!(ask("A set\nB set\nin ¦"), ["A", "B"]);
        assert_eq!(ask("A set\nin A ¦"), [",", ":", "value", "marked"]);
        assert_eq!(ask("A set\nB ¦"), ["set"]);
        assert_eq!(ask("A set\nout¦"), ["outside", "set"]);
    }
}
