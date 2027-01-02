//! A measure for texts that come from others: whether one, or all that stand together, are more than a
//! view can show.
//!
//! Everyday text stays far below the limits. What stands together is measured together, because many
//! texts below a limit can be too much as well as one above it.

#[cfg(feature = "patterns")]
use std::borrow::Cow;
#[cfg(feature = "patterns")]
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
#[cfg(feature = "patterns")]
use std::collections::VecDeque;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::OnceLock;

mod orphans;

#[cfg(feature = "patterns")]
use super::unseen::code;
use super::unseen::is_unseen;
use orphans::{Orphans, RARE, STANDS};

/// The most work of one text, and of all that is in view together, in units of this measure.
const MOST: usize = 300_000_000;

/// Work that no number of texts in view turns into a stop.
#[cfg(feature = "patterns")]
const LITTLE: usize = 100_000;

/// The most letters that are shown of a text over the limit, or that one piece of it holds.
#[cfg(feature = "patterns")]
const SHOWN: usize = 1_000;

/// The most letters of a name on one line, those of them that make room for marks, and how many such names are
/// in view at the same time.
#[cfg(feature = "patterns")]
const NAME: usize = 200;
#[cfg(feature = "patterns")]
const NAME_PLACES: usize = 60;
#[cfg(feature = "patterns")]
const NAMES: usize = 50;

/// The work of the texts in one row of a long list: two everyday sentences in every script.
#[cfg(feature = "notices")]
const ROW: usize = MOST / 25;

/// The most marks that cost much each in a text that ends early.
#[cfg(feature = "patterns")]
const MARKS: usize = 10;

/// A text of a cell up to this many bytes is drawn whole unless it is slow.
#[cfg(feature = "data-grid")]
const SHORT: usize = 200;

/// The most marks and rare signs in a narrow cell that is too much with the others in view.
#[cfg(feature = "data-grid")]
const CELL_MARKS: usize = 4;

/// The letters of one piece of a text that is shown in part.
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

/// What is known about a character: `MARK`, `ABOVE`, `FLAT` and those of `orphans`.
type Kinds = [u8; 256];

const MARK: u8 = 1;
const ABOVE: u8 = 16;
const FLAT: u8 = 32;

/// The kinds of the characters, a page of 256 at a time, because finding them takes long for a
/// document of some million letters.
static KINDS: [OnceLock<Kinds>; 0x200] = [const { OnceLock::new() }; 0x200];

fn kind(c: char) -> u8 {
    let find = |c: char| {
        let above = u8::from(finds_above(c)) * ABOVE;
        let joined = matches!(c, '\u{1160}'..='\u{11ff}' | '\u{d7b0}'..='\u{d7ff}');
        let known = c.is_alphanumeric()
            || matches!(c, '\u{f0b}' | '\u{1f300}'..='\u{1faff}')
            || is_common_sign(c);
        let flat = u8::from(joined || !known || is_unseen(c)) * FLAT;
        (u8::from(finds_mark(c)) * MARK) | above | flat | orphans::kind(c)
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

/// Punctuation and signs beyond ASCII that every system can draw.
fn is_common_sign(c: char) -> bool {
    matches!(c, '\u{a1}'..='\u{ac}' | '\u{ae}'..='\u{bf}' | '\u{2010}'..='\u{2027}' | '\u{3001}'..='\u{3011}'
        | '\u{ff01}'..='\u{ff1f}')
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
    // The debug form of the standard library writes most marks as a number.
    (!c.is_alphanumeric() && !is_common_sign(c))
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

/// Whether a mark belongs to a script that few fonts can draw.
fn is_rare(c: char) -> bool {
    !c.is_ascii() && kind(c) & RARE != 0
}

/// The marks of rare scripts in the texts of one view. A word counts more the first time.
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

/// How far the marks of letters outnumber what everyday text has of them.
///
/// How many marks are in view does not follow from the length of a text, but from how close they stand.
/// Those that stand over or under a letter can be piled up in one place, so they are counted twice: by
/// themselves, and with those that take room of their own.
#[derive(Clone, Copy, Default)]
struct Piled {
    /// The marks over and under letters that no other character makes room for, in quarters.
    over: usize,
    /// All marks that no letter makes room for, in parts of `MARK_UNITS`, by their script.
    all: [Pile; 4],
    after_space: bool,
    /// The letters of the word so far.
    word: usize,
}

/// The marks of one script that no letter makes room for.
#[derive(Clone, Copy, Default)]
struct Pile {
    script: usize,
    units: usize,
}

/// The letters of a word that have a place in a line. The rest of a longer one stands beside the view.
const WORD: usize = 100;

/// The most marks of each kind that no letter makes room for.
const PILED: usize = 500 * 4;
const PILED_ALL: usize = 500 * MARK_UNITS;

/// The most marks of texts that do not break into lines and are laid out together. There letters without
/// marks make no room, because they can stand beside the view.
#[cfg(feature = "patterns")]
const PILED_BESIDE: usize = 2_000 * MARK_UNITS;

/// How many letters without marks have a place in a line of unknown width: in a table and its headers,
/// and in the title of a task or a row.
#[cfg(feature = "data-grid")]
const PLACES: usize = 25;
#[cfg(feature = "embeds")]
const TITLE_PLACES: usize = 60;

impl Piled {
    /// Adds a text that breaks into lines and is in view with the others. Whether it is too much.
    fn add(&mut self, text: &str) -> bool {
        (self.word, self.after_space) = (0, false);
        text.chars().any(|c| self.add_letter(c))
    }

    /// The same for a text that may take one of so many equal shares.
    #[cfg(feature = "notices")]
    fn add_share(&mut self, text: &str, shares: usize) -> bool {
        (self.word, self.after_space) = (0, false);
        text.chars().any(|c| {
            self.add_letter(c);
            self.is_over(shares)
        })
    }

    fn add_letter(&mut self, c: char) -> bool {
        self.over += above_units(c);
        self.pile(c);
        // Several spaces do not break into lines, and neither do several signs between Tibetan syllables.
        let space = matches!(c, ' ' | '\u{f0b}');
        self.word = if starts_word(c) { 0 } else { self.word + 1 };
        if self.word <= WORD && !(space && self.after_space) {
            self.make_room([c].into_iter());
        }
        self.after_space = space;
        self.is_too_much()
    }

    /// Adds a text on one line, of which this many letters have a place. Whether it is too much.
    #[cfg(any(feature = "embeds", feature = "data-grid"))]
    fn add_line(&mut self, text: &str, places: usize) -> bool {
        self.over += text.chars().map(above_units).sum::<usize>();
        text.chars().for_each(|c| self.pile(c));
        let wide = text.chars().filter(|&c| takes_room(c) || is_spacing(c));
        self.make_room(wide.take(places));
        self.is_too_much()
    }

    /// Adds a mark to those of its script. If a view has too many scripts, the last ones are taken together,
    /// and no letter counts as their own.
    fn pile(&mut self, c: char) {
        let units = mark_units(c);
        if units == 0 {
            return;
        }
        let script = script(c);
        let known = self.all.iter().position(|p| p.script == script);
        let place = known.or_else(|| self.all.iter().position(|p| p.units == 0));
        let pile = &mut self.all[place.unwrap_or(self.all.len() - 1)];
        pile.script = if place.is_some() { script } else { usize::MAX };
        pile.units += units;
    }

    /// The marks of all scripts.
    fn all(&self) -> usize {
        self.all.iter().map(|p| p.units).sum()
    }

    /// Letters make room for all marks, and marks that take room do so for those over and under letters.
    fn make_room(&mut self, letters: impl Iterator<Item = char>) {
        for c in letters {
            let taken = usize::from(takes_room(c) || is_spacing(c));
            self.over = self.over.saturating_sub(ROOM * taken);
            self.make_place(c);
        }
    }

    /// A letter makes room for the marks of its own script, and little for those of others, which do not
    /// stand on it but could be put beside it.
    fn make_place(&mut self, c: char) {
        if !takes_room(c) || self.all() == 0 {
            return;
        }
        let own = script(c);
        let own = self.all.iter_mut().find(|p| p.script == own && p.units > 0);
        if let Some(pile) = own {
            pile.units = pile.units.saturating_sub(letter_units(c));
            return;
        }
        let mut room = match c {
            // Letters of Japanese, Chinese and Korean are never narrow.
            '\u{3041}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}' | '\u{ac00}'..='\u{d7a3}' => 4,
            _ => NARROW_UNITS,
        };
        for pile in &mut self.all {
            let taken = room.min(pile.units);
            pile.units -= taken;
            room -= taken;
        }
    }

    fn is_too_much(&self) -> bool {
        self.is_over(1)
    }

    /// Whether it is more than one of so many equal shares of what a view holds.
    fn is_over(&self, shares: usize) -> bool {
        self.over > PILED / shares || self.all() > PILED_ALL / shares
    }
}

/// Whether the lines of a text, which break where they are too long, hold too many marks. Of each line
/// this many bytes are drawn.
#[cfg(feature = "patterns")]
pub(crate) fn too_many_marks(text: &str, line_bytes: usize) -> bool {
    let mut piled = Piled::default();
    let drawn = |line: &str| line.floor_char_boundary(line_bytes);
    !text.is_ascii()
        && text
            .lines()
            .any(|line| piled.add(line.split_at(drawn(line)).0))
}

/// Whether a line can break beside this character for certain: at a space, after a syllable of Tibetan, and at the
/// letters of Chinese, Japanese, Korean, Thai, Burmese, Khmer, Balinese and Javanese, but not at their signs.
fn starts_word(c: char) -> bool {
    match c {
        '\u{a0}' | '\u{2007}' | '\u{202f}' => false,
        '\u{f0b}' | '\u{200b}' => true,
        // The small letters stay with the one before them.
        'ぁ' | 'ぃ' | 'ぅ' | 'ぇ' | 'ぉ' | 'っ' | 'ゃ' | 'ゅ' | 'ょ' | 'ゎ' | 'ゕ' | 'ゖ' => {
            false
        }
        'ァ' | 'ィ' | 'ゥ' | 'ェ' | 'ォ' | 'ッ' | 'ャ' | 'ュ' | 'ョ' | 'ヮ' | 'ヵ' | 'ヶ' => {
            false
        }
        '\u{e01}'..='\u{e2e}' | '\u{1000}'..='\u{102a}' | '\u{1780}'..='\u{17a2}' => true,
        '\u{1b05}'..='\u{1b33}' | '\u{a984}'..='\u{a9b2}' => true,
        'あ'..='ゖ' | 'ア'..='ヺ' | '\u{3400}'..='\u{9fff}' | '\u{ac00}'..='\u{d7a3}' => true,
        _ => c.is_whitespace(),
    }
}

/// The quarters of a mark over or under a letter for which one character makes room.
const ROOM: usize = 2;

/// A mark over or under a letter in quarters, less for the scripts that have more of them.
fn above_units(c: char) -> usize {
    match c {
        _ if !is_above(c) => 0,
        '\u{590}'..='\u{6ff}' | '\u{780}'..='\u{7bf}' => 2,
        '\u{1000}'..='\u{109f}' => 3,
        _ => 4,
    }
}

/// What a mark of no single script counts.
const MARK_UNITS: usize = 12;

/// A mark of any kind. Everyday text of a script with vowel signs has up to seven for each ten letters,
/// written vowels of Hebrew and Arabic about one for each, Burmese a little more.
fn mark_units(c: char) -> usize {
    match c {
        _ if !is_above(c) && !is_spacing(c) => 0,
        // Accents stand on narrow letters, and every font has them.
        '\u{300}'..='\u{36f}' => 4,
        // So do the vowels from Hebrew to Thaana.
        '\u{590}'..='\u{8ff}' => 2,
        '\u{e00}'..='\u{eff}' => 5,
        '\u{109b}' => 10,
        '\u{1000}'..='\u{109f}' => 6,
        // Signs of several parts, which Tibetan has only in words from Sanskrit.
        '\u{f77}' | '\u{f79}' => 46,
        '\u{f73}' | '\u{f76}' | '\u{f78}' | '\u{f81}' => 36,
        // The vowels over letters count more than the letters below others.
        '\u{f72}' | '\u{f7a}'..='\u{f7d}' | '\u{f80}' => 18,
        '\u{f39}' | '\u{f75}' | '\u{f7e}'..='\u{f7f}' | '\u{f82}'..='\u{f87}' => 21,
        '\u{f00}'..='\u{fff}' => 11,
        '\u{11cb0}'..='\u{11cb6}' => 26,
        '\u{11c70}'..='\u{11cbf}' => 14,
        '\u{900}'..='\u{1cff}' | '\u{a800}'..='\u{abff}' | '\u{11000}'..='\u{11fff}' => {
            8 + 2 * parts(c)
        }
        _ => MARK_UNITS,
    }
}

/// For how much of a mark a character makes room.
const LETTER_UNITS: usize = 8;
const NARROW_UNITS: usize = 2;

/// For how much of a mark of its own script a letter makes room. The marks of the first scripts count less,
/// and so do their letters, which are narrow.
fn letter_units(c: char) -> usize {
    match c {
        // Marks do not stand on digits and signs, and many of these are narrow.
        _ if !c.is_alphabetic() => NARROW_UNITS,
        '\u{17dc}' => NARROW_UNITS,
        '\0'..='\u{8ff}'
        | '\u{f0b}'
        | '\u{1800}'..='\u{18af}'
        | '\u{1d00}'..='\u{2d7f}'
        | '\u{a4d0}'..='\u{a7ff}'
        | '\u{fb00}'..='\u{feff}'
        | '\u{ff61}'..='\u{ffdc}'
        | '\u{10000}'..='\u{109ff}'
        | '\u{10a60}'..='\u{10fff}'
        | '\u{1d400}'..='\u{1d7ff}' => NARROW_UNITS,
        '\u{e00}'..='\u{eff}' => 4,
        _ => LETTER_UNITS,
    }
}

/// Where the next script begins among the characters. Those without a script of their own are with the others.
const SCRIPTS: [u32; 121] = [
    0x590, 0x600, 0x700, 0x750, 0x780, 0x7c0, 0x800, 0x840, 0x860, 0x900, 0x980, 0xa00, 0xa80,
    0xb00, 0xb80, 0xc00, 0xc80, 0xd00, 0xd80, 0xe00, 0xe80, 0xf00, 0x1000, 0x10a0, 0x1200, 0x13a0,
    0x1700, 0x1720, 0x1740, 0x1760, 0x1780, 0x1800, 0x18b0, 0x1900, 0x1950, 0x1980, 0x19e0, 0x1a00,
    0x1a20, 0x1ab0, 0x1b00, 0x1b80, 0x1bc0, 0x1c00, 0x1c50, 0x1cd0, 0x1d00, 0x2e80, 0xa800, 0xa830,
    0xa840, 0xa880, 0xa900, 0xa930, 0xa960, 0xa980, 0xaa00, 0xaa80, 0xab00, 0xab30, 0xabc0, 0xac00,
    0x10a00, 0x10a60, 0x11000, 0x11080, 0x110d0, 0x11100, 0x11150, 0x11180, 0x111e0, 0x11200,
    0x11280, 0x112b0, 0x11300, 0x11380, 0x11400, 0x11480, 0x114e0, 0x11580, 0x11600, 0x11660,
    0x11680, 0x11700, 0x11750, 0x11800, 0x11850, 0x11900, 0x119a0, 0x11a00, 0x11a50, 0x11ab0,
    0x11c00, 0x11c70, 0x11cc0, 0x11d00, 0x11d60, 0x11db0, 0x11ee0, 0x11f00, 0x11f60, 0x16ad0,
    0x16b00, 0x16b90, 0x16f00, 0x16fa0, 0x1d165, 0x1d200, 0x1d800, 0x1dab0, 0x1e100, 0x1e150,
    0x1e290, 0x1e2c0, 0x1e300, 0x1e4d0, 0x1e500, 0x1e800, 0x1e8e0, 0x1e900, 0x1e960,
];

/// The number of the script of a character.
fn script(c: char) -> usize {
    match c {
        // Some letters and marks stand apart from the others of their script: of Devanagari, with the marks of
        // the Vedas, of Burmese, Meitei, Ethiopic, and of Korean and Chinese.
        '\u{1cd0}'..='\u{1cff}' | '\u{a8e0}'..='\u{a8ff}' | '\u{11b00}'..='\u{11b5f}' => {
            script('\u{900}')
        }
        '\u{2d80}'..='\u{2ddf}' | '\u{ab00}'..='\u{ab2f}' => script('\u{1200}'),
        '\u{1100}'..='\u{11ff}'
        | '\u{a960}'..='\u{a97f}'
        | '\u{ac00}'..='\u{d7ff}'
        | '\u{20000}'.. => script('\u{3000}'),
        '\u{a9e0}'..='\u{a9ff}' | '\u{aa60}'..='\u{aa7f}' => script('\u{1000}'),
        '\u{aae0}'..='\u{aaff}' => script('\u{abc0}'),
        _ => SCRIPTS.partition_point(|&start| start <= u32::from(c)),
    }
}

/// What a mark counts in a cell that is too much with the others in view: at least one mark of no
/// single script for each of its parts, and two where few fonts can draw it.
#[cfg(feature = "data-grid")]
fn shown_units(c: char) -> usize {
    let rare = if is_rare(c) { 2 * MARK_UNITS } else { 0 };
    (parts(c) * MARK_UNITS).max(mark_units(c)).max(rare)
}

/// The parts that a vowel sign is drawn as: some stand on two or three sides of their letter.
fn parts(c: char) -> usize {
    match c {
        '\u{ccb}' | '\u{ddd}' => 3,
        '\u{9cb}'..='\u{9cc}'
        | '\u{b48}'..='\u{b4c}'
        | '\u{bca}'..='\u{bcc}'
        | '\u{c48}'
        | '\u{cc0}'..='\u{cca}'
        | '\u{d4a}'..='\u{d4c}'
        | '\u{dda}'..='\u{dde}'
        | '\u{f73}'..='\u{f79}'
        | '\u{f81}'
        | '\u{17be}'..='\u{17c5}'
        | '\u{1b3b}'..='\u{1b43}'
        | '\u{1112e}'..='\u{1112f}'
        | '\u{1134b}'..='\u{1134c}'
        | '\u{114bb}'..='\u{114be}'
        | '\u{115ba}'..='\u{115bb}'
        | '\u{11938}' => 2,
        _ => 1,
    }
}

/// Whether a character is a mark that takes room of its own.
fn is_spacing(c: char) -> bool {
    !c.is_ascii() && kind(c) & (STANDS | ABOVE) == STANDS
        || matches!(c, '\u{302e}'..='\u{302f}' | '\u{1d165}'..='\u{1d166}' | '\u{1d16d}'..='\u{1d172}')
}

/// Whether a character takes room beside the others: a letter, a digit, or a sign that every system can
/// draw. All others are taken for invisible.
fn takes_room(c: char) -> bool {
    if c.is_ascii() {
        return !c.is_ascii_control();
    }
    kind(c) & (ABOVE | STANDS | FLAT) == 0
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

impl Default for Measure {
    fn default() -> Measure {
        Measure::new()
    }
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

/// The lines of code that are drawn together at most.
#[cfg(feature = "patterns")]
const LINES: usize = 64;

/// The letters of a word that is much longer than a line.
#[cfg(feature = "document-view")]
const LONG_WORD: usize = 1_000;

/// Whether a line can end at this letter: at a space, and anywhere in scripts without spaces.
#[cfg(feature = "document-view")]
fn breaks(c: char) -> bool {
    c.is_whitespace()
        || c.is_ascii()
        || matches!(u32::from(c), 0x0E00..=0x109F | 0x1780..=0x17FF | 0x1B05..=0x1B33 | 0xA984..=0xA9B2 | 0x2E80..=0xA4CF | 0xAC00..=0xD7A3)
}

/// The work to lay out letters that nothing makes slow, and for each beyond ASCII this much.
#[cfg(feature = "document-view")]
fn letters_work(text: &str, letter: usize) -> usize {
    let work = |c: char| match c {
        'a'..='z' | 'A'..='Z' | '0'..='9' | ' ' => 200,
        _ if c.is_ascii() => 1_500,
        _ if c.is_alphanumeric() || mark_units(c) > 0 => letter,
        // The signs between the words of these scripts are in the same fonts as their letters.
        '\u{900}'..='\u{109f}' | '\u{1780}'..='\u{17ff}' => letter,
        _ => 9_000,
    };
    text.chars().fold(0, |sum, c| sum.saturating_add(work(c)))
}

/// The work of a line of code. Its letters never join, so only marks count.
#[cfg(feature = "patterns")]
fn code_work(line: &str) -> usize {
    if line.is_ascii() {
        return 0;
    }
    let count = line.chars().filter(|&c| mark(c)).count();
    line.len().saturating_mul(count).saturating_mul(MARK_COST)
}

/// The rows of a table that are in view together, with their marks. A wide table is scrolled to the side,
/// so other columns make no room for the marks of one.
#[cfg(feature = "document-view")]
#[derive(Default)]
pub(crate) struct Rows {
    /// The lines and the marks of each of the last rows.
    last: VecDeque<(usize, usize)>,
    lines: usize,
    marks: usize,
}

#[cfg(feature = "document-view")]
impl Rows {
    /// The lines that are in view together.
    const LINES: usize = 40;
    /// The most marks in them, more than everyday text has in a very wide table.
    const MOST: usize = 4_000 * MARK_UNITS;

    /// Adds a row. Whether its marks and those of the rows before it are too much.
    pub(crate) fn add<'a>(&mut self, cells: impl Iterator<Item = &'a str>) -> bool {
        let (mut longest, mut columns, mut marks) = (0, 0, 0);
        for cell in cells {
            columns += 1;
            longest = longest.max(broken_letters(cell));
            marks += cell.chars().map(mark_units).sum::<usize>();
        }
        // Several columns share the width; more than six are scrolled.
        let lines = (longest * columns.min(6) / 130).max(1);
        self.last.push_back((lines, marks));
        self.lines += lines;
        self.marks += marks;
        while self.lines > Self::LINES && self.last.len() > 1 {
            let (lines, marks) = self.last.pop_front().unwrap_or_default();
            self.lines -= lines;
            self.marks -= marks;
        }
        // Of a row that is higher than the view only a part is in it.
        self.marks > Self::MOST * self.lines.div_ceil(Self::LINES)
    }
}

/// The letters of a text without those that stand beside the view because their word is too long.
#[cfg(feature = "document-view")]
fn broken_letters(text: &str) -> usize {
    let mut word = 0;
    let fits = |&c: &char| {
        if !takes_room(c) {
            return false;
        }
        word = if starts_word(c) { 0 } else { word + 1 };
        word <= WORD
    };
    text.chars().filter(fits).count()
}

/// Adds up the work of texts that are read or drawn together.
#[cfg(feature = "patterns")]
#[derive(Default)]
pub(crate) struct Sum {
    work: usize,
    #[cfg(any(feature = "data-grid", feature = "diagrams", feature = "document-view"))]
    rare: Rare,
    #[cfg(feature = "document-view")]
    piled: Piled,
    /// The marks of the texts that do not break into lines.
    beside: usize,
    /// The marks of the last lines of code.
    lines: VecDeque<usize>,
}

#[cfg(feature = "patterns")]
impl Sum {
    /// Adds a text of a data block. Whether it is too much: several blocks are in view together, and
    /// each writes some of its texts more than once.
    #[cfg(feature = "embeds")]
    pub(crate) fn block_text(&mut self, text: &str) -> bool {
        self.work = self.work.saturating_add(layout_work(text));
        // Marks of rare scripts are laid out once, however often their text is written.
        let rare = self.rare.work(text) / 10;
        self.work = self.work.saturating_add(rare);
        self.piled.add_line(text, TITLE_PLACES) || self.work > MOST / 10
    }

    /// Adds a text that is in view with all the others, such as a label of a diagram. Whether it is
    /// too much.
    #[cfg(any(feature = "data-grid", feature = "diagrams", feature = "document-view"))]
    pub(crate) fn text(&mut self, text: &str) -> bool {
        let work = layout_work(text).saturating_add(self.rare.work(text));
        self.work = self.work.saturating_add(work);
        self.beside += text.chars().map(mark_units).sum::<usize>();
        self.beside > PILED_BESIDE || self.work > MOST
    }

    /// Adds the search for the web addresses of a text, which is done for the whole document at
    /// once. Whether it is too much.
    #[cfg(feature = "document-view")]
    pub(crate) fn links(&mut self, text: &str) -> bool {
        self.work = self.work.saturating_add(link_work(text));
        self.work > MOST
    }

    /// Adds a text that is laid out whole with all the others, however far it is from the view. Here
    /// the letters count too. Whether it is too much.
    #[cfg(feature = "document-view")]
    pub(crate) fn whole(&mut self, text: &str) -> bool {
        // Marks of rare scripts cost much only where they are drawn, which `paragraph` counts.
        self.work = self.work.saturating_add(letters_work(text, 2_000));
        self.work > MOST
    }

    /// Adds a line of code that is laid out with those near it. Whether they are too much.
    pub(crate) fn code(&mut self, line: &str) -> bool {
        if !line.is_ascii() {
            let letters = line.chars().filter(|c| !c.is_ascii()).count();
            self.work = self.work.saturating_add(letters.saturating_mul(4_000));
        }
        self.work > MOST
    }

    /// Adds a paragraph of a document with this number of styles. Whether it is too much. Most
    /// paragraphs count alone; those with marks without a letter count together.
    #[cfg(feature = "document-view")]
    pub(crate) fn paragraph(&mut self, text: &str, styles: usize) -> bool {
        let measure = measure(text);
        let work = measure.work();
        if measure.alone > 0 {
            self.work = self.work.saturating_add(work);
        }
        // Nor where a word is too long for a line.
        if text.len() > LONG_WORD && !text.is_ascii() {
            for word in text
                .split(breaks)
                .filter(|word| word.chars().nth(LONG_WORD).is_some())
            {
                let marks = word.chars().filter(|&c| is_rare(c)).count();
                let marks = marks.saturating_mul(RARE_WORK + RARE_NEW);
                self.work = self
                    .work
                    .saturating_add(letters_work(word, 4_000))
                    .saturating_add(marks);
            }
        }
        // Many styles count with each letter.
        let styled = text.len().saturating_mul(styles) > MOST / 30;
        self.piled.add(text) || self.work > MOST || work > MOST || styled
    }

    /// Adds the words for a picture. They are shown only if the picture is missing, so they make no room for
    /// the marks of other texts.
    #[cfg(feature = "document-view")]
    pub(crate) fn picture(&mut self, words: &str) -> bool {
        let before = self.piled;
        let slow = self.paragraph(words, 0);
        self.piled.over = self.piled.over.max(before.over);
        if self.piled.all() < before.all() {
            self.piled.all = before.all;
        }
        slow
    }

    /// Adds a line of code that stands between the paragraphs. Whether it is too much.
    pub(crate) fn code_line(&mut self, line: &str) -> bool {
        let marks = line.chars().map(mark_units).sum();
        self.beside += marks;
        self.lines.push_back(marks);
        if self.lines.len() > LINES {
            self.beside -= self.lines.pop_front().unwrap_or(0);
        }
        self.beside > PILED_BESIDE || code_work(line) > MOST
    }
}

/// The work of finding the web addresses of a text.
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
        rare += usize::from(is_rare(c) || mark_units(c) > 0);
        let marks = measure.alone / RARE_WORK + rare;
        measure.work().saturating_sub(measure.alone) <= LITTLE && marks <= MARKS
    });
    let letters = fits.count();
    if text.chars().nth(letters).is_some() {
        begin(&mut text, letters);
    }
    text
}

/// A name on one line, such as the title of a task. It ends where no line shows more of it, and one with
/// more marks than letters have room for earlier. As many as a view has lines are no work together,
/// so a view needs no [`Room`] for them.
#[cfg(feature = "patterns")]
pub(crate) fn name(text: &str) -> Cow<'_, str> {
    name_of(text, MARKS, NAME).0
}

/// The texts in one row of a table or on one card, of which a view shows many at the same time.
/// Together they have about as many marks that cost much as one name, and each of them may have
/// [`RowTexts::LEAST`]. So a row looks the same wherever it stands in the view.
#[cfg(any(feature = "charts-core", feature = "mailbox", feature = "operations"))]
pub(crate) struct RowTexts(usize);

#[cfg(any(feature = "charts-core", feature = "mailbox", feature = "operations"))]
impl RowTexts {
    const LEAST: usize = 3;

    pub(crate) fn new() -> RowTexts {
        RowTexts(MARKS)
    }

    /// The next text of the row, which ends early as a [`name`] does.
    pub(crate) fn next<'t>(&mut self, text: &'t str) -> Cow<'t, str> {
        self.next_of(text, NAME)
    }

    /// The next text of the row, of which everyday letters are shown up to this many.
    pub(crate) fn next_of<'t>(&mut self, text: &'t str, letters: usize) -> Cow<'t, str> {
        let (text, marks) = name_of(text, self.0.clamp(Self::LEAST, MARKS), letters);
        self.0 = self.0.saturating_sub(marks);
        text
    }
}

/// A name with at most this many marks that cost much and this many letters, and how many of the marks it
/// has.
#[cfg(feature = "patterns")]
fn name_of(text: &str, most: usize, letters: usize) -> (Cow<'_, str>, usize) {
    let mut marks = 0;
    let (mut measure, mut piled, mut rare, mut wide) = (Measure::new(), Piled::default(), 0, 0);
    let fits = text.chars().take_while(|&c| {
        measure.add(c);
        piled.over += above_units(c);
        piled.pile(c);
        if takes_room(c) || is_spacing(c) {
            wide += 1;
            if wide <= NAME_PLACES {
                piled.make_room([c].into_iter());
            }
        }
        rare += usize::from(is_rare(c));
        let now = rare + measure.alone / RARE_WORK;
        let fits = measure.long <= letters
            && now <= most
            && measure.work().saturating_sub(measure.alone) <= LITTLE
            && piled.over <= PILED / NAMES
            && piled.all() <= PILED_ALL / NAMES;
        if fits {
            marks = now;
        }
        fits
    });
    let letters = fits.count();
    if text.chars().nth(letters).is_none() {
        return (Cow::Borrowed(text), marks);
    }
    let mut text: String = text.chars().take(letters).collect();
    text.push('…');
    (Cow::Owned(text), marks)
}

/// All that one document may hold of marks that cost much, in the parts of [`density`].
#[cfg(any(feature = "assistant", feature = "talks"))]
pub(crate) const DENSE: usize = 1_000;

/// From this part on a text counts with the others of its view. Everyday text stays below it in every script.
#[cfg(any(feature = "assistant", feature = "talks"))]
const DENSE_LEAST: usize = DENSE / NAMES;

/// How much a text that breaks into lines takes of what one document may hold of marks that no letter makes
/// room for, in parts of [`DENSE`]. Everyday text takes nothing, however long it is: each letter makes a
/// little more room here than in a document, where the marks of a long text may add up.
#[cfg(any(feature = "assistant", feature = "talks"))]
pub(crate) fn density(text: &str) -> usize {
    if text.is_ascii() {
        return 0;
    }
    let (mut dense, mut alone) = (Dense::default(), 0);
    let mut most = 0;
    for line in text.lines() {
        dense.begin_line();
        for c in line.chars() {
            dense.add(c);
            most = most.max(dense.part());
        }
        alone += dense.measure.alone;
    }
    most = most.max(alone.saturating_mul(DENSE) / MOST);
    if most < DENSE_LEAST { 0 } else { most }
}

/// The text with a code in place of each mark that no letter makes room for, but for a few. It is then as
/// quick to draw as everyday text, and nothing of it is lost.
#[cfg(any(feature = "assistant", feature = "talks"))]
pub(crate) fn thinned(text: &str) -> String {
    thinned_from(text, DENSE_LEAST, MARKS)
}

/// The same for a name that stands with hundreds of others: fewer of its marks stay.
#[cfg(any(feature = "assistant", feature = "talks"))]
pub(crate) fn thinned_name(text: &str) -> String {
    thinned_from(text, DENSE_LEAST / 2, 2)
}

#[cfg(any(feature = "assistant", feature = "talks"))]
fn thinned_from(text: &str, least: usize, most_alone: usize) -> String {
    let (mut dense, mut alone) = (Dense::default(), 0);
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        dense.begin_line();
        for c in line.chars() {
            let (piled, before) = (dense.piled, dense.measure.alone);
            dense.add(c);
            let stands_alone = dense.measure.alone > before;
            if dense.part() >= least || (stands_alone && alone >= most_alone) {
                dense.piled = piled;
                out.push_str(&code(c));
            } else {
                alone += usize::from(stands_alone);
                out.push(c);
            }
        }
    }
    out
}

/// The marks of a text so far.
#[cfg(any(feature = "assistant", feature = "talks"))]
#[derive(Default)]
struct Dense {
    piled: Piled,
    /// Of the line.
    measure: Measure,
    letters: u8,
}

#[cfg(any(feature = "assistant", feature = "talks"))]
impl Dense {
    fn begin_line(&mut self) {
        self.measure = Measure::new();
        (self.piled.word, self.piled.after_space) = (0, false);
    }

    fn add(&mut self, c: char) {
        self.measure.add(c);
        self.piled.add_letter(c);
        if takes_room(c) {
            self.letters = (self.letters + 1) % 3;
            self.piled.over -= usize::from(self.letters == 0 && self.piled.over > 0);
            if let Some(pile) = self.piled.all.iter_mut().find(|pile| pile.units > 0) {
                pile.units -= 1;
            }
        }
    }

    /// The marks that no letter made room for.
    fn part(&self) -> usize {
        let over = self.piled.over * DENSE / PILED;
        over.max(self.piled.all() * DENSE / PILED_ALL)
    }
}

/// How many everyday letters a text counts as when it gets another size. Those of scripts that join, or
/// that carry their vowels, are more work.
#[cfg(feature = "diagrams")]
pub(crate) fn letters(text: &str) -> usize {
    let one = |c: char| match u32::from(c) {
        0x0900..=0x109F | 0x1700..=0x1CFF | 0xA800..=0xABFF | 0x1_0A00..=0x1_EFFF => 40,
        0x0300..=0x036F | 0x0590..=0x08FF | 0x1100..=0x16FF | 0xFB1D..=0xFEFF | 0x1_F000.. => 8,
        _ => 1,
    };
    text.chars().map(one).sum()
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

    /// The room of one row of a long list, of which about [`NAMES`] are built at the same time. Rows with
    /// rooms of their own look the same wherever the user scrolls.
    #[cfg(feature = "notices")]
    pub(crate) fn of_row() -> Room {
        Room(Cell::new(ROW), RefCell::default(), Cell::default())
    }

    /// The text of such a row to show.
    #[cfg(feature = "notices")]
    pub(crate) fn row_text(&self, text: String) -> String {
        let fits = self.holds(|piled| piled.add_share(&text, NAMES)) && self.lays_out(&text);
        if fits { text } else { brief(text) }
    }

    /// Whether a text still fits, which takes its room.
    pub(crate) fn takes(&self, text: &str) -> bool {
        self.holds(|piled| piled.add(text)) && self.lays_out(text)
    }

    /// The same for a text on one line, of which this many letters have a place.
    #[cfg(feature = "data-grid")]
    fn takes_line(&self, text: &str, places: usize) -> bool {
        self.holds(|piled| piled.add_line(text, places)) && self.lays_out(text)
    }

    /// Whether the marks of a text still fit, which takes their room.
    fn holds(&self, add: impl Fn(&mut Piled) -> bool) -> bool {
        let mut piled = self.2.get();
        let slow = add(&mut piled);
        if !slow {
            self.2.set(piled);
        }
        !slow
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
        if self.takes_line(&text, PLACES) {
            text
        } else {
            brief(text)
        }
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
        let places = letters_in(width);
        let quick = self.takes_line(drawn, places);
        let most = CELL_MARKS.max(places / 4) * MARK_UNITS;
        if quick && drawn.len() == text.len() {
            return CellText::Whole(text);
        }
        let mut marks = 0;
        let shown = drawn.chars().take(SHOWN).take_while(|&c| {
            let sign = mark(c) && !c.is_alphanumeric();
            if sign || mark_units(c) > 0 || is_rare(c) {
                marks += shown_units(c);
            }
            quick || marks <= most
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

/// The everyday letters that have a place in this width.
#[cfg(feature = "data-grid")]
fn letters_in(width: f32) -> usize {
    (1..=SHOWN)
        .take_while(|&letters| letters as f32 * 6.0 <= width)
        .last()
        .unwrap_or(0)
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

#[cfg(feature = "patterns")]
impl Room {
    /// The text with a code in place of each mark that is too much with the others in view. Nothing of it
    /// is lost, and it is quick to draw.
    pub(crate) fn coded(&self, text: String) -> String {
        let mut piled = self.2.get();
        if self.holds(|piled| piled.add(&text)) {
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

/// Whether a text that stands alone, such as in a field, is too much work.
#[cfg(any(
    feature = "assistant",
    feature = "canvas",
    feature = "editors",
    feature = "marks",
    feature = "talks"
))]
pub(crate) fn slow_layout(text: &str) -> bool {
    !Room::new().takes(text)
}

/// No line of so few bytes takes a ninth of the most work.
#[cfg(any(feature = "assistant", feature = "talks"))]
const HEAVY_BYTES: usize = 1_000;

/// The most lines of a field that take that much, so that many of them do not stop the window
/// together.
#[cfg(any(feature = "assistant", feature = "talks"))]
const HEAVY_LINES: usize = 6;

/// Whether a field for a message that holds this text would stop the window for too long.
#[cfg(any(feature = "assistant", feature = "talks"))]
pub(crate) fn slow_field(text: &str) -> bool {
    // Three times the length is nine times the work: lines that cost a ninth of the most.
    let long = text.split('\n').filter(|line| line.len() > HEAVY_BYTES);
    let heavy = long.clone().filter(|line| slow_layout(&line.repeat(3)));
    long.clone().any(slow_layout) || heavy.count() > HEAVY_LINES
}

/// Whether a text of lines, of which those near the view are laid out together, is too much work.
#[cfg(feature = "patterns")]
pub(crate) fn slow_code(text: &str) -> bool {
    let mut sum = Sum::default();
    if text.lines().any(|line| sum.code_line(line)) {
        return true;
    }
    let mut lines = text.lines().peekable();
    while lines.peek().is_some() {
        let mut near = Sum::default();
        if lines.by_ref().take(LINES).any(|line| near.code(line)) {
            return true;
        }
    }
    false
}

/// Whether a text has a line with so many invisible characters and marks that reading it takes long. How
/// many are drawn together does not count.
#[cfg(feature = "editors")]
pub(crate) fn slow_line(text: &str) -> bool {
    text.lines().any(|line| code_work(line) > MOST)
}

/// Whether blocks of texts that break into lines, each text with the number of its styles, are too much
/// work. The blocks near the view are laid out together.
#[cfg(feature = "editors")]
pub(crate) fn slow_prose<'a, T>(blocks: impl Iterator<Item = T>) -> bool
where
    T: IntoIterator<Item = (&'a str, usize)>,
{
    let mut sum = Sum::default();
    let mut last = VecDeque::with_capacity(LINES);
    let (mut work, mut letters) = (0, 0);
    for block in blocks {
        let mut own = (0, 0);
        for (text, styles) in block {
            let signs = text.bytes().filter(|b| matches!(b, b'$' | b'\\')).count();
            own.0 = joined_work(text).saturating_add(own.0);
            own.1 = letters_work(text, 2_000).saturating_add(own.1);
            if signs > FORMULA_SIGNS || sum.paragraph(text, styles) || own.0 > MOST || own.1 > MOST
            {
                return true;
            }
        }
        if last.len() == LINES
            && let Some(first) = last.pop_front()
        {
            let (first_work, first_letters): (usize, usize) = first;
            work -= first_work;
            letters -= first_letters;
        }
        work += own.0;
        letters += own.1;
        last.push_back(own);
        if work > MOST || letters > MOST {
            return true;
        }
    }
    false
}

/// The work of the signs that join in a paragraph. Its marks count in `Piled`, for all paragraphs together.
#[cfg(feature = "editors")]
fn joined_work(text: &str) -> usize {
    let (mut long, mut joined, mut last) = (0_usize, 0_usize, ' ');
    for c in text.chars() {
        long += 1;
        joined += usize::from(joins(last, c));
        last = c;
    }
    long.saturating_mul(joined)
}

/// The most dollar signs and backslashes of one text, which bound the time to find its formulas.
#[cfg(feature = "editors")]
const FORMULA_SIGNS: usize = 4_000;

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

    #[cfg(any(feature = "charts-core", feature = "mailbox", feature = "operations"))]
    #[test]
    fn sec006_the_texts_of_a_row_share_the_marks_that_cost_much() {
        let dense = "క్ష్మ్యై".repeat(50);
        let mut row = RowTexts::new();
        let shown = [0; 6].map(|_| row.next(&dense).chars().count());
        assert_eq!(shown[0], name(&dense).chars().count());
        assert!(shown[1..].iter().all(|&n| (2..shown[0]).contains(&n)));
        // Everyday texts behind them stay whole, and a value keeps its number.
        for text in ["Tiếng Việt miền Bắc", "ภาคเหนือของประเทศไทย", "1,234 kg"]
        {
            assert_eq!(row.next(text), text);
        }
        assert!(row.next(&format!("1,234 {dense}")).starts_with("1,234 "));
        // So do everyday rows of scripts with many of these marks.
        for texts in [
            ["ఆంధ్ర ప్రదేశ్", "ఉత్తర ప్రాంతం", "అమ్మకాలు: 1,234"],
            ["ရန်ကုန်မြို့", "မန္တလေး", "1,234 ကီလို"],
        ] {
            let mut row = RowTexts::new();
            assert_eq!(texts.map(|text| row.next(text).into_owned()), texts);
        }
    }

    #[cfg(feature = "notices")]
    #[test]
    fn a_row_of_a_long_list_holds_everyday_texts_whole_and_ends_dense_ones_early() {
        for part in [
            "Mira Vale changed the price -> 4.20 (was 3.90). ",
            "మానవులెల్లరును జన్మతః స్వతంత్రులును సమానులును ",
            "လူတိုင်းသည် တူညီ လွတ်လပ်သော ဂုဏ်သိက္ခာဖြင့် ",
            "मुझे हिन्दी में प्रश्न पूछने हैं ",
            "السَّلَامُ عَلَيْكُمْ وَرَحْمَةُ اللَّهِ ",
            "มนุษย์ทั้งหลายเกิดมามีอิสระ ",
            "Người dùng đã thay đổi giá. ",
            "漢字。",
        ] {
            let sentence: String = part.chars().cycle().take(200).collect();
            let room = Room::of_row();
            assert_eq!(room.row_text(sentence.clone()), sentence, "{part}");
            assert_eq!(room.row_text(sentence.clone()), sentence, "{part}");
        }
        for part in ["క్ష్మ్యై", "ကြွေ့ှို့", "a\u{301}\u{323}\u{308} "]
        {
            let shown = Room::of_row().row_text(part.repeat(10));
            assert!(shown.ends_with('…'), "{part}: {shown}");
        }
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
        for part in [
            "မြန်မာစာ ",
            "हिन्दी भारत की एक प्रमुख भाषा है ",
            "ภาษาไทย",
            "שלום עולם ",
        ] {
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

    // Long texts of letters that nothing makes slow.
    #[cfg(feature = "document-view")]
    #[test]
    fn what_is_laid_out_together_is_added_up() {
        // Everyday text of any script fills 60 long paragraphs.
        for part in [
            "మానవులెల్లరును జన్మతః ",
            "มนุษย์ทั้งหลาย",
            "မြန်မာစာ ",
            "中文",
            "ខ្មែរ ",
        ] {
            let text: String = part.chars().cycle().take(1_500).collect();
            let mut sum = Sum::default();
            assert!((0..60).all(|_| !sum.whole(&text)), "{part}");
        }
        for (part, count) in [
            ("a:", 200_000),
            ("漢", 160_000),
            ("ب", 160_000),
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
    const PILES: [&str; 5] = [
        "\u{f40}\u{f71}\u{f41}\u{f72}\u{f42}\u{f74} ",
        "漢\u{302a}",
        "漢\u{302a}\u{302b}\u{302c}\u{302d}",
        // Marks that take room of their own.
        "\u{d9a}\u{ddd}\u{ddd}\u{ddd} ",
        "\u{1780}\u{17c5}\u{17c5}\u{17c5}",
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
            "සියලු මනුෂ්‍යයෝ නිදහස්ව උපත ලබා ඇත ",
            "בְּרֵאשִׁית בָּרָא אֱלֹהִים ",
            "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ",
            "Ta\u{302}\u{301}t ca\u{309} mo\u{323}i ngu\u{31b}o\u{31b}\u{300}i ",
            // Khamti, a verse of the Vedas, Meitei with old letters, and old Korean.
            "ꩡွꩢꩣိ ꩬွ်ꩭꩫ ",
            "अग्नि\u{1cd2}मीळे पुरोहितं यज्ञस्य देव ",
            "ꫢꫫ ꫣꫬ ꯃꯤ ",
            "\u{1102}\u{1161}\u{302e}\u{1105}\u{1161} \u{1106}\u{1161}\u{302f}\u{110a}\u{1173}\u{1107}\u{1175} ",
            "나\u{302e}라 ",
            "ހުރިހާ އިންސާނުން ދުނިޔެއަށް އުފަންވެގެން އަންނަނީ ",
            "ꦩꦤꦶꦩ꧀ꦧꦁꦩꦤꦮꦔꦏꦺꦴꦤ꧀ꦤꦶꦩꦫꦁ",
            "👨\u{200d}👩\u{200d}👧 ✅\u{fe0f} ",
        ] {
            assert!(!Piled::default().add(&part.repeat(3_000)), "{part}");
        }
        // Narrow letters make little room for the marks of other scripts.
        for narrow in [
            "i", " l", "1", ".", "ו", "ا", "ǀ", "ᐧ", "ⵏ", "\u{ff9e}", "ﺍ", "𝐢", "Ꭵ", "ᱛ", "ჿ",
            "ㅣ", "꛰", "𖬀",
        ] {
            for word in [
                "ఙెుiఖి",
                "ꯂꯩiꯁꯣꯣ",
                "ខៀiឃើៅ",
                "ཀཱིiཀི",
                "ကိုးiခူိ",
                "ᴀ\u{1dc4}\u{1dc5}iᴀ\u{1dc6}\u{1dc7}",
            ] {
                let text = word.replace('i', narrow) + narrow;
                assert!(Piled::default().add(&text.repeat(1_200)), "{text}");
            }
        }
        // So do digits and signs for those of their own.
        for part in [
            "៱\u{17c4}",
            "\u{17dc}\u{17cc}",
            "၁\u{102d}\u{102f}",
            "༡\u{f72}",
            "ཀཁ\u{f77}",
            "𑱲𑱳\u{11cb6}",
        ] {
            assert!(Piled::default().add(&part.repeat(3_000)), "{part}");
        }
        for part in PILES {
            assert!(Piled::default().add(&part.repeat(1_200)), "{part}");
            // Short texts after each other are no long word.
            let mut piled = Piled::default();
            let cells = [part, "漢字", "42", "文書", "月曜日", "東京都"];
            assert!((0..3_000).all(|_| cells.iter().all(|cell| !piled.add(cell))));
            // A few of them are fine, and so are many with other text between them.
            assert!(!Piled::default().add(&part.repeat(100)), "{part}");
            let apart = format!("{part}{}", "word ".repeat(4));
            assert!(!Piled::default().add(&apart.repeat(3_000)), "{part}");
            // What takes no room makes none for the marks.
            for flat in [
                "\u{fe0f}", "\u{200b}", "\u{200d}", "\u{11a8}", "\n", "\u{fff3}", "\u{fffc}",
                "\u{378}",
            ] {
                let hidden = format!("{part}{}", flat.repeat(20));
                assert!(Piled::default().add(&hidden.repeat(1_200)), "{flat:?}");
            }
            let word = format!("{} {} ", part.repeat(200), "a".repeat(1_000));
            assert!(Piled::default().add(&word.repeat(1_200)), "{part}");
            let spaces = format!("{part}{part}{part}{}", " ".repeat(20));
            assert!(Piled::default().add(&spaces.repeat(1_200)), "{part}");
        }
    }

    #[cfg(feature = "data-grid")]
    #[test]
    fn cells_with_too_many_marks_in_view_show_few_of_them() {
        for part in PILES {
            let room = Room::new();
            let marks = |text: &str| {
                let marks = text.chars().filter(|&c| mark_units(c) > 0);
                marks.map(parts).sum::<usize>()
            };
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
            // The first cells have room for 500 marks over what their letters allow.
            assert!(shown < 1_000 * CELL_MARKS + 3_000, "{part}: {shown}");
        }
    }

    /// Where the room is used up, a wide cell shows more marks, but fewer of those that count more.
    #[cfg(feature = "data-grid")]
    #[test]
    fn dgr050_a_wide_cell_shows_few_marks_that_count_much() {
        let shown = |part: &str, width: f32| {
            let room = Room::new();
            let text = part.repeat(200);
            let cells = (0..1_000).map(|_| room.cell(text.clone(), width));
            let Some(CellText::Part { pieces, .. }) = cells.last() else {
                panic!("{part} is whole")
            };
            let marks = pieces.concat();
            marks.chars().filter(|&c| mark_units(c) > 0).count()
        };
        // A mark of one part, a rare one, one of two parts, and the one that counts most.
        for (part, narrow, wide) in [
            ("\u{915}\u{947}", 4, 16),
            ("\u{abc0}\u{abe3}", 2, 8),
            ("\u{995}\u{9cb}", 2, 8),
            ("\u{f40}\u{f77}\u{f40}", 1, 4),
        ] {
            assert_eq!(shown(part, 80.0), narrow, "{part:?}");
            assert_eq!(shown(part, 395.0), wide, "{part:?}");
        }
    }

    /// Letters at the end of a line that does not break stand beside the view, not between the marks.
    #[test]
    fn letters_beside_the_view_make_no_room_for_marks() {
        for part in PILES {
            let line = format!("{}{}", part.repeat(50), "a".repeat(2_000));
            #[cfg(feature = "document-view")]
            {
                let many = |sum: &mut Sum| (0..60).any(|_| sum.code_line(&line));
                assert!(many(&mut Sum::default()), "{part}");
                // Far apart they do not add up.
                let mut sum = Sum::default();
                assert!((0..10_000).all(|at| !sum.code_line(if at % 20 == 0 {
                    &line
                } else {
                    ""
                })));
                let mut sum = Sum::default();
                assert!((0..200).any(|_| sum.paragraph(&part.repeat(20), 0) || sum.picture(&line)));
            }
            #[cfg(feature = "diagrams")]
            {
                let mut sum = Sum::default();
                assert!((0..100).any(|_| sum.text(&line)), "{part}");
            }
            #[cfg(feature = "data-grid")]
            {
                let room = Room::new();
                let shown = (0..300).map(|_| room.line(part.repeat(20) + &"a".repeat(900)));
                let marks = |text: String| text.chars().filter(|&c| mark_units(c) > 0).count();
                assert!(
                    shown.map(marks).sum::<usize>() < 300 * (MARKS + 4),
                    "{part}"
                );
            }
        }
        #[cfg(feature = "document-view")]
        {
            let row = ["漢\u{302a}\u{302b}\u{302c}".repeat(40), "a".repeat(9_000)];
            let mut rows = Rows::default();
            assert!((0..40).any(|_| rows.add(row.iter().map(String::as_str))));
            for (cell, columns) in [
                ("ภาษาไทยเป็นที่", 20),
                (&*"ภาษาไทยเป็นที่ ".repeat(20), 4),
                (&*"ภาษาไทยเป็นที่ ".repeat(100), 6),
            ] {
                let mut rows = Rows::default();
                assert!((0..1_000).all(|_| !rows.add([cell].into_iter().cycle().take(columns))));
            }
            let mut sum = Sum::default();
            let line = "// ภาษาไทย เป็นภาษาที่มีระดับเสียงของคำแน่นอน";
            assert!((0..10_000).all(|_| !sum.code_line(line)));
        }
    }

    #[cfg(feature = "patterns")]
    #[test]
    fn too_many_marks_are_written_as_codes_and_none_is_lost() {
        for part in PILES {
            let (room, text) = (Room::new(), part.repeat(3_000));
            let coded = room.coded(text.clone());
            let marks = coded.chars().filter(|&c| mark_units(c) > 0).count();
            assert!(2 * marks <= coded.chars().count() - marks + 2 * 500);
            let whole = text
                .chars()
                .filter(|&c| mark_units(c) > 0)
                .map(|c| (code(c), c));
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
        for part in [
            "हिन्दी भारत की एक प्रमुख भाषा है ",
            "السلام عليكم ",
            "a -> (b), ",
            "မြန်မာစာ ",
        ] {
            let text: String = part.chars().cycle().take(5_000).collect();
            assert!((0..50).all(|_| !sum.paragraph(&text, 20)), "{part}");
        }
        let short = "\u{f76} ".repeat(100);
        assert!(!sum.paragraph(&short, 0));
        assert!((0..100).any(|_| sum.paragraph(&short, 0)));
    }

    #[cfg(feature = "assistant")]
    #[test]
    fn everyday_text_takes_nothing_of_a_conversation() {
        for part in [
            "మానవులెల్లరును జన్మతః స్వతంత్రులును సమానులును ",
            "လူတိုင်းသည် တူညီ လွတ်လပ်သော ဂုဏ်သိက္ခာဖြင့် ",
            "འགྲོ་བ་མིའི་རིགས་རྒྱུད་ཡོངས་ལ་ ",
            "ᬲᬓᬮ᭄ᬯᬶᬃ ᬫᬦᬸᬲᬦᬾ ",
            "मुझे हिन्दी में प्रश्न पूछने हैं ",
            "السَّلَامُ عَلَيْكُمْ وَرَحْمَةُ اللَّهِ ",
            "בְּרֵאשִׁית עוֹלָם ",
            "มนุษย์ทั้งหลายเกิดมามีอิสระ",
            "Cafe\u{301}, tiếng Việt\n\n",
        ] {
            let text = part.repeat(2_000);
            assert_eq!(density(&text), 0, "{part}");
            assert_eq!(thinned(&text), text, "{part}");
            assert_eq!(thinned_name(part), part);
        }
    }

    #[cfg(feature = "assistant")]
    #[test]
    fn a_dense_text_keeps_all_of_it_and_is_everyday_work_when_thinned() {
        for part in [
            "క్ష్మ్యై",
            "ကြွေ့ှို့",
            "abcde\u{c4d}",
            "\u{f76} ",
            "a\u{301}\u{301}\n",
        ] {
            let text = part.repeat(500);
            assert!(density(&text) > DENSE / 4, "{part}: {}", density(&text));
            let thin = thinned(&text);
            assert_eq!(density(&thin), 0, "{part}");
            let mut back = thin;
            for c in part.chars() {
                back = back.replace(&code(c), &c.to_string());
            }
            assert_eq!(back, text, "{part}");
        }
    }
}
