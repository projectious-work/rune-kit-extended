//! The expressions of e-TeX: `\numexpr`, `\dimexpr`, `\glueexpr` and `\muexpr`.

use crate::arith::{Glue, INFINITY, MAX_DIMEN, mult_and_add, round_fraction, round_quotient};
use crate::engine::Machine;
use crate::host::{Run, Stop};
use crate::meaning::Kind;
use crate::prim::Prim;

/// How deep brackets may lie in each other, which uses the stack of the program.
const NESTED: usize = 400;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Operator {
    None,
    Add,
    Subtract,
    Multiply,
    Divide,
}

/// Applies `f` to each part of a space.
fn each(g: Glue, f: impl Fn(i32) -> Option<i32>) -> Option<Glue> {
    Some(Glue {
        width: f(g.width)?,
        stretch: f(g.stretch)?,
        shrink: f(g.shrink)?,
        ..g
    })
}

/// Adds the changeable part of a space: the higher order of infinity wins.
fn add_part(a: (i32, u8), b: (i32, u8), most: i32) -> Option<(i32, u8)> {
    if a.1 == b.1 {
        return Some((mult_and_add(1, a.0, b.0, most)?, a.1));
    }
    Some(if (a.1 < b.1 && b.0 != 0) || a.0 == 0 {
        b
    } else {
        a
    })
}

pub(crate) fn add(a: Glue, b: Glue, most: i32) -> Option<Glue> {
    let stretch = add_part(
        (a.stretch, a.stretch_order),
        (b.stretch, b.stretch_order),
        most,
    )?;
    let shrink = add_part((a.shrink, a.shrink_order), (b.shrink, b.shrink_order), most)?;
    Some(Glue {
        width: mult_and_add(1, a.width, b.width, most)?,
        stretch: stretch.0,
        stretch_order: stretch.1,
        shrink: shrink.0,
        shrink_order: shrink.1,
    })
}

fn apply(operator: Operator, a: Glue, b: Glue, most: i32) -> Option<Glue> {
    match operator {
        Operator::None => Some(b),
        Operator::Add => add(a, b, most),
        Operator::Subtract => add(a, each(b, i32::checked_neg)?, most),
        Operator::Multiply => each(a, |x| mult_and_add(x, b.width, 0, most)),
        Operator::Divide => each(a, |x| round_quotient(x, b.width, most)),
    }
}

impl Machine<'_> {
    /// Reads an expression. Numbers and sizes come in `width`.
    pub fn scan_expression(&mut self, kind: Kind) -> Run<Glue> {
        let mut overflow = false;
        let value = self.sum(kind, false, &mut overflow)?;
        if overflow {
            self.error("Arithmetic overflow")?;
            return Ok(Glue::default());
        }
        Ok(value)
    }

    fn factor(&mut self, kind: Kind, overflow: &mut bool) -> Run<Glue> {
        self.next_not_space()?;
        if self.tok.is_other('(') {
            return self.sum(kind, true, overflow);
        }
        self.back_input()?;
        let width = match kind {
            Kind::Int => self.scan_int()?,
            Kind::Dimen => self.scan_dimen()?,
            _ => return self.scan_glue(kind == Kind::Mu),
        };
        Ok(Glue {
            width,
            ..Glue::default()
        })
    }

    fn operator(&mut self, inner: bool) -> Run<Operator> {
        self.next_not_space()?;
        for (sign, operator) in [
            ('+', Operator::Add),
            ('-', Operator::Subtract),
            ('*', Operator::Multiply),
            ('/', Operator::Divide),
        ] {
            if self.tok.is_other(sign) {
                return Ok(operator);
            }
        }
        if inner {
            if !self.tok.is_other(')') {
                self.error("Missing ) inserted for expression")?;
                self.back_input()?;
            }
        } else if self.blocked || !self.now.is(Prim::Relax) {
            self.back_input()?;
        }
        Ok(Operator::None)
    }

    fn sum(&mut self, kind: Kind, inner: bool, overflow: &mut bool) -> Run<Glue> {
        if self.nested >= NESTED {
            return Err(Stop::Limit("brackets in each other"));
        }
        self.nested += 1;
        let most = if kind == Kind::Int {
            INFINITY
        } else {
            MAX_DIMEN
        };
        let mut total = Glue::default();
        let mut adding = Operator::None;
        loop {
            let mut term = self.factor(kind, overflow)?;
            let mut next = self.operator(inner)?;
            while matches!(next, Operator::Multiply | Operator::Divide) {
                let mut operator = next;
                let mut by = self.factor(Kind::Int, overflow)?;
                next = self.operator(inner)?;
                // `a*b/c` is worked out at once, so that `a*b` may be large.
                if operator == Operator::Multiply && next == Operator::Divide {
                    let divisor = self.factor(Kind::Int, overflow)?;
                    let (n, d) = (by.width, divisor.width);
                    let scaled = each(term, |x| round_fraction(x, n, d, most));
                    next = self.operator(inner)?;
                    *overflow |= scaled.is_none();
                    term = scaled.unwrap_or_default();
                    operator = Operator::None;
                    by = term;
                }
                let result = apply(operator, term, by, most);
                *overflow |= result.is_none();
                term = result.unwrap_or_default();
            }
            let result = apply(adding, total, term, most);
            *overflow |= result.is_none();
            total = result.unwrap_or_default();
            adding = next;
            if next == Operator::None {
                self.nested -= 1;
                return Ok(total);
            }
        }
    }
}
