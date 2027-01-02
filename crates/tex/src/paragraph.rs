//! Breaks paragraphs into lines: the breaks that look best over the whole paragraph.

use crate::arith::{Glue, Scaled};
use crate::engine::{Machine, Shape};
use crate::host::Run;
use crate::meaning::Kind;
use crate::node::{BoxNode, Discretionary, KernKind, Node};
use crate::pack::{Spec, badness};
use crate::param::at;
use std::rc::Rc;

/// More than any sum of demerits that counts.
const AWFUL: i32 = 0x3FFF_FFFF;
/// A penalty that forbids a break; its negative forces one.
const NEVER: i32 = 10_000;

/// Width, stretch in four orders, and shrink.
type Sums = [i64; 6];

fn add_glue(sums: &mut Sums, g: &Glue, sign: i64) {
    sums[0] += sign * i64::from(g.width);
    sums[1 + usize::from(g.stretch_order)] += sign * i64::from(g.stretch);
    sums[5] += sign * i64::from(g.shrink);
}

fn clamp(n: i64) -> i32 {
    i32::try_from(n).unwrap_or(if n < 0 { i32::MIN } else { i32::MAX })
}

/// A place where a line may begin.
#[derive(Clone, Copy, Debug)]
struct Active {
    /// The break that ends the line before, in the list of breaks.
    breaks: Option<usize>,
    /// The number of the line that begins here.
    line: i32,
    /// How tight the line before is: 0 very loose, 3 tight.
    fitness: u8,
    hyphenated: bool,
    demerits: i32,
    /// The sums at the place where the line begins.
    from: Sums,
}

#[derive(Clone, Copy, Debug)]
struct Break {
    /// The node where the line ends; nothing at the end of the paragraph.
    at: Option<usize>,
    before: Option<usize>,
}

/// The best way to a break for lines of a fitness.
#[derive(Clone, Copy, Debug)]
struct Best {
    demerits: i32,
    breaks: Option<usize>,
    line: i32,
}

const NONE: Best = Best {
    demerits: AWFUL,
    breaks: None,
    line: 0,
};

/// The widths of the lines.
pub(crate) struct Lines {
    shape: Option<Shape>,
    /// The last line that differs from those after it.
    last_special: i32,
    /// Indentation and width of the special lines and of the others.
    first: (Scaled, Scaled),
    second: (Scaled, Scaled),
}

impl Lines {
    /// Indentation and width of a line.
    pub fn of(&self, line: i32) -> (Scaled, Scaled) {
        if line > self.last_special {
            return self.second;
        }
        let Some(shape) = &self.shape else {
            return self.first;
        };
        let i = usize::try_from(line - 1).unwrap_or(0) * 2;
        match (shape.get(i), shape.get(i + 1)) {
            (Some(indent), Some(width)) => (*indent, *width),
            _ => self.second,
        }
    }
}

struct Penalties {
    line: i32,
    hyphen: i32,
    explicit_hyphen: i32,
    double_hyphen: i32,
    final_hyphen: i32,
    adjacent: i32,
}

/// The search for the breaks of a paragraph.
struct Search<'a> {
    nodes: &'a [Node],
    widths: &'a [Scaled],
    lines: &'a Lines,
    penalties: Penalties,
    /// Lines after this one count as equal.
    easy_line: i32,
    /// `\leftskip` and `\rightskip`
    background: Sums,
    threshold: i32,
    last_pass: bool,
    sums: Sums,
    active: Vec<Active>,
    breaks: Vec<Break>,
}

/// A break that is tried.
#[derive(Clone, Copy)]
struct Try {
    at: Option<usize>,
    penalty: i32,
    hyphenated: bool,
    /// The sums at the beginning of a line after this break.
    from: Sums,
}

impl Search<'_> {
    /// The sums at the beginning of a line after a break before node `at`.
    fn sums_after(&self, at: Option<usize>) -> Sums {
        let mut out = self.sums;
        let Some(mut i) = at else {
            return out;
        };
        if let Some(Node::Discretionary(d)) = self.nodes.get(i) {
            let (before, after, whole) = self.parts(i);
            out[0] += i64::from(whole) - i64::from(after) - i64::from(before);
            if !d.after.is_empty() {
                return out;
            }
            i += 1;
        }
        for node in &self.nodes[i..] {
            match node {
                Node::Glue(g, _) => add_glue(&mut out, g, 1),
                Node::Penalty(_) => {}
                Node::Kern(w, KernKind::Explicit) | Node::Math(w, _) => out[0] += i64::from(*w),
                _ => break,
            }
        }
        out
    }

    /// The widths of the three parts of a discretionary break.
    fn parts(&self, i: usize) -> (Scaled, Scaled, Scaled) {
        let base = self.nodes.len() + 3 * self.widths[i] as usize;
        (
            self.widths[base],
            self.widths[base + 1],
            self.widths[base + 2],
        )
    }

    fn try_break(&mut self, at: Option<usize>, penalty: i32, hyphenated: bool) {
        if penalty >= NEVER {
            return;
        }
        let this = Try {
            at,
            penalty: penalty.max(-NEVER),
            hyphenated,
            from: self.sums_after(at),
        };
        let old = std::mem::take(&mut self.active);
        let mut new = Vec::with_capacity(old.len() + 1);
        let mut best = [NONE; 4];
        let mut least = AWFUL;
        let mut class = 0;
        let mut width = 0;
        for (i, r) in old.iter().enumerate() {
            if r.line > class {
                if least < AWFUL && class != self.easy_line {
                    self.record(&this, &mut best, &mut least, &mut new);
                }
                if r.line > self.easy_line {
                    width = self.lines.second.1;
                    class = i32::MAX - 1;
                } else {
                    width = self.lines.of(r.line).1;
                    class = r.line;
                }
            }
            let only = self.last_pass && least == AWFUL && i + 1 == old.len() && new.is_empty();
            if self.consider(&this, r, width, only, &mut best, &mut least) {
                new.push(*r);
            }
        }
        if least < AWFUL {
            self.record(&this, &mut best, &mut least, &mut new);
        }
        self.active = new;
    }

    /// Looks at the line from `r` to the break; whether `r` stays a beginning for later breaks.
    fn consider(
        &self,
        this: &Try,
        r: &Active,
        width: Scaled,
        only: bool,
        best: &mut [Best; 4],
        least: &mut i32,
    ) -> bool {
        let mut line = self.background;
        for (l, (now, from)) in line.iter_mut().zip(self.sums.iter().zip(&r.from)) {
            *l += now - from;
        }
        let missing = clamp(i64::from(width) - line[0]);
        let (bad, fitness) = if missing > 0 {
            if line[2..5].iter().any(|s| *s != 0) {
                (0, 2)
            } else if missing > 7_230_584 && line[1] < 1_663_497 {
                (10_000, 0)
            } else {
                let b = badness(missing, clamp(line[1]));
                (b, if b > 99 { 0 } else { u8::from(b <= 12) + 1 })
            }
        } else {
            let over = missing.saturating_neg();
            let b = if i64::from(over) > line[5] {
                10_001
            } else {
                badness(over, clamp(line[5]))
            };
            (b, if b > 12 { 3 } else { 2 })
        };
        let mut stays = true;
        let mut forced = false;
        if bad > 10_000 || this.penalty == -NEVER {
            if only {
                forced = true;
            } else if bad > self.threshold {
                return false;
            }
            stays = false;
        } else if bad > self.threshold {
            return true;
        }
        let d = if forced {
            0
        } else {
            self.demerits(this, r, bad, fitness)
        };
        let d = d.wrapping_add(r.demerits);
        let b = &mut best[usize::from(fitness)];
        if d <= b.demerits {
            *b = Best {
                demerits: d,
                breaks: r.breaks,
                line: r.line,
            };
            *least = (*least).min(d);
        }
        stays
    }

    fn demerits(&self, this: &Try, r: &Active, bad: i32, fitness: u8) -> i32 {
        let d = self.penalties.line.wrapping_add(bad);
        let mut d = if d.wrapping_abs() >= 10_000 {
            100_000_000
        } else {
            d * d
        };
        let p = this.penalty;
        if p > 0 {
            d = d.wrapping_add(p.wrapping_mul(p));
        } else if p > -NEVER {
            d = d.wrapping_sub(p.wrapping_mul(p));
        }
        if this.hyphenated && r.hyphenated {
            d = d.wrapping_add(if this.at.is_some() {
                self.penalties.double_hyphen
            } else {
                self.penalties.final_hyphen
            });
        }
        if fitness.abs_diff(r.fitness) > 1 {
            d = d.wrapping_add(self.penalties.adjacent);
        }
        d
    }

    /// Keeps the best ways to this break as beginnings of new lines.
    fn record(&mut self, this: &Try, best: &mut [Best; 4], least: &mut i32, new: &mut Vec<Active>) {
        let more = self.penalties.adjacent.saturating_abs();
        let most = if more >= AWFUL - *least {
            AWFUL - 1
        } else {
            *least + more
        };
        for (fitness, b) in (0_u8..).zip(best.iter_mut()) {
            if b.demerits <= most {
                self.breaks.push(Break {
                    at: this.at,
                    before: b.breaks,
                });
                new.push(Active {
                    breaks: Some(self.breaks.len() - 1),
                    line: b.line + 1,
                    fitness,
                    hyphenated: this.hyphenated,
                    demerits: b.demerits,
                    from: this.from,
                });
            }
            *b = NONE;
        }
        *least = AWFUL;
    }

    /// Goes through the paragraph once; whether ways to its end were found.
    fn pass(&mut self, first_line: i32) -> bool {
        self.sums = [0; 6];
        self.breaks.clear();
        self.active = vec![Active {
            breaks: None,
            line: first_line,
            fitness: 2,
            hyphenated: false,
            demerits: 0,
            from: [0; 6],
        }];
        let nodes = self.nodes;
        // Spaces within formulas are no place to break.
        let mut free = true;
        for (i, node) in nodes.iter().enumerate() {
            if self.active.is_empty() {
                return false;
            }
            match node {
                Node::Glue(g, _) => {
                    let legal = match i.checked_sub(1).map(|i| &nodes[i]) {
                        Some(Node::Kern(_, kind)) => *kind != KernKind::Explicit,
                        Some(n) => n.stays(),
                        None => false,
                    };
                    if legal && free {
                        self.try_break(Some(i), 0, false);
                    }
                    add_glue(&mut self.sums, g, 1);
                }
                Node::Penalty(p) => self.try_break(Some(i), *p, false),
                Node::Kern(w, KernKind::Explicit) => {
                    if free && matches!(nodes.get(i + 1), Some(Node::Glue(..))) {
                        self.try_break(Some(i), 0, false);
                    }
                    self.sums[0] += i64::from(*w);
                }
                Node::Math(w, end) => {
                    free = *end;
                    if free && matches!(nodes.get(i + 1), Some(Node::Glue(..))) {
                        self.try_break(Some(i), 0, false);
                    }
                    self.sums[0] += i64::from(*w);
                }
                Node::Discretionary(d) => {
                    let (before, _, whole) = self.parts(i);
                    if d.before.is_empty() {
                        self.try_break(Some(i), self.penalties.explicit_hyphen, true);
                    } else {
                        self.sums[0] += i64::from(before);
                        self.try_break(Some(i), self.penalties.hyphen, true);
                        self.sums[0] -= i64::from(before);
                    }
                    self.sums[0] += i64::from(whole);
                }
                _ => self.sums[0] += i64::from(self.widths[i]),
            }
        }
        if self.active.is_empty() {
            return false;
        }
        self.try_break(None, -NEVER, true);
        !self.active.is_empty()
    }

    /// The best end of the paragraph, and by how many lines it misses `looseness`.
    fn best(&self, looseness: i32) -> Option<(Active, bool)> {
        let mut best = *self.active.iter().min_by_key(|a| a.demerits)?;
        if looseness == 0 {
            return Some((best, true));
        }
        let line = best.line;
        let mut reached = 0;
        for a in &self.active {
            let more = a.line - line;
            if (more < reached && looseness <= more) || (more > reached && looseness >= more) {
                best = *a;
                reached = more;
            } else if more == reached && a.demerits < best.demerits {
                best = *a;
            }
        }
        Some((best, reached == looseness))
    }
}

/// The penalty for a line by a list such as `\clubpenalties`.
fn from_list(list: &Shape, n: i32) -> i32 {
    let i = usize::try_from(n).unwrap_or(1).clamp(1, list.len());
    list.get(i - 1).copied().unwrap_or(0)
}

impl Machine<'_> {
    pub fn lines(&self) -> Lines {
        let width = self.values.dimen(at::HSIZE);
        let hang = self.values.dimen(at::HANGINDENT);
        let after = self.values.int(at::HANGAFTER);
        if let Some(shape) = self.values.shape(0) {
            let n = shape.len() / 2;
            let second = (shape[2 * n - 2], shape[2 * n - 1]);
            return Lines {
                last_special: i32::try_from(n - 1).unwrap_or(0),
                first: second,
                second,
                shape: Some(shape),
            };
        }
        let whole = (0, width);
        let hung = (hang.max(0), width.wrapping_sub(hang.wrapping_abs()));
        let (last_special, first, second) = match (hang, after) {
            (0, _) => (0, whole, whole),
            (_, n) if n < 0 => (n.saturating_neg(), hung, whole),
            (_, n) => (n, whole, hung),
        };
        Lines {
            shape: None,
            last_special,
            first,
            second,
        }
    }

    /// The width of each node; behind them those of the parts of discretionary breaks, whose
    /// number stands in the place of the node.
    fn widths(&self, nodes: &[Node]) -> Vec<Scaled> {
        let sum = |list: &[Node]| {
            list.iter()
                .fold(0_i32, |s, n| s.wrapping_add(self.node_width(n)))
        };
        let mut parts = Vec::new();
        let mut out: Vec<Scaled> = nodes
            .iter()
            .map(|n| match n {
                Node::Discretionary(d) => {
                    let Discretionary {
                        before,
                        after,
                        whole,
                    } = &**d;
                    parts.extend([sum(before), sum(after), sum(whole)]);
                    i32::try_from(parts.len() / 3 - 1).unwrap_or(0)
                }
                n => self.node_width(n),
            })
            .collect();
        out.append(&mut parts);
        out
    }

    /// No space of a paragraph may shrink without end.
    fn finite_shrink(&mut self, glue: &mut Glue, said: &mut bool) -> Run<()> {
        if glue.shrink_order == 0 || glue.shrink == 0 {
            return Ok(());
        }
        glue.shrink_order = 0;
        if std::mem::replace(said, true) {
            return Ok(());
        }
        self.error("Infinite glue shrinkage found in a paragraph")
    }

    /// Ends the paragraph: breaks it and puts its lines into the vertical list.
    /// Gives the last line; `display` if a display follows.
    pub fn break_paragraph(&mut self, display: bool) -> Run<Option<Rc<BoxNode>>> {
        let line = self.cur.line;
        let language = self.cur.first_language;
        let mut nodes = self.pop_nest();
        if matches!(nodes.last(), Some(Node::Glue(..))) {
            nodes.pop();
        }
        nodes.push(Node::Penalty(NEVER));
        nodes.push(self.param_glue(at::PARFILLSKIP));
        self.packing = Some(line);
        let result = self.break_nodes(nodes, language, display);
        self.packing = None;
        result
    }

    fn break_nodes(
        &mut self,
        mut nodes: Vec<Node>,
        language: crate::list::Language,
        display: bool,
    ) -> Run<Option<Rc<BoxNode>>> {
        let mut said = false;
        let mut background = [0; 6];
        for index in [at::LEFTSKIP, at::RIGHTSKIP] {
            let mut glue = self.values.glue(Kind::Glue, index);
            self.finite_shrink(&mut glue, &mut said)?;
            if let Some(place) = self.values.glue_mut(index) {
                *place = glue;
            }
            add_glue(&mut background, &glue, 1);
        }
        for node in &mut nodes {
            if let Node::Glue(g, _) = node {
                self.finite_shrink(g, &mut said)?;
            }
        }
        let lines = self.lines();
        let looseness = self.values.int(at::LOOSENESS);
        let first_line = self.cur.lines.saturating_add(1);
        let emergency = self.values.dimen(at::EMERGENCYSTRETCH);
        let mut second = self.values.int(at::PRETOLERANCE) < 0;
        let mut last = second && emergency <= 0;
        if second {
            nodes = self.hyphenate(nodes, language)?;
        }
        let (best, breaks) = loop {
            self.steps += nodes.len() as u64;
            self.step()?;
            let widths = self.widths(&nodes);
            let int = |index| self.values.int(index);
            let threshold = int(if second {
                at::TOLERANCE
            } else {
                at::PRETOLERANCE
            });
            let mut search = Search {
                nodes: &nodes,
                widths: &widths,
                lines: &lines,
                penalties: Penalties {
                    line: int(at::LINEPENALTY),
                    hyphen: int(at::HYPHENPENALTY),
                    explicit_hyphen: int(at::EXHYPHENPENALTY),
                    double_hyphen: int(at::DOUBLEHYPHENDEMERITS),
                    final_hyphen: int(at::FINALHYPHENDEMERITS),
                    adjacent: int(at::ADJDEMERITS),
                },
                easy_line: if looseness == 0 {
                    lines.last_special
                } else {
                    i32::MAX
                },
                background,
                threshold: threshold.min(10_000),
                last_pass: last,
                sums: [0; 6],
                active: Vec::new(),
                breaks: Vec::new(),
            };
            if search.pass(first_line)
                && let Some((best, fits)) = search.best(looseness)
                && (fits || last)
            {
                break (best, search.breaks);
            }
            if second {
                background[1] += i64::from(emergency);
                last = true;
            } else {
                second = true;
                last = emergency <= 0;
                nodes = self.hyphenate(nodes, language)?;
            }
        };
        let mut ends = Vec::new();
        let mut next = best.breaks;
        while let Some(b) = next {
            ends.push(breaks[b].at);
            next = breaks[b].before;
        }
        ends.reverse();
        self.set_lines(nodes, &ends, &lines, first_line, display)
    }

    /// Makes a box of each line and puts them into the vertical list.
    fn set_lines(
        &mut self,
        nodes: Vec<Node>,
        ends: &[Option<usize>],
        lines: &Lines,
        first_line: i32,
        display: bool,
    ) -> Run<Option<Rc<BoxNode>>> {
        let mut last_line = None;
        let mut rest = nodes.into_iter().enumerate().peekable();
        let count = i32::try_from(ends.len()).unwrap_or(i32::MAX);
        let mut start: Vec<Node> = Vec::new();
        for (i, end) in (0..).zip(ends) {
            let mut list = Vec::new();
            if !self.values.glue(Kind::Glue, at::LEFTSKIP).is_zero() {
                list.push(self.param_glue(at::LEFTSKIP));
            }
            // What follows a break inside a word stays, whatever it is.
            let inside = !start.is_empty();
            list.append(&mut start);
            if i > 0 && !inside {
                while let Some((at, node)) = rest.peek() {
                    let drops = !node.stays()
                        && !matches!(node, Node::Kern(_, k) if *k != KernKind::Explicit);
                    if Some(*at) == *end || !drops {
                        break;
                    }
                    rest.next();
                }
            }
            let mut hyphenated = false;
            for (at, mut node) in rest.by_ref() {
                let last = Some(at) == *end;
                if last {
                    match &mut node {
                        Node::Glue(..) => break,
                        Node::Kern(w, _) | Node::Math(w, _) => *w = 0,
                        Node::Discretionary(d) => {
                            hyphenated = true;
                            start = std::mem::take(&mut d.after);
                            let before = std::mem::take(&mut d.before);
                            d.whole.clear();
                            list.push(node);
                            list.extend(before);
                            break;
                        }
                        _ => {}
                    }
                }
                list.push(node);
                if last {
                    break;
                }
            }
            list.push(self.param_glue(at::RIGHTSKIP));
            let (indent, width) = lines.of(first_line.saturating_add(i));
            let mut moved = Vec::new();
            let mut b = self.hpack(list, Spec::Exactly(width), Some(&mut moved))?;
            b.shift = indent;
            let b = Rc::new(b);
            last_line = Some(b.clone());
            self.append_to_vlist(Node::Box(b))?;
            self.cur.nodes.extend(moved);
            if i + 1 < count {
                let penalty = self.line_penalty(
                    first_line.saturating_add(i),
                    i + 1,
                    count,
                    (hyphenated, display),
                );
                if penalty != 0 {
                    self.append(Node::Penalty(penalty))?;
                }
            }
        }
        self.cur.lines = first_line.saturating_sub(1).saturating_add(count);
        Ok(last_line)
    }

    /// The penalty for a page that ends after line `n` of `count`.
    fn line_penalty(
        &self,
        line: i32,
        n: i32,
        count: i32,
        (hyphenated, display): (bool, bool),
    ) -> i32 {
        let int = |index| self.values.int(index);
        let mut penalty = match self.values.shape(1) {
            Some(list) => from_list(&list, line),
            None => int(at::INTERLINEPENALTY),
        };
        penalty = penalty.wrapping_add(match self.values.shape(2) {
            Some(list) => from_list(&list, n),
            None if n == 1 => int(at::CLUBPENALTY),
            None => 0,
        });
        let (widows, widow) = if display {
            (4, at::DISPLAYWIDOWPENALTY)
        } else {
            (3, at::WIDOWPENALTY)
        };
        penalty = penalty.wrapping_add(match self.values.shape(widows) {
            Some(list) => from_list(&list, count - n),
            None if n + 1 == count => int(widow),
            None => 0,
        });
        if hyphenated {
            penalty = penalty.wrapping_add(int(at::BROKENPENALTY));
        }
        penalty
    }
}
