//! Conditions: `\if...`, `\else`, `\or` and `\fi`.

use crate::engine::{Code, Machine, Mode};
use crate::host::{Run, Stop};
use crate::input::Status;
use crate::meaning::{Kind, Meaning};
use crate::prim::Prim;
use crate::token::{Name, Token, cat, frozen};

/// Which ends of a part may come next.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Limit {
    /// The condition itself is still being read.
    If,
    Fi,
    Else,
    Or,
}

pub(crate) struct Condition {
    pub kind: Prim,
    pub limit: Limit,
    pub line: i32,
    pub unless: bool,
}

fn limit_of(prim: Prim) -> Limit {
    match prim {
        Prim::Or => Limit::Or,
        Prim::Else => Limit::Else,
        _ => Limit::Fi,
    }
}

impl Machine<'_> {
    pub fn incomplete_condition(&self) -> String {
        let (kind, line) = self
            .conditions
            .last()
            .map_or((Prim::If, 0), |c| (c.kind, c.line));
        let name = format!("{}{}", self.escape(), kind.name());
        format!("Incomplete {name}; all text was ignored after line {line}")
    }

    /// Skips to the next `\or`, `\else` or `\fi` of this condition and gives which one it was.
    fn skip(&mut self) -> Run<Prim> {
        let status = std::mem::replace(&mut self.status, Status::Skipping);
        let mut depth = 0_u32;
        let found = loop {
            self.run_through(|token, values| {
                token
                    .as_control()
                    .is_none_or(|cs| !values.is_of_condition(cs))
            });
            self.next()?;
            let Meaning::Prim(p) = self.now else {
                continue;
            };
            if p.is_condition() {
                depth += 1;
            } else if matches!(p, Prim::Fi | Prim::Else | Prim::Or) {
                if depth == 0 {
                    break p;
                }
                if p == Prim::Fi {
                    depth -= 1;
                }
            }
        };
        self.status = status;
        Ok(found)
    }

    /// `\or`, `\else` or `\fi` in the text that is used.
    pub fn end_part(&mut self, prim: Prim) -> Run<()> {
        let limit = self.conditions.last().map(|c| c.limit);
        if limit.is_none_or(|l| limit_of(prim) > l) {
            if limit == Some(Limit::If) {
                // The condition is not read to its end: `\ifnum 1=1\else`.
                let tok = self.tok;
                self.back(tok)?;
                return self.back(Token::control(frozen::RELAX));
            }
            return self.error(&format!("Extra {}{}", self.escape(), prim.name()));
        }
        let mut end = prim;
        while end != Prim::Fi {
            end = self.skip()?;
        }
        self.conditions.pop();
        Ok(())
    }

    /// A sign or the kind of a control sequence, for `\if` and `\ifcat`.
    fn sign_to_compare(&mut self) -> Run<(u32, u32)> {
        self.next_expanded()?;
        if self.blocked
            && let Some(Name::Active(c)) = self.tok.as_control().and_then(|c| self.names.get(c))
        {
            return Ok((u32::from(cat::ACTIVE), u32::from(*c)));
        }
        Ok(match self.now {
            Meaning::Sign(kind, c) => (u32::from(kind), u32::from(c)),
            _ => (0, 0x0011_0000),
        })
    }

    fn compare_numbers(&mut self, prim: Prim) -> Run<bool> {
        let size = matches!(prim, Prim::IfDim | Prim::IfPdfAbsDim);
        let absolute = matches!(prim, Prim::IfPdfAbsNum | Prim::IfPdfAbsDim);
        let left = if size {
            self.scan_dimen()?
        } else {
            self.scan_int()?
        };
        self.next_not_space()?;
        let relation = match self.tok.as_sign() {
            Some((cat::OTHER, c @ ('<' | '=' | '>'))) => c,
            _ => {
                let name = format!("{}{}", self.escape(), prim.name());
                self.error(&format!("Missing = inserted for {name}"))?;
                self.back_input()?;
                '='
            }
        };
        let right = if size {
            self.scan_dimen()?
        } else {
            self.scan_int()?
        };
        let (left, right) = if absolute {
            (left.saturating_abs(), right.saturating_abs())
        } else {
            (left, right)
        };
        Ok(match relation {
            '<' => left < right,
            '>' => left > right,
            _ => left == right,
        })
    }

    fn compare_meanings(&mut self) -> Run<bool> {
        let status = std::mem::replace(&mut self.status, Status::Normal);
        self.next()?;
        let left = (self.now.clone(), self.blocked);
        self.next()?;
        self.status = status;
        Ok(left.1 == self.blocked && left.0 == self.now)
    }

    fn named(&mut self) -> Run<bool> {
        let Some(word) = self.scan_name()? else {
            return Ok(false);
        };
        let known = self.names.find(&word).map(|cs| self.values.cs(cs));
        Ok(known.is_some_and(|m| m != Meaning::Undefined))
    }

    fn test(&mut self, prim: Prim) -> Run<bool> {
        Ok(match prim {
            Prim::If | Prim::IfCat => {
                let left = self.sign_to_compare()?;
                let right = self.sign_to_compare()?;
                if prim == Prim::If {
                    left.1 == right.1
                } else {
                    left.0 == right.0
                }
            }
            Prim::IfNum | Prim::IfDim | Prim::IfPdfAbsNum | Prim::IfPdfAbsDim => {
                self.compare_numbers(prim)?
            }
            Prim::IfOdd => self.scan_int()? % 2 != 0,
            Prim::IfTrue => true,
            Prim::IfVMode => self.cur.mode == Mode::Vertical,
            Prim::IfInner => self.cur.inner,
            Prim::IfHMode => self.cur.mode == Mode::Horizontal,
            Prim::IfMMode => self.cur.mode == Mode::Math,
            Prim::IfVoid | Prim::IfHBox | Prim::IfVBox => {
                let n = self.scan_register()?;
                match self.values.get_box(n) {
                    None => prim == Prim::IfVoid,
                    Some(b) => {
                        prim == if b.vertical {
                            Prim::IfVBox
                        } else {
                            Prim::IfHBox
                        }
                    }
                }
            }
            Prim::IfFontChar => {
                let font = self.scan_font()?;
                let sign = self.scan_letter()?;
                self.font(font).extent(sign).is_some()
            }
            Prim::IfX => self.compare_meanings()?,
            Prim::IfEof => {
                let n = usize::try_from(self.scan_int()?).ok();
                n.and_then(|n| self.streams.input.get(n))
                    .is_none_or(Option::is_none)
            }
            Prim::IfDefined => {
                let status = std::mem::replace(&mut self.status, Status::Normal);
                self.next()?;
                self.status = status;
                self.now != Meaning::Undefined
            }
            Prim::IfCsName => self.named()?,
            Prim::IfInCsName => self.names_open > 0,
            Prim::IfPdfPrimitive => {
                let status = std::mem::replace(&mut self.status, Status::Normal);
                self.next()?;
                self.status = status;
                let own = self.named_prim();
                own.is_some_and(|p| self.now.is(p))
            }
            _ => false,
        })
    }

    /// Reads a condition and goes to the part that counts.
    pub fn condition(&mut self, kind: Prim, unless: bool) -> Run<()> {
        if self.conditions.len() >= self.limits.depth {
            return Err(Stop::Limit("conditions in each other"));
        }
        let line = self.input.file().map_or(0, |f| f.number);
        let place = self.conditions.len();
        self.conditions.push(Condition {
            kind,
            limit: Limit::If,
            line,
            unless,
        });
        if kind == Prim::IfCase {
            return self.case(place);
        }
        let holds = self.test(kind)? != unless;
        if holds {
            self.set_limit(place, Limit::Else);
            return Ok(());
        }
        loop {
            let end = self.skip()?;
            if self.conditions.len() > place + 1 {
                if end == Prim::Fi {
                    self.conditions.pop();
                }
                continue;
            }
            if end == Prim::Or {
                self.error(&format!("Extra {}or", self.escape()))?;
                continue;
            }
            self.after_skip(place, end);
            return Ok(());
        }
    }

    fn set_limit(&mut self, place: usize, limit: Limit) {
        if let Some(c) = self.conditions.get_mut(place) {
            c.limit = limit;
        }
    }

    fn after_skip(&mut self, place: usize, end: Prim) {
        if end == Prim::Fi {
            self.conditions.pop();
        } else {
            self.set_limit(place, Limit::Fi);
        }
    }

    fn case(&mut self, place: usize) -> Run<()> {
        let mut n = self.scan_int()?;
        while n != 0 {
            let end = self.skip()?;
            if self.conditions.len() > place + 1 {
                if end == Prim::Fi {
                    self.conditions.pop();
                }
            } else if end == Prim::Or {
                n -= 1;
            } else {
                self.after_skip(place, end);
                return Ok(());
            }
        }
        self.set_limit(place, Limit::Or);
        Ok(())
    }

    /// The place of a register after a name such as `\count`.
    pub fn scan_register(&mut self) -> Run<u32> {
        let n = self.scan_int()?;
        if let Some(n) = u32::try_from(n).ok().filter(|n| *n < 32_768) {
            return Ok(n);
        }
        self.error(&format!("Bad register code ({n})"))?;
        Ok(0)
    }

    /// The place of a register of a kind, when its name was read.
    pub fn register_place(&mut self, kind: Prim) -> Run<(Kind, u32)> {
        let kind = match kind {
            Prim::Count => Kind::Int,
            Prim::Dimen => Kind::Dimen,
            Prim::Skip => Kind::Glue,
            Prim::MuSkip => Kind::Mu,
            _ => Kind::Toks,
        };
        Ok((kind, self.scan_register()?))
    }

    /// The table that a name such as `\catcode` stands for.
    pub fn code_table(prim: Prim) -> Option<Code> {
        Some(match prim {
            Prim::CatCode => Code::Cat,
            Prim::LcCode => Code::Lower,
            Prim::UcCode => Code::Upper,
            Prim::SfCode => Code::Space,
            Prim::MathCode => Code::Math,
            Prim::DelCode => Code::Delimiter,
            _ => return None,
        })
    }
}
