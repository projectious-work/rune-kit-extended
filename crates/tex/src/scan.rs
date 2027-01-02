//! Reads numbers, sizes, spaces and keywords.

use crate::arith::{
    Glue, INFINITY, MAX_DIMEN, Scaled, UNITY, mult_and_add, round_decimals, scaled_text, xn_over_d,
};
use crate::engine::{Machine, Mode, number};
use crate::host::{Run, Stop};
use crate::meaning::{Kind, Meaning};
use crate::node::Node;
use crate::param::at;
use crate::prim::Prim;
use crate::show::text_tokens;
use crate::token::{Token, Tokens, cat};

/// A value inside the engine.
#[derive(Clone, Debug)]
pub(crate) enum Value {
    Int(i32),
    Dimen(Scaled),
    Glue(Glue),
    Mu(Glue),
    Toks(Tokens),
}

const UNITS: [(&str, i32, i32); 9] = [
    ("in", 7227, 100),
    ("pc", 12, 1),
    ("cm", 7227, 254),
    ("mm", 7227, 2540),
    ("bp", 7227, 7200),
    ("dd", 1238, 1157),
    ("cc", 14_856, 1157),
    ("nd", 685, 642),
    ("nc", 1370, 107),
];

fn negated(g: Glue) -> Glue {
    Glue {
        width: -g.width,
        stretch: -g.stretch,
        shrink: -g.shrink,
        ..g
    }
}

/// The text of a size with its unit.
pub(crate) fn size_text(size: Scaled, order: u8, unit: &str) -> String {
    let unit = match order {
        0 => unit,
        1 => "fil",
        2 => "fill",
        _ => "filll",
    };
    format!("{}{unit}", scaled_text(size))
}

/// The text of a space, as `\the\parskip`.
pub(crate) fn glue_text(g: Glue, unit: &str) -> String {
    let mut out = size_text(g.width, 0, unit);
    if g.stretch != 0 {
        out.push_str(" plus ");
        out.push_str(&size_text(g.stretch, g.stretch_order, unit));
    }
    if g.shrink != 0 {
        out.push_str(" minus ");
        out.push_str(&size_text(g.shrink, g.shrink_order, unit));
    }
    out
}

impl Machine<'_> {
    /// `\the`
    pub fn the(&mut self) -> Run<Tokens> {
        self.next_expanded()?;
        if self.is_font() {
            self.back_input()?;
            let id = self.scan_font()?;
            return Ok(Tokens::from([Token::control(self.font(id).cs)]));
        }
        let now = self.now.clone();
        let text = match self.inner_value(&now)? {
            Some(Value::Toks(tokens)) => return Ok(tokens),
            Some(Value::Int(n)) => n.to_string(),
            Some(Value::Dimen(_)) if self.is_improper(&now) => "0".to_string(),
            Some(Value::Dimen(d)) => size_text(d, 0, "pt"),
            Some(Value::Glue(g)) => glue_text(g, "pt"),
            Some(Value::Mu(g)) => glue_text(g, "mu"),
            None => {
                self.cannot_use_after_the()?;
                "0".to_string()
            }
        };
        Ok(text_tokens(&text))
    }

    /// Whether the value does not exist in this mode, so that it is the number zero.
    fn is_improper(&self, now: &Meaning) -> bool {
        now.is(Prim::PrevDepth) && self.cur.mode != Mode::Vertical
            || now.is(Prim::SpaceFactor) && !self.is_horizontal()
    }

    fn cannot_use_after_the(&mut self) -> Run<()> {
        let what = self.meaning_text(&self.now, false);
        let escape = self.escape();
        self.error(&format!("You can't use `{what}' after {escape}the"))
    }

    /// The value of a command that has one; nothing for the others.
    pub fn inner_value(&mut self, meaning: &Meaning) -> Run<Option<Value>> {
        // `\count\count\count` asks for a value within a value.
        if self.nested >= self.limits.nested {
            return Err(Stop::Limit("values in each other"));
        }
        self.nested += 1;
        let value = self.inner_value_now(meaning);
        self.nested -= 1;
        value
    }

    fn inner_value_now(&mut self, meaning: &Meaning) -> Run<Option<Value>> {
        Ok(Some(match meaning {
            Meaning::Char(c) | Meaning::MathChar(c) => Value::Int(number(*c)),
            Meaning::Register(kind, index) => self.register_value(*kind, *index),
            Meaning::Prim(p) => return self.prim_value(*p),
            _ => return Ok(None),
        }))
    }

    /// The value of the token that was read, where a number or a size should be.
    fn number_value(&mut self) -> Run<Option<Value>> {
        if matches!(
            self.now,
            Meaning::Register(Kind::Toks, _) | Meaning::Prim(Prim::Toks)
        ) || self.is_font()
        {
            self.missing_number()?;
            return Ok(Some(Value::Dimen(0)));
        }
        let now = self.now.clone();
        self.inner_value(&now)
    }

    pub fn register_value(&self, kind: Kind, index: u32) -> Value {
        match kind {
            Kind::Int => Value::Int(self.values.int(index)),
            Kind::Dimen => Value::Dimen(self.values.dimen(index)),
            Kind::Glue => Value::Glue(self.values.glue(kind, index)),
            Kind::Mu => Value::Mu(self.values.glue(kind, index)),
            Kind::Toks => Value::Toks(self.values.toks(index).unwrap_or_else(|| Tokens::from([]))),
        }
    }

    /// The greatest number of a sign.
    pub fn last_sign(&self) -> u32 {
        if self.bytes { 255 } else { 0x0010_FFFF }
    }

    /// The sign that a parameter such as `\escapechar` names, if it is one.
    pub fn sign_at(&self, parameter: u32) -> Option<char> {
        let n = u32::try_from(self.values.int(parameter)).ok()?;
        char::from_u32(n).filter(|_| n <= self.last_sign())
    }

    /// The sign of a command such as `\catcode`.
    pub fn scan_sign_number(&mut self) -> Run<u32> {
        let n = self.scan_int()?;
        if let Some(c) = u32::try_from(n).ok().filter(|c| *c <= self.last_sign()) {
            return Ok(c);
        }
        self.error(&format!("Bad character code ({n})"))?;
        Ok(0)
    }

    fn prim_value(&mut self, prim: Prim) -> Run<Option<Value>> {
        if let Some(code) = Self::code_table(prim) {
            let sign = self.scan_sign_number()?;
            return Ok(Some(Value::Int(self.values.code(code, sign))));
        }
        let value = match prim {
            Prim::Count | Prim::Dimen | Prim::Skip | Prim::MuSkip | Prim::Toks => {
                let (kind, index) = self.register_place(prim)?;
                self.register_value(kind, index)
            }
            Prim::NumExpr => Value::Int(self.scan_expression(Kind::Int)?.width),
            Prim::DimExpr => Value::Dimen(self.scan_expression(Kind::Dimen)?.width),
            Prim::GlueExpr => Value::Glue(self.scan_expression(Kind::Glue)?),
            Prim::MuExpr => Value::Mu(self.scan_expression(Kind::Mu)?),
            Prim::GlueToMu => Value::Mu(self.scan_glue(false)?),
            Prim::MuToGlue => Value::Glue(self.scan_glue(true)?),
            Prim::GlueStretch => Value::Dimen(self.scan_glue(false)?.stretch),
            Prim::GlueShrink => Value::Dimen(self.scan_glue(false)?.shrink),
            Prim::GlueStretchOrder => Value::Int(self.scan_glue(false)?.stretch_order.into()),
            Prim::GlueShrinkOrder => Value::Int(self.scan_glue(false)?.shrink_order.into()),
            Prim::InputLineNo => Value::Int(self.line_number()),
            Prim::BadnessOf => Value::Int(self.badness),
            Prim::InteractionMode => Value::Int(0),
            Prim::ETexVersion => Value::Int(2),
            Prim::PdfVersion => Value::Int(140),
            // Programs of the system never run.
            Prim::ShellEscape => Value::Int(0),
            Prim::CurrentGroupLevel => Value::Int(i32::from(self.values.level) - 1),
            Prim::CurrentGroupType => Value::Int(self.values.group().map_or(0, |g| g.number())),
            Prim::CurrentIfLevel => {
                Value::Int(i32::try_from(self.conditions.len()).unwrap_or(i32::MAX))
            }
            Prim::CurrentIfType => Value::Int(self.conditions.last().map_or(0, |c| {
                let n = c.kind.condition_number().unwrap_or(0);
                if c.unless { -n } else { n }
            })),
            Prim::CurrentIfBranch => Value::Int(self.conditions.last().map_or(0, |c| {
                use crate::condition::Limit;
                match c.limit {
                    Limit::Or | Limit::Else => 1,
                    Limit::Fi => -1,
                    Limit::If => 0,
                }
            })),
            p if self.pdf.number(p).is_some() => {
                let n = self.pdf.number(p).unwrap_or(0);
                // These two are sizes, but count as numbers.
                Value::Int(n)
            }
            p if p.font_code().is_some() => {
                let id = self.scan_font()?;
                let sign = self.scan_letter()?;
                Value::Int(self.font(id).code(p.font_code().unwrap_or(0), sign))
            }
            _ => return self.list_value(prim),
        };
        Ok(Some(value))
    }

    /// The values of fonts, boxes and the current list.
    fn list_value(&mut self, prim: Prim) -> Run<Option<Value>> {
        let value = match prim {
            Prim::Wd | Prim::Ht | Prim::Dp => {
                let n = self.scan_register()?;
                let b = self.values.get_box(n);
                Value::Dimen(b.map_or(0, |b| match prim {
                    Prim::Wd => b.width,
                    Prim::Ht => b.height,
                    _ => b.depth,
                }))
            }
            Prim::FontDimen => {
                let place = self.scan_font_dimen()?;
                Value::Dimen(place.map_or(0, |(id, n)| self.font(id).param(n)))
            }
            Prim::HyphenChar => {
                let id = self.scan_font()?;
                Value::Int(self.font(id).hyphen)
            }
            Prim::SkewChar => {
                let id = self.scan_font()?;
                Value::Int(self.font(id).skew)
            }
            Prim::FontCharWd | Prim::FontCharHt | Prim::FontCharDp | Prim::FontCharIc => {
                let id = self.scan_font()?;
                let sign = self.scan_letter()?;
                let size = self.extent(id, sign);
                Value::Dimen(match prim {
                    Prim::FontCharWd => size.width,
                    Prim::FontCharHt => size.height,
                    Prim::FontCharDp => size.depth,
                    _ => size.italic,
                })
            }
            Prim::PrevDepth if self.cur.mode == Mode::Vertical => Value::Dimen(self.cur.depth),
            Prim::SpaceFactor if self.is_horizontal() => Value::Int(self.cur.factor),
            Prim::PrevDepth | Prim::SpaceFactor => {
                let name = format!("{}{}", self.escape(), prim.name());
                self.error(&format!("Improper {name}"))?;
                Value::Dimen(0)
            }
            Prim::DeadCycles => Value::Int(self.page.dead_cycles),
            Prim::InsertPenalties => Value::Int(self.page.insert_penalties),
            p if self.page_size(p).is_some() => Value::Dimen(self.page_size(p).unwrap_or(0)),
            Prim::PrevGraf if self.cur.mode == Mode::None => Value::Int(0),
            Prim::PrevGraf => Value::Int(self.vertical_list().lines),
            Prim::LastSkip | Prim::LastKern | Prim::LastPenalty | Prim::LastNodeType => {
                self.last_value(prim)
            }
            Prim::ParShapeLength | Prim::ParShapeIndent | Prim::ParShapeDimen => {
                let n = self.scan_int()?;
                Value::Dimen(self.par_shape(prim, n))
            }
            p => {
                let Some((place, each)) = p.shape() else {
                    return Ok(None);
                };
                let shape = self.values.shape(place);
                let length = shape.as_ref().map_or(0, |s| s.len() / each);
                if place == 0 {
                    return Ok(Some(Value::Int(i32::try_from(length).unwrap_or(0))));
                }
                let n = usize::try_from(self.scan_int()?).unwrap_or(usize::MAX);
                Value::Int(match shape {
                    None => 0,
                    Some(_) if n == 0 => i32::try_from(length).unwrap_or(0),
                    Some(s) => s.get(n.min(length) - 1).copied().unwrap_or(0),
                })
            }
        };
        Ok(Some(value))
    }

    /// What `\lastskip` and its relatives give.
    fn last_value(&self, prim: Prim) -> Value {
        if self.is_on_page() && self.cur.nodes.is_empty() && self.cur.mode == Mode::Vertical {
            let last = self.page.last;
            return match prim {
                Prim::LastSkip => Value::Glue(last.glue.unwrap_or_default()),
                Prim::LastKern => Value::Dimen(last.kern),
                Prim::LastPenalty => Value::Int(last.penalty),
                _ => Value::Int(last.number),
            };
        }
        let last = if self.cur.mode == Mode::None {
            None
        } else {
            self.cur.nodes.last()
        };
        match (prim, last) {
            (Prim::LastSkip, Some(Node::Glue(g, _))) => Value::Glue(*g),
            (Prim::LastSkip, _) => Value::Glue(Glue::default()),
            (Prim::LastKern, Some(Node::Kern(w, _))) => Value::Dimen(*w),
            (Prim::LastKern, _) => Value::Dimen(0),
            (Prim::LastPenalty, Some(Node::Penalty(n))) => Value::Int(*n),
            (Prim::LastNodeType, Some(n)) => Value::Int(n.number()),
            (Prim::LastNodeType, None) => Value::Int(-1),
            _ => Value::Int(0),
        }
    }

    /// The length or the indentation of a line of `\parshape`.
    fn par_shape(&self, prim: Prim, n: i32) -> Scaled {
        let (Some(shape), Ok(n)) = (self.values.shape(0), usize::try_from(n)) else {
            return 0;
        };
        let Some(n) = n.checked_sub(1) else {
            return 0;
        };
        let (line, second) = match prim {
            Prim::ParShapeLength => (n, 1),
            Prim::ParShapeIndent => (n, 0),
            _ => (n / 2, n % 2),
        };
        let last = shape.len() / 2 - 1;
        shape.get(2 * line.min(last) + second).copied().unwrap_or(0)
    }

    /// Reads signs and spaces; whether the number after them is negative.
    fn scan_signs(&mut self) -> Run<bool> {
        let mut negative = false;
        loop {
            self.next_not_space()?;
            if self.tok.is_other('-') {
                negative = !negative;
            } else if !self.tok.is_other('+') {
                return Ok(negative);
            }
        }
    }

    pub fn optional_space(&mut self) -> Run<()> {
        self.next_expanded()?;
        if self.now.is_sign(cat::SPACE) {
            return Ok(());
        }
        self.back_input()
    }

    fn missing_number(&mut self) -> Run<()> {
        self.error("Missing number, treated as zero")?;
        self.back_input()
    }

    fn incompatible(&mut self) -> Run<()> {
        self.error("Incompatible glue units")
    }

    pub fn scan_int(&mut self) -> Run<i32> {
        let negative = self.scan_signs()?;
        let n = self.scan_unsigned()?;
        Ok(if negative { n.wrapping_neg() } else { n })
    }

    /// A whole number whose sign was read; its first token was read too.
    fn scan_unsigned(&mut self) -> Run<i32> {
        if self.tok.is_other('`') {
            return self.scan_sign_constant();
        }
        if let Some(value) = self.number_value()? {
            return Ok(match value {
                Value::Int(n) | Value::Dimen(n) => n,
                Value::Glue(g) => g.width,
                Value::Mu(g) => {
                    self.incompatible()?;
                    g.width
                }
                Value::Toks(_) => 0,
            });
        }
        let mut radix = 10;
        if self.tok.is_other('\'') || self.tok.is_other('"') {
            radix = if self.tok.is_other('"') { 16 } else { 8 };
            self.next_expanded()?;
        }
        self.scan_digits(radix)
    }

    fn scan_sign_constant(&mut self) -> Run<i32> {
        self.next()?;
        match self.now {
            Meaning::Sign(cat::BEGIN, _) if self.tok.as_control().is_none() => self.braces -= 1,
            Meaning::Sign(cat::END, _) if self.tok.as_control().is_none() => self.braces += 1,
            _ => {}
        }
        let sign = match (self.tok.as_sign(), self.tok.as_control()) {
            (Some((_, c)), _) => Some(c),
            (_, Some(cs)) => self.names.get(cs).and_then(crate::token::Name::single),
            _ => None,
        };
        let Some(sign) = sign else {
            self.error("Improper alphabetic constant")?;
            self.back_input()?;
            return Ok(i32::from(b'0'));
        };
        self.optional_space()?;
        Ok(number(u32::from(sign)))
    }

    fn digit(&self, radix: u32) -> Option<i32> {
        let (kind, c) = self.tok.as_sign()?;
        let fits = match c {
            '0'..='9' => kind == cat::OTHER,
            'A'..='F' => kind == cat::OTHER || kind == cat::LETTER,
            _ => false,
        };
        let digit = c.to_digit(radix).filter(|_| fits)?;
        i32::try_from(digit).ok()
    }

    fn scan_digits(&mut self, radix: u32) -> Run<i32> {
        let mut value = 0_i32;
        let mut any = false;
        let mut large = false;
        let base = i32::try_from(radix).unwrap_or(10);
        while let Some(digit) = self.digit(radix) {
            any = true;
            let next = value.checked_mul(base).and_then(|v| v.checked_add(digit));
            value = next.unwrap_or(INFINITY);
            if next.is_none() && !large {
                large = true;
                self.error("Number too big")?;
            }
            if large {
                value = INFINITY;
            }
            self.next_expanded()?;
        }
        if !any {
            self.missing_number()?;
        } else if !self.now.is_sign(cat::SPACE) {
            self.back_input()?;
        }
        Ok(value)
    }

    /// Whether a word follows, in letters of either case; if not, nothing was read.
    pub fn keyword(&mut self, word: &str) -> Run<bool> {
        let mut read: Vec<Token> = Vec::new();
        for want in word.chars() {
            loop {
                self.next_expanded()?;
                let sign = self.tok.as_sign().map(|(_, c)| c);
                if sign.is_some_and(|c| c == want || c == want.to_ascii_uppercase()) {
                    read.push(self.tok);
                    break;
                }
                if read.is_empty() && self.now.is_sign(cat::SPACE) {
                    continue;
                }
                self.back_input()?;
                if !read.is_empty() {
                    self.push_list(read.into())?;
                }
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub fn scan_dimen(&mut self) -> Run<Scaled> {
        Ok(self.scan_size(false, false, None)?.0)
    }

    /// A size, in the unit `mu` or a usual one; `fil` only if it may be infinite. `start` is the
    /// number before the unit, if it was read. Gives the order of infinity too.
    pub fn scan_size(&mut self, mu: bool, fil: bool, start: Option<i32>) -> Run<(Scaled, u8)> {
        let mut fraction = 0;
        let mut negative = false;
        let whole = if let Some(n) = start {
            n
        } else {
            negative = self.scan_signs()?;
            match self.number_value()? {
                Some(value) => match self.as_size(value, mu)? {
                    Ok(size) => return self.finish_size(size, negative),
                    Err(n) => n,
                },
                None => {
                    let (whole, part) = self.scan_decimal()?;
                    fraction = part;
                    whole
                }
            }
        };
        let (mut whole, mut fraction) = (whole, fraction);
        if whole < 0 {
            negative = !negative;
            whole = whole.wrapping_neg();
        }
        if fil && self.keyword("fil")? {
            let mut order = 1;
            while self.keyword("l")? {
                if order == 3 {
                    self.error("Illegal unit of measure (replaced by filll)")?;
                } else {
                    order += 1;
                }
            }
            let size = self.joined(whole, fraction)?;
            self.optional_space()?;
            return Ok((if negative { -size } else { size }, order));
        }
        if let Some(unit) = self.scan_inner_unit(mu)? {
            let part = xn_over_d(unit, fraction, UNITY).map_or(0, |p| p.0);
            let size = mult_and_add(whole, unit, part, MAX_DIMEN);
            let size = self.checked_size(size)?;
            return Ok((if negative { -size } else { size }, 0));
        }
        let size = if mu {
            if !self.keyword("mu")? {
                self.error("Illegal unit of measure (mu inserted)")?;
            }
            self.joined(whole, fraction)?
        } else {
            if self.keyword("true")? {
                let mag = self.magnification()?;
                if mag != 1000
                    && let Some((w, rest)) = xn_over_d(whole, 1000, mag)
                {
                    let part = (i64::from(1000) * i64::from(fraction)
                        + i64::from(UNITY) * i64::from(rest))
                        / i64::from(mag);
                    whole = w + i32::try_from(part / i64::from(UNITY)).unwrap_or(0);
                    fraction = i32::try_from(part % i64::from(UNITY)).unwrap_or(0);
                }
            }
            self.scan_unit(whole, fraction)?
        };
        self.optional_space()?;
        Ok((if negative { -size } else { size }, 0))
    }

    /// A value of the engine as a size, or as the number before a unit.
    fn as_size(&mut self, value: Value, mu: bool) -> Run<Result<Scaled, i32>> {
        Ok(match value {
            Value::Int(n) => Err(n),
            Value::Dimen(d) => {
                if mu {
                    self.incompatible()?;
                }
                Ok(d)
            }
            Value::Glue(g) | Value::Mu(g) => {
                if mu != matches!(value, Value::Mu(_)) {
                    self.incompatible()?;
                }
                Ok(g.width)
            }
            Value::Toks(_) => Ok(0),
        })
    }

    fn finish_size(&mut self, size: Scaled, negative: bool) -> Run<(Scaled, u8)> {
        let size = self.checked_size((size.unsigned_abs() < 1 << 30).then_some(size))?;
        Ok((if negative { -size } else { size }, 0))
    }

    fn checked_size(&mut self, size: Option<Scaled>) -> Run<Scaled> {
        if let Some(size) = size {
            return Ok(size);
        }
        self.error("Dimension too large")?;
        Ok(MAX_DIMEN)
    }

    /// Whole points and the part after the point as one size.
    fn joined(&mut self, whole: i32, fraction: Scaled) -> Run<Scaled> {
        let size = (whole < 0x4000).then(|| whole * UNITY + fraction);
        self.checked_size(size)
    }

    /// A number with digits after the point; its first token was read.
    fn scan_decimal(&mut self) -> Run<(i32, Scaled)> {
        let point = |t: Token| t.is_other('.') || t.is_other(',');
        let mut whole = 0;
        if !point(self.tok) {
            whole = self.scan_unsigned()?;
            self.next_expanded()?;
            if !point(self.tok) {
                self.back_input()?;
                return Ok((whole, 0));
            }
        }
        let mut digits = Vec::new();
        loop {
            self.next_expanded()?;
            let Some(digit) = self.digit(10) else {
                break;
            };
            if digits.len() < 17 {
                digits.push(u8::try_from(digit).unwrap_or(0));
            }
        }
        if !self.now.is_sign(cat::SPACE) {
            self.back_input()?;
        }
        Ok((whole, round_decimals(&digits)))
    }

    /// A register or `em` and `ex` as the unit.
    fn scan_inner_unit(&mut self, mu: bool) -> Run<Option<Scaled>> {
        self.next_not_space()?;
        if let Some(value) = self.number_value()? {
            return Ok(Some(match self.as_size(value, mu)? {
                Ok(size) | Err(size) => size,
            }));
        }
        self.back_input()?;
        if !mu {
            for (word, param) in [("em", 6), ("ex", 5)] {
                if self.keyword(word)? {
                    self.optional_space()?;
                    return Ok(Some(self.font(self.font_number()).param(param)));
                }
            }
        }
        Ok(None)
    }

    /// `\mag`, which must stay as it was when it was used first.
    fn magnification(&mut self) -> Run<i32> {
        let mut mag = self.values.int(at::MAG);
        if let Some(used) = self.magnified.filter(|used| *used != mag) {
            self.error(&format!(
                "Incompatible magnification ({mag});\n the previous value will be retained"
            ))?;
            mag = used;
            self.values.set_int(at::MAG, mag, true);
        }
        if !(1..=32_768).contains(&mag) {
            self.error("Illegal magnification has been changed to 1000")?;
            mag = 1000;
            self.values.set_int(at::MAG, mag, true);
        }
        self.magnified = Some(mag);
        Ok(mag)
    }

    fn scan_unit(&mut self, whole: i32, fraction: Scaled) -> Run<Scaled> {
        if self.keyword("pt")? {
            return self.joined(whole, fraction);
        }
        for (name, n, d) in UNITS {
            if !self.keyword(name)? {
                continue;
            }
            let Some((w, rest)) = xn_over_d(whole, n, d) else {
                return self.checked_size(None);
            };
            let part = (i64::from(n) * i64::from(fraction) + i64::from(UNITY) * i64::from(rest))
                / i64::from(d);
            let carry = i32::try_from(part / i64::from(UNITY)).unwrap_or(0);
            let part = i32::try_from(part % i64::from(UNITY)).unwrap_or(0);
            return self.joined(w + carry, part);
        }
        if self.keyword("sp")? {
            return self.checked_size((whole <= MAX_DIMEN).then_some(whole));
        }
        self.error("Illegal unit of measure (pt inserted)")?;
        self.joined(whole, fraction)
    }

    pub fn scan_glue(&mut self, mu: bool) -> Run<Glue> {
        let negative = self.scan_signs()?;
        let computed = self.now.is(Prim::GlueExpr);
        let mut width = match self.number_value()? {
            Some(Value::Glue(g)) if !mu => {
                self.nothing = !negative && !computed && g == Glue::default();
                return Ok(if negative { negated(g) } else { g });
            }
            Some(Value::Mu(g)) if mu => return Ok(if negative { negated(g) } else { g }),
            Some(Value::Int(n)) => self.scan_size(mu, false, Some(n))?.0,
            Some(value) => self.as_size(value, mu)?.unwrap_or_else(|n| n),
            None => {
                self.back_input()?;
                self.scan_size(mu, false, None)?.0
            }
        };
        self.nothing = false;
        if negative {
            width = -width;
        }
        let mut glue = Glue {
            width,
            ..Glue::default()
        };
        if self.keyword("plus")? {
            (glue.stretch, glue.stretch_order) = self.scan_size(mu, true, None)?;
        }
        if self.keyword("minus")? {
            (glue.shrink, glue.shrink_order) = self.scan_size(mu, true, None)?;
        }
        Ok(glue)
    }

    pub fn optional_equals(&mut self) -> Run<()> {
        self.next_not_space()?;
        if self.tok.is_other('=') {
            return Ok(());
        }
        self.back_input()
    }
}
