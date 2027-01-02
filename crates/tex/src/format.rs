//! Keeps the state after `\dump`, so that LaTeX does not have to be read anew for every document.
//! What is read back is checked, because a stored file can be damaged.

use crate::arith::Glue;
use crate::engine::{Machine, Values};
use crate::font::{Expansion, Extent, Font, Sign as FontSign};
use crate::held::Held;
use crate::host::{Run, Stop};
use crate::hyphen::Hyphens;
use crate::list::Language;
use crate::meaning::{Kind, Macro, Meaning};
use crate::node::{
    BoxNode, Discretionary, GlueKind, KernKind, Ligature, Node, Rule, Sign, Whatsit,
};
use crate::pdf::{ColorStack, ColorStep, Literal, PdfNode};
use crate::prim::PRIMS;
use crate::table::Table;
use crate::token::{Cs, Name, Names, Token, Tokens};
use std::collections::HashMap;
use std::hash::Hash;
use std::rc::Rc;

/// What a stored state begins with. The last byte counts changes of the layout.
const HEAD: &[u8] = b"rune-kit-extended-tex\x01";
/// How deep boxes in a stored state may lie in each other.
const NESTED: u32 = 200;

/// Writes values one after the other.
#[derive(Default)]
struct Writer {
    out: Vec<u8>,
    /// Lists and macros that were written, by their place in memory.
    lists: HashMap<*const Token, usize>,
    macros: HashMap<*const Macro, usize>,
    numbers: HashMap<crate::prim::Prim, usize>,
    /// What cannot be stored.
    fault: Option<&'static str>,
}

/// Reads them back; every step can fail.
struct Reader<'a> {
    content: &'a [u8],
    at: usize,
    lists: Vec<Tokens>,
    macros: Vec<Rc<Macro>>,
    /// How many control sequences there are.
    names: u32,
    deep: u32,
}

trait Store: Sized {
    fn put(&self, w: &mut Writer);
    fn take(r: &mut Reader) -> Option<Self>;
}

impl Reader<'_> {
    fn number(&mut self) -> Option<u64> {
        let mut out = 0;
        for shift in (0..64).step_by(7) {
            let b = *self.content.get(self.at)?;
            self.at += 1;
            out |= u64::from(b & 127) << shift;
            if b < 128 {
                return Some(out);
            }
        }
        None
    }

    /// The length of a list, of which each part takes a byte or more.
    fn length(&mut self) -> Option<usize> {
        let n = usize::try_from(self.number()?).ok()?;
        (n <= self.content.len() - self.at).then_some(n)
    }
}

impl Writer {
    fn number(&mut self, mut n: u64) {
        while n >= 128 {
            self.out.push((n & 127) as u8 | 128);
            n >>= 7;
        }
        self.out.push(n as u8);
    }
}

macro_rules! whole_numbers {
    ($($t:ty),*) => {$(
        impl Store for $t {
            fn put(&self, w: &mut Writer) {
                // Small numbers of both signs become small ones without a sign.
                let n = *self as i64;
                w.number((n << 1 ^ n >> 63).cast_unsigned());
            }
            fn take(r: &mut Reader) -> Option<$t> {
                let n = r.number()?;
                let n = (n >> 1).cast_signed() ^ -(n & 1).cast_signed();
                <$t>::try_from(n).ok()
            }
        }
    )*};
}
whole_numbers!(u8, u16, u32, i32, usize);

impl Store for bool {
    fn put(&self, w: &mut Writer) {
        w.out.push(u8::from(*self));
    }
    fn take(r: &mut Reader) -> Option<bool> {
        Some(r.number()? == 1)
    }
}

impl Store for char {
    fn put(&self, w: &mut Writer) {
        u32::from(*self).put(w);
    }
    fn take(r: &mut Reader) -> Option<char> {
        char::from_u32(u32::take(r)?)
    }
}

impl Store for f64 {
    fn put(&self, w: &mut Writer) {
        w.out.extend(self.to_le_bytes());
    }
    fn take(r: &mut Reader) -> Option<f64> {
        let bytes = r.content.get(r.at..r.at + 8)?;
        r.at += 8;
        let n = f64::from_le_bytes(bytes.try_into().ok()?);
        n.is_finite().then_some(n)
    }
}

impl Store for String {
    fn put(&self, w: &mut Writer) {
        self.len().put(w);
        w.out.extend(self.as_bytes());
    }
    fn take(r: &mut Reader) -> Option<String> {
        let n = usize::take(r)?;
        let bytes = r.content.get(r.at..r.at.checked_add(n)?)?;
        r.at += n;
        String::from_utf8(bytes.to_vec()).ok()
    }
}

impl Store for Rc<str> {
    fn put(&self, w: &mut Writer) {
        self.to_string().put(w);
    }
    fn take(r: &mut Reader) -> Option<Rc<str>> {
        String::take(r).map(Rc::from)
    }
}

impl<T: Store> Store for Vec<T> {
    fn put(&self, w: &mut Writer) {
        w.number(self.len() as u64);
        self.iter().for_each(|x| x.put(w));
    }
    fn take(r: &mut Reader) -> Option<Vec<T>> {
        (0..r.length()?).map(|_| T::take(r)).collect()
    }
}

impl<T: Store> Store for Option<T> {
    fn put(&self, w: &mut Writer) {
        self.is_some().put(w);
        if let Some(x) = self {
            x.put(w);
        }
    }
    fn take(r: &mut Reader) -> Option<Option<T>> {
        if bool::take(r)? {
            return T::take(r).map(Some);
        }
        Some(None)
    }
}

impl<T: Store> Store for Box<T> {
    fn put(&self, w: &mut Writer) {
        (**self).put(w);
    }
    fn take(r: &mut Reader) -> Option<Box<T>> {
        T::take(r).map(Box::new)
    }
}

impl<T: Store, const N: usize> Store for [T; N] {
    fn put(&self, w: &mut Writer) {
        self.iter().for_each(|x| x.put(w));
    }
    fn take(r: &mut Reader) -> Option<[T; N]> {
        let list: Option<Vec<T>> = (0..N).map(|_| T::take(r)).collect();
        list?.try_into().ok()
    }
}

impl<A: Store, B: Store> Store for (A, B) {
    fn put(&self, w: &mut Writer) {
        self.0.put(w);
        self.1.put(w);
    }
    fn take(r: &mut Reader) -> Option<(A, B)> {
        Some((A::take(r)?, B::take(r)?))
    }
}

impl<K: Store + Eq + Hash + Ord, V: Store> Store for HashMap<K, V> {
    fn put(&self, w: &mut Writer) {
        // In a fixed order, so that the same state gives the same file.
        let mut list: Vec<(&K, &V)> = self.iter().collect();
        list.sort_by(|a, b| a.0.cmp(b.0));
        w.number(list.len() as u64);
        for (k, v) in list {
            k.put(w);
            v.put(w);
        }
    }
    fn take(r: &mut Reader) -> Option<HashMap<K, V>> {
        (0..r.length()?)
            .map(|_| Some((K::take(r)?, V::take(r)?)))
            .collect()
    }
}

impl Store for Rc<[i32]> {
    fn put(&self, w: &mut Writer) {
        self.to_vec().put(w);
    }
    fn take(r: &mut Reader) -> Option<Rc<[i32]>> {
        Vec::take(r).map(Rc::from)
    }
}

/// Stores the parts of a struct one after the other.
macro_rules! parts {
    ($($t:ident { $($part:ident),* $(,)? })*) => {$(
        impl Store for $t {
            fn put(&self, w: &mut Writer) {
                $(self.$part.put(w);)*
            }
            fn take(r: &mut Reader) -> Option<$t> {
                Some($t { $($part: Store::take(r)?),* })
            }
        }
    )*};
}
parts! {
    Glue { width, stretch, shrink, stretch_order, shrink_order }
    Rule { width, height, depth }
    Macro { pattern, body, long, outer, protected }
    Extent { width, height, depth, italic }
    FontSign { extent, exists, tag, rest }
    Expansion { stretch, shrink, step, auto }
    Font {
        cs, name, file, size, design, first, signs, joins, kerns, params, recipes, hyphen, skew,
        edge, edge_start, codes, made, expansion, spaced, wider,
    }
    Hyphens { next, levels, places, exceptions, used }
    Language { number, left, right }
    Ligature { font, sign, from, left, right }
    Discretionary { before, after, whole }
    ColorStack { page, now, below }
}

/// Stores an enum: a number for each kind, then its parts.
macro_rules! kinds {
    ($($t:ident { $($n:literal = $kind:ident $(($($part:ident),*))?),* $(,)? })*) => {$(
        impl Store for $t {
            fn put(&self, w: &mut Writer) {
                match self {
                    $($t::$kind $(($($part),*))? => {
                        w.out.push($n);
                        $($($part.put(w);)*)?
                    })*
                    #[allow(unreachable_patterns)]
                    _ => w.fault = Some("a formula or an open list"),
                }
            }
            fn take(r: &mut Reader) -> Option<$t> {
                Some(match r.number()? {
                    $($n => $t::$kind $(($({
                        let $part = Store::take(r)?;
                        $part
                    }),*))?,)*
                    _ => return None,
                })
            }
        }
    )*};
}
kinds! {
    Kind { 0 = Int, 1 = Dimen, 2 = Glue, 3 = Mu, 4 = Toks }
    Name { 0 = Active(a), 1 = Word(a), 2 = Frozen(a), 3 = Font(a) }
    Meaning {
        0 = Undefined, 1 = Prim(p), 2 = Sign(k, c), 3 = Char(c), 4 = MathChar(c), 5 = Macro(m),
        6 = Register(k, n), 7 = Font(f), 8 = EndTemplate, 9 = EndCell,
    }
    Sign { 0 = Normal, 1 = Stretching, 2 = Shrinking }
    KernKind { 0 = Font, 1 = Explicit, 2 = Accent, 3 = Margin(l), 4 = Mu, 5 = Letter }
    GlueKind { 0 = Plain, 1 = Param(n), 2 = Mu, 3 = MuParam(n), 4 = NonScript, 5 = Nothing }
    Whatsit { 0 = Special(t), 1 = Language(l), 2 = Later(p, t) }
    Literal { 0 = Here, 1 = Page, 2 = Direct }
    ColorStep { 0 = Set, 1 = Push, 2 = Pop, 3 = Current }
    PdfNode {
        0 = Literal(m, t), 1 = Color(n, s, t), 2 = Matrix(t), 3 = Save, 4 = Restore, 5 = SavePos,
        6 = EndLink, 7 = Other(t),
    }
    Node {
        0 = Char(f, c), 1 = Ligature(l), 2 = Box(b), 3 = Rule(r), 4 = Mark(n, t), 5 = Adjust(l),
        6 = Discretionary(d), 7 = Whatsit(x), 8 = Pdf(p), 9 = Glue(g, k), 10 = Kern(w, k),
        11 = Penalty(p), 12 = Math(w, e),
    }
}

impl Store for crate::prim::Prim {
    fn put(&self, w: &mut Writer) {
        if w.numbers.is_empty() {
            w.numbers = PRIMS.iter().enumerate().map(|(i, p)| (p.1, i)).collect();
        }
        match w.numbers.get(self).copied() {
            Some(n) => n.put(w),
            None => w.fault = Some("a command without a name"),
        }
    }
    fn take(r: &mut Reader) -> Option<crate::prim::Prim> {
        PRIMS.get(usize::take(r)?).map(|p| p.1)
    }
}

impl Store for Cs {
    fn put(&self, w: &mut Writer) {
        self.0.put(w);
    }
    fn take(r: &mut Reader) -> Option<Cs> {
        let n = u32::take(r)?;
        (n < r.names).then_some(Cs(n))
    }
}

impl Store for Token {
    fn put(&self, w: &mut Writer) {
        match (self.as_control(), self.as_sign()) {
            (Some(cs), _) => w.number(u64::from(cs.0) << 1 | 1),
            (_, Some((kind, c))) => w.number((u64::from(u32::from(c)) << 4 | u64::from(kind)) << 1),
            _ => w.fault = Some("a broken token"),
        }
    }
    fn take(r: &mut Reader) -> Option<Token> {
        let n = r.number()?;
        let rest = u32::try_from(n >> 1).ok()?;
        if n & 1 == 1 {
            return (rest < r.names).then_some(Token::control(Cs(rest)));
        }
        Some(Token::sign((rest & 15) as u8, char::from_u32(rest >> 4)?))
    }
}

impl Store for Tokens {
    fn put(&self, w: &mut Writer) {
        // Several names may share a list.
        if let Some(n) = w.lists.get(&self.as_ptr()).filter(|_| !self.is_empty()) {
            let n = *n as u64;
            w.number(n + 1);
            return;
        }
        w.number(0);
        w.number(self.len() as u64);
        self.iter().for_each(|t| t.put(w));
        let n = w.lists.len();
        if !self.is_empty() {
            w.lists.insert(self.as_ptr(), n);
        }
    }
    fn take(r: &mut Reader) -> Option<Tokens> {
        if let Some(n) = r.number()?.checked_sub(1) {
            return r.lists.get(usize::try_from(n).ok()?).cloned();
        }
        let list: Option<Vec<Token>> = (0..r.length()?).map(|_| Token::take(r)).collect();
        let list: Tokens = Tokens::from(list?);
        if !list.is_empty() {
            r.lists.push(list.clone());
        }
        Some(list)
    }
}

impl Store for Rc<Macro> {
    fn put(&self, w: &mut Writer) {
        if let Some(n) = w.macros.get(&Rc::as_ptr(self)) {
            let n = *n as u64;
            w.number(n + 1);
            return;
        }
        w.number(0);
        (**self).put(w);
        let n = w.macros.len();
        w.macros.insert(Rc::as_ptr(self), n);
    }
    fn take(r: &mut Reader) -> Option<Rc<Macro>> {
        if let Some(n) = r.number()?.checked_sub(1) {
            return r.macros.get(usize::try_from(n).ok()?).cloned();
        }
        let m = Rc::new(Macro::take(r)?);
        r.macros.push(m.clone());
        Some(m)
    }
}

impl Store for Rc<BoxNode> {
    fn put(&self, w: &mut Writer) {
        let b = &**self;
        b.vertical.put(w);
        [b.width, b.height, b.depth, b.shift].put(w);
        b.ratio.put(w);
        b.sign.put(w);
        b.order.put(w);
        b.nested.put(w);
        b.display.put(w);
        b.list.put(w);
    }
    fn take(r: &mut Reader) -> Option<Rc<BoxNode>> {
        r.deep += 1;
        if r.deep > NESTED {
            return None;
        }
        let vertical = bool::take(r)?;
        let [width, height, depth, shift] = Store::take(r)?;
        let mut b = BoxNode {
            vertical,
            width,
            height,
            depth,
            shift,
            ratio: Store::take(r)?,
            sign: Store::take(r)?,
            order: Store::take(r)?,
            nested: Store::take(r)?,
            display: Store::take(r)?,
            list: Store::take(r)?,
            held: Held::default(),
        };
        b.hold();
        r.deep -= 1;
        Some(Rc::new(b))
    }
}

/// The values that were set, with the distance between their numbers.
fn put_table<T: Store + Clone>(table: &Table<T>, w: &mut Writer) {
    let cells: Vec<(u32, &T)> = table.cells().collect();
    w.number(cells.len() as u64);
    let mut last = 0;
    for (i, value) in cells {
        w.number(u64::from(i - last));
        last = i;
        value.put(w);
    }
}

fn take_table<T: Store + Clone>(table: &mut Table<T>, most: u32, r: &mut Reader) -> Option<()> {
    let mut at = 0_u32;
    for _ in 0..r.length()? {
        at = at.checked_add(u32::try_from(r.number()?).ok()?)?;
        if at >= most {
            return None;
        }
        table.replace(at, T::take(r)?, 1);
    }
    Some(())
}

/// More than the number of any sign or register.
const MOST_PLACES: u32 = 0x0020_0000;

impl Values {
    fn put(&self, w: &mut Writer) {
        put_table(&self.cs, w);
        put_table(&self.ints, w);
        put_table(&self.dimens, w);
        put_table(&self.glues, w);
        put_table(&self.mus, w);
        put_table(&self.toks, w);
        self.codes.iter().for_each(|t| put_table(t, w));
        put_table(&self.boxes, w);
        put_table(&self.shapes, w);
    }

    fn take(&mut self, r: &mut Reader) -> Option<()> {
        // The table holds its values in groups of 256.
        let names = r.names.next_multiple_of(256);
        take_table(&mut self.cs, names, r)?;
        let first = crate::token::frozen::COUNT;
        self.outer_known = (self.cs.cells()).any(|(cs, m)| cs >= first && m.is_outer());
        self.param_known = (self.cs.cells()).any(|(_, m)| m.is_sign(crate::token::cat::PARAM));
        take_table(&mut self.ints, MOST_PLACES, r)?;
        take_table(&mut self.dimens, MOST_PLACES, r)?;
        take_table(&mut self.glues, MOST_PLACES, r)?;
        take_table(&mut self.mus, MOST_PLACES, r)?;
        take_table(&mut self.toks, MOST_PLACES, r)?;
        for table in &mut self.codes {
            take_table(table, MOST_PLACES, r)?;
        }
        take_table(&mut self.boxes, MOST_PLACES, r)?;
        take_table(&mut self.shapes, MOST_PLACES, r)
    }
}

/// A sum that tells damaged files (FNV-1a over words of eight bytes).
fn sum(content: &[u8]) -> u64 {
    content.chunks(8).fold(0xCBF2_9CE4_8422_2325, |sum, part| {
        let word = part.iter().fold(0, |w, b| w << 8 | u64::from(*b));
        (sum ^ word).wrapping_mul(0x0100_0000_01B3)
    })
}

impl Machine<'_> {
    /// The state as it is after `\dump`.
    pub fn stored(&self) -> Run<Vec<u8>> {
        let mut w = Writer::default();
        PRIMS.len().put(&mut w);
        self.bytes.put(&mut w);
        self.names.list.put(&mut w);
        self.values.put(&mut w);
        self.fonts.put(&mut w);
        self.hyphens.put(&mut w);
        self.pdf.colors.put(&mut w);
        self.pdf.maps.put(&mut w);
        self.magnified.put(&mut w);
        if let Some(fault) = w.fault {
            return Err(Stop::Fatal(format!("the state cannot be stored: {fault}")));
        }
        let mut out = HEAD.to_vec();
        out.extend(sum(&w.out).to_le_bytes());
        out.extend(w.out);
        Ok(out)
    }

    /// Goes back to a stored state. Nothing if it is damaged or from another version.
    pub fn take_stored(&mut self, content: &[u8]) -> Option<()> {
        let rest = content.strip_prefix(HEAD)?;
        let (given, rest) = rest.split_at_checked(8)?;
        if given != sum(rest).to_le_bytes() {
            return None;
        }
        let mut r = Reader {
            content: rest,
            at: 0,
            lists: Vec::new(),
            macros: Vec::new(),
            names: 0,
            deep: 0,
        };
        let r = &mut r;
        if usize::take(r)? != PRIMS.len() || bool::take(r)? != self.bytes {
            return None;
        }
        self.names = Names::from_list(Vec::take(r)?)?;
        r.names = u32::try_from(self.names.list.len()).ok()?;
        self.values = Values::new();
        self.values.take(r)?;
        self.fonts = Vec::take(r)?;
        self.hyphens = Hyphens::take(r)?;
        self.pdf.colors = Vec::take(r)?;
        self.pdf.maps = Vec::take(r)?;
        self.magnified = Store::take(r)?;
        let sound = !self.fonts.is_empty() && self.fonts.iter().all(Font::is_sound);
        (sound && !self.pdf.colors.is_empty()).then_some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn there_and_back<T: Store + PartialEq + std::fmt::Debug>(x: T) {
        let mut w = Writer::default();
        x.put(&mut w);
        let mut r = Reader {
            content: &w.out,
            at: 0,
            lists: Vec::new(),
            macros: Vec::new(),
            names: 100,
            deep: 0,
        };
        assert_eq!(T::take(&mut r), Some(x));
        assert_eq!(r.at, w.out.len());
    }

    #[test]
    fn values_come_back() {
        for n in [0, 1, -1, 63, 64, -65, i32::MAX, i32::MIN] {
            there_and_back(n);
        }
        there_and_back(vec![Some("ä".to_string()), None]);
        there_and_back(1.5);
        there_and_back(Token::control(Cs(99)));
        there_and_back(Token::sign(11, '\u{10FFFF}'));
    }
}
