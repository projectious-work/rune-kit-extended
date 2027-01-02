//! The list that is being built, and those around it.

use crate::arith::{Glue, Scaled};
use crate::engine::{Machine, Mode};
use crate::host::{Run, Stop};
use crate::meaning::Kind;
use crate::noad::Fraction;
use crate::node::{LeaderKind, Node};
use crate::pack::Spec;
use crate::param::at;

/// The depth that says: no space between lines before the next box.
pub(crate) const IGNORE_DEPTH: Scaled = -65_536_000;

/// A language with the shortest parts that a hyphen may cut off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Language {
    pub number: u8,
    pub left: u8,
    pub right: u8,
}

/// A list that is being built.
#[derive(Debug)]
pub(crate) struct List {
    pub mode: Mode,
    /// Inside a box: restricted horizontal or internal vertical mode.
    pub inner: bool,
    pub nodes: Vec<Node>,
    /// `\prevdepth`
    pub depth: Scaled,
    /// `\spacefactor`
    pub factor: i32,
    /// `\prevgraf`
    pub lines: i32,
    /// Where it began.
    pub line: i32,
    /// The language at the beginning of the paragraph.
    pub first_language: Language,
    /// The number of the language that counts now.
    pub language: u8,
    /// In a formula: the fraction whose lower part is read, and the place of the last `\left` or
    /// `\middle`.
    pub fraction: Option<Box<Fraction>>,
    pub bracket: Option<usize>,
}

impl List {
    pub fn new(mode: Mode, inner: bool, line: i32) -> List {
        List {
            mode,
            inner,
            nodes: Vec::new(),
            depth: IGNORE_DEPTH,
            factor: 1000,
            lines: 0,
            line,
            first_language: Language::default(),
            language: 0,
            fraction: None,
            bracket: None,
        }
    }
}

/// What happens with a box when it is done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Purpose {
    /// Goes into the list, moved by this much.
    Append(Scaled),
    /// Goes into a register; globally if true.
    Register(u32, bool),
    ShipOut,
    Leaders(LeaderKind),
}

/// What has to be known at the end of a group that builds a list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pending {
    Box(Purpose, Spec),
    /// How many of the three parts of `\discretionary` are done.
    Discretionary(u8),
    /// The number of the `\insert`, or nothing for `\vadjust`.
    Insert(Option<u32>),
    /// The part of the last atom that is read.
    Field(Place),
    /// How many of the four parts of `\mathchoice` are done.
    Choice(u8),
    /// `\eqno`, or `\leqno` if true.
    Number(bool),
}

/// A part of an atom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    Nucleus,
    Sup,
    Sub,
}

impl Machine<'_> {
    pub fn push_nest(&mut self, mode: Mode, inner: bool) -> Run<()> {
        if self.outer.len() >= self.limits.depth {
            return Err(Stop::Limit("lists in each other"));
        }
        let new = List::new(mode, inner, self.line_number());
        self.outer.push(std::mem::replace(&mut self.cur, new));
        Ok(())
    }

    /// Goes back to the list around this one; gives what was built.
    pub fn pop_nest(&mut self) -> Vec<Node> {
        let Some(outer) = self.outer.pop() else {
            return Vec::new();
        };
        std::mem::replace(&mut self.cur, outer).nodes
    }

    /// Adds to the current list.
    pub fn append(&mut self, node: Node) -> Run<()> {
        self.cur.nodes.push(node);
        self.check_length(self.cur.nodes.len())
    }

    pub fn param_glue(&self, index: u32) -> Node {
        Node::Glue(
            self.values.glue(Kind::Glue, index),
            crate::node::GlueKind::Param(index),
        )
    }

    /// Adds a box to a vertical list, with the space between lines before it.
    pub fn append_to_vlist(&mut self, node: Node) -> Run<()> {
        let (height, depth) = match &node {
            Node::Box(b) => (b.height, b.depth),
            Node::Unset(u) => (u.b.height, u.b.depth),
            _ => return self.append(node),
        };
        if self.cur.depth > IGNORE_DEPTH {
            let base = self.values.glue(Kind::Glue, at::BASELINESKIP);
            let d = base.width.wrapping_sub(self.cur.depth).wrapping_sub(height);
            let space = if d < self.values.dimen(at::LINESKIPLIMIT) {
                self.param_glue(at::LINESKIP)
            } else {
                let glue = Glue { width: d, ..base };
                Node::Glue(glue, crate::node::GlueKind::Param(at::BASELINESKIP))
            };
            self.append(space)?;
        }
        self.cur.depth = depth;
        self.append(node)
    }

    /// The list whose `\prevgraf` counts: the nearest vertical one.
    pub fn vertical_list(&mut self) -> &mut List {
        if self.cur.mode == Mode::Vertical {
            return &mut self.cur;
        }
        let at = self.outer.iter().rposition(|l| l.mode == Mode::Vertical);
        match at {
            Some(at) => &mut self.outer[at],
            None => &mut self.cur,
        }
    }

    pub fn language(&self) -> Language {
        let part = |index| u8::try_from(self.values.int(index).clamp(1, 63)).unwrap_or(1);
        Language {
            number: u8::try_from(self.values.int(at::LANGUAGE)).unwrap_or(0),
            left: part(at::LEFTHYPHENMIN),
            right: part(at::RIGHTHYPHENMIN),
        }
    }

    /// The name of the mode for messages.
    pub fn mode_text(&self) -> &'static str {
        match (self.cur.mode, self.cur.inner) {
            (Mode::Vertical, false) => "vertical mode",
            (Mode::Vertical, true) => "internal vertical mode",
            (Mode::Horizontal, false) => "horizontal mode",
            (Mode::Horizontal, true) => "restricted horizontal mode",
            (Mode::Math, false) => "display math mode",
            (Mode::Math, true) => "math mode",
            (Mode::None, _) => "no mode",
        }
    }
}
