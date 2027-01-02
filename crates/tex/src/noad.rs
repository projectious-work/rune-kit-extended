//! What formulas are made of until they are set: atoms with exponents and indices.

use crate::arith::Scaled;
use crate::node::{BoxNode, Node};
use std::rc::Rc;

/// The middle, the exponent or the index of an atom.
#[derive(Clone, Debug, Default)]
pub(crate) enum Field {
    #[default]
    Empty,
    /// A sign of a family of fonts.
    Char(u8, char),
    /// The same within a word, where it keeps no slanted end.
    Text(u8, char),
    Box(Rc<BoxNode>),
    List(Vec<Node>),
}

impl Field {
    pub fn is_empty(&self) -> bool {
        matches!(self, Field::Empty)
    }
}

/// Where the limits of an operator go.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Limits {
    #[default]
    ByStyle,
    Above,
    Beside,
}

/// A fraction; the codes of its brackets are 0 without one.
#[derive(Clone, Debug)]
pub(crate) struct Fraction {
    /// The thickness of the line, if it is not that of the font.
    pub line: Option<Scaled>,
    pub above: Vec<Node>,
    pub below: Vec<Node>,
    pub left: u32,
    pub right: u32,
}

#[derive(Clone, Debug)]
pub(crate) enum Atom {
    Ord,
    Op(Limits),
    Bin,
    Rel,
    Open,
    Close,
    Punct,
    Inner,
    Radical(u32),
    Fraction(Box<Fraction>),
    Under,
    Over,
    Accent(u8, char),
    VCenter,
    Left(u32),
    Right(u32),
    Middle(u32),
}

#[derive(Clone, Debug)]
pub(crate) struct Noad {
    pub atom: Atom,
    pub nucleus: Field,
    pub sup: Field,
    pub sub: Field,
}

impl Noad {
    pub fn new(atom: Atom, nucleus: Field) -> Noad {
        Noad {
            atom,
            nucleus,
            sup: Field::Empty,
            sub: Field::Empty,
        }
    }

    pub fn node(atom: Atom, nucleus: Field) -> Node {
        Node::Noad(Box::new(Noad::new(atom, nucleus)))
    }

    pub fn has_no_scripts(&self) -> bool {
        self.sup.is_empty() && self.sub.is_empty()
    }

    pub fn is_bracket(&self) -> bool {
        matches!(self.atom, Atom::Left(_) | Atom::Right(_) | Atom::Middle(_))
    }
}
