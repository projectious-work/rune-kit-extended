//! Characters that a user cannot see.

/// The visible sign for a character, such as `‹U+202E›`.
#[cfg(feature = "patterns")]
pub(crate) fn code(c: char) -> String {
    format!("‹U+{:04X}›", u32::from(c))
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
