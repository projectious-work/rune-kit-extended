//! Fonts as TeX knows them: the sizes of the signs and which of them join, from a TFM file.

use crate::arith::{Glue, Scaled};
use crate::token::Cs;

/// What follows a sign in the program of ligatures and kerns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Join {
    Kern(Scaled),
    /// The kind of ligature (0 to 11) and the sign that is put in.
    Ligature(u8, u8),
}

/// The size of a sign.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Extent {
    pub width: Scaled,
    pub height: Scaled,
    pub depth: Scaled,
    pub italic: Scaled,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Sign {
    pub extent: Extent,
    pub exists: bool,
    pub tag: u8,
    pub rest: u8,
}

/// The places of the numbers in `codes`.
pub(crate) const LEFT: usize = 0;
pub(crate) const RIGHT: usize = 1;
pub(crate) const EXPANSION: usize = 2;
const TAG: usize = 3;
/// What is added to the space after a letter: width, stretch and shrink.
pub(crate) const SPACE: [usize; 3] = [4, 5, 6];
/// The kerns before and after a letter.
pub(crate) const BEFORE: usize = 7;
pub(crate) const AFTER: usize = 8;

#[derive(Clone)]
pub(crate) struct Font {
    /// The control sequence that was made for it.
    pub cs: Cs,
    pub name: String,
    /// The name of its file.
    pub file: String,
    pub size: Scaled,
    pub design: Scaled,
    pub first: u32,
    pub signs: Vec<Sign>,
    pub joins: Vec<[u8; 4]>,
    pub kerns: Vec<Scaled>,
    pub params: Vec<Scaled>,
    /// The parts of the signs that grow.
    pub recipes: Vec<[u8; 4]>,
    pub hyphen: i32,
    pub skew: i32,
    /// The sign that stands for the edge of a word, and where its program begins.
    pub edge: Option<u8>,
    pub edge_start: Option<usize>,
    /// The numbers of pdfTeX for each sign; nothing as long as all are the usual ones.
    pub codes: [Option<Box<[i32; 256]>>; 9],
    /// Whether pdfTeX made it from another one, so that it is a font of its own.
    pub made: bool,
    /// How far it may be made wider and narrower.
    pub expansion: Option<Expansion>,
    /// How much space `\letterspacefont` put around each sign.
    pub spaced: Scaled,
    /// How much wider it is than the font it comes from, in thousandths.
    pub wider: i32,
}

/// The bounds of `\pdffontexpand`, in thousandths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Expansion {
    pub stretch: i32,
    pub shrink: i32,
    pub step: i32,
    pub auto: bool,
}

/// Reads numbers of two and four bytes, never beyond the end.
struct Words<'a>(&'a [u8]);

impl Words<'_> {
    fn half(&self, at: usize) -> Option<usize> {
        let b = self.0.get(at..at + 2)?;
        Some(usize::from(b[0]) << 8 | usize::from(b[1]))
    }

    fn word(&self, at: usize) -> Option<[u8; 4]> {
        self.0.get(at..at + 4)?.try_into().ok()
    }
}

/// A factor of the file times the size of the font, rounded as TeX does it.
fn scale(word: [u8; 4], size: Scaled) -> Option<Scaled> {
    let mut z = i64::from(size);
    let mut alpha = 16_i64;
    while z >= 0o40_000_000 {
        z /= 2;
        alpha += alpha;
    }
    let beta = 256 / alpha;
    let alpha = alpha * z;
    let [a, b, c, d] = word.map(i64::from);
    let sw = (((d * z / 256) + c * z) / 256 + b * z) / beta;
    i32::try_from(match a {
        0 => sw,
        255 => sw - alpha,
        _ => return None,
    })
    .ok()
}

impl Font {
    /// The font without signs, which is there before any other.
    pub fn null(cs: Cs) -> Font {
        Font {
            cs,
            name: "nullfont".to_string(),
            file: String::new(),
            size: 0,
            design: 0,
            first: 1,
            signs: Vec::new(),
            joins: Vec::new(),
            kerns: Vec::new(),
            params: vec![0; 7],
            hyphen: 45,
            skew: -1,
            edge: None,
            edge_start: None,
            recipes: Vec::new(),
            codes: Default::default(),
            made: false,
            expansion: None,
            wider: 0,
            spaced: 0,
        }
    }

    /// Reads a TFM file. `wanted` is the size in points, or the factor of the design size in
    /// thousandths if it is negative. Nothing if the file is broken.
    pub fn read(content: &[u8], cs: Cs, name: &str, wanted: i32) -> Option<Font> {
        let words = Words(content);
        let mut counts = [0; 12];
        for (i, c) in counts.iter_mut().enumerate() {
            *c = words.half(2 * i)?;
        }
        let [lf, lh, bc, ec, nw, nh, nd, ni, nl, nk, ne, np] = counts;
        let signs = (ec + 1).checked_sub(bc)?;
        if ec > 255 || lh < 2 || lf != 6 + lh + signs + nw + nh + nd + ni + nl + nk + ne + np {
            return None;
        }
        let design = i32::from_be_bytes(words.word(28)?) / 16;
        let size = if wanted >= 0 {
            wanted
        } else {
            crate::arith::xn_over_d(design, -wanted, 1000)?.0
        };
        let mut at = 24 + 4 * lh;
        let mut take = |n: usize| {
            let start = at;
            at += 4 * n;
            start
        };
        let info = take(signs);
        let table = |start: usize, n: usize| {
            (0..n)
                .map(|i| scale(words.word(start + 4 * i)?, size))
                .collect::<Option<Vec<_>>>()
        };
        let widths = table(take(nw), nw)?;
        let heights = table(take(nh), nh)?;
        let depths = table(take(nd), nd)?;
        let italics = table(take(ni), ni)?;
        let start = take(nl);
        let joins = (0..nl)
            .map(|i| words.word(start + 4 * i))
            .collect::<Option<Vec<_>>>()?;
        let kerns = table(take(nk), nk)?;
        let start = take(ne);
        let recipes = (0..ne)
            .map(|i| words.word(start + 4 * i))
            .collect::<Option<Vec<_>>>()?;
        let start = take(np);
        let mut params = Vec::new();
        for i in 0..np {
            let word = words.word(start + 4 * i)?;
            // The slant is a pure number and does not grow with the size.
            params.push(if i == 0 {
                i32::from_be_bytes(word) / 16
            } else {
                scale(word, size)?
            });
        }
        params.resize(np.max(7), 0);
        let mut list = Vec::new();
        for i in 0..signs {
            let [w, hd, it, rest] = words.word(info + 4 * i)?;
            list.push(Sign {
                extent: Extent {
                    width: *widths.get(usize::from(w))?,
                    height: *heights.get(usize::from(hd >> 4))?,
                    depth: *depths.get(usize::from(hd & 15))?,
                    italic: *italics.get(usize::from(it >> 2))?,
                },
                exists: w != 0,
                tag: it & 3,
                rest,
            });
        }
        let edge = joins.first().filter(|j| j[0] == 255).map(|j| j[1]);
        let edge_start = joins
            .last()
            .filter(|j| j[0] == 255)
            .map(|j| usize::from(j[2]) << 8 | usize::from(j[3]));
        let font = Font {
            cs,
            name: name.to_string(),
            file: name.to_string(),
            size,
            design,
            first: u32::try_from(bc).ok()?,
            signs: list,
            joins,
            kerns,
            params,
            hyphen: 45,
            skew: -1,
            edge,
            edge_start,
            recipes,
            codes: Default::default(),
            made: false,
            expansion: None,
            wider: 0,
            spaced: 0,
        };
        font.is_sound().then_some(font)
    }

    fn sign(&self, c: char) -> Option<&Sign> {
        let index = u32::from(c).checked_sub(self.first)?;
        self.signs.get(index as usize).filter(|s| s.exists)
    }

    /// The name with its size, if it is not the usual one.
    pub fn full_name(&self) -> String {
        if self.size == self.design {
            return self.name.clone();
        }
        format!(
            "{} at {}pt",
            self.name,
            crate::arith::scaled_text(self.size)
        )
    }

    pub fn extent(&self, c: char) -> Option<Extent> {
        Some(self.sign(c)?.extent)
    }

    /// The kind of a sign for formulas (1 joins, 2 has a larger one, 3 is built) and its value.
    pub fn tag(&self, c: char) -> (u8, u8) {
        self.sign(c).map_or((0, 0), |s| (s.tag, s.rest))
    }

    pub fn has_edge_program(&self) -> bool {
        self.edge_start.is_some()
    }

    /// The parts of a sign that grows: top, middle, bottom and what repeats.
    pub fn recipe(&self, c: char) -> Option<[u8; 4]> {
        let (tag, rest) = self.tag(c);
        let recipe = self.recipes.get(usize::from(rest));
        recipe.filter(|_| tag == 3).copied()
    }

    /// Whether the lists of larger signs end, and all the signs they name are there.
    pub fn is_sound(&self) -> bool {
        let is_there = |c: u8| self.sign(char::from(c)).is_some();
        let good = |s: &Sign| match s.tag {
            2 => is_there(s.rest),
            3 => self
                .recipes
                .get(usize::from(s.rest))
                .is_some_and(|r| is_there(r[3]) && r[..3].iter().all(|c| *c == 0 || is_there(*c))),
            _ => true,
        };
        if !self.signs.iter().filter(|s| s.exists).all(good) {
            return false;
        }
        (0..=255_u8).all(|first| {
            let mut c = first;
            for _ in 0..=self.signs.len() {
                match self.tag(char::from(c)) {
                    (2, next) => c = next,
                    _ => return true,
                }
            }
            false
        })
    }

    /// A number that pdfTeX keeps for a sign: how far it goes into the margin, and the like.
    pub fn code(&self, kind: usize, c: char) -> i32 {
        if kind == TAG {
            return match self.tag(c).0 {
                0 => 0,
                n => 1 << (n - 1),
            };
        }
        let usual = if kind == EXPANSION { 1000 } else { 0 };
        let codes = self.codes.get(kind).and_then(Option::as_ref);
        codes.map_or(usual, |l| {
            l.get(u32::from(c) as usize).copied().unwrap_or(usual)
        })
    }

    /// A code of a sign as a part of the width of an em.
    pub fn code_size(&self, kind: usize, c: char) -> Scaled {
        let code = i64::from(self.code(kind, c));
        crate::microtype::thousandths(code * i64::from(self.param(6)))
    }

    pub fn set_code(&mut self, kind: usize, c: char, value: i32) {
        if kind == TAG {
            // The bits that are not given are taken away.
            let index = u32::from(c).checked_sub(self.first);
            if let Some(s) = index.and_then(|i| self.signs.get_mut(i as usize))
                && s.tag > 0
                && value & (1 << (s.tag - 1)) != 0
            {
                s.tag = 0;
            }
            return;
        }
        let usual = if kind == EXPANSION { 1000 } else { 0 };
        if let Some(codes) = self.codes.get_mut(kind) {
            let codes = codes.get_or_insert_with(|| Box::new([usual; 256]));
            if let Some(place) = codes.get_mut(u32::from(c) as usize) {
                *place = value.clamp(-1000, 1000);
            }
        }
    }

    /// Makes the signs wider by some thousandths.
    pub fn widen(&mut self, by: i32) {
        for s in &mut self.signs {
            let w = i64::from(s.extent.width) * i64::from(1000 + by);
            let w = (w + 500 * w.signum()) / 1000;
            s.extent.width = i32::try_from(w).unwrap_or(s.extent.width);
        }
        self.wider = by;
        self.made = true;
        self.expansion = None;
        self.name = format!("{}{by:+}", self.name);
    }

    /// Takes away all ligatures and kerns.
    pub fn drop_ligatures(&mut self) {
        for s in self.signs.iter_mut().filter(|s| s.tag == 1) {
            s.tag = 0;
        }
        self.edge_start = None;
    }

    /// Puts space around each sign, in thousandths of the size.
    pub fn letter_space(&mut self, amount: i32) {
        let quad = i64::from(self.param(6));
        let more = crate::microtype::thousandths(quad * i64::from(amount));
        for s in &mut self.signs {
            s.extent.width = s.extent.width.wrapping_add(more);
        }
        self.spaced = more;
        self.name = format!("{}{amount:+}ls", self.name);
    }

    /// What happens between two signs. No left sign is the edge of the word.
    pub fn join(&self, left: Option<char>, right: char) -> Option<Join> {
        let right = u8::try_from(u32::from(right)).ok()?;
        let mut at = match left {
            None => self.edge_start?,
            Some(c) => {
                let (tag, rest) = self.tag(c);
                let start = usize::from(rest);
                let step = self.joins.get(start).filter(|_| tag == 1)?;
                if step[0] > 128 {
                    usize::from(step[2]) << 8 | usize::from(step[3])
                } else {
                    start
                }
            }
        };
        // The program goes forward only, so that it always ends.
        loop {
            let [skip, next, op, rest] = *self.joins.get(at)?;
            if next == right && skip <= 128 {
                return Some(if op >= 128 {
                    let index = (usize::from(op) - 128) << 8 | usize::from(rest);
                    Join::Kern(*self.kerns.get(index)?)
                } else {
                    Join::Ligature(op, rest)
                });
            }
            if skip >= 128 {
                return None;
            }
            at += usize::from(skip) + 1;
        }
    }

    pub fn param(&self, number: usize) -> Scaled {
        number
            .checked_sub(1)
            .and_then(|i| self.params.get(i))
            .copied()
            .unwrap_or(0)
    }

    /// The space between words.
    pub fn space(&self) -> Glue {
        Glue {
            width: self.param(2),
            stretch: self.param(3),
            shrink: self.param(4),
            ..Glue::default()
        }
    }
}
