//! `PedigreeState`: a family with the usual signs, a row for each generation.

use rune::Key;

use super::parts::{Base, Entry, Extent, Hold, Look, Parts, SIGN, Sheet, Spot, Step, arrow_head};
use crate::model::biology::{Affection, FamilyPlaces, Pedigree, Person, Sex};
use crate::model::plot::MarkerShape;
use crate::view::messages::fill;
use crate::view::patterns::ToolItem;
use crate::view::render::{Figure, shortened};

/// The size of the sign of a person.
const SYMBOL: f32 = 32.0;
/// The least and the largest distance between two persons.
const APART: [f32; 2] = [72.0, 136.0];
/// The distance between two lines that join children of different couples.
const LANE: f32 = 9.0;
/// From the sign of a child up to the line that joins it with its brothers and sisters.
const HANG: f32 = 22.0;
/// How far each of the two lines between related parents is from the middle.
const DOUBLE: f32 = 2.25;
/// The room around the drawing.
const EDGE: f32 = 12.0;

/// What a `NotationView` shows of a [`Pedigree`], which the host stores: the selected person, by the
/// place in [`Pedigree::persons`].
#[derive(Clone, Debug)]
pub struct PedigreeState {
    base: Base,
    pedigree: Pedigree,
    places: FamilyPlaces,
    selected: Option<usize>,
}

/// The number of a generation as it is written in pedigrees.
pub(super) fn roman(mut number: usize) -> String {
    const SIGNS: [(usize, &str); 9] = [
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut text = String::new();
    for (value, sign) in SIGNS {
        while number >= value {
            text.push_str(sign);
            number -= value;
        }
    }
    text
}

/// Whether a person has what a sign stands for.
type Has = fn(&Person) -> bool;

/// The sign of a person: a square, a circle or a diamond, as full as the condition says.
fn symbol(at: [f32; 2], size: f32, person: &Person, look: &Look) -> Vec<Figure> {
    let (shape, size) = match person.sex() {
        Sex::Male => (MarkerShape::Square, size * 0.94),
        Sex::Female => (MarkerShape::Circle, size),
        Sex::Unknown => (MarkerShape::Diamond, size),
    };
    let width = if size > 20.0 {
        look.tokens.outline_width
    } else {
        1.0
    };
    let sign = |size, color| Figure::Sign(at, size, shape, color);
    // The edge of a square on its corner is measured along its diagonal.
    let edge = if shape == MarkerShape::Diamond {
        2.0 * std::f32::consts::SQRT_2
    } else {
        2.0
    };
    let mut figures = vec![sign(size, look.ink())];
    if person.condition() != Affection::Affected {
        figures.push(sign(size - edge * width, look.ground().alpha(1.0)));
    }
    if person.condition() == Affection::Carrier {
        figures.push(Figure::Sign(
            at,
            size * 0.3,
            MarkerShape::Circle,
            look.ink(),
        ));
    }
    if person.is_deceased() {
        let half = size * 0.68;
        let slash = vec![[at[0] - half, at[1] + half], [at[0] + half, at[1] - half]];
        figures.push(Figure::Line(
            slash,
            width,
            crate::model::plot::StrokePattern::Solid,
            look.ink(),
        ));
    }
    figures
}

/// The places of the drawing, in points.
struct Grid {
    left: f32,
    step: f32,
    /// From the top of a generation to the middle of its signs, and to the next generation.
    middle: f32,
    row: f32,
}

impl PedigreeState {
    /// The state of the view with the element key `key`, without a selection.
    pub fn new(key: impl Into<String>, pedigree: Pedigree) -> PedigreeState {
        PedigreeState {
            base: Base::new(key),
            places: pedigree.places(),
            pedigree,
            selected: None,
        }
    }

    /// The family.
    pub fn pedigree(&self) -> &Pedigree {
        &self.pedigree
    }

    /// Shows another family, without a selection.
    pub fn set_pedigree(&mut self, pedigree: Pedigree) {
        self.places = pedigree.places();
        self.pedigree = pedigree;
        self.selected = None;
    }

    /// The selected person.
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// Selects a person, or none.
    pub fn select(&mut self, person: Option<usize>) {
        self.selected = person.filter(|p| *p < self.pedigree.persons().len());
    }

    /// The generation of a person, from 0.
    pub(super) fn generation(&self, person: usize) -> usize {
        self.places.at(person).map_or(0, |at| at.0)
    }

    /// Generation and number of a person, such as II-3.
    pub(super) fn number(&self, person: usize) -> String {
        let generation = self.generation(person);
        let number = self.places.number(person).unwrap_or(0);
        format!("{}-{number}", roman(generation + 1))
    }

    fn grid(&self, look: &Look) -> Grid {
        let numerals = roman(self.places.rows().len());
        let left = EDGE + look.wide(&numerals).max(look.wide("VIII")) + look.layout.space.group;
        let persons = self.pedigree.persons().iter();
        let texts = persons
            .flat_map(|p| [Some(p.name()), p.second_line()])
            .flatten();
        let widest = texts.map(|t| look.wide(t)).fold(0.0, f32::max) + look.layout.space.related;
        // As wide as the names need, narrower where the family would not fit, but never too narrow.
        let count = self.places.width() + 1.0;
        let fits = (look.room[0] - left - EDGE) / count;
        let wide = widest.clamp(APART[0], APART[1]);
        let step = fits.clamp(APART[0], APART[1]).min(wide.max(APART[0] * 1.2));
        let couples = self.pedigree.couples().len();
        let lanes = (0..couples).map(|c| self.places.lane(c)).max().unwrap_or(0);
        let names = 2.0 * look.line();
        Grid {
            left,
            step,
            middle: EDGE + SYMBOL / 2.0,
            row: SYMBOL + names + lanes as f32 * LANE + look.layout.space.group + HANG,
        }
    }

    fn place(&self, grid: &Grid, person: usize) -> [f32; 2] {
        let (generation, x) = self.places.at(person).unwrap_or_default();
        [
            grid.left + (x + 0.5) * grid.step,
            grid.middle + generation as f32 * grid.row,
        ]
    }

    fn lines(&self, sheet: &mut Sheet<usize>, look: &Look, grid: &Grid) {
        let ink = look.ink();
        let twins: Vec<(&[usize], bool)> = self.pedigree.twins().collect();
        for (couple, (parents, children, related)) in self.pedigree.couples().enumerate() {
            let [one, other] = parents.map(|p| self.place(grid, p));
            let offsets: &[f32] = if related { &[-DOUBLE, DOUBLE] } else { &[0.0] };
            let from = if related { DOUBLE } else { 0.0 };
            for off in offsets {
                let line = [one, other].map(|[x, y]| [x, y + off]);
                sheet.line(line.to_vec(), look.tokens.outline_width, ink);
            }
            let Some(&first) = children.first() else {
                continue;
            };
            let below = self.place(grid, first)[1];
            let x = (one[0] + other[0]) / 2.0;
            let y = below - SYMBOL / 2.0 - HANG - self.places.lane(couple) as f32 * LANE;
            // Twins hang from one place.
            let hang = |child: usize| {
                let group = twins.iter().find(|(t, _)| t.contains(&child));
                let own = [child];
                let of = group.map_or(&own[..], |g| g.0);
                of.iter().map(|c| self.place(grid, *c)[0]).sum::<f32>() / of.len() as f32
            };
            let hooks = children.iter().map(|c| hang(*c));
            let ends = hooks.fold([x, x], |e, h| [e[0].min(h), e[1].max(h)]);
            sheet.line(
                vec![[x, one[1].max(other[1]) + from], [x, y]],
                look.tokens.outline_width,
                ink,
            );
            let half = look.tokens.outline_width / 2.0;
            sheet.line(
                vec![[ends[0] - half, y], [ends[1] + half, y]],
                look.tokens.outline_width,
                ink,
            );
            for &child in children {
                let [to, top] = self.place(grid, child);
                sheet.line(
                    vec![[hang(child), y], [to, top - SYMBOL / 2.0 + 1.0]],
                    look.tokens.outline_width,
                    ink,
                );
            }
            for (group, _) in twins
                .iter()
                .filter(|(g, same)| *same && children.contains(&g[0]))
            {
                let half = (y + below - SYMBOL / 2.0) / 2.0;
                let middle = hang(group[0]);
                let xs = group
                    .iter()
                    .map(|c| (self.place(grid, *c)[0] + middle) / 2.0);
                let ends = xs.fold([middle, middle], |e, h| [e[0].min(h), e[1].max(h)]);
                sheet.line(
                    ends.map(|x| [x, half]).to_vec(),
                    look.tokens.outline_width,
                    ink,
                );
            }
        }
    }

    fn person(&self, sheet: &mut Sheet<usize>, look: &Look, grid: &Grid, person: usize) {
        let [x, y] = self.place(grid, person);
        let who = &self.pedigree.persons()[person];
        let half = SYMBOL / 2.0;
        let chosen = self.selected == Some(person);
        if chosen {
            let out = half + 4.0;
            let color = look.chosen();
            // An area that hides no line, with an edge.
            sheet.rect(
                [x - out, y - out, 2.0 * out, 2.0 * out],
                color.alpha(look.tokens.area_share),
            );
            let [l, t, r, b] = [x - out, y - out, x + out, y + out];
            let edge = vec![[l, t], [r, t], [r, b], [l, b], [l, t], [r, t]];
            sheet.line(edge, look.tokens.outline_width, color);
        }
        sheet.figures.extend(symbol([x, y], SYMBOL, who, look));
        if who.condition() == Affection::Unknown {
            let place = [x - half, y - half, SYMBOL, SYMBOL];
            sheet.text(look, "?".to_owned(), place, Hold::Middle, look.ink());
        }
        if who.is_proband() {
            let tip = [x - half - 1.0, y + half * 0.75];
            let from = [tip[0] - 18.0, tip[1] + 14.0];
            let (end, head) = arrow_head(from, tip, look.tokens.outline_width);
            sheet.line(vec![from, end], look.tokens.outline_width, look.ink());
            sheet.figures.push(Figure::Triangles(head, look.ink()));
        }
        let line = look.line();
        let room = grid.step - look.layout.space.control;
        let texts = [
            (Some(who.name()), look.ink()),
            (who.second_line(), look.quiet()),
        ];
        let mut top = y + half + look.layout.space.control + 1.0;
        for (text, color) in texts {
            let Some(text) = text.filter(|t| !t.is_empty()) else {
                continue;
            };
            let text = shortened(&look.kit, text, room);
            sheet.text(
                look,
                text,
                [x - room / 2.0, top, room, line],
                Hold::Middle,
                color,
            );
            top += line;
        }
        let wide = room.min(grid.step).max(SYMBOL);
        sheet.spots.push(Spot {
            at: [x - wide / 2.0, y - half, wide, SYMBOL + 2.0 * line],
            item: person,
            part: person.to_string(),
            name: self.say(&person, look),
            selected: chosen,
            cell: 0.0,
        });
    }

    /// The nearest person to one of `among`, seen from left to right.
    fn nearest(&self, among: impl Iterator<Item = usize>, person: usize) -> Option<usize> {
        let x = |p: usize| self.places.at(p).map_or(0.0, |at| at.1);
        let far = |p: &usize| (x(*p) - x(person)).abs();
        among.min_by(|a, b| far(a).total_cmp(&far(b)))
    }
}

impl Parts for PedigreeState {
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

    fn tools(&self, _: &Look) -> Vec<ToolItem> {
        Vec::new()
    }

    fn turn(&mut self, _: &str) -> bool {
        false
    }

    fn key(&mut self, key: &Key, _: &Look) -> Option<Step<usize>> {
        let rows = self.places.rows();
        let first = rows.first()?.first().copied();
        let last = rows.last()?.last().copied();
        let moves = matches!(
            key,
            Key::Left | Key::Right | Key::Up | Key::Down | Key::Home | Key::End
        );
        if !moves {
            return None;
        }
        let Some(now) = self.selected else {
            return first.map(Step::To);
        };
        let (row, _) = self.places.at(now)?;
        let at = self.places.number(now)? - 1;
        let next = match key {
            Key::Left => at.checked_sub(1).map(|at| rows[row][at]),
            Key::Right => rows[row].get(at + 1).copied(),
            // The parents and the children, or else who stands nearest in that generation.
            Key::Up => match self.pedigree.parents(now) {
                Some(parents) => self.nearest(parents.into_iter(), now),
                None => row
                    .checked_sub(1)
                    .and_then(|r| self.nearest(rows[r].iter().copied(), now)),
            },
            Key::Down => {
                let couples = self.pedigree.couples().filter(|c| c.0.contains(&now));
                let own: Vec<usize> = couples.flat_map(|c| c.1.iter().copied()).collect();
                let below = rows.get(row + 1).into_iter().flatten().copied();
                self.nearest(own.into_iter(), now)
                    .or_else(|| self.nearest(below, now))
            }
            Key::Home => first,
            _ => last,
        };
        Some(Step::To(next.unwrap_or(now)))
    }

    fn extent(&self, look: &Look) -> Extent {
        let grid = self.grid(look);
        let wide = grid.left + (self.places.width() + 1.0) * grid.step + EDGE;
        let below = self.places.rows().len().saturating_sub(1) as f32 * grid.row;
        let last = SYMBOL + look.layout.space.control + 2.0 * look.line();
        Extent::Whole([wide, below + last + 2.0 * EDGE])
    }

    fn sheet(&self, look: &Look, _: usize) -> Sheet<usize> {
        let grid = self.grid(look);
        let mut sheet = Sheet::default();
        self.lines(&mut sheet, look, &grid);
        for (at, row) in self.places.rows().iter().enumerate() {
            let y = grid.middle + at as f32 * grid.row - look.line() / 2.0;
            let place = [EDGE, y, grid.left - EDGE, look.line()];
            sheet.text(look, roman(at + 1), place, Hold::Left, look.quiet());
            for &person in row {
                self.person(&mut sheet, look, &grid, person);
            }
        }
        sheet
    }

    fn line_of(&self, _: &usize, _: &Look) -> usize {
        0
    }

    fn part(&self, item: &usize, _: &Look) -> String {
        item.to_string()
    }

    fn say(&self, item: &usize, look: &Look) -> String {
        let words = &look.words;
        let who = &self.pedigree.persons()[*item];
        let mut said = vec![self.number(*item)];
        said.extend(Some(who.name().to_owned()).filter(|n| !n.is_empty()));
        said.extend(who.second_line().map(str::to_owned));
        said.push(match who.sex() {
            Sex::Female => words.female.clone(),
            Sex::Male => words.male.clone(),
            Sex::Unknown => words.sex_unknown.clone(),
        });
        said.push(condition(who, look));
        if who.is_deceased() {
            said.push(words.deceased.clone());
        }
        if who.is_proband() {
            said.push(words.proband.clone());
        }
        if let Some((_, same)) = self.pedigree.twins().find(|t| t.0.contains(item)) {
            said.push(if same {
                words.twin_identical.clone()
            } else {
                words.twin.clone()
            });
        }
        if self.pedigree.couples().any(|c| c.2 && c.1.contains(item)) {
            said.push(words.parents_related.clone());
        }
        said.join(" · ")
    }

    fn summary(&self, look: &Look) -> String {
        let persons = self.pedigree.persons();
        let affected = persons
            .iter()
            .filter(|p| p.condition() == Affection::Affected)
            .count();
        fill(
            &look.words.pedigree_summary,
            &[
                ("count", &look.written.number(&persons.len().to_string())),
                ("generations", &self.places.rows().len().to_string()),
                ("affected", &look.written.number(&affected.to_string())),
            ],
        )
    }

    /// Only the signs that the family has.
    fn legend(&self, look: &Look) -> Vec<Entry> {
        let words = &look.words;
        let person = |sex| Person::new("", sex);
        let known = |affection| person(Sex::Unknown).affection(affection);
        let signs: [(Person, &str, Has); 7] = [
            (person(Sex::Female), &words.female, |p| {
                p.sex() == Sex::Female
            }),
            (person(Sex::Male), &words.male, |p| p.sex() == Sex::Male),
            (person(Sex::Unknown), &words.sex_unknown, |p| {
                p.sex() == Sex::Unknown
            }),
            (known(Affection::Affected), &words.affected, |p| {
                p.condition() == Affection::Affected
            }),
            (known(Affection::Carrier), &words.carrier, |p| {
                p.condition() == Affection::Carrier
            }),
            (
                person(Sex::Unknown).deceased(),
                &words.deceased,
                Person::is_deceased,
            ),
            (
                person(Sex::Unknown).proband(),
                &words.proband,
                Person::is_proband,
            ),
        ];
        let there = |has: &Has| self.pedigree.persons().iter().any(has);
        let shown = signs.iter().filter(|(.., has)| there(has));
        shown
            .map(|(person, name, _)| {
                let figures = if person.is_proband() {
                    let (from, tip) = ([1.0, SIGN - 1.0], [SIGN - 1.0, 1.0]);
                    let (end, head) = arrow_head(from, tip, look.tokens.outline_width);
                    let line = vec![from, end];
                    let solid = crate::model::plot::StrokePattern::Solid;
                    vec![
                        Figure::Line(line, look.tokens.outline_width, solid, look.ink()),
                        Figure::Triangles(head, look.ink()),
                    ]
                } else {
                    symbol([SIGN / 2.0; 2], SIGN, person, look)
                };
                Entry {
                    figures,
                    name: (*name).to_owned(),
                }
            })
            .collect()
    }
}

pub(super) fn condition(who: &Person, look: &Look) -> String {
    let words = &look.words;
    match who.condition() {
        Affection::Affected => words.affected.clone(),
        Affection::Unaffected => words.unaffected.clone(),
        Affection::Carrier => words.carrier.clone(),
        Affection::Unknown => words.condition_unknown.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::roman;

    #[test]
    fn bio016_generations_have_roman_numbers() {
        assert_eq!(
            [1, 4, 9, 14, 42].map(roman),
            ["I", "IV", "IX", "XIV", "XLII"]
        );
    }
}
