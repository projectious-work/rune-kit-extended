//! Tables: `\halign` and `\valign`.
//!
//! The reader of tokens takes part: the text before and after a cell, which the preamble gives, is
//! put into the input when a cell begins and when `&`, `\span` or `\cr` ends it. Every cell becomes a
//! box without a final width. At the end the widths of all columns are known and the boxes get them.

use crate::arith::{Glue, Scaled};
use crate::engine::{Group, Machine, Mode};
use crate::host::{Run, Stop};
use crate::input::{Status, Use};
use crate::meaning::{Kind, Meaning};
use crate::node::{BoxNode, GlueKind, Node, Sign, Unset};
use crate::pack::{Spec, Totals};
use crate::param::at;
use crate::prim::Prim;
use crate::token::{Token, Tokens, cat, frozen};
use std::collections::BTreeMap;
use std::rc::Rc;

/// The count of braces while no cell can end.
pub(crate) const NO_CELL: i32 = 1_000_000;
/// The count of braces while the preamble is read.
const PREAMBLE: i32 = -1_000_000;
/// The most columns that one cell may span.
const MOST_SPAN: usize = 255;

const INTERWOVEN: &str = "(interwoven alignment preambles are not allowed)";

/// What ended a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    Tab,
    Span,
    Row,
}

#[derive(Clone, Debug)]
struct Column {
    /// What stands before and after the text of each cell.
    before: Tokens,
    after: Tokens,
    /// The space after the column.
    skip: Glue,
    /// The widest cell so far.
    width: Option<Scaled>,
    /// The widest cell so far that begins here and spans this many more columns.
    spans: BTreeMap<usize, Scaled>,
}

/// A table that is being built.
#[derive(Debug)]
pub(crate) struct Align {
    spec: Spec,
    /// The space before the first column.
    skip: Glue,
    columns: Vec<Column>,
    /// The column that is copied when the preamble has to be longer.
    again: Option<usize>,
    /// The column now, and the one where a cell that spans more began.
    cur: usize,
    first: usize,
    omitted: bool,
    end: End,
    /// What goes below the row.
    moved: Vec<Node>,
    /// The count of braces around the table.
    braces: i32,
}

fn tab_glue(glue: Glue) -> Node {
    Node::Glue(glue, GlueKind::Param(at::TABSKIP))
}

/// Gives a cell the size of its columns: `now` of them, `whole` with those it spans.
fn set_cell(cell: Unset, now: Scaled, whole: Scaled, row: &BoxNode, rows: bool) -> BoxNode {
    let mut b = cell.b;
    let natural = if rows { b.width } else { b.height };
    let excess = whole.wrapping_sub(natural);
    let part = |excess: Scaled, total: Scaled| {
        if total == 0 {
            0.0
        } else {
            f64::from(excess) / f64::from(total)
        }
    };
    (b.sign, b.order, b.ratio) = if excess == 0 {
        (Sign::Normal, 0, 0.0)
    } else if excess > 0 {
        (
            Sign::Stretching,
            cell.stretch_order,
            part(excess, cell.stretch),
        )
    } else {
        let less = excess.wrapping_neg();
        let ratio = if cell.shrink != 0 && cell.shrink_order == 0 && less > cell.shrink {
            1.0
        } else {
            part(less, cell.shrink)
        };
        (Sign::Shrinking, cell.shrink_order, ratio)
    };
    if rows {
        (b.height, b.depth, b.width) = (row.height, row.depth, now);
    } else {
        (b.width, b.height) = (row.width, now);
    }
    b.vertical = !rows;
    b.shift = 0;
    b
}

/// The size of a space in a box whose spaces were set.
pub(crate) fn set_size(glue: &Glue, b: &BoxNode) -> Scaled {
    #[expect(clippy::cast_possible_truncation, reason = "a size that fits the page")]
    let part = |n: Scaled| (b.ratio * f64::from(n)).round() as i32;
    match b.sign {
        Sign::Stretching if glue.stretch_order == b.order => {
            glue.width.wrapping_add(part(glue.stretch))
        }
        Sign::Shrinking if glue.shrink_order == b.order => {
            glue.width.wrapping_sub(part(glue.shrink))
        }
        _ => glue.width,
    }
}

impl Machine<'_> {
    fn is_cell_end(&self) -> bool {
        matches!(
            self.now,
            Meaning::Sign(cat::TAB, _) | Meaning::Prim(Prim::Span | Prim::Cr | Prim::CrCr)
        )
    }

    /// Reads the next token. Where it ends a cell, the text after the cell comes first.
    pub fn next(&mut self) -> Run<()> {
        loop {
            self.next_plain()?;
            if self.braces != 0 || !self.is_cell_end() {
                return Ok(());
            }
            let end = match self.now {
                Meaning::Prim(Prim::Span) => End::Span,
                Meaning::Prim(_) => End::Row,
                _ => End::Tab,
            };
            let Some(align) = self
                .aligns
                .last_mut()
                .filter(|_| self.status != Status::Aligning)
            else {
                return Err(Stop::Fatal(INTERWOVEN.to_string()));
            };
            align.end = end;
            let after = match align.columns.get(align.cur) {
                Some(column) if !align.omitted => column.after.clone(),
                _ => Tokens::from([Token::control(frozen::END_TEMPLATE)]),
            };
            self.push_use(after, Use::After)?;
            self.braces = NO_CELL;
        }
    }

    /// `\halign` and `\valign`
    pub fn begin_align(&mut self, prim: Prim) -> Run<()> {
        let about = self.about;
        let rows = prim == Prim::HAlign;
        let (depth, factor) = (self.cur.depth, self.cur.factor);
        let braces = std::mem::replace(&mut self.braces, PREAMBLE);
        self.check_display_align()?;
        let depth = match self.outer.last() {
            Some(list) if self.is_math() => list.depth,
            _ => depth,
        };
        self.push_nest(
            if rows {
                Mode::Vertical
            } else {
                Mode::Horizontal
            },
            true,
        )?;
        (self.cur.depth, self.cur.factor) = (depth, factor);
        let spec = self.scan_size_spec()?;
        self.values.open(Group::Align)?;
        self.scan_left_brace()?;
        self.about = about;
        self.status = Status::Aligning;
        self.braces = PREAMBLE;
        let skip = self.values.glue(Kind::Glue, at::TABSKIP);
        let (columns, again) = self.preamble()?;
        self.status = Status::Normal;
        self.aligns.push(Align {
            spec,
            skip,
            columns,
            again,
            cur: 0,
            first: 0,
            omitted: false,
            end: End::Tab,
            moved: Vec::new(),
            braces,
        });
        self.values.open(Group::Align)?;
        self.begin_everything(at::EVERYCR)?;
        self.next_row()
    }

    fn preamble(&mut self) -> Run<(Vec<Column>, Option<usize>)> {
        let mut columns: Vec<Column> = Vec::new();
        let mut again = None;
        loop {
            let mut before = Vec::new();
            loop {
                self.next_of_preamble()?;
                if self.now.is_sign(cat::PARAM) {
                    break;
                }
                if self.is_cell_end() && self.braces == PREAMBLE {
                    let tab = !matches!(self.now, Meaning::Prim(Prim::Cr | Prim::CrCr));
                    if before.is_empty() && again.is_none() && tab {
                        again = Some(columns.len());
                        continue;
                    }
                    self.back_with_error("Missing # inserted in alignment preamble")?;
                    break;
                }
                if !self.now.is_sign(cat::SPACE) || !before.is_empty() {
                    before.push(self.tok);
                    self.check_length(before.len())?;
                }
            }
            let mut after = Vec::new();
            loop {
                self.next_of_preamble()?;
                if self.is_cell_end() && self.braces == PREAMBLE {
                    break;
                }
                if self.now.is_sign(cat::PARAM) {
                    self.error("Only one # is allowed per tab")?;
                    continue;
                }
                after.push(self.tok);
                self.check_length(after.len())?;
            }
            after.push(Token::control(frozen::END_TEMPLATE));
            columns.push(Column {
                before: before.into(),
                after: after.into(),
                skip: self.values.glue(Kind::Glue, at::TABSKIP),
                width: None,
                spans: BTreeMap::new(),
            });
            self.check_length(columns.len())?;
            if matches!(self.now, Meaning::Prim(Prim::Cr | Prim::CrCr)) {
                return Ok((columns, again));
            }
        }
    }

    /// A token of the preamble. `\span` expands the one after it, and `\tabskip` is carried out.
    fn next_of_preamble(&mut self) -> Run<()> {
        loop {
            self.next()?;
            while self.now.is(Prim::Span) {
                self.next()?;
                if self.now.is_expandable() {
                    self.expand()?;
                    self.next()?;
                }
            }
            match self.now {
                Meaning::EndCell => return Err(Stop::Fatal(INTERWOVEN.to_string())),
                Meaning::Register(Kind::Glue, at::TABSKIP) => {
                    self.optional_equals()?;
                    let glue = self.scan_glue(false)?;
                    let global = self.values.int(at::GLOBALDEFS) > 0;
                    self.values.set_glue(Kind::Glue, at::TABSKIP, glue, global);
                }
                _ => return Ok(()),
            }
        }
    }

    /// Looks what comes after `\cr`: a row, `\noalign` or the end.
    fn next_row(&mut self) -> Run<()> {
        loop {
            self.braces = NO_CELL;
            self.next_of_cell()?;
            match self.now {
                Meaning::Prim(Prim::NoAlign) => {
                    self.scan_left_brace()?;
                    self.values.open(Group::NoAlign)?;
                    if self.cur.mode == Mode::Vertical {
                        self.normal_paragraph();
                    }
                    return Ok(());
                }
                Meaning::Sign(cat::END, _) => return self.end_align(),
                Meaning::Prim(Prim::CrCr) => {}
                _ => break,
            }
        }
        let rows = self.cur.mode == Mode::Vertical;
        self.push_nest(
            if rows {
                Mode::Horizontal
            } else {
                Mode::Vertical
            },
            true,
        )?;
        if rows {
            self.cur.factor = 0;
        } else {
            self.cur.depth = 0;
        }
        let Some(align) = self.aligns.last_mut() else {
            return Ok(());
        };
        align.cur = 0;
        align.moved.clear();
        let skip = align.skip;
        self.append(tab_glue(skip))?;
        self.begin_cell(0)?;
        self.begin_column()
    }

    /// Begins the list of a cell, which may span columns.
    fn begin_cell(&mut self, column: usize) -> Run<()> {
        self.push_nest(self.cur.mode, true)?;
        if self.cur.mode == Mode::Vertical {
            self.normal_paragraph();
        }
        if let Some(align) = self.aligns.last_mut() {
            align.first = column;
        }
        Ok(())
    }

    /// Puts the text before the cell into the input; the first token of the cell was read.
    fn begin_column(&mut self) -> Run<()> {
        let omitted = self.now.is(Prim::Omit);
        let Some(align) = self.aligns.last_mut() else {
            return Ok(());
        };
        align.omitted = omitted;
        if omitted {
            self.braces = 0;
            return Ok(());
        }
        let column = align.columns.get(align.cur);
        let before = column.map_or_else(|| Tokens::from([]), |c| c.before.clone());
        self.back_input()?;
        self.push_use(before, Use::Before)
    }

    /// The end of the text after a cell.
    pub fn end_cell(&mut self) -> Run<()> {
        if !self.input.is_after_done() {
            return Err(Stop::Fatal(INTERWOVEN.to_string()));
        }
        if self.values.group() != Some(Group::Align) {
            return self.off_save();
        }
        self.end_paragraph()?;
        if self.end_column()? {
            self.end_row()?;
        }
        Ok(())
    }

    /// True if the row ends too.
    fn end_column(&mut self) -> Run<bool> {
        if self.braces < NO_CELL / 2 {
            return Err(Stop::Fatal(INTERWOVEN.to_string()));
        }
        let Some(align) = self.aligns.last_mut() else {
            return Err(Stop::Fatal(INTERWOVEN.to_string()));
        };
        if align.cur + 1 == align.columns.len() && align.end != End::Row {
            if let Some(again) = align.again {
                let mut column = align.columns[again].clone();
                column.width = None;
                column.spans.clear();
                align.columns.push(column);
                align.again = Some(again + 1);
            } else {
                align.end = End::Row;
                let escape = self.escape();
                self.error(&format!(
                    "Extra alignment tab has been changed to {escape}cr"
                ))?;
            }
        }
        let (end, next) = match self.aligns.last() {
            Some(align) => (align.end, align.cur + 1),
            None => return Ok(true),
        };
        if end != End::Span {
            self.end_level()?;
            self.values.open(Group::Align)?;
            self.pack_cell()?;
            if end == End::Row {
                return Ok(true);
            }
            self.begin_cell(next)?;
        }
        self.braces = NO_CELL;
        self.next_of_cell()?;
        if let Some(align) = self.aligns.last_mut() {
            align.cur = next;
        }
        self.begin_column()?;
        Ok(false)
    }

    /// Makes a box of the cell and remembers how wide it is.
    fn pack_cell(&mut self) -> Run<()> {
        let list = std::mem::take(&mut self.cur.nodes);
        let totals = Totals::of(&list);
        let mut moved = Vec::new();
        let (b, size) = if self.is_horizontal() {
            let b = self.hpack(list, Spec::NATURAL, Some(&mut moved))?;
            let width = b.width;
            (b, width)
        } else {
            let b = self.vpack(list, Spec::NATURAL, 0)?;
            let height = b.height;
            (b, height)
        };
        self.pop_nest();
        let Some(align) = self.aligns.last_mut() else {
            return Ok(());
        };
        align.moved.append(&mut moved);
        let more = align.cur - align.first;
        if more > MOST_SPAN {
            return Err(Stop::Limit("columns in one cell"));
        }
        let skip = align.columns[align.cur].skip;
        let column = &mut align.columns[align.first];
        if more == 0 {
            column.width = column.width.max(Some(size));
        } else {
            let widest = column.spans.entry(more).or_insert(size);
            *widest = size.max(*widest);
        }
        let (stretch, stretch_order) = totals.stretch();
        let (shrink, shrink_order) = totals.shrink();
        self.append(Node::Unset(Box::new(Unset {
            b,
            more,
            stretch,
            shrink,
            stretch_order,
            shrink_order,
        })))?;
        self.append(tab_glue(skip))
    }

    fn end_row(&mut self) -> Run<()> {
        let list = std::mem::take(&mut self.cur.nodes);
        let rows = self.is_horizontal();
        let b = if rows {
            self.hpack(list, Spec::NATURAL, None)?
        } else {
            self.vpack(list, Spec::NATURAL, crate::arith::MAX_DIMEN)?
        };
        self.pop_nest();
        let row = Node::Unset(Box::new(Unset {
            b,
            more: 0,
            stretch: 0,
            shrink: 0,
            stretch_order: 0,
            shrink_order: 0,
        }));
        if rows {
            self.append_to_vlist(row)?;
            if let Some(align) = self.aligns.last_mut() {
                self.cur.nodes.append(&mut align.moved);
            }
        } else {
            self.append(row)?;
            self.cur.factor = 1000;
        }
        self.begin_everything(at::EVERYCR)?;
        self.next_row()
    }

    fn end_align(&mut self) -> Run<()> {
        self.end_level()?;
        self.end_level()?;
        let Some(mut align) = self.aligns.pop() else {
            return Ok(());
        };
        self.braces = align.braces;
        let rows = self.cur.mode == Mode::Vertical;
        let model = self.final_columns(&mut align, rows)?;
        let list = std::mem::take(&mut self.cur.nodes);
        let (depth, factor) = (self.cur.depth, self.cur.factor);
        let display = matches!(self.outer.last(), Some(l) if l.mode == Mode::Math);
        let indent = if display {
            self.values.dimen(at::DISPLAYINDENT)
        } else {
            0
        };
        let mut out = Vec::with_capacity(list.len());
        for node in list {
            out.push(match node {
                Node::Unset(row) => {
                    let mut b = set_row(*row, &model, rows);
                    b.shift = indent;
                    b.display = display;
                    Node::Box(Rc::new(b))
                }
                Node::Rule(mut rule) => {
                    for (size, whole) in [
                        (&mut rule.width, model.width),
                        (&mut rule.height, model.height),
                        (&mut rule.depth, model.depth),
                    ] {
                        if *size == crate::node::RUNNING {
                            *size = whole;
                        }
                    }
                    let rule = Node::Rule(rule);
                    if indent == 0 {
                        rule
                    } else {
                        let mut b = self.hpack(vec![rule], Spec::NATURAL, None)?;
                        b.shift = indent;
                        Node::Box(Rc::new(b))
                    }
                }
                node => node,
            });
        }
        self.pop_nest();
        if display {
            return self.end_display_align(out, depth);
        }
        (self.cur.depth, self.cur.factor) = (depth, factor);
        self.cur.nodes.append(&mut out);
        self.check_length(self.cur.nodes.len())?;
        self.build_if_on_page()
    }

    /// Works out the widths of all columns. Gives a row of empty boxes that has them.
    fn final_columns(&mut self, align: &mut Align, rows: bool) -> Run<BoxNode> {
        for i in 0..align.columns.len() {
            let column = &mut align.columns[i];
            if column.width.is_none() {
                column.skip = Glue::default();
            }
            let width = column.width.unwrap_or(0);
            column.width = Some(width);
            let taken = width.wrapping_add(column.skip.width);
            let spans = std::mem::take(&mut column.spans);
            let Some(next) = align.columns.get_mut(i + 1) else {
                break;
            };
            for (more, size) in spans {
                let size = size.wrapping_sub(taken);
                if more == 1 {
                    next.width = next.width.max(Some(size));
                } else {
                    let widest = next.spans.entry(more - 1).or_insert(size);
                    *widest = size.max(*widest);
                }
            }
        }
        let mut list = vec![tab_glue(align.skip)];
        for column in &align.columns {
            let size = column.width.unwrap_or(0);
            let b = BoxNode {
                width: if rows { size } else { 0 },
                height: if rows { 0 } else { size },
                nested: 1,
                ..BoxNode::default()
            };
            list.push(Node::Unset(Box::new(Unset {
                b,
                more: 0,
                stretch: 0,
                shrink: 0,
                stretch_order: 0,
                shrink_order: 0,
            })));
            list.push(tab_glue(column.skip));
        }
        self.packing = Some(-self.cur.line.abs());
        let model = if rows {
            self.hpack(list, align.spec, None)
        } else {
            self.vpack(list, align.spec, crate::arith::MAX_DIMEN)
        };
        self.packing = None;
        model
    }

    /// `&`, `\span` or `\cr` where no cell ends.
    pub fn misplaced_cell_end(&mut self) -> Run<()> {
        if self.braces.abs() > 2 {
            return self.misplaced();
        }
        self.back_input()?;
        let (token, message) = if self.braces < 0 {
            self.braces += 1;
            (Token::sign(cat::BEGIN, '{'), "Missing { inserted")
        } else {
            self.braces -= 1;
            (Token::sign(cat::END, '}'), "Missing } inserted")
        };
        self.unread(token)?;
        self.error(message)
    }

    pub fn misplaced(&mut self) -> Run<()> {
        let what = self.meaning_text(&self.now, false);
        self.error(&format!("Misplaced {what}"))
    }

    /// `}` where a cell is open.
    pub fn missing_row_end(&mut self) -> Run<()> {
        self.back_input()?;
        self.back(Token::control(frozen::CR))?;
        let escape = self.escape();
        self.error(&format!("Missing {escape}cr inserted"))
    }

    /// The brace at the end of `\noalign`.
    pub fn end_no_align(&mut self) -> Run<()> {
        self.end_paragraph()?;
        self.end_level()?;
        self.next_row()
    }
}

/// Gives a row the final size, and each of its cells the size of its column in `model`.
fn set_row(row: Unset, model: &BoxNode, rows: bool) -> BoxNode {
    let mut b = row.b;
    b.vertical = !rows;
    if rows {
        b.width = model.width;
    } else {
        b.height = model.height;
    }
    (b.order, b.sign, b.ratio) = (model.order, model.sign, model.ratio);
    b.shift = 0;
    let mut columns = model.list.iter().skip(1);
    let size_of = |node: Option<&Node>| match node {
        Some(Node::Unset(u)) if rows => u.b.width,
        Some(Node::Unset(u)) => u.b.height,
        _ => 0,
    };
    let mut out = Vec::with_capacity(b.list.len());
    for node in std::mem::take(&mut b.list) {
        let Node::Unset(cell) = node else {
            out.push(node);
            continue;
        };
        let width = size_of(columns.next());
        let mut whole = width;
        let mut blank = Vec::new();
        for _ in 0..cell.more {
            if let Some(Node::Glue(glue, _)) = columns.next() {
                whole = whole.wrapping_add(set_size(glue, model));
                blank.push(tab_glue(*glue));
            }
            let size = size_of(columns.next());
            whole = whole.wrapping_add(size);
            blank.push(Node::Box(Rc::new(BoxNode {
                vertical: !rows,
                width: if rows { size } else { 0 },
                height: if rows { 0 } else { size },
                nested: 1,
                ..BoxNode::default()
            })));
        }
        columns.next();
        out.push(Node::Box(Rc::new(set_cell(*cell, width, whole, &b, rows))));
        out.append(&mut blank);
    }
    b.list = out;
    b.hold();
    b
}
