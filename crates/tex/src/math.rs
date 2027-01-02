//! Reads formulas: everything between `$` and `$`.

use crate::arith::{Glue, MAX_DIMEN, Scaled};
use crate::engine::{Code, Group, Machine, Mode};
use crate::font::Font;
use crate::host::{Run, Stop};
use crate::list::{Pending, Place, Purpose};
use crate::meaning::{Kind, Meaning};
use crate::noad::{Atom, Field, Fraction, Limits, Noad};
use crate::node::{BoxNode, GlueKind, KernKind, Node, Sign};
use crate::pack::{Spec, Totals};
use crate::param::at;
use crate::prim::Prim;
use crate::token::{Token, cat, frozen};
use std::rc::Rc;

/// How deep formulas may lie in each other, which uses the stack of the program. The original allows
/// 255 open groups of all kinds; real formulas need fewer than 10.
const NESTED: usize = 60;
/// From this code on, a sign takes the family of `\fam`.
const VARIABLE: i32 = 0x7000;
/// A sign with this code stands for its active meaning.
const ACTIVE: i32 = 0x8000;
/// How many sizes the fonts for signs and for large signs must have.
const SIGN_PARAMS: usize = 22;
const LARGE_PARAMS: usize = 13;

const DISPLAY: u8 = 0;
const TEXT: u8 = 2;

fn half(x: Scaled) -> Scaled {
    super::mlist::half(x)
}

/// The kind of atom that a command makes of what follows it.
fn atom_of(prim: Prim) -> Option<Atom> {
    Some(match prim {
        Prim::MathOrd => Atom::Ord,
        Prim::MathOp => Atom::Op(Limits::ByStyle),
        Prim::MathBin => Atom::Bin,
        Prim::MathRel => Atom::Rel,
        Prim::MathOpen => Atom::Open,
        Prim::MathClose => Atom::Close,
        Prim::MathPunct => Atom::Punct,
        Prim::MathInner => Atom::Inner,
        Prim::Underline => Atom::Under,
        Prim::Overline => Atom::Over,
        _ => return None,
    })
}

impl Machine<'_> {
    pub fn is_math(&self) -> bool {
        self.cur.mode == Mode::Math
    }

    fn push_math(&mut self, group: Group) -> Run<()> {
        let deep = self.outer.iter().filter(|l| l.mode == Mode::Math).count();
        if deep >= NESTED {
            return Err(Stop::Limit("formulas in each other"));
        }
        self.push_nest(Mode::Math, true)?;
        self.values.open(group)
    }

    /// `$` in a paragraph or a horizontal box.
    pub fn begin_math(&mut self) -> Run<()> {
        self.next()?;
        if self.now.is_sign(cat::MATH) && !self.cur.inner {
            return self.begin_display();
        }
        self.back_input()?;
        self.push_math(Group::MathShift)?;
        self.values.set_int(at::FAM, -1, false);
        self.begin_everything(at::EVERYMATH)
    }

    fn begin_display(&mut self) -> Run<()> {
        let size = if self.cur.nodes.is_empty() {
            self.pop_nest();
            -MAX_DIMEN
        } else {
            let last = self.break_paragraph(true)?;
            last.map_or(-MAX_DIMEN, |b| self.visible_width(&b))
        };
        let line = self.vertical_list().lines.saturating_add(2);
        let (indent, width) = self.lines().of(line);
        self.push_math(Group::MathShift)?;
        self.cur.inner = false;
        let values = &mut self.values;
        values.set_int(at::FAM, -1, false);
        values.set_int(at::PREDISPLAYDIRECTION, 0, false);
        values.set_dimen(at::PREDISPLAYSIZE, size, false);
        values.set_dimen(at::DISPLAYWIDTH, width, false);
        values.set_dimen(at::DISPLAYINDENT, indent, false);
        self.begin_everything(at::EVERYDISPLAY)?;
        if self.outer.len() == 1 {
            self.build_page()?;
        }
        Ok(())
    }

    /// How far the letters of the line before a display reach, and a little more.
    fn visible_width(&self, line: &BoxNode) -> Scaled {
        let quad = self.font(self.font_number()).param(6);
        let mut now = line.shift.wrapping_add(quad.wrapping_mul(2));
        let mut width = -MAX_DIMEN;
        for node in &line.list {
            let mut seen = matches!(
                node,
                Node::Char(..) | Node::Ligature(_) | Node::Box(_) | Node::Rule(_)
            );
            let size = match node {
                Node::Rule(r) => r.width,
                Node::Glue(g, kind) => {
                    let changes = match line.sign {
                        Sign::Stretching => g.stretch_order == line.order && g.stretch != 0,
                        Sign::Shrinking => g.shrink_order == line.order && g.shrink != 0,
                        Sign::Normal => false,
                    };
                    if changes {
                        now = MAX_DIMEN;
                    }
                    seen = matches!(kind, GlueKind::Leaders(..));
                    g.width
                }
                node => self.node_width(node),
            };
            if now < MAX_DIMEN {
                now = now.wrapping_add(size);
                if seen {
                    width = now;
                }
            } else if seen {
                return MAX_DIMEN;
            }
        }
        width
    }

    /// Something that only a formula can hold came outside one, or the other way round.
    pub fn missing_dollar(&mut self) -> Run<()> {
        self.back_input()?;
        self.back(Token::sign(cat::MATH, '$'))?;
        self.error("Missing $ inserted")
    }

    fn family(&self, code: i32) -> u8 {
        let given = u8::try_from(self.values.int(at::FAM)).ok();
        match given.filter(|f| *f < 16 && code >= VARIABLE) {
            Some(family) => family,
            None => ((code >> 8) & 15) as u8,
        }
    }

    fn field(&self, code: i32) -> Field {
        Field::Char(self.family(code), char::from((code & 255) as u8))
    }

    /// Puts an active sign into the input as what it stands for.
    fn use_active(&mut self, sign: char) -> Run<()> {
        let cs = self.names.active(sign);
        self.tok = Token::control(cs);
        self.now = self.values.cs(cs);
        self.blocked = false;
        while self.now.is_expandable() {
            self.expand()?;
            self.next()?;
        }
        self.back_input()
    }

    /// The code of a letter, or its atom if it is beyond the 256 signs that have codes of TeX.
    fn letter_code(&self, sign: char) -> Result<i32, Node> {
        let n = u32::from(sign);
        let code = self.values.code(Code::Math, n);
        if n >= 256 && u32::try_from(code) == Ok(n) {
            return Err(Noad::node(Atom::Ord, Field::Char(0, sign)));
        }
        Ok(code)
    }

    fn math_letter(&mut self, sign: char) -> Run<()> {
        match self.letter_code(sign) {
            Ok(ACTIVE..) => self.use_active(sign),
            Ok(code) => self.math_sign(code),
            Err(node) => self.append(node),
        }
    }

    fn math_sign(&mut self, code: i32) -> Run<()> {
        let atom = match code >> 12 {
            1 => Atom::Op(Limits::ByStyle),
            2 => Atom::Bin,
            3 => Atom::Rel,
            4 => Atom::Open,
            5 => Atom::Close,
            6 => Atom::Punct,
            _ => Atom::Ord,
        };
        self.append(Noad::node(atom, self.field(code)))
    }

    fn scan_math_code(&mut self) -> Run<i32> {
        let n = self.scan_int()?;
        if (0..ACTIVE).contains(&n) {
            return Ok(n);
        }
        self.error(&format!("Bad mathchar ({n})"))?;
        Ok(0)
    }

    fn scan_delimiter_code(&mut self) -> Run<i32> {
        let n = self.scan_int()?;
        if (0..1 << 27).contains(&n) {
            return Ok(n);
        }
        self.error(&format!("Bad delimiter code ({n})"))?;
        Ok(0)
    }

    /// Reads a sign or a group into a part of the atom that was added last.
    fn scan_field(&mut self, place: Place) -> Run<()> {
        loop {
            self.next_not_space_or_relax()?;
            let sign = match self.now {
                Meaning::Sign(cat::LETTER | cat::OTHER, c) => Some(c),
                Meaning::Char(c) => char::from_u32(c),
                Meaning::Prim(Prim::Char) => Some(self.scan_letter()?),
                _ => None,
            };
            let field = match (sign, &self.now) {
                (Some(sign), _) => match self.letter_code(sign) {
                    Ok(ACTIVE..) => {
                        self.use_active(sign)?;
                        continue;
                    }
                    Ok(code) => self.field(code),
                    Err(_) => Field::Char(0, sign),
                },
                (_, Meaning::Prim(Prim::MathChar)) => {
                    let code = self.scan_math_code()?;
                    self.field(code)
                }
                (_, Meaning::MathChar(c)) => self.field(i32::try_from(*c).unwrap_or(0)),
                (_, Meaning::Prim(Prim::Delimiter)) => {
                    let code = self.scan_delimiter_code()? >> 12;
                    self.field(code)
                }
                _ => {
                    self.back_input()?;
                    self.scan_left_brace()?;
                    self.pending.push(Pending::Field(place));
                    return self.push_math(Group::Math);
                }
            };
            self.set_field(place, field);
            return Ok(());
        }
    }

    fn set_field(&mut self, place: Place, field: Field) {
        if let Some(Node::Noad(noad)) = self.cur.nodes.last_mut() {
            *match place {
                Place::Nucleus => &mut noad.nucleus,
                Place::Sup => &mut noad.sup,
                Place::Sub => &mut noad.sub,
            } = field;
        }
    }

    fn atom_with_field(&mut self, atom: Atom) -> Run<()> {
        self.append(Noad::node(atom, Field::Empty))?;
        self.scan_field(Place::Nucleus)
    }

    /// `{` in a formula
    pub fn begin_math_group(&mut self) -> Run<()> {
        self.append(Noad::node(Atom::Ord, Field::Empty))?;
        self.back_input()?;
        self.scan_field(Place::Nucleus)
    }

    /// The end of a group that is a part of an atom.
    pub fn end_math_group(&mut self) -> Run<()> {
        self.end_level()?;
        let Some(Pending::Field(place)) = self.pending.pop() else {
            return Ok(());
        };
        let mut list = self.end_math_list(None);
        if list.len() == 1
            && let Some(Node::Noad(noad)) = list.first_mut()
        {
            if matches!(noad.atom, Atom::Ord) && noad.has_no_scripts() {
                let nucleus = std::mem::take(&mut noad.nucleus);
                self.set_field(place, nucleus);
                return Ok(());
            }
            let outer = self.cur.nodes.last();
            let in_ord = matches!(outer, Some(Node::Noad(n)) if matches!(n.atom, Atom::Ord));
            if matches!(noad.atom, Atom::Accent(..)) && place == Place::Nucleus && in_ord {
                self.cur.nodes.pop();
                self.cur.nodes.append(&mut list);
                return Ok(());
            }
        }
        self.set_field(place, Field::List(list));
        Ok(())
    }

    /// Takes the finished list of a formula, with `\right` at its end, and leaves it.
    fn end_math_list(&mut self, end: Option<Node>) -> Vec<Node> {
        let list = std::mem::take(&mut self.cur.nodes);
        let bracket = self.cur.bracket;
        let fraction = self.cur.fraction.take();
        self.pop_nest();
        let mut out = match fraction {
            None => list,
            Some(mut fraction) => {
                fraction.below = list;
                let mut before = Vec::new();
                if end.is_some() {
                    before = std::mem::take(&mut fraction.above);
                    let from = bracket.map_or(0, |b| b + 1).min(before.len());
                    fraction.above = before.split_off(from);
                }
                before.push(Noad::node(Atom::Fraction(fraction), Field::Empty));
                before
            }
        };
        out.extend(end);
        out
    }

    /// `^` and `_`
    fn scripts(&mut self, place: Place) -> Run<()> {
        let taken = match self.cur.nodes.last() {
            Some(Node::Noad(n)) if !n.is_bracket() => Some(if place == Place::Sup {
                !n.sup.is_empty()
            } else {
                !n.sub.is_empty()
            }),
            _ => None,
        };
        if taken != Some(false) {
            self.append(Noad::node(Atom::Ord, Field::Empty))?;
        }
        if taken == Some(true) {
            self.error(if place == Place::Sup {
                "Double superscript"
            } else {
                "Double subscript"
            })?;
        }
        self.scan_field(place)
    }

    /// The code of a bracket.
    fn scan_bracket(&mut self) -> Run<u32> {
        self.next_not_space_or_relax()?;
        let code = match self.now {
            Meaning::Sign(cat::LETTER | cat::OTHER, c) => {
                self.values.code(Code::Delimiter, u32::from(c))
            }
            Meaning::Prim(Prim::Delimiter) => self.scan_delimiter_code()?,
            _ => -1,
        };
        if let Ok(code) = u32::try_from(code) {
            return Ok(code & 0x00FF_FFFF);
        }
        self.back_with_error("Missing delimiter (. inserted)")?;
        Ok(0)
    }

    /// `\over` and its relatives
    fn begin_fraction(&mut self, prim: Prim) -> Run<()> {
        let brackets = matches!(
            prim,
            Prim::AboveWithDelims | Prim::OverWithDelims | Prim::AtopWithDelims
        );
        let twice = self.cur.fraction.is_some();
        if !twice {
            self.cur.fraction = Some(Box::new(Fraction {
                line: None,
                above: std::mem::take(&mut self.cur.nodes),
                below: Vec::new(),
                left: 0,
                right: 0,
            }));
        }
        let (mut left, mut right) = (0, 0);
        if brackets {
            left = self.scan_bracket()?;
            right = self.scan_bracket()?;
        }
        let line = match prim {
            Prim::Above | Prim::AboveWithDelims => Some(self.scan_dimen()?),
            Prim::Atop | Prim::AtopWithDelims => Some(0),
            _ => None,
        };
        if twice {
            return self.error("Ambiguous; you need another { and }");
        }
        if let Some(f) = &mut self.cur.fraction {
            (f.left, f.right, f.line) = (left, right, line);
        }
        Ok(())
    }

    /// `\left`, `\middle` and `\right`
    fn bracket(&mut self, prim: Prim) -> Run<()> {
        if prim != Prim::Left && self.values.group() != Some(Group::MathLeft) {
            if self.values.group() != Some(Group::MathShift) {
                return self.off_save();
            }
            self.scan_bracket()?;
            let name = format!("{}{}", self.escape(), prim.name());
            return self.error(&format!("Extra {name}"));
        }
        let code = self.scan_bracket()?;
        let atom = match prim {
            Prim::Left => Atom::Left(code),
            Prim::Middle => Atom::Middle(code),
            _ => Atom::Right(code),
        };
        let node = Noad::node(atom, Field::Empty);
        let list = if prim == Prim::Left {
            vec![node]
        } else {
            let list = self.end_math_list(Some(node));
            self.end_level()?;
            list
        };
        if prim == Prim::Right {
            return self.append(Noad::node(Atom::Inner, Field::List(list)));
        }
        self.push_math(Group::MathLeft)?;
        self.cur.bracket = Some(list.len() - 1);
        self.cur.nodes = list;
        Ok(())
    }

    fn math_accent(&mut self, prim: Prim) -> Run<()> {
        if prim == Prim::Accent {
            let escape = self.escape();
            self.error(&format!(
                "Please use {escape}mathaccent for accents in math mode"
            ))?;
        }
        let code = self.scan_math_code()?;
        let Field::Char(family, sign) = self.field(code) else {
            return Ok(());
        };
        self.atom_with_field(Atom::Accent(family, sign))
    }

    /// `\mathchoice`
    fn begin_choice(&mut self, part: u8) -> Run<()> {
        self.pending.push(Pending::Choice(part));
        self.push_math(Group::MathChoice)?;
        self.scan_left_brace()
    }

    /// The end of one of the four parts of `\mathchoice`.
    pub fn end_choice(&mut self) -> Run<()> {
        self.end_level()?;
        let list = self.end_math_list(None);
        let Some(Pending::Choice(part)) = self.pending.pop() else {
            return Ok(());
        };
        if let Some(Node::Choice(lists)) = self.cur.nodes.last_mut() {
            lists[usize::from(part)] = list;
        }
        if part < 3 {
            return self.begin_choice(part + 1);
        }
        Ok(())
    }

    /// The end of `\vcenter`.
    pub fn end_vcenter(&mut self) -> Run<()> {
        self.end_paragraph()?;
        self.end_level()?;
        let Some(Pending::Box(_, spec)) = self.pending.pop() else {
            return Ok(());
        };
        let list = self.pop_nest();
        let b = self.vpack(list, spec, MAX_DIMEN)?;
        self.append(Noad::node(Atom::VCenter, Field::Box(Rc::new(b))))
    }

    fn style_node(&mut self, style: u8) -> Run<()> {
        self.append(Node::Style(style))
    }

    /// `\limits` and its relatives
    fn set_limits(&mut self, prim: Prim) -> Run<()> {
        let limits = match prim {
            Prim::Limits => Limits::Above,
            Prim::NoLimits => Limits::Beside,
            _ => Limits::ByStyle,
        };
        match self.cur.nodes.last_mut() {
            Some(Node::Noad(n)) if matches!(n.atom, Atom::Op(_)) => {
                n.atom = Atom::Op(limits);
                Ok(())
            }
            _ => self.error("Limit controls must follow a math operator"),
        }
    }

    /// The commands that mean something in formulas only, or something else there. True if this
    /// was one.
    pub fn build_math(&mut self, prim: Prim) -> Run<bool> {
        if !self.is_math() {
            if prim.needs_math() {
                self.missing_dollar()?;
                return Ok(true);
            }
            if prim == Prim::EqNo || prim == Prim::LeqNo {
                self.illegal_case()?;
                return Ok(true);
            }
            return Ok(false);
        }
        if let Some(atom) = atom_of(prim) {
            self.atom_with_field(atom)?;
            return Ok(true);
        }
        match prim {
            Prim::Char => {
                let sign = self.scan_letter()?;
                self.math_letter(sign)?;
            }
            Prim::MathChar => {
                let code = self.scan_math_code()?;
                self.math_sign(code)?;
            }
            Prim::Delimiter => {
                let code = self.scan_delimiter_code()? >> 12;
                self.math_sign(code)?;
            }
            Prim::DisplayLimits | Prim::Limits | Prim::NoLimits => self.set_limits(prim)?,
            Prim::Radical => {
                let code = self.scan_delimiter_code()? & 0x00FF_FFFF;
                self.atom_with_field(Atom::Radical(u32::try_from(code).unwrap_or(0)))?;
            }
            Prim::MathAccent | Prim::Accent => self.math_accent(prim)?,
            Prim::VCenter => {
                self.scan_spec(Group::VCenter, Purpose::Append(0))?;
                self.normal_paragraph();
                self.push_nest(Mode::Vertical, true)?;
                self.begin_everything(at::EVERYVBOX)?;
            }
            Prim::DisplayStyle => self.style_node(DISPLAY)?,
            Prim::TextStyle => self.style_node(TEXT)?,
            Prim::ScriptStyle => self.style_node(4)?,
            Prim::ScriptScriptStyle => self.style_node(6)?,
            Prim::NonScript => {
                self.append(Node::Glue(Glue::default(), GlueKind::NonScript))?;
            }
            Prim::MathChoice => {
                self.append(Node::Choice(Box::default()))?;
                self.begin_choice(0)?;
            }
            Prim::Above
            | Prim::Over
            | Prim::Atop
            | Prim::AboveWithDelims
            | Prim::OverWithDelims
            | Prim::AtopWithDelims => self.begin_fraction(prim)?,
            Prim::Left | Prim::Middle | Prim::Right => self.bracket(prim)?,
            Prim::MSkip => {
                let glue = self.scan_glue(true)?;
                self.append(Node::Glue(glue, GlueKind::Mu))?;
            }
            Prim::MKern => {
                let size = self.scan_mu()?;
                self.append(Node::Kern(size, KernKind::Mu))?;
            }
            Prim::Slash => self.append(Node::Kern(0, KernKind::Font))?,
            Prim::EqNo | Prim::LeqNo => self.begin_number(prim == Prim::LeqNo)?,
            Prim::HAlign => {
                if self.cur.inner {
                    self.illegal_case()?;
                } else if self.values.group() == Some(Group::MathShift) {
                    self.begin_align(prim)?;
                } else {
                    self.off_save()?;
                }
            }
            Prim::VAlign | Prim::Par => self.missing_dollar()?,
            p if p.needs_vertical() => self.missing_dollar()?,
            Prim::MoveLeft | Prim::MoveRight | Prim::SetLanguage => self.illegal_case()?,
            Prim::NoBoundary => {}
            Prim::Indent => {
                if let Node::Box(b) = self.indentation() {
                    self.append_math_box(b)?;
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// The signs and braces that mean something else in a formula.
    pub fn math_token(&mut self, kind: u8, sign: char) -> Run<()> {
        match kind {
            cat::BEGIN => self.begin_math_group(),
            cat::MATH if self.values.group() == Some(Group::MathShift) => self.end_math(),
            cat::MATH => self.off_save(),
            cat::SUP => self.scripts(Place::Sup),
            cat::SUB => self.scripts(Place::Sub),
            _ => self.math_letter(sign),
        }
    }

    pub fn math_given(&mut self, code: u32) -> Run<()> {
        self.math_sign(i32::try_from(code).unwrap_or(0))
    }

    /// `\eqno` and `\leqno`
    fn begin_number(&mut self, left: bool) -> Run<()> {
        if self.cur.inner {
            return self.illegal_case();
        }
        if self.values.group() != Some(Group::MathShift) {
            return self.off_save();
        }
        self.pending.push(Pending::Number(left));
        self.push_math(Group::MathShift)?;
        self.values.set_int(at::FAM, -1, false);
        self.begin_everything(at::EVERYMATH)
    }

    fn math_font(&self, family: u32) -> &Font {
        let id = self.values.int(at::FAMILIES + family);
        self.font(u16::try_from(id).unwrap_or(0))
    }

    /// Whether the fonts of the families 2 and 3 have the sizes that formulas need. If not, the
    /// formula is thrown away.
    fn has_math_fonts(&mut self) -> Run<bool> {
        for (family, least, what) in [(2, SIGN_PARAMS, "symbol"), (3, LARGE_PARAMS, "extension")] {
            if (0..3).any(|size| self.math_font(family + 16 * size).params.len() < least) {
                self.error(&format!("Math formula deleted: Insufficient {what} fonts"))?;
                self.cur.nodes.clear();
                self.cur.fraction = None;
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn end_dollars(&mut self) -> Run<()> {
        self.next_expanded()?;
        if self.now.is_sign(cat::MATH) {
            return Ok(());
        }
        self.back_with_error("Display math should end with $$")
    }

    /// `$` at the end of a formula.
    fn end_math(&mut self) -> Run<()> {
        let mut good = self.has_math_fonts()?;
        let was_display = !self.cur.inner;
        let list = self.end_math_list(None);
        if self.is_math() && !was_display {
            self.end_dollars()?;
            let text = self.set_math(list, TEXT, false)?;
            let b = self.hpack(text, Spec::NATURAL, None)?;
            self.end_level()?;
            let left = matches!(self.pending.pop(), Some(Pending::Number(true)));
            good = self.has_math_fonts()?;
            let list = self.end_math_list(None);
            return self.end_display(list, Some((b, left)), good);
        }
        if was_display {
            self.end_dollars()?;
            return self.end_display(list, None, good);
        }
        let around = self.values.dimen(at::MATHSURROUND);
        self.append(Node::Math(around, false))?;
        let penalties = !self.cur.inner;
        let mut list = self.set_math(list, TEXT, penalties)?;
        self.cur.nodes.append(&mut list);
        self.append(Node::Math(around, true))?;
        self.cur.factor = 1000;
        self.end_level()
    }

    /// Puts a display into the vertical list, with its number.
    fn end_display(
        &mut self,
        list: Vec<Node>,
        number: Option<(BoxNode, bool)>,
        good: bool,
    ) -> Run<()> {
        let list = self.set_math(list, DISPLAY, false)?;
        let mut moved = Vec::new();
        let mut b = self.hpack(list, Spec::NATURAL, Some(&mut moved))?;
        let totals = Totals::of(&b.list);
        let line = self.values.dimen(at::DISPLAYWIDTH);
        let indent = self.values.dimen(at::DISPLAYINDENT);
        let (mut width, mut taken) = (0, 0);
        if let Some((n, _)) = &number
            && good
        {
            width = n.width;
            taken = width.wrapping_add(self.math_font(2).param(6));
        }
        if b.width.wrapping_add(taken) > line {
            let (shrink, order) = totals.shrink();
            let fits = order > 0 || b.width.wrapping_sub(shrink).wrapping_add(taken) <= line;
            if width != 0 && fits {
                b = self.hpack(b.list, Spec::Exactly(line.wrapping_sub(taken)), None)?;
            } else {
                width = 0;
                if b.width > line {
                    b = self.hpack(b.list, Spec::Exactly(line), None)?;
                }
            }
        }
        b.display = true;
        let mut number = number;
        if let Some((n, _)) = &mut number {
            n.display = true;
        }
        let size = b.width;
        let mut before = half(line.wrapping_sub(size));
        if width > 0 && before < width.wrapping_mul(2) {
            before = half(line.wrapping_sub(size).wrapping_sub(width));
            if matches!(b.list.first(), Some(Node::Glue(..))) {
                before = 0;
            }
        }
        let penalty = self.values.int(at::PREDISPLAYPENALTY);
        self.append(Node::Penalty(penalty))?;
        let left = matches!(number, Some((_, true)));
        let near = before.wrapping_add(indent) <= self.values.dimen(at::PREDISPLAYSIZE);
        let (above, mut below) = if near || left {
            (at::ABOVEDISPLAYSKIP, Some(at::BELOWDISPLAYSKIP))
        } else {
            (at::ABOVEDISPLAYSHORTSKIP, Some(at::BELOWDISPLAYSHORTSKIP))
        };
        let mut number = number.map(|n| n.0);
        if left && width == 0 {
            if let Some(mut n) = number.take() {
                n.shift = indent;
                self.append_to_vlist(Node::Box(Rc::new(n)))?;
            }
            self.append(Node::Penalty(10_000))?;
        } else {
            self.append(self.param_glue(above))?;
        }
        if width != 0
            && let Some(n) = number.take()
        {
            let space = line
                .wrapping_sub(size)
                .wrapping_sub(width)
                .wrapping_sub(before);
            let space = Node::Kern(space, KernKind::Font);
            let (b_node, n_node) = (Node::Box(Rc::new(b)), Node::Box(Rc::new(n)));
            let list = if left {
                before = 0;
                vec![n_node, space, b_node]
            } else {
                vec![b_node, space, n_node]
            };
            b = self.hpack(list, Spec::NATURAL, None)?;
        }
        b.shift = indent.wrapping_add(before);
        self.append_to_vlist(Node::Box(Rc::new(b)))?;
        if let Some(mut n) = number {
            self.append(Node::Penalty(10_000))?;
            n.shift = indent.wrapping_add(line).wrapping_sub(n.width);
            self.append_to_vlist(Node::Box(Rc::new(n)))?;
            below = None;
        }
        self.cur.nodes.append(&mut moved);
        let penalty = self.values.int(at::POSTDISPLAYPENALTY);
        self.append(Node::Penalty(penalty))?;
        if let Some(below) = below {
            self.append(self.param_glue(below))?;
        }
        self.resume_paragraph()
    }

    /// Goes on with the paragraph after a display.
    fn resume_paragraph(&mut self) -> Run<()> {
        self.end_level()?;
        let list = self.vertical_list();
        list.lines = list.lines.saturating_add(3);
        self.push_nest(Mode::Horizontal, false)?;
        let language = self.language();
        self.cur.language = language.number;
        self.cur.first_language = language;
        self.optional_space()?;
        if self.outer.len() == 1 {
            self.build_page()?;
        }
        Ok(())
    }

    /// A table as a display: its rows are there, and the formula ends.
    pub fn end_display_align(&mut self, mut rows: Vec<Node>, depth: Scaled) -> Run<()> {
        self.do_assignments()?;
        if self.now.is_sign(cat::MATH) {
            self.end_dollars()?;
        } else {
            self.back_with_error("Missing $$ inserted")?;
        }
        self.pop_nest();
        let penalty = self.values.int(at::PREDISPLAYPENALTY);
        self.append(Node::Penalty(penalty))?;
        self.append(self.param_glue(at::ABOVEDISPLAYSKIP))?;
        self.cur.nodes.append(&mut rows);
        let penalty = self.values.int(at::POSTDISPLAYPENALTY);
        self.append(Node::Penalty(penalty))?;
        self.append(self.param_glue(at::BELOWDISPLAYSKIP))?;
        self.cur.depth = depth;
        self.resume_paragraph()
    }

    /// `\halign` must be alone in its display.
    pub fn check_display_align(&mut self) -> Run<()> {
        if self.is_math() && !(self.cur.nodes.is_empty() && self.cur.fraction.is_none()) {
            let escape = self.escape();
            self.error(&format!("Improper {escape}halign inside $$'s"))?;
            self.cur.nodes.clear();
            self.cur.fraction = None;
        }
        Ok(())
    }

    /// Puts a box into a formula.
    pub fn append_math_box(&mut self, b: Rc<BoxNode>) -> Run<()> {
        self.append(Noad::node(Atom::Ord, Field::Box(b)))
    }

    /// Closes what is open with `\right.`
    pub fn missing_right(&mut self) -> Run<()> {
        self.back_input()?;
        let right = [Token::control(frozen::RIGHT), Token::sign(cat::OTHER, '.')];
        self.push_list(Rc::from(right))?;
        let escape = self.escape();
        self.error(&format!("Missing {escape}right. inserted"))
    }

    fn scan_mu(&mut self) -> Run<Scaled> {
        Ok(self.scan_size(true, false, None)?.0)
    }

    /// The space of a name such as `\thinmuskip`.
    pub fn mu_param(&self, index: u32) -> Glue {
        self.values.glue(Kind::Mu, index)
    }
}
