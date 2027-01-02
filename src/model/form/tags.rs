//! Adding tags to a list (`advanced-inputs`, ADV-020 and ADV-021).

use std::collections::BTreeSet;

/// The most characters of a text that is taken apart into tags.
pub const PASTE_LIMIT: usize = 10_000;

/// What a list of tags allows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TagRules {
    /// The most tags.
    pub max_tags: Option<usize>,
    /// The most characters of one tag.
    pub max_chars: Option<usize>,
}

/// Why a part was not added.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TagRefusal {
    /// It is a tag already; case is ignored.
    Duplicate,
    /// Longer than this.
    TooLong(usize),
    /// The list holds this many at most.
    TooMany(usize),
    /// The whole text is larger than [`PASTE_LIMIT`].
    TextTooLong,
}

/// What a text adds to a list of tags.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TagAddition {
    /// The new tags, in the order of the text.
    pub added: Vec<String>,
    /// The parts that were not added, each with its reason. A text over the limit is one entry
    /// with an empty part.
    pub refused: Vec<(String, TagRefusal)>,
}

/// Whether `c` ends a tag.
pub fn separates_tags(c: char) -> bool {
    matches!(c, ',' | '\n' | '\r' | '\t')
}

/// Takes `text` apart at commas, tabs and line breaks and says what it adds to `tags`.
///
/// ```
/// # use rune_kit_extended::model::form::{TagRules, add_tags};
/// let tags = vec!["Anna".to_string()];
/// let out = add_tags(&tags, "bo, anna,, cy", &TagRules::default());
/// assert_eq!(out.added, ["bo", "cy"]);
/// assert_eq!(out.refused.len(), 1);
/// ```
pub fn add_tags(tags: &[String], text: &str, rules: &TagRules) -> TagAddition {
    let mut out = TagAddition::default();
    if text.chars().nth(PASTE_LIMIT).is_some() {
        out.refused.push((String::new(), TagRefusal::TextTooLong));
        return out;
    }
    let mut seen: BTreeSet<String> = tags.iter().map(|t| t.to_lowercase()).collect();
    for part in text.split(separates_tags) {
        let part: String = part.chars().filter(|c| !c.is_control()).collect();
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let refusal = if seen.contains(&part.to_lowercase()) {
            Some(TagRefusal::Duplicate)
        } else if let Some(max) = rules.max_chars.filter(|m| part.chars().count() > *m) {
            Some(TagRefusal::TooLong(max))
        } else {
            let full = |m: &usize| tags.len() + out.added.len() >= *m;
            rules.max_tags.filter(full).map(TagRefusal::TooMany)
        };
        match refusal {
            Some(refusal) => out.refused.push((part.to_string(), refusal)),
            None => {
                seen.insert(part.to_lowercase());
                out.added.push(part.to_string());
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adv020_parts_are_trimmed_and_empty_ones_ignored() {
        let out = add_tags(&[], " a ,\tb\r\n\n c,,", &TagRules::default());
        assert_eq!(out.added, ["a", "b", "c"]);
        assert!(out.refused.is_empty());
    }

    #[test]
    fn adv021_duplicates_and_limits_are_named() {
        let rules = TagRules {
            max_tags: Some(3),
            max_chars: Some(4),
        };
        let tags = vec!["one".to_string()];
        let out = add_tags(&tags, "ONE,two,Two,three,four,five", &rules);
        assert_eq!(out.added, ["two", "four"]);
        let refused: Vec<_> = out.refused.iter().map(|(p, r)| (p.as_str(), *r)).collect();
        assert_eq!(
            refused,
            [
                ("ONE", TagRefusal::Duplicate),
                ("Two", TagRefusal::Duplicate),
                ("three", TagRefusal::TooLong(4)),
                ("five", TagRefusal::TooMany(3)),
            ]
        );
    }

    #[test]
    fn adv021_a_huge_text_is_refused_whole() {
        let out = add_tags(&[], &"a,".repeat(PASTE_LIMIT), &TagRules::default());
        assert!(out.added.is_empty());
        assert_eq!(out.refused, [(String::new(), TagRefusal::TextTooLong)]);
    }
}
