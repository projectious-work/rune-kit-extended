//! Draws the rules of a language with the pen of all drawings.

use super::write::begin;
use super::{Grammar, Syntax, SyntaxBox, SyntaxBoxKind, SyntaxNote, SyntaxPlaces, SyntaxTrack};
use crate::model::base::Id;
use crate::model::drawing::{
    Anchor, Area, Paint, Picture, Sketch, Stroke, Tip, Tone, Type, Weight, corners,
};

/// How much is cut off the corners of a box with described letters.
const CUT: f32 = 8.0;
/// The radius of the corners of a box for a rule, which looks square beside the round ones of letters.
const SQUARE: f32 = 2.0;
/// The most letters that are read out about a part.
const MOST_TOLD: usize = 300;

/// The syntax diagrams of all rules of a [`Grammar`], one below the other.
///
/// Letters stand in boxes with round ends, other rules in square ones, and letters described in words in
/// boxes with cut corners. The user can select each box and the name of each rule; [`SyntaxDiagram::rule_at`]
/// tells which rule a selected part names, and [`SyntaxDiagram::part_of`] finds the name of a rule.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SyntaxDiagram {
    grammar: Grammar,
    room: Width,
}

/// How wide the drawing may become before a rule continues in another row.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Width {
    #[default]
    Pane,
    Points(f64),
    Any,
}

impl SyntaxDiagram {
    /// The diagrams of these rules. Longer ones continue in further rows, so that the drawing fits
    /// into the width of its pane where its boxes allow it.
    pub fn new(grammar: Grammar) -> SyntaxDiagram {
        SyntaxDiagram {
            grammar,
            room: Width::Pane,
        }
    }

    /// The same for a width of this many points, whatever the pane has.
    #[must_use]
    pub fn room(mut self, points: f64) -> SyntaxDiagram {
        self.room = Width::Points(points);
        self
    }

    /// The same with each rule on one line.
    #[must_use]
    pub fn on_one_line(mut self) -> SyntaxDiagram {
        self.room = Width::Any;
        self
    }

    /// The rules.
    pub fn grammar(&self) -> &Grammar {
        &self.grammar
    }

    /// The rule that a part names: its own for the name over a diagram, another one for a square box.
    pub fn rule_at(&self, part: &Id) -> Option<&str> {
        let (rule, at) = match part.as_str().split_once('.') {
            Some((rule, at)) => (rule, Some(at.parse::<usize>().ok()?)),
            None => (part.as_str(), None),
        };
        let rule = self.grammar.rules().get(rule.parse::<usize>().ok()?)?;
        let Some(at) = at else {
            return Some(rule.name());
        };
        match boxes(rule.body()).get(at)? {
            Syntax::Rule(name) => Some(name),
            _ => None,
        }
    }

    /// The part that is the name over the diagram of a rule.
    pub fn part_of(&self, rule: &str) -> Option<Id> {
        self.grammar.by_name.get(rule).map(|&at| name_id(at))
    }

    /// Draws a box and names it. `told` has the text of each rule.
    fn boxed(&self, pen: &mut Sketch<'_>, item: &SyntaxBox, id: &Id, told: &[String]) {
        let area = item.area.map(|v| v as f32);
        let [x, y, w, h] = area;
        let middle = [x + w / 2.0, y + h / 2.0];
        let paint = Paint::node(match item.kind {
            SyntaxBoxKind::Rule => Tone::Series(0),
            _ => Tone::Ink,
        });
        match item.kind {
            SyntaxBoxKind::Literal => pen.rect(area, h / 2.0, paint),
            SyntaxBoxKind::Rule => pen.rect(area, SQUARE, paint),
            SyntaxBoxKind::Described => {
                let (right, below) = (x + w, y + h);
                let corners = [
                    [x + CUT, y],
                    [right - CUT, y],
                    [right, y + CUT],
                    [right, below - CUT],
                    [right - CUT, below],
                    [x + CUT, below],
                    [x, below - CUT],
                    [x, y + CUT],
                ];
                pen.shape(corners, paint);
            }
        }
        pen.text(
            middle,
            Anchor::Middle,
            &item.text,
            style(item.kind),
            Tone::Ink,
        );
        let (name, detail) = match item.kind {
            SyntaxBoxKind::Literal => {
                let letters = Syntax::literal(&item.text).to_string();
                (letters, pen.words("exactly these letters", &[]))
            }
            SyntaxBoxKind::Described => (item.text.clone(), pen.words("letters in words", &[])),
            SyntaxBoxKind::Rule if !self.grammar.has(&item.text) => {
                (item.text.clone(), pen.words("a rule that is not here", &[]))
            }
            SyntaxBoxKind::Rule => {
                let rule = self.grammar.by_name.get(&item.text);
                let told = rule.and_then(|&at| told.get(at));
                (item.text.clone(), told.cloned().unwrap_or_default())
            }
        };
        pen.part(id, name, detail, Area::Rect(area));
    }
}

/// The parts of a rule that have a box, in the order in which these are placed.
fn boxes(body: &Syntax) -> Vec<&Syntax> {
    let (mut boxes, mut open) = (Vec::new(), vec![body]);
    while let Some(part) = open.pop() {
        if part.letters().is_some() {
            boxes.push(part);
        }
        open.extend(part.inner().into_iter().rev());
    }
    boxes
}

fn name_id(rule: usize) -> Id {
    Id::new(rule.to_string())
}

fn style(kind: SyntaxBoxKind) -> Type {
    match kind {
        SyntaxBoxKind::Literal => Type::Code,
        SyntaxBoxKind::Rule | SyntaxBoxKind::Described => Type::Small,
    }
}

fn track(pen: &mut Sketch<'_>, track: &SyntaxTrack) {
    let points: Vec<_> = track.points.iter().map(|p| p.map(|v| v as f32)).collect();
    let mut stroke = Stroke::new(Tone::Quiet, Weight::Outline);
    if track.arrow {
        stroke = stroke.tip(Tip::Arrow);
    }
    pen.line(corners(&points, SyntaxPlaces::CORNER as f32), stroke);
}

impl Picture for SyntaxDiagram {
    fn sketch(&self, pen: &mut Sketch<'_>) {
        let measure = |text: &str, kind| f64::from(pen.measure(text, style(kind))[0]);
        let room = match self.room {
            Width::Pane => pen.room().map(f64::from),
            Width::Points(points) => Some(points),
            Width::Any => None,
        };
        let places = self.grammar.places(room, measure);
        for line in &places.tracks {
            track(pen, line);
        }
        // Each rule is written once, however often others name it.
        let rules = self.grammar.rules().iter();
        let told: Vec<_> = rules.map(|rule| begin(rule, MOST_TOLD)).collect();
        let mut boxes = places.boxes.iter().peekable();
        for (note, at) in &places.notes {
            let at = at.map(|v| v as f32);
            match note {
                SyntaxNote::Times(times) => {
                    let words = format!("{}\u{202f}×", pen.number(f64::from(*times), 0));
                    pen.text(at, Anchor::Below, &words, Type::Small, Tone::Quiet);
                }
                SyntaxNote::Name(rule) => {
                    let Some(name) = self.grammar.rules().get(*rule).map(|r| r.name()) else {
                        continue;
                    };
                    let area = pen.text(at, Anchor::Start, name, Type::Label, Tone::Ink);
                    pen.part(
                        &name_id(*rule),
                        name,
                        told[*rule].as_str(),
                        Area::Rect(area),
                    );
                    let mut number = 0;
                    while let Some(item) = boxes.next_if(|b| b.rule == *rule) {
                        let id = Id::new(format!("{rule}.{number}"));
                        self.boxed(pen, item, &id, &told);
                        number += 1;
                    }
                }
            }
        }
        let count = pen.number(self.grammar.rules().len() as f64, 0);
        let words = pen.words("Rules: {count}", &[("count", &count)]);
        pen.summarize(words);
    }
}
