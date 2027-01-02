//! Sets formulas: turns a list of atoms into letters, lines and boxes.
//!
//! The first pass sets each atom with its exponent and index. The second one puts the spaces and
//! penalties between them, when it is known how high `\left` and `\right` have to be.

use crate::arith::{Glue, Scaled, mult_and_add, x_over_n, xn_over_d};
use crate::engine::Machine;
use crate::font::Join;
use crate::host::Run;
use crate::noad::{Atom, Field, Fraction, Limits, Noad};
use crate::node::{BoxNode, FontId, GlueKind, KernKind, Node, RUNNING, Rule};
use crate::pack::{Spec, nested};
use crate::param::at;
use std::collections::VecDeque;
use std::rc::Rc;

const TEXT: u8 = 2;
const SCRIPT: u8 = 4;
const NEVER: i32 = 10_000;

/// Sizes of the font of family 2, as `\fontdimen` counts them.
mod sign {
    pub const X_HEIGHT: usize = 5;
    pub const QUAD: usize = 6;
    pub const NUM1: usize = 8;
    pub const NUM2: usize = 9;
    pub const NUM3: usize = 10;
    pub const DENOM1: usize = 11;
    pub const DENOM2: usize = 12;
    pub const SUP1: usize = 13;
    pub const SUP2: usize = 14;
    pub const SUP3: usize = 15;
    pub const SUB1: usize = 16;
    pub const SUB2: usize = 17;
    pub const SUP_DROP: usize = 18;
    pub const SUB_DROP: usize = 19;
    pub const DELIM1: usize = 20;
    pub const DELIM2: usize = 21;
    pub const AXIS: usize = 22;
}

/// The same for family 3.
mod large {
    pub const RULE: usize = 8;
    pub const SPACING1: usize = 9;
    pub const SPACING2: usize = 10;
    pub const SPACING3: usize = 11;
    pub const SPACING4: usize = 12;
    pub const SPACING5: usize = 13;
}

pub(crate) fn half(x: Scaled) -> Scaled {
    if x % 2 == 0 {
        x / 2
    } else {
        (x.wrapping_add(1)) / 2
    }
}

/// A style with what follows from it.
#[derive(Clone, Copy)]
struct Style {
    /// 0, 2, 4 and 6 for `\displaystyle` to `\scriptscriptstyle`; one more where exponents are low.
    number: u8,
    /// 0 for text, 1 and 2 for the two smaller sizes.
    size: u32,
    /// The unit `mu`.
    mu: Scaled,
}

impl Style {
    fn is_display(self) -> bool {
        self.number < TEXT
    }

    fn cramped(self) -> u8 {
        self.number | 1
    }

    fn sub(self) -> u8 {
        2 * (self.number / 4) + SCRIPT + 1
    }

    fn sup(self) -> u8 {
        2 * (self.number / 4) + SCRIPT + self.number % 2
    }

    fn above(self) -> u8 {
        self.number + 2 - 2 * (self.number / 6)
    }

    fn below(self) -> u8 {
        2 * (self.number / 2) + 1 + 2 - 2 * (self.number / 6)
    }
}

/// How an atom counts for the spaces around it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    Ord,
    Op,
    Bin,
    Rel,
    Open,
    Close,
    Punct,
    Inner,
}

/// The space between two classes: 0 none, 1 thin but not in scripts, 2 thin, 3 medium and 4 thick,
/// both not in scripts.
const SPACES: [[u8; 8]; 8] = [
    [0, 2, 3, 4, 0, 0, 0, 1],
    [2, 2, 0, 4, 0, 0, 0, 1],
    [3, 3, 0, 0, 3, 0, 0, 3],
    [4, 4, 0, 0, 4, 0, 0, 4],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 2, 3, 4, 0, 0, 0, 1],
    [1, 1, 0, 1, 1, 1, 1, 1],
    [1, 2, 3, 4, 1, 0, 1, 1],
];

/// What the first pass leaves.
enum Done {
    Node(Node),
    Style(u8),
    Atom(Class, Vec<Node>),
    Bracket(Atom),
}

/// What the atom before was, as far as it decides whether a sign such as `+` joins two things.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Before {
    /// Something that `+` cannot join to what follows.
    Opens,
    Bin(usize),
    Other,
}

fn mu_part(x: Scaled, n: i32, f: Scaled) -> Scaled {
    let part = xn_over_d(x, f, 65_536).map_or(0, |p| p.0);
    mult_and_add(n, x, part, 0x3FFF_FFFF).unwrap_or(0)
}

/// Whole units and the rest, which is not negative.
fn split_mu(mu: Scaled) -> (i32, Scaled) {
    (mu.div_euclid(65_536), mu.rem_euclid(65_536))
}

fn math_glue(g: &Glue, mu: Scaled) -> Glue {
    let (n, f) = split_mu(mu);
    Glue {
        width: mu_part(g.width, n, f),
        stretch: if g.stretch_order == 0 {
            mu_part(g.stretch, n, f)
        } else {
            g.stretch
        },
        shrink: if g.shrink_order == 0 {
            mu_part(g.shrink, n, f)
        } else {
            g.shrink
        },
        ..*g
    }
}

fn kern(size: Scaled) -> Node {
    Node::Kern(size, KernKind::Font)
}

fn boxed(b: BoxNode) -> Node {
    Node::Box(Rc::new(b))
}

/// A box of the given size around a list, whose spaces stay as they are.
fn box_of(vertical: bool, size: (Scaled, Scaled, Scaled), list: Vec<Node>) -> BoxNode {
    BoxNode {
        vertical,
        width: size.0,
        height: size.1,
        depth: size.2,
        nested: 1 + list.iter().map(nested).max().unwrap_or(0),
        list,
        ..BoxNode::default()
    }
}

fn line(thickness: Scaled) -> Node {
    Node::Rule(Rule {
        width: RUNNING,
        height: thickness,
        depth: 0,
    })
}

const BOTH_FIL: Glue = Glue {
    width: 0,
    stretch: 65_536,
    shrink: 65_536,
    stretch_order: 1,
    shrink_order: 1,
};

impl Machine<'_> {
    fn style(&self, number: u8) -> Style {
        let size = if number < SCRIPT {
            0
        } else {
            u32::from((number - TEXT) / 2)
        };
        Style {
            number,
            size,
            mu: x_over_n(self.sign_size(sign::QUAD, size), 18).unwrap_or(0),
        }
    }

    fn math_font_id(&self, family: u8, size: u32) -> FontId {
        let id = self
            .values
            .int(at::FAMILIES + u32::from(family) + 16 * size);
        u16::try_from(id).unwrap_or(0)
    }

    fn sign_size(&self, number: usize, size: u32) -> Scaled {
        self.font(self.math_font_id(2, size)).param(number)
    }

    fn large_size(&self, number: usize, size: u32) -> Scaled {
        self.font(self.math_font_id(3, size)).param(number)
    }

    /// The font and the sign of a field. If there is none, the field gets empty.
    fn fetch(&mut self, field: &mut Field, size: u32) -> Run<Option<(FontId, char)>> {
        let (Field::Char(family, sign) | Field::Text(family, sign)) = *field else {
            return Ok(None);
        };
        let font = self.math_font_id(family, size);
        if font == 0 {
            let name = ["textfont", "scriptfont", "scriptscriptfont"][size.min(2) as usize];
            let mut text = format!("{}{name} {family} is undefined (character ", self.escape());
            self.push_sign(sign, &mut text);
            text.push(')');
            self.error(&text)?;
        } else if self.font(font).extent(sign).is_some() {
            return Ok(Some((font, sign)));
        } else {
            self.lost_sign(font, sign)?;
        }
        *field = Field::Empty;
        Ok(None)
    }

    fn sign_box(&self, font: FontId, sign: char) -> BoxNode {
        let e = self.extent(font, sign);
        let size = (e.width.wrapping_add(e.italic), e.height, e.depth);
        box_of(false, size, vec![Node::Char(font, sign)])
    }

    /// Sets a part of an atom as a box that is not moved.
    fn clean_box(&mut self, field: Field, style: u8) -> Run<BoxNode> {
        let mut list = match field {
            Field::Empty | Field::Text(..) => vec![boxed(BoxNode {
                nested: 1,
                ..BoxNode::default()
            })],
            Field::Char(..) => self.set_math(vec![Noad::node(Atom::Ord, field)], style, false)?,
            Field::Box(b) => vec![Node::Box(b)],
            Field::List(list) => self.set_math(list, style, false)?,
        };
        let b = match list.pop() {
            Some(Node::Box(b)) if list.is_empty() && b.shift == 0 => Rc::unwrap_or_clone(b),
            last => {
                list.extend(last);
                self.hpack(list, Spec::NATURAL, None)?
            }
        };
        let mut b = b;
        // The slanted end of a single letter is in the width already.
        if let [Node::Char(..), Node::Kern(..)] = b.list[..] {
            b.list.pop();
        }
        Ok(b)
    }

    /// Puts a box in the middle of a given width.
    fn rebox(&mut self, mut b: BoxNode, width: Scaled) -> Run<BoxNode> {
        if b.width == width || b.list.is_empty() {
            b.width = width;
            return Ok(b);
        }
        if b.vertical {
            b = self.hpack(vec![boxed(b)], Spec::NATURAL, None)?;
        }
        if let [node @ Node::Char(..)] = &b.list[..] {
            let natural = self.node_width(node);
            if natural != b.width {
                b.list.push(kern(b.width.wrapping_sub(natural)));
            }
        }
        let mut list = vec![Node::plain_glue(BOTH_FIL)];
        list.append(&mut b.list);
        list.push(Node::plain_glue(BOTH_FIL));
        self.hpack(list, Spec::Exactly(width), None)
    }

    /// A bracket or a root of at least this height, in the middle of the line of the formula.
    fn bracket_box(&mut self, code: u32, size: u32, wanted: Scaled) -> Run<BoxNode> {
        let mut best = None;
        let mut height = 0;
        let parts = [code >> 12, code & 0xFFF];
        'search: for part in parts {
            if part == 0 {
                continue;
            }
            let family = (part >> 8) as u8;
            let first = char::from((part & 255) as u8);
            for size in (0..=size).rev() {
                let id = self.math_font_id(family, size);
                if id == 0 {
                    continue;
                }
                let font = self.font(id);
                let mut sign = first;
                // The list of a font has no circle, which was checked when it was read.
                while let Some(e) = font.extent(sign) {
                    let (tag, rest) = font.tag(sign);
                    if tag == 3 {
                        best = Some((id, sign));
                        break 'search;
                    }
                    let total = e.height.wrapping_add(e.depth);
                    if total > height {
                        best = Some((id, sign));
                        height = total;
                        if total >= wanted {
                            break 'search;
                        }
                    }
                    if tag != 2 {
                        break;
                    }
                    sign = char::from(rest);
                }
            }
        }
        let mut b = match best {
            None => BoxNode {
                width: self.values.dimen(at::NULLDELIMITERSPACE),
                nested: 1,
                ..BoxNode::default()
            },
            Some((id, sign)) => match self.font(id).recipe(sign) {
                Some(recipe) => self.built_box(id, recipe, wanted)?,
                None => self.sign_box(id, sign),
            },
        };
        let axis = self.sign_size(sign::AXIS, size);
        b.shift = half(b.height.wrapping_sub(b.depth)).wrapping_sub(axis);
        Ok(b)
    }

    /// A bracket made of parts: top, middle and bottom if there are any, and what repeats.
    fn built_box(&mut self, font: FontId, recipe: [u8; 4], wanted: Scaled) -> Run<BoxNode> {
        let [top, middle, bottom, repeat] = recipe;
        let total = |m: &Self, c: u8| {
            let e = m.extent(font, char::from(c));
            e.height.wrapping_add(e.depth)
        };
        let step = total(self, repeat);
        let mut height = 0_i32;
        for c in [bottom, middle, top] {
            if c != 0 {
                height = height.wrapping_add(total(self, c));
            }
        }
        let mut count = 0;
        if step > 0 {
            while height < wanted {
                count += 1;
                height = height.saturating_add(step);
                if middle != 0 {
                    height = height.saturating_add(step);
                }
                self.check_length(count)?;
            }
        }
        let e = self.extent(font, char::from(repeat));
        let width = e.width.wrapping_add(e.italic);
        let mut signs = Vec::new();
        for c in [top, middle] {
            if c != 0 {
                signs.push(c);
                signs.extend(std::iter::repeat_n(repeat, count));
            }
        }
        if top == 0 {
            let more = std::iter::repeat_n(repeat, count);
            signs.splice(0..0, more);
        }
        if bottom != 0 {
            signs.push(bottom);
        }
        let list: Vec<Node> = signs
            .iter()
            .map(|c| boxed(self.sign_box(font, char::from(*c))))
            .collect();
        let first = match list.first() {
            Some(Node::Box(b)) => b.height,
            _ => 0,
        };
        Ok(box_of(
            true,
            (width, first, height.wrapping_sub(first)),
            list,
        ))
    }

    /// Sets a formula.
    pub fn set_math(&mut self, list: Vec<Node>, style: u8, penalties: bool) -> Run<Vec<Node>> {
        self.step()?;
        let (done, height, depth) = self.first_pass(list, style)?;
        self.second_pass(done, style, penalties, (height, depth))
    }

    fn first_pass(&mut self, list: Vec<Node>, number: u8) -> Run<(Vec<Done>, Scaled, Scaled)> {
        let mut style = self.style(number);
        let mut rest: VecDeque<Node> = list.into();
        let mut done: Vec<Done> = Vec::with_capacity(rest.len());
        let mut before = Before::Opens;
        let (mut height, mut depth) = (0, 0);
        while let Some(node) = rest.pop_front() {
            self.step()?;
            let noad = match node {
                Node::Noad(noad) => *noad,
                Node::Style(number) => {
                    style = self.style(number);
                    done.push(Done::Style(number));
                    continue;
                }
                Node::Choice(mut lists) => {
                    done.push(Done::Style(style.number));
                    let list = std::mem::take(&mut lists[usize::from(style.number / 2)]);
                    for node in list.into_iter().rev() {
                        rest.push_front(node);
                    }
                    continue;
                }
                Node::Rule(rule) => {
                    height = height.max(rule.height);
                    depth = depth.max(rule.depth);
                    done.push(Done::Node(Node::Rule(rule)));
                    continue;
                }
                Node::Glue(glue, GlueKind::Mu) => {
                    done.push(Done::Node(Node::plain_glue(math_glue(&glue, style.mu))));
                    continue;
                }
                Node::Glue(glue, GlueKind::NonScript) => {
                    if style.size != 0
                        && matches!(rest.front(), Some(Node::Glue(..) | Node::Kern(..)))
                    {
                        rest.pop_front();
                    }
                    done.push(Done::Node(Node::Glue(glue, GlueKind::NonScript)));
                    continue;
                }
                Node::Kern(size, KernKind::Mu) => {
                    let (n, f) = split_mu(style.mu);
                    let size = mu_part(size, n, f);
                    done.push(Done::Node(Node::Kern(size, KernKind::Explicit)));
                    continue;
                }
                node => {
                    done.push(Done::Node(node));
                    continue;
                }
            };
            if noad.is_bracket() {
                if !matches!(noad.atom, Atom::Left(_)) {
                    end_bin(&mut done, before);
                }
                before = match noad.atom {
                    Atom::Right(_) => Before::Other,
                    _ => Before::Opens,
                };
                style = self.style(number);
                done.push(Done::Bracket(noad.atom));
                continue;
            }
            let class = match noad.atom {
                Atom::Op(_) => Class::Op,
                Atom::Bin if before == Before::Other => Class::Bin,
                Atom::Rel => Class::Rel,
                Atom::Open => Class::Open,
                Atom::Close => Class::Close,
                Atom::Punct => Class::Punct,
                Atom::Inner => Class::Inner,
                // Also a fraction, which can stand beside others through `\mathchoice` only.
                _ => Class::Ord,
            };
            if matches!(class, Class::Rel | Class::Close | Class::Punct) {
                end_bin(&mut done, before);
            }
            let list = self.set_atom(noad, class, style, &mut rest)?;
            let b = self.hpack(list, Spec::NATURAL, None)?;
            height = height.max(b.height);
            depth = depth.max(b.depth);
            before = match class {
                Class::Bin => Before::Bin(done.len()),
                Class::Op | Class::Rel | Class::Open | Class::Punct => Before::Opens,
                _ => Before::Other,
            };
            done.push(Done::Atom(class, b.list));
        }
        end_bin(&mut done, before);
        Ok((done, height, depth))
    }

    /// Sets one atom with its exponent and index.
    fn set_atom(
        &mut self,
        mut noad: Noad,
        class: Class,
        style: Style,
        rest: &mut VecDeque<Node>,
    ) -> Run<Vec<Node>> {
        let mut delta = 0;
        if let Atom::Fraction(fraction) = noad.atom {
            return self.fraction(*fraction, style);
        }
        match &noad.atom {
            Atom::Op(limits) => {
                let limits = match limits {
                    Limits::ByStyle if style.is_display() => Limits::Above,
                    limits => *limits,
                };
                delta = self.large_operator(&mut noad, limits, style)?;
                if limits == Limits::Above {
                    return self.with_limits(noad, delta, style);
                }
            }
            Atom::Radical(code) => {
                let code = *code;
                self.radical(&mut noad, code, style)?;
            }
            Atom::Over => {
                let nucleus = std::mem::take(&mut noad.nucleus);
                let b = self.clean_box(nucleus, style.cramped())?;
                let rule = self.large_size(large::RULE, style.size);
                let b = self.overbar(b, rule.wrapping_mul(3), rule)?;
                noad.nucleus = Field::Box(Rc::new(b));
            }
            Atom::Under => {
                let nucleus = std::mem::take(&mut noad.nucleus);
                let b = self.clean_box(nucleus, style.number)?;
                let rule = self.large_size(large::RULE, style.size);
                let height = b.height;
                let list = vec![boxed(b), kern(rule.wrapping_mul(3)), line(rule)];
                let mut b = self.vpack(list, Spec::NATURAL, crate::arith::MAX_DIMEN)?;
                let total = b.height.wrapping_add(b.depth).wrapping_add(rule);
                (b.height, b.depth) = (height, total.wrapping_sub(height));
                noad.nucleus = Field::Box(Rc::new(b));
            }
            Atom::Accent(family, sign) => {
                let accent = Field::Char(*family, *sign);
                self.accent(&mut noad, accent, style)?;
            }
            Atom::VCenter => {
                if let Field::Box(b) = &mut noad.nucleus {
                    let b = Rc::make_mut(b);
                    let total = b.height.wrapping_add(b.depth);
                    let axis = self.sign_size(sign::AXIS, style.size);
                    b.height = axis.wrapping_add(half(total));
                    b.depth = total.wrapping_sub(b.height);
                }
            }
            _ if class == Class::Ord => self.join_letters(&mut noad, style, rest)?,
            _ => {}
        }
        let text = matches!(noad.nucleus, Field::Text(..));
        let list = match std::mem::take(&mut noad.nucleus) {
            mut field @ (Field::Char(..) | Field::Text(..)) => {
                match self.fetch(&mut field, style.size)? {
                    None => Vec::new(),
                    Some((font, sign)) => {
                        let mut list = vec![Node::Char(font, sign)];
                        delta = self.extent(font, sign).italic;
                        if text && self.font(font).param(2) != 0 {
                            delta = 0;
                        }
                        if noad.sub.is_empty() && delta != 0 {
                            list.push(kern(delta));
                            delta = 0;
                        }
                        list
                    }
                }
            }
            Field::Empty => Vec::new(),
            Field::Box(b) => vec![Node::Box(b)],
            Field::List(list) => {
                let list = self.set_math(list, style.number, false)?;
                vec![boxed(self.hpack(list, Spec::NATURAL, None)?)]
            }
        };
        if noad.has_no_scripts() {
            return Ok(list);
        }
        self.scripts_of(noad, list, delta, style)
    }

    /// A line over a box: a space `gap` above it, the line, and as much space over that.
    fn overbar(&mut self, b: BoxNode, gap: Scaled, thickness: Scaled) -> Run<BoxNode> {
        let list = vec![kern(thickness), line(thickness), kern(gap), boxed(b)];
        self.vpack(list, Spec::NATURAL, crate::arith::MAX_DIMEN)
    }

    fn radical(&mut self, noad: &mut Noad, code: u32, style: Style) -> Run<()> {
        let nucleus = std::mem::take(&mut noad.nucleus);
        let b = self.clean_box(nucleus, style.cramped())?;
        let rule = self.large_size(large::RULE, style.size);
        let mut gap = if style.is_display() {
            let x = self.sign_size(sign::X_HEIGHT, style.size);
            rule.wrapping_add(x.wrapping_abs() / 4)
        } else {
            rule.wrapping_add(rule.wrapping_abs() / 4)
        };
        let inner = b.height.wrapping_add(b.depth);
        let wanted = inner.wrapping_add(gap).wrapping_add(rule);
        let mut root = self.bracket_box(code, style.size, wanted)?;
        let more = root.depth.wrapping_sub(inner.wrapping_add(gap));
        if more > 0 {
            gap = gap.wrapping_add(half(more));
        }
        root.shift = b.height.wrapping_add(gap).wrapping_neg();
        let thickness = root.height;
        let over = self.overbar(b, gap, thickness)?;
        let b = self.hpack(vec![boxed(root), boxed(over)], Spec::NATURAL, None)?;
        noad.nucleus = Field::Box(Rc::new(b));
        Ok(())
    }

    fn accent(&mut self, noad: &mut Noad, mut accent: Field, style: Style) -> Run<()> {
        let Some((font, mut sign)) = self.fetch(&mut accent, style.size)? else {
            return Ok(());
        };
        let mut skew = 0;
        if matches!(noad.nucleus, Field::Char(..))
            && let Some((f, c)) = self.fetch(&mut noad.nucleus, style.size)?
            && let Some(edge) = u32::try_from(self.font(f).skew)
                .ok()
                .and_then(char::from_u32)
            && let Some(Join::Kern(k)) = self.font(f).join(Some(c), edge)
        {
            skew = k;
        }
        let single = matches!(noad.nucleus, Field::Char(..));
        let nucleus = if single {
            noad.nucleus.clone()
        } else {
            std::mem::take(&mut noad.nucleus)
        };
        let mut b = self.clean_box(nucleus, style.cramped())?;
        let (width, mut height) = (b.width, b.height);
        // A wider accent, if the font has one that still fits.
        loop {
            let (tag, next) = self.font(font).tag(sign);
            let next = char::from(next);
            match self.font(font).extent(next) {
                Some(e) if tag == 2 && e.width <= width => sign = next,
                _ => break,
            }
        }
        let mut delta = height.min(self.font(font).param(5));
        if !noad.has_no_scripts() && single {
            // The exponent belongs to the letter below the accent.
            let mut inner = Noad::new(Atom::Ord, std::mem::take(&mut noad.nucleus));
            inner.sup = std::mem::take(&mut noad.sup);
            inner.sub = std::mem::take(&mut noad.sub);
            let list = vec![Node::Noad(Box::new(inner))];
            b = self.clean_box(Field::List(list), style.number)?;
            delta = delta.wrapping_add(b.height).wrapping_sub(height);
            height = b.height;
        }
        let whole = b.width;
        let mut top = self.sign_box(font, sign);
        top.shift = skew.wrapping_add(half(width.wrapping_sub(top.width)));
        top.width = 0;
        let list = vec![boxed(top), kern(delta.wrapping_neg()), boxed(b)];
        let mut out = self.vpack(list, Spec::NATURAL, crate::arith::MAX_DIMEN)?;
        out.width = whole;
        if out.height < height {
            out.list.insert(0, kern(height.wrapping_sub(out.height)));
            out.height = height;
        }
        noad.nucleus = Field::Box(Rc::new(out));
        Ok(())
    }

    fn fraction(&mut self, f: Fraction, style: Style) -> Run<Vec<Node>> {
        let size = style.size;
        let rule = self.large_size(large::RULE, size);
        let thickness = f.line.unwrap_or(rule);
        let mut x = self.clean_box(Field::List(f.above), style.above())?;
        let mut z = self.clean_box(Field::List(f.below), style.below())?;
        if x.width < z.width {
            x = self.rebox(x, z.width)?;
        } else {
            z = self.rebox(z, x.width)?;
        }
        let (mut up, mut down) = if style.is_display() {
            (
                self.sign_size(sign::NUM1, size),
                self.sign_size(sign::DENOM1, size),
            )
        } else {
            let up = if thickness == 0 {
                sign::NUM3
            } else {
                sign::NUM2
            };
            (self.sign_size(up, size), self.sign_size(sign::DENOM2, size))
        };
        let axis = self.sign_size(sign::AXIS, size);
        let width = x.width;
        let list = if thickness == 0 {
            let gap = rule.wrapping_mul(if style.is_display() { 7 } else { 3 });
            let space = |up: Scaled, down: Scaled| {
                up.wrapping_sub(x.depth)
                    .wrapping_sub(z.height.wrapping_sub(down))
            };
            let more = half(gap.wrapping_sub(space(up, down)));
            if more > 0 {
                up = up.wrapping_add(more);
                down = down.wrapping_add(more);
            }
            vec![kern(space(up, down))]
        } else {
            let gap = thickness.wrapping_mul(if style.is_display() { 3 } else { 1 });
            let middle = half(thickness);
            let above = |up: Scaled| {
                up.wrapping_sub(x.depth)
                    .wrapping_sub(axis.wrapping_add(middle))
            };
            let below = |down: Scaled| {
                axis.wrapping_sub(middle)
                    .wrapping_sub(z.height.wrapping_sub(down))
            };
            up = up.wrapping_add(gap.wrapping_sub(above(up)).max(0));
            down = down.wrapping_add(gap.wrapping_sub(below(down)).max(0));
            vec![kern(above(up)), line(thickness), kern(below(down))]
        };
        let height = up.wrapping_add(x.height);
        let depth = z.depth.wrapping_add(down);
        let mut all = vec![boxed(x)];
        all.extend(list);
        all.push(boxed(z));
        let middle = boxed(box_of(true, (width, height, depth), all));
        let wanted = if style.is_display() {
            sign::DELIM1
        } else {
            sign::DELIM2
        };
        let wanted = self.sign_size(wanted, size);
        let left = boxed(self.bracket_box(f.left, size, wanted)?);
        let right = boxed(self.bracket_box(f.right, size, wanted)?);
        let b = self.hpack(vec![left, middle, right], Spec::NATURAL, None)?;
        Ok(vec![boxed(b)])
    }

    /// Sets an operator; gives how far it leans.
    fn large_operator(&mut self, noad: &mut Noad, limits: Limits, style: Style) -> Run<Scaled> {
        if !matches!(noad.nucleus, Field::Char(..)) {
            return Ok(0);
        }
        let mut delta = 0;
        if let Some((font, sign)) = self.fetch(&mut noad.nucleus, style.size)? {
            delta = self.extent(font, sign).italic;
            let (tag, next) = self.font(font).tag(sign);
            let next = char::from(next);
            if style.is_display()
                && tag == 2
                && let Some(e) = self.font(font).extent(next)
                && let Field::Char(_, c) = &mut noad.nucleus
            {
                *c = next;
                delta = e.italic;
            }
        }
        let nucleus = std::mem::take(&mut noad.nucleus);
        let mut b = self.clean_box(nucleus, style.number)?;
        if !noad.sub.is_empty() && limits != Limits::Above {
            b.width = b.width.wrapping_sub(delta);
        }
        let axis = self.sign_size(sign::AXIS, style.size);
        b.shift = half(b.height.wrapping_sub(b.depth)).wrapping_sub(axis);
        noad.nucleus = Field::Box(Rc::new(b));
        Ok(delta)
    }

    /// An operator with its limits above and below.
    fn with_limits(&mut self, noad: Noad, delta: Scaled, style: Style) -> Run<Vec<Node>> {
        let (has_above, has_below) = (!noad.sup.is_empty(), !noad.sub.is_empty());
        let x = self.clean_box(noad.sup, style.sup())?;
        let y = self.clean_box(noad.nucleus, style.number)?;
        let z = self.clean_box(noad.sub, style.sub())?;
        let width = y.width.max(x.width).max(z.width);
        let mut x = self.rebox(x, width)?;
        let y = self.rebox(y, width)?;
        let mut z = self.rebox(z, width)?;
        x.shift = half(delta);
        z.shift = x.shift.wrapping_neg();
        let (mut height, mut depth) = (y.height, y.depth);
        let size = |n| self.large_size(n, style.size);
        let edge = size(large::SPACING5);
        let mut list = Vec::new();
        if has_above {
            let gap = size(large::SPACING3)
                .wrapping_sub(x.depth)
                .max(size(large::SPACING1));
            height = height
                .wrapping_add(edge)
                .wrapping_add(x.height)
                .wrapping_add(x.depth)
                .wrapping_add(gap);
            list.extend([kern(edge), boxed(x), kern(gap)]);
        }
        list.push(boxed(y));
        if has_below {
            let gap = size(large::SPACING4)
                .wrapping_sub(z.height)
                .max(size(large::SPACING2));
            depth = depth
                .wrapping_add(edge)
                .wrapping_add(z.height)
                .wrapping_add(z.depth)
                .wrapping_add(gap);
            list.extend([kern(gap), boxed(z), kern(edge)]);
        }
        Ok(vec![boxed(box_of(true, (width, height, depth), list))])
    }

    /// Joins a letter with the next one where the font has a ligature or a kern for them.
    fn join_letters(
        &mut self,
        noad: &mut Noad,
        style: Style,
        rest: &mut VecDeque<Node>,
    ) -> Run<()> {
        loop {
            self.step()?;
            let Field::Char(family, sign) = noad.nucleus else {
                return Ok(());
            };
            let Some(Node::Noad(next)) = rest.front_mut() else {
                return Ok(());
            };
            let joins = matches!(
                next.atom,
                Atom::Ord
                    | Atom::Op(_)
                    | Atom::Bin
                    | Atom::Rel
                    | Atom::Open
                    | Atom::Close
                    | Atom::Punct
            );
            let Field::Char(f, right) = next.nucleus else {
                return Ok(());
            };
            if !noad.has_no_scripts() || !joins || f != family {
                return Ok(());
            }
            noad.nucleus = Field::Text(family, sign);
            let Some((font, sign)) = self.fetch(&mut noad.nucleus, style.size)? else {
                return Ok(());
            };
            let (kind, new) = match self.font(font).join(Some(sign), right) {
                None => return Ok(()),
                Some(Join::Kern(size)) => {
                    rest.push_front(kern(size));
                    return Ok(());
                }
                Some(Join::Ligature(kind, new)) => (kind, char::from(new)),
            };
            match kind {
                1 | 5 => noad.nucleus = Field::Text(family, new),
                2 | 6 => {
                    if let Some(Node::Noad(next)) = rest.front_mut() {
                        next.nucleus = Field::Char(family, new);
                    }
                }
                3 | 7 | 11 => {
                    let field = if kind < 11 {
                        Field::Char(family, new)
                    } else {
                        Field::Text(family, new)
                    };
                    rest.push_front(Noad::node(Atom::Ord, field));
                }
                _ => {
                    noad.nucleus = Field::Text(family, new);
                    if let Some(Node::Noad(next)) = rest.pop_front() {
                        noad.sub = next.sub;
                        noad.sup = next.sup;
                    }
                }
            }
            if kind > 3 {
                return Ok(());
            }
            if let Field::Text(f, c) = noad.nucleus {
                noad.nucleus = Field::Char(f, c);
            }
        }
    }

    /// Puts exponent and index to the right of a list.
    fn scripts_of(
        &mut self,
        noad: Noad,
        mut list: Vec<Node>,
        delta: Scaled,
        style: Style,
    ) -> Run<Vec<Node>> {
        let size = style.size;
        let (mut up, mut down) = (0, 0);
        if !matches!(list.first(), Some(Node::Char(..))) {
            let b = self.hpack(list, Spec::NATURAL, None)?;
            let smaller = if style.number < SCRIPT { 1 } else { 2 };
            up = b
                .height
                .wrapping_sub(self.sign_size(sign::SUP_DROP, smaller));
            down = b
                .depth
                .wrapping_add(self.sign_size(sign::SUB_DROP, smaller));
            list = b.list;
        }
        let space = self.values.dimen(at::SCRIPTSPACE);
        let x_height = self.sign_size(sign::X_HEIGHT, size);
        let low = x_height.wrapping_mul(4).wrapping_abs() / 5;
        if noad.sup.is_empty() {
            let mut b = self.clean_box(noad.sub, style.sub())?;
            b.width = b.width.wrapping_add(space);
            b.shift = down
                .max(self.sign_size(sign::SUB1, size))
                .max(b.height.wrapping_sub(low));
            list.push(boxed(b));
            return Ok(list);
        }
        let mut x = self.clean_box(noad.sup, style.sup())?;
        x.width = x.width.wrapping_add(space);
        let least = if style.number % 2 == 1 {
            sign::SUP3
        } else if style.is_display() {
            sign::SUP1
        } else {
            sign::SUP2
        };
        up = up
            .max(self.sign_size(least, size))
            .max(x.depth.wrapping_add(x_height.wrapping_abs() / 4));
        if noad.sub.is_empty() {
            x.shift = up.wrapping_neg();
            list.push(boxed(x));
            return Ok(list);
        }
        let mut y = self.clean_box(noad.sub, style.sub())?;
        y.width = y.width.wrapping_add(space);
        down = down.max(self.sign_size(sign::SUB2, size));
        let gap = |up: Scaled, down: Scaled| {
            up.wrapping_sub(x.depth)
                .wrapping_sub(y.height.wrapping_sub(down))
        };
        let rule = self.large_size(large::RULE, size);
        let more = rule.wrapping_mul(4).wrapping_sub(gap(up, down));
        if more > 0 {
            down = down.wrapping_add(more);
            let more = low.wrapping_sub(up.wrapping_sub(x.depth));
            if more > 0 {
                up = up.wrapping_add(more);
                down = down.wrapping_sub(more);
            }
        }
        let gap = kern(gap(up, down));
        x.shift = delta;
        let parts = vec![boxed(x), gap, boxed(y)];
        let mut b = self.vpack(parts, Spec::NATURAL, crate::arith::MAX_DIMEN)?;
        b.shift = down;
        list.push(boxed(b));
        Ok(list)
    }

    fn second_pass(
        &mut self,
        done: Vec<Done>,
        number: u8,
        penalties: bool,
        (height, depth): (Scaled, Scaled),
    ) -> Run<Vec<Node>> {
        let whole = self.style(number);
        let mut style = whole;
        let mut before: Option<Class> = None;
        let mut out = Vec::with_capacity(done.len());
        let mut rest = done.into_iter().peekable();
        while let Some(item) = rest.next() {
            let (class, mut list, after) = match item {
                Done::Node(node) => {
                    out.push(node);
                    continue;
                }
                Done::Style(number) => {
                    style = self.style(number);
                    continue;
                }
                Done::Atom(class, list) => (class, list, class),
                Done::Bracket(atom) => {
                    // A bracket belongs to the first style of the formula and brings it back.
                    style = whole;
                    let (code, class, after) = match atom {
                        Atom::Left(code) => (code, Class::Open, Class::Open),
                        Atom::Middle(code) => (code, Class::Close, Class::Open),
                        Atom::Right(code) => (code, Class::Close, Class::Close),
                        _ => continue,
                    };
                    let axis = self.sign_size(sign::AXIS, whole.size);
                    let below = depth.wrapping_add(axis);
                    let above = height.wrapping_add(depth).wrapping_sub(below);
                    let most = below.max(above);
                    let wanted = (most / 500)
                        .wrapping_mul(self.values.int(at::DELIMITERFACTOR))
                        .max(
                            most.wrapping_mul(2)
                                .wrapping_sub(self.values.dimen(at::DELIMITERSHORTFALL)),
                        );
                    let b = self.bracket_box(code, whole.size, wanted)?;
                    (class, vec![boxed(b)], after)
                }
            };
            if let Some(before) = before {
                let small = style.number >= SCRIPT;
                let param = match SPACES[before as usize][class as usize] {
                    1 if !small => Some(at::THINMUSKIP),
                    2 => Some(at::THINMUSKIP),
                    3 if !small => Some(at::MEDMUSKIP),
                    4 if !small => Some(at::THICKMUSKIP),
                    _ => None,
                };
                if let Some(param) = param {
                    let glue = math_glue(&self.mu_param(param), style.mu);
                    out.push(Node::Glue(glue, GlueKind::MuParam(param)));
                }
            }
            out.append(&mut list);
            let penalty = match class {
                Class::Bin => self.values.int(at::BINOPPENALTY),
                Class::Rel => self.values.int(at::RELPENALTY),
                _ => NEVER,
            };
            let breaks = match rest.peek() {
                None | Some(Done::Node(Node::Penalty(_)) | Done::Atom(Class::Rel, _)) => false,
                Some(_) => penalties && penalty < NEVER,
            };
            if breaks {
                out.push(Node::Penalty(penalty));
            }
            before = Some(after);
        }
        Ok(out)
    }
}

/// A sign such as `+` at the end of something joins nothing and counts as a letter.
fn end_bin(done: &mut [Done], before: Before) {
    if let Before::Bin(at) = before
        && let Some(Done::Atom(class, _)) = done.get_mut(at)
    {
        *class = Class::Ord;
    }
}
