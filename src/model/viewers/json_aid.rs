//! What helps to write JSON (`notation-source`).

use std::collections::BTreeSet;

use super::{JsonDocument, JsonError, JsonFault};
use crate::model::base::aid::{Aid, Entry, Say, at_place, hints};
use crate::model::base::nested::{Nested, Slot};
use crate::model::base::{SourceHint, SourceMistake, SourceOption};

const VALUES: [Entry; 6] = [
    ("\"…\"", "a text", "\"‸\""),
    ("{ … }", "values with names", "{‸}"),
    ("[ … ]", "a list", "[‸]"),
    ("true", "yes", "true"),
    ("false", "no", "false"),
    ("null", "nothing", "null"),
];

/// The names that a text has, in their order without repetition.
fn names(text: &str) -> BTreeSet<&str> {
    const MOST: usize = 200;
    let mut out = BTreeSet::new();
    let mut rest = text;
    while let Some((_, after)) = rest.split_once('"') {
        let mut escaped = false;
        let end = after.char_indices().find(|(_, c)| {
            let ends = *c == '"' && !escaped;
            escaped = *c == '\\' && !escaped;
            ends
        });
        let Some((end, _)) = end else {
            break;
        };
        rest = &after[end + 1..];
        if rest.trim_start().starts_with(':') && out.len() < MOST {
            out.insert(&after[..end]);
        }
    }
    out
}

impl JsonDocument {
    /// What can stand at the byte `caret` of a JSON text, which may have mistakes: names that the text uses
    /// elsewhere, values, commas and the end of what is open. `say` gives the details in the language of
    /// the user, such as [`NotationMessages::say`](crate::view::messages::NotationMessages::say).
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        let Some(mut aid) = Aid::at(text, caret, say) else {
            return Vec::new();
        };
        let Some(place) = Nested::read(aid.before) else {
            return Vec::new();
        };
        let mut typed = place.typed.clone();
        let quoted = place.quote.is_some();
        let end = place
            .levels
            .last()
            .map(|level| if level.object { "}" } else { "]" });
        let empty = place
            .levels
            .last()
            .is_some_and(|level| level.count == 0 && level.name.is_none());
        match place.slot {
            Slot::Name => {
                if quoted {
                    typed.start -= 1;
                }
                for name in names(text) {
                    if !place.has(name) {
                        let whole = format!("\"{name}\"");
                        aid.add_said(&typed, &whole, String::new(), &format!("{whole}: "));
                    }
                }
                if !quoted {
                    aid.add(&typed, "\"…\": ", "the name of a value", "\"‸\": ");
                }
            }
            Slot::Colon if typed.is_empty() => aid.add(&typed, ":", "the value follows", ": "),
            Slot::Value if !quoted => aid.all(&typed, &VALUES),
            Slot::After if end.is_some() => aid.add(&typed, ",", "one more value", ", "),
            _ => {}
        }
        if let Some(end) = end
            && typed.is_empty()
            && (place.slot == Slot::After
                || empty && matches!(place.slot, Slot::Name | Slot::Value))
        {
            aid.add(&typed, end, "ends what is open", end);
        }
        aid.done()
    }

    /// How JSON is written, for the help beside it.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        const LINES: [(&str, &str); 6] = [
            (
                "{ \"name\": 1, \"other\": 2 }",
                "values with names, and commas between them",
            ),
            ("[1, 2, 3]", "a list"),
            ("\"Text\"", "a text, in straight quotation marks"),
            (
                "\"a \\\"b\\\"\\n\"",
                "a quotation mark and a new line within a text",
            ),
            ("1.5, -2, 3e8", "numbers, with a point"),
            ("true, false, null", "yes, no and nothing"),
        ];
        hints(&LINES, say)
    }
}

impl JsonError {
    /// The error in words, with the bytes of `text` that it is about. `say` gives the words in the
    /// language of the user.
    pub fn mistake(&self, text: &str, say: Say<'_>) -> SourceMistake {
        let words = match self.fault {
            JsonFault::Syntax => "This cannot stand here, or something is missing before it.",
            JsonFault::End => {
                "The text ends too early. A bracket or a quotation mark is still open."
            }
            JsonFault::Limit(_) => "This is too much to show.",
        };
        SourceMistake::new(at_place(text, self.line, self.column), say(words))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::viewers::JsonLimits;

    #[test]
    fn names_values_and_ends_are_offered() {
        let say = |text: &str| text.to_owned();
        let labels = |text: &str| -> Vec<String> {
            let all = JsonDocument::suggest(text, text.len(), &say);
            all.into_iter().map(|o| o.label).collect()
        };
        assert_eq!(labels("[{\"id\": 1, \"a\": 2}, {\"id\": 3, \"")[0], "\"a\"");
        assert_eq!(labels("{\"a\": ")[0], "\"…\"");
        assert_eq!(labels("{\"a\": 1 "), [",", "}"]);
        assert_eq!(labels("[").last().map(String::as_str), Some("]"));
        assert_eq!(labels("{\"a\""), [":"]);
        assert!(labels("{} ").is_empty());
    }

    #[test]
    fn a_mistake_has_its_place() {
        let text = "{\n  \"a\": yes\n}";
        let error = JsonDocument::parse(text, &JsonLimits::default()).unwrap_err();
        let mistake = error.mistake(text, &|text| text.to_owned());
        assert_eq!(&text[mistake.at.unwrap()], "yes");
    }
}
