//! Signs for characters that a reader could miss.

use std::borrow::Cow;

use crate::model::base::unseen::{code, is_unseen};

/// The text with a visible sign, such as `‹U+202E›`, for each character that a reader could miss or
/// mistake: one without a shape, one that turns the direction of others, a space that is not the usual
/// one, and white space at the start and the end. Line breaks and tabs between other characters stay.
/// What looks like such a sign in the text itself is marked too, so that no text can pretend one.
pub fn revealed(text: &str) -> Cow<'_, str> {
    let inner = text.trim_start();
    let start = text.len() - inner.len();
    let end = start + inner.trim_end().len();
    let hidden = |(at, c): (usize, char)| {
        is_unseen(c)
            || (c.is_whitespace() && (at < start || at >= end))
            || text.get(at..).is_some_and(|rest| rest.starts_with("‹U+"))
    };
    if !text.char_indices().any(hidden) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    for (at, c) in text.char_indices() {
        if hidden((at, c)) {
            out.push_str(&code(c));
        } else {
            out.push(c);
        }
    }
    Cow::Owned(out)
}
