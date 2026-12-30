//! The way through a canvas: its elements in the order in which one reads them, for those who go
//! through a drawing with keys or hear it.

use std::collections::{HashMap, HashSet};

use super::element::{Element, Form};
use super::{Canvas, Deck, Object, bounds};
use crate::model::base::Id;

/// How often areas are cut into rows and columns within each other.
const DEEP: usize = 24;
/// The share of a box at each side that may lie over its neighbour without joining them.
const OVERLAP: f32 = 0.125;
/// The most letters of a name.
const NAME: usize = 200;

/// The places of these boxes (left, top, width, height) in the order in which one reads them: rows from
/// the top, columns in a row from the left, and so on within each of them. A column of cards is read
/// to its end before the next one, unless its cards stand in line with those beside them.
pub fn reading_order(areas: &[[f32; 4]]) -> Vec<usize> {
    let mut out = Vec::with_capacity(areas.len());
    cut(
        areas,
        (0..areas.len()).collect(),
        false,
        DEEP,
        false,
        &mut out,
    );
    out
}

/// Cuts boxes where a gap goes through all of them: `across` between columns, otherwise between rows.
/// `failed` says that the other direction found no gap.
fn cut(
    areas: &[[f32; 4]],
    mut some: Vec<usize>,
    across: bool,
    deep: usize,
    failed: bool,
    out: &mut Vec<usize>,
) {
    if some.len() < 2 {
        out.extend(some);
        return;
    }
    let side = usize::from(!across);
    let span = |at: usize| {
        let [from, long] = [areas[at][side], areas[at][side + 2]];
        [from + long * OVERLAP, from + long * (1.0 - OVERLAP)]
    };
    some.sort_by(|&a, &b| span(a)[0].total_cmp(&span(b)[0]).then(a.cmp(&b)));
    let mut parts: Vec<Vec<usize>> = Vec::new();
    let mut end = f32::NEG_INFINITY;
    for &at in &some {
        let [from, to] = span(at);
        match parts.last_mut() {
            Some(part) if from < end => part.push(at),
            _ => parts.push(vec![at]),
        }
        end = end.max(to);
    }
    if deep == 0 || (parts.len() == 1 && failed) {
        // Nothing separates them: from the top, and from the left where that is the same.
        some.sort_by(|&a, &b| {
            let [a, b] = [a, b].map(|at| areas[at]);
            a[1].total_cmp(&b[1]).then(a[0].total_cmp(&b[0]))
        });
        out.extend(some);
        return;
    }
    let failed = parts.len() == 1;
    for part in parts {
        cut(areas, part, !across, deep - 1, failed, out);
    }
}

/// What stands at a stop of the way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum StopKind {
    /// A frame; what it holds follows.
    Frame,
    /// A rectangle.
    Rectangle,
    /// A diamond.
    Diamond,
    /// An ellipse.
    Ellipse,
    /// Another shape.
    Outline,
    /// A line without an arrow.
    Line,
    /// An arrow.
    Arrow,
    /// Lines drawn by hand, all that follow each other.
    Pen,
    /// A text.
    Text,
    /// A picture.
    Picture,
    /// A sticky note.
    Note,
    /// A card.
    Card,
    /// A table.
    Table,
    /// Records.
    Records,
    /// A mind map.
    Mind,
    /// A view of the host.
    Slot,
}

/// One stop on the way.
#[derive(Clone, Debug, PartialEq)]
pub struct Stop {
    /// The elements that are read as one: more than one only for lines drawn by hand.
    pub ids: Vec<Id>,
    /// What it is.
    pub kind: StopKind,
    /// Its text on one line, shortened; empty without one.
    pub name: String,
    /// The box around it: left, top, width and height.
    pub area: [f32; 4],
    /// The frame that it stands in.
    pub inside: Option<Id>,
    /// The texts of what a line starts and ends at, where it holds on to something that has a text.
    pub ends: [Option<String>; 2],
}

/// The elements of a canvas in the order in which one reads them: the frames in the order of their
/// slides, each with what it holds, then what stands outside of them. A group stays together, and a
/// line follows what it starts from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Way {
    stops: Vec<Stop>,
    places: HashMap<Id, usize>,
}

impl Way {
    /// The way through a canvas.
    pub fn of(canvas: &Canvas, deck: &Deck) -> Way {
        let known: HashMap<&Id, &Element> = canvas.elements().map(|e| (&e.id, e)).collect();
        let slides = deck.slides(canvas);
        let frames: HashSet<&Id> = slides.iter().map(|slide| &slide.id).collect();
        let mut held: HashMap<Option<&Id>, Vec<&Element>> = HashMap::new();
        for element in canvas.elements() {
            if frames.contains(&element.id) {
                continue;
            }
            let frame = element.frame.as_ref().filter(|id| frames.contains(id));
            held.entry(frame).or_default().push(element);
        }
        let mut way = Way::default();
        for slide in &slides {
            way.push(Stop {
                ids: vec![slide.id.clone()],
                kind: StopKind::Frame,
                name: short(&slide.name),
                area: slide.area,
                inside: None,
                ends: [None, None],
            });
            let within = held.remove(&Some(&slide.id)).unwrap_or_default();
            way.section(within, Some(&slide.id), &known);
        }
        way.section(held.remove(&None).unwrap_or_default(), None, &known);
        way
    }

    /// The stops in their order.
    pub fn stops(&self) -> &[Stop] {
        &self.stops
    }

    /// The place of the stop that holds an element, counted from 0.
    pub fn place(&self, id: &Id) -> Option<usize> {
        self.places.get(id).copied()
    }

    /// The stop after the one that holds this element; the first one without an element. `None` at the
    /// end of the way.
    pub fn after(&self, id: Option<&Id>) -> Option<&Stop> {
        let here = id.and_then(|id| self.place(id));
        self.stops.get(here.map_or(0, |at| at + 1))
    }

    /// The stop before the one that holds this element; the last one without an element. `None` at the
    /// start of the way.
    pub fn before(&self, id: Option<&Id>) -> Option<&Stop> {
        let here = id.and_then(|id| self.place(id));
        self.stops
            .get(here.unwrap_or(self.stops.len()).checked_sub(1)?)
    }

    fn push(&mut self, stop: Stop) {
        for id in &stop.ids {
            self.places.insert(id.clone(), self.stops.len());
        }
        self.stops.push(stop);
    }

    /// Adds what one frame holds, or what no frame holds.
    fn section(
        &mut self,
        elements: Vec<&Element>,
        inside: Option<&Id>,
        known: &HashMap<&Id, &Element>,
    ) {
        let here: HashSet<&Id> = elements.iter().map(|e| &e.id).collect();
        // Lines go with what they start from, or else with what they end at.
        let mut lines: HashMap<&Id, Vec<&Element>> = HashMap::new();
        let mut rest = Vec::new();
        for element in elements {
            let mut holds = ends(element).into_iter().flatten();
            match holds.find(|id| here.contains(id) && **id != element.id) {
                Some(id) => lines.entry(id).or_default().push(element),
                None => rest.push(element),
            }
        }
        for unit in units(&rest) {
            for element in unit {
                self.element(element, inside, known);
                // A line can hold on to nothing that is a line, so that no line waits for another one.
                for line in lines.remove(&element.id).unwrap_or_default() {
                    self.element(line, inside, known);
                }
            }
        }
        // Only a drawing from elsewhere has lines at lines.
        let mut left: Vec<&Element> = lines.into_values().flatten().collect();
        left.sort_by(|a, b| a.id.cmp(&b.id));
        for line in left {
            self.element(line, inside, known);
        }
    }

    fn element(&mut self, element: &Element, inside: Option<&Id>, known: &HashMap<&Id, &Element>) {
        let kind = kind(element);
        if kind == StopKind::Pen
            && let Some(last) = self.stops.last_mut()
            && last.kind == kind
            && last.inside.as_ref() == inside
        {
            last.area = united(last.area, bounds(element));
            last.ids.push(element.id.clone());
            self.places.insert(element.id.clone(), self.stops.len() - 1);
            return;
        }
        let name = |id: Option<&Id>| -> Option<String> {
            let name = name(known.get(id?)?);
            (!name.is_empty()).then_some(name)
        };
        self.push(Stop {
            ids: vec![element.id.clone()],
            kind,
            name: self::name(element),
            area: bounds(element),
            inside: inside.cloned(),
            ends: ends(element).map(name),
        });
    }
}

/// What is read together, in its order: a group or a single element.
fn units<'a>(elements: &[&'a Element]) -> Vec<Vec<&'a Element>> {
    let mut groups: HashMap<&Id, usize> = HashMap::new();
    let mut units: Vec<(Vec<&'a Element>, Vec<[f32; 4]>)> = Vec::new();
    for &element in elements {
        // The outermost group is the last one.
        let at = match element.groups.last() {
            Some(group) => *groups.entry(group).or_insert(units.len()),
            None => units.len(),
        };
        if at == units.len() {
            units.push(Default::default());
        }
        units[at].0.push(element);
        units[at].1.push(bounds(element));
    }
    let whole = |(_, areas): &(Vec<_>, Vec<[f32; 4]>)| {
        let first = areas.first().copied().unwrap_or_default();
        areas.iter().fold(first, |all, area| united(all, *area))
    };
    let areas: Vec<[f32; 4]> = units.iter().map(whole).collect();
    let within = |at: usize| {
        let (elements, areas) = &units[at];
        reading_order(areas)
            .into_iter()
            .map(|at| elements[at])
            .collect()
    };
    reading_order(&areas).into_iter().map(within).collect()
}

/// The box around two boxes.
pub(crate) fn united(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let low = [a[0].min(b[0]), a[1].min(b[1])];
    let high = [
        (a[0] + a[2]).max(b[0] + b[2]),
        (a[1] + a[3]).max(b[1] + b[3]),
    ];
    [low[0], low[1], high[0] - low[0], high[1] - low[1]]
}

/// What the ends of a line hold on to.
fn ends(element: &Element) -> [Option<&Id>; 2] {
    match &element.form {
        Form::Line(line) => line.ends.each_ref().map(|end| Some(&end.as_ref()?.to)),
        _ => [None, None],
    }
}

fn kind(element: &Element) -> StopKind {
    match &element.form {
        Form::Frame(_) => StopKind::Frame,
        Form::Rectangle => StopKind::Rectangle,
        Form::Diamond => StopKind::Diamond,
        Form::Ellipse => StopKind::Ellipse,
        Form::Shape(_) => StopKind::Outline,
        Form::Line(line) if line.heads == [super::Head::None; 2] => StopKind::Line,
        Form::Line(_) => StopKind::Arrow,
        Form::Pen(_) => StopKind::Pen,
        Form::Text(_) => StopKind::Text,
        Form::Image(_) => StopKind::Picture,
        Form::Object(object) => match &**object {
            Object::Note(_) => StopKind::Note,
            Object::Card(_) => StopKind::Card,
            Object::Table(_) => StopKind::Table,
            Object::Records(_) => StopKind::Records,
            Object::Mind(_) => StopKind::Mind,
            Object::Slot(_) => StopKind::Slot,
        },
    }
}

/// The text of an element on one line.
fn name(element: &Element) -> String {
    let words = element.words().map(|words| words.text.as_str());
    let own = match &element.form {
        Form::Frame(name) => name,
        Form::Object(object) => match &**object {
            Object::Note(note) => &note.text,
            Object::Card(card) => &card.title,
            Object::Records(records) => &records.title,
            Object::Mind(mind) => &mind.root.text,
            Object::Slot(slot) => &slot.name,
            Object::Table(_) => "",
        },
        _ => "",
    };
    short(words.unwrap_or(own))
}

/// A text on one line, shortened.
fn short(text: &str) -> String {
    let mut out = String::new();
    for word in text.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
        if let Some((end, _)) = out.char_indices().nth(NAME) {
            out.truncate(end);
            out.push('…');
            break;
        }
    }
    out
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::model::canvas::{Attachment, Head, Note, PenLine, Words};

    fn text(id: &str, at: [f32; 2]) -> Element {
        let form = Form::Text(Words::new(id));
        Element::new(Id::new(id), form, [at[0], at[1], 60.0, 20.0])
    }

    fn arrow(id: &str, ends: [&str; 2]) -> Element {
        let mut arrow = Element::line(
            Id::new(id),
            &[[0.0, 0.0], [900.0, 900.0]],
            [Head::None, Head::Arrow],
        );
        if let Form::Line(line) = &mut arrow.form {
            line.ends = ends.map(|to| {
                Some(Attachment {
                    to: Id::new(to),
                    at: [0.5; 2],
                    gap: 0.0,
                })
            });
        }
        arrow
    }

    fn way(elements: Vec<Element>) -> Way {
        let mut canvas = Canvas::new();
        canvas.add_all(elements).unwrap();
        Way::of(&canvas, &Deck::new())
    }

    fn read(way: &Way) -> Vec<&str> {
        way.stops().iter().map(|s| s.ids[0].as_str()).collect()
    }

    #[test]
    fn cnv325_rows_and_then_columns() {
        // Two lines whose words do not stand exactly on one height.
        let words = [("b", [100.0, 4.0]), ("d", [90.0, 50.0]), ("c", [0.0, 47.0])];
        let mut all: Vec<Element> = words.map(|(id, at)| text(id, at)).into();
        all.push(text("a", [0.0, 0.0]));
        assert_eq!(read(&way(all)), ["a", "b", "c", "d"]);
        // A title over two columns, the cards of which do not stand in line.
        let areas = [
            [0.0, 0.0, 300.0, 30.0],
            [0.0, 40.0, 100.0, 60.0],
            [200.0, 40.0, 100.0, 90.0],
            [0.0, 110.0, 100.0, 60.0],
            [200.0, 140.0, 100.0, 90.0],
        ];
        assert_eq!(reading_order(&areas), [0, 1, 3, 2, 4]);
    }

    #[test]
    fn cnv325_boxes_that_nothing_separates_are_read_from_the_top() {
        let areas = [
            [30.0, 30.0, 100.0, 100.0],
            [0.0, 0.0, 100.0, 100.0],
            [20.0, 0.0, 100.0, 100.0],
        ];
        assert_eq!(reading_order(&areas), [1, 2, 0]);
        let steps: Vec<[f32; 4]> = (0..20_000)
            .map(|at| [at as f32, at as f32, 100.0, 100.0])
            .collect();
        assert_eq!(reading_order(&steps).len(), steps.len());
    }

    #[test]
    fn cnv326_a_frame_with_what_it_holds_then_the_rest() {
        let frame = |id: &str, x: f32| {
            let form = Form::Frame(id.to_owned());
            Element::new(Id::new(id), form, [x, 0.0, 400.0, 400.0])
        };
        let mut inner = text("inner", [510.0, 10.0]);
        inner.frame = Some(Id::new("second"));
        let mut lost = text("lost", [0.0, 900.0]);
        lost.frame = Some(Id::new("gone"));
        let way = way(vec![
            text("outside", [0.0, -100.0]),
            inner,
            lost,
            frame("second", 500.0),
            frame("first", 0.0),
        ]);
        assert_eq!(read(&way), ["first", "second", "inner", "outside", "lost"]);
        assert_eq!(way.stops()[2].inside, Some(Id::new("second")));
    }

    #[test]
    fn cnv327_groups_stay_together_and_lines_follow_their_start() {
        let mut far = text("far", [500.0, 0.0]);
        let mut near = text("near", [0.0, 0.0]);
        for element in [&mut far, &mut near] {
            element.groups = vec![Id::new("inner"), Id::new("group")];
        }
        far.groups = vec![Id::new("group")];
        let way = way(vec![
            arrow("arrow", ["near", "between"]),
            far,
            text("between", [200.0, 60.0]),
            near,
            arrow("odd", ["arrow", "nobody"]),
        ]);
        assert_eq!(read(&way), ["near", "arrow", "far", "between", "odd"]);
        let arrow = &way.stops()[1];
        assert_eq!(arrow.kind, StopKind::Arrow);
        assert_eq!(arrow.ends, ["near", "between"].map(|n| Some(n.to_owned())));
    }

    #[test]
    fn cnv328_lines_by_hand_that_follow_each_other_are_one_stop() {
        let pen = |id: &str, x: f32| {
            let mut pen = Element::new(Id::new(id), Form::Pen(PenLine::default()), [0.0; 4]);
            pen.set_points(&[[x, 0.0], [x + 5.0, 10.0]]);
            pen
        };
        let way = way(vec![pen("1", 0.0), pen("2", 10.0), text("t", [50.0, 0.0])]);
        assert_eq!(read(&way), ["1", "t"]);
        assert_eq!(way.stops()[0].area, [0.0, 0.0, 15.0, 10.0]);
        assert_eq!(way.place(&Id::new("2")), Some(0));
        assert_eq!(way.after(Some(&Id::new("2"))).unwrap().name, "t");
    }

    #[test]
    fn cnv328_the_way_goes_forward_and_back_and_ends() {
        let way = way(vec![text("a", [0.0, 0.0]), text("b", [0.0, 50.0])]);
        let [a, b] = ["a", "b"].map(Id::new);
        assert_eq!(way.after(None).unwrap().ids, std::slice::from_ref(&a));
        assert_eq!(way.after(Some(&a)).unwrap().ids, std::slice::from_ref(&b));
        assert!(way.after(Some(&b)).is_none());
        assert_eq!(way.before(None).unwrap().ids, std::slice::from_ref(&b));
        assert!(way.before(Some(&a)).is_none());
        assert!(Way::default().after(None).is_none());
        assert!(Way::default().before(None).is_none());
    }

    #[test]
    fn cnv329_names_are_short_and_on_one_line() {
        let note = Note {
            text: format!("Two\n lines {}", "ä".repeat(500)),
            ..Note::default()
        };
        let form = Form::Object(Box::new(Object::Note(note)));
        let way = way(vec![Element::new(Id::new("n"), form, [0.0, 0.0, 9.0, 9.0])]);
        let stop = &way.stops()[0];
        assert_eq!(stop.kind, StopKind::Note);
        assert!(stop.name.starts_with("Two lines ää"));
        assert_eq!(stop.name.chars().count(), NAME + 1);
    }
}
