//! The paper of a print and the lines of a text on it (`print-view`).

/// Millimetres in one point of the screen, of which an inch has 96.
const MM: f32 = 25.4 / 96.0;
/// The least room between the margins, in millimetres.
const LEAST: f32 = 40.0;

/// A size of paper.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Paper {
    /// 297 by 420 mm.
    A3,
    /// 210 by 297 mm.
    #[default]
    A4,
    /// 148 by 210 mm.
    A5,
    /// 8.5 by 11 inches.
    Letter,
    /// 8.5 by 14 inches.
    Legal,
}

impl Paper {
    /// Width and height of the upright sheet in millimetres.
    pub fn millimetres(self) -> [f32; 2] {
        match self {
            Paper::A3 => [297.0, 420.0],
            Paper::A4 => [210.0, 297.0],
            Paper::A5 => [148.0, 210.0],
            Paper::Letter => [215.9, 279.4],
            Paper::Legal => [215.9, 355.6],
        }
    }

    /// Its name, which is the same in every language.
    pub fn name(self) -> &'static str {
        match self {
            Paper::A3 => "A3",
            Paper::A4 => "A4",
            Paper::A5 => "A5",
            Paper::Letter => "Letter",
            Paper::Legal => "Legal",
        }
    }
}

/// The paper, how it lies and how much of it stays free.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageSetup {
    /// The size.
    pub paper: Paper,
    /// Whether the long side lies across.
    pub landscape: bool,
    /// The free edge on every side in millimetres.
    pub margin: f32,
}

impl Default for PageSetup {
    fn default() -> PageSetup {
        PageSetup {
            paper: Paper::default(),
            landscape: false,
            margin: 18.0,
        }
    }
}

impl PageSetup {
    /// Width and height of the sheet as it lies, in millimetres.
    pub fn millimetres(&self) -> [f32; 2] {
        let [width, height] = self.paper.millimetres();
        if self.landscape {
            [height, width]
        } else {
            [width, height]
        }
    }

    /// The same in points.
    pub fn points(&self) -> [f32; 2] {
        self.millimetres().map(|side| side / MM)
    }

    /// The free edge in points: never negative, and never so wide that no room is left.
    pub fn margin_points(&self) -> f32 {
        let [width, height] = self.millimetres();
        let most = (width.min(height) - LEAST) / 2.0;
        let margin = if self.margin.is_finite() {
            self.margin
        } else {
            0.0
        };
        margin.clamp(0.0, most) / MM
    }
}

/// Whether a line may end beside this character: writing without spaces breaks anywhere.
fn open(c: char) -> bool {
    matches!(u32::from(c), 0x2E80..=0xA4CF | 0xAC00..=0xD7A3 | 0xF900..=0xFAFF | 0xFF01..=0xFF60 | 0x2_0000..=0x3_FFFF)
}

/// Whether a character belongs to the one before it.
fn bound(c: char, last: char) -> bool {
    last == '\u{200d}'
        || matches!(u32::from(c), 0x0300..=0x036F | 0x200D | 0x20D0..=0x20FF | 0xFE00..=0xFE0F | 0x1_F3FB..=0x1_F3FF)
}

/// The pieces of a paragraph between which a line may end; the spaces stand at the end of a piece.
fn pieces(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut last = '\0';
    for (at, c) in text.char_indices() {
        let after_space = last.is_whitespace() && !c.is_whitespace();
        let between = (open(last) || open(c)) && !c.is_whitespace() && !bound(c, last);
        // A line does not begin with what closes a sentence.
        let closes = matches!(
            c,
            '、' | '。' | '，' | '．' | '」' | '』' | '）' | '！' | '？'
        );
        if at > start && (after_space || (between && !closes)) {
            out.push(&text[start..at]);
            start = at;
        }
        last = c;
    }
    if start < text.len() {
        out.push(&text[start..]);
    }
    out
}

/// The longest piece in bytes that is measured as a whole.
const WHOLE: usize = 200;

/// Breaks a text into lines of at most `width`, which `measure` tells of a piece of text. A word
/// that is wider than a line goes on in the next one. Every character of the text is in one of
/// the lines, apart from spaces at the end of a line and control characters.
pub(crate) fn lines(text: &str, width: f32, measure: &mut dyn FnMut(&str) -> f32) -> Vec<String> {
    let mut out = Vec::new();
    for paragraph in text.split('\n') {
        let clean = paragraph.replace('\t', "    ");
        let clean = clean.replace(char::is_control, "");
        let mut line = String::new();
        let mut used = 0.0;
        for piece in pieces(&clean) {
            let word = piece.trim_end();
            let spaces = piece.len() - word.len();
            let mut wide = if word.is_empty() {
                0.0
            } else if word.len() > WHOLE {
                f32::INFINITY
            } else {
                measure(word)
            };
            if used + wide > width && !line.trim().is_empty() {
                out.push(line.trim_end().to_string());
                line.clear();
                used = 0.0;
            }
            if used + wide > width {
                // Wider than a line: letter by letter.
                let mut buffer = [0; 4];
                let mut last = '\0';
                for c in word.chars() {
                    let own = measure(c.encode_utf8(&mut buffer));
                    if used + own > width && !line.is_empty() && !bound(c, last) {
                        out.push(std::mem::take(&mut line));
                        used = 0.0;
                    }
                    line.push(c);
                    used += own;
                    last = c;
                }
                wide = 0.0;
            } else {
                line.push_str(word);
            }
            used += wide;
            if spaces > 0 {
                line.push_str(&piece[word.len()..]);
                used += measure(" ") * piece[word.len()..].chars().count() as f32;
            }
        }
        out.push(line.trim_end().to_string());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{PageSetup, Paper, lines};

    /// Every character is one wide, a mark nothing.
    fn wrap(text: &str, width: f32) -> Vec<String> {
        lines(text, width, &mut |t| {
            t.chars().filter(|&c| c != '\u{301}').count() as f32
        })
    }

    #[test]
    fn prt001_paper_lies_as_set_and_keeps_room() {
        let mut setup = PageSetup::default();
        let [width, height] = setup.points();
        assert!((width - 793.7).abs() < 0.1 && (height - 1122.5).abs() < 0.1);
        setup.landscape = true;
        assert_eq!(setup.points(), [height, width]);
        for margin in [-5.0, 1e9, f32::NAN, f32::INFINITY] {
            setup.margin = margin;
            for paper in [Paper::A3, Paper::A4, Paper::A5, Paper::Letter, Paper::Legal] {
                setup.paper = paper;
                let [w, h] = setup.points();
                let room = w.min(h) - 2.0 * setup.margin_points();
                assert!(setup.margin_points() >= 0.0 && room > 150.0);
            }
        }
    }

    #[test]
    fn prt010_lines_break_between_words() {
        assert_eq!(wrap("one two three", 7.0), ["one two", "three"]);
        assert_eq!(wrap("one two", 7.0), ["one two"]);
        assert_eq!(wrap("a\n\nb\r\n", 7.0), ["a", "", "b", ""]);
        assert_eq!(wrap("", 7.0), [""]);
        assert_eq!(wrap("  code", 7.0), ["  code"]);
        assert_eq!(wrap("漢字漢字。", 3.0), ["漢字漢", "字。"]);
    }

    #[test]
    fn prt011_a_long_word_goes_on_in_the_next_line() {
        assert_eq!(wrap("no abcdefgh", 3.0), ["no", "abc", "def", "gh"]);
        assert_eq!(wrap("aae\u{301}b", 3.0), ["aae\u{301}", "b"]);
        // A line with no room at all still ends.
        assert_eq!(wrap("abc", 0.0), ["a", "b", "c"]);
        let long = "x".repeat(100_000);
        let all = wrap(&long, 100.0);
        assert_eq!((all.len(), all.concat()), (1000, long));
    }

    #[test]
    fn prt012_no_letter_is_lost() {
        let text =
            "Der schnelle braune Fuchs, 漢字と kana, e\u{301}t\u{301} 👩\u{200d}🚀 und-so-weiter";
        let letters = |t: &str| t.replace(' ', "");
        for width in 0..30 {
            assert_eq!(letters(&wrap(text, width as f32).concat()), letters(text));
        }
    }
}
