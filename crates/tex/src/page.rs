//! Cuts the main vertical list into pages, hands them to `\output`, and splits boxes with `\vsplit`.

use crate::arith::{Glue, MAX_DIMEN, Scaled, scaled_text, x_over_n};
use crate::engine::{Group, Machine, Mode};
use crate::host::Run;
use crate::meaning::Kind;
use crate::node::{BoxNode, GlueKind, Insertion, Node};
use crate::pack::{Spec, badness};
use crate::param::at;
use crate::prim::Prim;
use crate::token::Tokens;
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;

/// Worse than every badness: the page is too full.
const AWFUL: i32 = 0x3FFF_FFFF;
/// As bad as it gets while the page still fits.
const DEPLORABLE: i32 = 100_000;
const NEVER: i32 = 10_000;
const ALWAYS: i32 = -10_000;
/// The register that the page goes into.
const PAGE_BOX: u32 = 255;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Contents {
    /// Nothing but marks and commands for the output.
    #[default]
    Empty,
    Inserts,
    Box,
}

/// A class of `\insert` on the current page.
#[derive(Debug)]
struct Class {
    number: u32,
    height: Scaled,
    /// The insertion that has to be split, and where; nothing for its end.
    split: Option<(usize, Option<usize>)>,
    /// The last insertion that goes onto the page, as far as it is known, and at the best break.
    last: Option<usize>,
    best: Option<usize>,
}

/// What was added to the page last, for `\lastskip` and its relatives.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Last {
    pub glue: Option<Glue>,
    pub penalty: i32,
    pub kern: Scaled,
    pub number: i32,
}

impl Default for Last {
    fn default() -> Last {
        Last {
            glue: None,
            penalty: 0,
            kern: 0,
            number: -1,
        }
    }
}

/// The page that is being filled.
#[derive(Debug, Default)]
pub(crate) struct Page {
    nodes: Vec<Node>,
    contents: Contents,
    /// `\pagegoal`, `\pagetotal`, the four kinds of stretching, `\pageshrink` and `\pagedepth`.
    sizes: [Scaled; 8],
    max_depth: Scaled,
    /// The place of the best break, its cost, and the goal at that time.
    best: usize,
    cost: i32,
    best_size: Scaled,
    classes: Vec<Class>,
    pub last: Last,
    /// Whether `\output` is at work.
    pub active: bool,
    pub dead_cycles: i32,
    pub insert_penalties: i32,
    /// `\pagediscards` and `\splitdiscards`
    page_discards: Vec<Node>,
    split_discards: Vec<Node>,
    /// The marks of each class: top, first, bottom, and the first and the last of `\vsplit`.
    marks: BTreeMap<u32, [Option<Tokens>; 5]>,
    /// How many pages were given out.
    pub shipped: u32,
}

const GOAL: usize = 0;
const TOTAL: usize = 1;
const STRETCH: usize = 2;
const SHRINK: usize = 6;
const DEPTH: usize = 7;

fn size_place(prim: Prim) -> Option<usize> {
    Some(match prim {
        Prim::PageGoal => GOAL,
        Prim::PageTotal => TOTAL,
        Prim::PageStretch => STRETCH,
        Prim::PageFilStretch => 3,
        Prim::PageFillStretch => 4,
        Prim::PageFilllStretch => 5,
        Prim::PageShrink => SHRINK,
        Prim::PageDepth => DEPTH,
        _ => return None,
    })
}

/// How bad it is to end the page here: what is there, and how much it can change.
fn page_badness(total: Scaled, goal: Scaled, stretch: &[Scaled], shrink: Scaled) -> i32 {
    if total < goal {
        if stretch[1..4].iter().any(|s| *s != 0) {
            0
        } else {
            badness(goal.wrapping_sub(total), stretch[0])
        }
    } else if total.wrapping_sub(goal) > shrink {
        AWFUL
    } else {
        badness(total.wrapping_sub(goal), shrink)
    }
}

fn height_of(node: &Node) -> Option<(Scaled, Scaled)> {
    match node {
        Node::Box(b) => Some((b.height, b.depth)),
        Node::Rule(r) => Some((r.height, r.depth)),
        _ => None,
    }
}

impl Page {
    fn totals_text(&self) -> String {
        let mut out = scaled_text(self.sizes[TOTAL]);
        for (size, order) in self.sizes[STRETCH..SHRINK]
            .iter()
            .zip(["", "fil", "fill", "filll"])
        {
            if *size != 0 {
                out.push_str(&format!(" plus {}{order}", scaled_text(*size)));
            }
        }
        if self.sizes[SHRINK] != 0 {
            out.push_str(&format!(" minus {}", scaled_text(self.sizes[SHRINK])));
        }
        out
    }

    fn add_size(&mut self, place: usize, size: Scaled) {
        self.sizes[place] = self.sizes[place].wrapping_add(size);
    }

    /// The parts of a space that can change.
    fn add_glue(&mut self, glue: &Glue) {
        self.add_size(STRETCH + usize::from(glue.stretch_order), glue.stretch);
        self.add_size(SHRINK, glue.shrink);
    }

    fn remember(&mut self, node: &Node) {
        self.last = Last {
            number: node.number(),
            ..Last::default()
        };
        match node {
            Node::Glue(g, _) => self.last.glue = Some(*g),
            Node::Penalty(n) => self.last.penalty = *n,
            Node::Kern(w, _) => self.last.kern = *w,
            _ => {}
        }
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}

/// What to do with the first thing that waits for the page.
enum Step {
    Drop,
    /// Goes onto the page; its space counts if true.
    Add(bool),
    /// A place where the page can end.
    Break(i32),
    /// What follows has to be known first.
    Wait,
}

impl Machine<'_> {
    /// Whether things go onto the page and not into a box.
    pub fn is_on_page(&self) -> bool {
        self.outer.is_empty()
    }

    /// What was made for the page and is not on it yet.
    fn waiting(&mut self) -> &mut Vec<Node> {
        match self.outer.first_mut() {
            Some(list) => &mut list.nodes,
            None => &mut self.cur.nodes,
        }
    }

    fn weighted(&self, class: u32, size: Scaled) -> Scaled {
        match self.values.int(class) {
            1000 => size,
            n => x_over_n(size, 1000).unwrap_or(0).wrapping_mul(n),
        }
    }

    /// Moves what waits onto the page, and begins `\output` when the page is full.
    pub fn build_page(&mut self) -> Run<()> {
        if self.page.active || self.waiting().is_empty() {
            return Ok(());
        }
        let mut rest: VecDeque<Node> = std::mem::take(self.waiting()).into();
        let result = self.fill_page(&mut rest);
        // Nothing was added in the meantime, except by a page that was cut off.
        *self.waiting() = rest.into();
        if result? {
            self.begin_output()?;
        }
        Ok(())
    }

    /// True if `\output` has to begin.
    fn fill_page(&mut self, rest: &mut VecDeque<Node>) -> Run<bool> {
        while let Some(node) = rest.front() {
            self.step()?;
            self.page.remember(node);
            let step = self.page_step(rest)?;
            let spaces = match step {
                Step::Wait => return Ok(false),
                Step::Drop => {
                    if let Some(node) = rest.pop_front()
                        && self.values.int(at::SAVINGVDISCARDS) > 0
                    {
                        self.page.page_discards.push(node);
                    }
                    continue;
                }
                Step::Add(spaces) => spaces,
                Step::Break(penalty) => {
                    if self.try_page(penalty)? {
                        if self.cut_page(rest)? {
                            return Ok(true);
                        }
                        continue;
                    }
                    !matches!(rest.front(), Some(Node::Penalty(_)))
                }
            };
            let Some(mut node) = rest.pop_front() else {
                continue;
            };
            if spaces {
                self.add_space(&mut node)?;
            }
            let page = &mut self.page;
            if page.sizes[DEPTH] > page.max_depth {
                let more = page.sizes[DEPTH].wrapping_sub(page.max_depth);
                page.add_size(TOTAL, more);
                page.sizes[DEPTH] = page.max_depth;
            }
            page.nodes.push(node);
            let length = page.nodes.len();
            self.check_length(length)?;
        }
        Ok(false)
    }

    fn page_step(&mut self, rest: &mut VecDeque<Node>) -> Run<Step> {
        let Some(node) = rest.front() else {
            return Ok(Step::Wait);
        };
        let begun = self.page.contents == Contents::Box;
        Ok(match node {
            Node::Box(_) | Node::Rule(_) => {
                let (height, depth) = height_of(node).unwrap_or_default();
                if begun {
                    let before = self.page.sizes[DEPTH];
                    self.page.add_size(TOTAL, before.wrapping_add(height));
                    self.page.sizes[DEPTH] = depth;
                    return Ok(Step::Add(false));
                }
                if self.page.contents == Contents::Empty {
                    self.freeze_page(Contents::Box)?;
                } else {
                    self.page.contents = Contents::Box;
                }
                let skip = self.values.glue(Kind::Glue, at::TOPSKIP);
                rest.push_front(top_space(skip, height, at::TOPSKIP));
                return self.page_step_after_top(rest);
            }
            Node::Glue(..) | Node::Kern(..) | Node::Penalty(_) if !begun => Step::Drop,
            Node::Glue(..) => match self.page.nodes.last() {
                Some(before) if before.stays() => Step::Break(0),
                _ => Step::Add(true),
            },
            Node::Kern(..) => match rest.get(1) {
                None => Step::Wait,
                Some(Node::Glue(..)) => Step::Break(0),
                Some(_) => Step::Add(true),
            },
            Node::Penalty(n) => Step::Break(*n),
            Node::Insert(_) => {
                if let Some(mut node) = rest.pop_front() {
                    if let Node::Insert(insert) = &mut node {
                        self.add_insert(insert)?;
                    }
                    rest.push_front(node);
                }
                Step::Add(false)
            }
            _ => Step::Add(false),
        })
    }

    /// The space of `\topskip` is a thing like any other, and now stands first.
    fn page_step_after_top(&mut self, rest: &mut VecDeque<Node>) -> Run<Step> {
        if let Some(node) = rest.front() {
            self.page.remember(node);
        }
        self.page_step(rest)
    }

    /// Takes over `\vsize` and `\maxdepth` for the page that begins.
    fn freeze_page(&mut self, contents: Contents) -> Run<()> {
        let page = &mut self.page;
        page.contents = contents;
        page.sizes = [0; 8];
        page.sizes[GOAL] = self.values.dimen(at::VSIZE);
        page.max_depth = self.values.dimen(at::MAXDEPTH);
        page.cost = AWFUL;
        if self.values.int(at::TRACINGPAGES) > 0 {
            let goal = scaled_text(self.page.sizes[GOAL]);
            let depth = scaled_text(self.page.max_depth);
            self.log_line(&format!("%% goal height={goal}, max depth={depth}\n"))?;
        }
        Ok(())
    }

    fn add_space(&mut self, node: &mut Node) -> Run<()> {
        let width = match node {
            Node::Kern(w, _) => *w,
            Node::Glue(glue, _) => {
                self.page.add_glue(glue);
                if glue.shrink_order != 0 && glue.shrink != 0 {
                    self.error("Infinite glue shrinkage found on current page")?;
                    glue.shrink_order = 0;
                }
                glue.width
            }
            _ => return Ok(()),
        };
        let before = self.page.sizes[DEPTH];
        self.page.add_size(TOTAL, before.wrapping_add(width));
        self.page.sizes[DEPTH] = 0;
        Ok(())
    }

    /// Sees how good it is to end the page here; true if it has to end now.
    fn try_page(&mut self, penalty: i32) -> Run<bool> {
        if penalty >= NEVER {
            return Ok(false);
        }
        let page = &mut self.page;
        let s = &page.sizes;
        let bad = page_badness(s[TOTAL], s[GOAL], &s[STRETCH..SHRINK], s[SHRINK]);
        let mut cost = if bad >= AWFUL {
            bad
        } else if penalty <= ALWAYS {
            penalty
        } else if bad < NEVER {
            bad.wrapping_add(penalty)
                .wrapping_add(page.insert_penalties)
        } else {
            DEPLORABLE
        };
        if page.insert_penalties >= 10_000 {
            cost = AWFUL;
        }
        let better = cost <= page.cost;
        if better {
            page.best = page.nodes.len();
            page.best_size = page.sizes[GOAL];
            page.cost = cost;
            for class in &mut page.classes {
                class.best = class.last;
            }
        }
        if self.values.int(at::TRACINGPAGES) > 0 {
            let or_star = |n: i32| {
                if n == AWFUL {
                    "*".to_string()
                } else {
                    n.to_string()
                }
            };
            let text = format!(
                "% t={} g={} b={} p={penalty} c={}{}\n",
                self.page.totals_text(),
                scaled_text(self.page.sizes[GOAL]),
                or_star(bad),
                or_star(cost),
                if better { "#" } else { "" },
            );
            self.log_line(&text)?;
        }
        Ok(cost == AWFUL || penalty <= ALWAYS)
    }

    /// Reports a box that has the wrong kind, and throws it away.
    fn drop_box(&mut self, n: u32, message: &str) -> Run<()> {
        self.error(message)?;
        if let Some(b) = self.values.take_box(n) {
            let text = self.box_text(&Node::Box(b));
            self.log_line(&format!("The following box has been deleted:{text}\n\n"))?;
        }
        Ok(())
    }

    fn ensure_vbox(&mut self, n: u32) -> Run<()> {
        match self.values.get_box(n) {
            Some(b) if !b.vertical => {
                drop(b);
                self.drop_box(n, "Insertions can only be added to a vbox")
            }
            _ => Ok(()),
        }
    }

    /// `\insert`: counts it for the page, and finds out how much of it fits.
    fn add_insert(&mut self, insert: &mut Insertion) -> Run<()> {
        let n = insert.class;
        if self.page.contents == Contents::Empty {
            self.freeze_page(Contents::Inserts)?;
        }
        let place = match self.page.classes.binary_search_by_key(&n, |c| c.number) {
            Ok(place) => place,
            Err(place) => {
                self.new_class(place, n)?;
                place
            }
        };
        let here = self.page.nodes.len();
        let most = self.values.dimen(n);
        let need = self.weighted(n, insert.size);
        let page = &mut self.page;
        let class = &mut page.classes[place];
        if class.split.is_some() {
            page.insert_penalties = page.insert_penalties.wrapping_add(insert.cost);
            return Ok(());
        }
        class.last = Some(here);
        let room = page.sizes[GOAL]
            .wrapping_sub(page.sizes[TOTAL])
            .wrapping_sub(page.sizes[DEPTH]);
        let fits = need <= 0 || need <= room.wrapping_add(page.sizes[SHRINK]);
        if fits && insert.size.wrapping_add(class.height) <= most {
            page.sizes[GOAL] = page.sizes[GOAL].wrapping_sub(need);
            class.height = class.height.wrapping_add(insert.size);
            return Ok(());
        }
        let size = match self.values.int(n) {
            count if count <= 0 => MAX_DIMEN,
            1000 => room,
            count => x_over_n(room, count).unwrap_or(0).wrapping_mul(1000),
        };
        let size = size.min(most.wrapping_sub(class.height));
        let (at, height) = self.vertical_break(&mut insert.list, size, insert.depth)?;
        let counted = self.weighted(n, height);
        let penalty = match at.map(|at| &insert.list[at]) {
            None => ALWAYS,
            Some(Node::Penalty(n)) => *n,
            Some(_) => 0,
        };
        if self.values.int(at::TRACINGPAGES) > 0 {
            self.log_line(&format!(
                "% split{n} to {},{} p={penalty}\n",
                scaled_text(size),
                scaled_text(height)
            ))?;
        }
        let page = &mut self.page;
        let class = &mut page.classes[place];
        class.height = class.height.wrapping_add(height);
        class.split = Some((here, at));
        page.sizes[GOAL] = page.sizes[GOAL].wrapping_sub(counted);
        page.insert_penalties = page.insert_penalties.wrapping_add(penalty);
        Ok(())
    }

    fn new_class(&mut self, place: usize, n: u32) -> Run<()> {
        self.ensure_vbox(n)?;
        let b = self.values.get_box(n);
        let height = b.map_or(0, |b| b.height.wrapping_add(b.depth));
        let skip = self.values.glue(Kind::Glue, n);
        let taken = self.weighted(n, height).wrapping_add(skip.width);
        self.page.sizes[GOAL] = self.page.sizes[GOAL].wrapping_sub(taken);
        self.page.add_glue(&skip);
        let class = Class {
            number: n,
            height,
            split: None,
            last: None,
            best: None,
        };
        self.page.classes.insert(place, class);
        if skip.shrink_order != 0 && skip.shrink != 0 {
            let escape = self.escape();
            self.error(&format!(
                "Infinite glue shrinkage inserted from {escape}skip{n}"
            ))?;
        }
        Ok(())
    }

    /// Cuts the page at the best place. True if `\output` has to take it.
    fn cut_page(&mut self, rest: &mut VecDeque<Node>) -> Run<bool> {
        let mut nodes = std::mem::take(&mut self.page.nodes);
        let best = self.page.best;
        let end = if best < nodes.len() {
            nodes.get_mut(best)
        } else {
            rest.front_mut()
        };
        let penalty = match end {
            Some(Node::Penalty(n)) => std::mem::replace(n, NEVER),
            _ => NEVER,
        };
        self.values.set_int(at::OUTPUTPENALTY, penalty, true);
        for marks in self.page.marks.values_mut() {
            if marks[2].is_some() {
                marks[0] = marks[2].clone();
                marks[1] = None;
            }
        }
        let later = nodes.split_off(best.min(nodes.len()));
        for node in later.into_iter().rev() {
            rest.push_front(node);
        }
        self.page.insert_penalties = 0;
        if self.values.get_box(PAGE_BOX).is_some() {
            let escape = self.escape();
            self.drop_box(PAGE_BOX, &format!("{escape}box255 is not void"))?;
        }
        let (list, held) = self.sort_page(nodes)?;
        let (size, depth) = (self.page.best_size, self.page.max_depth);
        self.quiet = true;
        let page = self.vpack(list, Spec::Exactly(size), depth);
        self.quiet = false;
        self.values.put_box(PAGE_BOX, Some(Rc::new(page?)));
        let page = &mut self.page;
        page.nodes = held;
        page.contents = Contents::Empty;
        page.last = Last::default();
        page.sizes[DEPTH] = 0;
        page.max_depth = 0;
        page.classes.clear();
        for marks in page.marks.values_mut() {
            if marks[0].is_some() && marks[1].is_none() {
                marks[1] = marks[0].clone();
            }
        }
        if self.values.toks(at::OUTPUT).is_some() {
            let cycles = self.page.dead_cycles;
            if cycles < self.values.int(at::MAXDEADCYCLES) {
                return Ok(true);
            }
            self.error(&format!("Output loop---{cycles} consecutive dead cycles"))?;
        }
        for node in std::mem::take(&mut self.page.nodes).into_iter().rev() {
            rest.push_front(node);
        }
        self.page.page_discards.clear();
        if let Some(b) = self.values.take_box(PAGE_BOX) {
            self.ship_out(&b)?;
        }
        Ok(false)
    }

    /// Takes the insertions and marks out of what goes onto the page. Gives the page, and the
    /// insertions that have to wait for the next one.
    fn sort_page(&mut self, nodes: Vec<Node>) -> Run<(Vec<Node>, Vec<Node>)> {
        let hold = self.values.int(at::HOLDINGINSERTS) > 0;
        let mut classes = std::mem::take(&mut self.page.classes);
        let mut queues: BTreeMap<u32, Vec<Node>> = BTreeMap::new();
        if !hold {
            for class in classes.iter().filter(|c| c.best.is_some()) {
                self.ensure_vbox(class.number)?;
                let b = self.values.take_box(class.number);
                let list = b.map_or_else(Vec::new, |b| Rc::unwrap_or_clone(b).list);
                queues.insert(class.number, list);
            }
        }
        let (mut list, mut held) = (Vec::with_capacity(nodes.len()), Vec::new());
        for (i, node) in nodes.into_iter().enumerate() {
            let mut insert = match node {
                Node::Insert(insert) if !hold => insert,
                Node::Mark(class, tokens) => {
                    let marks = self.page.marks.entry(class).or_default();
                    marks[1].get_or_insert_with(|| tokens.clone());
                    marks[2] = Some(tokens.clone());
                    list.push(Node::Mark(class, tokens));
                    continue;
                }
                node => {
                    list.push(node);
                    continue;
                }
            };
            let class = classes.iter_mut().find(|c| c.number == insert.class);
            if let Some(class) = class.filter(|c| c.best.is_some())
                && let Some(queue) = queues.get_mut(&insert.class)
            {
                let mut content = std::mem::take(&mut insert.list);
                let mut wait = false;
                let last = class.best == Some(i);
                if last {
                    class.best = None;
                    if let Some((at, Some(cut))) = class.split
                        && at == i
                    {
                        let later = content.split_off(cut.min(content.len()));
                        insert.list = self.prune_top(later, insert.split, false);
                        wait = !insert.list.is_empty();
                    }
                }
                queue.append(&mut content);
                if last && let Some(queue) = queues.remove(&insert.class) {
                    let b = self.vpack(queue, Spec::NATURAL, MAX_DIMEN)?;
                    self.values.put_box(insert.class, Some(Rc::new(b)));
                }
                if !wait {
                    continue;
                }
                let b = self.vpack(std::mem::take(&mut insert.list), Spec::NATURAL, MAX_DIMEN)?;
                insert.size = b.height.wrapping_add(b.depth);
                insert.list = b.list;
            }
            self.page.insert_penalties += 1;
            held.push(Node::Insert(insert));
        }
        Ok((list, held))
    }

    fn begin_output(&mut self) -> Run<()> {
        let Some(tokens) = self.values.toks(at::OUTPUT) else {
            return Ok(());
        };
        self.page.active = true;
        self.page.dead_cycles += 1;
        self.push_nest(Mode::Vertical, true)?;
        self.cur.line = -self.cur.line;
        self.push_use(tokens, crate::input::Use::Output)?;
        self.values.open(Group::Output)?;
        self.normal_paragraph();
        self.scan_left_brace()
    }

    /// The brace at the end of `\output`.
    pub fn end_output(&mut self) -> Run<()> {
        if self.is_output_open() {
            self.error("Unbalanced output routine")?;
            while self.is_output_open() {
                self.next()?;
            }
        }
        self.end_paragraph()?;
        self.end_level()?;
        self.page.active = false;
        self.page.insert_penalties = 0;
        if self.values.get_box(PAGE_BOX).is_some() {
            let escape = self.escape();
            self.drop_box(
                PAGE_BOX,
                &format!("Output routine didn't use all of {escape}box255"),
            )?;
        }
        let mut list = std::mem::take(&mut self.page.nodes);
        list.extend(self.pop_nest());
        let waiting = self.waiting();
        list.append(waiting);
        *waiting = list;
        self.page.page_discards.clear();
        self.build_page()
    }

    /// Takes away spaces and penalties before the first box, which gets the space `split` above it.
    fn prune_top(&mut self, list: Vec<Node>, split: Glue, keep: bool) -> Vec<Node> {
        let mut out = Vec::with_capacity(list.len() + 1);
        let mut begun = false;
        for node in list {
            if begun {
                out.push(node);
            } else if let Some((height, _)) = height_of(&node) {
                begun = true;
                out.push(top_space(split, height, at::SPLITTOPSKIP));
                out.push(node);
            } else if node.stays() {
                out.push(node);
            } else if keep {
                self.page.split_discards.push(node);
            }
        }
        out
    }

    /// The best place to split a list at a height; nothing for its end. Gives the height up to
    /// there too.
    fn vertical_break(
        &mut self,
        list: &mut [Node],
        height: Scaled,
        depth: Scaled,
    ) -> Run<(Option<usize>, Scaled)> {
        self.steps += list.len() as u64;
        self.step()?;
        let mut best = (None, 0);
        let mut least = AWFUL;
        let (mut total, mut last_depth) = (0_i32, 0_i32);
        let (mut stretch, mut shrink) = ([0_i32; 4], 0_i32);
        for i in 0..=list.len() {
            let penalty = match list.get(i) {
                None => Some(ALWAYS),
                Some(Node::Glue(..)) if i > 0 && list[i - 1].stays() => Some(0),
                Some(Node::Kern(..)) => match list.get(i + 1) {
                    Some(Node::Glue(..)) => Some(0),
                    _ => None,
                },
                Some(Node::Penalty(n)) => Some(*n),
                Some(node) => {
                    if let Some((h, d)) = height_of(node) {
                        total = total.wrapping_add(last_depth).wrapping_add(h);
                        last_depth = d;
                    }
                    None
                }
            };
            if let Some(penalty) = penalty.filter(|p| *p < NEVER) {
                let bad = page_badness(total, height, &stretch, shrink);
                let cost = if bad >= AWFUL {
                    bad
                } else if penalty <= ALWAYS {
                    penalty
                } else if bad < NEVER {
                    bad.wrapping_add(penalty)
                } else {
                    DEPLORABLE
                };
                if cost <= least {
                    least = cost;
                    let at = (i < list.len()).then_some(i);
                    best = (at, total.wrapping_add(last_depth));
                }
                if cost == AWFUL || penalty <= ALWAYS {
                    break;
                }
            }
            let space = match list.get_mut(i) {
                Some(Node::Glue(glue, _)) => {
                    let s = &mut stretch[usize::from(glue.stretch_order)];
                    *s = s.wrapping_add(glue.stretch);
                    shrink = shrink.wrapping_add(glue.shrink);
                    if glue.shrink_order != 0 && glue.shrink != 0 {
                        glue.shrink_order = 0;
                        self.error("Infinite glue shrinkage found in box being split")?;
                    }
                    Some(glue.width)
                }
                Some(Node::Kern(w, _)) => Some(*w),
                _ => None,
            };
            if let Some(space) = space {
                total = total.wrapping_add(last_depth).wrapping_add(space);
                last_depth = 0;
            }
            if last_depth > depth {
                total = total.wrapping_add(last_depth.wrapping_sub(depth));
                last_depth = depth;
            }
        }
        Ok(best)
    }

    /// `\vsplit`; its number was not read yet.
    pub fn split_box(&mut self) -> Run<Option<Rc<BoxNode>>> {
        let n = self.scan_register()?;
        if !self.keyword("to")? {
            self.error("Missing `to' inserted")?;
        }
        let height = self.scan_dimen()?;
        self.page.split_discards.clear();
        for marks in self.page.marks.values_mut() {
            marks[3] = None;
            marks[4] = None;
        }
        let Some(b) = self.values.get_box(n) else {
            return Ok(None);
        };
        if !b.vertical {
            let escape = self.escape();
            self.error(&format!("{escape}vsplit needs a {escape}vbox"))?;
            return Ok(None);
        }
        self.values.take_box(n);
        let mut list = Rc::unwrap_or_clone(b).list;
        let depth = self.values.dimen(at::SPLITMAXDEPTH);
        let (cut, _) = self.vertical_break(&mut list, height, depth)?;
        let later = cut.map_or_else(Vec::new, |cut| list.split_off(cut));
        for node in &list {
            if let Node::Mark(class, tokens) = node {
                let marks = self.page.marks.entry(*class).or_default();
                marks[3].get_or_insert_with(|| tokens.clone());
                marks[4] = Some(tokens.clone());
            }
        }
        let skip = self.values.glue(Kind::Glue, at::SPLITTOPSKIP);
        let keep = self.values.int(at::SAVINGVDISCARDS) > 0;
        let later = self.prune_top(later, skip, keep);
        if !later.is_empty() {
            let b = self.vpack(later, Spec::NATURAL, MAX_DIMEN)?;
            self.values.put_box(n, Some(Rc::new(b)));
        }
        let first = self.vpack(list, Spec::Exactly(height), depth)?;
        Ok(Some(Rc::new(first)))
    }

    /// `\pagediscards` and `\splitdiscards`
    pub fn take_discards(&mut self, prim: Prim) -> Run<()> {
        let list = if prim == Prim::PageDiscards {
            std::mem::take(&mut self.page.page_discards)
        } else {
            std::mem::take(&mut self.page.split_discards)
        };
        self.cur.nodes.extend(list);
        self.check_length(self.cur.nodes.len())
    }

    /// The text of `\topmark` and its relatives; `class` is 0 without a number.
    pub fn mark(&self, prim: Prim, class: u32) -> Option<Tokens> {
        let place = match prim {
            Prim::TopMark | Prim::TopMarks => 0,
            Prim::FirstMark | Prim::FirstMarks => 1,
            Prim::BotMark | Prim::BotMarks => 2,
            Prim::SplitFirstMark | Prim::SplitFirstMarks => 3,
            _ => 4,
        };
        self.page.marks.get(&class)?[place].clone()
    }

    /// The value of `\pagegoal` and its relatives.
    pub fn page_size(&self, prim: Prim) -> Option<Scaled> {
        let place = size_place(prim)?;
        if self.page.contents == Contents::Empty && !self.page.active {
            return Some(if place == GOAL { MAX_DIMEN } else { 0 });
        }
        Some(self.page.sizes[place])
    }

    /// Assigns to `\pagegoal` and its relatives, `\deadcycles` and `\insertpenalties`.
    pub fn assign_page(&mut self, prim: Prim) -> Run<()> {
        self.optional_equals()?;
        if let Some(place) = size_place(prim) {
            self.page.sizes[place] = self.scan_dimen()?;
            return Ok(());
        }
        let n = self.scan_int()?;
        if prim == Prim::DeadCycles {
            self.page.dead_cycles = n;
        } else {
            self.page.insert_penalties = n;
        }
        Ok(())
    }

    /// Whether the document may end: everything is on a page that was given out.
    pub fn end_document(&mut self) -> Run<bool> {
        if self.page.is_empty() && self.cur.nodes.is_empty() && self.page.dead_cycles == 0 {
            return Ok(true);
        }
        self.back_input()?;
        let line = BoxNode {
            width: self.values.dimen(at::HSIZE),
            nested: 1,
            ..BoxNode::default()
        };
        self.append(Node::Box(Rc::new(line)))?;
        self.append(Node::plain_glue(Glue {
            stretch: crate::arith::UNITY,
            stretch_order: 2,
            ..Glue::default()
        }))?;
        self.append(Node::Penalty(-0o10_000_000_000))?;
        self.build_page()?;
        Ok(false)
    }

    /// What `\showlists` says about the page.
    pub fn page_state(&self, text: &mut String) {
        let page = &self.page;
        if page.nodes.is_empty() {
            return;
        }
        text.push_str("### current page:");
        if page.active {
            text.push_str(" (held over for next output)");
        }
        text.push_str(&self.nodes_text(&page.nodes));
        text.push('\n');
        if page.contents == Contents::Empty {
            return;
        }
        text.push_str(&format!("total height {}\n", page.totals_text()));
        text.push_str(&format!(" goal height {}\n", scaled_text(page.sizes[GOAL])));
        let escape = self.escape();
        for class in &page.classes {
            let n = class.number;
            let adds = scaled_text(self.weighted(n, class.height));
            text.push_str(&format!("{escape}insert{n} adds {adds}"));
            if let Some((at, _)) = class.split {
                let before = page.nodes.iter().take(at + 1);
                let count = before
                    .filter(|x| matches!(x, Node::Insert(i) if i.class == n))
                    .count();
                text.push_str(&format!(", #{count} might split"));
            }
            text.push('\n');
        }
    }
}

/// The space above the first box, so that its baseline is at `skip` if it is not too high.
fn top_space(skip: Glue, height: Scaled, param: u32) -> Node {
    let width = if skip.width > height {
        skip.width.wrapping_sub(height)
    } else {
        0
    };
    Node::Glue(Glue { width, ..skip }, GlueKind::Param(param))
}
