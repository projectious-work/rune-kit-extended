//! The signs in a text: labels, heads of theorems and references.

use std::ops::Range;

use super::ReferenceKind;

/// The most bytes of a label.
const LABEL: usize = 100;

/// The most labels of one reference.
const TOGETHER: usize = 50;

/// How a reference reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MentionForm {
    /// The word and the number, such as "Theorem 2" for `@thm:a` and `\cref{thm:a}`.
    Named,
    /// The number alone, for `-@thm:a` and `\ref{thm:a}`.
    Number,
    /// The number in brackets, for `\eqref{eq:a}`.
    Bracketed,
}

/// A reference in a text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mention {
    /// Its bytes.
    pub range: Range<usize>,
    /// What it refers to; more than one in `[@thm:a; @thm:b]` and `\cref{thm:a,thm:b}`.
    pub labels: Vec<String>,
    /// How it reads.
    pub form: MentionForm,
}

fn is_label_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'_' | b':' | b'.' | b'-')
}

/// Whether the text is a label: letters, digits and `_:.-`, beginning with a letter or digit.
pub(super) fn is_label(text: &str) -> bool {
    text.len() <= LABEL
        && text.starts_with(|c: char| c.is_ascii_alphanumeric())
        && text.bytes().all(is_label_byte)
}

/// The label at the start of a text. Dots, colons and dashes at its end belong to the sentence.
fn label_at(text: &str) -> Option<&str> {
    let end = text.bytes().position(|b| !is_label_byte(b));
    let end = end.unwrap_or(text.len());
    // A letter that no label can hold belongs to the word, which then is no label.
    if text[end..].starts_with(char::is_alphanumeric) {
        return None;
    }
    let label = &text[..end];
    let label = label.trim_end_matches(['.', ':', '-', '_']);
    is_label(label).then_some(label)
}

/// `{#label}` at the end of a text: its bytes with the space before it, and the label. Further words
/// in the braces, such as a width, are left out.
pub(crate) fn tail_label(text: &str) -> Option<(Range<usize>, &str)> {
    let inner = text.trim_end().strip_suffix('}')?;
    let open = inner.rfind("{#")?;
    let words = &inner[open + 2..];
    if words.contains('}') {
        return None;
    }
    let label = words.split_ascii_whitespace().next()?;
    let space = text[..open].trim_end().len();
    (is_label(label) && words.starts_with(label)).then_some((space..text.len(), label))
}

/// What the label of a caption stands for: a figure, a table or a listing.
pub(crate) fn caption_label(label: &str) -> Option<ReferenceKind> {
    let (prefix, name) = label.split_once(':')?;
    if name.is_empty() {
        return None;
    }
    match prefix {
        "fig" => Some(ReferenceKind::Figure),
        "tbl" | "tab" => Some(ReferenceKind::Table),
        "lst" => Some(ReferenceKind::Listing),
        _ => None,
    }
}

/// Whether a label that nothing has was meant as one: its prefix is one of those that authors use.
pub(super) fn is_meant(label: &str) -> bool {
    let prefix = label.split_once(':').map(|(prefix, _)| prefix);
    prefix.is_some_and(|prefix| {
        [
            "thm", "lem", "prp", "prop", "cor", "cnj", "clm", "axm", "asm", "def", "exm", "ex",
            "exr", "rem", "eq", "fig", "tbl", "tab", "lst", "sec",
        ]
        .contains(&prefix)
    })
}

/// How many bytes at the start of a caption name its kind, as in `Table: ` and `: `, because the
/// number stands there instead. `word` is that of the language.
pub(crate) fn caption_lead(text: &str, kind: ReferenceKind, word: &str) -> usize {
    let Some((before, after)) = text.split_once(':') else {
        return 0;
    };
    let named = before.is_empty()
        || before.eq_ignore_ascii_case(kind.sign())
        || before.to_lowercase() == word.to_lowercase();
    let space = after.len() - after.trim_start().len();
    if named && space > 0 {
        before.len() + 1 + space
    } else {
        0
    }
}

/// `[!theorem]` at the start of a text: its kind, and the bytes with the space after it.
pub fn theorem_sign(text: &str) -> Option<(ReferenceKind, usize)> {
    let inner = text.strip_prefix("[!")?;
    let end = inner.bytes().take(20).position(|b| b == b']')?;
    let word = &inner[..end];
    let mut kinds = ReferenceKind::ALL.iter().filter(|k| k.is_statement());
    let kind = kinds.find(|k| k.sign().eq_ignore_ascii_case(word))?;
    let rest = &inner[end + 1..];
    let space = rest.len() - rest.trim_start_matches([' ', '\t']).len();
    // `[!theorem](x)` is a link.
    let free = rest.is_empty() || rest.starts_with(char::is_whitespace);
    free.then_some((*kind, 2 + end + 1 + space))
}

/// The references in a text, in their order. Whether their labels exist is not known here.
pub fn mentions(text: &str) -> Vec<Mention> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut at = 0;
    while let Some(next) = bytes[at..]
        .iter()
        .position(|b| matches!(b, b'@' | b'\\' | b'['))
    {
        let start = at + next;
        let found = match bytes[start] {
            b'@' => single(text, start),
            b'[' => group(text, start),
            _ => command(text, start),
        };
        match found {
            Some(mention) => {
                at = mention.range.end;
                out.push(mention);
            }
            None => at = start + 1,
        }
    }
    out
}

/// `@label` or `-@label`; not within a word, such as an address for mail.
fn single(text: &str, at: usize) -> Option<Mention> {
    let label = label_at(&text[at + 1..])?;
    let before = text[..at].chars().next_back();
    let end = at + 1 + label.len();
    let labels = vec![label.to_owned()];
    if before == Some('-') {
        let start = at - 1;
        let free = text[..start].chars().next_back();
        if free.is_none_or(|c| !c.is_alphanumeric() && c != '-') {
            return Some(Mention {
                range: start..end,
                labels,
                form: MentionForm::Number,
            });
        }
    }
    let within = |c: char| c.is_alphanumeric() || matches!(c, '@' | '_' | '.' | '/' | '-');
    before.is_none_or(|c| !within(c)).then_some(Mention {
        range: at..end,
        labels,
        form: MentionForm::Named,
    })
}

/// `[@thm:a; @thm:b]`, or with a dash before every one. A mixed one is no group; its parts count alone.
fn group(text: &str, at: usize) -> Option<Mention> {
    let inner = &text[at + 1..];
    if !inner.starts_with(['@', '-']) {
        return None;
    }
    let inside = |b: &u8| is_label_byte(*b) || matches!(b, b'@' | b';' | b' ' | b'\n');
    let end = inner.bytes().take_while(inside).count();
    if !inner[end..].starts_with(']') {
        return None;
    }
    // `[@a](x)` and `[@a][x]` are links.
    if inner[end + 1..].starts_with(['(', '[']) {
        return None;
    }
    let mut labels = Vec::new();
    let (form, sign) = if inner.starts_with('-') {
        (MentionForm::Number, "-@")
    } else {
        (MentionForm::Named, "@")
    };
    for part in inner[..end].split(';') {
        let label = part.trim().strip_prefix(sign)?;
        labels.push(label.to_owned());
    }
    (labels.len() <= TOGETHER && labels.iter().all(|l| is_label(l))).then_some(Mention {
        range: at..at + end + 2,
        labels,
        form,
    })
}

/// `\cref{thm:a,thm:b}`, `\ref{thm:a}` or `\eqref{eq:a}`.
fn command(text: &str, at: usize) -> Option<Mention> {
    let (form, inner) = [
        ("\\cref{", MentionForm::Named),
        ("\\Cref{", MentionForm::Named),
        ("\\autoref{", MentionForm::Named),
        ("\\ref{", MentionForm::Number),
        ("\\eqref{", MentionForm::Bracketed),
    ]
    .iter()
    .find_map(|(name, form)| Some((*form, text[at..].strip_prefix(name)?)))?;
    let inside = |b: &u8| is_label_byte(*b) || matches!(b, b',' | b' ' | b'\n');
    let end = inner.bytes().take_while(inside).count();
    if !inner[end..].starts_with('}') {
        return None;
    }
    let labels: Vec<_> = inner[..end]
        .split(',')
        .map(|l| l.trim().to_owned())
        .collect();
    let until = text.len() - inner.len() + end + 1;
    (labels.len() <= TOGETHER && labels.iter().all(|l| is_label(l))).then_some(Mention {
        range: at..until,
        labels,
        form,
    })
}

#[cfg(any(feature = "document-reader", feature = "formulas", test))]
/// What a formula says about its number.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct TexMarks {
    /// The bytes of all signs that do not belong to the formula itself, in their order.
    pub(crate) signs: Vec<Range<usize>>,
    /// The name in `\label{…}`.
    pub(crate) label: Option<String>,
    /// The number that the author gave in `\tag{…}`.
    pub(crate) tag: Option<String>,
    /// Whether it stands without brackets, from `\tag*{…}`.
    pub(crate) starred: bool,
}

#[cfg(any(feature = "document-reader", feature = "formulas", test))]
/// The most bytes of a number that an author gives.
const TAG: usize = 40;

#[cfg(any(feature = "document-reader", feature = "formulas", test))]
/// Finds `\label`, `\tag`, `\notag` and `\nonumber`. A number with commands in it is left where it is.
pub(crate) fn tex_marks(tex: &str) -> TexMarks {
    let mut out = TexMarks::default();
    let bytes = tex.as_bytes();
    let mut at = 0;
    while let Some(next) = bytes
        .get(at..)
        .and_then(|b| b.iter().position(|b| *b == b'\\'))
    {
        let start = at + next;
        let name = start + 1;
        let letters = bytes[name..].iter().take_while(|b| b.is_ascii_alphabetic());
        let end = name + letters.count();
        // A sign after a backslash, which may be another backslash, is one command.
        at = end.max(name + 1);
        let word = &tex[name..end];
        if matches!(word, "notag" | "nonumber") {
            out.signs.push(start..end);
            continue;
        }
        let starred = word == "tag" && bytes.get(end) == Some(&b'*');
        let open = end + usize::from(starred);
        if !matches!(word, "label" | "tag") || bytes.get(open) != Some(&b'{') {
            continue;
        }
        let inner = &tex[open + 1..];
        let Some(close) = inner.bytes().take(LABEL + 1).position(|b| b == b'}') else {
            continue;
        };
        let value = inner[..close].trim();
        if word == "label" && is_label(value) && out.label.is_none() {
            out.label = Some(value.to_owned());
        } else if word == "tag"
            && out.tag.is_none()
            && !value.is_empty()
            && value.len() <= TAG
            && !value.contains(['\\', '{', '$', '\n'])
        {
            out.tag = Some(value.to_owned());
            out.starred = starred;
        } else {
            continue;
        }
        at = open + 1 + close + 1;
        out.signs.push(start..at);
    }
    out
}

#[cfg(any(feature = "formulas", test))]
/// A formula without its label and number, and the number as it stands beside it.
pub(crate) fn bare_tex(tex: &str) -> Option<(String, Option<String>)> {
    if !["\\label", "\\tag", "\\notag", "\\nonumber"]
        .iter()
        .any(|sign| tex.contains(sign))
    {
        return None;
    }
    let marks = tex_marks(tex);
    let mut out = String::with_capacity(tex.len());
    let mut from = 0;
    for sign in &marks.signs {
        out.push_str(&tex[from..sign.start]);
        from = sign.end;
    }
    out.push_str(&tex[from..]);
    let number = marks.tag.map(|tag| {
        if marks.starred {
            tag
        } else {
            format!("({tag})")
        }
    });
    (!marks.signs.is_empty()).then(|| (out.trim().to_owned(), number))
}
