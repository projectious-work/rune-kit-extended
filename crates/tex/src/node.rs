//! What lists and boxes are made of.

use crate::arith::{Glue, Scaled};
use crate::held::Held;
use crate::noad::Noad;
use crate::pdf::PdfNode;
use crate::token::Tokens;
use std::rc::Rc;

/// The size of a rule that reaches as far as the box around it.
pub(crate) const RUNNING: Scaled = -0x4000_0000;

/// The number of a font in the list of all fonts.
pub(crate) type FontId = u16;

/// Which way the glue of a box was set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Sign {
    #[default]
    Normal,
    Stretching,
    Shrinking,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct BoxNode {
    pub vertical: bool,
    pub width: Scaled,
    pub height: Scaled,
    pub depth: Scaled,
    pub shift: Scaled,
    pub ratio: f64,
    pub sign: Sign,
    pub order: u8,
    pub list: Vec<Node>,
    /// How many boxes lie in each other in it.
    pub nested: u32,
    /// Whether it is a formula on a line of its own, or its number.
    pub display: bool,
    /// The memory of its list.
    pub held: Held,
}

impl BoxNode {
    /// Counts the memory of its list.
    pub fn hold(&mut self) {
        self.held = Held::new(100 + weight(&self.list));
    }
}

/// How many bytes a list takes without the boxes in it, roughly.
pub(crate) fn weight(list: &[Node]) -> usize {
    let own = |n: &Node| match n {
        Node::Char(..)
        | Node::Box(_)
        | Node::Rule(_)
        | Node::Glue(..)
        | Node::Kern(..)
        | Node::Penalty(_)
        | Node::Math(..)
        | Node::Mark(..)
        | Node::Style(_) => 0,
        Node::Adjust(list) => weight(list),
        Node::Insert(i) => 100 + weight(&i.list),
        Node::Discretionary(d) => 100 + weight(&d.before) + weight(&d.after) + weight(&d.whole),
        Node::Ligature(_)
        | Node::Unset(_)
        | Node::Whatsit(_)
        | Node::Pdf(_)
        | Node::Noad(_)
        | Node::Choice(_) => 150,
    };
    list.len() * size_of::<Node>() + list.iter().map(own).sum::<usize>()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Rule {
    pub width: Scaled,
    pub height: Scaled,
    pub depth: Scaled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum KernKind {
    /// From the font.
    Font,
    /// From `\kern` or `\/`.
    Explicit,
    Accent,
    /// What lets a letter go into the margin; true on the left.
    Margin(bool),
    /// Beside a letter, from `\knbccode` and `\knaccode`.
    Letter,
    /// `\mkern`
    Mu,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LeaderKind {
    Aligned,
    Centered,
    Expanded,
}

/// Where a space comes from.
#[derive(Clone, Debug)]
pub(crate) enum GlueKind {
    Plain,
    /// No space, taken from a register such as `\z@skip`: pdfTeX looks through it for the letter at
    /// the edge of a line, but not through `\hskip0pt`.
    Nothing,
    /// A parameter such as `\parskip`: its place in the table.
    Param(u32),
    /// `\mskip`, and a parameter such as `\thinmuskip` in a formula that was set.
    Mu,
    MuParam(u32),
    /// `\nonscript`
    NonScript,
    Leaders(LeaderKind, Box<Node>),
}

#[derive(Clone, Debug)]
pub(crate) struct Ligature {
    pub font: FontId,
    pub sign: char,
    /// The signs it stands for.
    pub from: Vec<char>,
    /// Whether the edge of the word took part, on the left and on the right.
    pub left: bool,
    pub right: bool,
}

/// A cell or a row of a table, as long as the widths of the columns are not known.
#[derive(Clone, Debug)]
pub(crate) struct Unset {
    pub b: BoxNode,
    /// How many more columns than one it spans.
    pub more: usize,
    /// How much its spaces can change, with the highest order of infinity.
    pub stretch: Scaled,
    pub shrink: Scaled,
    pub stretch_order: u8,
    pub shrink_order: u8,
}

/// A place where a word may be broken.
#[derive(Clone, Debug, Default)]
pub(crate) struct Discretionary {
    /// What ends the line.
    pub before: Vec<Node>,
    /// What begins the next one.
    pub after: Vec<Node>,
    /// What stands there without a break.
    pub whole: Vec<Node>,
}

/// `\insert`: a list that goes elsewhere on the page.
#[derive(Clone, Debug)]
pub(crate) struct Insertion {
    pub class: u32,
    /// Height and depth together.
    pub size: Scaled,
    /// `\splitmaxdepth`, `\splittopskip` and `\floatingpenalty` at its end.
    pub depth: Scaled,
    pub split: Glue,
    pub cost: i32,
    pub list: Vec<Node>,
}

/// Something for the page around the text.
#[derive(Clone, Debug)]
pub(crate) enum Whatsit {
    Open(i32, String),
    Write(i32, Tokens),
    Close(i32),
    Special(String),
    /// `\special shipout` or, with a place, `\pdfliteral shipout`: expanded with the page.
    Later(Option<crate::pdf::Literal>, Tokens),
    Language(crate::list::Language),
}

#[derive(Clone, Debug)]
pub(crate) enum Node {
    Char(FontId, char),
    Ligature(Box<Ligature>),
    Box(Rc<BoxNode>),
    Unset(Box<Unset>),
    Rule(Rule),
    Insert(Box<Insertion>),
    Mark(u32, Tokens),
    Adjust(Vec<Node>),
    Discretionary(Box<Discretionary>),
    Whatsit(Box<Whatsit>),
    /// A whatsit of pdfTeX.
    Pdf(Box<PdfNode>),
    Glue(Glue, GlueKind),
    Kern(Scaled, KernKind),
    Penalty(i32),
    /// The edge of a formula in a paragraph, with `\mathsurround`; true at its end.
    Math(Scaled, bool),
    /// What formulas consist of until they are set.
    Noad(Box<Noad>),
    Style(u8),
    Choice(Box<[Vec<Node>; 4]>),
}

impl Node {
    pub fn plain_glue(glue: Glue) -> Node {
        Node::Glue(glue, GlueKind::Plain)
    }

    /// Whether a line may not begin after it was dropped: letters, boxes and the like.
    pub fn stays(&self) -> bool {
        !matches!(
            self,
            Node::Glue(..) | Node::Kern(..) | Node::Penalty(_) | Node::Math(..)
        )
    }

    /// The number that `\lastnodetype` gives.
    pub fn number(&self) -> i32 {
        match self {
            Node::Char(..) => 0,
            Node::Box(b) => 1 + i32::from(b.vertical),
            Node::Rule(_) => 3,
            Node::Insert(_) => 4,
            Node::Mark(..) => 5,
            Node::Adjust(_) => 6,
            Node::Ligature(_) => 7,
            Node::Discretionary(_) => 8,
            Node::Whatsit(_) | Node::Pdf(_) => 9,
            Node::Glue(..) => 11,
            Node::Kern(..) => 12,
            Node::Penalty(_) => 13,
            Node::Unset(_) => 14,
            Node::Math(..) => 10,
            Node::Noad(_) | Node::Style(_) | Node::Choice(_) => 15,
        }
    }
}
