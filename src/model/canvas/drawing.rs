//! The canvas: its elements in their order, and its pictures.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashSet};
use std::fmt;
use std::rc::Rc;

use super::element::{CanvasColor, Element, Form};
use super::object::Object;
use super::records::Records;
use super::slides::Deck;
use crate::model::base::{Id, ModelError};

/// The most elements on one canvas.
pub(super) const ELEMENTS: usize = 20_000;
/// The most bytes of all pictures together.
pub const IMAGES: usize = 64_000_000;
/// The most pictures.
pub(super) const PICTURES: usize = 2_000;

/// A picture as the bytes of its file. The library decodes nothing: the host gives the view its
/// pixels. Files that others made hold pictures that nobody checked; one of the kind `image/svg+xml`
/// may point to other files or addresses, which the host must not follow.
#[derive(Clone, PartialEq, Eq)]
pub struct CanvasImage {
    /// The kind of the file, such as `image/png`.
    pub mime: String,
    /// The bytes of the file.
    pub bytes: Rc<[u8]>,
}

impl fmt::Debug for CanvasImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CanvasImage")
            .field("mime", &self.mime)
            .field("bytes", &self.bytes.len())
            .finish()
    }
}

/// Where elements go in the order of a canvas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    /// Above all others.
    Front,
    /// One step up.
    Forward,
    /// One step down.
    Backward,
    /// Below all others.
    Back,
}

/// What names of new elements hold, so that two people who draw at the same time never give the same one.
/// It says nothing about the drawing, so all are equal.
#[derive(Clone, Debug, Default)]
pub(super) struct Mark(Option<Rc<Given>>);

/// The names that a window has given. A name never comes twice, even if what had it is gone: someone else
/// may still be changing that.
#[derive(Debug)]
struct Given {
    mark: RefCell<String>,
    /// The number of the last one, and what it was when a gesture began.
    last: Cell<[u64; 2]>,
}

impl Mark {
    /// A name that nothing has: `start` with a number, of `count` things that have some.
    pub(super) fn name(&self, start: &str, count: usize, taken: impl Fn(&str) -> bool) -> Id {
        let Some(given) = &self.0 else {
            let mut number = count + 1;
            while taken(&format!("{start}-{number}")) {
                number += 1;
            }
            return Id::new(format!("{start}-{number}"));
        };
        loop {
            let [last, kept] = given.last.get();
            given.last.set([last + 1, kept]);
            let name = format!("{start}-{}-{}", given.mark.borrow(), last + 1);
            if !taken(&name) {
                return Id::new(name);
            }
        }
    }
}

impl PartialEq for Mark {
    fn eq(&self, _: &Mark) -> bool {
        true
    }
}

/// A free drawing. A copy costs little, because copies share their elements; that is how steps to
/// undo are kept.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Canvas {
    elements: Vec<Rc<Element>>,
    images: BTreeMap<Id, CanvasImage>,
    /// The color of the ground; without one it is that of the theme.
    pub ground: Option<CanvasColor>,
    /// The order and the notes of its frames as slides.
    pub deck: Deck,
    mark: Mark,
}

impl Canvas {
    /// An empty one.
    pub fn new() -> Canvas {
        Canvas::default()
    }

    /// The elements, the last one on top.
    pub fn elements(&self) -> impl DoubleEndedIterator<Item = &Element> + ExactSizeIterator {
        self.elements.iter().map(|element| &**element)
    }

    /// Whether there is no element.
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    /// The elements as they are shared, for a view that keeps drawings by element.
    #[allow(dead_code)]
    pub(crate) fn shared(&self) -> &[Rc<Element>] {
        &self.elements
    }

    /// Puts these elements in the place of all others. They are those of a canvas, so they are not looked
    /// at again.
    pub(super) fn set_shared(&mut self, elements: Vec<Rc<Element>>) {
        self.elements = elements;
    }

    /// The same elements as this one, many of which it shares: much faster than to compare them all.
    pub(crate) fn same(&self, other: &Canvas) -> bool {
        let mut pairs = self.elements.iter().zip(&other.elements);
        self.elements.len() == other.elements.len()
            && pairs.all(|(a, b)| Rc::ptr_eq(a, b) || a == b)
            && self.ground == other.ground
            && self.deck == other.deck
            && self.images.len() == other.images.len()
            && self.images.keys().eq(other.images.keys())
    }

    /// Lets new names hold this mark.
    pub(crate) fn set_mark(&mut self, mark: Option<String>) {
        let given = |mark| Given {
            mark: RefCell::new(mark),
            last: Cell::default(),
        };
        self.mark = Mark(mark.map(|mark| Rc::new(given(mark))));
        self.mark_lists();
    }

    /// Hands the mark on to the lists, which name their entries themselves.
    pub(crate) fn mark_lists(&mut self) {
        for shared in &mut self.elements {
            let marked = |list: &Records| match (&list.mark().0, &self.mark.0) {
                (Some(a), Some(b)) => Rc::ptr_eq(a, b),
                (a, b) => a.is_none() && b.is_none(),
            };
            if !matches!(&shared.form, Form::Object(o) if matches!(&**o, Object::Records(l) if !marked(l)))
            {
                continue;
            }
            if let Form::Object(object) = &mut Rc::make_mut(shared).form
                && let Object::Records(list) = &mut **object
            {
                list.set_mark(&self.mark);
            }
        }
    }

    /// What gives new names.
    pub(super) fn names(&self) -> &Mark {
        &self.mark
    }

    /// New names hold another mark from now on, also in the copies of this canvas.
    pub(crate) fn change_mark(&self, mark: String) {
        if let Some(given) = &self.mark.0 {
            given.mark.replace(mark);
        }
    }

    /// A gesture begins. Nobody else hears of the names in it before it ends.
    pub(crate) fn hold_names(&self) {
        if let Some(given) = &self.mark.0 {
            given.last.set([given.last.get()[0]; 2]);
        }
    }

    /// The gesture is done anew, with the same names.
    pub(crate) fn renew_names(&self) {
        if let Some(given) = &self.mark.0 {
            given.last.set([given.last.get()[1]; 2]);
        }
    }

    fn place_of(&self, id: &Id) -> Option<usize> {
        self.elements.iter().position(|element| element.id == *id)
    }

    /// The element with this identity.
    pub fn get(&self, id: &Id) -> Option<&Element> {
        self.elements().find(|element| element.id == *id)
    }

    /// An identity that no element, group or picture has: `start` with a number.
    pub fn free_id(&self, start: &str) -> Id {
        let taken: HashSet<&str> = self
            .elements()
            .flat_map(|e| e.groups.iter().chain([&e.id]))
            .chain(self.images.keys())
            .map(Id::as_str)
            .collect();
        let is = |name: &str| taken.contains(name);
        self.mark.name(start, self.elements.len(), is)
    }

    /// Puts an element on top of the others.
    ///
    /// # Errors
    ///
    /// An identity that another element has, numbers that are not finite, and more elements, points or
    /// text than the limits allow.
    pub fn add(&mut self, element: Element) -> Result<(), ModelError> {
        if self.elements.len() >= ELEMENTS {
            return Err(ModelError::LimitExceeded {
                limit: "canvas_elements",
            });
        }
        element.check()?;
        if self.get(&element.id).is_some() {
            return Err(ModelError::DuplicateId { id: element.id });
        }
        self.elements.push(Rc::new(element));
        Ok(())
    }

    /// Puts many elements on top of the others, all or none of them.
    ///
    /// # Errors
    ///
    /// As [`Canvas::add`].
    pub fn add_all(
        &mut self,
        elements: impl IntoIterator<Item = Element>,
    ) -> Result<(), ModelError> {
        let mut known: HashSet<Id> = self.elements().map(|e| e.id.clone()).collect();
        let mut all = self.elements.clone();
        for element in elements {
            if all.len() >= ELEMENTS {
                return Err(ModelError::LimitExceeded {
                    limit: "canvas_elements",
                });
            }
            element.check()?;
            if !known.insert(element.id.clone()) {
                return Err(ModelError::DuplicateId { id: element.id });
            }
            all.push(Rc::new(element));
        }
        self.elements = all;
        Ok(())
    }

    /// Puts a changed element in the place of the one with its identity.
    ///
    /// # Errors
    ///
    /// An unknown identity, or an element that [`Canvas::add`] would refuse.
    pub fn replace(&mut self, element: Element) -> Result<(), ModelError> {
        element.check()?;
        match self.place_of(&element.id) {
            Some(at) => {
                self.elements[at] = Rc::new(element);
                Ok(())
            }
            None => Err(ModelError::UnknownId { id: element.id }),
        }
    }

    /// Changes the elements with these identities. A change that would be refused leaves its element as
    /// it was.
    pub fn change(&mut self, ids: &[Id], mut f: impl FnMut(&mut Element)) {
        let ids: HashSet<&Id> = ids.iter().collect();
        for shared in &mut self.elements {
            if !ids.contains(&shared.id) {
                continue;
            }
            let mut element = (**shared).clone();
            f(&mut element);
            // The identity stays, whatever `f` did.
            element.id = shared.id.clone();
            if element != **shared && element.check().is_ok() {
                *shared = Rc::new(element);
            }
        }
    }

    /// Takes elements away. Arrows that held on to them stay where they are, and what was in a removed
    /// frame stays without it.
    pub fn remove(&mut self, ids: &[Id]) {
        let gone: HashSet<&Id> = ids.iter().collect();
        self.elements.retain(|element| !gone.contains(&element.id));
        for shared in &mut self.elements {
            let freed = shared.frame.as_ref().is_some_and(|id| gone.contains(id));
            let holds = |line: &super::Connector| {
                let mut ends = line.ends.iter().flatten();
                ends.any(|end| gone.contains(&end.to))
            };
            let loose = matches!(&shared.form, Form::Line(line) if holds(line));
            if !freed && !loose {
                continue;
            }
            let mut element = (**shared).clone();
            if freed {
                element.frame = None;
            }
            if let Form::Line(line) = &mut element.form {
                for end in &mut line.ends {
                    if end.as_ref().is_some_and(|end| gone.contains(&end.to)) {
                        *end = None;
                    }
                }
            }
            *shared = Rc::new(element);
        }
    }

    /// Changes the order. The elements keep their order among each other.
    pub fn reorder(&mut self, ids: &[Id], order: Order) {
        let chosen: HashSet<&Id> = ids.iter().collect();
        let is = |element: &Rc<Element>| chosen.contains(&element.id);
        let len = self.elements.len();
        match order {
            // A stable sort keeps the order on both sides.
            Order::Front => self.elements.sort_by_key(|e| is(e)),
            Order::Back => self.elements.sort_by_key(|e| !is(e)),
            Order::Forward => {
                for at in (0..len.saturating_sub(1)).rev() {
                    if is(&self.elements[at]) && !is(&self.elements[at + 1]) {
                        self.elements.swap(at, at + 1);
                    }
                }
            }
            Order::Backward => {
                for at in 1..len {
                    if is(&self.elements[at]) && !is(&self.elements[at - 1]) {
                        self.elements.swap(at, at - 1);
                    }
                }
            }
        }
    }

    /// A picture.
    pub fn image(&self, id: &Id) -> Option<&CanvasImage> {
        self.images.get(id)
    }

    /// The pictures with their identities.
    pub fn images(&self) -> impl Iterator<Item = (&Id, &CanvasImage)> {
        self.images.iter()
    }

    /// Keeps a picture, which elements of the form [`Form::Image`] then show.
    ///
    /// # Errors
    ///
    /// More than 2,000 pictures, or more than 64 million bytes together.
    pub fn add_image(&mut self, id: Id, image: CanvasImage) -> Result<(), ModelError> {
        let others = self.images.iter().filter(|(other, _)| **other != id);
        let used: usize = others.map(|(_, image)| image.bytes.len()).sum();
        let many = self.images.len() >= PICTURES && !self.images.contains_key(&id);
        if many || used.saturating_add(image.bytes.len()) > IMAGES {
            return Err(ModelError::LimitExceeded {
                limit: "canvas_images",
            });
        }
        self.images.insert(id, image);
        Ok(())
    }

    /// Forgets the pictures that no element shows.
    pub fn drop_unused_images(&mut self) {
        let used: HashSet<Id> = self
            .elements()
            .filter_map(|element| match &element.form {
                Form::Image(id) => Some(id.clone()),
                _ => None,
            })
            .collect();
        self.images.retain(|id, _| used.contains(id));
    }
}
