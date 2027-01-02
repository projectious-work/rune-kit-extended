//! Builds lists and boxes: the commands that put something on the page.

use crate::arith::{Glue, Scaled, UNITY, scaled_text};
use crate::engine::{Group, Machine, Mode};
use crate::host::Run;
use crate::list::{IGNORE_DEPTH, Language, Pending, Purpose};
use crate::meaning::{Kind, Meaning};
use crate::noad::{Atom, Field, Noad};
use crate::node::{
    BoxNode, Discretionary, GlueKind, Insertion, KernKind, LeaderKind, Node, RUNNING, Rule, Whatsit,
};
use crate::pack::Spec;
use crate::param::at;
use crate::prim::Prim;
use crate::token::{Token, cat, frozen};
use std::rc::Rc;

/// The thickness of a rule without a size.
const DEFAULT_RULE: Scaled = 26_214;
/// The longest third part of `\discretionary`.
const MOST_WHOLE: usize = 255;

fn infinite(stretch: i32, stretch_order: u8, shrink: i32) -> Glue {
    Glue {
        width: 0,
        stretch,
        shrink,
        stretch_order,
        shrink_order: u8::from(shrink != 0),
    }
}

impl Machine<'_> {
    pub fn back_with_error(&mut self, message: &str) -> Run<()> {
        self.back_input()?;
        self.error(message)
    }

    /// Says that a command does not fit the mode.
    pub fn illegal_case(&mut self) -> Run<()> {
        let what = self.meaning_text(&self.now, false);
        let mode = self.mode_text();
        self.error(&format!("You can't use `{what}' in {mode}"))
    }

    /// Puts in what ends the group that is open.
    pub fn off_save(&mut self) -> Run<()> {
        match self.values.group() {
            None => {
                let what = self.meaning_text(&self.now, false);
                self.error(&format!("Extra {what}"))
            }
            Some(Group::SemiSimple) => {
                self.back_input()?;
                self.back(Token::control(frozen::END_GROUP))?;
                let escape = self.escape();
                self.error(&format!("Missing {escape}endgroup inserted"))
            }
            Some(Group::MathShift) => self.missing_dollar(),
            Some(Group::MathLeft) => self.missing_right(),
            Some(_) => {
                self.back_input()?;
                self.back(Token::sign(cat::END, '}'))?;
                self.error("Missing } inserted")
            }
        }
    }

    /// Ends the group and puts the tokens of `\aftergroup` into the text.
    pub fn end_level(&mut self) -> Run<()> {
        let after = self.values.close();
        if after.is_empty() {
            return Ok(());
        }
        // They count as put back, which matters for the braces of a table.
        for token in &after {
            if token.has_cat(cat::BEGIN) {
                self.braces = self.braces.wrapping_sub(1);
            } else if token.has_cat(cat::END) {
                self.braces = self.braces.wrapping_add(1);
            }
        }
        self.push_list(after.into())
    }

    /// `}`
    pub fn right_brace(&mut self) -> Run<()> {
        match self.values.group() {
            None => self.error("Too many }'s"),
            Some(Group::Simple) => self.end_level(),
            Some(Group::SemiSimple) => {
                self.braces = self.braces.wrapping_add(1);
                let escape = self.escape();
                self.error(&format!("Extra }}, or forgotten {escape}endgroup"))
            }
            Some(Group::HBox | Group::AdjustedHBox) => self.package(false),
            Some(Group::VBox) => {
                self.end_paragraph()?;
                self.package(false)
            }
            Some(Group::VTop) => {
                self.end_paragraph()?;
                self.package(true)
            }
            Some(Group::Discretionary) => self.next_part(),
            Some(Group::Insert) => self.end_insert(),
            Some(Group::Math) => self.end_math_group(),
            Some(Group::VCenter) => self.end_vcenter(),
            Some(Group::MathChoice) => self.end_choice(),
            Some(Group::MathShift) => {
                self.braces = self.braces.wrapping_add(1);
                self.error("Extra }, or forgotten $")
            }
            Some(Group::MathLeft) => {
                self.braces = self.braces.wrapping_add(1);
                let escape = self.escape();
                self.error(&format!("Extra }}, or forgotten {escape}right"))
            }
            Some(Group::Align) => self.missing_row_end(),
            Some(Group::NoAlign) => self.end_no_align(),
            Some(Group::Output) => self.end_output(),
        }
    }

    pub fn begin_everything(&mut self, index: u32) -> Run<()> {
        match self.values.toks(index) {
            Some(tokens) => self.push_list(tokens),
            None => Ok(()),
        }
    }

    /// What resets itself after each paragraph.
    pub fn normal_paragraph(&mut self) {
        if self.values.int(at::LOOSENESS) != 0 {
            self.values.set_int(at::LOOSENESS, 0, false);
        }
        if self.values.dimen(at::HANGINDENT) != 0 {
            self.values.set_dimen(at::HANGINDENT, 0, false);
        }
        if self.values.int(at::HANGAFTER) != 1 {
            self.values.set_int(at::HANGAFTER, 1, false);
        }
        for shape in 0..2 {
            // `\parshape` and `\interlinepenalties`
            if self.values.shape(shape).is_some() {
                self.values.set_shape(shape, None, false);
            }
        }
    }

    /// `to 3cm` or `spread 3cm`
    pub fn scan_size_spec(&mut self) -> Run<Spec> {
        Ok(if self.keyword("to")? {
            Spec::Exactly(self.scan_dimen()?)
        } else if self.keyword("spread")? {
            Spec::Spread(self.scan_dimen()?)
        } else {
            Spec::NATURAL
        })
    }

    /// The size and the brace.
    pub fn scan_spec(&mut self, group: Group, purpose: Purpose) -> Run<()> {
        let spec = self.scan_size_spec()?;
        self.pending.push(Pending::Box(purpose, spec));
        self.values.open(group)?;
        self.scan_left_brace()
    }

    /// Carries out a command that gives a box; it was read.
    pub fn begin_box(&mut self, prim: Prim, purpose: Purpose) -> Run<()> {
        let done = match prim {
            Prim::BoxOf => {
                let n = self.scan_register()?;
                self.values.take_box(n)
            }
            Prim::Copy => {
                let n = self.scan_register()?;
                self.values.get_box(n)
            }
            Prim::LastBox if self.is_page_taken() || self.is_math() => {
                self.illegal_case()?;
                None
            }
            Prim::LastBox => self.last_box(),
            Prim::VSplit => self.split_box()?,
            Prim::HBox => {
                let moves = matches!(purpose, Purpose::Append(_));
                let group = if moves && self.cur.mode == Mode::Vertical {
                    Group::AdjustedHBox
                } else {
                    Group::HBox
                };
                self.scan_spec(group, purpose)?;
                self.push_nest(Mode::Horizontal, true)?;
                return self.begin_everything(at::EVERYHBOX);
            }
            _ => {
                let group = if prim == Prim::VTop {
                    Group::VTop
                } else {
                    Group::VBox
                };
                self.scan_spec(group, purpose)?;
                self.normal_paragraph();
                self.push_nest(Mode::Vertical, true)?;
                return self.begin_everything(at::EVERYVBOX);
            }
        };
        self.end_box(purpose, done.map(Node::Box), Vec::new())
    }

    /// Whether the last thing is on the page already, where nothing can be taken away.
    fn is_page_taken(&self) -> bool {
        self.is_on_page() && self.cur.nodes.is_empty()
    }

    /// `\lastbox`
    fn last_box(&mut self) -> Option<Rc<BoxNode>> {
        if !matches!(self.cur.nodes.last(), Some(Node::Box(_))) {
            return None;
        }
        let Some(Node::Box(mut b)) = self.cur.nodes.pop() else {
            return None;
        };
        if b.shift != 0 {
            Rc::make_mut(&mut b).shift = 0;
        }
        Some(b)
    }

    /// Reads a box, or a rule for leaders.
    pub fn scan_box(&mut self, purpose: Purpose) -> Run<()> {
        self.next_not_space_or_relax()?;
        match self.now {
            Meaning::Prim(p) if p.is_box() => self.begin_box(p, purpose),
            Meaning::Prim(p @ (Prim::HRule | Prim::VRule))
                if matches!(purpose, Purpose::Leaders(_)) =>
            {
                let rule = self.scan_rule(p)?;
                self.end_box(purpose, Some(Node::Rule(rule)), Vec::new())
            }
            _ => self.back_with_error("A <box> was supposed to be here"),
        }
    }

    /// Brings a finished box to its purpose.
    fn end_box(&mut self, purpose: Purpose, node: Option<Node>, moved: Vec<Node>) -> Run<()> {
        if let Purpose::Register(n, global) = purpose {
            let value = match node {
                Some(Node::Box(b)) => Some(b),
                _ => None,
            };
            self.values.set_box(n, value, global);
            return Ok(());
        }
        let Some(mut node) = node else {
            return Ok(());
        };
        match purpose {
            Purpose::Append(shift) => {
                if let Node::Box(b) = &mut node
                    && b.shift != shift
                {
                    Rc::make_mut(b).shift = shift;
                }
                if self.cur.mode == Mode::Vertical {
                    self.append_to_vlist(node)?;
                    self.cur.nodes.extend(moved);
                    return self.build_if_on_page();
                }
                if self.is_math()
                    && let Node::Box(b) = node
                {
                    return self.append_math_box(b);
                }
                self.cur.factor = 1000;
                self.append(node)
            }
            Purpose::Leaders(kind) => {
                self.next_not_space_or_relax()?;
                let glue = match self.now {
                    Meaning::Prim(p) if p.is_skip(self.cur.mode == Mode::Vertical) => {
                        self.scan_skip(p)?
                    }
                    _ => {
                        return self.back_with_error("Leaders not followed by proper glue");
                    }
                };
                self.append(Node::Glue(glue, GlueKind::Leaders(kind, Box::new(node))))
            }
            Purpose::ShipOut => match node {
                Node::Box(b) => self.ship_out(&b),
                _ => Ok(()),
            },
            Purpose::Register(..) => Ok(()),
        }
    }

    /// The end of `\hbox`, `\vbox` or `\vtop`.
    fn package(&mut self, top: bool) -> Run<()> {
        let deepest = self.values.dimen(at::BOXMAXDEPTH);
        let adjusted = self.values.group() == Some(Group::AdjustedHBox);
        self.end_level()?;
        let Some(Pending::Box(purpose, spec)) = self.pending.pop() else {
            return Ok(());
        };
        let list = std::mem::take(&mut self.cur.nodes);
        let mut moved = Vec::new();
        let b = if self.is_horizontal() {
            self.hpack(list, spec, adjusted.then_some(&mut moved))?
        } else {
            let mut b = self.vpack(list, spec, deepest)?;
            if top {
                let height = match b.list.first() {
                    Some(Node::Box(first)) => first.height,
                    Some(Node::Rule(rule)) => rule.height,
                    _ => 0,
                };
                b.depth = b.depth.wrapping_sub(height).wrapping_add(b.height);
                b.height = height;
            }
            b
        };
        self.pop_nest();
        self.end_box(purpose, Some(Node::Box(Rc::new(b))), moved)
    }

    /// `\hrule` or `\vrule` with its sizes.
    pub fn scan_rule(&mut self, prim: Prim) -> Run<Rule> {
        let rule = if prim == Prim::VRule {
            Rule {
                width: DEFAULT_RULE,
                height: RUNNING,
                depth: RUNNING,
            }
        } else {
            Rule {
                width: RUNNING,
                height: DEFAULT_RULE,
                depth: 0,
            }
        };
        self.scan_sizes(rule)
    }

    /// The sizes after `width`, `height` and `depth`, in place of the given ones.
    pub fn scan_sizes(&mut self, mut rule: Rule) -> Run<Rule> {
        loop {
            if self.keyword("width")? {
                rule.width = self.scan_dimen()?;
            } else if self.keyword("height")? {
                rule.height = self.scan_dimen()?;
            } else if self.keyword("depth")? {
                rule.depth = self.scan_dimen()?;
            } else {
                return Ok(rule);
            }
        }
    }

    /// `\hskip`, `\vfil` and their relatives.
    pub fn scan_skip(&mut self, prim: Prim) -> Run<Glue> {
        self.nothing = false;
        Ok(match prim {
            Prim::HFil | Prim::VFil => infinite(UNITY, 1, 0),
            Prim::HFill | Prim::VFill => infinite(UNITY, 2, 0),
            Prim::HSs | Prim::VSs => infinite(UNITY, 1, UNITY),
            Prim::HFilNeg | Prim::VFilNeg => infinite(-UNITY, 1, 0),
            _ => self.scan_glue(false)?,
        })
    }

    /// Begins a paragraph.
    pub fn begin_paragraph(&mut self, indented: bool) -> Run<()> {
        self.cur.lines = 0;
        if !self.cur.inner || !self.cur.nodes.is_empty() {
            self.append(self.param_glue(at::PARSKIP))?;
        }
        self.push_nest(Mode::Horizontal, false)?;
        let language = self.language();
        self.cur.language = language.number;
        self.cur.first_language = language;
        if indented {
            self.append(self.indentation())?;
        }
        self.begin_everything(at::EVERYPAR)?;
        if self.outer.len() == 1 {
            self.build_page()?;
        }
        Ok(())
    }

    pub fn build_if_on_page(&mut self) -> Run<()> {
        if self.is_on_page() {
            self.build_page()?;
        }
        Ok(())
    }

    pub fn indentation(&self) -> Node {
        Node::Box(Rc::new(BoxNode {
            width: self.values.dimen(at::PARINDENT),
            nested: 1,
            ..BoxNode::default()
        }))
    }

    /// `\indent` and `\noindent` within a paragraph.
    pub fn indent(&mut self, indented: bool) -> Run<()> {
        if !indented {
            return Ok(());
        }
        self.cur.factor = 1000;
        self.append(self.indentation())
    }

    /// Ends the paragraph, if there is one.
    pub fn end_paragraph(&mut self) -> Run<()> {
        if !self.is_horizontal() || self.cur.inner {
            return Ok(());
        }
        if self.cur.nodes.is_empty() {
            self.pop_nest();
        } else {
            self.break_paragraph(false)?;
        }
        self.normal_paragraph();
        self.streams.count = 0;
        Ok(())
    }

    /// A command that needs vertical mode came in a paragraph or a box.
    pub fn leave_horizontal(&mut self) -> Run<()> {
        if !self.cur.inner {
            self.back_input()?;
            return self.back(Token::control(frozen::PAR));
        }
        if self.now.is(Prim::HRule) {
            let escape = self.escape();
            return self.error(&format!(
                "You can't use `{escape}hrule' here except with leaders"
            ));
        }
        self.off_save()
    }

    /// `\insert` and `\vadjust`
    pub fn begin_insert(&mut self, prim: Prim) -> Run<()> {
        let class = if prim == Prim::VAdjust {
            None
        } else {
            let mut n = self.scan_register()?;
            if n == 255 {
                let escape = self.escape();
                self.error(&format!("You can't {escape}insert255"))?;
                n = 0;
            }
            Some(n)
        };
        self.pending.push(Pending::Insert(class));
        self.values.open(Group::Insert)?;
        self.scan_left_brace()?;
        self.normal_paragraph();
        self.push_nest(Mode::Vertical, true)
    }

    fn end_insert(&mut self) -> Run<()> {
        self.end_paragraph()?;
        let split = self.values.glue(Kind::Glue, at::SPLITTOPSKIP);
        let depth = self.values.dimen(at::SPLITMAXDEPTH);
        let cost = self.values.int(at::FLOATINGPENALTY);
        self.end_level()?;
        let list = self.pop_nest();
        let b = self.vpack(list, Spec::NATURAL, crate::arith::MAX_DIMEN)?;
        let class = match self.pending.pop() {
            Some(Pending::Insert(class)) => class,
            _ => None,
        };
        self.append(match class {
            None => Node::Adjust(b.list),
            Some(class) => Node::Insert(Box::new(Insertion {
                class,
                size: b.height.wrapping_add(b.depth),
                depth,
                split,
                cost,
                list: b.list,
            })),
        })?;
        self.build_if_on_page()
    }

    /// `\unskip`, `\unkern` and `\unpenalty`
    pub fn remove_last(&mut self, prim: Prim) -> Run<()> {
        if self.is_page_taken() {
            if prim == Prim::UnSkip && self.page.last.glue.is_none() {
                return Ok(());
            }
            return self.illegal_case();
        }
        let fits = match self.cur.nodes.last() {
            Some(Node::Glue(..)) => prim == Prim::UnSkip,
            Some(Node::Kern(..)) => prim == Prim::UnKern,
            Some(Node::Penalty(_)) => prim == Prim::UnPenalty,
            _ => false,
        };
        if fits {
            self.cur.nodes.pop();
        }
        Ok(())
    }

    /// `\unhbox` and its relatives
    pub fn unpack(&mut self, prim: Prim) -> Run<()> {
        let n = self.scan_register()?;
        let Some(b) = self.values.get_box(n) else {
            return Ok(());
        };
        if self.is_math() || b.vertical == self.is_horizontal() {
            return self.error("Incompatible list can't be unboxed");
        }
        let from = self.cur.nodes.len();
        if matches!(prim, Prim::UnHCopy | Prim::UnVCopy) {
            // Copies cost as much as the work that made them.
            self.steps += b.list.len() as u64;
            self.step()?;
            self.cur.nodes.extend(b.list.iter().cloned());
        } else {
            self.values.take_box(n);
            match Rc::try_unwrap(b) {
                Ok(mut b) => self.cur.nodes.append(&mut b.list),
                Err(b) => self.cur.nodes.extend(b.list.iter().cloned()),
            }
        }
        // What went into the margins of a line belongs to the line alone.
        let is_margin = |n: &Node| matches!(n, Node::Kern(_, KernKind::Margin(_)));
        if self.cur.nodes[from..].iter().any(is_margin) {
            let mut list = self.cur.nodes.split_off(from);
            list.retain(|n| !is_margin(n));
            self.cur.nodes.append(&mut list);
        }
        self.check_length(self.cur.nodes.len())
    }

    /// `\-` and `\discretionary`
    pub fn begin_discretionary(&mut self, prim: Prim) -> Run<()> {
        let mut node = Discretionary::default();
        if prim == Prim::Hyphen {
            let id = self.font_number();
            let sign = u32::try_from(self.font(id).hyphen).ok();
            if let Some(sign) = sign.filter(|s| *s < 256).and_then(char::from_u32) {
                node.before.extend(self.letter(id, sign)?);
            }
            return self.append(Node::Discretionary(Box::new(node)));
        }
        self.append(Node::Discretionary(Box::new(node)))?;
        self.begin_part(0)
    }

    fn begin_part(&mut self, part: u8) -> Run<()> {
        self.pending.push(Pending::Discretionary(part));
        self.values.open(Group::Discretionary)?;
        self.scan_left_brace()?;
        self.push_nest(Mode::Horizontal, true)
    }

    /// The end of one of the three parts of `\discretionary`.
    fn next_part(&mut self) -> Run<()> {
        self.end_level()?;
        let mut list = std::mem::take(&mut self.cur.nodes);
        let good = |n: &Node| {
            matches!(
                n,
                Node::Char(..) | Node::Ligature(_) | Node::Box(_) | Node::Rule(_) | Node::Kern(..)
            )
        };
        if let Some(bad) = list.iter().position(|n| !good(n)) {
            self.error("Improper discretionary list")?;
            let rest = list.split_off(bad);
            let text = self.nodes_text(&rest);
            self.log_line(&format!(
                "The following discretionary sublist has been deleted:{text}\n\n"
            ))?;
        }
        self.pop_nest();
        let Some(Pending::Discretionary(part)) = self.pending.pop() else {
            return Ok(());
        };
        if part == 2 && self.is_math() && !list.is_empty() {
            let escape = self.escape();
            return self.error(&format!("Illegal math {escape}discretionary"));
        }
        let long = part == 2 && list.len() > MOST_WHOLE;
        if let Some(Node::Discretionary(d)) = self.cur.nodes.last_mut() {
            match part {
                0 => d.before = list,
                1 => d.after = list,
                _ if !long => d.whole = list,
                _ => {}
            }
        }
        if long {
            return self.error("Discretionary list is too long");
        }
        if part < 2 {
            return self.begin_part(part + 1);
        }
        Ok(())
    }

    /// `\mark` and `\marks`
    pub fn make_mark(&mut self, prim: Prim) -> Run<()> {
        let class = if prim == Prim::Marks {
            self.scan_register()?
        } else {
            0
        };
        let tokens = self.scan_text(true)?;
        self.append(Node::Mark(class, tokens))
    }

    /// `\special` and `\setlanguage`
    pub fn make_whatsit(&mut self, prim: Prim) -> Run<()> {
        let node = if prim == Prim::Special && self.keyword("shipout")? {
            Whatsit::Later(None, self.scan_text(false)?)
        } else if prim == Prim::Special {
            let tokens = self.scan_text(true)?;
            Whatsit::Special(self.list_text(&tokens))
        } else {
            if !self.is_horizontal() || self.cur.inner {
                return self.illegal_case();
            }
            let number = u8::try_from(self.scan_int()?).unwrap_or(0);
            self.cur.language = number;
            Whatsit::Language(Language {
                number,
                ..self.language()
            })
        };
        self.append(Node::Whatsit(Box::new(node)))
    }

    /// `\parshape` and the lists of penalties
    pub fn assign_shape(&mut self, prim: Prim, global: bool) -> Run<()> {
        let (place, each) = prim.shape().unwrap_or((0, 1));
        self.optional_equals()?;
        let n = usize::try_from(self.scan_int()?).unwrap_or(0);
        let mut list = Vec::new();
        for _ in 0..n.saturating_mul(each) {
            list.push(if place == 0 {
                self.scan_dimen()?
            } else {
                self.scan_int()?
            });
            self.check_length(list.len())?;
        }
        let shape = (n > 0).then(|| list.into());
        self.values.set_shape(place, shape, global);
        Ok(())
    }

    /// `\wd`, `\ht` and `\dp`
    pub fn assign_box_size(&mut self, prim: Prim) -> Run<()> {
        let n = self.scan_register()?;
        self.optional_equals()?;
        let size = self.scan_dimen()?;
        if let Some(b) = self.values.box_mut(n) {
            *match prim {
                Prim::Wd => &mut b.width,
                Prim::Ht => &mut b.height,
                _ => &mut b.depth,
            } = size;
        }
        Ok(())
    }

    /// `\prevdepth`, `\spacefactor` and `\prevgraf`
    pub fn assign_state(&mut self, prim: Prim) -> Run<()> {
        let fits = match prim {
            Prim::PrevDepth => self.cur.mode == Mode::Vertical,
            Prim::SpaceFactor => self.is_horizontal(),
            _ => true,
        };
        if !fits {
            return self.illegal_case();
        }
        self.optional_equals()?;
        if prim == Prim::PrevDepth {
            self.cur.depth = self.scan_dimen()?;
            return Ok(());
        }
        let n = self.scan_int()?;
        if prim == Prim::SpaceFactor {
            if !(1..=32_767).contains(&n) {
                return self.error(&format!("Bad space factor ({n})"));
            }
            self.cur.factor = n;
        } else {
            if n < 0 {
                let escape = self.escape();
                return self.error(&format!("Bad {escape}prevgraf ({n})"));
            }
            self.vertical_list().lines = n;
        }
        Ok(())
    }

    /// `\showbox` and `\showlists`
    pub fn show_lists(&mut self, prim: Prim) -> Run<()> {
        let text = if prim == Prim::ShowBox {
            let n = self.scan_register()?;
            let escape = self.escape();
            let content = match self.values.get_box(n) {
                Some(b) => self.box_text(&Node::Box(b)),
                None => "void".to_string(),
            };
            format!("> {escape}box{n}={content}\n\n")
        } else {
            let mut text = String::from("\n");
            self.list_state(&mut text);
            while let Some(mut outer) = self.outer.pop() {
                // The lists change places, so that each is the current one while it is shown.
                std::mem::swap(&mut self.cur, &mut outer);
                self.pending_lists.push(outer);
                self.list_state(&mut text);
            }
            while let Some(mut inner) = self.pending_lists.pop() {
                std::mem::swap(&mut self.cur, &mut inner);
                self.outer.push(inner);
            }
            text.push('\n');
            text
        };
        self.log_line(&text)?;
        self.log_message("OK")?;
        Ok(())
    }

    fn list_state(&self, text: &mut String) {
        let (mode, line) = (self.mode_text(), self.cur.line);
        text.push_str(&format!("### {mode} entered at line {}", line.abs()));
        let first = self.cur.first_language;
        let usual = first.number == 0 && first.left == 2 && first.right == 3;
        if self.is_horizontal() && !self.cur.inner && !usual {
            text.push_str(&format!(
                " (language{}:hyphenmin{},{})",
                first.number, first.left, first.right
            ));
        }
        if line < 0 {
            text.push_str(" (\\output routine)");
        }
        if self.is_on_page() {
            text.push('\n');
            self.page_state(text);
            if text.ends_with('\n') {
                text.pop();
            }
            if !self.cur.nodes.is_empty() {
                text.push_str("\n### recent contributions:");
            }
        }
        text.push_str(&self.nodes_text(&self.cur.nodes));
        text.push('\n');
        if self.is_horizontal() {
            text.push_str(&format!("spacefactor {}", self.cur.factor));
            if !self.cur.inner && self.cur.language > 0 {
                text.push_str(&format!(", current language {}", self.cur.language));
            }
        } else if self.is_math() {
            if let Some(fraction) = &self.cur.fraction {
                text.push_str("this will be denominator of:");
                let atom = Atom::Fraction(fraction.clone());
                text.push_str(&self.nodes_text(&[Noad::node(atom, Field::Empty)]));
            } else {
                return;
            }
        } else {
            let depth = match self.cur.depth {
                d if d <= IGNORE_DEPTH => "ignored".to_string(),
                d => scaled_text(d),
            };
            text.push_str(&format!("prevdepth {depth}"));
            match self.cur.lines {
                0 => {}
                1 => text.push_str(", prevgraf 1 line"),
                n => text.push_str(&format!(", prevgraf {n} lines")),
            }
        }
        text.push('\n');
    }

    /// The commands that build lists; true if this was one.
    pub fn build(&mut self, prim: Prim) -> Run<bool> {
        if self.build_math(prim)? {
            return Ok(true);
        }
        let vertical = self.cur.mode == Mode::Vertical;
        if vertical && prim.begins_paragraph() {
            self.back_input()?;
            self.begin_paragraph(true)?;
            return Ok(true);
        }
        if !vertical && prim.needs_vertical() {
            self.leave_horizontal()?;
            return Ok(true);
        }
        match prim {
            p if p.is_box() => self.begin_box(p, Purpose::Append(0))?,
            p if p.is_skip(vertical) => {
                let glue = self.scan_skip(p)?;
                let kind = if self.nothing {
                    GlueKind::Nothing
                } else {
                    GlueKind::Plain
                };
                self.append(Node::Glue(glue, kind))?;
            }
            Prim::MoveLeft | Prim::MoveRight | Prim::Raise | Prim::Lower => {
                if vertical != matches!(prim, Prim::MoveLeft | Prim::MoveRight) {
                    self.illegal_case()?;
                    return Ok(true);
                }
                let size = self.scan_dimen()?;
                let back = matches!(prim, Prim::MoveLeft | Prim::Raise);
                self.scan_box(Purpose::Append(if back { -size } else { size }))?;
            }
            Prim::Direction(_) => self.error(&format!("Improper \\{}", prim.name()))?,
            Prim::HAlign | Prim::VAlign => self.begin_align(prim)?,
            Prim::Span | Prim::Cr | Prim::CrCr => self.misplaced_cell_end()?,
            Prim::NoAlign | Prim::Omit => self.misplaced()?,
            Prim::ShipOut => self.scan_box(Purpose::ShipOut)?,
            Prim::Leaders => self.scan_box(Purpose::Leaders(LeaderKind::Aligned))?,
            Prim::CLeaders => self.scan_box(Purpose::Leaders(LeaderKind::Centered))?,
            Prim::XLeaders => self.scan_box(Purpose::Leaders(LeaderKind::Expanded))?,
            Prim::HRule | Prim::VRule => {
                let rule = self.scan_rule(prim)?;
                self.append(Node::Rule(rule))?;
                self.cur.depth = IGNORE_DEPTH;
                self.cur.factor = 1000;
            }
            Prim::KernOf => {
                let size = self.scan_dimen()?;
                self.append(Node::Kern(size, KernKind::Explicit))?;
            }
            Prim::PenaltyOf => {
                let n = self.scan_int()?;
                self.append(Node::Penalty(n))?;
                self.build_if_on_page()?;
            }
            Prim::UnSkip | Prim::UnKern | Prim::UnPenalty => self.remove_last(prim)?,
            Prim::PageDiscards | Prim::SplitDiscards => self.take_discards(prim)?,
            Prim::UnHBox | Prim::UnHCopy | Prim::UnVBox | Prim::UnVCopy => self.unpack(prim)?,
            Prim::Indent | Prim::NoIndent if vertical => {
                self.begin_paragraph(prim == Prim::Indent)?;
            }
            Prim::Indent | Prim::NoIndent => self.indent(prim == Prim::Indent)?,
            Prim::Slash | Prim::VAdjust if vertical => self.illegal_case()?,
            Prim::Slash => self.italic_correction()?,
            Prim::Space => self.append_space(true)?,
            Prim::Accent => self.make_accent()?,
            Prim::Hyphen | Prim::DiscretionaryOf => self.begin_discretionary(prim)?,
            Prim::NoBoundary => self.no_boundary()?,
            Prim::InsertOf | Prim::VAdjust => self.begin_insert(prim)?,
            Prim::MarkOf | Prim::Marks => self.make_mark(prim)?,
            Prim::Special | Prim::SetLanguage => self.make_whatsit(prim)?,
            Prim::ShowBox | Prim::ShowLists => self.show_lists(prim)?,
            Prim::Char => {
                let sign = self.scan_letter()?;
                self.set_letters(sign)?;
            }
            Prim::Par => {
                if vertical {
                    self.normal_paragraph();
                } else {
                    if self.braces < 0 {
                        // Tries to end what an open cell forgot.
                        self.off_save()?;
                    }
                    self.end_paragraph()?;
                }
                self.build_if_on_page()?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}
