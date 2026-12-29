//! How much work a text makes for the text engine and the link reader of Rune.
//!
//! Both are quick for everyday text, but their work grows with the square of the length for some
//! texts that nobody writes: a long paragraph of joined signs, or a long word of web addresses.
//! Text that comes from others is therefore measured before Rune gets it.

/// The most work of one text, in steps of about one nanosecond.
const MOST: usize = 300_000_000;

/// The most letters that are shown of a text over the limit, or that one piece of it holds.
#[cfg(any(feature = "data-grid", feature = "patterns"))]
const SHOWN: usize = 1_000;

/// Whether two neighbours can become one glyph, which moves all that follows. Signs, invisible
/// characters and marks can, `f` with a slim letter, and the letters of scripts that join.
fn joins(a: char, b: char) -> bool {
    let sign = |c: char| !c.is_alphanumeric() && !c.is_whitespace();
    let joining = |c: char| {
        matches!(u32::from(c), 0x0300..=0x036F | 0x0590..=0x1CFF | 0xA800..=0xABFF | 0xFB1D..=0xFEFF
            | 0x1_0A00..=0x1_1FFF | 0x1_6F00..=0x1_6FFF | 0x1_E800..=0x1_E9FF)
    };
    (sign(a) && sign(b))
        || (joining(a) && joining(b))
        || (a == 'f' && matches!(b, 'b' | 'f' | 'h' | 'i' | 'j' | 'k' | 'l' | 't'))
}

/// What a mark, an invisible character or a rare sign costs, in joined signs.
const MARK_COST: usize = 8;

/// Whether a character is invisible, belongs to the letter before it, or is a sign that a font may
/// lack or take apart.
fn mark(c: char) -> bool {
    if c.is_ascii() || c.is_whitespace() {
        return false;
    }
    let common = |c: char| {
        matches!(c, '\u{a1}'..='\u{ac}' | '\u{ae}'..='\u{bf}' | '\u{2010}'..='\u{2027}' | '\u{3001}'..='\u{3011}'
            | '\u{ff01}'..='\u{ff1f}')
    };
    // The debug form of the standard library writes most marks as a number.
    (!c.is_alphanumeric() && !common(c))
        || c.escape_debug().next() == Some('\\')
        || match u32::from(c) {
            // Vowel signs that take room of their own; they stand in the same places of each script.
            code @ 0x0900..=0x0DFF => {
                matches!(code & 0x7F, 0x01..=0x03 | 0x3A..=0x5F | 0x72..=0x73)
            }
            // Scripts with such signs in many places: all of their letters count.
            0x0E33
            | 0x0EB3
            | 0x0F3E..=0x0F7F
            | 0x1000..=0x109F
            | 0x1700..=0x1CFF
            | 0x302E..=0x302F
            | 0xFF9E..=0xFF9F
            | 0xA800..=0xABFF
            | 0x1_1000..=0x1_1FFF
            | 0x1_6F00..=0x1_6FFF
            | 0x1_D165..=0x1_D172 => true,
            _ => false,
        }
}

/// Whether one paragraph is too much work to lay out.
pub(crate) fn slow_layout(text: &str) -> bool {
    // Below this length no text can reach the limit.
    if text.len().saturating_mul(text.len()) <= MOST / (MARK_COST + 1) {
        return false;
    }
    let (mut long, mut joined, mut last) = (0_usize, 0_usize, ' ');
    for c in text.chars() {
        long += 1;
        joined += usize::from(joins(last, c));
        joined += usize::from(mark(c)) * MARK_COST;
        last = c;
    }
    long.saturating_mul(joined) > MOST
}

/// Whether a line of code is too much work. Its letters never join, so only marks count.
#[cfg(feature = "document-view")]
pub(crate) fn slow_code(text: &str) -> bool {
    text.split('\n').any(|line| {
        let count = line.chars().filter(|&c| mark(c)).count();
        line.len().saturating_mul(count) > MOST / MARK_COST
    })
}

/// Whether a paragraph has too many styles: Rune may look through all of them for each letter, and
/// does so again whenever it draws.
#[cfg(feature = "document-view")]
pub(crate) fn slow_styles(text: &str, styles: usize) -> bool {
    text.len().saturating_mul(styles) > MOST / 30
}

/// Whether finding the web addresses of a text is too much work. Rune reads on to the next space
/// for each address, then takes signs off the end one by one.
#[cfg(feature = "document-view")]
pub(crate) fn slow_links(text: &str) -> bool {
    let work = |word: &str| {
        let starts = word.matches("://").count() + word.matches("www.").count();
        let closing = |c: char| matches!(c, ')' | ']' | '}' | ';');
        let closes = if starts == 0 {
            0
        } else {
            word.matches(closing).count()
        };
        word.len().saturating_mul(starts).saturating_mul(1 + closes)
    };
    text.split_whitespace()
        .fold(0_usize, |sum, word| sum.saturating_add(work(word)))
        > MOST
}

/// The text to show in one line: a text that is too much work ends early.
#[cfg(any(feature = "data-grid", feature = "patterns"))]
pub(crate) fn bounded(mut text: String) -> String {
    if slow_layout(&text) {
        let end = text
            .char_indices()
            .nth(SHOWN)
            .map_or(text.len(), |(at, _)| at);
        text.truncate(end);
        text.push('…');
    }
    text
}

/// The whole text in pieces that are quick to lay out one by one. A text that is no effort is one
/// piece. A piece ends after a space where it has one.
#[cfg(feature = "patterns")]
pub(crate) fn pieces(text: &str) -> Vec<&str> {
    if !slow_layout(text) {
        return vec![text];
    }
    let (mut out, mut rest) = (Vec::new(), text);
    while let Some((most, _)) = rest.char_indices().nth(SHOWN) {
        let (piece, _) = rest.split_at(most);
        let end = piece.rfind(' ').map_or(most, |at| at + 1);
        let (piece, after) = rest.split_at(end);
        out.push(piece);
        rest = after;
    }
    out.push(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyday_texts_are_no_effort() {
        let prose = "The office of Mr. Smith -> see https://example.com/a_(b), or (c); ok? ";
        let arabic = "السلام عليكم ورحمة الله ";
        let data = format!(
            "data:image/png;base64,{}",
            "iVBORw0KGgo/AAA+".repeat(60_000)
        );
        let long = [
            "漢字。".repeat(40_000),
            data,
            "Größe über Maß ".repeat(20_000),
        ];
        for text in long
            .into_iter()
            .chain([prose.repeat(80), arabic.repeat(500)])
        {
            assert!(!slow_layout(&text), "{}", &text[..12]);
        }
        // 5,000 letters in one paragraph are fine in every script.
        for part in ["မြန်မာစာ ", "हिन्दी में लिखा ", "ภาษาไทย", "שלום עולם "]
        {
            let text: String = part.chars().cycle().take(5_000).collect();
            assert!(!slow_layout(&text), "{part}");
        }
        #[cfg(feature = "document-view")]
        assert!(!slow_links(&prose.repeat(10_000)));
    }

    #[test]
    fn texts_that_stop_the_text_engine_are_found() {
        for part in [
            "\u{202e}",
            "\u{200d}",
            "\u{ad}",
            "<-",
            "-> ",
            "a->b ",
            "لا",
            "क्ष",
            "🇩🇪",
        ] {
            assert!(slow_layout(&part.repeat(60_000)), "{part:?}");
        }
        // Marks weigh more: a tenth of that is enough.
        for part in ["e\u{301}", "ा ", "ෲ\t", "ำ", "ﾞ ", "⧘a", "🏻", "\u{1160}"] {
            assert!(slow_layout(&part.repeat(9_000)), "{part:?}");
        }
    }

    #[cfg(feature = "document-view")]
    #[test]
    fn code_may_hold_long_lines_but_not_of_marks() {
        assert!(!slow_code(&"a => b;".repeat(500_000)));
        assert!(!slow_code(&"\u{200d}\t\n".repeat(50_000)));
        assert!(slow_code(&"\u{200d}\t".repeat(20_000)));
    }

    #[cfg(feature = "document-view")]
    #[test]
    fn texts_that_stop_the_link_reader_are_found() {
        assert!(slow_links(&"http://a.b".repeat(15_000)));
        assert!(slow_links(&"www.".repeat(15_000)));
        let closed = format!("{}{}", "http://".repeat(500), ")".repeat(8_000));
        assert!(slow_links(&closed));
    }

    #[cfg(feature = "patterns")]
    #[test]
    fn the_pieces_of_a_slow_text_are_quick_and_hold_all_of_it() {
        assert_eq!(pieces(&"a ".repeat(50_000)).len(), 1);
        for part in ["<-", "->  a", "\u{200d}", "🇩🇪"] {
            let text = part.repeat(60_000);
            let found = pieces(&text);
            assert!(found.len() > 1 && found.iter().all(|p| !slow_layout(p)));
            assert_eq!(found.concat(), text);
        }
    }

    #[cfg(any(feature = "data-grid", feature = "patterns"))]
    #[test]
    fn a_slow_text_is_shown_in_part() {
        assert_eq!(bounded("a".repeat(100_000)).len(), 100_000);
        assert_eq!(bounded("<-".repeat(100_000)).chars().count(), SHOWN + 1);
    }
}
