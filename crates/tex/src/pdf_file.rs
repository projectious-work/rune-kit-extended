//! Reads the values that PDF files consist of, and as much of a file as its pages need.

use crate::arith::UNITY;
use std::cell::OnceCell;
use std::collections::HashMap;

/// How deep values may lie in each other.
const NESTED: usize = 60;
const MOST_PAGES: usize = 100_000;

/// A value of a PDF file, or a command of a drawing.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Value {
    Number(f64),
    Name(String),
    Text(Vec<u8>),
    Array(Vec<Value>),
    Dict(Dict),
    /// `3 0 R`
    Ref(i32),
    Word(String),
}

/// A dictionary; a name that stands twice counts the first time.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Dict(pub Vec<(String, Value)>);

impl Dict {
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.0.iter().find(|(n, _)| n == name).map(|(_, v)| v)
    }
}

impl Value {
    pub fn number(&self) -> Option<f64> {
        match self {
            Value::Number(n) => Some(*n),
            _ => None,
        }
    }

    pub fn numbers(&self) -> Option<Vec<f64>> {
        match self {
            Value::Array(list) => list.iter().map(Value::number).collect(),
            _ => None,
        }
    }

    pub fn name(&self) -> Option<&str> {
        match self {
            Value::Name(n) => Some(n),
            _ => None,
        }
    }

    pub fn dict(&self) -> Option<&Dict> {
        match self {
            Value::Dict(d) => Some(d),
            _ => None,
        }
    }
}

/// Reads values one after the other.
pub(crate) struct Reader<'a> {
    content: &'a [u8],
    pub at: usize,
}

fn is_space(b: u8) -> bool {
    matches!(b, 0 | 9 | 10 | 12 | 13 | 32)
}

fn is_mark(b: u8) -> bool {
    matches!(
        b,
        b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%'
    )
}

impl<'a> Reader<'a> {
    pub fn new(content: &'a [u8], at: usize) -> Reader<'a> {
        Reader { content, at }
    }

    fn peek(&self) -> Option<u8> {
        self.content.get(self.at).copied()
    }

    fn skip_spaces(&mut self) {
        while let Some(b) = self.peek() {
            if b == b'%' {
                while self.peek().is_some_and(|b| b != b'\n' && b != b'\r') {
                    self.at += 1;
                }
            } else if is_space(b) {
                self.at += 1;
            } else {
                break;
            }
        }
    }

    fn word(&mut self) -> &'a [u8] {
        let from = self.at;
        while self.peek().is_some_and(|b| !is_space(b) && !is_mark(b)) {
            self.at += 1;
        }
        &self.content[from..self.at]
    }

    pub fn next(&mut self) -> Option<Value> {
        self.value(0)
    }

    fn value(&mut self, deep: usize) -> Option<Value> {
        if deep > NESTED {
            return None;
        }
        self.skip_spaces();
        match self.peek()? {
            b'/' => {
                self.at += 1;
                Some(Value::Name(name(self.word())))
            }
            b'(' => Some(Value::Text(self.string())),
            b'<' if self.content.get(self.at + 1) == Some(&b'<') => {
                self.at += 2;
                Some(Value::Dict(self.dict(deep, b'>')))
            }
            b'<' => {
                self.at += 1;
                let from = self.at;
                while self.peek().is_some_and(|b| b != b'>') {
                    self.at += 1;
                }
                let text = String::from_utf8_lossy(&self.content[from..self.at]);
                self.at += 1;
                Some(Value::Text(crate::pdf::bytes_of(&crate::pdf::from_hex(
                    &text,
                ))))
            }
            b'[' => {
                self.at += 1;
                let mut list = Vec::new();
                loop {
                    self.skip_spaces();
                    match self.peek() {
                        None => break,
                        Some(b']') => {
                            self.at += 1;
                            break;
                        }
                        Some(_) => list.push(self.value(deep + 1)?),
                    }
                }
                Some(Value::Array(list))
            }
            b if is_mark(b) => {
                self.at += 1;
                Some(Value::Word(char::from(b).to_string()))
            }
            _ => Some(self.number_or_word()),
        }
    }

    fn number_or_word(&mut self) -> Value {
        let text = String::from_utf8_lossy(self.word()).into_owned();
        let Some(number) = number(&text) else {
            return Value::Word(text);
        };
        // `3 0 R` stands for another object.
        let after = self.at;
        if let Ok(n) = text.parse() {
            self.skip_spaces();
            if !self.word().is_empty() && self.content[self.at - 1].is_ascii_digit() {
                self.skip_spaces();
                if self.word() == b"R" {
                    return Value::Ref(n);
                }
            }
        }
        self.at = after;
        Value::Number(number)
    }

    /// Goes on after the next `what`, or to the end.
    pub fn skip_past(&mut self, what: &[u8]) {
        let found = find(self.content, what, self.at);
        self.at = found.map_or(self.content.len(), |at| at + what.len());
    }

    /// The names and values up to the end of the text or to `>>`.
    pub fn dict(&mut self, deep: usize, end: u8) -> Dict {
        let mut list = Vec::new();
        loop {
            self.skip_spaces();
            match self.peek() {
                None => break,
                Some(b) if b == end => {
                    self.at = (self.at + 2).min(self.content.len());
                    break;
                }
                Some(b'/') => {
                    self.at += 1;
                    let name = name(self.word());
                    let Some(value) = self.value(deep + 1) else {
                        break;
                    };
                    list.push((name, value));
                }
                // Something out of place.
                Some(_) => {
                    if self.value(deep + 1).is_none() {
                        break;
                    }
                }
            }
        }
        Dict(list)
    }

    fn string(&mut self) -> Vec<u8> {
        let mut out = Vec::new();
        let mut open = 0;
        while let Some(b) = self.peek() {
            self.at += 1;
            match b {
                b'(' => {
                    open += 1;
                    if open > 1 {
                        out.push(b);
                    }
                }
                b')' => {
                    open -= 1;
                    if open == 0 {
                        break;
                    }
                    out.push(b);
                }
                b'\\' => self.marked(&mut out),
                _ => out.push(b),
            }
        }
        out
    }

    /// What follows a backslash in a string.
    fn marked(&mut self, out: &mut Vec<u8>) {
        let Some(b) = self.peek() else {
            return;
        };
        self.at += 1;
        match b {
            b'n' => out.push(b'\n'),
            b'r' => out.push(b'\r'),
            b't' => out.push(b'\t'),
            b'b' => out.push(8),
            b'f' => out.push(12),
            b'\n' | b'\r' => {}
            b'0'..=b'7' => {
                let mut n = u32::from(b - b'0');
                for _ in 0..2 {
                    match self.peek() {
                        Some(d @ b'0'..=b'7') => {
                            n = 8 * n + u32::from(d - b'0');
                            self.at += 1;
                        }
                        _ => break,
                    }
                }
                out.extend(u8::try_from(n & 255));
            }
            _ => out.push(b),
        }
    }
}

/// A name with its `#20` resolved.
fn name(word: &[u8]) -> String {
    let mut out = String::new();
    let mut at = 0;
    while let Some(b) = word.get(at) {
        let code = word.get(at + 1..at + 3).filter(|_| *b == b'#');
        let code = code.and_then(|c| std::str::from_utf8(c).ok());
        match code.and_then(|c| u8::from_str_radix(c, 16).ok()) {
            Some(c) => {
                out.push(char::from(c));
                at += 3;
            }
            None => {
                out.push(char::from(*b));
                at += 1;
            }
        }
    }
    out
}

fn number(text: &str) -> Option<f64> {
    let first = text.as_bytes().first()?;
    if !matches!(first, b'0'..=b'9' | b'+' | b'-' | b'.') {
        return None;
    }
    text.parse().ok().filter(|n: &f64| n.is_finite())
}

/// The names and values of a text without `<<` and `>>`, as `\pdfpageresources` holds them.
pub(crate) fn read_dict(text: &str) -> Dict {
    Reader::new(text.as_bytes(), 0).dict(0, 0)
}

/// A PDF file with the places of its objects.
pub(crate) struct PdfFile<'a> {
    content: &'a [u8],
    places: HashMap<i32, usize>,
    pages: OnceCell<Vec<Dict>>,
    /// What stood in streams of objects.
    packed: HashMap<i32, Value>,
    root: Option<Value>,
}

/// The most bytes that a stream may have when it is unpacked.
const MOST_UNPACKED: usize = 64 * 1024 * 1024;

fn find(content: &[u8], what: &[u8], from: usize) -> Option<usize> {
    let rest = content.get(from..)?;
    rest.windows(what.len())
        .position(|w| w == what)
        .map(|at| at + from)
}

impl<'a> PdfFile<'a> {
    /// Looks for all objects, so that the table of a damaged file does not matter.
    pub fn read(content: &'a [u8]) -> PdfFile<'a> {
        let mut file = PdfFile {
            content,
            places: HashMap::new(),
            pages: OnceCell::new(),
            packed: HashMap::new(),
            root: None,
        };
        let mut at = 0;
        while let Some(found) = find(content, b" obj", at) {
            at = found + 4;
            if let Some(n) = number_before(content, found) {
                file.places.insert(n, at);
            }
        }
        let mut at = 0;
        while let Some(found) = find(content, b"trailer", at) {
            at = found + 7;
            if let Some(Value::Dict(d)) = Reader::new(content, at).next() {
                file.root = d.get("Root").cloned().or(file.root.take());
            }
        }
        let mut places: Vec<(usize, i32)> = file.places.iter().map(|(n, p)| (*p, *n)).collect();
        places.sort_unstable();
        for (_, n) in places {
            let Some(Value::Dict(d)) = file.object(n) else {
                continue;
            };
            match d.get("Type").and_then(Value::name) {
                Some("ObjStm") => file.unpack(n, &d),
                Some("XRef") => file.root = d.get("Root").cloned().or(file.root.take()),
                _ => {}
            }
        }
        file
    }

    fn unpack(&mut self, n: i32, dict: &Dict) {
        let whole = |name: &str| {
            let value = dict.get(name).and_then(Value::number)?;
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "it is compared first"
            )]
            (0.0..1e9).contains(&value).then_some(value as usize)
        };
        let (Some(count), Some(first), Some(data)) = (whole("N"), whole("First"), self.stream(n))
        else {
            return;
        };
        let mut head = Reader::new(&data, 0);
        for _ in 0..count {
            let (Some(Value::Number(n)), Some(Value::Number(at))) = (head.next(), head.next())
            else {
                return;
            };
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "casts of numbers that are too large give the largest one"
            )]
            let (n, at) = (n as i32, at as usize);
            if let Some(value) = Reader::new(&data, first.saturating_add(at)).next() {
                self.packed.insert(n, value);
            }
        }
    }

    pub fn object(&self, n: i32) -> Option<Value> {
        if let Some(place) = self.places.get(&n) {
            return Reader::new(self.content, *place).next();
        }
        self.packed.get(&n).cloned()
    }

    /// A value, or the object that it names.
    pub fn resolve(&self, value: &Value) -> Option<Value> {
        let mut value = value.clone();
        for _ in 0..20 {
            match value {
                Value::Ref(n) => value = self.object(n)?,
                _ => return Some(value),
            }
        }
        None
    }

    pub fn entry(&self, dict: &Dict, name: &str) -> Option<Value> {
        self.resolve(dict.get(name)?)
    }

    /// The unpacked data of a stream.
    pub fn stream(&self, n: i32) -> Option<Vec<u8>> {
        let place = *self.places.get(&n)?;
        let mut reader = Reader::new(self.content, place);
        let Some(Value::Dict(dict)) = reader.next() else {
            return None;
        };
        let mut from = find(self.content, b"stream", reader.at)? + 6;
        if self.content.get(from) == Some(&b'\r') {
            from += 1;
        }
        if self.content.get(from) == Some(&b'\n') {
            from += 1;
        }
        let length = self.entry(&dict, "Length").and_then(|l| l.number());
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "casts of numbers that are too large give the largest one"
        )]
        let end = length.map(|l| from.saturating_add(l as usize));
        let end = end
            .filter(|e| *e <= self.content.len())
            .or_else(|| find(self.content, b"endstream", from))?;
        let data = self.content.get(from..end)?;
        let filter = match self.entry(&dict, "Filter") {
            None => return Some(data.to_vec()),
            Some(Value::Array(list)) => match list.len() {
                0 => return Some(data.to_vec()),
                1 => list.into_iter().next()?,
                _ => return None,
            },
            Some(f) => f,
        };
        if filter.name() != Some("FlateDecode") {
            return None;
        }
        let data = crate::inflate::inflate(data, MOST_UNPACKED);
        let parms = self.entry(&dict, "DecodeParms");
        let parms = parms.as_ref().and_then(Value::dict);
        let has_lines = parms
            .and_then(|p| p.get("Predictor"))
            .and_then(Value::number)
            .is_some_and(|p| p > 1.0);
        // Only tables of places use this, and they are not needed.
        if has_lines { None } else { Some(data) }
    }

    /// The pages. What a page takes from the pages above it is put into it.
    pub fn pages(&self) -> &[Dict] {
        self.pages.get_or_init(|| {
            let mut all = Vec::new();
            let root = self.root.as_ref().and_then(|r| self.resolve(r));
            let root = root.as_ref().and_then(Value::dict);
            let pages = root.and_then(|r| self.entry(r, "Pages"));
            if let Some(pages) = pages.as_ref().and_then(Value::dict) {
                self.search(pages, &Dict::default(), 0, &mut |page| {
                    all.push(page);
                    all.len() < MOST_PAGES
                });
            }
            all
        })
    }

    /// The page with its number from 1, or the first one.
    pub fn page(&self, number: i32) -> Option<&Dict> {
        let pages = self.pages();
        let index = usize::try_from(number).ok().and_then(|n| n.checked_sub(1));
        index.and_then(|i| pages.get(i)).or(pages.first())
    }

    fn search(
        &self,
        node: &Dict,
        above: &Dict,
        deep: usize,
        each: &mut dyn FnMut(Dict) -> bool,
    ) -> bool {
        let mut own = node.clone();
        for name in ["Resources", "MediaBox", "CropBox", "Rotate"] {
            if own.get(name).is_none()
                && let Some(value) = above.get(name)
            {
                own.0.push((name.to_string(), value.clone()));
            }
        }
        let Some(Value::Array(kids)) = self.entry(node, "Kids") else {
            return each(own);
        };
        for kid in kids {
            if deep < NESTED
                && let Some(Value::Dict(kid)) = self.resolve(&kid)
                && !self.search(&kid, &own, deep + 1, each)
            {
                return false;
            }
        }
        true
    }
}

/// The number in front of ` 0 obj`.
fn number_before(content: &[u8], at: usize) -> Option<i32> {
    let from = at.saturating_sub(20);
    let text = content.get(from..at)?;
    let mut words = text.rsplit(|b| is_space(*b)).filter(|w| !w.is_empty());
    let version = words.next()?;
    version.iter().all(u8::is_ascii_digit).then_some(())?;
    let word = words.next()?;
    // `endobj12 0 obj` has no space.
    let digits = word.iter().rev().take_while(|b| b.is_ascii_digit()).count();
    std::str::from_utf8(&word[word.len() - digits..])
        .ok()?
        .parse()
        .ok()
}

/// The corners of the page that is shown.
pub(crate) fn page_box(file: &PdfFile, page: &Dict) -> Option<[f64; 4]> {
    let corners = file
        .entry(page, "CropBox")
        .or_else(|| file.entry(page, "MediaBox"))?
        .numbers()?;
    let [a, b, c, d] = corners[..] else {
        return None;
    };
    Some([a.min(c), b.min(d), a.max(c), b.max(d)])
}

/// How large each page is.
pub(crate) fn page_sizes(content: &[u8]) -> Vec<Option<(i32, i32)>> {
    let file = PdfFile::read(content);
    let all = file.pages().iter();
    all.map(|page| page_size(&file, page)).collect()
}

fn page_size(file: &PdfFile, page: &Dict) -> Option<(i32, i32)> {
    let corners = page_box(file, page)?;
    let points = |size: f64| {
        // pdfTeX keeps sizes as numbers of 32 bits at this place.
        #[expect(clippy::cast_possible_truncation, reason = "this is how pdfTeX rounds")]
        let size = f64::from(size as f32) * 72.27 / 72.0 * f64::from(UNITY);
        #[expect(clippy::cast_possible_truncation, reason = "it is compared first")]
        (size < f64::from(crate::arith::MAX_DIMEN)).then_some(size.round() as i32)
    };
    let width = points(corners[2] - corners[0])?;
    let height = points(corners[3] - corners[1])?;
    Some((width, height))
}
