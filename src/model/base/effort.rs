//! How much work a text makes for the text engine and the link reader of Rune.
//!
//! Both are quick for everyday text, but their work grows with the square of the length for some
//! texts that nobody writes: a long paragraph of joined signs, or a long word of web addresses.
//! Text that comes from others is therefore measured before Rune gets it. What stands together is
//! measured together, because many texts below a limit stop the application as well as one above it.

#[cfg(feature = "patterns")]
use std::cell::Cell;

mod orphans;

use orphans::Orphans;

/// The most work of one text, and of all that is in view together, in steps of about one nanosecond.
const MOST: usize = 300_000_000;

/// Work that no number of texts in view turns into a stop.
#[cfg(feature = "patterns")]
const LITTLE: usize = 100_000;

/// The most letters that are shown of a text over the limit, or that one piece of it holds.
#[cfg(feature = "patterns")]
const SHOWN: usize = 1_000;

/// The letters of one piece of a text that is shown in part. Work grows with the square of the
/// length, so ten pieces are a tenth of the work.
#[cfg(feature = "data-grid")]
const PIECE: usize = 100;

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
    // The letters of Chinese and Korean, for speed.
    let plain = matches!(c, '\u{3400}'..='\u{9fff}' | '\u{ac00}'..='\u{d7a3}');
    if c.is_ascii() || plain || c.is_whitespace() {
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

/// What a mark without its letter costs, in joined signs, and what it costs however short the text is.
const ORPHAN_COST: usize = 1_000;
const ORPHAN_WORK: usize = 20_000;

/// Measures a paragraph letter by letter.
struct Measure {
    long: usize,
    joined: usize,
    alone: usize,
    last: char,
    orphans: Orphans,
}

impl Measure {
    fn new() -> Measure {
        Measure {
            long: 0,
            joined: 0,
            alone: 0,
            last: ' ',
            orphans: Orphans::default(),
        }
    }

    fn add(&mut self, c: char) {
        self.long += 1;
        self.joined += usize::from(joins(self.last, c));
        self.last = c;
        if c.is_ascii() {
            self.orphans.end();
        } else if self.orphans.is_one(c) {
            self.joined += ORPHAN_COST;
            self.alone += 1;
        } else if mark(c) {
            self.joined += MARK_COST;
        }
    }

    /// The work to lay out what was added.
    fn work(&self) -> usize {
        let alone = self.alone.saturating_mul(ORPHAN_WORK);
        self.long.saturating_mul(self.joined).saturating_add(alone)
    }
}

/// Measures a text up to the place where it is too much.
fn measure(text: &str) -> Measure {
    let mut measure = Measure::new();
    for c in text.chars() {
        measure.add(c);
        if measure.work() > MOST {
            break;
        }
    }
    measure
}

/// The work to lay out one paragraph.
fn layout_work(text: &str) -> usize {
    // So short that it does not matter how many there are.
    if text.len() <= 32 && text.is_ascii() {
        return 0;
    }
    measure(text).work()
}

/// The work of a line of code. Its letters never join, so only marks count.
#[cfg(feature = "document-view")]
fn code_work(line: &str) -> usize {
    if line.is_ascii() {
        return 0;
    }
    let count = line.chars().filter(|&c| mark(c)).count();
    line.len().saturating_mul(count).saturating_mul(MARK_COST)
}

/// Adds up the work of texts that are read or drawn together.
#[cfg(any(feature = "data-grid", feature = "diagrams", feature = "document-view"))]
#[derive(Default)]
pub(crate) struct Sum(usize);

#[cfg(any(feature = "data-grid", feature = "diagrams", feature = "document-view"))]
impl Sum {
    /// Adds a text of a data block. Whether it is too much: several blocks are in view together, and
    /// each writes some of its texts more than once.
    #[cfg(feature = "embeds")]
    pub(crate) fn block_text(&mut self, text: &str) -> bool {
        self.0 = self.0.saturating_add(layout_work(text));
        self.0 > MOST / 10
    }

    /// Adds a text that is in view with all the others, such as a label of a diagram. Whether it is
    /// too much.
    pub(crate) fn text(&mut self, text: &str) -> bool {
        self.0 = self.0.saturating_add(layout_work(text));
        self.0 > MOST
    }

    /// Adds the search for the web addresses of a text, which is done for the whole document at
    /// once. Whether it is too much.
    #[cfg(feature = "document-view")]
    pub(crate) fn links(&mut self, text: &str) -> bool {
        self.0 = self.0.saturating_add(link_work(text));
        self.0 > MOST
    }

    /// Adds a paragraph of a document with this number of styles. Whether it is too much. Rune draws
    /// the paragraphs near the view only and breaks them into lines, so that many of them cost
    /// little; but not where marks stand without a letter.
    #[cfg(feature = "document-view")]
    pub(crate) fn paragraph(&mut self, text: &str, styles: usize) -> bool {
        let measure = measure(text);
        let work = measure.work();
        if measure.alone > 0 {
            self.0 = self.0.saturating_add(work);
        }
        // Rune may look through all styles for each letter, and does so again whenever it draws.
        let styled = text.len().saturating_mul(styles) > MOST / 30;
        self.0 > MOST || work > MOST || styled
    }
}

/// Whether a line of code is too much work.
#[cfg(feature = "document-view")]
pub(crate) fn slow_code(line: &str) -> bool {
    code_work(line) > MOST
}

/// The work of finding the web addresses of a text. Rune reads on to the next space
/// for each address, then takes signs off the end one by one.
#[cfg(feature = "document-view")]
fn link_work(text: &str) -> usize {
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
}

/// The first letters of a text and an ellipsis.
#[cfg(feature = "patterns")]
fn begin(text: &mut String, letters: usize) {
    if let Some((end, _)) = text.char_indices().nth(letters) {
        text.truncate(end);
    }
    text.push('…');
}

/// The text to show where others stand beside it: one that is much work ends early.
#[cfg(feature = "patterns")]
pub(crate) fn brief(mut text: String) -> String {
    if layout_work(&text) > LITTLE {
        let mut measure = Measure::new();
        let fits = text.chars().take(SHOWN).take_while(|&c| {
            measure.add(c);
            measure.work() <= LITTLE
        });
        let letters = fits.count();
        begin(&mut text, letters);
    }
    text
}

/// What the texts that one view shows at the same time may cost together.
#[cfg(feature = "patterns")]
pub(crate) struct Room(Cell<usize>);

#[cfg(feature = "patterns")]
impl Room {
    /// The room of a view that is built now.
    pub(crate) fn new() -> Room {
        Room(Cell::new(MOST))
    }

    /// The room for the summary of a data block, of which several are in view.
    #[cfg(feature = "document-view")]
    pub(crate) fn of_block() -> Room {
        Room(Cell::new(MOST / 30))
    }

    /// Whether a text still fits, which takes its room.
    fn takes(&self, text: &str) -> bool {
        let work = layout_work(text);
        if work <= LITTLE {
            return true;
        }
        let left = self.0.get().checked_sub(work);
        if let Some(left) = left {
            self.0.set(left);
        }
        left.is_some()
    }

    /// The text to show: one that is too much work ends early.
    pub(crate) fn text(&self, text: String) -> String {
        if self.takes(&text) { text } else { brief(text) }
    }

    /// The text of a cell that is `width` points wide. A text that is too much work is shown up to its
    /// first 1,000 letters (`DGR-043`).
    #[cfg(feature = "data-grid")]
    pub(crate) fn cell(&self, mut text: String, width: f32) -> CellText {
        if self.takes(&text) {
            return CellText::Whole(text);
        }
        begin(&mut text, SHOWN);
        // A mark without its letter gets a circle, which is wider than four points. So these letters
        // fill the cell, and the others would only cost time.
        let seen = if measure(&text).alone > 0 {
            (width / 4.0) as usize + 1
        } else {
            usize::MAX
        };
        let letters: Vec<char> = text.chars().take(seen).collect();
        let pieces = letters.chunks(PIECE).map(String::from_iter).collect();
        CellText::Part { text, pieces }
    }
}

/// The text of a cell.
#[cfg(feature = "data-grid")]
pub(crate) enum CellText {
    /// All of it.
    Whole(String),
    /// Its beginning, and that in the pieces to draw side by side.
    Part { text: String, pieces: Vec<String> },
}

#[cfg(feature = "data-grid")]
impl CellText {
    /// The text without its division, such as for the name of the cell.
    pub(crate) fn into_text(self) -> String {
        match self {
            CellText::Whole(text) | CellText::Part { text, .. } => text,
        }
    }
}

#[cfg(feature = "patterns")]
impl Room {
    /// The whole text in pieces that are quick to lay out one by one. A text that fits is one piece.
    /// A piece ends after a space where it has one.
    pub(crate) fn whole<'a>(&self, text: &'a str) -> Vec<&'a str> {
        if self.takes(text) {
            vec![text]
        } else {
            pieces(text)
        }
    }
}

#[cfg(feature = "patterns")]
fn pieces(text: &str) -> Vec<&str> {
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

    fn slow_layout(text: &str) -> bool {
        layout_work(text) > MOST
    }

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
        assert!(!Sum::default().links(&prose.repeat(10_000)));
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
        assert_eq!(code_work(&"a => b;".repeat(500_000)), 0);
        assert!(code_work("\u{200d}\t") < 100);
        assert!(code_work(&"\u{200d}\t".repeat(20_000)) > MOST);
    }

    #[cfg(feature = "document-view")]
    #[test]
    fn texts_that_stop_the_link_reader_are_found() {
        assert!(Sum::default().links(&"http://a.b".repeat(15_000)));
        assert!(Sum::default().links(&"www.".repeat(15_000)));
        let closed = format!("{}{}", "http://".repeat(500), ")".repeat(8_000));
        assert!(Sum::default().links(&closed));
    }

    #[cfg(feature = "patterns")]
    #[test]
    fn the_pieces_of_a_slow_text_are_quick_and_hold_all_of_it() {
        assert_eq!(Room::new().whole(&"a ".repeat(50_000)).len(), 1);
        for part in ["<-", "->  a", "\u{200d}", "🇩🇪"] {
            let text = part.repeat(60_000);
            let found = pieces(&text);
            assert!(found.len() > 1 && found.iter().all(|p| layout_work(p) < MOST / 30));
            assert_eq!(found.concat(), text);
        }
    }

    #[cfg(feature = "patterns")]
    #[test]
    fn a_slow_text_is_shown_in_part() {
        let room = Room::new();
        assert_eq!(room.text("a".repeat(100_000)).len(), 100_000);
        for part in ["<-", "\u{200d}", "e\u{301}"] {
            let shown = room.text(part.repeat(100_000));
            assert!(layout_work(&shown) <= LITTLE + LITTLE / 5, "{part:?}");
            assert!(shown.chars().count() > 100 && shown.ends_with('…'));
        }
    }

    // Many texts, each of which would be quick alone, share the room of the view.
    #[cfg(feature = "patterns")]
    #[test]
    fn texts_in_view_together_share_their_room() {
        let (room, text) = (Room::new(), "<-".repeat(4_000));
        let shown = (0..100).map(|_| room.text(text.clone()));
        let work: usize = shown.map(|t| layout_work(&t)).sum();
        assert!(work <= MOST + 100 * LITTLE, "{work}");
        // Everyday texts of any number are whole.
        let prose = "The office -> see https://example.com/a_(b), or (c). ".repeat(10);
        assert!((0..100_000).all(|_| room.text(prose.clone()) == prose));
    }

    #[cfg(feature = "data-grid")]
    #[test]
    fn dgr043_a_cell_over_the_room_shows_its_first_thousand_letters() {
        let room = Room::new();
        let text = "<-".repeat(100_000);
        let CellText::Part {
            text: shown,
            pieces,
        } = room.cell(text.clone(), 80.0)
        else {
            panic!("shown whole");
        };
        let work: usize = pieces.iter().map(|piece| layout_work(piece)).sum();
        assert!(work <= LITTLE, "{work}");
        assert_eq!(pieces.concat(), shown);
        assert_eq!(shown.chars().count(), SHOWN + 1);
        assert!(text.starts_with(shown.trim_end_matches('…')));
        // Marks without letters are slow one by one, so only those are drawn that have a place.
        let marks = room.cell("\u{f76} ".repeat(5_000), 80.0);
        let CellText::Part { text, pieces } = marks else {
            panic!("shown whole");
        };
        assert_eq!(
            (text.chars().count(), pieces.concat().chars().count()),
            (SHOWN + 1, 21)
        );
    }

    #[test]
    fn marks_without_their_letter_are_found() {
        for part in ["\u{f76} ", "a\u{c48}", "क\u{dd2}", "\u{abe3}\t", "1\u{dd2}"] {
            assert!(slow_layout(&part.repeat(2_250)), "{part:?}");
        }
        let mut orphans = Orphans::default();
        let texts = "हिन्दी में ภาษาไทยน้ำ မြန်မာစာ తెలుగు བོད་སྐད། ខ្មែរ සිංහල 🚀 → é か\u{3099}";
        assert!(!texts.chars().any(|c| orphans.is_one(c)));
    }

    #[cfg(feature = "document-view")]
    #[test]
    fn a_document_may_hold_any_number_of_everyday_paragraphs() {
        let mut sum = Sum::default();
        for part in ["हिन्दी में लिखा ", "السلام عليكم ", "a -> (b), ", "မြန်မာစာ "]
        {
            let text: String = part.chars().cycle().take(5_000).collect();
            assert!((0..50).all(|_| !sum.paragraph(&text, 20)), "{part}");
        }
        let short = "\u{f76} ".repeat(100);
        assert!(!sum.paragraph(&short, 0));
        assert!((0..100).any(|_| sum.paragraph(&short, 0)));
    }
}
