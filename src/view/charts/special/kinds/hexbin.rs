//! Hexagons whose color says how many points they hold.

use crate::model::chart::Hexbin;
use crate::model::plot::Axis;
use crate::view::charts::special::kind::{Kind, Look, Step, along};
use crate::view::charts::special::sheet::{Area, Paint, Sheet, beside};
use crate::view::charts::special::state::SpecialItem;
use crate::view::charts::special::words::{Left, Words};
use crate::view::messages::fill;

/// The corners of a hexagon in its widths and in the distance of two rows.
const CORNERS: [[f64; 2]; 6] = [
    [0.0, 2.0 / 3.0],
    [0.5, 1.0 / 3.0],
    [0.5, -1.0 / 3.0],
    [0.0, -2.0 / 3.0],
    [-0.5, -1.0 / 3.0],
    [-0.5, 1.0 / 3.0],
];

impl Kind for Hexbin {
    fn count(&self) -> usize {
        self.cells().len()
    }

    fn item(&self, at: usize) -> SpecialItem {
        let [column, row] = self.cells()[at].at;
        SpecialItem::Place { column, row }
    }

    fn draw(&self, look: &Look<'_>, sheet: &mut Sheet<'_>) {
        let places = look.words.texts.numbers.places();
        let write = |v: f64| look.words.texts.numbers.tick(v);
        let [x, y] = self.scale().map(beside);
        let axes = sheet.axes(
            (Some(x), Axis::Linear, &|v, _, _| places.tick(v)),
            (Some(y), &write),
            0.0,
        );
        let step = self.step();
        for (i, cell) in self.cells().iter().enumerate() {
            let corner = |c: [f64; 2]| {
                axes.at([
                    cell.middle[0] + c[0] * step[0],
                    cell.middle[1] + c[1] * step[1],
                ])
            };
            let corners = CORNERS.map(corner).to_vec();
            let middle = axes.at(cell.middle);
            // From above zero, so that a single point differs from the ground.
            let tone = 0.12 + 0.88 * cell.count as f32 / self.most().max(1) as f32;
            sheet.fan(middle, &corners, Paint::Ramp(tone));
            let mut around = corners.clone();
            around.extend(corners.first());
            sheet.line(around, sheet.gaps.line, Paint::Ground);
            sheet.spot(i, Area::Inside(corners), middle);
        }
    }

    fn headers(&self, words: &Words<'_>) -> Vec<String> {
        let t = words.texts;
        vec![t.column.clone(), t.row.clone(), t.points.clone()]
    }

    fn cells(&self, at: usize, words: &Words<'_>) -> Vec<String> {
        let cell = Hexbin::cells(self)[at];
        let [x, y] = cell.middle.map(|v| words.rough(v));
        vec![x, y, words.texts.numbers.count(cell.count)]
    }

    fn named(&self) -> usize {
        2
    }

    fn step(&self, at: usize, step: Step) -> usize {
        let cells = Hexbin::cells(self);
        let Some(from) = cells.get(at).map(|c| c.middle) else {
            return along(at, cells.len(), step);
        };
        let size = Hexbin::step(self);
        // The nearest hexagon on that side, for which a way aside counts double.
        let away = |to: [f64; 2]| {
            let (x, y) = ((to[0] - from[0]) / size[0], (to[1] - from[1]) / size[1]);
            let (ahead, aside) = match step {
                Step::Left => (-x, y),
                Step::Right => (x, y),
                Step::Up => (y, x),
                _ => (-y, x),
            };
            (ahead > 0.25).then(|| ahead + 2.0 * aside.abs())
        };
        if matches!(step, Step::First | Step::Last) {
            return along(at, cells.len(), step);
        }
        let ways = cells.iter().enumerate();
        let ways = ways.filter_map(|(i, c)| away(c.middle).map(|a| (i, a)));
        ways.min_by(|a, b| a.1.total_cmp(&b.1)).map_or(at, |w| w.0)
    }

    fn ramp(&self, words: &Words<'_>) -> Option<[String; 2]> {
        Some(["1".to_owned(), words.texts.numbers.count(self.most())])
    }

    fn summary(&self, words: &Words<'_>) -> String {
        fill(
            &words.texts.hexbin_summary,
            &[
                ("count", &words.texts.numbers.count(self.counts()[0])),
                ("cells", &words.texts.numbers.count(self.count())),
                ("most", &words.texts.numbers.count(self.most())),
            ],
        )
    }

    fn left(&self) -> Left {
        Left {
            not_finite: self.counts()[1],
            ..Left::default()
        }
    }
}
