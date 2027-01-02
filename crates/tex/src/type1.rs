//! Reads Type 1 fonts after the published format ("Adobe Type 1 Font Format", 1990).

use crate::drawing::{Path, Point, Segment, Transform, transformed};
use std::collections::HashMap;

/// How deep the parts of a letter may call each other.
const NESTED: u32 = 20;
/// The most steps of one letter.
const MOST_STEPS: u32 = 200_000;

pub(crate) struct Type1 {
    matrix: Transform,
    /// The names of the letters by their numbers.
    pub encoding: Vec<Option<String>>,
    glyphs: HashMap<String, Vec<u8>>,
    subrs: Vec<Vec<u8>>,
}

fn decrypt(content: &[u8], key: u16, skip: usize) -> Vec<u8> {
    let mut r = key;
    let mut out = Vec::with_capacity(content.len());
    for c in content {
        out.push(c ^ u8::try_from(r >> 8).unwrap_or(0));
        r = r
            .wrapping_add(u16::from(*c))
            .wrapping_mul(52_845)
            .wrapping_add(22_719);
    }
    out.drain(..skip.min(out.len()));
    out
}

/// The text without the heads of the parts that a `.pfb` file has.
fn without_heads(content: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(content.len());
    let mut at = 0;
    while let Some([0x80, 1 | 2, a, b, c, d]) = content.get(at..at + 6) {
        let length = u32::from_le_bytes([*a, *b, *c, *d]) as usize;
        let end = (at + 6).saturating_add(length).min(content.len());
        out.extend_from_slice(&content[at + 6..end]);
        at = end;
    }
    if at == 0 {
        return content.to_vec();
    }
    out
}

/// Words, names and data of the text of a font.
struct Scanner<'a> {
    content: &'a [u8],
    at: usize,
}

impl<'a> Scanner<'a> {
    fn next(&mut self) -> Option<&'a [u8]> {
        let c = self.content;
        loop {
            while c.get(self.at)?.is_ascii_whitespace() || c[self.at] == 0 {
                self.at += 1;
            }
            if c[self.at] != b'%' {
                break;
            }
            while c.get(self.at).is_some_and(|b| *b != b'\n' && *b != b'\r') {
                self.at += 1;
            }
        }
        let from = self.at;
        self.at += 1;
        let is_mark = |b: u8| b"()<>[]{}/%".contains(&b);
        if c[from] == b'(' {
            let mut open = 1;
            while open > 0 {
                match c.get(self.at)? {
                    b'\\' => self.at += 1,
                    b'(' => open += 1,
                    b')' => open -= 1,
                    _ => {}
                }
                self.at += 1;
            }
        } else if c[from] == b'/' || !is_mark(c[from]) {
            while c
                .get(self.at)
                .is_some_and(|b| !b.is_ascii_whitespace() && *b != 0 && !is_mark(*b))
            {
                self.at += 1;
            }
        }
        c.get(from..self.at.min(c.len()))
    }

    fn number(&mut self) -> Option<f64> {
        std::str::from_utf8(self.next()?).ok()?.parse().ok()
    }

    fn whole(&mut self) -> Option<usize> {
        std::str::from_utf8(self.next()?).ok()?.parse().ok()
    }

    /// The data after `42 RD `, without its key.
    fn data(&mut self, skip: usize) -> Option<Vec<u8>> {
        let length = self.whole()?;
        self.next()?;
        let from = self.at + 1;
        let end = from.checked_add(length)?;
        let data = self.content.get(from..end)?;
        self.at = end;
        Some(decrypt(data, 4330, skip))
    }
}

fn find(content: &[u8], what: &[u8]) -> Option<usize> {
    content.windows(what.len()).position(|w| w == what)
}

fn owned(word: &[u8]) -> String {
    String::from_utf8_lossy(word.strip_prefix(b"/").unwrap_or(word)).into_owned()
}

/// The names of an encoding file: `/Name [ /a /b ... ] def`.
pub(crate) fn read_encoding(content: &[u8]) -> Vec<Option<String>> {
    let mut words = Scanner { content, at: 0 };
    let mut out = Vec::new();
    while let Some(w) = words.next() {
        if w == b"[" {
            break;
        }
    }
    while let Some(w) = words.next() {
        if w == b"]" || out.len() == 256 {
            break;
        }
        out.push((w != b"/.notdef").then(|| owned(w)));
    }
    out.resize(256, None);
    out
}

impl Type1 {
    pub fn read(content: &[u8]) -> Option<Type1> {
        let content = without_heads(content);
        let start = find(&content, b"eexec")? + 5;
        let (head, rest) = content.split_at(start);
        let skip = rest.iter().take_while(|b| b.is_ascii_whitespace()).count();
        let secret = &rest[skip..];
        let is_hex = secret.len() > 4 && secret[..4].iter().all(u8::is_ascii_hexdigit);
        let secret = if is_hex {
            let digits: Vec<u8> = secret
                .iter()
                .filter_map(|b| char::from(*b).to_digit(16))
                .filter_map(|d| u8::try_from(d).ok())
                .collect();
            digits
                .as_chunks::<2>()
                .0
                .iter()
                .map(|d| d[0] * 16 + d[1])
                .collect::<Vec<u8>>()
        } else {
            secret.to_vec()
        };
        let secret = decrypt(&secret, 55_665, 4);
        let mut font = Type1 {
            matrix: Transform([0.001, 0.0, 0.0, 0.001, 0.0, 0.0]),
            encoding: vec![None; 256],
            glyphs: HashMap::new(),
            subrs: Vec::new(),
        };
        font.read_head(head);
        font.read_secret(&secret)?;
        Some(font)
    }

    fn read_head(&mut self, head: &[u8]) {
        let mut words = Scanner {
            content: head,
            at: 0,
        };
        let mut in_encoding = false;
        while let Some(w) = words.next() {
            match w {
                b"/FontMatrix" => {
                    words.next();
                    let mut matrix = [0.0; 6];
                    for m in &mut matrix {
                        *m = words.number().unwrap_or(0.0);
                    }
                    if matrix[0] != 0.0 && matrix[3] != 0.0 {
                        self.matrix = Transform(matrix);
                    }
                }
                b"/Encoding" => {
                    let at = words.at;
                    if words.next() == Some(b"StandardEncoding") {
                        self.encoding = standard_encoding();
                    } else {
                        words.at = at;
                        in_encoding = true;
                    }
                }
                b"dup" if in_encoding => {
                    let code = words.whole();
                    let name = words.next().filter(|n| n.starts_with(b"/"));
                    if let (Some(code), Some(name)) = (code, name)
                        && let Some(place) = self.encoding.get_mut(code)
                    {
                        *place = Some(owned(name));
                    }
                }
                b"def" | b"readonly" => in_encoding = false,
                _ => {}
            }
        }
    }

    fn read_secret(&mut self, secret: &[u8]) -> Option<()> {
        let mut words = Scanner {
            content: secret,
            at: 0,
        };
        let mut skip = 4;
        loop {
            match words.next()? {
                b"/lenIV" => skip = words.whole()?,
                b"/Subrs" => {
                    let count = words.whole()?.min(65_536);
                    self.subrs = vec![Vec::new(); count];
                    while let Some(w) = words.next() {
                        if w == b"dup" {
                            let index = words.whole()?;
                            let data = words.data(skip)?;
                            if let Some(place) = self.subrs.get_mut(index) {
                                *place = data;
                            }
                        } else if w == b"ND" || w == b"|-" || w == b"def" {
                            break;
                        }
                    }
                }
                b"/CharStrings" => break,
                _ => {}
            }
        }
        while let Some(w) = words.next() {
            if w == b"end" {
                break;
            }
            if w.starts_with(b"/") {
                let Some(data) = words.data(skip) else {
                    break;
                };
                self.glyphs.insert(owned(w), data);
            }
        }
        Some(())
    }

    /// The outline of a letter with the size 1.
    pub fn outline(&self, name: &str) -> Option<Path> {
        let run = self.drawn(name)?;
        Some(transformed(&run.path, &self.matrix))
    }

    /// The width of a letter with the size 1.
    pub fn width(&self, name: &str) -> Option<f64> {
        Some(self.drawn(name)?.width * self.matrix.0[0])
    }

    fn drawn(&self, name: &str) -> Option<Drawer<'_>> {
        let mut run = Drawer {
            font: self,
            path: Vec::new(),
            at: [0.0, 0.0],
            bearing: [0.0, 0.0],
            stack: Vec::new(),
            given: Vec::new(),
            flex: None,
            open: false,
            steps: 0,
            width: 0.0,
        };
        run.glyph(name)?;
        run.close();
        Some(run)
    }
}

/// Carries out the program of a letter.
struct Drawer<'a> {
    font: &'a Type1,
    path: Path,
    at: Point,
    /// Where the letter begins.
    bearing: Point,
    stack: Vec<f64>,
    /// What a call to PostScript leaves for `pop`.
    given: Vec<f64>,
    /// The points of a flat curve while they are collected.
    flex: Option<Vec<Point>>,
    open: bool,
    steps: u32,
    width: f64,
}

impl Drawer<'_> {
    fn glyph(&mut self, name: &str) -> Option<()> {
        let program = self.font.glyphs.get(name)?;
        self.run(program, 0);
        Some(())
    }

    fn close(&mut self) {
        if self.open {
            self.path.push(Segment::Close);
            self.open = false;
        }
    }

    fn arg(&self, i: usize) -> f64 {
        self.stack.get(i).copied().unwrap_or(0.0)
    }

    fn go(&mut self, x: f64, y: f64) {
        self.at = [self.at[0] + x, self.at[1] + y];
        if let Some(points) = &mut self.flex {
            points.push(self.at);
            return;
        }
        self.close();
        self.path.push(Segment::Move(self.at));
    }

    fn line(&mut self, x: f64, y: f64) {
        self.at = [self.at[0] + x, self.at[1] + y];
        self.path.push(Segment::Line(self.at));
        self.open = true;
    }

    fn curve(&mut self, d: [f64; 6]) {
        let a = [self.at[0] + d[0], self.at[1] + d[1]];
        let b = [a[0] + d[2], a[1] + d[3]];
        self.at = [b[0] + d[4], b[1] + d[5]];
        self.path.push(Segment::Curve(a, b, self.at));
        self.open = true;
    }

    /// False once the letter is finished.
    fn run(&mut self, program: &[u8], deep: u32) -> bool {
        let mut at = 0;
        while let Some(b) = program.get(at).copied() {
            at += 1;
            self.steps += 1;
            if self.steps > MOST_STEPS {
                return false;
            }
            let next = |i: usize| i32::from(program.get(i).copied().unwrap_or(0));
            let number = match b {
                32..=246 => i32::from(b) - 139,
                247..=250 => {
                    at += 1;
                    (i32::from(b) - 247) * 256 + next(at - 1) + 108
                }
                251..=254 => {
                    at += 1;
                    -(i32::from(b) - 251) * 256 - next(at - 1) - 108
                }
                255 => {
                    at += 4;
                    next(at - 4) << 24 | next(at - 3) << 16 | next(at - 2) << 8 | next(at - 1)
                }
                _ => {
                    let more = b == 12;
                    let code = if more {
                        at += 1;
                        program.get(at - 1).copied().unwrap_or(0)
                    } else {
                        b
                    };
                    match self.command(code, more, deep) {
                        Some(true) => continue,
                        Some(false) => return true,
                        None => return false,
                    }
                }
            };
            self.stack.push(f64::from(number));
        }
        true
    }

    /// True to go on, false at the end of a part, nothing at the end of the letter.
    fn command(&mut self, code: u8, more: bool, deep: u32) -> Option<bool> {
        let a = |i: usize| self.arg(i);
        match (more, code) {
            (false, 4) => self.go(0.0, a(0)),
            (false, 5) => self.line(a(0), a(1)),
            (false, 6) => self.line(a(0), 0.0),
            (false, 7) => self.line(0.0, a(0)),
            (false, 8) => self.curve([a(0), a(1), a(2), a(3), a(4), a(5)]),
            (false, 9) => self.close(),
            (false, 10) => {
                let n = self.stack.pop().unwrap_or(-1.0);
                let font = self.font;
                let index = (0..font.subrs.len()).find(|i| *i as f64 == n);
                if let Some(i) = index
                    && deep < NESTED
                    && !self.run(&font.subrs[i], deep + 1)
                {
                    return None;
                }
                return Some(true);
            }
            (false, 11) => return Some(false),
            (false, 13) => self.begin([a(0), 0.0], a(1)),
            (false, 14) => return None,
            (false, 21) => self.go(a(0), a(1)),
            (false, 22) => self.go(a(0), 0.0),
            (false, 30) => self.curve([0.0, a(0), a(1), a(2), a(3), 0.0]),
            (false, 31) => self.curve([a(0), 0.0, a(1), a(2), 0.0, a(3)]),
            (true, 6) => {
                self.accented([a(0), a(1), a(2), a(3), a(4)]);
                return None;
            }
            (true, 7) => self.begin([a(0), a(1)], a(2)),
            (true, 12) => {
                let (d, n) = (self.stack.pop()?, self.stack.pop()?);
                self.stack.push(if d == 0.0 { 0.0 } else { n / d });
                return Some(true);
            }
            (true, 16) => {
                self.other();
                return Some(true);
            }
            (true, 17) => {
                let n = self.given.pop().unwrap_or(0.0);
                self.stack.push(n);
                return Some(true);
            }
            (true, 33) => {}
            // What helps to draw small letters sharply.
            _ => {}
        }
        self.stack.clear();
        Some(true)
    }

    fn begin(&mut self, at: Point, width: f64) {
        // The parts of a letter with an accent have widths of their own.
        if self.width == 0.0 {
            self.width = width;
        }
        self.at = [at[0] + self.bearing[0], at[1] + self.bearing[1]];
    }

    /// A letter with an accent, both by their numbers in the standard encoding.
    fn accented(&mut self, [side, x, y, base, accent]: [f64; 5]) {
        let names = standard_encoding();
        let name = |n: f64| {
            let index = (0..256).find(|i| f64::from(*i) == n)?;
            names[index as usize].clone()
        };
        let (Some(base), Some(accent)) = (name(base), name(accent)) else {
            return;
        };
        let (left, moved) = (self.at[0], self.bearing);
        // An accented letter does not consist of accented letters.
        if moved != [0.0, 0.0] {
            return;
        }
        self.stack.clear();
        self.glyph(&base);
        self.close();
        self.stack.clear();
        self.bearing = [left - side + x, y];
        if self.bearing == [0.0, 0.0] {
            self.bearing[0] = f64::MIN_POSITIVE;
        }
        self.glyph(&accent);
        self.close();
    }

    /// `callothersubr`: flat curves, and what is put on a stack for later.
    fn other(&mut self) {
        let index = self.stack.pop().unwrap_or(-1.0);
        let count = self.stack.pop().unwrap_or(0.0);
        let keep = (0..=self.stack.len())
            .find(|k| (self.stack.len() - k) as f64 <= count)
            .unwrap_or(0);
        let mut args = self.stack.split_off(keep);
        self.given.clear();
        if index == 1.0 {
            self.flex = Some(Vec::new());
        } else if index == 0.0 {
            // The first of the seven points only gives the height of the curve.
            if let Some(p) = self.flex.take().filter(|p| p.len() >= 7) {
                self.path.push(Segment::Curve(p[1], p[2], p[3]));
                self.path.push(Segment::Curve(p[4], p[5], p[6]));
                self.open = true;
                self.given = vec![p[6][1], p[6][0]];
            }
        } else if index == 3.0 {
            self.given.push(3.0);
        } else if index != 2.0 {
            args.reverse();
            self.given = args;
        }
    }
}

/// The numbers of letters that a font has without an encoding of its own.
pub(crate) fn standard_encoding() -> Vec<Option<String>> {
    const PARTS: [(usize, &str); 7] = [
        (
            32,
            "space exclam quotedbl numbersign dollar percent ampersand quoteright parenleft \
             parenright asterisk plus comma hyphen period slash zero one two three four five six \
             seven eight nine colon semicolon less equal greater question at",
        ),
        (
            91,
            "bracketleft backslash bracketright asciicircum underscore quoteleft",
        ),
        (123, "braceleft bar braceright asciitilde"),
        (
            161,
            "exclamdown cent sterling fraction yen florin section currency quotesingle \
             quotedblleft guillemotleft guilsinglleft guilsinglright fi fl - endash dagger \
             daggerdbl periodcentered - paragraph bullet quotesinglbase quotedblbase quotedblright \
             guillemotright ellipsis perthousand - questiondown - grave acute circumflex tilde \
             macron breve dotaccent dieresis - ring cedilla - hungarumlaut ogonek caron emdash",
        ),
        (225, "AE - ordfeminine"),
        (232, "Lslash Oslash OE ordmasculine"),
        (241, "ae - - - dotlessi - - lslash oslash oe germandbls"),
    ];
    let mut out = vec![None; 256];
    for c in ('A'..='Z').chain('a'..='z') {
        out[c as usize] = Some(c.to_string());
    }
    for (first, names) in PARTS {
        for (i, name) in names.split_whitespace().enumerate() {
            out[first + i] = (name != "-").then(|| name.to_string());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encrypt(content: &[u8], key: u16) -> Vec<u8> {
        let mut r = key;
        let mut out = Vec::new();
        for p in [0; 4].iter().chain(content) {
            let c = p ^ u8::try_from(r >> 8).unwrap();
            out.push(c);
            r = r
                .wrapping_add(u16::from(c))
                .wrapping_mul(52_845)
                .wrapping_add(22_719);
        }
        out
    }

    /// A font with one letter: a square of 100 units that begins at 50.
    fn small_font() -> Vec<u8> {
        let program = [
            50 + 139,
            200,
            13, // 50 61 hsbw
            139,
            139,
            21, // 0 0 rmoveto
            239,
            6,
            239,
            7,
            39,
            6,
            9,
            14,
        ];
        let program = encrypt(&program, 4330);
        let mut secret =
            b"dup /Private 2 dict dup begin /lenIV 4 def /CharStrings 1 dict dup begin /A "
                .to_vec();
        secret.extend(format!("{} RD ", program.len()).bytes());
        secret.extend(&program);
        secret.extend(b" ND end end");
        let mut font = b"%!PS\n/FontMatrix [0.001 0 0 0.001 0 0] readonly def /Encoding 256 array dup 65 /A put readonly def currentfile eexec\n".to_vec();
        font.extend(encrypt(&secret, 55_665));
        font
    }

    #[test]
    fn a_small_font_is_read() {
        let font = Type1::read(&small_font()).unwrap();
        assert_eq!(font.encoding[65].as_deref(), Some("A"));
        let outline = font.outline("A").unwrap();
        assert_eq!(outline.len(), 5);
        let Segment::Line(p) = outline[2] else {
            panic!("{outline:?}");
        };
        assert!((p[0] - 0.15).abs() < 1e-9 && (p[1] - 0.1).abs() < 1e-9);
        assert!(font.outline("B").is_none());
    }

    #[test]
    fn damaged_fonts_do_no_harm() {
        let font = small_font();
        for i in 0..font.len() {
            let _ = Type1::read(&font[..i]).and_then(|f| f.outline("A"));
            let mut other = font.clone();
            other[i] = other[i].wrapping_add(77);
            let _ = Type1::read(&other).and_then(|f| f.outline("A"));
        }
    }
}
