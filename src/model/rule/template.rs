//! A text with values in it, as the user types it: `Hello {Customer name}` (RUL-034).

use super::{Setting, TextPiece};
use crate::model::base::Id;
use crate::model::form::{Fact, FactField};

/// What stands between the braces for each value.
pub(crate) struct Names(Vec<(String, Id)>);

impl Names {
    /// Names for the values that are there, and for those that the texts still name. A value goes by
    /// its label; where two have the same one, or it has braces, by its identity.
    pub(crate) fn new<'a>(values: &[FactField], named: impl IntoIterator<Item = &'a Id>) -> Names {
        let mut all: Vec<(String, Id)> = Vec::with_capacity(values.len());
        let plain = |name: &str| !name.is_empty() && !name.contains(['{', '}', '\n']);
        let mut labels = std::collections::BTreeMap::<&str, usize>::new();
        for value in values {
            *labels.entry(&value.label).or_default() += 1;
        }
        let ids: std::collections::BTreeSet<&str> = values.iter().map(|v| v.id.as_str()).collect();
        let mut taken = std::collections::BTreeSet::new();
        let mut add = |label: Option<&str>, id: &Id| {
            let label = label.filter(|label| plain(label) && !ids.contains(label));
            let mut name = label.unwrap_or(id.as_str()).to_owned();
            let mut count = 1;
            while !plain(&name) || taken.contains(&name) {
                name = format!("value {count}");
                count += 1;
            }
            taken.insert(name.clone());
            all.push((name, id.clone()));
        };
        for value in values {
            let label = value.label.as_str();
            add((labels.get(label) == Some(&1)).then_some(label), &value.id);
        }
        let mut lost: Vec<&Id> = named.into_iter().collect();
        lost.sort_unstable();
        lost.dedup();
        for id in lost {
            if !ids.contains(id.as_str()) {
                add(None, id);
            }
        }
        Names(all)
    }

    pub(crate) fn name<'a>(&'a self, id: &'a Id) -> &'a str {
        let found = self.0.iter().find(|(_, own)| own == id);
        found.map_or(id.as_str(), |(name, _)| name)
    }

    /// The value whose name and closing brace `text` starts with, and how long both are.
    fn at_start(&self, text: &str) -> Option<(&Id, usize)> {
        let end = text.find(['{', '}', '\n'])?;
        if !text[end..].starts_with('}') {
            return None;
        }
        let found = self.0.iter().find(|(name, _)| *name == text[..end]);
        found.map(|(_, id)| (id, end + 1))
    }

    /// The text to edit. A brace that would be read as the start of a value is written twice.
    pub(crate) fn write(&self, pieces: &[TextPiece]) -> String {
        let mut out = String::new();
        for (at, piece) in pieces.iter().enumerate() {
            match piece {
                TextPiece::Value(id) => {
                    out.push('{');
                    out.push_str(self.name(id));
                    out.push('}');
                }
                TextPiece::Words(words) => {
                    let before_value = matches!(pieces.get(at + 1), Some(TextPiece::Value(_)));
                    for (start, sign) in words.char_indices() {
                        out.push(sign);
                        let rest = &words[start + sign.len_utf8()..];
                        let next = rest.starts_with('{') || (rest.is_empty() && before_value);
                        if sign == '{' && (next || self.at_start(rest).is_some()) {
                            out.push('{');
                        }
                    }
                }
            }
        }
        out
    }

    /// Reads an edited text. Braces around anything but a name are words.
    pub(crate) fn read(&self, text: &str) -> Option<Setting> {
        let mut pieces = Vec::new();
        let mut words = String::new();
        let mut rest = text;
        while let Some(at) = rest.find('{') {
            words.push_str(&rest[..at]);
            rest = &rest[at + 1..];
            if let Some(after) = rest.strip_prefix('{') {
                words.push('{');
                rest = after;
            } else if let Some((id, length)) = self.at_start(rest) {
                if !words.is_empty() {
                    pieces.push(TextPiece::Words(std::mem::take(&mut words)));
                }
                pieces.push(TextPiece::Value(id.clone()));
                rest = &rest[length..];
            } else {
                words.push('{');
            }
        }
        words.push_str(rest);
        if pieces.is_empty() {
            return (!words.is_empty()).then_some(Setting::Fixed(Fact::Text(words)));
        }
        if !words.is_empty() {
            pieces.push(TextPiece::Words(words));
        }
        Some(match <[TextPiece; 1]>::try_from(pieces) {
            Ok([TextPiece::Value(id)]) => Setting::From(id),
            Ok(words) => Setting::Mixed(words.into()),
            Err(pieces) => Setting::Mixed(pieces),
        })
    }
}

/// The pieces of what is entered in a field for text.
pub(crate) fn pieces_of(setting: Option<&Setting>) -> Vec<TextPiece> {
    match setting {
        Some(Setting::Fixed(Fact::Text(text))) => vec![TextPiece::Words(text.clone())],
        Some(Setting::From(id)) => vec![TextPiece::Value(id.clone())],
        Some(Setting::Mixed(pieces)) => pieces.clone(),
        Some(Setting::Fixed(_)) | None => Vec::new(),
    }
}
