//! The fonts within PDF files: which letter a code stands for, how wide it is and how it looks.

use crate::canvas::{Objects, matrix};
use crate::cff::Cff;
use crate::drawing::{Face, Glyph, Path, Picture, Transform};
use crate::held::{self, Held};
use crate::letters::{own_text, read_texts};
use crate::pdf_file::{Dict, Reader, Value};
use crate::truetype::TrueType;
use crate::type1::{Type1, standard_encoding};
use crate::work;
use std::collections::HashMap;
use std::rc::Rc;

/// The most entries of a list from codes to letters or texts.
const MOST_ENTRIES: usize = 200_000;

type Names = Vec<Option<String>>;

enum Source {
    Type1(Type1),
    Cff(Cff),
    TrueType(TrueType),
}

/// How the letters of a font are found.
enum Kind {
    /// By one byte.
    Simple {
        source: Option<Source>,
        names: Names,
        /// Whether the document tells the names of the letters.
        named: bool,
    },
    /// By two bytes, which give a number, which gives the letter.
    Wide {
        source: Option<Source>,
        numbers: Option<HashMap<u16, u16>>,
        letters: Option<Vec<u8>>,
    },
    /// Each letter is a small drawing.
    Drawn {
        matrix: Transform,
        drawings: HashMap<u8, i32>,
        resources: Option<Dict>,
        names: Names,
    },
}

/// A font of a PDF file.
pub(crate) struct FileFont {
    /// Its place among the fonts of the drawing.
    pub face: usize,
    kind: Kind,
    widths: HashMap<u16, f64>,
    /// The width of all others.
    usual: Option<f64>,
    texts: HashMap<u16, String>,
}

/// Gives the content of a file by its name.
pub(crate) type Reading<'h> = Box<dyn FnMut(&str) -> Option<Vec<u8>> + 'h>;

/// What the pages have in common: fonts, pictures, and where more of them comes from.
pub(crate) struct Store<'h> {
    pub fonts: Vec<Face>,
    pub pictures: Vec<Picture>,
    /// The pictures of PDF files by their place, each with the mask that it still needs.
    pub known: HashMap<String, Option<(usize, Option<Value>)>>,
    files: HashMap<String, Option<Rc<FileFont>>>,
    texts: Option<HashMap<String, String>>,
    read: Reading<'h>,
    /// The memory of all items so far, and the most.
    pub held: Held,
    most_held: usize,
}

impl<'h> Store<'h> {
    pub fn new(read: Reading<'h>, most_held: usize) -> Store<'h> {
        Store {
            fonts: Vec::new(),
            pictures: Vec::new(),
            known: HashMap::new(),
            files: HashMap::new(),
            texts: None,
            read,
            held: Held::default(),
            most_held,
        }
    }

    /// Whether the drawings may take nothing more.
    pub fn is_full(&self) -> bool {
        work::is_spent() || held::bytes() > self.most_held
    }

    /// The text that a name of a letter stands for.
    fn text(&mut self, name: &str) -> String {
        let texts = self.texts.get_or_insert_with(|| {
            let content = (self.read)("glyphtounicode.tex").unwrap_or_default();
            read_texts(&content)
        });
        let base = name.split('.').next().unwrap_or(name);
        let found = texts.get(name).or_else(|| texts.get(base)).cloned();
        found.or_else(|| own_text(base)).unwrap_or_default()
    }

    /// The font that a value in the resources names.
    pub fn font(&mut self, value: &Value, objects: &dyn Objects) -> Option<Rc<FileFont>> {
        let key = format!("{} {value:?}", objects.id());
        if let Some(font) = self.files.get(&key) {
            return font.clone();
        }
        let font = self.read_font(value, objects).map(Rc::new);
        self.files.insert(key, font.clone());
        font
    }

    fn read_font(&mut self, value: &Value, objects: &dyn Objects) -> Option<FileFont> {
        let value = objects.followed(value)?;
        let dict = value.dict()?;
        let kind = objects.entry(dict, "Subtype")?;
        let name = objects.entry(dict, "BaseFont");
        let name = name
            .as_ref()
            .and_then(Value::name)
            .unwrap_or("")
            .to_string();
        let mut font = FileFont {
            face: self.fonts.len(),
            kind: Kind::Simple {
                source: None,
                names: Vec::new(),
                named: false,
            },
            widths: HashMap::new(),
            usual: None,
            texts: HashMap::new(),
        };
        if let Some(data) = stream(dict, "ToUnicode", objects) {
            font.texts = read_list(&data, true)
                .into_iter()
                .map(|(code, text)| (code, text_of(&text)))
                .collect();
        }
        match kind.name()? {
            "Type0" => read_wide(&mut font, dict, objects)?,
            "Type3" => read_drawn(&mut font, dict, objects)?,
            _ => self.read_simple(&mut font, dict, &name, objects),
        }
        self.fonts.push(Face {
            name,
            ..Face::default()
        });
        Some(font)
    }

    fn read_simple(&mut self, font: &mut FileFont, dict: &Dict, name: &str, objects: &dyn Objects) {
        read_widths(font, dict, objects, 1.0);
        let about = objects.entry(dict, "FontDescriptor");
        let about = about.as_ref().and_then(Value::dict);
        let mut source = about.and_then(|d| source(d, objects));
        let flags = about.and_then(|d| objects.entry(d, "Flags")?.number());
        if source.is_none() {
            // One of the fonts that every reader has, or the one that looks most like it.
            let file = stand_in(name, flags.unwrap_or(0.0));
            source = (self.read)(file)
                .and_then(|c| Type1::read(&c))
                .map(Source::Type1);
        }
        let (names, named) = encoding(dict, source.as_ref(), flags, objects);
        font.kind = Kind::Simple {
            source,
            names,
            named,
        };
    }

    /// Puts a letter into its face, unless it is there.
    pub fn make_glyph(&mut self, font: &FileFont, code: u16) {
        let known = |f: &Face| f.glyphs.contains_key(&code);
        if self.fonts.get(font.face).is_none_or(known) {
            return;
        }
        let name = font.name(code);
        let text = match (font.texts.get(&code), name) {
            (Some(text), _) => text.clone(),
            (None, Some(name)) => self.text(name),
            (None, None) => String::new(),
        };
        let outline = font.outline(code, name, &text).unwrap_or_default();
        let glyph = Glyph {
            outline,
            text,
            width: font.width(code),
        };
        self.fonts[font.face].glyphs.insert(code, glyph);
    }
}

impl FileFont {
    /// Whether a code has two bytes.
    pub fn is_wide(&self) -> bool {
        matches!(self.kind, Kind::Wide { .. })
    }

    /// How its letters are put into the size 1, if they are drawings, with the drawing of a code.
    pub fn drawing(&self, code: u16) -> Option<(&Transform, Option<i32>, Option<&Dict>)> {
        let Kind::Drawn {
            matrix,
            drawings,
            resources,
            ..
        } = &self.kind
        else {
            return None;
        };
        let code = u8::try_from(code).ok();
        let drawing = code.and_then(|c| drawings.get(&c)).copied();
        Some((matrix, drawing, resources.as_ref()))
    }

    fn name(&self, code: u16) -> Option<&str> {
        match &self.kind {
            Kind::Simple { names, .. } | Kind::Drawn { names, .. } => {
                names.get(usize::from(code))?.as_deref()
            }
            Kind::Wide { .. } => None,
        }
    }

    /// The number that a code of two bytes stands for.
    fn number(&self, code: u16) -> Option<u16> {
        match &self.kind {
            Kind::Wide {
                numbers: Some(numbers),
                ..
            } => numbers.get(&code).copied(),
            _ => Some(code),
        }
    }

    /// The width of a letter with the size 1.
    pub fn width(&self, code: u16) -> f64 {
        let number = self.number(code).unwrap_or(0);
        if let Some(width) = self.widths.get(&number) {
            return *width;
        }
        let own = || match &self.kind {
            Kind::Simple {
                source: Some(Source::Type1(font)),
                ..
            } => font.width(self.name(code)?),
            _ => None,
        };
        // A font without a list of widths is one that every reader has.
        let own = if self.widths.is_empty() { own() } else { None };
        own.or(self.usual).unwrap_or(0.0)
    }

    fn outline(&self, code: u16, name: Option<&str>, text: &str) -> Option<Path> {
        match &self.kind {
            Kind::Drawn { .. } => None,
            Kind::Simple { source, named, .. } => {
                let byte = u8::try_from(code).ok()?;
                match source.as_ref()? {
                    Source::Type1(font) => font.outline(name?),
                    Source::Cff(font) => {
                        let letter = name.and_then(|n| font.by_name(n));
                        font.outline(letter.or_else(|| font.codes.get(&byte).copied())?)
                    }
                    Source::TrueType(font) => {
                        let sign = text.chars().next().filter(|_| text.chars().count() == 1);
                        let by_name = || {
                            let sign = sign.and_then(|s| font.by_sign(s));
                            sign.or_else(|| font.by_name(name?))
                        };
                        let letter = if *named {
                            by_name().or_else(|| font.by_code(byte))
                        } else {
                            font.by_code(byte).or_else(by_name)
                        };
                        font.outline(letter?)
                    }
                }
            }
            Kind::Wide {
                source, letters, ..
            } => {
                let number = self.number(code)?;
                let letter = match letters {
                    Some(list) => {
                        let at = 2 * usize::from(number);
                        let bytes = list.get(at..at + 2)?;
                        u16::from_be_bytes([bytes[0], bytes[1]])
                    }
                    None => number,
                };
                match source.as_ref()? {
                    Source::Cff(font) => font.outline(font.by_number(letter)?),
                    Source::TrueType(font) => font.outline(letter),
                    Source::Type1(_) => None,
                }
            }
        }
    }
}

fn stream(dict: &Dict, name: &str, objects: &dyn Objects) -> Option<Vec<u8>> {
    match dict.get(name)? {
        Value::Ref(n) => objects.data(*n),
        _ => None,
    }
}

/// The program of a font that lies in the file.
fn source(about: &Dict, objects: &dyn Objects) -> Option<Source> {
    if let Some(data) = stream(about, "FontFile", objects) {
        return Type1::read(&data).map(Source::Type1);
    }
    let data =
        stream(about, "FontFile2", objects).or_else(|| stream(about, "FontFile3", objects))?;
    // What the document calls a font and what it is are not always the same.
    if let Some(font) = TrueType::read(&data) {
        return Some(Source::TrueType(font));
    }
    if data.starts_with(b"%!") || data.first() == Some(&0x80) {
        return Type1::read(&data).map(Source::Type1);
    }
    Cff::read(&data).map(Source::Cff)
}

fn read_widths(font: &mut FileFont, dict: &Dict, objects: &dyn Objects, unit: f64) {
    let scale = if unit == 1.0 { 0.001 } else { unit };
    let first = objects.entry(dict, "FirstChar").and_then(|v| v.number());
    if let Some(Value::Array(list)) = objects.entry(dict, "Widths") {
        for (i, width) in (0_u16..256).zip(&list) {
            let width = objects.followed(width).and_then(|w| w.number());
            let code = f64::from(i) + first.unwrap_or(0.0);
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "it is compared first"
            )]
            if let Some(width) = width
                && (0.0..256.0).contains(&code)
            {
                font.widths.insert(code as u16, width * scale);
            }
        }
    }
    let about = objects.entry(dict, "FontDescriptor");
    let about = about.as_ref().and_then(Value::dict);
    let missing = about.and_then(|d| objects.entry(d, "MissingWidth")?.number());
    font.usual = missing.map(|w| w * scale);
}

/// The names of the letters, and whether the document itself tells them.
fn encoding(
    dict: &Dict,
    source: Option<&Source>,
    flags: Option<f64>,
    objects: &dyn Objects,
) -> (Names, bool) {
    let value = objects.entry(dict, "Encoding");
    let base = match &value {
        Some(Value::Name(name)) => known_encoding(name),
        Some(Value::Dict(d)) => {
            let base = objects.entry(d, "BaseEncoding");
            base.as_ref().and_then(Value::name).and_then(known_encoding)
        }
        _ => None,
    };
    let symbols = flags.is_some_and(|f| (f / 4.0).floor() % 2.0 == 1.0);
    let mut named = base.is_some() && !symbols;
    let mut names = base.unwrap_or_else(|| match source {
        Some(Source::Type1(font)) => font.encoding.clone(),
        // The codes of these fonts are known to the font itself.
        Some(Source::Cff(_)) => vec![None; 256],
        Some(Source::TrueType(_)) if symbols => vec![None; 256],
        _ => standard_encoding(),
    });
    let changes = value.as_ref().and_then(Value::dict);
    if let Some(Value::Array(list)) = changes.and_then(|d| objects.entry(d, "Differences")) {
        named |= !symbols;
        let mut code = 0_usize;
        for v in &list {
            match v {
                Value::Number(n) => {
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "a cast gives the nearest number"
                    )]
                    let n = *n as usize;
                    code = n;
                }
                Value::Name(name) => {
                    if let Some(place) = names.get_mut(code) {
                        *place = Some(name.clone());
                    }
                    code = code.saturating_add(1);
                }
                _ => {}
            }
        }
    }
    (names, named)
}

fn read_drawn(font: &mut FileFont, dict: &Dict, objects: &dyn Objects) -> Option<()> {
    let matrix = matrix(objects.entry(dict, "FontMatrix"));
    read_widths(font, dict, objects, matrix.0[0]);
    let (names, _) = encoding(dict, None, None, objects);
    let all = objects.entry(dict, "CharProcs")?;
    let all = all.dict()?;
    let mut drawings = HashMap::new();
    for (code, name) in (0_u8..=255).zip(&names) {
        if let Some(Value::Ref(n)) = name.as_ref().and_then(|n| all.get(n)) {
            drawings.insert(code, *n);
        }
    }
    let resources = objects.entry(dict, "Resources");
    font.kind = Kind::Drawn {
        matrix,
        drawings,
        resources: resources.as_ref().and_then(Value::dict).cloned(),
        names,
    };
    Some(())
}

fn read_wide(font: &mut FileFont, dict: &Dict, objects: &dyn Objects) -> Option<()> {
    let Value::Array(list) = objects.entry(dict, "DescendantFonts")? else {
        return None;
    };
    let below = objects.followed(list.first()?)?;
    let below = below.dict()?;
    let about = objects.entry(below, "FontDescriptor");
    let program = about.as_ref().and_then(Value::dict);
    let source = program.and_then(|d| source(d, objects));
    let usual = objects.entry(below, "DW").and_then(|v| v.number());
    font.usual = Some(usual.unwrap_or(1000.0) / 1000.0);
    if let Some(Value::Array(list)) = objects.entry(below, "W") {
        read_wide_widths(font, &list, objects);
    }
    let numbers = match dict.get("Encoding") {
        Some(Value::Ref(n)) if !matches!(objects.value(*n), Some(Value::Name(_))) => {
            let data = objects.data(*n)?;
            let list = read_list(&data, false).into_iter();
            Some(
                list.map(|(code, n)| (code, n.first().copied().unwrap_or(0)))
                    .collect(),
            )
        }
        // Lists that a reader must have by itself would fill megabytes: such letters stay away.
        Some(Value::Name(name)) if !name.starts_with("Identity") => Some(HashMap::new()),
        _ => None,
    };
    font.kind = Kind::Wide {
        source,
        numbers,
        letters: stream(below, "CIDToGIDMap", objects),
    };
    Some(())
}

/// Widths as `first [a b c]` or `first last width`.
fn read_wide_widths(font: &mut FileFont, list: &[Value], objects: &dyn Objects) {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a cast gives the nearest number"
    )]
    let code = |v: &Value| v.number().map(|n| n as u16);
    let mut at = 0;
    while let Some(first) = list.get(at).and_then(code) {
        match list.get(at + 1).and_then(|v| objects.followed(v)) {
            Some(Value::Array(widths)) => {
                for (c, w) in (first..=u16::MAX).zip(&widths) {
                    if let Some(w) = w.number() {
                        font.widths.insert(c, w / 1000.0);
                    }
                }
                at += 2;
            }
            Some(last) => {
                let width = list.get(at + 2).and_then(Value::number);
                if let (Some(last), Some(w)) = (code(&last), width) {
                    for c in first..=last {
                        font.widths.insert(c, w / 1000.0);
                    }
                }
                at += 3;
            }
            None => return,
        }
    }
}

/// The numbers of two bytes that a text in a list consists of.
fn pairs(bytes: &[u8]) -> Vec<u16> {
    if let [b] = bytes {
        return vec![u16::from(*b)];
    }
    let pairs = bytes.as_chunks::<2>().0.iter();
    pairs.map(|b| u16::from_be_bytes(*b)).collect()
}

fn text_of(codes: &[u16]) -> String {
    String::from_utf16_lossy(codes).replace('\0', "")
}

/// A list from codes to texts (`to_text`) or to numbers, in the language of `CMap` files.
fn read_list(data: &[u8], to_text: bool) -> HashMap<u16, Vec<u16>> {
    let mut reader = Reader::new(data, 0);
    let mut out = HashMap::new();
    let mut args: Vec<Value> = Vec::new();
    let (one, many) = if to_text {
        ("endbfchar", "endbfrange")
    } else {
        ("endcidchar", "endcidrange")
    };
    let code = |v: &Value| match v {
        Value::Text(t) => pairs(t).first().copied(),
        _ => None,
    };
    let target = |v: &Value| match v {
        Value::Text(t) => pairs(t),
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a cast gives the nearest number"
        )]
        Value::Number(n) => vec![*n as u16],
        _ => Vec::new(),
    };
    while let Some(value) = reader.next() {
        let Value::Word(word) = value else {
            args.push(value);
            if args.len() > MOST_ENTRIES {
                break;
            }
            continue;
        };
        if word == one {
            for pair in args.as_chunks::<2>().0 {
                if let Some(code) = code(&pair[0]) {
                    out.insert(code, target(&pair[1]));
                }
            }
        } else if word == many {
            for range in args.as_chunks::<3>().0 {
                let (Some(first), Some(last)) = (code(&range[0]), code(&range[1])) else {
                    continue;
                };
                if let Value::Array(list) = &range[2] {
                    for (c, v) in (first..=last).zip(list) {
                        out.insert(c, target(v));
                    }
                    continue;
                }
                let start = target(&range[2]);
                for c in first..=last {
                    let mut now = start.clone();
                    if let Some(end) = now.last_mut() {
                        *end = end.wrapping_add(c - first);
                    }
                    out.insert(c, now);
                }
            }
        }
        if out.len() > MOST_ENTRIES {
            break;
        }
        args.clear();
    }
    out
}

/// The free font that looks like one that is not in the file.
fn stand_in(name: &str, flags: f64) -> &'static str {
    let name = name.to_ascii_lowercase();
    let has = |parts: &[&str]| parts.iter().any(|p| name.contains(p));
    let flag = |bit: f64| (flags / bit).floor() % 2.0 == 1.0;
    if name.ends_with("symbol") {
        return "usyr.pfb";
    }
    if has(&["dingbats"]) {
        return "uzdr.pfb";
    }
    let bold = has(&["bold", "black", "heavy"]);
    let slanted = has(&["italic", "oblique"]) || flag(64.0);
    let pick = |files: [&'static str; 4]| files[usize::from(bold) + 2 * usize::from(slanted)];
    if has(&["courier", "mono", "consolas"]) || flag(1.0) {
        pick(["ucrr8a.pfb", "ucrb8a.pfb", "ucrro8a.pfb", "ucrbo8a.pfb"])
    } else if has(&["times", "roman", "serif"]) && !has(&["sans"]) || flag(2.0) {
        pick(["utmr8a.pfb", "utmb8a.pfb", "utmri8a.pfb", "utmbi8a.pfb"])
    } else {
        pick(["uhvr8a.pfb", "uhvb8a.pfb", "uhvro8a.pfb", "uhvbo8a.pfb"])
    }
}

/// The names of the encodings that PDF files know by name.
fn known_encoding(name: &str) -> Option<Names> {
    let upper = match name {
        "StandardEncoding" => return Some(standard_encoding()),
        "WinAnsiEncoding" => WINDOWS,
        "MacRomanEncoding" => MACINTOSH,
        _ => return None,
    };
    let mut out = standard_encoding();
    out[39] = Some("quotesingle".to_string());
    out[96] = Some("grave".to_string());
    for (place, name) in out[128..].iter_mut().zip(upper.split_ascii_whitespace()) {
        *place = (name != "-").then(|| name.to_string());
    }
    Some(out)
}

const WINDOWS: &str = "Euro - quotesinglbase florin quotedblbase ellipsis dagger daggerdbl \
circumflex perthousand Scaron guilsinglleft OE - Zcaron - - quoteleft quoteright quotedblleft \
quotedblright bullet endash emdash tilde trademark scaron guilsinglright oe - zcaron Ydieresis \
space exclamdown cent sterling currency yen brokenbar section dieresis copyright ordfeminine \
guillemotleft logicalnot hyphen registered macron degree plusminus twosuperior threesuperior acute \
mu paragraph periodcentered cedilla onesuperior ordmasculine guillemotright onequarter onehalf \
threequarters questiondown Agrave Aacute Acircumflex Atilde Adieresis Aring AE Ccedilla Egrave \
Eacute Ecircumflex Edieresis Igrave Iacute Icircumflex Idieresis Eth Ntilde Ograve Oacute \
Ocircumflex Otilde Odieresis multiply Oslash Ugrave Uacute Ucircumflex Udieresis Yacute Thorn \
germandbls agrave aacute acircumflex atilde adieresis aring ae ccedilla egrave eacute ecircumflex \
edieresis igrave iacute icircumflex idieresis eth ntilde ograve oacute ocircumflex otilde \
odieresis divide oslash ugrave uacute ucircumflex udieresis yacute thorn ydieresis";

const MACINTOSH: &str = "Adieresis Aring Ccedilla Eacute Ntilde Odieresis Udieresis aacute agrave \
acircumflex adieresis atilde aring ccedilla eacute egrave ecircumflex edieresis iacute igrave \
icircumflex idieresis ntilde oacute ograve ocircumflex odieresis otilde uacute ugrave ucircumflex \
udieresis dagger degree cent sterling section bullet paragraph germandbls registered copyright \
trademark acute dieresis notequal AE Oslash infinity plusminus lessequal greaterequal yen mu \
partialdiff summation product pi integral ordfeminine ordmasculine Omega ae oslash questiondown \
exclamdown logicalnot radical florin approxequal Delta guillemotleft guillemotright ellipsis space \
Agrave Atilde Otilde OE oe endash emdash quotedblleft quotedblright quoteleft quoteright divide \
lozenge ydieresis Ydieresis fraction currency guilsinglleft guilsinglright fi fl daggerdbl \
periodcentered quotesinglbase quotedblbase perthousand Acircumflex Ecircumflex Aacute Edieresis \
Egrave Iacute Icircumflex Idieresis Igrave Oacute Ocircumflex apple Ograve Uacute Ucircumflex \
Ugrave dotlessi circumflex tilde macron breve dotaccent ring cedilla hungarumlaut ogonek caron";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_encodings_have_all_codes() {
        for list in [WINDOWS, MACINTOSH] {
            assert_eq!(list.split_ascii_whitespace().count(), 128);
        }
        let names = known_encoding("WinAnsiEncoding").unwrap();
        assert_eq!(names[0xE4].as_deref(), Some("adieresis"));
        let names = known_encoding("MacRomanEncoding").unwrap();
        assert_eq!(names[0xDE].as_deref(), Some("fi"));
    }

    #[test]
    fn lists_of_texts_are_read() {
        let list = b"2 beginbfchar <01> <0041> <0002> <00660069> endbfchar \
            2 beginbfrange <10> <12> <0061> <20> <21> [<0030> <D835DC00>] endbfrange";
        let list = read_list(list, true);
        let text = |c: u16| text_of(&list[&c]);
        assert_eq!((text(1), text(2)), ("A".into(), "fi".into()));
        assert_eq!((text(0x12), text(0x21)), ("c".into(), "\u{1D400}".into()));
    }
}
