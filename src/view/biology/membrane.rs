//! `MembraneState`: a protein as a chain of residues that crosses a membrane, or one of its helices
//! seen along the axis.

use rune::Key;

use super::parts::{Base, Entry, Extent, Hold, Look, Parts, Sheet, Spot, Step, arrow_head, bead};
use crate::model::base::Id;
use crate::model::biology::{Membrane, Molecule, ResidueClass, Side, SnakePlaces};
use crate::view::messages::fill;
use crate::view::patterns::ToolItem;
use crate::view::render::Figure;

/// The least and the largest width of a bead in the chain, in points, and in the wheel.
const CHAIN: [f32; 2] = [20.0, 28.0];
const WHEEL: [f32; 2] = [32.0, 48.0];
/// How much of the distance between two beads a bead takes.
const FULL: f32 = 0.92;
/// The length of the arrow for a moment of 1, and the most, in beads.
const MOMENT: f32 = 4.0;
const ARROW: f32 = 2.2;

/// What a `NotationView` shows of a [`Membrane`], which the host stores: the selected residue, by its
/// number from 1, and whether the chain or the wheel is there.
#[derive(Clone, Debug)]
pub struct MembraneState {
    base: Base,
    protein: Membrane,
    places: SnakePlaces,
    wheel: bool,
    /// The stretch whose wheel is there.
    stretch: usize,
    selected: Option<usize>,
}

impl MembraneState {
    /// The state of the view with the element key `key`: the whole chain, without a selection.
    pub fn new(key: impl Into<String>, protein: Membrane) -> MembraneState {
        MembraneState {
            base: Base::new(key),
            places: protein.places(),
            protein,
            wheel: false,
            stretch: 0,
            selected: None,
        }
    }

    /// Shows the wheel of one helix, from 0, instead of the chain.
    #[must_use]
    pub fn with_wheel(mut self, stretch: usize) -> MembraneState {
        self.stretch = stretch.min(self.protein.stretches().len().saturating_sub(1));
        self.wheel = self.protein.stretches().len() > 0;
        self
    }

    /// The protein.
    pub fn protein(&self) -> &Membrane {
        &self.protein
    }

    /// Shows another protein, as a chain without a selection.
    pub fn set_protein(&mut self, protein: Membrane) {
        self.places = protein.places();
        self.protein = protein;
        (self.wheel, self.stretch, self.selected) = (false, 0, None);
    }

    /// The helix whose wheel is there, from 0; `None` while the chain is.
    pub fn wheel(&self) -> Option<usize> {
        self.wheel.then_some(self.stretch)
    }

    /// The number of the selected residue.
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// Selects a residue by its number from 1, or none. The wheel follows to its helix.
    pub fn select(&mut self, number: Option<usize>) {
        self.selected = number.filter(|n| self.protein.residue(*n).is_some());
        if let Some(stretch) = self.selected.and_then(|n| self.protein.stretch_of(n)) {
            self.stretch = stretch;
        }
    }

    fn residues(&self) -> std::ops::RangeInclusive<usize> {
        let stretch = self.protein.stretches().nth(self.stretch);
        match stretch.filter(|_| self.wheel) {
            Some((first, last)) => first..=last,
            None => 1..=self.protein.len(),
        }
    }

    /// The width of a bead of the chain and the room left of it for the names of the sides.
    fn chain(&self, look: &Look) -> (f32, f32) {
        let words = &look.words;
        let names =
            look.wide(&words.outside).max(look.wide(&words.inside)) + look.layout.space.related;
        let across = self.places.size()[0] + 2.0;
        (
            ((look.room[0] - names) / across).clamp(CHAIN[0], CHAIN[1]),
            names,
        )
    }

    fn residue_spot(&self, look: &Look, number: usize, at: [f32; 2], size: f32) -> Spot<usize> {
        let half = size / 2.0;
        Spot {
            at: [at[0] - half, at[1] - half, size, size],
            item: number,
            part: number.to_string(),
            name: self.say(&number, look),
            selected: self.selected == Some(number),
            cell: 0.0,
        }
    }

    /// A residue with its letter, and with its number in a large bead.
    fn draw(&self, sheet: &mut Sheet<usize>, look: &Look, number: usize, at: [f32; 2], step: f32) {
        let size = step * FULL;
        let color = look.class(self.protein.class(number));
        if self.selected == Some(number) {
            // A ring outside of the bead, with a gap, so that both colors can be told apart.
            let ring = crate::model::plot::MarkerShape::Circle;
            sheet.figures.push(Figure::Sign(
                at,
                size + 3.0 * look.tokens.strong_width,
                ring,
                look.chosen(),
            ));
            let ground = look.ground().alpha(1.0);
            sheet.figures.push(Figure::Sign(
                at,
                size + look.tokens.strong_width,
                ring,
                ground,
            ));
        }
        sheet.figures.extend(bead(look, at, size, color));
        let letter = self.protein.residue(number).unwrap_or('X');
        let text = if self.wheel {
            format!("{letter}{number}")
        } else {
            letter.to_string()
        };
        let corner = [at[0] - step / 2.0, at[1] - step / 2.0, step, step];
        sheet.text(look, text, corner, Hold::Middle, look.ink());
        sheet.spots.push(self.residue_spot(look, number, at, step));
    }

    fn chain_sheet(&self, look: &Look) -> Sheet<usize> {
        let mut sheet = Sheet::default();
        let (step, left) = self.chain(look);
        let place = |at: [f32; 2]| [left + (at[0] + 1.0) * step, (at[1] + 1.0) * step];
        let [wide, _] = self.chain_size(look);
        let [top, bottom] = self.places.membrane().map(|y| (y + 1.0) * step);
        sheet.rect([0.0, top, wide, bottom - top], look.quiet().alpha(0.1));
        for y in [top, bottom] {
            sheet.line(
                vec![[0.0, y], [wide, y]],
                look.tokens.axis_width,
                look.tokens.axis,
            );
        }
        let line = look.line();
        let words = &look.words;
        for (name, y) in [
            (&words.outside, top - line - 2.0),
            (&words.inside, bottom + 2.0),
        ] {
            sheet.text(
                look,
                name.clone(),
                [0.0, y, left, line],
                Hold::Left,
                look.quiet(),
            );
        }
        let beads = self.places.beads();
        let points: Vec<[f32; 2]> = beads.iter().map(|b| place(b.at)).collect();
        if points.len() > 1 {
            sheet.line(points.clone(), look.tokens.axis_width, look.quiet());
        }
        for (at, bead) in points.iter().zip(beads) {
            self.draw(&mut sheet, look, bead.number, *at, step);
        }
        // The ends of the chain have names, each beyond its last bead.
        let ends = [
            ("N", points.first(), points.get(1)),
            ("C", points.last(), points.iter().rev().nth(1)),
        ];
        for (name, at, next) in ends {
            let Some(at) = at else { continue };
            let next = next.copied().unwrap_or([at[0], at[1] + step]);
            let long = (at[0] - next[0]).hypot(at[1] - next[1]).max(1e-3);
            let beyond = [0, 1].map(|i| at[i] + (at[i] - next[i]) / long * step - step / 2.0);
            let place = [beyond[0], beyond[1], step, step];
            sheet.text(look, name.to_owned(), place, Hold::Middle, look.quiet());
        }
        sheet
    }

    fn chain_size(&self, look: &Look) -> [f32; 2] {
        let (step, left) = self.chain(look);
        let [wide, high] = self.places.size();
        [left + (wide + 2.0) * step, (high + 2.0) * step]
    }

    /// The width of a bead of the wheel and the whole size of it.
    fn wheel_size(&self, look: &Look) -> (f32, f32) {
        let radius = self.protein.wheel(self.stretch).map_or(1.0, |w| w.radius()) + 0.2;
        let room = look.room[0].min(look.room[1]);
        let step = (room / (2.0 * radius)).clamp(WHEEL[0], WHEEL[1]);
        (step, 2.0 * radius * step)
    }

    fn wheel_sheet(&self, look: &Look) -> Sheet<usize> {
        let mut sheet = Sheet::default();
        let Some(wheel) = self.protein.wheel(self.stretch) else {
            return sheet;
        };
        let (step, size) = self.wheel_size(look);
        let place = |at: [f32; 2]| at.map(|v| size / 2.0 + v * step);
        // Each line by itself: a single one that turns so sharply gets false corners.
        for ends in wheel.places().windows(2) {
            let ends = vec![place(ends[0].at), place(ends[1].at)];
            sheet.line(ends, look.tokens.guide_width, look.tokens.axis);
        }
        let moment = wheel.moment();
        let long = moment[0].hypot(moment[1]);
        let reach = (long * MOMENT).min(ARROW);
        // A shorter one would be only a head.
        if reach * step > 24.0 {
            let tip = place(moment.map(|v| v / long * reach));
            let (end, head) = arrow_head(place([0.0; 2]), tip, look.tokens.strong_width);
            sheet.line(
                vec![place([0.0; 2]), end],
                look.tokens.strong_width,
                look.ink(),
            );
            sheet.figures.push(Figure::Triangles(head, look.ink()));
        }
        for residue in wheel.places() {
            self.draw(&mut sheet, look, residue.number, place(residue.at), step);
        }
        sheet
    }

    /// The words for where a residue is.
    pub(super) fn place(&self, number: usize, look: &Look) -> String {
        match (self.protein.stretch_of(number), self.protein.side(number)) {
            (Some(stretch), _) => self.helix(look, stretch),
            (None, Some(Side::Inside)) => look.words.inside.clone(),
            _ => look.words.outside.clone(),
        }
    }

    fn helix(&self, look: &Look, stretch: usize) -> String {
        fill(&look.words.helix, &[("number", &(stretch + 1).to_string())])
    }
}

impl Parts for MembraneState {
    type Item = usize;

    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn chosen(&self) -> Option<usize> {
        self.selected
    }

    fn choose(&mut self, item: Option<usize>) {
        self.select(item);
    }

    fn tools(&self, look: &Look) -> Vec<ToolItem> {
        let none = self.protein.stretches().len() == 0;
        let wheel = ToolItem::switch(Id::new("wheel"), &look.words.wheel, self.wheel);
        vec![wheel.disabled(none)]
    }

    fn turn(&mut self, tool: &str) -> bool {
        if tool != "wheel" || self.protein.stretches().len() == 0 {
            return false;
        }
        self.wheel = !self.wheel;
        // A residue of a loop is on no wheel.
        let shown = self.residues();
        self.selected = self.selected.filter(|n| shown.contains(n));
        true
    }

    fn key(&mut self, key: &Key, _: &Look) -> Option<Step<usize>> {
        let shown = self.residues();
        let starts = || self.protein.stretches().map(|s| s.0);
        let now = self.selected;
        let next = match key {
            Key::Home => *shown.start(),
            Key::End => *shown.end(),
            Key::Left | Key::Right | Key::Up | Key::Down if now.is_none() => *shown.start(),
            Key::Left => (now? - 1).max(*shown.start()),
            Key::Right => (now? + 1).min(*shown.end()),
            // From helix to helix.
            Key::Down => starts().find(|s| Some(*s) > now).or(now)?,
            Key::Up => starts().filter(|s| Some(*s) < now).last().or(now)?,
            _ => return None,
        };
        Some(Step::To(next))
    }

    fn extent(&self, look: &Look) -> Extent {
        Extent::Whole(if self.wheel {
            [self.wheel_size(look).1; 2]
        } else {
            self.chain_size(look)
        })
    }

    fn sheet(&self, look: &Look, _: usize) -> Sheet<usize> {
        if self.wheel {
            self.wheel_sheet(look)
        } else {
            self.chain_sheet(look)
        }
    }

    fn line_of(&self, _: &usize, _: &Look) -> usize {
        0
    }

    fn part(&self, item: &usize, _: &Look) -> String {
        item.to_string()
    }

    fn say(&self, item: &usize, look: &Look) -> String {
        let place = self.place(*item, look);
        let letter = self.protein.residue(*item).unwrap_or('X').to_string();
        fill(
            &look.words.membrane_residue,
            &[
                ("residue", &letter),
                ("number", &item.to_string()),
                ("place", &place),
            ],
        )
    }

    fn summary(&self, look: &Look) -> String {
        if let Some(wheel) = self.protein.wheel(self.stretch).filter(|_| self.wheel) {
            let [x, y] = wheel.moment();
            return fill(
                &look.words.wheel_summary,
                &[
                    ("helix", &self.helix(look, self.stretch)),
                    ("mean", &look.number(f64::from(wheel.mean()), 2)),
                    ("moment", &look.number(f64::from(x.hypot(y)), 2)),
                ],
            );
        }
        let count = look.written.number(&self.protein.len().to_string());
        let helices = self.protein.stretches().len().to_string();
        fill(
            &look.words.membrane_summary,
            &[("count", &count), ("helices", &helices)],
        )
    }

    fn legend(&self, look: &Look) -> Vec<Entry> {
        look.classes(ResidueClass::of_molecule(Molecule::Protein))
    }
}
