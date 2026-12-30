//! Marks of scripts such as Telugu or Tibetan that stand without a letter of their script, which nobody
//! writes. A font puts a circle in place of the letter, and laying that out takes long.

/// The marks that take room of their own (general category `Mc` of Unicode) from U+0700, with the other
/// marks and the unassigned characters between them. The standard library does not tell them from
/// letters.
const SPACING: [(u32, u32); 97] = [
    (0x903, 0x903),
    (0x93B, 0x93B),
    (0x93E, 0x94F),
    (0x982, 0x983),
    (0x9BE, 0x9CC),
    (0x9D7, 0x9D7),
    (0xA03, 0xA03),
    (0xA3E, 0xA40),
    (0xA83, 0xA83),
    (0xABE, 0xACC),
    (0xB02, 0xB03),
    (0xB3E, 0xB57),
    (0xBBE, 0xBCC),
    (0xBD7, 0xBD7),
    (0xC01, 0xC03),
    (0xC41, 0xC44),
    (0xC82, 0xC83),
    (0xCBE, 0xCD6),
    (0xCF3, 0xD03),
    (0xD3E, 0xD4C),
    (0xD57, 0xD57),
    (0xD82, 0xD83),
    (0xDCF, 0xDDF),
    (0xDF2, 0xDF3),
    (0xF3E, 0xF3F),
    (0xF7F, 0xF7F),
    (0x102B, 0x103C),
    (0x1056, 0x1057),
    (0x1062, 0x1064),
    (0x1067, 0x106D),
    (0x1083, 0x108C),
    (0x108F, 0x108F),
    (0x109A, 0x109C),
    (0x1715, 0x1715),
    (0x1734, 0x1734),
    (0x17B6, 0x17C8),
    (0x1923, 0x1938),
    (0x1A19, 0x1A1A),
    (0x1A55, 0x1A72),
    (0x1B04, 0x1B04),
    (0x1B35, 0x1B44),
    (0x1B82, 0x1B82),
    (0x1BA1, 0x1BAA),
    (0x1BE7, 0x1BF3),
    (0x1C24, 0x1C35),
    (0x1CE1, 0x1CE1),
    (0x1CF7, 0x1CF7),
    (0xA823, 0xA827),
    (0xA880, 0xA881),
    (0xA8B4, 0xA8C3),
    (0xA952, 0xA953),
    (0xA983, 0xA983),
    (0xA9B4, 0xA9C0),
    (0xAA2F, 0xAA34),
    (0xAA4D, 0xAA4D),
    (0xAA7B, 0xAA7D),
    (0xAAEB, 0xAAEF),
    (0xAAF5, 0xAAF5),
    (0xABE3, 0xABEA),
    (0xABEC, 0xABEC),
    (0x1_1000, 0x1_1002),
    (0x1_1082, 0x1_1082),
    (0x1_10B0, 0x1_10B8),
    (0x1_112C, 0x1_112C),
    (0x1_1145, 0x1_1146),
    (0x1_1182, 0x1_1182),
    (0x1_11B3, 0x1_11C0),
    (0x1_11CE, 0x1_11CE),
    (0x1_122C, 0x1_1235),
    (0x1_12E0, 0x1_12E2),
    (0x1_1302, 0x1_1303),
    (0x1_133E, 0x1_134D),
    (0x1_1357, 0x1_1357),
    (0x1_1362, 0x1_1363),
    (0x1_1435, 0x1_1445),
    (0x1_14B0, 0x1_14C1),
    (0x1_15AF, 0x1_15BE),
    (0x1_1630, 0x1_163E),
    (0x1_16AC, 0x1_16B6),
    (0x1_1720, 0x1_1726),
    (0x1_182C, 0x1_1838),
    (0x1_1930, 0x1_193D),
    (0x1_1940, 0x1_1940),
    (0x1_1942, 0x1_1942),
    (0x1_19D1, 0x1_19DF),
    (0x1_19E4, 0x1_19E4),
    (0x1_1A39, 0x1_1A39),
    (0x1_1A57, 0x1_1A58),
    (0x1_1A97, 0x1_1A97),
    (0x1_1C2F, 0x1_1C3E),
    (0x1_1CA9, 0x1_1CB4),
    (0x1_1D8A, 0x1_1D96),
    (0x1_1EF5, 0x1_1EF6),
    (0x1_1F03, 0x1_1F03),
    (0x1_1F34, 0x1_1F41),
    (0x1_6F51, 0x1_6F87),
    (0x1_6FF0, 0x1_6FF1),
];

/// Whether a letter belongs to the one after it and takes a circle where that is missing. Those are the
/// letters that Unicode calls prefixed, preceding or with a stacker.
fn leans(c: char) -> bool {
    matches!(u32::from(c), 0x0CF1..=0x0CF2 | 0x0D4E | 0x1CF5..=0x1CF6 | 0x1_1003..=0x1_1004 | 0x1_11C2..=0x1_11C3
        | 0x1_1460..=0x1_1461 | 0x1_193F | 0x1_1941 | 0x1_1A3A | 0x1_1A84..=0x1_1A89 | 0x1_1D46 | 0x1_1F02)
}

/// A character that belongs to a letter, one that takes a circle without the letter after it, and one of
/// a script that few fonts can draw.
pub(super) const STANDS: u8 = 2;
const LEANS: u8 = 4;
pub(super) const RARE: u8 = 8;

/// These kinds of a character, as a sum.
pub(super) fn kind(c: char) -> u8 {
    [(is_mark(c), STANDS), (leans(c), LEANS), (is_rare(c), RARE)]
        .iter()
        .map(|&(is, kind)| if is { kind } else { 0 })
        .sum()
}

/// Whether it is a mark of a script that few fonts can draw.
fn is_rare(c: char) -> bool {
    let known = matches!(u32::from(c), 0x0000..=0x06FF | 0x0780..=0x07FF | 0x0900..=0x0BFF | 0x0E00..=0x0E7F
        | 0x1720..=0x173F | 0x1A00..=0x1A1F | 0xA900..=0xA92F);
    !known && (leans(c) || is_mark(c))
}

/// Whether a character is a mark of a script that has such marks.
fn is_mark(c: char) -> bool {
    let code = u32::from(c);
    // Accents, the marks of Japanese and signs of icon fonts stand beside other scripts; Chinese and Korean
    // have none.
    let shared = matches!(code, 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x2000..=0xA4CF | 0xAC00..=0xD7A3 | 0xE000..=0xFFFF
        | 0x1_D100..=0x1_D1FF | 0x1_F3FB..=0x1_F3FF | 0xE_0000..=0x10_FFFF);
    if code < 0x0700 || shared {
        return false;
    }
    let at = SPACING.partition_point(|&(_, last)| last < code);
    let spacing = SPACING.get(at).is_some_and(|&(first, _)| first <= code);
    // The debug form of the standard library writes the other marks as a number.
    spacing || c.escape_debug().next() == Some('\\')
}

/// Finds them while it goes through a text.
#[derive(Default)]
pub(super) struct Orphans {
    /// The part of Unicode of the letter that a mark would belong to.
    letter: Option<u32>,
}

impl Orphans {
    /// Whether the next character is a mark without its letter.
    pub(super) fn is_one(&mut self, c: char) -> bool {
        let kind = super::kind(c);
        if kind & LEANS != 0 {
            return true;
        }
        let part = Some(u32::from(c) >> 8);
        if kind & STANDS != 0 {
            return self.letter != part;
        }
        self.letter = part.filter(|_| c.is_alphanumeric());
        false
    }

    /// No letter comes before the next character.
    pub(super) fn end(&mut self) {
        self.letter = None;
    }
}
