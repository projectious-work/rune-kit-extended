//! Letters with accents, for the commands of LaTeX and for the order of names.

/// For each accent its command, the mark that follows a letter without a sign of its own, and pairs
/// of a letter and the same letter with the accent.
const ACCENTS: [(char, char, &str); 13] = [
    ('`', '\u{300}', "aàeèiìoòuùnǹAÀEÈIÌOÒUÙNǸ"),
    (
        '\'',
        '\u{301}',
        "aáeéiíoóuúyýcćnńsśzźlĺrŕAÁEÉIÍOÓUÚYÝCĆNŃSŚZŹLĹRŔ",
    ),
    (
        '^',
        '\u{302}',
        "aâeêiîoôuûcĉgĝhĥjĵsŝwŵyŷAÂEÊIÎOÔUÛCĈGĜHĤJĴSŜWŴYŶ",
    ),
    ('~', '\u{303}', "aãnñoõiĩuũAÃNÑOÕIĨUŨ"),
    ('"', '\u{308}', "aäeëiïoöuüyÿAÄEËIÏOÖUÜYŸ"),
    ('=', '\u{304}', "aāeēiīoōuūAĀEĒIĪOŌUŪ"),
    ('.', '\u{307}', "cċeėgġzżIİCĊEĖGĠZŻ"),
    ('u', '\u{306}', "aăgğuŭeĕiĭoŏAĂGĞUŬEĔIĬOŎ"),
    ('v', '\u{30c}', "cčdďeěnňrřsštťzžaǎgǧCČDĎEĚNŇRŘSŠTŤZŽAǍGǦ"),
    ('H', '\u{30b}', "oőuűOŐUŰ"),
    ('r', '\u{30a}', "aåuůAÅUŮ"),
    ('c', '\u{327}', "cçsşgģkķlļnņrŗtţCÇSŞGĢKĶLĻNŅRŖTŢ"),
    ('k', '\u{328}', "aąeęiįuųAĄEĘIĮUŲ"),
];

/// Accents without letters of their own here: a dot and a bar below.
const BELOW: [(char, char); 2] = [('d', '\u{323}'), ('b', '\u{331}')];

/// Whether a command of LaTeX, without its backslash, puts an accent on the next letter.
pub(super) fn is_accent(command: char) -> bool {
    ACCENTS.iter().any(|(own, _, _)| *own == command)
        || BELOW.iter().any(|(own, _)| *own == command)
}

fn pairs(letters: &str) -> impl Iterator<Item = (char, char)> {
    let mut letters = letters.chars();
    std::iter::from_fn(move || Some((letters.next()?, letters.next()?)))
}

/// Writes a letter with the accent of a command.
pub(super) fn accented(command: char, letter: char, out: &mut String) {
    if let Some((_, mark, letters)) = ACCENTS.iter().find(|(own, _, _)| *own == command) {
        match pairs(letters).find(|(plain, _)| *plain == letter) {
            Some((_, whole)) => out.push(whole),
            None => out.extend([letter, *mark]),
        }
    } else {
        out.push(letter);
        let below = BELOW.iter().find(|(own, _)| *own == command);
        out.extend(below.map(|(_, mark)| *mark));
    }
}

/// The text as it counts for the order: small letters without accents, words with one space.
pub(super) fn folded(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_ascii() {
            out.push(c.to_ascii_lowercase());
            continue;
        }
        match c {
            'ß' | 'ẞ' => out.push_str("ss"),
            'æ' | 'Æ' => out.push_str("ae"),
            'œ' | 'Œ' => out.push_str("oe"),
            'ø' | 'Ø' => out.push('o'),
            'ł' | 'Ł' => out.push('l'),
            'đ' | 'Đ' | 'ð' | 'Ð' => out.push('d'),
            'þ' | 'Þ' => out.push_str("th"),
            '\u{300}'..='\u{36f}' => {}
            _ => {
                let mut all = ACCENTS.iter().flat_map(|(_, _, letters)| pairs(letters));
                match all.find(|(_, whole)| *whole == c) {
                    Some((plain, _)) => out.push(plain.to_ascii_lowercase()),
                    None => out.extend(c.to_lowercase()),
                }
            }
        }
    }
    let words = out.split(|c: char| !c.is_alphanumeric());
    words
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}
