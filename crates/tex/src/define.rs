//! Reads the text in braces and the definitions of macros.

use crate::engine::Machine;
use crate::host::Run;
use crate::input::Status;
use crate::meaning::{Macro, Meaning};
use crate::prim::Prim;
use crate::token::{Cs, Name, Token, Tokens, cat};
use std::rc::Rc;

/// What stood before a definition.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Prefix {
    pub long: bool,
    pub outer: bool,
    pub protected: bool,
    pub global: bool,
}

impl Machine<'_> {
    /// Reads `{`, and puts one in if it is missing.
    pub fn scan_left_brace(&mut self) -> Run<()> {
        self.next_not_space_or_relax()?;
        if self.now.is_sign(cat::BEGIN) {
            return Ok(());
        }
        self.back_input()?;
        self.braces = self.braces.wrapping_add(1);
        self.error("Missing { inserted")
    }

    /// A text in braces, without them; expanded if asked for.
    pub fn scan_text(&mut self, expanded: bool) -> Run<Tokens> {
        let status = self.status;
        self.scan_left_brace()?;
        self.status = Status::Absorbing;
        let text = self.body(expanded, None)?;
        self.status = status;
        Ok(text.into())
    }

    /// Reads up to the `}`. `arguments` is how many there are, if it is the text of a macro.
    fn body(&mut self, expanded: bool, arguments: Option<u32>) -> Run<Vec<Token>> {
        let mut out = Vec::new();
        let mut depth = 1_u32;
        loop {
            let careful = expanded || self.values.param_known;
            self.run_through(|token, _| {
                if token.has_cat(cat::PARAM) || (careful && token.as_control().is_some()) {
                    return false;
                }
                if token.has_cat(cat::BEGIN) {
                    depth += 1;
                } else if token.has_cat(cat::END) {
                    if depth == 1 {
                        return false;
                    }
                    depth -= 1;
                }
                out.push(token);
                true
            });
            if expanded {
                self.next_for_body(&mut out)?;
            } else {
                self.next()?;
            }
            let param = self.now.is_sign(cat::PARAM).then_some((cat::PARAM, '#'));
            if let Some((kind, _)) = self.tok.as_sign().or(param) {
                match (kind, arguments) {
                    (cat::BEGIN, _) => depth += 1,
                    (cat::END, _) => {
                        depth -= 1;
                        if depth == 0 {
                            return Ok(out);
                        }
                    }
                    (cat::PARAM, Some(count)) => {
                        let token = self.argument_place(expanded, count)?;
                        out.push(token);
                        continue;
                    }
                    _ => {}
                }
            }
            out.push(self.tok);
            self.check_length(out.len())?;
        }
    }

    /// The next token of `\edef`: what `\the` gives goes into the text as it is.
    fn next_for_body(&mut self, out: &mut Vec<Token>) -> Run<()> {
        loop {
            self.next()?;
            match &self.now {
                Meaning::Macro(m) if m.protected => return Ok(()),
                Meaning::Prim(p @ (Prim::The | Prim::Unexpanded | Prim::Detokenize)) => {
                    let tokens = self.the_tokens(*p)?;
                    out.extend(tokens.iter());
                    self.check_length(out.len())?;
                }
                m if m.is_expandable() => self.expand()?,
                _ => return Ok(()),
            }
        }
    }

    /// The token after `#` in the text of a macro.
    fn argument_place(&mut self, expanded: bool, count: u32) -> Run<Token> {
        let sign = self.tok;
        if expanded {
            self.next_expanded()?;
        } else {
            self.next()?;
        }
        if self.now.is_sign(cat::PARAM) {
            return Ok(self.tok);
        }
        if let Some((cat::OTHER, c)) = self.tok.as_sign()
            && let Some(n) = c.to_digit(10).filter(|n| (1..=count).contains(n))
        {
            return Ok(Token::param(u8::try_from(n).unwrap_or(0)));
        }
        let name = self.cs_text(self.about);
        self.error(&format!("Illegal parameter number in definition of {name}"))?;
        self.back_input()?;
        Ok(sign)
    }

    /// The pattern between the name and the `{`; with how many arguments it has and whether it
    /// ends with `#{`.
    fn pattern(&mut self) -> Run<(Vec<Token>, u32, Option<Token>)> {
        let mut out = Vec::new();
        let mut count = 0_u32;
        loop {
            self.next()?;
            let (kind, sign) = match (self.tok.as_sign(), &self.now) {
                (Some(found), _) => found,
                // A name may stand for `#`.
                (None, Meaning::Sign(cat::PARAM, sign)) => (cat::PARAM, *sign),
                _ => {
                    out.push(self.tok);
                    continue;
                }
            };
            match kind {
                cat::BEGIN => return Ok((out, count, None)),
                cat::END => {
                    self.braces = self.braces.wrapping_add(1);
                    self.error("Missing { inserted")?;
                    return Ok((out, count, None));
                }
                cat::PARAM => {
                    self.next()?;
                    if self.now.is_sign(cat::BEGIN) {
                        out.push(self.tok);
                        return Ok((out, count, Some(self.tok)));
                    }
                    if count == 9 {
                        self.error("You already have nine parameters")?;
                        continue;
                    }
                    count += 1;
                    let digit = char::from_digit(count, 10).unwrap_or('0');
                    if !self.tok.is_other(digit) {
                        self.error("Parameters must be numbered consecutively")?;
                        self.back_input()?;
                    }
                    out.push(Token::sign(cat::MATCH, sign));
                }
                _ => out.push(self.tok),
            }
            self.check_length(out.len())?;
        }
    }

    /// Reads the name that a definition gives a meaning.
    pub fn scan_definable(&mut self) -> Run<Cs> {
        loop {
            self.next()?;
            if !self.now.is_sign(cat::SPACE) || self.tok.as_control().is_some() {
                break;
            }
        }
        if let Some(cs) = self.tok.as_control() {
            let frozen = matches!(self.names.get(cs), Some(Name::Frozen(_) | Name::Font(_)));
            if !frozen {
                return Ok(cs);
            }
        } else {
            self.back_input()?;
        }
        self.error("Missing control sequence inserted")?;
        Ok(crate::token::frozen::INACCESSIBLE)
    }

    /// `\def` and its relatives, after the command was read.
    pub fn define(&mut self, prefix: Prefix, expanded: bool) -> Run<()> {
        let cs = self.scan_definable()?;
        self.about = cs;
        let status = std::mem::replace(&mut self.status, Status::Defining);
        let (pattern, count, brace) = self.pattern()?;
        let mut body = self.body(expanded, Some(count))?;
        body.extend(brace);
        self.status = status;
        let meaning = Meaning::Macro(Rc::new(Macro {
            pattern: pattern.into(),
            body: body.into(),
            long: prefix.long,
            outer: prefix.outer,
            protected: prefix.protected,
        }));
        self.values.set_cs(cs, meaning, prefix.global);
        Ok(())
    }
}
