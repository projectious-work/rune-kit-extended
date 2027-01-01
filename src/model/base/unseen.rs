//! Characters that a user cannot see.

use std::borrow::Cow;

/// The visible sign for a character, such as `‹U+202E›`.
pub(crate) fn code(c: char) -> String {
    format!("‹U+{:04X}›", u32::from(c))
}

/// The name of a person or a file, with a code for each character that hides something in it, and with the
/// usual space for every other one. The characters that join letters or parts of an emoji stay.
pub(crate) fn revealed_name(name: &str) -> Cow<'_, str> {
    if !name.contains(is_unseen) {
        return Cow::Borrowed(name);
    }
    let mut out = String::with_capacity(name.len());
    let mut last = 'a';
    let mut all = name.chars().peekable();
    while let Some(c) = all.next() {
        // Latin, Greek and Cyrillic letters never join.
        let joins = |c: char| c > '\u{52f}' && !is_unseen(c) || c == '\u{fe0f}';
        let next = all.peek().is_some_and(|&c| joins(c));
        match c {
            '\u{200c}' | '\u{200d}' if joins(last) && next => out.push(c),
            '\u{fe0f}' if joins(last) => out.push(c),
            _ if c.is_whitespace() && !c.is_control() => out.push(' '),
            _ if is_unseen(c) => out.push_str(&code(c)),
            _ => out.push(c),
        }
        last = c;
    }
    Cow::Owned(out)
}

/// Control and format characters, variation selectors, tags, letters that draw nothing, and every
/// space but the usual one.
pub(crate) fn is_unseen(c: char) -> bool {
    if c.is_control() {
        return c != '\n' && c != '\t';
    }
    if c.is_whitespace() {
        return c != ' ';
    }
    matches!(
        c,
        '\u{ad}'
            | '\u{34f}'
            | '\u{61c}'
            | '\u{115f}'..='\u{1160}'
            | '\u{17b4}'..='\u{17b5}'
            | '\u{180b}'..='\u{180f}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}'
            | '\u{2800}'
            | '\u{3164}'
            | '\u{fe00}'..='\u{fe0f}'
            | '\u{feff}'
            | '\u{ffa0}'
            | '\u{fff0}'..='\u{fffc}'
            | '\u{13430}'..='\u{13440}'
            | '\u{1bca0}'..='\u{1bca3}'
            | '\u{1d159}'
            | '\u{1d173}'..='\u{1d17a}'
            | '\u{e0000}'..='\u{e0fff}'
    )
}

#[cfg(test)]
mod tests {
    use super::revealed_name;

    #[test]
    fn sec006_a_name_hides_nothing() {
        for name in [
            "Ann Berg",
            "Zoë",
            "नेहा शर्मा",
            "محمد",
            "می\u{200c}خواهم",
            "क्\u{200d}ष",
            "👩\u{200d}🚀 Mia",
            "❤\u{fe0f}",
        ] {
            assert_eq!(revealed_name(name), name);
        }
        assert_eq!(revealed_name("Ann\u{200d} Berg"), "Ann‹U+200D› Berg");
        assert_eq!(revealed_name("Ann\u{a0}Berg"), "Ann Berg");
        assert_eq!(
            revealed_name("offer\u{202e}fdp.exe"),
            "offer‹U+202E›fdp.exe"
        );
    }
}
