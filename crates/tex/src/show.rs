//! Tokens and meanings as text.

use crate::engine::Machine;
use crate::meaning::{Kind, Macro, Meaning};
use crate::param::{DIMEN_NAMES, GLUE_NAMES, INT_NAMES, MU_NAMES, REGISTERS, TOKS_NAMES, at};
use crate::prim::Prim;
use crate::token::{Cs, Name, Token, Tokens, cat, frozen};
use std::rc::Rc;

/// The name of a register or of a parameter without the backslash.
fn register_name(kind: Kind, index: u32) -> String {
    let (word, names) = match kind {
        Kind::Int => ("count", INT_NAMES),
        Kind::Dimen => ("dimen", DIMEN_NAMES),
        Kind::Glue => ("skip", GLUE_NAMES),
        Kind::Mu => ("muskip", MU_NAMES),
        Kind::Toks => ("toks", TOKS_NAMES),
    };
    match index.checked_sub(REGISTERS) {
        Some(named) => names.get(named as usize).copied().unwrap_or("").to_string(),
        None => format!("{word}{index}"),
    }
}

/// Signs as tokens: spaces as spaces, everything else of the kind "other".
pub(crate) fn text_tokens(text: &str) -> Tokens {
    text.chars()
        .map(|c| {
            if c == ' ' {
                Token::SPACE
            } else {
                Token::sign(cat::OTHER, c)
            }
        })
        .collect::<Vec<_>>()
        .into()
}

impl Machine<'_> {
    pub fn escape(&self) -> String {
        self.sign_at(at::ESCAPECHAR)
            .map_or_else(String::new, String::from)
    }

    /// A control sequence without the space after it.
    pub fn cs_text(&self, cs: Cs) -> String {
        let escape = self.escape();
        match self.names.get(cs) {
            Some(Name::Active(c)) => c.to_string(),
            Some(Name::Word(w)) if w.is_empty() => format!("{escape}csname{escape}endcsname"),
            Some(Name::Word(w) | Name::Font(w)) => format!("{escape}{w}"),
            Some(Name::Frozen(_)) | None => match cs {
                frozen::RELAX => format!("{escape}relax"),
                frozen::FI => format!("{escape}fi"),
                frozen::END_GROUP => format!("{escape}endgroup"),
                _ => format!("{escape}inaccessible "),
            },
        }
    }

    /// A control sequence as in a list, with a space where the next letter would join it.
    fn push_cs(&self, cs: Cs, out: &mut String) {
        out.push_str(&self.cs_text(cs));
        let space = match self.names.get(cs) {
            Some(Name::Active(_)) => false,
            Some(Name::Word(w) | Name::Font(w)) => {
                let mut signs = w.chars();
                match (signs.next(), signs.next()) {
                    (Some(c), None) => self.values.cat(c) == cat::LETTER,
                    _ => true,
                }
            }
            Some(Name::Frozen(_)) | None => cs != frozen::INACCESSIBLE,
        };
        if space {
            out.push(' ');
        }
    }

    fn push_tokens(&self, tokens: &[Token], mark: &mut char, out: &mut String) {
        let mut arguments = 0_u32;
        for token in tokens {
            // Names can be long: what is longer than any list is refused where it is used.
            if out.len() > self.limits.list.saturating_mul(4) {
                return;
            }
            if let Some(cs) = token.as_control() {
                self.push_cs(cs, out);
                continue;
            }
            match token.as_sign() {
                Some((cat::MATCH, c)) => {
                    *mark = c;
                    arguments += 1;
                    out.push(c);
                    out.push_str(&arguments.to_string());
                }
                Some((cat::OUT_PARAM, n)) => {
                    out.push(*mark);
                    out.push_str(&u32::from(n).to_string());
                }
                Some((cat::PARAM, c)) => out.extend([c, c]),
                Some((_, c)) => out.push(c),
                None => {}
            }
        }
    }

    /// A list of tokens as text, as `\message` shows it.
    pub fn list_text(&self, tokens: &[Token]) -> String {
        let mut out = String::new();
        self.push_tokens(tokens, &mut '#', &mut out);
        out
    }

    /// Pattern and text of a macro: `#1->...`.
    pub fn macro_text(&self, m: &Rc<Macro>) -> String {
        let mut out = String::new();
        let mut mark = '#';
        self.push_tokens(&m.pattern, &mut mark, &mut out);
        out.push_str("->");
        self.push_tokens(&m.body, &mut mark, &mut out);
        out
    }

    /// What a token stands for, as `\meaning` and `\show` say it. `break_line` puts the text of a
    /// macro on a line of its own, as `\show` does.
    pub fn meaning_text(&self, meaning: &Meaning, break_line: bool) -> String {
        let escape = self.escape();
        match meaning {
            Meaning::Undefined | Meaning::LineDone => "undefined".to_string(),
            Meaning::EndTemplate => format!("{escape}outer endtemplate"),
            Meaning::EndCell => "end of alignment template".to_string(),
            Meaning::Prim(
                p @ (Prim::TopMark
                | Prim::FirstMark
                | Prim::BotMark
                | Prim::SplitFirstMark
                | Prim::SplitBotMark),
            ) => {
                let text = self.mark(*p, 0);
                let text = text.map_or_else(String::new, |t| self.list_text(&t));
                let line = if break_line { "\n" } else { "" };
                format!("{escape}{}:{line}{text}", p.name())
            }
            Meaning::Prim(p) => format!("{escape}{}", p.name()),
            Meaning::Char(c) => format!("{escape}char\"{c:X}"),
            Meaning::MathChar(c) => format!("{escape}mathchar\"{c:X}"),
            Meaning::Register(kind, index) => format!("{escape}{}", register_name(*kind, *index)),
            Meaning::Font(f) => {
                let font = &self.fonts[usize::from(*f)];
                format!("select font {}", font.full_name())
            }
            Meaning::Sign(kind, c) => {
                let what = match *kind {
                    cat::BEGIN => "begin-group character",
                    cat::END => "end-group character",
                    cat::MATH => "math shift character",
                    cat::TAB => "alignment tab character",
                    cat::PARAM => "macro parameter character",
                    cat::SUP => "superscript character",
                    cat::SUB => "subscript character",
                    cat::SPACE => "blank space",
                    cat::LETTER => "the letter",
                    _ => "the character",
                };
                format!("{what} {c}")
            }
            Meaning::Macro(m) => {
                let mut out = String::new();
                for (set, word) in [
                    (m.protected, "protected"),
                    (m.long, "long"),
                    (m.outer, "outer"),
                ] {
                    if set {
                        out.push_str(&escape);
                        out.push_str(word);
                    }
                }
                if !out.is_empty() {
                    out.push(' ');
                }
                let line = if break_line { "\n" } else { "" };
                format!("{out}macro:{line}{}", self.macro_text(m))
            }
        }
    }
}
