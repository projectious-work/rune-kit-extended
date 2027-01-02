//! `AlignmentState`: sequences below each other, broken into blocks, with colors, a row for the
//! consensus and a logo above.

use std::ops::Range;

use rune::{Key, TextStyle};

use super::letters::letter;
use super::parts::{Base, Entry, Extent, Hold, Look, Parts, Sheet, Spot, Step, Words, longest};
use crate::model::base::Id;
use crate::model::biology::{Alignment, ResidueClass, Shade, Shading};
use crate::view::messages::{BiologyMessages, fill};
use crate::view::patterns::{ToolChoice, ToolItem};
use crate::view::render::{Figure, shortened, width_of};
use crate::view::tokens::text_roles;

/// The lines that a logo is high.
const LOGO: usize = 3;
/// Between two letters above each other in a logo, and the least height of a letter that can be read.
const APART: f32 = 1.5;
const READABLE: f32 = 6.0;
/// The columns between two numbers of the ruler, of which a line has a multiple; a narrow one has a
/// multiple of the half.
const TENS: usize = 10;
/// The share of the sequences from which on a residue stands for its column.
const SHARE: f32 = 0.5;
/// The most places that a search shows.
const FOUND: usize = 1_000;
/// The most residues that a line says to assistive technology.
const SAID: usize = 60;

/// One place of an alignment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AlignmentPlace {
    /// Which sequence, from 0.
    pub sequence: usize,
    /// Which column, from 0.
    pub column: usize,
}

/// What a `NotationView` shows of an [`Alignment`], which the host stores: the selection, the colors
/// and what else is there.
#[derive(Clone, Debug)]
pub struct AlignmentState {
    base: Base,
    alignment: Alignment,
    shading: Shading,
    logo: bool,
    consensus: bool,
    selected: Option<AlignmentPlace>,
    found: Vec<(usize, Range<usize>)>,
    /// The full height of the logo, in bits; 0 where the sequences are too few for one.
    bits: f32,
    /// The longest names and the highest number of a residue, for the room that they take.
    names: Vec<String>,
    highest: usize,
}

/// The height of the scale of a logo: the highest column, in whole bits.
fn bits(alignment: &Alignment) -> f32 {
    let molecule = alignment.molecule();
    let columns = alignment.columns().iter();
    let high = columns.map(|c| c.bits(molecule).iter().map(|b| b.1).sum::<f32>());
    high.fold(0.0, f32::max).ceil()
}

/// The longest names of an alignment.
fn names(alignment: &Alignment) -> Vec<String> {
    let names = alignment.sequences().iter();
    longest(names.map(|s| s.name().to_owned()).collect())
}

/// The highest number at the end of a line.
fn highest(alignment: &Alignment) -> usize {
    let last = alignment.width().saturating_sub(1);
    let rows = 0..alignment.sequences().len();
    let numbers = rows.filter_map(|row| alignment.number(row, last));
    numbers.max().unwrap_or(0).max(alignment.width())
}

impl AlignmentState {
    /// The state of the view with the element key `key`: residues that most sequences share are
    /// shaded, the consensus stands below, nothing is selected.
    pub fn new(key: impl Into<String>, alignment: Alignment) -> AlignmentState {
        AlignmentState {
            base: Base::new(key),
            bits: bits(&alignment),
            names: names(&alignment),
            highest: highest(&alignment),
            alignment,
            shading: Shading::Identity,
            logo: false,
            consensus: true,
            selected: None,
            found: Vec::new(),
        }
    }

    /// Colors the residues in another way.
    #[must_use]
    pub fn with_shading(mut self, shading: Shading) -> AlignmentState {
        self.shading = shading;
        self
    }

    /// Whether the logo stands above; off unless turned on.
    #[must_use]
    pub fn with_logo(mut self, on: bool) -> AlignmentState {
        self.logo = on;
        self
    }

    /// Whether the logo is there: turned on, and with enough sequences to say something. Of proteins that
    /// takes at least four, of genes two.
    pub fn has_logo(&self) -> bool {
        self.logo && self.bits > 0.0
    }

    /// Whether the consensus stands below; on unless turned off.
    #[must_use]
    pub fn with_consensus(mut self, on: bool) -> AlignmentState {
        self.consensus = on;
        self
    }

    /// The alignment.
    pub fn alignment(&self) -> &Alignment {
        &self.alignment
    }

    /// Shows another alignment. Nothing is selected then; the search goes on in the new one.
    pub fn set_alignment(&mut self, alignment: Alignment) {
        self.bits = bits(&alignment);
        self.names = names(&alignment);
        self.highest = highest(&alignment);
        self.alignment = alignment;
        self.selected = None;
        self.searched();
    }

    /// How the residues are colored.
    pub fn shading(&self) -> Shading {
        self.shading
    }

    /// The selected place.
    pub fn selected(&self) -> Option<AlignmentPlace> {
        self.selected
    }

    /// Selects a place, or none. A place outside of the alignment selects none.
    pub fn select(&mut self, place: Option<AlignmentPlace>) {
        let (rows, width) = (self.alignment.sequences().len(), self.alignment.width());
        self.selected = place.filter(|p| p.sequence < rows && p.column < width);
    }

    fn cut(&self, look: &Look) -> Cut {
        Cut::of(self, look)
    }

    /// The color of a class, light, as a ground for letters.
    fn ground(&self, look: &Look, shade: Shade) -> Option<rune::Color> {
        match shade {
            Shade::Plain => None,
            Shade::Similar => Some(look.ink().alpha(0.08)),
            Shade::Conserved => Some(look.ink().alpha(0.2)),
            Shade::Invariant => Some(look.quiet()),
            Shade::Class(class) => Some(look.class(Some(class)).alpha(look.tokens.area_share)),
        }
    }

    fn sequence(
        &self,
        look: &Look,
        cut: &Cut,
        row: usize,
        columns: Range<usize>,
    ) -> Sheet<AlignmentPlace> {
        let mut sheet = Sheet::default();
        let sequence = &self.alignment.sequences()[row];
        let name = shortened(&look.kit, sequence.name(), cut.names);
        sheet.text(
            look,
            name,
            [0.0, 0.0, cut.names, cut.line],
            Hold::Left,
            look.ink(),
        );
        let shade = |c| self.alignment.shade(row, c, self.shading, SHARE);
        // Neighbours that look the same are one area and one text.
        let mut from = columns.start;
        while from < columns.end {
            let same = shade(from);
            let ground = self.ground(look, same);
            let mut to = from + 1;
            while to < columns.end && self.ground(look, shade(to)) == ground {
                to += 1;
            }
            let at = cut.at(from - columns.start);
            if let Some(ground) = ground {
                sheet.rect([at, 0.0, (to - from) as f32 * cut.cell, cut.line], ground);
            }
            let color = if same == Shade::Invariant {
                look.ground().alpha(1.0)
            } else {
                look.ink()
            };
            sheet
                .words
                .push(cut.letters(self.alignment.text(row, from..to), at, color));
            from = to;
        }
        let last = columns
            .clone()
            .rev()
            .find_map(|c| self.alignment.number(row, c));
        if let Some(last) = last {
            let at = [cut.at(columns.len()) + cut.gap, 0.0, cut.numbers, cut.line];
            sheet.text(look, last.to_string(), at, Hold::Right, look.quiet());
        }
        for (_, hit) in self.found.iter().filter(|(r, _)| *r == row) {
            let (from, to) = (hit.start.max(columns.start), hit.end.min(columns.end));
            if from < to {
                let [left, right] = [from, to].map(|c| cut.at(c - columns.start));
                let y = cut.line - look.tokens.outline_width;
                sheet.line(
                    vec![[left, y], [right, y]],
                    2.0 * look.tokens.outline_width,
                    look.chosen(),
                );
            }
        }
        let chosen = self
            .selected
            .filter(|p| p.sequence == row && columns.contains(&p.column));
        let first = AlignmentPlace {
            sequence: row,
            column: columns.start,
        };
        let shown = columns.start..columns.end.min(columns.start + SAID);
        let said = fill(
            &look.words.alignment_line,
            &[
                ("name", sequence.name()),
                ("from", &(columns.start + 1).to_string()),
                ("to", &columns.end.to_string()),
                ("residues", &self.alignment.text(row, shown)),
            ],
        );
        sheet.spots.push(Spot {
            at: [cut.at(0), 0.0, columns.len() as f32 * cut.cell, cut.line],
            item: first,
            part: self.part(&first, look),
            name: chosen.map_or(said, |place| self.say(&place, look)),
            selected: chosen.is_some(),
            cell: cut.cell,
        });
        sheet
    }

    /// One of the lines of the logo: what of the letters lies in it.
    fn logo_line(
        &self,
        look: &Look,
        cut: &Cut,
        line: usize,
        columns: Range<usize>,
    ) -> Sheet<AlignmentPlace> {
        let mut sheet = Sheet::default();
        let high = LOGO as f32 * cut.line;
        let up = line as f32 * cut.line;
        let molecule = self.alignment.molecule();
        if line == LOGO / 2 {
            let most = look.number(f64::from(self.bits), 0);
            let name = fill(&look.words.logo_scale, &[("most", &most)]);
            let name = shortened(&look.kit, &name, cut.names);
            sheet.text(
                look,
                name,
                [0.0, 0.0, cut.names, cut.line],
                Hold::Left,
                look.quiet(),
            );
        }
        for column in columns.clone() {
            let mut y = high;
            for (residue, bits) in self.alignment.columns()[column].bits(molecule) {
                let tall = bits / self.bits * high;
                y -= tall;
                let Some(shown) = shown(tall) else { continue };
                if y > up + cut.line || y + shown < up {
                    continue;
                }
                let left = cut.at(column - columns.start) + 0.5;
                let shape = letter(residue, [left, y - up, cut.cell - 1.0, shown]);
                let color = look.class(ResidueClass::of(residue, molecule));
                sheet
                    .figures
                    .push(Figure::Triangles(band(&shape, cut.line), color));
            }
        }
        if line == LOGO - 1 {
            let ends =
                [0, columns.len()].map(|c| [cut.at(c), cut.line - look.tokens.guide_width / 2.0]);
            sheet.line(ends.to_vec(), look.tokens.guide_width, look.tokens.axis);
        }
        sheet
    }
}

/// How high a letter is drawn that has this height in a logo. A very low one would only be a mark
/// that runs into the next letter: its place stays free.
fn shown(tall: f32) -> Option<f32> {
    Some(tall - APART).filter(|shown| *shown >= READABLE)
}

/// What of triangles lies between 0 and `high`.
fn band(corners: &[[f32; 2]], high: f32) -> Vec<[f32; 2]> {
    let mut out = Vec::with_capacity(corners.len());
    for triangle in corners.as_chunks::<3>().0 {
        let mut shape = triangle.to_vec();
        for (edge, side) in [(0.0, 1.0), (high, -1.0)] {
            let inside = |p: &[f32; 2]| (p[1] - edge) * side >= 0.0;
            let mut cut = Vec::with_capacity(shape.len() + 1);
            for (at, to) in shape.iter().enumerate() {
                let from = &shape[(at + shape.len() - 1) % shape.len()];
                if inside(from) != inside(to) {
                    let part = (edge - from[1]) / (to[1] - from[1]);
                    cut.push([from[0] + (to[0] - from[0]) * part, edge]);
                }
                if inside(to) {
                    cut.push(*to);
                }
            }
            shape = cut;
        }
        for at in 2..shape.len() {
            out.extend([shape[0], shape[at - 1], shape[at]]);
        }
    }
    out
}

/// How an alignment is cut into blocks of lines.
struct Cut {
    names: f32,
    numbers: f32,
    gap: f32,
    cell: f32,
    line: f32,
    font: TextStyle,
    /// The columns of a line and the blocks below each other.
    columns: usize,
    blocks: usize,
    /// The lines of a block, and those above its first sequence.
    lines: usize,
    above: usize,
}

impl Cut {
    fn of(state: &AlignmentState, look: &Look) -> Cut {
        let alignment = &state.alignment;
        let roles = text_roles(&look.kit);
        let mut font = roles.style(roles.code);
        font.size = look.small().size;
        font.line_height = look.small().line_height;
        font.tracking = 0.0;
        let wide = width_of("M", font);
        let cell = (wide * 1.35).ceil();
        font.tracking = cell - wide;
        let gap = look.layout.space.related;
        let logo = fill(
            &look.words.logo_scale,
            &[("most", &look.number(f64::from(state.bits), 0))],
        );
        let logo = if state.has_logo() {
            look.wide(&logo)
        } else {
            0.0
        };
        let least = look.wide(&look.words.consensus).max(logo);
        let names = state.names.iter().map(|name| look.wide(name));
        let names = names.fold(least, f32::max);
        let names = names.min(look.room[0] * 0.28).ceil() + 1.0;
        let digits = state.highest.to_string();
        let numbers = look.wide(&digits).ceil() + 1.0;
        let room = look.room[0] - names - numbers - 2.0 * gap;
        let fits = (room / cell).max(0.0) as usize;
        let unit = if fits < 2 * TENS { TENS / 2 } else { TENS };
        let columns = (fits / unit * unit).max(TENS);
        let above = 1 + if state.has_logo() { LOGO } else { 0 };
        let lines = above + alignment.sequences().len() + usize::from(state.consensus) + 1;
        Cut {
            names,
            numbers,
            gap,
            cell,
            line: (font.line_height * 1.2).ceil(),
            font,
            columns,
            blocks: alignment.width().div_ceil(columns).max(1),
            lines,
            above,
        }
    }

    /// The left edge of a column of a line.
    fn at(&self, column: usize) -> f32 {
        self.names + self.gap + column as f32 * self.cell
    }

    fn letters(&self, text: String, left: f32, color: rune::Color) -> Words {
        let wide = text.len() as f32 * self.cell;
        Words {
            text,
            at: [left + self.font.tracking / 2.0, 0.0, wide, self.line],
            hold: Hold::Left,
            font: self.font,
            color,
        }
    }
}

impl Parts for AlignmentState {
    type Item = AlignmentPlace;

    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn chosen(&self) -> Option<AlignmentPlace> {
        self.selected
    }

    fn choose(&mut self, item: Option<AlignmentPlace>) {
        self.select(item);
    }

    fn tools(&self, look: &Look) -> Vec<ToolItem> {
        let words = &look.words;
        let name = |by| match by {
            Shading::Identity => &words.by_identity,
            Shading::Similarity => &words.by_similarity,
            Shading::Chemistry => &words.by_chemistry,
            Shading::None => &words.by_nothing,
        };
        let choices =
            Shading::ALL.map(|by| ToolChoice::of(shading_id(by), name(by), by == self.shading));
        let label = fill(&words.shading, &[("by", name(self.shading))]);
        vec![
            ToolItem::menu(Id::new("shading"), label, choices).keep(2),
            ToolItem::switch(Id::new("logo"), &words.logo, self.has_logo())
                .disabled(self.bits <= 0.0)
                .keep(1),
            ToolItem::switch(Id::new("consensus"), &words.consensus_row, self.consensus),
        ]
    }

    fn turn(&mut self, tool: &str) -> bool {
        match tool {
            "logo" if self.bits > 0.0 => self.logo = !self.logo,
            "consensus" => self.consensus = !self.consensus,
            _ => {
                let known = Shading::ALL
                    .into_iter()
                    .find(|by| shading_id(*by).as_str() == tool);
                let Some(by) = known.filter(|by| *by != self.shading) else {
                    return false;
                };
                self.shading = by;
            }
        }
        true
    }

    fn key(&mut self, key: &Key, look: &Look) -> Option<Step<AlignmentPlace>> {
        let block = self.cut(look).columns;
        let (rows, width) = (self.alignment.sequences().len(), self.alignment.width());
        let moves = matches!(
            key,
            Key::Left
                | Key::Right
                | Key::Up
                | Key::Down
                | Key::Home
                | Key::End
                | Key::PageUp
                | Key::PageDown
        );
        if !moves {
            return None;
        }
        let Some(AlignmentPlace { sequence, column }) = self.selected else {
            return Some(Step::To(AlignmentPlace {
                sequence: 0,
                column: 0,
            }));
        };
        let (sequence, column) = match key {
            Key::Left => (sequence, column.saturating_sub(1)),
            Key::Right => (sequence, column + 1),
            // Above the first sequence stands the last one of the block before.
            Key::Up if sequence > 0 => (sequence - 1, column),
            Key::Up if column >= block => (rows - 1, column - block),
            Key::Down if sequence + 1 < rows => (sequence + 1, column),
            Key::Down if column + block < width => (0, column + block),
            Key::Home => (sequence, 0),
            Key::End => (sequence, width - 1),
            Key::PageUp => (sequence, column.saturating_sub(block)),
            Key::PageDown => (sequence, column + block),
            _ => (sequence, column),
        };
        Some(Step::To(AlignmentPlace {
            sequence,
            column: column.min(width - 1),
        }))
    }

    fn extent(&self, look: &Look) -> Extent {
        let cut = self.cut(look);
        Extent::Lines(cut.blocks * cut.lines - 1, cut.line)
    }

    fn sheet(&self, look: &Look, line: usize) -> Sheet<AlignmentPlace> {
        let cut = self.cut(look);
        let (block, line) = (line / cut.lines, line % cut.lines);
        let from = block * cut.columns;
        let columns = from..(from + cut.columns).min(self.alignment.width());
        let rows = self.alignment.sequences().len();
        let mut sheet = if line == 0 {
            let mut sheet = Sheet::default();
            for column in columns.clone().filter(|c| (c + 1).is_multiple_of(TENS)) {
                let right = cut.at(column + 1 - from);
                let at = [
                    right - 5.0 * cut.cell,
                    0.0,
                    5.0 * cut.cell - look.tokens.guide_width,
                    cut.line,
                ];
                sheet.text(
                    look,
                    (column + 1).to_string(),
                    at,
                    Hold::Right,
                    look.quiet(),
                );
            }
            sheet
        } else if line < cut.above {
            self.logo_line(look, &cut, line - 1, columns.clone())
        } else if line < cut.above + rows {
            self.sequence(look, &cut, line - cut.above, columns.clone())
        } else if line == cut.above + rows && self.consensus {
            let mut sheet = Sheet::default();
            let at = [0.0, 0.0, cut.names, cut.line];
            sheet.text(
                look,
                look.words.consensus.clone(),
                at,
                Hold::Left,
                look.quiet(),
            );
            let letter = |c: usize| self.alignment.columns()[c].consensus(SHARE).unwrap_or(' ');
            let text = columns.clone().map(letter).collect();
            sheet.words.push(cut.letters(text, cut.at(0), look.quiet()));
            sheet
        } else {
            return Sheet::default();
        };
        // The column of the selection, through all lines of its block.
        if let Some(place) = self
            .selected
            .filter(|p| line > 0 && columns.contains(&p.column))
        {
            let left = cut.at(place.column - from);
            let edges = [left, left + cut.cell];
            for x in edges {
                sheet.line(
                    vec![[x, 0.0], [x, cut.line]],
                    look.tokens.axis_width,
                    look.chosen(),
                );
            }
            if line == cut.above + place.sequence {
                for y in [
                    look.tokens.outline_width / 2.0,
                    cut.line - look.tokens.outline_width / 2.0,
                ] {
                    sheet.line(
                        edges.map(|x| [x, y]).to_vec(),
                        look.tokens.outline_width,
                        look.chosen(),
                    );
                }
            }
        }
        sheet
    }

    fn line_of(&self, item: &AlignmentPlace, look: &Look) -> usize {
        let cut = self.cut(look);
        item.column / cut.columns * cut.lines + cut.above + item.sequence
    }

    fn after(&self, item: &AlignmentPlace, places: usize) -> AlignmentPlace {
        AlignmentPlace {
            column: (item.column + places).min(self.alignment.width() - 1),
            ..*item
        }
    }

    fn part(&self, item: &AlignmentPlace, look: &Look) -> String {
        self.line_of(item, look).to_string()
    }

    fn say(&self, item: &AlignmentPlace, look: &Look) -> String {
        let words: &BiologyMessages = &look.words;
        let AlignmentPlace { sequence, column } = *item;
        let name = self.alignment.sequences()[sequence].name();
        let place = look.written.number(&(column + 1).to_string());
        let mut said = match (
            self.alignment.residue(sequence, column),
            self.alignment.number(sequence, column),
        ) {
            (Some(residue), Some(number)) if residue != '-' => fill(
                &words.alignment_residue,
                &[
                    ("name", name),
                    ("residue", &residue.to_string()),
                    ("number", &look.written.number(&number.to_string())),
                    ("column", &place),
                ],
            ),
            _ => fill(&words.alignment_gap, &[("name", name), ("column", &place)]),
        };
        if let Some((residue, share)) = self.alignment.columns()[column].most() {
            let percent = look.number(f64::from(share) * 100.0, 0);
            let most = &[("residue", &*residue.to_string()), ("percent", &percent)];
            said = format!("{said} · {}", fill(&words.alignment_most, most));
        }
        said
    }

    fn summary(&self, look: &Look) -> String {
        let count = look
            .written
            .number(&self.alignment.sequences().len().to_string());
        let width = look.written.number(&self.alignment.width().to_string());
        fill(
            &look.words.alignment_summary,
            &[("count", &count), ("width", &width)],
        )
    }

    fn legend(&self, look: &Look) -> Vec<Entry> {
        // The letters of the logo carry the colors too.
        if self.shading == Shading::Chemistry || self.has_logo() {
            look.classes(ResidueClass::of_molecule(self.alignment.molecule()))
        } else {
            Vec::new()
        }
    }

    fn search<'a>(&self, look: &'a Look) -> Option<&'a str> {
        Some(&look.words.find_motif)
    }

    fn found(&self) -> Vec<AlignmentPlace> {
        let place = |(row, hit): &(usize, Range<usize>)| AlignmentPlace {
            sequence: *row,
            column: hit.start,
        };
        self.found.iter().map(place).collect()
    }

    fn searched(&mut self) {
        self.found = self.alignment.find(&self.base.query.text, FOUND);
    }
}

fn shading_id(by: Shading) -> Id {
    Id::new(match by {
        Shading::Identity => "shading-identity",
        Shading::Similarity => "shading-similarity",
        Shading::Chemistry => "shading-chemistry",
        Shading::None => "shading-none",
    })
}

#[cfg(test)]
mod tests {
    use super::{band, letter, shown};

    #[test]
    fn letters_above_each_other_do_not_touch() {
        let (upper, lower) = (shown(20.0).unwrap(), shown(9.0).unwrap());
        let foot = letter('L', [0.0, 0.0, 8.0, upper]).into_iter();
        let head = letter('E', [0.0, 20.0, 8.0, lower]).into_iter();
        let foot = foot.map(|p| p[1]).fold(f32::MIN, f32::max);
        let head = head.map(|p| p[1]).fold(f32::MAX, f32::min);
        assert!(foot + 1.0 <= head, "{foot} {head}");
        assert_eq!(shown(4.0), None);
    }

    #[test]
    fn bio004_a_letter_is_cut_at_the_edges_of_its_line() {
        let shape = [[0.0, -10.0], [10.0, 5.0], [0.0, 20.0]];
        let cut = band(&shape, 10.0);
        assert!(!cut.is_empty() && cut.len().is_multiple_of(3));
        assert!(cut.iter().all(|p| (-0.001..=10.001).contains(&p[1])));
        assert!(band(&[[0.0, 11.0], [1.0, 12.0], [2.0, 11.0]], 10.0).is_empty());
    }
}
