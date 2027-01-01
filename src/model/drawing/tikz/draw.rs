//! From what was read to the sheet, where y grows downwards.

use super::place::{Form, Frame};
use super::style::{Hue, Style};
use super::words::Words;
use super::{Tikz, run};
use crate::model::base::Id;
use crate::model::base::effort::name;
use crate::model::drawing::lines::arc;
use crate::model::drawing::{Area, Ink, Paint, Picture, Sketch, Stroke, Tip, Tone, Type, Weight};

/// How far the second line of a double outline is from the first.
const DOUBLE: f32 = 3.5;

/// The lines and areas of a path.
#[derive(Debug)]
pub(super) struct PathItem {
    /// Each with whether it is closed.
    pub(super) lines: Vec<(Vec<[f32; 2]>, bool)>,
    pub(super) stroke: Option<Stroke>,
    pub(super) fill: Option<Ink>,
    pub(super) even_odd: bool,
    /// Whether the line has a gap along its middle.
    pub(super) double: bool,
    /// Whether it only helps the eye, so that nobody has to select it.
    pub(super) help: bool,
    /// The names of the nodes where it begins and ends.
    pub(super) ends: [Option<String>; 2],
}

impl PathItem {
    /// The line that a style gives.
    pub(super) fn stroke(style: &Style, color: Option<Hue>) -> Stroke {
        let hue = color.or(style.line).unwrap_or(style.color);
        let share = hue.share * style.opacity[0];
        let tone = Hue { share, ..hue }.strong();
        let [tail, tip] = style.tips;
        Stroke::new(tone, style.weight)
            .dash(style.dash)
            .tail(tail)
            .tip(tip)
    }
}

/// A node with its text.
#[derive(Debug)]
pub(super) struct NodeItem {
    pub(super) frame: Frame,
    pub(super) name: String,
    pub(super) lines: Vec<Words>,
    pub(super) font: Type,
    pub(super) tone: Tone,
    pub(super) fill: Option<Ink>,
    pub(super) outline: Option<Stroke>,
    pub(super) rounded: f64,
    pub(super) double: bool,
    /// How its lines stand to each other, and how wide the block of them is if not as its longest one.
    pub(super) align: i8,
    pub(super) wide: Option<f64>,
}

#[derive(Debug)]
pub(super) enum Item {
    Path(PathItem),
    Node(NodeItem),
}

fn flip([x, y]: [f32; 2]) -> [f32; 2] {
    [x, -y]
}

impl NodeItem {
    /// What it says on one line, in the writing of texts with formulas if `formulas` says so.
    fn said(&self, formulas: bool) -> String {
        let lines = self.lines.iter().filter(|line| !line.text.is_empty());
        let said = lines.map(|line| {
            if formulas {
                line.with_formulas()
            } else {
                line.text.clone()
            }
        });
        let said = said.collect::<Vec<_>>().join(" ");
        if said.is_empty() && formulas {
            self.name.replace('$', "\\$")
        } else if said.is_empty() {
            self.name.clone()
        } else {
            said
        }
    }

    fn draw(&self, pen: &mut Sketch<'_>) -> Area {
        let at = flip(self.frame.at.map(|v| v as f32));
        let [w, h] = self.frame.half.map(|v| v as f32);
        let paint = Paint {
            fill: self.fill,
            outline: self.outline.map(|own| {
                let stroke = own.tail(Tip::None).tip(Tip::None);
                // The outline of a shape is a little stronger than the lines between them.
                let thin = stroke.weight == Weight::Line;
                let weight = if thin { Weight::Outline } else { stroke.weight };
                Stroke { weight, ..stroke }
            }),
        };
        let shown = paint.fill.is_some() || paint.outline.is_some();
        let rect = |by: f32| {
            [
                at[0] - w + by,
                at[1] - h + by,
                2.0 * (w - by),
                2.0 * (h - by),
            ]
        };
        if shown {
            let again = self.double.then_some(DOUBLE);
            for by in [Some(0.0), again].into_iter().flatten() {
                let fill = paint.fill.filter(|_| by == 0.0);
                let paint = Paint { fill, ..paint };
                match self.frame.shape {
                    Form::Point => {}
                    Form::Rectangle => {
                        let radius = (self.rounded as f32 - by).max(0.0);
                        pen.rect(rect(by), radius, paint);
                    }
                    Form::Circle => pen.circle(at, w - by, paint),
                    Form::Ellipse => {
                        let mut ring = arc(at, [w - by, h - by], 0.0, 360.0);
                        ring.pop();
                        pen.shape(ring, paint);
                    }
                    Form::Diamond => {
                        let (w, h) = (w - 1.5 * by, h - 1.5 * by);
                        let [x, y] = at;
                        pen.shape([[x, y - h], [x + w, y], [x, y + h], [x - w, y]], paint);
                    }
                }
            }
        }
        self.write(at, pen);
        match self.frame.shape {
            Form::Circle => Area::Disc(at, w),
            _ => Area::Rect(rect(0.0)),
        }
    }

    fn write(&self, [x, y]: [f32; 2], pen: &mut Sketch<'_>) {
        let sizes = self.lines.iter().map(|line| {
            if line.formula {
                pen.measure_formula(&line.text, self.font)
            } else {
                pen.measure_line(&line.text, self.font)
            }
        });
        let sizes: Vec<_> = sizes.collect();
        let high: f32 = sizes.iter().map(|[_, above, below]| above + below).sum();
        let longest = sizes.iter().map(|[wide, ..]| *wide).fold(0.0, f32::max);
        let block = self.wide.map_or(longest, |wide| wide as f32);
        let mut top = y - high / 2.0;
        for (line, [wide, above, below]) in self.lines.iter().zip(sizes) {
            let left = match self.align {
                -1 => x - block / 2.0,
                1 => x + block / 2.0 - wide,
                _ => x - wide / 2.0,
            };
            if line.formula {
                let base = [left, top + above];
                pen.formula_on_line(base, &line.text, self.font, self.tone);
            } else {
                use crate::model::drawing::Anchor::Start;
                let middle = [left, top + (above + below) / 2.0];
                pen.text(middle, Start, &line.text, self.font, self.tone);
            }
            top += above + below;
        }
    }
}

impl PathItem {
    fn draw(self, pen: &mut Sketch<'_>) -> Area {
        let lines = self.lines.into_iter();
        let lines = lines.map(|(line, closed)| (line.into_iter().map(flip).collect(), closed));
        let lines: Vec<(Vec<[f32; 2]>, bool)> = lines.collect();
        let fill = Paint {
            fill: self.fill,
            outline: None,
        };
        if self.fill.is_some() {
            if self.even_odd {
                pen.region(lines.iter().map(|(line, _)| line.clone()).collect(), fill);
            } else {
                for (line, _) in &lines {
                    pen.shape(line.clone(), fill);
                }
            }
        }
        if let Some(stroke) = self.stroke {
            let last = lines.len() - 1;
            let plain = stroke.tail(Tip::None).tip(Tip::None);
            let (stroke, plain) = if self.double {
                let wide = |own: Stroke| Stroke {
                    weight: Weight::Strong,
                    ..own
                };
                (wide(stroke), wide(plain))
            } else {
                (stroke, plain)
            };
            for (at, (line, closed)) in lines.iter().enumerate() {
                if *closed {
                    pen.shape(line.clone(), Paint::outline(plain));
                } else {
                    let own = if at == last { stroke } else { plain };
                    pen.line(line.clone(), own);
                }
                if self.double {
                    let gap = Stroke::new(Tone::Ground, Weight::Line);
                    if *closed {
                        pen.shape(line.clone(), Paint::outline(gap));
                    } else {
                        pen.line(line.clone(), gap);
                    }
                }
            }
        }
        if self.fill.is_some() {
            Area::Region(lines.into_iter().map(|(line, _)| line).collect())
        } else {
            let first = lines.into_iter().next();
            let (mut line, closed) = first.unwrap_or_default();
            if closed {
                line.extend(line.first().copied());
            }
            Area::Along(line)
        }
    }
}

impl Picture for Tikz {
    fn sketch(&self, pen: &mut Sketch<'_>) {
        let found = {
            let measure = |words: &str, style: Type, formula: bool| {
                if formula {
                    pen.measure_formula(words, style)
                } else {
                    pen.measure_line(words, style)
                }
            };
            run(&self.text, &measure)
        };
        // The code was read before.
        let Ok(found) = found else {
            return;
        };
        let nodes = found.items.iter().filter_map(|item| match item {
            Item::Node(node) => Some(node),
            Item::Path(_) => None,
        });
        let formulas = nodes.clone().flat_map(|n| &n.lines).any(|l| l.formula);
        if formulas {
            pen.formulas_in_names();
        }
        let called = nodes.filter(|node| !node.name.is_empty());
        let called =
            called.map(|node| (node.name.clone(), name(&node.said(formulas)).into_owned()));
        let called: std::collections::BTreeMap<_, _> = called.collect();
        let (mut count, mut lines) = ([0_usize; 2], 0_usize);
        for item in found.items {
            match item {
                Item::Node(node) => {
                    let area = node.draw(pen);
                    let said = node.said(formulas);
                    if !said.is_empty() {
                        count[0] += 1;
                        pen.part(&Id::new(format!("node/{}", count[0])), said, "", area);
                    }
                }
                Item::Path(path) => {
                    let help = path.help;
                    let ends = path.ends.each_ref().map(|end| {
                        let name = end.as_ref()?;
                        Some(called.get(name).unwrap_or(name).clone())
                    });
                    let area = path.draw(pen);
                    if help {
                        continue;
                    }
                    count[1] += 1;
                    let name = if let [Some(from), Some(to)] = &ends {
                        pen.words("{from} to {to}", &[("from", from), ("to", to)])
                    } else {
                        lines += 1;
                        let number = pen.number(lines as f64, 0);
                        let english = if matches!(area, Area::Region(_)) {
                            "Area {number}"
                        } else {
                            "Line {number}"
                        };
                        pen.words(english, &[("number", &number)])
                    };
                    pen.part(&Id::new(format!("line/{}", count[1])), name, "", area);
                }
            }
        }
        let [nodes, lines] = count.map(|n| pen.number(n as f64, 0));
        let mut summary = pen.words(
            "Nodes: {nodes}, lines: {lines}",
            &[("nodes", &nodes), ("lines", &lines)],
        );
        if !self.left_out.is_empty() {
            let count = pen.number(self.left_out.len() as f64, 0);
            summary.push_str(", ");
            summary.push_str(&pen.words("left out: {count}", &[("count", &count)]));
        }
        pen.summarize(summary);
    }
}
