//! Puts a chain on the sheet.

use super::places::{BARB, CHECK, Heading, LID, Lead, POINT, Placed, Places, short, style};
use super::{Chain, ChainStep, StepShape, StepState};
use crate::model::drawing::lines::{arc, bezier, corners};
use crate::model::drawing::sketch::{
    Anchor, Area, Dash, Paint, Sketch, Stroke, Tip, Tone, Type, Weight,
};

/// The corners of rectangles and arrows.
const CORNER: f32 = 4.0;
const BEND: f32 = 8.0;

impl Places {
    pub(super) fn paint(&self, chain: &Chain, pen: &mut Sketch<'_>) {
        for lead in &self.leads {
            lead.paint(chain, pen);
        }
        for (at, placed) in self.steps.iter().enumerate() {
            let detail = detail(chain, at, pen);
            placed.paint(&chain.steps[at], detail, pen);
        }
    }
}

/// What is read out for a step after its name: its detail, how far it is and what comes next.
fn detail(chain: &Chain, at: usize, pen: &Sketch<'_>) -> String {
    let step = &chain.steps[at];
    let mut said: Vec<String> = step.detail.iter().cloned().collect();
    if let Some(state) = step.state {
        let words = match state {
            StepState::Done => "done",
            StepState::Current => "in progress",
            StepState::Ahead => "not started",
        };
        said.push(pen.words(words, &[]));
    }
    let after = chain.after(at);
    if !after.is_empty() {
        let names = after.into_iter().map(|next| {
            let next = &chain.steps[next];
            match &next.via {
                Some(via) => format!("{} ({via})", next.name),
                None => next.name.clone(),
            }
        });
        let names = names.collect::<Vec<_>>().join(", ");
        said.push(pen.words("then {names}", &[("names", &names)]));
    }
    said.join("; ")
}

impl Lead {
    fn paint(&self, chain: &Chain, pen: &mut Sketch<'_>) {
        let points = if self.round {
            self.points.clone()
        } else {
            corners(&self.points, BEND)
        };
        let ahead = chain.steps[self.to].state == Some(StepState::Ahead);
        let tone = if ahead { Tone::Quiet } else { Tone::Ink };
        pen.line(points, Stroke::new(tone, Weight::Line).tip(Tip::Arrow));
        let via = chain.steps[self.to].via.as_ref();
        if let (Some([a, b]), Some(via)) = (self.words, via) {
            let way = [b[0] - a[0], b[1] - a[1]];
            // Outside a circle, else above a line or to the right of it.
            let anchor = if self.round || way[0].abs() < 1e-3 {
                Anchor::beside(way, way[1] < 0.0 && !self.round || self.round)
            } else {
                Anchor::Above
            };
            // Before the tip, so that both sides have the same room.
            let share = if self.round { 0.5 } else { 0.44 };
            let at = [a[0] + way[0] * share, a[1] + way[1] * share];
            pen.text(at, anchor, &short(via, 24), Type::Small, Tone::Ink);
        }
    }
}

fn paint_of(step: &ChainStep) -> Paint {
    let tone = Tone::Series(step.series);
    match step.state {
        None | Some(StepState::Done) => Paint::node(tone),
        Some(StepState::Current) => Paint::node(tone).with(Stroke::new(tone, Weight::Strong)),
        Some(StepState::Ahead) => {
            Paint::plain(Stroke::new(Tone::Quiet, Weight::Outline).dash(Dash::Dashed))
        }
    }
}

impl Placed {
    /// The corners of a shape that points to the right, turned to where this one points.
    fn turned(&self, points: &[[f32; 2]]) -> Vec<[f32; 2]> {
        let [x, y, w, _] = self.rect;
        let turn = |[a, b]: [f32; 2]| match self.heading {
            Heading::Right => [x + a, y + b],
            Heading::Left => [x + w - a, y + b],
            Heading::Down => [x + b, y + a],
        };
        points.iter().map(|p| turn(*p)).collect()
    }

    /// The outline of the shapes that are no rectangles.
    fn outline(&self) -> Option<Vec<[f32; 2]>> {
        let [x, y, w, h] = self.rect;
        let (long, wide) = match self.heading {
            Heading::Down => (h, w),
            _ => (w, h),
        };
        let half = wide / 2.0;
        Some(match self.shape {
            StepShape::Signal => {
                let mut points = vec![
                    [0.0, 0.0],
                    [long - POINT, 0.0],
                    [long, half],
                    [long - POINT, wide],
                    [0.0, wide],
                ];
                if !self.flat {
                    points.push([POINT, half]);
                }
                self.turned(&points)
            }
            StepShape::Arrow => {
                let head = long - (half * 0.8).min(long / 2.0);
                self.turned(&[
                    [0.0, BARB],
                    [head, BARB],
                    [head, 0.0],
                    [long, half],
                    [head, wide],
                    [head, wide - BARB],
                    [0.0, wide - BARB],
                ])
            }
            StepShape::Diamond => {
                let (cx, cy) = (x + w / 2.0, y + h / 2.0);
                vec![[cx, y], [x + w, cy], [cx, y + h], [x, cy]]
            }
            StepShape::Hexagon => {
                let (cy, by) = (y + h / 2.0, POINT);
                vec![
                    [x + by, y],
                    [x + w - by, y],
                    [x + w, cy],
                    [x + w - by, y + h],
                    [x + by, y + h],
                    [x, cy],
                ]
            }
            StepShape::Cylinder => {
                let radii = [w / 2.0, LID];
                let mut points = arc([x + w / 2.0, y + LID], radii, 180.0, 0.0);
                points.extend(arc([x + w / 2.0, y + h - LID], radii, 0.0, -180.0));
                points
            }
            StepShape::Document => {
                let low = y + h - LID;
                let mut points = vec![[x, y], [x + w, y]];
                // One wave: down on the left, up on the right.
                points.extend(bezier(
                    [x + w, low],
                    [x + w * 0.62, low - 2.2 * LID],
                    [x + w * 0.38, low + 2.6 * LID],
                    [x, low],
                ));
                points
            }
            StepShape::Box | StepShape::Round => return None,
        })
    }

    fn paint(&self, step: &ChainStep, detail: String, pen: &mut Sketch<'_>) {
        let [x, y, w, h] = self.rect;
        let paint = paint_of(step);
        let area = match self.outline() {
            Some(points) => {
                pen.shape(points.clone(), paint);
                Area::Region(vec![points])
            }
            None => {
                let round = self.shape == StepShape::Round;
                pen.rect(self.rect, if round { h / 2.0 } else { CORNER }, paint);
                Area::Rect(self.rect)
            }
        };
        if self.shape == StepShape::Cylinder {
            let lid = arc([x + w / 2.0, y + LID], [w / 2.0, LID], 180.0, 360.0);
            pen.line(lid, paint.outline.unwrap_or_default());
        }
        self.write(step, pen);
        pen.part(&step.id, &step.name, detail, area);
    }

    /// The middle of the room for the text.
    fn middle(&self) -> [f32; 2] {
        let [x, y, w, h] = self.rect;
        let [mut along, mut down] = [0.0, 0.0];
        match self.shape {
            StepShape::Signal if self.flat => along = -POINT / 2.0,
            StepShape::Arrow => along = -POINT / 2.0,
            StepShape::Cylinder => down = LID * 0.75,
            StepShape::Document => down = -LID / 2.0,
            _ => {}
        }
        let [dx, dy] = match self.heading {
            Heading::Right => [along, 0.0],
            Heading::Left => [-along, 0.0],
            Heading::Down => [0.0, along],
        };
        [x + w / 2.0 + dx, y + h / 2.0 + dy + down]
    }

    fn write(&self, step: &ChainStep, pen: &mut Sketch<'_>) {
        let done = step.state == Some(StepState::Done);
        let [mut x, middle] = self.middle();
        if done {
            x += CHECK / 2.0;
        }
        let mut y = middle - self.words.size[1] / 2.0;
        let tone = if step.state == Some(StepState::Ahead) {
            Tone::Quiet
        } else {
            Tone::Ink
        };
        if done {
            // Beside the first line.
            let (left, y) = (
                x - self.words.size[0] / 2.0 - CHECK,
                y + self.words.line / 2.0,
            );
            let mark = [[left, y], [left + 4.0, y + 4.0], [left + 11.0, y - 4.0]];
            pen.line(mark, Stroke::new(Tone::Series(step.series), Weight::Data));
        }
        for line in &self.words.lines {
            let at = [x, y + self.words.line / 2.0];
            pen.text(at, Anchor::Middle, line, style(step), tone);
            y += self.words.line;
        }
        if let Some(detail) = &self.words.detail {
            let high = pen.measure(detail, Type::Small)[1];
            let at = [x, y + high / 2.0];
            pen.text(at, Anchor::Middle, detail, Type::Small, Tone::Quiet);
        }
    }
}
