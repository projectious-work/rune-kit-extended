//! What a control sequence stands for.

use crate::prim::Prim;
use crate::token::Tokens;
use std::rc::Rc;

/// A definition by `\def` and its relatives.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Macro {
    /// What has to follow the name, with a `cat::MATCH` token for each argument.
    pub pattern: Tokens,
    /// What takes its place.
    pub body: Tokens,
    pub long: bool,
    pub outer: bool,
    pub protected: bool,
}

/// The kinds of numbered registers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Int,
    Dimen,
    Glue,
    Mu,
    Toks,
}

/// What a control sequence stands for.
#[derive(Clone, Debug)]
pub(crate) enum Meaning {
    Undefined,
    /// The end of a line that `\read` reads; no token stands for it.
    LineDone,
    Prim(Prim),
    /// The same as a sign of this kind (`\let\x=a`).
    Sign(u8, char),
    /// `\chardef`.
    Char(u32),
    /// `\mathchardef`.
    MathChar(u32),
    Macro(Rc<Macro>),
    /// A register or a parameter: the place in the table of its kind.
    Register(Kind, u32),
    /// A font by its number.
    Font(u16),
    /// The end of the text after a cell, before and after it is expanded.
    EndTemplate,
    EndCell,
}

impl PartialEq for Meaning {
    /// As `\ifx` compares.
    fn eq(&self, other: &Meaning) -> bool {
        use Meaning as M;
        match (self, other) {
            (M::Undefined, M::Undefined)
            | (M::EndTemplate, M::EndTemplate)
            | (M::EndCell, M::EndCell) => true,
            (M::Prim(a), M::Prim(b)) => a == b,
            (M::Sign(a, x), M::Sign(b, y)) => a == b && x == y,
            (M::Char(a), M::Char(b)) | (M::MathChar(a), M::MathChar(b)) => a == b,
            (M::Macro(a), M::Macro(b)) => Rc::ptr_eq(a, b) || a == b,
            (M::Font(a), M::Font(b)) => a == b,
            (M::Register(k, a), M::Register(l, b)) => k == l && a == b,
            _ => false,
        }
    }
}

impl Meaning {
    /// Whether TeX replaces it by other tokens while it reads.
    pub fn is_expandable(&self) -> bool {
        match self {
            Meaning::Undefined | Meaning::Macro(_) | Meaning::EndTemplate => true,
            Meaning::Prim(p) => p.is_expandable(),
            _ => false,
        }
    }

    pub fn is_outer(&self) -> bool {
        matches!(self, Meaning::EndTemplate) || matches!(self, Meaning::Macro(m) if m.outer)
    }

    pub fn is(&self, prim: Prim) -> bool {
        matches!(self, Meaning::Prim(p) if *p == prim)
    }

    pub fn is_sign(&self, kind: u8) -> bool {
        matches!(self, Meaning::Sign(k, _) if *k == kind)
    }
}
