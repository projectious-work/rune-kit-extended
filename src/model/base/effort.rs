//! How much work a text makes for the text engine and the link reader of Rune.
//!
//! Both are quick for everyday text, but their work grows with the square of the length for some
//! texts that nobody writes: a long paragraph of joined signs, or a long word of web addresses.
//! Text that comes from others is therefore measured before Rune gets it. What stands together is
//! measured together, because many texts below a limit stop the application as well as one above it.

#[cfg(feature = "patterns")]
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::OnceLock;

mod orphans;

#[cfg(feature = "patterns")]
use super::unseen::code;
use orphans::{Orphans, RARE};

/// The most work of one text, and of all that is in view together, in steps of about one nanosecond.
const MOST: usize = 300_000_000;

/// Work that no number of texts in view turns into a stop.
#[cfg(feature = "patterns")]
const LITTLE: usize = 100_000;

/// The most letters that are shown of a text over the limit, or that one piece of it holds.
#[cfg(feature = "patterns")]
const SHOWN: usize = 1_000;

/// The most marks that cost much each in a text that ends early.
#[cfg(feature = "patterns")]
const MARKS: usize = 10;

/// A text of a cell up to this many bytes is drawn whole unless it is slow.
#[cfg(feature = "data-grid")]
const SHORT: usize = 200;

/// The most marks and rare signs in a cell that is too much with the others in view.
#[cfg(feature = "data-grid")]
const CELL_MARKS: usize = 4;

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
    !c.is_ascii() && kind(c) & MARK != 0
}

/// What is known about a character: `MARK`, `ABOVE` and those of `orphans`.
type Kinds = [u8; 256];

const MARK: u8 = 1;
const ABOVE: u8 = 16;

/// The kinds of the characters, a page of 256 at a time, because finding them takes long for a
/// document of some million letters.
static KINDS: [OnceLock<Kinds>; 0x200] = [const { OnceLock::new() }; 0x200];

fn kind(c: char) -> u8 {
    let find = |c: char| {
        let above = u8::from(finds_above(c)) * ABOVE;
        (u8::from(finds_mark(c)) * MARK) | above | orphans::kind(c)
    };
    let code = u32::from(c);
    let [_, plane, page, at] = code.to_be_bytes();
    let Some(cell) = KINDS.get(usize::from(plane) << 8 | usize::from(page)) else {
        return find(c);
    };
    let page = cell.get_or_init(|| {
        std::array::from_fn(|at| {
            let code = code & !0xFF | u32::try_from(at).unwrap_or(0);
            char::from_u32(code).map_or(0, find)
        })
    });
    page.get(usize::from(at)).copied().unwrap_or(0)
}

fn finds_above(c: char) -> bool {
    // Neither letters nor marks: signs and spaces, private use, and those that choose a form.
    let other = matches!(c, '\0'..='\u{2ff}' | '\u{2000}'..='\u{20cf}' | '\u{e000}'..='\u{f8ff}'
        | '\u{fe00}'..='\u{fe0f}' | '\u{fe30}'..='\u{ffff}' | '\u{e0000}'..);
    // The debug form of the standard library writes these marks as a number.
    !other && !c.is_whitespace() && c.escape_debug().next() == Some('\\')
}

fn finds_mark(c: char) -> bool {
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

/// What a mark costs that stands with its letter, if few fonts can draw its script, and what it costs
/// more where its word is new. A mark without its letter always costs both.
const RARE_WORK: usize = 30_000;
const RARE_NEW: usize = 60_000;

/// Whether a mark belongs to a script that few fonts can draw. Rune then tries one font after the other,
/// for each group of letters.
fn is_rare(c: char) -> bool {
    !c.is_ascii() && kind(c) & RARE != 0
}

/// The marks of rare scripts in the texts of one view. Rune keeps the words that it has laid out.
#[derive(Default)]
struct Rare(HashSet<u64>);

impl Rare {
    /// The work of the marks in a text.
    fn work(&mut self, text: &str) -> usize {
        if text.is_ascii() {
            return 0;
        }
        let work = text.split_whitespace().map(|word| {
            let marks = word.chars().filter(|&c| is_rare(c)).count();
            if marks == 0 {
                return 0;
            }
            let mut hasher = DefaultHasher::new();
            word.hash(&mut hasher);
            let new = if self.0.insert(hasher.finish()) {
                RARE_NEW
            } else {
                0
            };
            marks.saturating_mul(RARE_WORK + new)
        });
        work.fold(0, usize::saturating_add)
    }
}

/// How far the marks that stand over or under a letter outnumber what everyday text has of them.
///
/// Drawing such a mark takes long in the large fonts of some systems, and is done again on each step while
/// a view scrolls. How many are in view does not follow from the length of a text, but from how close
/// they stand. Over a longer text no script has more than one for every two letters, except for Burmese
/// with two for every three, and for the vowels of Hebrew and Arabic with one for each.
#[derive(Clone, Copy, Default)]
struct Piled(usize);

/// The most marks over that, four for each.
const PILED: usize = 2_000;

impl Piled {
    /// Adds a text that is in view with the others. Whether it is too much.
    fn add(&mut self, text: &str) -> bool {
        // Without such marks the letters only make room for others.
        if text.is_ascii() {
            self.0 = self.0.saturating_sub(2 * text.len());
            return false;
        }
        text.chars().any(|c| self.add_letter(c))
    }

    fn add_letter(&mut self, c: char) -> bool {
        if is_above(c) {
            self.0 += match c {
                '\u{590}'..='\u{6ff}' => 2,
                '\u{1000}'..='\u{109f}' => 3,
                _ => 4,
            };
        } else {
            self.0 = self.0.saturating_sub(2);
        }
        self.0 > PILED
    }
}

/// Whether a character stands over or under a letter and takes no room of its own.
fn is_above(c: char) -> bool {
    !c.is_ascii() && kind(c) & ABOVE != 0
}

/// Measures a paragraph letter by letter.
struct Measure {
    long: usize,
    joined: usize,
    /// The work of the marks that cost much each.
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
            self.alone += if is_rare(c) {
                RARE_WORK + RARE_NEW
            } else {
                ORPHAN_WORK
            };
        } else if mark(c) {
            self.joined += MARK_COST;
        }
    }

    /// The work to lay out what was added.
    fn work(&self) -> usize {
        self.long
            .saturating_mul(self.joined)
            .saturating_add(self.alone)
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
#[cfg(any(
    test,
    feature = "data-grid",
    feature = "diagrams",
    feature = "document-view"
))]
fn layout_work(text: &str) -> usize {
    // So short that it does not matter how many there are.
    if text.len() <= 32 && text.is_ascii() {
        return 0;
    }
    measure(text).work()
}

/// The letters of a word that is much longer than a line.
#[cfg(feature = "document-view")]
const LONG_WORD: usize = 1_000;

/// Whether a line can end at this letter: at a space, and anywhere in scripts without spaces.
#[cfg(feature = "document-view")]
fn breaks(c: char) -> bool {
    c.is_whitespace()
        || c.is_ascii()
        || matches!(u32::from(c), 0x0E00..=0x109F | 0x1780..=0x17FF | 0x2E80..=0xA4CF | 0xAC00..=0xD7A3)
}

/// The work to lay out letters that nothing makes slow.
#[cfg(feature = "document-view")]
fn letters_work(text: &str) -> usize {
    let work = |c: char| match c {
        'a'..='z' | 'A'..='Z' | '0'..='9' | ' ' => 200,
        _ if c.is_ascii() => 1_500,
        _ if c.is_alphanumeric() => 4_000,
        _ => 9_000,
    };
    text.chars().fold(0, |sum, c| sum.saturating_add(work(c)))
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
pub(crate) struct Sum(usize, Rare, Piled);

#[cfg(any(feature = "data-grid", feature = "diagrams", feature = "document-view"))]
impl Sum {
    /// Adds a text of a data block. Whether it is too much: several blocks are in view together, and
    /// each writes some of its texts more than once.
    #[cfg(feature = "embeds")]
    pub(crate) fn block_text(&mut self, text: &str) -> bool {
        self.0 = self.0.saturating_add(layout_work(text));
        // Marks of rare scripts are laid out once, however often their text is written.
        let rare = self.1.work(text) / 10;
        self.0 = self.0.saturating_add(rare);
        self.2.add(text) || self.0 > MOST / 10
    }

    /// Adds a text that is in view with all the others, such as a label of a diagram. Whether it is
    /// too much.
    pub(crate) fn text(&mut self, text: &str) -> bool {
        let work = layout_work(text).saturating_add(self.1.work(text));
        self.0 = self.0.saturating_add(work);
        self.2.add(text) || self.0 > MOST
    }

    /// Adds the search for the web addresses of a text, which is done for the whole document at
    /// once. Whether it is too much.
    #[cfg(feature = "document-view")]
    pub(crate) fn links(&mut self, text: &str) -> bool {
        self.0 = self.0.saturating_add(link_work(text));
        self.0 > MOST
    }

    /// Adds a text that is laid out whole with all the others, however far it is from the view. Here
    /// the letters count too. Whether it is too much.
    #[cfg(feature = "document-view")]
    pub(crate) fn whole(&mut self, text: &str) -> bool {
        let work = letters_work(text).saturating_add(self.1.work(text));
        self.0 = self.0.saturating_add(work);
        self.0 > MOST
    }

    /// Adds a line of code that is laid out with those near it. Whether they are too much.
    #[cfg(feature = "document-view")]
    pub(crate) fn code(&mut self, line: &str) -> bool {
        if !line.is_ascii() {
            let letters = line.chars().filter(|c| !c.is_ascii()).count();
            self.0 = self.0.saturating_add(letters.saturating_mul(4_000));
        }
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
        // Nor where a word is too long for a line.
        if text.len() > LONG_WORD && !text.is_ascii() {
            for word in text
                .split(breaks)
                .filter(|word| word.chars().nth(LONG_WORD).is_some())
            {
                let marks = word.chars().filter(|&c| is_rare(c)).count();
                let marks = marks.saturating_mul(RARE_WORK + RARE_NEW);
                self.0 = self
                    .0
                    .saturating_add(letters_work(word))
                    .saturating_add(marks);
            }
        }
        // Rune may look through all styles for each letter, and does so again whenever it draws.
        let styled = text.len().saturating_mul(styles) > MOST / 30;
        self.2.add(text) || self.0 > MOST || work > MOST || styled
    }

    /// Adds a line of code that stands between the paragraphs. Whether it is too much.
    #[cfg(feature = "document-view")]
    pub(crate) fn code_line(&mut self, line: &str) -> bool {
        self.2.add(line) || code_work(line) > MOST
    }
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
    let (mut measure, mut rare) = (Measure::new(), 0);
    let fits = text.chars().take(SHOWN).take_while(|&c| {
        measure.add(c);
        rare += usize::from(is_rare(c) || is_above(c));
        let marks = measure.alone / RARE_WORK + rare;
        measure.work().saturating_sub(measure.alone) <= LITTLE && marks <= MARKS
    });
    let letters = fits.count();
    if text.chars().nth(letters).is_some() {
        begin(&mut text, letters);
    }
    text
}

/// What the texts that one view shows at the same time may cost together.
#[cfg(feature = "patterns")]
pub(crate) struct Room(Cell<usize>, RefCell<Rare>, Cell<Piled>);

#[cfg(feature = "patterns")]
impl Room {
    /// The room of a view that is built now.
    pub(crate) fn new() -> Room {
        Room(Cell::new(MOST), RefCell::default(), Cell::default())
    }

    /// The room for the summary of a data block, of which several are in view.
    #[cfg(feature = "document-view")]
    pub(crate) fn of_block() -> Room {
        Room(Cell::new(MOST / 30), RefCell::default(), Cell::default())
    }

    /// Whether a text still fits, which takes its room.
    fn takes(&self, text: &str) -> bool {
        let mut piled = self.2.get();
        if piled.add(text) {
            return false;
        }
        self.2.set(piled);
        self.lays_out(text)
    }

    /// The same without the marks over and under the letters.
    fn lays_out(&self, text: &str) -> bool {
        let measure = measure(text);
        let rare = self.1.borrow_mut().work(text);
        let work = measure.work().saturating_add(rare);
        // A mark that costs much each does so in every text.
        if work <= LITTLE && rare == 0 && measure.alone == 0 {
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

    /// The text to show on one line: a long one ends early too, because the rest has no place.
    #[cfg(feature = "data-grid")]
    pub(crate) fn line(&self, mut text: String) -> String {
        if text.chars().nth(SHOWN).is_some() {
            begin(&mut text, SHOWN);
        }
        self.text(text)
    }

    /// The text of a cell that is `width` points wide and one line high. Of a long or slow text only
    /// the letters that have a place are drawn. Of one that is too much work with the others in view,
    /// `text` holds the first 1,000 letters (`DGR-043`).
    #[cfg(feature = "data-grid")]
    pub(crate) fn cell(&self, mut text: String, width: f32) -> CellText {
        let seen = seen(&text, width);
        let (drawn, hidden) = text.split_at_checked(seen).unwrap_or((&text, ""));
        let short = text.len() <= SHORT && self.1.borrow_mut().work(hidden) == 0;
        let drawn = if short { text.as_str() } else { drawn };
        let quick = self.takes(drawn);
        if quick && drawn.len() == text.len() {
            return CellText::Whole(text);
        }
        let mut marks = 0;
        let shown = drawn.chars().take(SHOWN).take_while(|&c| {
            let sign = mark(c) && !c.is_alphanumeric();
            marks += usize::from(sign || is_above(c) || is_rare(c));
            quick || marks <= CELL_MARKS
        });
        let letters: Vec<char> = shown.chain(['…']).collect();
        let size = if quick { letters.len() } else { PIECE };
        let pieces = letters.chunks(size).map(String::from_iter).collect();
        let mut hint = text.chars().take(SHOWN).collect();
        if text.chars().nth(SHOWN).is_some() {
            begin(&mut hint, SHOWN);
        }
        // The name of the cell is not drawn, so its first part tells enough about its work.
        let start: String = text.chars().take(4 * SHOWN).collect();
        let more = text.len() / start.len().max(1);
        if measure(&start).work().saturating_mul(more * more) > MOST {
            text.clone_from(&hint);
        }
        CellText::Part { text, hint, pieces }
    }
}

/// Where the letters end that have a place in this width, as a number of bytes.
#[cfg(feature = "data-grid")]
fn seen(text: &str, width: f32) -> usize {
    let mut orphans = Orphans::default();
    let (mut left, mut alone) = (width, 0);
    let fits = text.char_indices().find(|&(_, c)| {
        // Less than what each letter takes in any font of the size of a table.
        let least = if c.is_ascii() {
            orphans.end();
            2.0
        } else if orphans.is_one(c) {
            alone += 1;
            6.0
        } else if mark(c) && !c.is_alphanumeric() || is_rare(c) {
            0.5
        } else {
            match u32::from(c) {
                0x0C00..=0x0DFF
                | 0x0E80..=0x109F
                | 0x1700..=0x1CFF
                | 0x2E80..=0xD7A3
                | 0x1_0000.. => 4.0,
                _ => 2.5,
            }
        };
        left -= least;
        // Nobody writes marks without their letters, so a few of them are enough to see that.
        left < 0.0 || alone > 2
    });
    fits.map_or(text.len(), |(at, _)| at)
}

/// The text of a cell.
#[cfg(feature = "data-grid")]
pub(crate) enum CellText {
    /// All of it.
    Whole(String),
    /// Its beginning, and that in the pieces to draw side by side.
    Part {
        text: String,
        /// The first 1,000 letters.
        hint: String,
        pieces: Vec<String>,
    },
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
    /// The text with a code in place of each mark that is too much with the others in view. Nothing of it
    /// is lost, and it is quick to draw.
    pub(crate) fn coded(&self, text: String) -> String {
        let mut piled = self.2.get();
        if !piled.clone().add(&text) {
            piled.add(&text);
            self.2.set(piled);
            return text;
        }
        let mut out = String::with_capacity(text.len());
        for c in text.chars() {
            let before = piled;
            if piled.add_letter(c) {
                piled = before;
                out.push_str(&code(c));
            } else {
                out.push(c);
            }
        }
        self.2.set(piled);
        out
    }

    /// The whole text in pieces that are quick to lay out one by one. A text that fits is one piece.
    /// A piece ends after a space where it has one.
    pub(crate) fn whole<'a>(&self, text: &'a str) -> Vec<&'a str> {
        if self.lays_out(text) {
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
            assert!(shown.chars().count() > 2 * MARKS && shown.ends_with('…'));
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
            hint,
            pieces,
        } = room.cell(text.clone(), 80.0)
        else {
            panic!("shown whole");
        };
        // Of its letters only those are drawn that have a place.
        let drawn = pieces.concat();
        assert!(layout_work(&drawn) <= LITTLE);
        assert!(text.starts_with(drawn.trim_end_matches('…')) && drawn.len() > 40);
        assert_eq!(shown.chars().count(), SHOWN + 1);
        assert_eq!(shown, hint);
        assert!(text.starts_with(shown.trim_end_matches('…')));
        // Marks without letters are slow one by one.
        let marks = room.cell("\u{f76} ".repeat(5_000), 80.0);
        let CellText::Part { text, pieces, .. } = marks else {
            panic!("shown whole");
        };
        assert_eq!(text.chars().count(), SHOWN + 1);
        assert_eq!(pieces.concat().chars().count(), 5);
    }

    #[cfg(feature = "data-grid")]
    #[test]
    fn dgr043_a_long_everyday_text_keeps_all_of_it() {
        let room = Room::new();
        for part in ["The office. ", "ภาษาไทย ", "漢字。", "العربية ", "తెలుగు "]
        {
            let short: String = part.chars().take(5).collect();
            assert!(matches!(room.cell(short.clone(), 80.0), CellText::Whole(t) if t == short));
            let long = part.repeat(400);
            let CellText::Part { text, hint, pieces } = room.cell(long.clone(), 80.0) else {
                panic!("{part} is drawn whole");
            };
            assert_eq!(text, long);
            assert_eq!(hint.chars().count(), SHOWN + 1);
            assert!(pieces.len() == 1 && pieces.concat().chars().count() < 60);
        }
    }

    // Letters of scripts for which most computers have no font, and long texts of other letters.
    #[cfg(feature = "document-view")]
    #[test]
    fn what_is_laid_out_together_is_added_up() {
        let telugu = |from: usize| {
            let word = |at: usize| {
                let letter = |n: usize| char::from_u32(0xC15 + (n % 20) as u32).unwrap();
                format!("{}\u{c46}{}\u{c3f} ", letter(at), letter(at / 20))
            };
            (from..from + 200).map(word).collect::<String>()
        };
        let mut sum = Sum::default();
        assert!(!sum.whole(&telugu(0)));
        // Rune keeps words that it knows.
        assert!((0..10).all(|_| !sum.whole(&telugu(0))));
        assert!((0..20).any(|at| sum.whole(&telugu(200 * at))));
        for (part, count) in [
            ("a:", 200_000),
            ("漢", 80_000),
            ("ب", 80_000),
            ("⌀", 40_000),
        ] {
            assert!(Sum::default().whole(&part.repeat(count)), "{part}");
        }
        assert!(!Sum::default().whole(&"The office of Mr. Smith. ".repeat(10_000)));
        assert!(Sum::default().code(&"漢".repeat(80_000)));
        assert!(!Sum::default().code(&"a => b;".repeat(1_000_000)));
        // A word without an end is laid out wherever it stands.
        let word = "б".repeat(4_000);
        let mut sum = Sum::default();
        assert!((0..100).any(|_| sum.paragraph(&word, 0)));
    }

    #[test]
    fn marks_without_their_letter_are_found() {
        for part in [
            "\u{f76} ",
            "a\u{c48}",
            "क\u{dd2}",
            "\u{abe3}\t",
            "1\u{dd2}",
            "\u{11a86}\u{11a87} ",
        ] {
            assert!(slow_layout(&part.repeat(2_250)), "{part:?}");
        }
        let mut orphans = Orphans::default();
        let texts = "हिन्दी में ภาษาไทยน้ำ မြန်မာစာ తెలుగు བོད་སྐད། ខ្មែរ සිංහල 🚀 → é か\u{3099}";
        assert!(!texts.chars().any(|c| orphans.is_one(c)));
    }

    /// Correct Tibetan with a mark on each letter, and marks on Chinese letters.
    const PILES: [&str; 3] = [
        "\u{f40}\u{f71}\u{f41}\u{f72}\u{f42}\u{f74} ",
        "漢\u{302a}",
        "漢\u{302a}\u{302b}\u{302c}\u{302d}",
    ];

    #[test]
    fn more_marks_over_and_under_letters_than_any_script_has_are_found() {
        for part in [
            "మానవులెల్లరును జన్మతః స్వతంత్రులును ",
            "മനുഷ്യരെല്ലാവരും തുല്യാവകാശങ്ങളോടും ",
            "འགྲོ་བ་མིའི་རིགས་རྒྱུད་ཡོངས་ལ་སྐྱེས་ཙམ་ཉིད་ནས་",
            "មនុស្សទាំងអស់ កើតមកមានសេរីភាព ",
            "လူတိုင်းသည် တူညီ လွတ်လပ်သော ဂုဏ်သိက္ခာဖြင့် ",
            "सभी मनुष्यों को गौरव और अधिकारों ",
            "มนุษย์ทั้งหลายเกิดมามีอิสระ",
            "בְּרֵאשִׁית בָּרָא אֱלֹהִים ",
            "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ",
            "Ta\u{302}\u{301}t ca\u{309} mo\u{323}i ngu\u{31b}o\u{31b}\u{300}i ",
            "👨\u{200d}👩\u{200d}👧 ✅\u{fe0f} ",
        ] {
            assert!(!Piled::default().add(&part.repeat(3_000)), "{part}");
        }
        for part in PILES {
            assert!(Piled::default().add(&part.repeat(1_200)), "{part}");
            // A few of them are fine, and so are many with other text between them.
            assert!(!Piled::default().add(&part.repeat(100)), "{part}");
            let apart = format!("{part}{}", "word ".repeat(4));
            assert!(!Piled::default().add(&apart.repeat(3_000)), "{part}");
        }
    }

    #[cfg(feature = "data-grid")]
    #[test]
    fn cells_with_too_many_marks_in_view_show_few_of_them() {
        for part in PILES {
            let room = Room::new();
            let marks = |text: &str| text.chars().filter(|&c| is_above(c)).count();
            let mut shown = 0;
            for _ in 0..1_000 {
                let text = part.repeat(20);
                shown += match room.cell(text.clone(), 80.0) {
                    CellText::Whole(text) => marks(&text),
                    CellText::Part {
                        text: name, pieces, ..
                    } => {
                        assert_eq!(name, text);
                        marks(&pieces.concat())
                    }
                };
            }
            assert!(shown < 1_000 * (CELL_MARKS + 2), "{part}: {shown}");
        }
    }

    #[cfg(feature = "patterns")]
    #[test]
    fn too_many_marks_are_written_as_codes_and_none_is_lost() {
        for part in PILES {
            let (room, text) = (Room::new(), part.repeat(3_000));
            let coded = room.coded(text.clone());
            let marks = coded.chars().filter(|&c| is_above(c)).count();
            assert!(4 * marks <= 2 * (coded.chars().count() - marks) + PILED);
            let whole = text.chars().filter(|&c| is_above(c)).map(|c| (code(c), c));
            let known: std::collections::HashMap<_, _> = whole.collect();
            let back = known
                .iter()
                .fold(coded, |t, (code, c)| t.replace(code, &c.to_string()));
            assert_eq!(back, text);
            let few = part.repeat(20);
            assert_eq!(Room::new().coded(few.clone()), few);
        }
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
