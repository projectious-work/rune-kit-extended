//! Formulas within text.

use super::MathStyle;

/// A piece of a text with formulas in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MathPart<'a> {
    /// Words as they stand.
    Words(&'a str),
    /// A formula.
    Formula {
        /// What stands between the signs around it.
        tex: &'a str,
        /// Within the line, or on a line of its own.
        style: MathStyle,
        /// The formula with the signs around it.
        source: &'a str,
    },
}

/// Finds the formulas of a text: `$…$` and `\(…\)` within a line, `$$…$$` and `\[…\]` on a line
/// of their own.
///
/// A dollar sign opens a formula only before a sign that is no space, and closes it only after one
/// and not before a digit. So `$5 and $10` stay amounts. `\$` is a dollar sign in every case.
///
/// The backslash of `\$` is in no part, so the lengths of the parts do not add up to that of the
/// text. For the place of a part, take the distance of its slice from the start of the text.
pub fn math_parts(text: &str) -> Vec<MathPart<'_>> {
    let mut parts = Vec::new();
    let mut words = 0;
    let mut at = 0;
    // Once there is no end of a kind further on, none has to be looked for again.
    let mut ends = [true; 3];
    while let Some(found) = text[at..].find(['$', '\\']) {
        let start = at + found;
        let rest = &text[start..];
        if rest.starts_with("\\$") {
            if words < start {
                parts.push(MathPart::Words(&text[words..start]));
            }
            // The backslash is left out, the dollar sign starts the next words.
            (words, at) = (start + 1, start + 2);
            continue;
        }
        let Some((tex, style, whole)) = formula(rest, &mut ends) else {
            // A command as `\\` is stepped over whole, so that its second half opens nothing.
            let step = match rest.as_bytes() {
                [b'\\', b'\\', ..] | [b'$', b'$', ..] => 2,
                _ => 1,
            };
            at = start + step;
            continue;
        };
        if words < start {
            parts.push(MathPart::Words(&text[words..start]));
        }
        parts.push(MathPart::Formula {
            tex,
            style,
            source: &rest[..whole],
        });
        at = start + whole;
        words = at;
    }
    if words < text.len() {
        parts.push(MathPart::Words(&text[words..]));
    }
    parts
}

/// The formula at the start of `rest`: its text, its style and how long it is with its signs.
fn formula<'a>(rest: &'a str, ends: &mut [bool; 3]) -> Option<(&'a str, MathStyle, usize)> {
    let pairs = [
        ("$$", "$$", MathStyle::Display),
        ("\\[", "\\]", MathStyle::Display),
        ("\\(", "\\)", MathStyle::Text),
    ];
    for (at, (open, close, style)) in pairs.into_iter().enumerate() {
        let Some(inner) = rest.strip_prefix(open) else {
            continue;
        };
        let end = if ends[at] { inner.find(close) } else { None };
        ends[at] = end.is_some();
        let tex = &inner[..end?];
        let whole = open.len() + tex.len() + close.len();
        return (!tex.trim().is_empty()).then_some((tex, style, whole));
    }
    let inner = rest.strip_prefix('$')?;
    if inner.starts_with(char::is_whitespace) {
        return None;
    }
    let mut escaped = false;
    let end = inner.char_indices().find_map(|(at, c)| {
        let closes = c == '$' && !escaped;
        escaped = c == '\\' && !escaped;
        closes.then_some(at)
    })?;
    let (tex, after) = (&inner[..end], &inner[end + 1..]);
    let closed = !tex.is_empty()
        && !tex.ends_with(char::is_whitespace)
        && !tex.contains("\n\n")
        && !after.starts_with(|c: char| c.is_ascii_digit());
    closed.then_some((tex, MathStyle::Text, tex.len() + 2))
}
