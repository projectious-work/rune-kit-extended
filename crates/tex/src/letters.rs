//! Finds the outlines of letters: from the name that TeX knows through the list `pdftex.map` to a
//! Type 1 font, or through a virtual font that is put together from others.

use crate::arith::Scaled;
use crate::drawing::{Drawing, Face, Glyph, Transform};
use crate::engine::Machine;
use crate::font::Font;
use crate::node::FontId;
use crate::script::{BIG_POINT, Step};
use crate::token::frozen;
use crate::type1::{Type1, read_encoding};
use std::collections::HashMap;
use std::rc::Rc;

/// How deep virtual fonts may use each other.
const NESTED: u32 = 5;
/// The most commands that one letter of a virtual font may take.
const MOST_STEPS: u32 = 10_000;
/// The size that the metrics of the parts of a virtual font have.
const WHOLE: Scaled = 1 << 24;

/// A line of `pdftex.map`.
#[derive(Clone, Debug, Default, PartialEq)]
struct Entry {
    encoding: Option<String>,
    file: Option<String>,
    slant: f64,
    extend: f64,
}

/// Where the letters of a font come from.
#[derive(Clone)]
enum Source {
    /// The place of the face.
    Face(usize),
    Virtual(Rc<Virtual>),
}

struct Virtual {
    /// Each with its metrics in the size `WHOLE` and how large it is in this font.
    fonts: HashMap<i32, (Source, Rc<Font>, f64)>,
    first: Option<i32>,
    packets: HashMap<u8, Vec<u8>>,
}

/// What is needed to draw the letters of a face.
struct Maker {
    font: Option<Rc<Type1>>,
    encoding: Option<Rc<Vec<Option<String>>>>,
    change: Transform,
}

/// The fonts that were used so far.
#[derive(Default)]
pub(crate) struct Letters {
    map: Option<HashMap<String, Entry>>,
    /// How many of the commands `\pdfmapfile` and `\pdfmapline` are in the map.
    seen: usize,
    texts: Option<HashMap<String, String>>,
    by_id: HashMap<FontId, Source>,
    by_name: HashMap<String, Source>,
    makers: Vec<Maker>,
    files: HashMap<String, Option<Rc<Type1>>>,
    encodings: HashMap<String, Option<Rc<Vec<Option<String>>>>>,
}

fn read_line(line: &str) -> Option<(String, Entry)> {
    let line = line.trim();
    if line.is_empty() || line.starts_with(['%', '*', ';', '#']) {
        return None;
    }
    let mut entry = Entry {
        extend: 1.0,
        ..Entry::default()
    };
    let mut words = Vec::new();
    for (i, part) in line.split('"').enumerate() {
        if i % 2 == 1 {
            let parts: Vec<&str> = part.split_whitespace().collect();
            for pair in parts.windows(2) {
                let number = pair[0].parse().ok().filter(|n: &f64| n.abs() < 100.0);
                match (pair[1], number) {
                    ("SlantFont", Some(n)) => entry.slant = n,
                    ("ExtendFont", Some(n)) => entry.extend = n,
                    _ => {}
                }
            }
            continue;
        }
        // A file may stand apart from its `<`.
        let part = part.replace("< ", "<");
        words.extend(part.split_whitespace().map(String::from));
    }
    let mut words = words.into_iter();
    let name = words.next()?;
    for word in words {
        let Some(file) = word.strip_prefix('<') else {
            continue;
        };
        let file = file.trim_start_matches(['<', '[']).to_string();
        let ends = |end: &str| file.to_ascii_lowercase().ends_with(end);
        if ends(".enc") {
            entry.encoding = Some(file);
        } else {
            entry.file = Some(file);
        }
    }
    Some((name, entry))
}

fn read_map(content: &[u8], map: &mut HashMap<String, Entry>) {
    for line in String::from_utf8_lossy(content).lines() {
        if let Some((name, entry)) = read_line(line) {
            map.insert(name, entry);
        }
    }
}

/// The meaning of the names of letters, from the lines `\pdfglyphtounicode{A}{0041}`.
pub(crate) fn read_texts(content: &[u8]) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for line in String::from_utf8_lossy(content).lines() {
        let Some(rest) = line.strip_prefix("\\pdfglyphtounicode{") else {
            continue;
        };
        let mut parts = rest.split(['{', '}']);
        if let (Some(name), Some(""), Some(codes)) = (parts.next(), parts.next(), parts.next()) {
            let text = codes
                .split_whitespace()
                .filter_map(|c| char::from_u32(u32::from_str_radix(c, 16).ok()?))
                .collect();
            out.insert(name.to_string(), text);
        }
    }
    out
}

/// The meaning of a name that says it itself: `A`, `uni0041`, `u1D400`.
pub(crate) fn own_text(name: &str) -> Option<String> {
    let mut chars = name.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        return Some(c.to_string());
    }
    let code = name
        .strip_prefix("uni")
        .or_else(|| name.strip_prefix('u'))?;
    (4..=6).contains(&code.len()).then_some(())?;
    let code = u32::from_str_radix(code, 16).ok()?;
    char::from_u32(code).map(|c| c.to_string())
}

/// The Latin Modern font that looks like one of the European Computer Modern fonts, such as
/// `ecrm1000`. These have outlines only if cm-super is installed; the widths stay their own.
fn stand_in(name: &str) -> Option<String> {
    let (head, rest) = name.split_at_checked(2)?;
    let head = match head {
        "ec" => "ec",
        "tc" => "ts1",
        _ => return None,
    };
    let (kind, size) = rest.split_at_checked(2)?;
    let size = f64::from(size.parse::<u16>().ok()?) / 100.0;
    let (kind, sizes): (_, &[u8]) = match kind {
        "rm" => ("r", &[5, 6, 7, 8, 9, 10, 12, 17]),
        "bx" => ("bx", &[5, 6, 7, 8, 9, 10, 12]),
        "ti" => ("ri", &[7, 8, 9, 10, 12]),
        "sl" => ("ro", &[8, 9, 10, 12, 17]),
        "ss" => ("ss", &[8, 9, 10, 12, 17]),
        "si" => ("sso", &[8, 9, 10, 12, 17]),
        "tt" => ("tt", &[8, 9, 10, 12]),
        "rb" => ("b", &[10]),
        "bi" => ("bxi", &[10]),
        "bl" => ("bxo", &[10]),
        "cc" => ("csc", &[10]),
        // There are no bold small capitals.
        "xc" => ("csc", &[10]),
        "sc" | "oc" => ("csco", &[10]),
        "dh" => ("dunh", &[10]),
        "sx" => ("ssbx", &[10]),
        "so" => ("ssbo", &[10]),
        "it" => ("tti", &[10]),
        "st" => ("tto", &[10]),
        "tc" => ("tcsc", &[10]),
        "vt" => ("vtt", &[10]),
        "ui" => ("u", &[10]),
        _ => return None,
    };
    let far = |n: u8| (f64::from(n) - size).abs();
    let near = sizes
        .iter()
        .copied()
        .min_by(|a, b| far(*a).total_cmp(&far(*b)))?;
    Some(format!("{head}-lm{kind}{near}"))
}

impl Machine<'_> {
    /// Draws a letter with its origin at a place in points; `wide` stretches it.
    pub fn draw_letter(&mut self, steps: &mut Vec<Step>, id: FontId, code: u8, at: [f64; 2]) {
        let source = match self.letters.by_id.get(&id) {
            Some(s) => s.clone(),
            None => {
                let name = self.font(id).file.clone();
                let source = self.find_face(&name, 0);
                self.letters.by_id.insert(id, source.clone());
                source
            }
        };
        let font = self.font(id);
        let place = Transform([
            1.0 + f64::from(font.wider) / 1000.0,
            0.0,
            0.0,
            1.0,
            at[0] + f64::from(font.spaced) / 2.0 / BIG_POINT,
            at[1],
        ]);
        let size = f64::from(font.size);
        self.draw_from(steps, &source, size, code, &place, 0);
    }

    fn draw_from(
        &mut self,
        steps: &mut Vec<Step>,
        source: &Source,
        size: f64,
        code: u8,
        at: &Transform,
        deep: u32,
    ) {
        match source {
            Source::Face(face) => {
                self.make_glyph(*face, code);
                let size = size / BIG_POINT;
                let at = Transform([size, 0.0, 0.0, size, 0.0, 0.0]).then(at);
                steps.push(Step::Letter(*face, code, at));
            }
            Source::Virtual(v) => {
                if deep < NESTED
                    && let Some(packet) = v.packets.get(&code)
                {
                    self.draw_packet(steps, v, packet, size, at, deep);
                }
            }
        }
    }

    /// Carries out the small program of a letter in a virtual font.
    fn draw_packet(
        &mut self,
        steps: &mut Vec<Step>,
        v: &Virtual,
        packet: &[u8],
        size: f64,
        at: &Transform,
        deep: u32,
    ) {
        let mut bytes = Bytes {
            content: packet,
            at: 0,
        };
        let unit = size / f64::from(1 << 20) / BIG_POINT;
        // h, v, w, x, y, z
        let mut now = [0.0_f64; 6];
        let mut saved = Vec::new();
        let mut font = v.first;
        for _ in 0..MOST_STEPS {
            let Some(op) = bytes.take() else {
                return;
            };
            let mut length = |first: u8| bytes.signed(u32::from(op - first) + 1);
            let sign = match op {
                0..=127 => Some((op, true)),
                128..=131 => length(128).map(|c| (u8::try_from(c & 255).unwrap_or(0), true)),
                133..=136 => length(133).map(|c| (u8::try_from(c & 255).unwrap_or(0), false)),
                _ => None,
            };
            if let Some((code, go)) = sign {
                let Some((source, metrics, grow)) = font.and_then(|f| v.fonts.get(&f)) else {
                    continue;
                };
                let place = Transform::moved(now[0], -now[1]).then(at);
                self.draw_from(steps, source, size * grow, code, &place, deep + 1);
                let width = metrics.extent(char::from(code)).map_or(0, |e| e.width);
                if go {
                    now[0] += f64::from(width) / f64::from(WHOLE) * size * grow / BIG_POINT;
                }
                continue;
            }
            let length = |first: u8, b: &mut Bytes| {
                f64::from(b.signed(u32::from(op - first) + 1).unwrap_or(0)) * unit
            };
            match op {
                132 | 137 => {
                    let h = f64::from(bytes.signed(4).unwrap_or(0)) * unit;
                    let w = f64::from(bytes.signed(4).unwrap_or(0)) * unit;
                    if h > 0.0 && w > 0.0 {
                        let [x, y] = at.apply([now[0], -now[1]]);
                        steps.push(Step::Rule([x, y, w, h]));
                    }
                    if op == 132 {
                        now[0] += w;
                    }
                }
                141 => {
                    if saved.len() < 100 {
                        saved.push(now);
                    }
                }
                142 => now = saved.pop().unwrap_or(now),
                143..=146 => now[0] += length(143, &mut bytes),
                147 => now[0] += now[2],
                148..=151 => {
                    now[2] = length(148, &mut bytes);
                    now[0] += now[2];
                }
                152 => now[0] += now[3],
                153..=156 => {
                    now[3] = length(153, &mut bytes);
                    now[0] += now[3];
                }
                157..=160 => now[1] += length(157, &mut bytes),
                161 => now[1] += now[4],
                162..=165 => {
                    now[4] = length(162, &mut bytes);
                    now[1] += now[4];
                }
                166 => now[1] += now[5],
                167..=170 => {
                    now[5] = length(167, &mut bytes);
                    now[1] += now[5];
                }
                171..=234 => font = Some(i32::from(op) - 171),
                235..=238 => font = bytes.signed(u32::from(op) - 234),
                239..=242 => {
                    let n = bytes.signed(u32::from(op) - 238).unwrap_or(0);
                    bytes.at = bytes.at.saturating_add(usize::try_from(n).unwrap_or(0));
                }
                _ => {}
            }
        }
    }

    /// Looks for the letters of a font by the name of its file.
    fn find_face(&mut self, name: &str, deep: u32) -> Source {
        if let Some(source) = self.letters.by_name.get(name) {
            return source.clone();
        }
        self.read_maps();
        let entry = self.letters.map.as_ref().and_then(|m| m.get(name)).cloned();
        let is_virtual = entry.is_none() && deep < NESTED;
        let parts = is_virtual
            .then(|| self.host.read(&format!("{name}.vf")))
            .flatten()
            .and_then(|content| self.read_virtual(&content, deep));
        let source = match parts {
            Some(v) => Source::Virtual(Rc::new(v)),
            None => {
                let map = self.letters.map.as_ref();
                let entry = entry.or_else(|| map?.get(&stand_in(name)?).cloned());
                Source::Face(self.new_face(name, entry.as_ref()))
            }
        };
        let kept = source.clone();
        self.letters.by_name.insert(name.to_string(), kept);
        source
    }

    fn read_maps(&mut self) {
        let mut map = match self.letters.map.take() {
            Some(map) => map,
            None => {
                let mut map = HashMap::new();
                if let Some(content) = self.read_file("pdftex.map") {
                    read_map(&content, &mut map);
                }
                map
            }
        };
        for i in self.letters.seen..self.pdf.maps.len() {
            let what = self.pdf.maps[i].clone();
            let signs = |t: &str| t.trim_start_matches(['+', '=', '-', ' ']).to_string();
            if let Some(file) = what.strip_prefix("file ") {
                if let Some(content) = self.read_file(&signs(file)) {
                    read_map(&content, &mut map);
                }
            } else if let Some(line) = what.strip_prefix("line ") {
                read_map(signs(line).as_bytes(), &mut map);
            }
        }
        self.letters.seen = self.pdf.maps.len();
        self.letters.map = Some(map);
    }

    fn new_face(&mut self, name: &str, entry: Option<&Entry>) -> usize {
        let mut maker = Maker {
            font: None,
            encoding: None,
            change: Transform::SAME,
        };
        match entry {
            Some(entry) => {
                if let Some(file) = &entry.file {
                    maker.font = self.type1(file);
                }
                if let Some(file) = &entry.encoding {
                    maker.encoding = self.encoding(file);
                }
                maker.change = Transform([entry.extend, 0.0, entry.slant, 1.0, 0.0, 0.0]);
            }
            None => self.missing(&format!("{name}.pfb")),
        }
        self.letters.makers.push(maker);
        self.drawing.fonts.push(Face {
            name: name.to_string(),
            ..Face::default()
        });
        self.drawing.fonts.len() - 1
    }

    fn type1(&mut self, file: &str) -> Option<Rc<Type1>> {
        if let Some(font) = self.letters.files.get(file) {
            return font.clone();
        }
        let content = self.read_file(file);
        let font = content.and_then(|c| Type1::read(&c)).map(Rc::new);
        self.letters.files.insert(file.to_string(), font.clone());
        font
    }

    fn encoding(&mut self, file: &str) -> Option<Rc<Vec<Option<String>>>> {
        if let Some(encoding) = self.letters.encodings.get(file) {
            return encoding.clone();
        }
        let content = self.read_file(file);
        let encoding = content.map(|c| Rc::new(read_encoding(&c)));
        let kept = encoding.clone();
        self.letters.encodings.insert(file.to_string(), kept);
        encoding
    }

    /// Puts a letter into its face, unless it is there.
    fn make_glyph(&mut self, face: usize, code: u8) {
        let known = |d: &Drawing| {
            d.fonts
                .get(face)
                .is_some_and(|f| f.glyphs.contains_key(&u16::from(code)))
        };
        if known(&self.drawing) {
            return;
        }
        if self.letters.texts.is_none() {
            let content = self.host.read("glyphtounicode.tex").unwrap_or_default();
            self.letters.texts = Some(read_texts(&content));
        }
        let Some(maker) = self.letters.makers.get(face) else {
            return;
        };
        let own = maker.font.as_ref().map(|f| &f.encoding);
        let names = maker.encoding.as_deref().or(own);
        let name = names.and_then(|n| n.get(usize::from(code))?.clone());
        let mut glyph = Glyph::default();
        match name {
            Some(name) => {
                let outline = maker.font.as_ref().and_then(|f| f.outline(&name));
                glyph.outline =
                    crate::drawing::transformed(&outline.unwrap_or_default(), &maker.change);
                let texts = self.letters.texts.as_ref();
                // `a.sc` and the like are forms of `a`.
                let base = name.split('.').next().unwrap_or(&name);
                glyph.text = texts
                    .and_then(|t| t.get(&name).or_else(|| t.get(base)).cloned())
                    .or_else(|| own_text(base))
                    .unwrap_or_default();
            }
            None if maker.font.is_none() && code.is_ascii_graphic() => {
                glyph.text = char::from(code).to_string();
            }
            None => {}
        }
        if let Some(face) = self.drawing.fonts.get_mut(face) {
            face.glyphs.insert(u16::from(code), glyph);
        }
    }

    fn read_virtual(&mut self, content: &[u8], deep: u32) -> Option<Virtual> {
        let mut bytes = Bytes { content, at: 0 };
        if (bytes.take()?, bytes.take()?) != (247, 202) {
            return None;
        }
        let comment = usize::from(bytes.take()?);
        bytes.at += comment + 8;
        let mut out = Virtual {
            fonts: HashMap::new(),
            first: None,
            packets: HashMap::new(),
        };
        loop {
            let op = bytes.take()?;
            let (length, code) = match op {
                0..=241 => {
                    let code = bytes.take()?;
                    bytes.at += 3;
                    (usize::from(op), i32::from(code))
                }
                242 => {
                    let length = usize::try_from(bytes.signed(4)?).ok()?;
                    let code = bytes.signed(4)?;
                    bytes.at += 4;
                    (length, code)
                }
                243..=246 => {
                    let number = bytes.signed(u32::from(op) - 242)?;
                    bytes.at += 4;
                    let scale = bytes.signed(4)?;
                    bytes.at += 4;
                    let (area, name) = (bytes.take()?, bytes.take()?);
                    let length = usize::from(area) + usize::from(name);
                    let name = content.get(bytes.at..bytes.at + length)?;
                    bytes.at += length;
                    let name = String::from_utf8_lossy(name).into_owned();
                    out.first = out.first.or(Some(number));
                    let grow = f64::from(scale) / f64::from(1 << 20);
                    if let Some(font) = self.local_font(&name) {
                        let source = self.find_face(&name, deep + 1);
                        out.fonts.insert(number, (source, Rc::new(font), grow));
                    }
                    continue;
                }
                _ => return Some(out),
            };
            let packet = content.get(bytes.at..bytes.at.checked_add(length)?)?;
            bytes.at += length;
            if let Ok(code) = u8::try_from(code) {
                out.packets.insert(code, packet.to_vec());
            }
        }
    }

    fn local_font(&mut self, name: &str) -> Option<Font> {
        let content = self.read_file(&format!("{name}.tfm"))?;
        Font::read(&content, frozen::NULL, name, WHOLE)
    }
}

/// Reads numbers as DVI files hold them.
struct Bytes<'a> {
    content: &'a [u8],
    at: usize,
}

impl Bytes<'_> {
    fn take(&mut self) -> Option<u8> {
        let b = self.content.get(self.at).copied();
        self.at += 1;
        b
    }

    /// A number of one to four bytes with its sign.
    fn signed(&mut self, count: u32) -> Option<i32> {
        let mut n = 0_u32;
        for _ in 0..count {
            n = n << 8 | u32::from(self.take()?);
        }
        let shift = 32_u32.saturating_sub(8 * count).min(31);
        Some((n << shift).cast_signed() >> shift)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_of_the_map_are_read() {
        let (name, entry) = read_line(
            "ptmro8r NimbusRomNo9L-Regu \" .167 SlantFont TeXBase1Encoding ReEncodeFont \" <8r.enc <utmr8a.pfb",
        )
        .unwrap();
        assert_eq!(name, "ptmro8r");
        assert_eq!(entry.slant, 0.167);
        assert_eq!(entry.encoding.as_deref(), Some("8r.enc"));
        assert_eq!(entry.file.as_deref(), Some("utmr8a.pfb"));
        assert_eq!(read_line("% nothing"), None);
    }

    #[test]
    fn fonts_without_outlines_get_their_relative() {
        let name = |n| super::stand_in(n).unwrap_or_default();
        assert_eq!(name("ecrm1095"), "ec-lmr10");
        assert_eq!(name("ecbx2488"), "ec-lmbx12");
        assert_eq!(name("tctt0900"), "ts1-lmtt9");
        assert_eq!(name("ecrm"), "");
        assert_eq!(name("cmr10"), "");
    }

    #[test]
    fn names_tell_what_they_mean() {
        let texts = read_texts(b"\\pdfglyphtounicode{ffi}{0066 0066 0069}\nnothing");
        assert_eq!(texts.get("ffi").map(String::as_str), Some("ffi"));
        assert_eq!(own_text("uni0041").as_deref(), Some("A"));
        assert_eq!(own_text("union"), None);
    }

    #[test]
    fn numbers_keep_their_sign() {
        let mut bytes = Bytes {
            content: &[0xFF, 0xFF, 0xFE, 0x01, 0x02],
            at: 0,
        };
        assert_eq!(bytes.signed(1), Some(-1));
        assert_eq!(bytes.signed(2), Some(-2));
        assert_eq!(bytes.signed(3), None);
    }
}
