//! The colors of the source.

use rune::Span;
use rune_kit::Kit;

/// The most parts that get a color.
const MOST: usize = 50_000;

/// Commands in the color of accents, remarks in that of quiet words.
pub(super) fn colors(text: &str, kit: &Kit) -> Vec<Span> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(next) = text[at..].find(['\\', '%']).filter(|_| out.len() < MOST) {
        let from = at + next;
        let rest = &text[from + 1..];
        let (len, color) = if text[from..].starts_with('%') {
            (rest.find('\n').unwrap_or(rest.len()), kit.c.text_muted)
        } else {
            let letters = rest.find(|c: char| !c.is_ascii_alphabetic() && c != '@');
            let sign = rest.chars().next().map_or(0, char::len_utf8);
            let len = letters.unwrap_or(rest.len()).max(sign);
            (len, kit.c.text_accent)
        };
        at = from + 1 + len;
        out.push(Span::new(from, at).color(color));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ltx030_commands_and_remarks_have_colors() {
        let text = "\\textbf{a} 5\\% ä\\ü % rest \\x\n\\";
        let spans = colors(text, &Kit::neutral(false));
        let parts: Vec<&str> = spans
            .iter()
            .map(|s| &text[s.start as usize..s.end as usize])
            .collect();
        assert_eq!(parts, ["\\textbf", "\\%", "\\ü", "% rest \\x", "\\"]);
    }
}
