//! Finds the places where a word may be broken, and builds the word anew with them.

use crate::engine::{Code, Machine};
use crate::font::Join;
use crate::host::{Run, Stop};
use crate::list::Language;
use crate::meaning::Meaning;
use crate::node::{Discretionary, FontId, KernKind, Ligature, Node, Whatsit};
use crate::param::at;
use crate::prim::Prim;
use crate::token::cat;
use std::collections::HashMap;

/// The longest part of a word that is looked at.
const LONGEST: usize = 63;
/// The most parts in the tree of patterns.
const MOST_PATTERNS: usize = 4_000_000;
/// The most steps of ligatures within one word.
const MOST_JOINS: u32 = 10_000;

/// The patterns and exceptions of all languages.
#[derive(Default)]
pub(crate) struct Hyphens {
    /// From a place in the tree with a letter to the next place. Languages begin above the letters.
    pub next: HashMap<(u32, u32), u32>,
    /// The levels of the patterns that end at a place.
    pub levels: HashMap<u32, Vec<u8>>,
    pub places: u32,
    pub exceptions: HashMap<(u8, Vec<u32>), Vec<usize>>,
    /// Whether a word was broken, after which TeX takes no more patterns.
    pub used: bool,
}

const LANGUAGES: u32 = 0x0020_0000;

impl Hyphens {
    fn add(&mut self, language: u8, letters: &[u32], mut levels: Vec<u8>) -> bool {
        // The edge of the word is no letter, so nothing may stand outside it.
        if letters.first() == Some(&0) {
            levels[0] = 0;
        }
        if letters.last() == Some(&0) {
            levels[letters.len()] = 0;
        }
        let mut place = 0;
        for c in std::iter::once(LANGUAGES + u32::from(language)).chain(letters.iter().copied()) {
            let places = &mut self.places;
            place = *self.next.entry((place, c)).or_insert_with(|| {
                *places += 1;
                *places
            });
        }
        self.levels.insert(place, levels).is_none()
    }

    /// The level between each two letters; odd ones allow a break. `word` begins at 1.
    fn levels(&self, word: &[u32], language: Language) -> Vec<u8> {
        let n = word.len();
        let mut out = vec![0; n + 2];
        if let Some(breaks) = self.exceptions.get(&(language.number, word.to_vec())) {
            for b in breaks {
                out[*b] = 1;
            }
        } else {
            let root = LANGUAGES + u32::from(language.number);
            let Some(root) = self.next.get(&(0, root)) else {
                return out;
            };
            let mut letters = vec![0];
            letters.extend(word);
            letters.push(0);
            for from in 0..letters.len() {
                let mut place = *root;
                for c in &letters[from..] {
                    let Some(next) = self.next.get(&(place, *c)) else {
                        break;
                    };
                    place = *next;
                    for (i, level) in self.levels.get(&place).into_iter().flatten().enumerate() {
                        // Level 0 stands before the first letter of the pattern.
                        if let Some(at) = (from + i).checked_sub(1)
                            && let Some(o) = out.get_mut(at)
                        {
                            *o = (*o).max(*level);
                        }
                    }
                }
            }
        }
        for o in out.iter_mut().take(usize::from(language.left)) {
            *o = 0;
        }
        for i in 0..usize::from(language.right) {
            if let Some(i) = n.checked_sub(i) {
                out[i] = 0;
            }
        }
        out
    }
}

/// A word that is built anew. Place 0 holds what stands before it.
struct Word {
    font: FontId,
    signs: Vec<Option<char>>,
    levels: Vec<u8>,
    /// What the sign at place 0 was made from.
    first: Vec<char>,
    first_ligature: bool,
    first_left: bool,
}

/// The nodes for a part of a word.
struct Part {
    end: usize,
    /// The first place where a hyphen would have changed the part, or 0.
    passed: usize,
    nodes: Vec<Node>,
}

/// The place where ligatures are looked for.
struct Cursor {
    at: usize,
    left: Option<char>,
    right: Option<char>,
    /// The hyphen that could stand to the right.
    hyphen: Option<char>,
    start: usize,
    /// Signs that ligatures put in, with the letter that each took the place of.
    ahead: Vec<(char, Option<char>)>,
    ligature: bool,
    left_hit: bool,
    right_hit: bool,
    nodes: Vec<Node>,
}

/// What a part is built from: the places from `from` to `to`, and what may follow it.
#[derive(Clone, Copy)]
struct Range {
    from: usize,
    to: usize,
    edge: Option<char>,
    hyphen: Option<char>,
}

impl Word {
    fn set_right(&self, c: &mut Cursor, r: &Range) {
        c.right = if c.at < r.to {
            self.signs[c.at + 1]
        } else {
            r.edge
        };
        c.hyphen = r.hyphen.filter(|_| self.levels[c.at] % 2 == 1);
    }

    fn wrap(&self, c: &mut Cursor, right: bool) {
        if !c.ligature {
            return;
        }
        let from = c.nodes.drain(c.start..);
        let from = from.filter_map(|n| match n {
            Node::Char(_, c) => Some(c),
            _ => None,
        });
        let ligature = Ligature {
            font: self.font,
            sign: c.left.unwrap_or('\0'),
            from: from.collect(),
            left: std::mem::take(&mut c.left_hit),
            right: right && c.ahead.is_empty() && std::mem::take(&mut c.right_hit),
        };
        c.nodes.push(Node::Ligature(Box::new(ligature)));
        c.ligature = false;
    }

    fn pop(&self, c: &mut Cursor, r: &Range) {
        if let Some((_, Some(from))) = c.ahead.pop() {
            c.nodes.push(Node::Char(self.font, from));
            c.at += 1;
        }
        match c.ahead.last() {
            Some((sign, _)) => c.right = Some(*sign),
            None => self.set_right(c, r),
        }
    }

    /// Carries out a ligature; whether more can follow at the same place.
    fn ligature(&self, c: &mut Cursor, r: &mut Range, kind: u8, sign: char) -> bool {
        if c.left.is_none() {
            c.left_hit = true;
        }
        if c.at == r.to && c.ahead.is_empty() {
            c.right_hit = true;
        }
        match kind {
            1 | 5 => {
                c.left = Some(sign);
                c.ligature = true;
            }
            2 | 6 => {
                c.right = Some(sign);
                if let Some(next) = c.ahead.last_mut() {
                    next.0 = sign;
                } else if c.at == r.to {
                    c.ahead.push((sign, None));
                    r.edge = None;
                } else {
                    c.ahead.push((sign, self.signs[c.at + 1]));
                }
            }
            3 => {
                c.right = Some(sign);
                c.ahead.push((sign, None));
            }
            7 | 11 => {
                self.wrap(c, false);
                c.start = c.nodes.len();
                c.left = Some(sign);
                c.ligature = true;
            }
            _ => {
                let right = c.right;
                c.left = Some(sign);
                c.ligature = true;
                if !c.ahead.is_empty() {
                    self.pop(c, r);
                } else if c.at == r.to {
                    return false;
                } else {
                    c.nodes.extend(right.map(|s| Node::Char(self.font, s)));
                    c.at += 1;
                    self.set_right(c, r);
                }
            }
        }
        kind <= 4 || kind == 7
    }
}

impl Machine<'_> {
    /// `\hyphenation`
    pub fn new_exceptions(&mut self) -> Run<()> {
        self.scan_left_brace()?;
        let language = self.language().number;
        let mut word = Vec::new();
        let mut breaks = Vec::new();
        loop {
            self.next_expanded()?;
            let sign = match self.now {
                Meaning::Sign(cat::LETTER | cat::OTHER, c) => Some(c),
                Meaning::Char(c) => char::from_u32(c),
                Meaning::Prim(Prim::Char) => Some(self.scan_letter()?),
                _ => None,
            };
            match sign {
                Some('-') => {
                    if word.len() < LONGEST {
                        breaks.push(word.len());
                    }
                }
                Some(c) => match self.values.code(Code::Lower, u32::from(c)) {
                    0 => self.error("Not a letter")?,
                    n if word.len() < LONGEST => word.push(u32::try_from(n).unwrap_or(0)),
                    _ => {}
                },
                None if self.now.is_sign(cat::SPACE) || self.now.is_sign(cat::END) => {
                    let (word, breaks) = (std::mem::take(&mut word), std::mem::take(&mut breaks));
                    if word.len() > 1 {
                        self.hyphens.exceptions.insert((language, word), breaks);
                    }
                    if self.now.is_sign(cat::END) {
                        return Ok(());
                    }
                }
                None => {
                    let escape = self.escape();
                    self.error(&format!("Improper {escape}hyphenation will be flushed"))?;
                }
            }
        }
    }

    /// `\patterns`
    pub fn new_patterns(&mut self) -> Run<()> {
        let escape = self.escape();
        if self.hyphens.used {
            self.error(&format!("Too late for {escape}patterns"))?;
            self.scan_text(false)?;
            return Ok(());
        }
        let language = self.language().number;
        self.scan_left_brace()?;
        let mut letters = Vec::new();
        let mut levels = vec![0];
        let mut digit = false;
        loop {
            self.next_expanded()?;
            match self.now {
                Meaning::Sign(cat::LETTER | cat::OTHER, c) => match c.to_digit(10) {
                    Some(level) if !digit => {
                        digit = true;
                        if let Some(last) = levels.last_mut() {
                            *last = u8::try_from(level).unwrap_or(0);
                        }
                    }
                    _ => {
                        let mut n = 0;
                        if c != '.' {
                            n = self.values.code(Code::Lower, u32::from(c));
                            if n == 0 {
                                self.error("Nonletter")?;
                            }
                        }
                        if letters.len() < LONGEST {
                            letters.push(u32::try_from(n).unwrap_or(0));
                            levels.push(0);
                            digit = false;
                        }
                    }
                },
                Meaning::Sign(cat::SPACE | cat::END, _) => {
                    if !letters.is_empty() {
                        let levels = std::mem::replace(&mut levels, vec![0]);
                        if !self.hyphens.add(language, &letters, levels) {
                            self.error("Duplicate pattern")?;
                        }
                        letters.clear();
                        if self.hyphens.next.len() > MOST_PATTERNS {
                            return Err(Stop::Limit("patterns"));
                        }
                    }
                    digit = false;
                    if self.now.is_sign(cat::END) {
                        return Ok(());
                    }
                }
                _ => self.error(&format!("Bad {escape}patterns"))?,
            }
        }
    }

    /// The smallest part from a place on whose ligatures do not depend on what follows.
    fn rebuild(&mut self, w: &Word, mut r: Range) -> Run<Part> {
        let mut c = Cursor {
            at: r.from,
            left: w.signs[r.from],
            right: None,
            hyphen: None,
            start: 0,
            ahead: Vec::new(),
            ligature: false,
            left_hit: false,
            right_hit: false,
            nodes: Vec::new(),
        };
        if r.from == 0 {
            c.ligature = w.first_ligature;
            c.left_hit = w.first_ligature && w.first_left;
            c.nodes
                .extend(w.first.iter().map(|s| Node::Char(w.font, *s)));
        } else {
            c.nodes.extend(c.left.map(|s| Node::Char(w.font, s)));
        }
        w.set_right(&mut c, &r);
        let mut passed = 0;
        for _ in 0..MOST_JOINS {
            self.step()?;
            let font = self.font(w.font);
            if let Some(h) = c.hyphen.take()
                && font.join(c.left, h).is_some()
            {
                passed = c.at;
                r.hyphen = None;
            }
            let found = c.right.and_then(|s| font.join(c.left, s));
            if found.is_some() && r.hyphen.is_some() && w.levels[c.at] % 2 == 1 {
                passed = c.at;
                r.hyphen = None;
            }
            let mut kern = 0;
            match found {
                Some(Join::Ligature(kind, sign)) => {
                    if w.ligature(&mut c, &mut r, kind, char::from(sign)) {
                        continue;
                    }
                }
                Some(Join::Kern(size)) => kern = size,
                None => {}
            }
            w.wrap(&mut c, true);
            if kern != 0 {
                c.nodes.push(Node::Kern(kern, KernKind::Font));
            }
            let Some((sign, _)) = c.ahead.last() else {
                break;
            };
            c.left = Some(*sign);
            c.start = c.nodes.len();
            c.ligature = true;
            w.pop(&mut c, &r);
        }
        Ok(Part {
            end: c.at,
            passed,
            nodes: c.nodes,
        })
    }

    /// Builds a word from place `at` to its end with all its breaks.
    fn with_breaks(
        &mut self,
        w: &mut Word,
        mut at: usize,
        edge: Option<char>,
        out: &mut Vec<Node>,
    ) -> Run<()> {
        let last = w.signs.len() - 1;
        let sign = self.hyphen_sign(w.font);
        let whole = |from| Range {
            from,
            to: last,
            edge,
            hyphen: None,
        };
        while at <= last {
            let mut l = at;
            let part = self.rebuild(
                w,
                Range {
                    hyphen: sign,
                    ..whole(at)
                },
            )?;
            at = part.end + 1;
            let (mut passed, mut held) = (part.passed, part.nodes);
            if passed == 0 {
                out.append(&mut held);
                if w.levels[at - 1] % 2 == 1 {
                    l = at;
                    passed = at - 1;
                }
            }
            while passed > 0 {
                let mut major = std::mem::take(&mut held);
                let mut i = passed;
                w.levels[i] = 0;
                let before = self.before_break(w, &mut l, &mut i, sign)?;
                let mut after = Vec::new();
                let mut replaced = None;
                if self.font(w.font).has_edge_program() {
                    l -= 1;
                    replaced = Some((l, w.signs[l].take()));
                }
                while l < at {
                    loop {
                        let part = self.rebuild(w, whole(l))?;
                        l = part.end + 1;
                        if let Some((place, sign)) = replaced.take() {
                            w.signs[place] = sign;
                        }
                        after.extend(part.nodes);
                        if l >= at {
                            break;
                        }
                    }
                    while l > at {
                        let part = self.rebuild(w, whole(at))?;
                        at = part.end + 1;
                        major.extend(part.nodes);
                    }
                }
                if let Some((place, sign)) = replaced.take() {
                    w.signs[place] = sign;
                }
                if major.len() > 127 {
                    out.append(&mut major);
                } else {
                    out.push(Node::Discretionary(Box::new(Discretionary {
                        before,
                        after,
                        whole: major,
                    })));
                }
                passed = if w.levels[at - 1] % 2 == 1 { at - 1 } else { 0 };
            }
        }
        Ok(())
    }

    fn hyphen_sign(&self, font: FontId) -> Option<char> {
        let n = u32::try_from(self.font(font).hyphen).ok()?;
        char::from_u32(n).filter(|_| n < 256)
    }

    /// The end of the line for a break after place `i`: the letters from `l` on and the hyphen.
    fn before_break(
        &mut self,
        w: &mut Word,
        l: &mut usize,
        i: &mut usize,
        sign: Option<char>,
    ) -> Run<Vec<Node>> {
        let mut nodes = Vec::new();
        let mut kept = None;
        if let Some(sign) = sign
            && self.letter(w.font, sign)?.is_some()
        {
            *i += 1;
            kept = Some(w.signs[*i].replace(sign));
        }
        let edge = self.font(w.font).edge.map(char::from);
        while *l <= *i {
            let range = Range {
                from: *l,
                to: *i,
                edge,
                hyphen: None,
            };
            let part = self.rebuild(w, range)?;
            *l = part.end + 1;
            nodes.extend(part.nodes);
        }
        if let Some(sign) = kept {
            w.signs[*i] = sign;
            *l = *i;
            *i -= 1;
        }
        Ok(nodes)
    }

    fn lower(&self, sign: char) -> u32 {
        u32::try_from(self.values.code(Code::Lower, u32::from(sign))).unwrap_or(0)
    }

    /// Puts all possible breaks into the words of a paragraph.
    pub fn hyphenate(&mut self, list: Vec<Node>, mut language: Language) -> Run<Vec<Node>> {
        self.hyphens.used = true;
        let mut out = Vec::with_capacity(list.len());
        let mut at = 0;
        // Not within formulas.
        let mut free = true;
        while let Some(node) = list.get(at) {
            if let Node::Whatsit(w) = node
                && let Whatsit::Language(l) = **w
            {
                language = l;
            }
            if let Node::Math(_, end) = node {
                free = *end;
            }
            out.push(node.clone());
            at += 1;
            if free && matches!(node, Node::Glue(..)) {
                at = self.next_word(&list, at, &mut language, &mut out)?;
            }
        }
        Ok(out)
    }

    /// Breaks the word after a space; gives the place after what it took from the list.
    fn next_word(
        &mut self,
        list: &[Node],
        first: usize,
        language: &mut Language,
        out: &mut Vec<Node>,
    ) -> Run<usize> {
        let Some((start, font)) = self.find_start(list, first, language) else {
            return Ok(first);
        };
        if self.hyphen_sign(font).is_none() || language.left + language.right > 63 {
            return Ok(first);
        }
        let (mut letters, mut lower) = (Vec::new(), Vec::new());
        let font_edge = self.font(font).edge.map(char::from);
        let mut edge = None;
        let mut end = start;
        for (i, node) in list.iter().enumerate().skip(start) {
            match node {
                Node::Char(f, c) => {
                    if *f != font {
                        break;
                    }
                    edge = Some(*c);
                    let n = self.lower(*c);
                    if n == 0 || letters.len() == LONGEST {
                        break;
                    }
                    letters.push(Some(*c));
                    lower.push(n);
                    edge = None;
                }
                Node::Ligature(l) => {
                    if l.font != font {
                        break;
                    }
                    edge = l.from.first().copied().or(edge);
                    let small: Vec<u32> = l.from.iter().map(|c| self.lower(*c)).collect();
                    if small.contains(&0) || letters.len() + small.len() > LONGEST {
                        break;
                    }
                    letters.extend(l.from.iter().map(|c| Some(*c)));
                    lower.extend(small);
                    edge = font_edge.filter(|_| l.right);
                }
                Node::Kern(_, KernKind::Font) => edge = font_edge,
                _ => break,
            }
            end = i + 1;
        }
        let shortest = usize::from(language.left) + usize::from(language.right);
        if letters.len() < shortest || !may_end(&list[end..]) {
            return Ok(first);
        }
        let levels = self.hyphens.levels(&lower, *language);
        if levels.iter().all(|l| l % 2 == 0) {
            return Ok(first);
        }
        let mut signs = vec![None];
        signs.append(&mut letters);
        let mut w = Word {
            font,
            signs,
            levels,
            first: Vec::new(),
            first_ligature: false,
            first_left: false,
        };
        out.extend(list[first..start].iter().cloned());
        let mut from = 0;
        let before = out.last().cloned();
        match before {
            Some(Node::Char(f, c)) if f == font => {
                w.first = vec![c];
                w.signs[0] = Some(c);
                out.pop();
            }
            Some(Node::Ligature(l)) if l.font == font => {
                if !l.from.is_empty() || !l.left {
                    w.signs[0] = Some(l.sign);
                    w.first_ligature = true;
                    w.first_left = l.left;
                }
                w.first = l.from;
                out.pop();
            }
            Some(Node::Char(..) | Node::Ligature(_)) => {}
            _ => {
                let left = matches!(list.get(start), Some(Node::Ligature(l)) if l.left);
                from = usize::from(!left);
            }
        }
        self.with_breaks(&mut w, from, edge, out)?;
        Ok(end)
    }

    /// The place of the first letter of a word, and its font.
    fn find_start(
        &self,
        list: &[Node],
        first: usize,
        language: &mut Language,
    ) -> Option<(usize, FontId)> {
        for (i, node) in list.iter().enumerate().skip(first) {
            let (font, sign) = match node {
                Node::Char(f, c) => (*f, *c),
                Node::Ligature(l) => match l.from.first() {
                    Some(c) => (l.font, *c),
                    None => continue,
                },
                Node::Kern(_, KernKind::Font) | Node::Pdf(_) => continue,
                Node::Whatsit(w) => {
                    if let Whatsit::Language(l) = **w {
                        *language = l;
                    }
                    continue;
                }
                _ => return None,
            };
            let lower = self.lower(sign);
            if lower != 0 {
                let fits = lower == u32::from(sign) || self.values.int(at::UCHYPH) > 0;
                return fits.then_some((i, font));
            }
        }
        None
    }
}

/// Whether what follows a word lets it be broken: a space and the like before any box or formula.
fn may_end(rest: &[Node]) -> bool {
    for node in rest {
        match node {
            Node::Char(..) | Node::Ligature(_) | Node::Kern(_, KernKind::Font) => {}
            Node::Box(_) | Node::Rule(_) | Node::Discretionary(_) | Node::Math(..) => return false,
            _ => return true,
        }
    }
    true
}
