//! Proof trees: conclusions below their premises with a line between them, as in textbooks of logic
//! (`notation-diagrams`).

use std::collections::BTreeMap;

use super::sketch::{Anchor, Area, Dash, Picture, Sketch, Stroke, Tone, Type, Weight};
use super::texts::Texts;
use crate::model::base::{Id, ModelError};

#[cfg(test)]
mod tests;
mod text;

/// The most steps of a proof.
pub const MOST_STEPS: usize = 2_000;
/// The most steps that lie above each other.
pub const MOST_DEPTH: usize = 200;
/// How far a line reaches beyond the texts above and below it.
const BEYOND: f32 = 3.0;
/// Half the distance between the two lines of a double one.
const TWIN: f32 = 1.75;

/// The line between premises and conclusion.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ProofLine {
    /// One step.
    #[default]
    Solid,
    /// Several steps in one, or a step that can be turned around.
    Double,
    /// A step that is left out or not shown yet.
    Dashed,
    /// None: only the place says what follows from what.
    None,
}

/// A step of a [`Proof`]: a statement and what it follows from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProofStep {
    id: Id,
    words: String,
    premises: Vec<Id>,
    rule: Option<String>,
    line: ProofLine,
}

impl ProofStep {
    /// A statement that is assumed. With premises or a rule it is concluded.
    pub fn new(id: impl Into<String>, words: impl Into<String>) -> ProofStep {
        ProofStep {
            id: Id::new(id),
            words: words.into(),
            premises: Vec::new(),
            rule: None,
            line: ProofLine::Solid,
        }
    }

    /// The steps that it follows from, from left to right.
    #[must_use]
    pub fn from<I: Into<String>>(mut self, premises: impl IntoIterator<Item = I>) -> ProofStep {
        self.premises = premises.into_iter().map(Id::new).collect();
        self
    }

    /// The name of the rule, which stands beside the line. A step with a rule and without premises is
    /// an axiom and has a line above it.
    #[must_use]
    pub fn rule(mut self, name: impl Into<String>) -> ProofStep {
        self.rule = Some(name.into());
        self
    }

    /// The line above it.
    #[must_use]
    pub fn line(mut self, line: ProofLine) -> ProofStep {
        self.line = line;
        self
    }

    /// Its identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// Its statement.
    pub fn words(&self) -> &str {
        &self.words
    }
}

/// A proof as a tree: each step but the last one is a premise of one other step. The library does not
/// check whether the steps follow from each other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proof {
    steps: Vec<ProofStep>,
    /// The positions of the premises of each step.
    premises: Vec<Vec<usize>>,
    /// All steps with how many lie below them, each before its premises. The first one is the last
    /// step of the proof.
    order: Vec<(usize, usize)>,
    formulas: bool,
}

impl Proof {
    /// Checks the steps, which may come in any order.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] above [`MOST_STEPS`] or [`MOST_DEPTH`],
    /// [`ModelError::DuplicateId`] for an identity that two steps have,
    /// [`ModelError::UnknownId`] for a premise that is not there, and
    /// [`ModelError::InvalidDomain`] if the steps are no tree: a step is a premise twice, or there is
    /// not exactly one last step.
    pub fn new(steps: Vec<ProofStep>) -> Result<Proof, ModelError> {
        if steps.len() > MOST_STEPS {
            return Err(ModelError::LimitExceeded { limit: "steps" });
        }
        let mut known = BTreeMap::new();
        for (at, step) in steps.iter().enumerate() {
            if known.insert(&step.id, at).is_some() {
                let id = step.id.clone();
                return Err(ModelError::DuplicateId { id });
            }
        }
        let mut used = vec![false; steps.len()];
        let mut premises = Vec::with_capacity(steps.len());
        for step in &steps {
            let mut own = Vec::with_capacity(step.premises.len().min(steps.len()));
            for id in &step.premises {
                let found = known.get(id).copied();
                let at = found.ok_or_else(|| ModelError::UnknownId { id: id.clone() })?;
                if std::mem::replace(&mut used[at], true) {
                    return Err(ModelError::InvalidDomain);
                }
                own.push(at);
            }
            premises.push(own);
        }
        let mut order = Vec::with_capacity(steps.len());
        let mut left: Vec<_> = (0..steps.len())
            .filter(|at| !used[*at])
            .map(|at| (at, 0))
            .collect();
        if left.len() > 1 {
            return Err(ModelError::InvalidDomain);
        }
        while let Some((at, depth)) = left.pop() {
            if depth >= MOST_DEPTH {
                return Err(ModelError::LimitExceeded { limit: "depth" });
            }
            order.push((at, depth));
            left.extend(premises[at].iter().rev().map(|at| (*at, depth + 1)));
        }
        // What was not reached goes around in a circle.
        if order.len() < steps.len() {
            return Err(ModelError::InvalidDomain);
        }
        Ok(Proof {
            steps,
            premises,
            order,
            formulas: false,
        })
    }

    /// Statements and rules have formulas between dollar signs. Without the feature `math` they stay
    /// as they are written.
    #[must_use]
    pub fn formulas(mut self) -> Proof {
        self.formulas = true;
        self
    }

    /// Its steps, as the host gave them.
    pub fn steps(&self) -> &[ProofStep] {
        &self.steps
    }

    /// The statement that is proved; none if there are no steps.
    pub fn conclusion(&self) -> Option<&ProofStep> {
        self.order.first().map(|(at, _)| &self.steps[*at])
    }

    /// Whether a step has a line above it.
    fn is_ruled(&self, at: usize) -> bool {
        let step = &self.steps[at];
        step.line != ProofLine::None && (step.rule.is_some() || !self.premises[at].is_empty())
    }

    fn say(&self, at: usize, pen: &Sketch<'_>) -> String {
        let mut said = Vec::new();
        let step = &self.steps[at];
        if let Some(rule) = &step.rule {
            let known = self.premises[at].is_empty();
            let words = if known { "axiom {rule}" } else { "by {rule}" };
            said.push(pen.words(words, &[("rule", rule)]));
        }
        if !self.premises[at].is_empty() {
            let names = self.premises[at].iter();
            let names = names.map(|at| self.steps[*at].words.as_str());
            let names = names.collect::<Vec<_>>().join("; ");
            said.push(pen.words("from {names}", &[("names", &names)]));
        }
        if said.is_empty() {
            said.push(pen.words("assumption", &[]));
        }
        said.join("; ")
    }
}

/// Where a step stands, counted from the middle of the step below it.
#[derive(Clone, Copy, Debug, Default)]
struct Spot {
    x: f32,
    /// Half as wide as its text, and as the line above it.
    half: f32,
    line: f32,
}

impl Proof {
    /// The places of all steps. Premises stand side by side, as near to each other as the trees above
    /// them let them, and the conclusion in the middle below them.
    fn spots(&self, sizes: &[[f32; 3]], rules: &[f32], gap: f32) -> Vec<Spot> {
        let mut spots = vec![Spot::default(); self.steps.len()];
        // How far the tree of a step reaches to both sides of its middle, from it upwards.
        let mut edges: Vec<Vec<[f32; 2]>> = vec![Vec::new(); self.steps.len()];
        for (at, _) in self.order.iter().rev() {
            let half = sizes[*at][0] / 2.0;
            let mut whole: Vec<[f32; 2]> = Vec::new();
            let mut places = Vec::with_capacity(self.premises[*at].len());
            for premise in &self.premises[*at] {
                let own = std::mem::take(&mut edges[*premise]);
                let near = whole.iter().zip(&own).map(|(a, b)| a[1] - b[0] + gap);
                let x = near.reduce(f32::max).unwrap_or(0.0);
                for (level, [low, high]) in own.iter().enumerate() {
                    let moved = [low + x, high + x];
                    match whole.get_mut(level) {
                        Some(edge) => *edge = [edge[0].min(moved[0]), edge[1].max(moved[1])],
                        None => whole.push(moved),
                    }
                }
                places.push(x);
            }
            let ends = self.premises[*at].iter().zip(&places);
            let ends =
                ends.map(|(premise, x)| [x - spots[*premise].half, x + spots[*premise].half]);
            let span = ends
                .reduce(|a, b| [a[0].min(b[0]), a[1].max(b[1])])
                .unwrap_or_default();
            let middle = f32::midpoint(span[0], span[1]);
            for (premise, x) in self.premises[*at].iter().zip(places) {
                spots[*premise].x = x - middle;
            }
            let line = half.max((span[1] - span[0]) / 2.0) + BEYOND;
            spots[*at] = Spot { x: 0.0, half, line };
            let low = if self.is_ruled(*at) { line } else { half };
            // A rule stands where a line would end, even if there is none.
            let named = self.steps[*at].rule.is_some();
            let high = if named { line + rules[*at] } else { low };
            let mut own = Vec::with_capacity(whole.len() + 1);
            own.push([-low, high]);
            own.extend(
                whole
                    .iter()
                    .map(|[low, high]| [low - middle, high - middle]),
            );
            edges[*at] = own;
        }
        // From below to above each step gets its place on the sheet.
        for (at, _) in &self.order {
            let x = spots[*at].x;
            for premise in &self.premises[*at] {
                spots[*premise].x += x;
            }
        }
        spots
    }
}

impl Picture for Proof {
    fn sketch(&self, pen: &mut Sketch<'_>) {
        let texts = Texts {
            formulas: self.formulas,
        };
        if self.formulas {
            pen.formulas_in_names();
        }
        let space = pen.spacing();
        let sizes = self.steps.iter();
        let sizes: Vec<_> = sizes
            .map(|s| texts.measure(&s.words, Type::Label, pen))
            .collect();
        let rules = self.steps.iter().map(|step| match &step.rule {
            Some(rule) => texts.measure(rule, Type::Small, pen)[0] + space.control,
            None => 0.0,
        });
        let rules: Vec<f32> = rules.collect();
        let spots = self.spots(&sizes, &rules, space.group * 1.5);
        // All steps of a level stand on one line, however high their formulas are.
        let levels = self
            .order
            .iter()
            .map(|(_, depth)| depth + 1)
            .max()
            .unwrap_or(0);
        let mut reach = vec![[0.0_f32; 2]; levels];
        for (at, depth) in &self.order {
            let [_, above, below] = sizes[*at];
            reach[*depth] = [reach[*depth][0].max(above), reach[*depth][1].max(below)];
        }
        let gap = space.control;
        let mut baselines = Vec::with_capacity(levels);
        let mut y = 0.0;
        for (level, [above, _]) in reach.iter().enumerate() {
            baselines.push(y);
            let next = reach.get(level + 1).map_or(0.0, |[_, below]| *below);
            y -= above + 2.0 * gap + next;
        }
        for (at, depth) in &self.order {
            let (step, spot) = (&self.steps[*at], spots[*at]);
            let y = baselines[*depth] - reach[*depth][0] - gap;
            let (left, right) = (spot.x - spot.line, spot.x + spot.line);
            if self.is_ruled(*at) {
                let stroke = Stroke::new(Tone::Ink, Weight::Line);
                let offsets: &[f32] = match step.line {
                    ProofLine::Double => &[-TWIN, TWIN],
                    _ => &[0.0],
                };
                let dash = if step.line == ProofLine::Dashed {
                    Dash::Dashed
                } else {
                    Dash::Solid
                };
                for by in offsets {
                    pen.line([[left, y + by], [right, y + by]], stroke.dash(dash));
                }
            }
            if let Some(rule) = &step.rule {
                texts.put(
                    [right, y],
                    Anchor::Right,
                    rule,
                    Type::Small,
                    Tone::Quiet,
                    pen,
                );
            }
            let place = [spot.x, baselines[*depth]];
            texts.on_line(place, &step.words, Type::Label, Tone::Ink, pen);
        }
        // From the premises to what follows from them, as one reads a proof.
        for (at, depth) in self.order.iter().rev() {
            let (spot, [w, above, below]) = (spots[*at], sizes[*at]);
            let area = [
                spot.x - w / 2.0,
                baselines[*depth] - above,
                w,
                above + below,
            ];
            let name = self.steps[*at].words.clone();
            let detail = self.say(*at, pen);
            pen.part(&self.steps[*at].id, name, detail, Area::Rect(area));
        }
        let Some(last) = self.conclusion() else {
            return;
        };
        let assumed = (0..self.steps.len())
            .filter(|at| self.premises[*at].is_empty() && self.steps[*at].rule.is_none());
        let (steps, assumed) = (self.steps.len() as f64, assumed.count() as f64);
        let (steps, assumed) = (pen.number(steps, 0), pen.number(assumed, 0));
        let values = [
            ("words", last.words.as_str()),
            ("steps", &steps),
            ("assumed", &assumed),
        ];
        let said = "Proof of {words}; statements: {steps}, assumptions: {assumed}";
        pen.summarize(pen.words(said, &values));
    }
}
