//! Puts lists into boxes and works out how far their spaces stretch or shrink.

use crate::arith::{Scaled, scaled_text};
use crate::engine::Machine;
use crate::font::Extent;
use crate::host::{Run, Stop};
use crate::node::{BoxNode, GlueKind, Node, RUNNING, Sign};
use crate::param::at;
use std::rc::Rc;

/// How many boxes may lie in each other, which uses the stack of the program.
const NESTED: u32 = 1_000;

/// How large a box should be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Spec {
    Exactly(Scaled),
    Spread(Scaled),
}

impl Spec {
    pub const NATURAL: Spec = Spec::Spread(0);
}

/// How bad it is to stretch or shrink by `t` when `s` is there: 0 is good, 10000 is the worst.
pub(crate) fn badness(t: Scaled, s: Scaled) -> i32 {
    if t == 0 {
        return 0;
    }
    if s <= 0 {
        return 10_000;
    }
    // Sizes that went over the largest one can be far below 0.
    let r = if t <= 7_230_584 {
        t.wrapping_mul(297) / s
    } else if s >= 1_663_497 {
        t / (s / 297)
    } else {
        t
    };
    if r > 1290 {
        10_000
    } else {
        r.wrapping_mul(r).wrapping_mul(r).wrapping_add(0o400_000) / 0o1_000_000
    }
}

/// How much the spaces of a list can change, for each order of infinity.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Totals {
    stretch: [i32; 4],
    shrink: [i32; 4],
}

impl Totals {
    pub fn of(list: &[Node]) -> Totals {
        let mut totals = Totals::default();
        for node in list {
            if let Node::Glue(glue, _) = node {
                totals.add(glue);
            }
        }
        totals
    }

    /// How far it stretches, with the highest order of infinity.
    pub fn stretch(&self) -> (Scaled, u8) {
        let order = highest(&self.stretch);
        (self.stretch[usize::from(order)], order)
    }

    pub fn shrink(&self) -> (Scaled, u8) {
        let order = highest(&self.shrink);
        (self.shrink[usize::from(order)], order)
    }

    fn add(&mut self, glue: &crate::arith::Glue) {
        let s = &mut self.stretch[usize::from(glue.stretch_order)];
        *s = s.wrapping_add(glue.stretch);
        let s = &mut self.shrink[usize::from(glue.shrink_order)];
        *s = s.wrapping_add(glue.shrink);
    }
}

fn highest(totals: &[i32; 4]) -> u8 {
    (1..4_u8)
        .rev()
        .find(|i| totals[usize::from(*i)] != 0)
        .unwrap_or(0)
}

fn rule_or_zero(size: Scaled) -> Scaled {
    if size == RUNNING { Scaled::MIN } else { size }
}

/// Which box the message is about, and what was wrong with it.
struct Trouble {
    badness: i32,
    over: Scaled,
}

impl Machine<'_> {
    pub fn extent(&self, font: u16, c: char) -> Extent {
        self.fonts
            .get(usize::from(font))
            .and_then(|f| f.extent(c))
            .unwrap_or_default()
    }

    /// Width, height and depth of a node in a horizontal list.
    pub fn node_width(&self, node: &Node) -> Scaled {
        match node {
            Node::Char(f, c) => self.extent(*f, *c).width,
            Node::Ligature(l) => self.extent(l.font, l.sign).width,
            Node::Box(b) => b.width,
            Node::Unset(u) => u.b.width,
            Node::Rule(r) => r.width.max(0),
            Node::Pdf(p) => p.size().map_or(0, |r| r.width),
            Node::Kern(w, _) | Node::Math(w, _) => *w,
            _ => 0,
        }
    }

    fn across(&self, node: &Node) -> (Scaled, Scaled, Scaled) {
        match node {
            Node::Char(f, c) => {
                let e = self.extent(*f, *c);
                (e.width, e.height, e.depth)
            }
            Node::Ligature(l) => {
                let e = self.extent(l.font, l.sign);
                (e.width, e.height, e.depth)
            }
            Node::Box(b) => (b.width, b.height - b.shift, b.depth + b.shift),
            Node::Unset(u) => (u.b.width, u.b.height, u.b.depth),
            Node::Rule(r) => (r.width, rule_or_zero(r.height), rule_or_zero(r.depth)),
            Node::Pdf(p) => p.size().map_or((0, 0, 0), |r| (r.width, r.height, r.depth)),
            Node::Kern(w, _) | Node::Math(w, _) => (*w, 0, 0),
            _ => (0, 0, 0),
        }
    }

    /// `\hbox`. `moved` takes what belongs between the lines; without it, it stays in the box.
    pub fn hpack(
        &mut self,
        mut list: Vec<Node>,
        spec: Spec,
        moved: Option<&mut Vec<Node>>,
    ) -> Run<BoxNode> {
        if let Some(moved) = moved {
            let mut stay = Vec::with_capacity(list.len());
            for node in list {
                match node {
                    Node::Adjust(inner) => moved.extend(inner),
                    Node::Mark(..) | Node::Insert(_) => moved.push(node),
                    _ => stay.push(node),
                }
            }
            list = stay;
        }
        let (mut b, totals) = self.measure(&list);
        b.list = list;
        b.hold();
        self.set_glue(&mut b, spec, &totals)?;
        Ok(b)
    }

    /// `\hbox` for a line of a paragraph, where the fonts may change as well.
    pub fn hpack_line(
        &mut self,
        mut list: Vec<Node>,
        width: Scaled,
        moved: &mut Vec<Node>,
    ) -> Run<BoxNode> {
        if self.values.int(at::PDFADJUSTSPACING) > 0 {
            let (b, totals) = self.measure(&list);
            let excess = i64::from(width) - i64::from(b.width);
            let mut flex = self.flex(&list, &mut None);
            self.add_margins(&list, &mut flex);
            let (room, order) = if excess > 0 {
                (flex.up, totals.stretch().1)
            } else {
                (flex.down, totals.shrink().1)
            };
            if excess != 0 && room > 0 && order == 0 {
                #[expect(clippy::cast_precision_loss, reason = "sizes are small")]
                let ratio = excess as f64 / room as f64;
                if (ratio * 1000.0).round() == 0.0 {
                    // So little that the original leaves the line as it is.
                    let natural = Spec::Exactly(b.width);
                    let mut b = self.hpack(list, natural, Some(moved))?;
                    b.width = width;
                    return Ok(b);
                }
                self.expand_fonts(&mut list, ratio);
                self.renew_margins(&mut list);
            }
        }
        self.hpack(list, Spec::Exactly(width), Some(moved))
    }

    /// The natural size of a horizontal list.
    fn measure(&self, list: &[Node]) -> (BoxNode, Totals) {
        let mut b = BoxNode::default();
        let mut totals = Totals::default();
        let mut flat: Vec<&Node> = Vec::with_capacity(list.len());
        for node in list {
            flat.push(node);
            if let Node::Discretionary(d) = node {
                flat.extend(&d.whole);
            }
        }
        for node in flat {
            let (mut w, mut h, mut d) = self.across(node);
            if let Node::Glue(glue, kind) = node {
                w = glue.width;
                totals.add(glue);
                if let GlueKind::Leaders(_, inner) = kind {
                    (_, h, d) = self.across(inner);
                }
            }
            b.width = b.width.wrapping_add(w);
            b.height = b.height.max(h);
            b.depth = b.depth.max(d);
        }
        (b, totals)
    }

    /// `\vbox`, with a depth of at most `deepest`.
    pub fn vpack(&mut self, list: Vec<Node>, spec: Spec, deepest: Scaled) -> Run<BoxNode> {
        let mut b = BoxNode {
            vertical: true,
            ..BoxNode::default()
        };
        let mut totals = Totals::default();
        let (mut total, mut d) = (0_i32, 0_i32);
        for node in &list {
            let mut inner_width = 0;
            match node {
                Node::Box(inner) => {
                    total = total.wrapping_add(d.wrapping_add(inner.height));
                    d = inner.depth;
                    inner_width = inner.width.wrapping_add(inner.shift);
                }
                Node::Unset(u) => {
                    total = total.wrapping_add(d.wrapping_add(u.b.height));
                    d = u.b.depth;
                    inner_width = u.b.width;
                }
                Node::Rule(r) => {
                    total = total.wrapping_add(d.wrapping_add(r.height));
                    d = r.depth;
                    inner_width = rule_or_zero(r.width);
                }
                Node::Pdf(p) => {
                    if let Some(r) = p.size() {
                        total = total.wrapping_add(d.wrapping_add(r.height));
                        d = r.depth;
                        inner_width = r.width;
                    }
                }
                Node::Glue(glue, kind) => {
                    total = total.wrapping_add(d.wrapping_add(glue.width));
                    d = 0;
                    totals.add(glue);
                    if let GlueKind::Leaders(_, inner) = kind {
                        inner_width = match &**inner {
                            Node::Box(b) => b.width,
                            Node::Rule(r) => rule_or_zero(r.width),
                            _ => 0,
                        };
                    }
                }
                Node::Kern(w, _) => {
                    total = total.wrapping_add(d.wrapping_add(*w));
                    d = 0;
                }
                _ => {}
            }
            b.width = b.width.max(inner_width);
        }
        if d > deepest {
            total = total.wrapping_add(d - deepest);
            d = deepest;
        }
        b.depth = d;
        b.height = total;
        b.list = list;
        b.hold();
        self.set_glue(&mut b, spec, &totals)?;
        Ok(b)
    }

    /// Brings a box with its natural size to the size it should have.
    fn set_glue(&mut self, b: &mut BoxNode, spec: Spec, totals: &Totals) -> Run<()> {
        b.nested = 1 + b.list.iter().map(nested).max().unwrap_or(0);
        if b.nested > NESTED {
            return Err(Stop::Limit("boxes in each other"));
        }
        let natural = if b.vertical { b.height } else { b.width };
        let (size, excess) = match spec {
            Spec::Exactly(size) => (size, size.wrapping_sub(natural)),
            Spec::Spread(more) => (natural.wrapping_add(more), more),
        };
        if b.vertical {
            b.height = size;
        } else {
            b.width = size;
        }
        self.badness = 0;
        if excess == 0 {
            return Ok(());
        }
        let stretching = excess > 0;
        let parts = if stretching {
            &totals.stretch
        } else {
            &totals.shrink
        };
        let order = highest(parts);
        let total = parts[usize::from(order)];
        b.order = order;
        b.sign = if stretching {
            Sign::Stretching
        } else {
            Sign::Shrinking
        };
        if total == 0 {
            b.sign = Sign::Normal;
        } else {
            b.ratio = f64::from(excess.wrapping_abs()) / f64::from(total);
        }
        if b.list.is_empty() || order != 0 {
            return Ok(());
        }
        let limit = if b.vertical {
            at::VBADNESS
        } else {
            at::HBADNESS
        };
        let limit = self.values.int(limit);
        if stretching {
            self.badness = badness(excess, total);
            if self.badness > limit {
                return self.report_box(
                    b,
                    &Trouble {
                        badness: self.badness,
                        over: 0,
                    },
                );
            }
            return Ok(());
        }
        let over = excess.wrapping_neg();
        if total < over {
            self.badness = 1_000_000;
            b.ratio = 1.0;
            let fuzz = if b.vertical { at::VFUZZ } else { at::HFUZZ };
            if over - total > self.values.dimen(fuzz) || limit < 100 {
                let rule = self.values.dimen(at::OVERFULLRULE);
                if !b.vertical
                    && self.packing.is_none_or(|l| l > 0)
                    && rule > 0
                    && over - total > self.values.dimen(fuzz)
                {
                    b.list.push(Node::Rule(crate::node::Rule {
                        width: rule,
                        height: RUNNING,
                        depth: RUNNING,
                    }));
                }
                return self.report_box(
                    b,
                    &Trouble {
                        badness: 0,
                        over: over - total,
                    },
                );
            }
            return Ok(());
        }
        self.badness = badness(over, total);
        if self.badness > limit {
            return self.report_box(
                b,
                &Trouble {
                    badness: -self.badness,
                    over: 0,
                },
            );
        }
        Ok(())
    }

    /// Says in the log that a box is too full or too empty.
    fn report_box(&mut self, b: &BoxNode, trouble: &Trouble) -> Run<()> {
        if self.quiet {
            return Ok(());
        }
        let kind = if b.vertical { "\\vbox" } else { "\\hbox" };
        let high = if b.vertical { "high" } else { "wide" };
        let mut text = String::from("\n");
        text.push_str(&match trouble.badness {
            0 => format!(
                "Overfull {kind} ({}pt too {high}",
                scaled_text(trouble.over)
            ),
            n if n > 100 => format!("Underfull {kind} (badness {n}"),
            n if n > 0 => format!("Loose {kind} (badness {n}"),
            n => format!("Tight {kind} (badness {}", -n),
        });
        let line = self.line_number();
        text.push_str(&match self.packing {
            _ if self.page.active => ") has occurred while \\output is active".to_string(),
            Some(from) if from <= 0 => format!(") in alignment at lines {}--{line}", -from),
            Some(from) if !b.vertical => format!(") in paragraph at lines {from}--{line}"),
            _ => format!(") detected at line {line}"),
        });
        text.push('\n');
        if !b.vertical {
            let mut font = 0;
            self.short_text(&b.list, &mut font, &mut text);
            text.push('\n');
        }
        text.push_str(&self.box_text(&Node::Box(Rc::new(b.clone()))));
        text.push_str("\n\n");
        self.log_line("")?;
        self.log(&text)
    }
}

pub(crate) fn nested(node: &Node) -> u32 {
    let most = |list: &[Node]| list.iter().map(nested).max().unwrap_or(0);
    match node {
        Node::Box(b) => b.nested,
        Node::Unset(u) => u.b.nested,
        Node::Adjust(list) => 1 + most(list),
        Node::Insert(i) => 1 + most(&i.list),
        Node::Glue(_, GlueKind::Leaders(_, inner)) => 1 + nested(inner),
        Node::Discretionary(d) => 1 + most(&d.before).max(most(&d.after)).max(most(&d.whole)),
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::badness;

    #[test]
    fn badness_grows_with_the_third_power() {
        assert_eq!(badness(0, 0), 0);
        assert_eq!(badness(65_536, 65_536), 100);
        assert_eq!(badness(65_536, 131_072), 12);
        assert_eq!(badness(65_536, 0), 10_000);
        assert_eq!(badness(1 << 29, 1 << 20), 10_000);
    }
}
