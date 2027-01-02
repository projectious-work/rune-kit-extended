//! Slides: the frames of a canvas in an order, with notes for the person who speaks.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use super::element::{Element, Form, TEXT};
use super::{Canvas, bounds, reading_order};
use crate::model::base::{Id, ModelError};

/// The most bytes of all notes together.
const NOTES: usize = 1_000_000;
/// The most frames that a deck remembers.
const FRAMES: usize = 20_000;

/// What makes slides of the frames of a canvas: their order, the notes of the speaker, and which of
/// them a presentation leaves out. A frame that the deck does not know yet is a slide too, so that an
/// empty deck shows all frames in the order in which one reads them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Deck {
    order: Vec<Id>,
    notes: BTreeMap<Id, String>,
    left_out: BTreeSet<Id>,
}

/// One change of a deck, so that it can be reported and made later, as one step to undo.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DeckChange {
    /// A slide goes to a place, counted from 0.
    Moved(Id, usize),
    /// A slide has these notes.
    Notes(Id, String),
    /// Presentations leave a slide out, or take it in again.
    LeftOut(Id, bool),
}

/// A frame as a slide.
#[derive(Clone, Debug, PartialEq)]
pub struct Slide {
    /// The frame.
    pub id: Id,
    /// Its name, which can be empty.
    pub name: String,
    /// What it shows of the drawing: left, top, width and height.
    pub area: [f32; 4],
    /// Whether a presentation leaves it out.
    pub left_out: bool,
}

impl Deck {
    /// A deck that knows nothing: all frames in the order in which one reads them.
    pub fn new() -> Deck {
        Deck::default()
    }

    /// Makes a change. Whether something is different now.
    ///
    /// # Errors
    ///
    /// Notes that are too long, as in [`Deck::set_notes`].
    pub fn apply(&mut self, canvas: &Canvas, change: DeckChange) -> Result<bool, ModelError> {
        let before = self.clone();
        match change {
            DeckChange::Moved(id, place) => {
                self.move_to(canvas, &id, place);
            }
            DeckChange::Notes(id, notes) => self.set_notes(id, notes)?,
            DeckChange::LeftOut(id, out) => self.leave_out(id, out),
        }
        Ok(*self != before)
    }

    /// The frames of the canvas as slides. Those that the deck orders come first, those that were
    /// added since then follow as one reads them.
    pub fn slides(&self, canvas: &Canvas) -> Vec<Slide> {
        let frames: Vec<&Element> = canvas
            .elements()
            .filter(|element| matches!(element.form, Form::Frame(_)))
            .collect();
        let areas: Vec<[f32; 4]> = frames.iter().map(|frame| bounds(frame)).collect();
        let places: HashMap<&Id, usize> = self.order.iter().zip(0..).collect();
        let mut read = reading_order(&areas);
        // A stable sort: those without a place keep the order in which one reads them.
        read.sort_by_key(|&at| places.get(&frames[at].id).copied().unwrap_or(usize::MAX));
        let slide = |at: usize| Slide {
            id: frames[at].id.clone(),
            name: match &frames[at].form {
                Form::Frame(name) => name.trim().to_owned(),
                _ => String::new(),
            },
            area: areas[at],
            left_out: self.left_out.contains(&frames[at].id),
        };
        read.into_iter().map(slide).collect()
    }

    /// The order that was given to the frames; empty as long as it is the one in which one reads them.
    pub fn order(&self) -> &[Id] {
        &self.order
    }

    /// Gives the frames this order. An identity that comes twice counts where it comes first.
    ///
    /// # Errors
    ///
    /// More than 20,000 frames.
    pub fn set_order(&mut self, order: Vec<Id>) -> Result<(), ModelError> {
        if order.len() > FRAMES {
            return Err(ModelError::LimitExceeded {
                limit: "canvas_slides",
            });
        }
        let mut seen = HashSet::new();
        let first: Vec<bool> = order.iter().map(|id| seen.insert(id)).collect();
        let kept = order.iter().zip(first).filter(|(_, first)| *first);
        self.order = kept.map(|(id, _)| id.clone()).collect();
        Ok(())
    }

    /// Moves a slide to a place, counted from 0; one beyond the end is the last one. Whether that
    /// changed the order.
    pub fn move_to(&mut self, canvas: &Canvas, id: &Id, place: usize) -> bool {
        let slides = self.slides(canvas);
        let mut order: Vec<Id> = slides.into_iter().map(|slide| slide.id).collect();
        let Some(from) = order.iter().position(|other| other == id) else {
            return false;
        };
        let to = place.min(order.len() - 1);
        if from == to {
            return false;
        }
        let moved = order.remove(from);
        order.insert(to, moved);
        self.order = order;
        true
    }

    /// The notes of the speaker for a frame.
    pub fn notes(&self, id: &Id) -> &str {
        self.notes.get(id).map_or("", String::as_str)
    }

    /// All notes with their frames.
    pub fn all_notes(&self) -> impl Iterator<Item = (&Id, &str)> {
        self.notes.iter().map(|(id, notes)| (id, notes.as_str()))
    }

    /// Keeps notes for a frame. An empty text removes them.
    ///
    /// # Errors
    ///
    /// Notes of more than 20,000 bytes, or of more than a million together. The former notes stay then.
    pub fn set_notes(&mut self, id: Id, notes: impl Into<String>) -> Result<(), ModelError> {
        let notes = notes.into();
        if notes.trim().is_empty() {
            self.notes.remove(&id);
            return Ok(());
        }
        let others = self.notes.iter().filter(|(other, _)| **other != id);
        let used: usize = others.map(|(_, notes)| notes.len()).sum();
        if notes.len() > TEXT || used + notes.len() > NOTES {
            return Err(ModelError::LimitExceeded {
                limit: "canvas_slide_notes",
            });
        }
        self.notes.insert(id, notes);
        Ok(())
    }

    /// Gives many frames their notes at once, and says how many of them there was no room for.
    pub(super) fn add_notes(&mut self, all: Vec<(Id, &str)>) -> usize {
        let mut used: usize = self.notes.values().map(String::len).sum();
        let mut refused = 0;
        for (id, notes) in all {
            if notes.trim().is_empty() {
                continue;
            }
            if notes.len() > TEXT || used + notes.len() > NOTES {
                refused += 1;
                continue;
            }
            used += notes.len();
            let old = self.notes.insert(id, notes.to_owned());
            used -= old.map_or(0, |old| old.len());
        }
        refused
    }

    /// The frames that a presentation leaves out.
    pub fn left_out(&self) -> impl Iterator<Item = &Id> {
        self.left_out.iter()
    }

    /// Leaves a frame out of presentations, or takes it in again.
    pub fn leave_out(&mut self, id: Id, out: bool) {
        if !out {
            self.left_out.remove(&id);
        } else if self.left_out.len() < FRAMES {
            self.left_out.insert(id);
        }
    }

    /// Forgets the frames that the canvas no longer has. Before that, a frame that comes back, as
    /// after a step was undone, finds its place and its notes again.
    pub fn tidy(&mut self, canvas: &Canvas) {
        let frames = canvas
            .elements()
            .filter(|e| matches!(e.form, Form::Frame(_)));
        let known: HashSet<&Id> = frames.map(|e| &e.id).collect();
        self.order.retain(|id| known.contains(id));
        self.notes.retain(|id, _| known.contains(id));
        self.left_out.retain(|id| known.contains(id));
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn frame(id: &str, x: f32, y: f32) -> Element {
        let area = [x, y, 160.0, 90.0];
        Element::new(Id::new(id), Form::Frame(format!(" {id} ")), area)
    }

    fn board() -> Canvas {
        let mut canvas = Canvas::new();
        for (id, x, y) in [("d", 200.0, 104.0), ("b", 200.0, 3.0), ("c", 0.0, 100.0)] {
            canvas.add(frame(id, x, y)).unwrap();
        }
        let shape = Element::new(Id::new("shape"), Form::Ellipse, [0.0, 0.0, 9.0, 9.0]);
        canvas.add(shape).unwrap();
        canvas.add(frame("a", 0.0, 0.0)).unwrap();
        canvas
    }

    fn names(deck: &Deck, canvas: &Canvas) -> String {
        deck.slides(canvas).into_iter().map(|s| s.name).collect()
    }

    #[test]
    fn cnv320_all_frames_are_slides_in_the_order_in_which_one_reads_them() {
        assert_eq!(names(&Deck::new(), &board()), "abcd");
    }

    #[test]
    fn cnv321_a_slide_moves_and_a_new_frame_comes_last() {
        let (mut deck, mut canvas) = (Deck::new(), board());
        assert!(deck.move_to(&canvas, &Id::new("d"), 0));
        assert_eq!(names(&deck, &canvas), "dabc");
        assert!(deck.move_to(&canvas, &Id::new("d"), 99));
        assert!(!deck.move_to(&canvas, &Id::new("d"), 3), "there already");
        assert!(!deck.move_to(&canvas, &Id::new("shape"), 0), "no frame");
        canvas.add(frame("e", -500.0, -500.0)).unwrap();
        assert_eq!(names(&deck, &canvas), "abcde");
    }

    #[test]
    fn cnv322_a_frame_that_comes_back_finds_its_place_and_notes() {
        let (mut deck, whole) = (Deck::new(), board());
        let c = Id::new("c");
        deck.move_to(&whole, &c, 0);
        deck.set_notes(c.clone(), "Slowly.").unwrap();
        let mut without = whole.clone();
        without.remove(std::slice::from_ref(&c));
        assert_eq!(names(&deck, &without), "abd");
        assert_eq!(names(&deck, &whole), "cabd");
        deck.tidy(&without);
        assert_eq!(deck.notes(&c), "");
        assert_eq!(names(&deck, &whole), "abdc");
    }

    #[test]
    fn cnv323_notes_have_a_limit_and_empty_ones_are_none() {
        let mut deck = Deck::new();
        let a = Id::new("a");
        deck.set_notes(a.clone(), "Hello").unwrap();
        assert!(deck.set_notes(a.clone(), "x".repeat(TEXT + 1)).is_err());
        assert_eq!(deck.notes(&a), "Hello");
        for at in 0..NOTES / TEXT {
            let _ = deck.set_notes(Id::new(at.to_string()), "x".repeat(TEXT));
        }
        let all: usize = deck.all_notes().map(|(_, notes)| notes.len()).sum();
        assert!(all <= NOTES);
        deck.set_notes(a.clone(), " \n").unwrap();
        assert!(deck.all_notes().all(|(id, _)| *id != a));
    }

    #[test]
    fn cnv324_a_slide_can_be_left_out() {
        let (mut deck, canvas) = (Deck::new(), board());
        deck.leave_out(Id::new("b"), true);
        let out = |deck: &Deck| -> Vec<bool> {
            let slides = deck.slides(&canvas);
            slides.into_iter().map(|s| s.left_out).collect()
        };
        assert_eq!(out(&deck), [false, true, false, false]);
        deck.leave_out(Id::new("b"), false);
        assert_eq!(deck, Deck::new());
    }

    #[test]
    fn cnv324_changes_say_whether_something_is_different() {
        let (mut deck, canvas) = (Deck::new(), board());
        let a = Id::new("a");
        let mut make = |change| deck.apply(&canvas, change);
        assert_eq!(make(DeckChange::Moved(a.clone(), 0)), Ok(false));
        assert_eq!(make(DeckChange::Moved(a.clone(), 1)), Ok(true));
        assert_eq!(make(DeckChange::Notes(a.clone(), "Hi".into())), Ok(true));
        assert_eq!(make(DeckChange::LeftOut(a.clone(), false)), Ok(false));
        assert!(make(DeckChange::Notes(a, "x".repeat(TEXT + 1))).is_err());
    }

    #[test]
    fn cnv321_an_order_from_a_file_counts_each_frame_once() {
        let mut deck = Deck::new();
        let ids = ["c", "a", "c"].map(Id::new);
        deck.set_order(ids.into()).unwrap();
        assert_eq!(names(&deck, &board()), "cabd");
        assert!(deck.set_order(vec![Id::new("a"); FRAMES + 1]).is_err());
    }
}
