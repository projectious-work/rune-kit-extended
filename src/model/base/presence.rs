//! Where the others are in something that several people work on, and what they do there.

use std::collections::BTreeMap;
use std::ops::Range;

use super::{Id, ModelError, People, Person};

/// The most bytes of the names of a spot.
const NAMES: usize = 1_000;

/// Where someone is in a component: at a row, a card, a task, a field or a block of text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spot {
    /// What they are at, as the component names it.
    pub item: Id,
    /// The part of it, such as the column of a cell.
    pub part: Option<Id>,
    /// Where they began to select in its text, and where their caret is, in bytes.
    pub text: Option<[usize; 2]>,
    /// Whether they change it right now.
    pub writing: bool,
}

impl Spot {
    /// At an item.
    pub fn at(item: Id) -> Spot {
        Spot {
            item,
            part: None,
            text: None,
            writing: false,
        }
    }

    /// In this part of it.
    #[must_use]
    pub fn in_part(mut self, part: Id) -> Spot {
        self.part = Some(part);
        self
    }

    /// With a selection in its text, from where it began to the caret.
    #[must_use]
    pub fn in_text(mut self, anchor: usize, caret: usize) -> Spot {
        self.text = Some([anchor, caret]);
        self
    }

    /// Changing it, or only looking at it.
    #[must_use]
    pub fn writing(mut self, writing: bool) -> Spot {
        self.writing = writing;
        self
    }

    /// The selected bytes of the text, in order. Empty where there is only a caret.
    pub fn selection(&self) -> Option<Range<usize>> {
        let [a, b] = self.text?;
        Some(a.min(b)..a.max(b))
    }
}

/// The people at one component and where each of them is. The host fills it with what its network
/// says; the component shows it.
///
/// ```
/// # use rune_kit_extended::model::base::{Id, People, Person, Presence, Spot};
/// let ann = Person::new(Id::new("u1"), "Ann");
/// // A name that someone chose serves as well as the one of an account.
/// let guest = Person::new(Id::new("u2"), "Blue Heron");
/// let people = People::new(Id::new("u1"), vec![ann, guest])?;
/// let mut presence = Presence::new(people);
/// // The network says where the other one is.
/// presence.set(&Id::new("u2"), Some(Spot::at(Id::new("row 7")).writing(true)))?;
/// assert_eq!(presence.at(&Id::new("row 7")).count(), 1);
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Presence {
    people: People,
    spots: BTreeMap<Id, Spot>,
    /// Who is at each item, by their place among the people.
    items: BTreeMap<Id, Vec<usize>>,
    hidden: bool,
    told: Option<Spot>,
}

impl Presence {
    /// The people, of whom nobody is anywhere yet.
    pub fn new(people: People) -> Presence {
        Presence {
            people,
            ..Presence::default()
        }
    }

    /// The people.
    pub fn people(&self) -> &People {
        &self.people
    }

    /// Someone came or left. The others stay where they are.
    pub fn set_people(&mut self, people: People) {
        self.people = people;
        self.spots.retain(|id, _| self.people.get(id).is_some());
        self.list();
    }

    /// Someone is somewhere else now; `None` for nowhere. `false` for the user, whose place the
    /// component knows itself, and for someone who is not among the people: such a message may come
    /// late.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] for a spot whose names are too long.
    pub fn set(&mut self, person: &Id, spot: Option<Spot>) -> Result<bool, ModelError> {
        if let Some(spot) = &spot {
            let part = spot.part.as_ref().map_or(0, |part| part.as_str().len());
            if spot.item.as_str().len() + part > NAMES {
                return Err(ModelError::LimitExceeded { limit: "spot" });
            }
        }
        if self.people.me() == Some(person) || self.people.get(person).is_none() {
            return Ok(false);
        }
        match spot {
            Some(spot) => self.spots.insert(person.clone(), spot),
            None => self.spots.remove(person),
        };
        self.list();
        Ok(true)
    }

    fn list(&mut self) {
        self.items.clear();
        for (at, person) in self.people.all().iter().enumerate() {
            if let Some(spot) = self.spots.get(person.id()) {
                self.items.entry(spot.item.clone()).or_default().push(at);
            }
        }
    }

    /// Where someone is, also while the others are hidden.
    pub fn spot(&self, person: &Id) -> Option<&Spot> {
        self.spots.get(person)
    }

    /// Whether nobody shows anywhere: they are nowhere, or hidden.
    pub fn is_empty(&self) -> bool {
        self.hidden || self.spots.is_empty()
    }

    /// The others at an item, in the order of the people. Nobody while they are hidden.
    pub fn at(&self, item: &Id) -> impl Iterator<Item = (&Person, &Spot)> {
        let there = (!self.hidden).then(|| self.items.get(item)).flatten();
        let people = there.into_iter().flatten();
        people.filter_map(|at| {
            let person = self.people.all().get(*at)?;
            Some((person, self.spots.get(person.id())?))
        })
    }

    /// The others in a part of an item.
    pub fn at_part<'a>(
        &'a self,
        item: &Id,
        part: &'a Id,
    ) -> impl Iterator<Item = (&'a Person, &'a Spot)> {
        self.at(item)
            .filter(move |(_, spot)| spot.part.as_ref() == Some(part))
    }

    /// Whether the user has hidden where the others are.
    pub fn is_hidden(&self) -> bool {
        self.hidden
    }

    /// Hides or shows where the others are. Who is there stays known.
    pub fn set_hidden(&mut self, hidden: bool) {
        self.hidden = hidden;
    }

    /// Whether the user is somewhere else than at the last call. The host then tells the others. It
    /// asks a few times in a second, so that quick moves do not become as many messages.
    ///
    /// ```
    /// # use rune_kit_extended::model::base::{Id, Presence, Spot};
    /// let mut presence = Presence::default();
    /// // In an application the spot comes from the component, such as from `BoardState::spot`.
    /// let spot = Some(Spot::at(Id::new("card 3")));
    /// assert!(presence.moved(spot.clone()));
    /// assert!(!presence.moved(spot));
    /// ```
    pub fn moved(&mut self, spot: Option<Spot>) -> bool {
        let moved = self.told != spot;
        self.told = spot;
        moved
    }

    /// The texts of an item changed: moves the carets in it along until their owners tell the new
    /// place. `follow` says where a byte of the old text is in the new one.
    #[cfg(feature = "editors")]
    pub(crate) fn follow(&mut self, item: &Id, part: Option<&Id>, follow: impl Fn(usize) -> usize) {
        for spot in self.spots.values_mut() {
            if spot.item == *item && spot.part.as_ref() == part {
                spot.text = spot.text.map(|ends| ends.map(&follow));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(text: &str) -> Id {
        Id::new(text)
    }

    fn three() -> Presence {
        let all = ["ann", "ben", "eve"].map(|name| Person::new(id(name), name));
        Presence::new(People::new(id("ann"), all.to_vec()).unwrap())
    }

    fn names<'a>(who: impl Iterator<Item = (&'a Person, &'a Spot)>) -> Vec<&'a str> {
        who.map(|(person, _)| person.name()).collect()
    }

    #[test]
    fn coe001_the_others_are_where_the_host_says() {
        let mut presence = three();
        let cell = Spot::at(id("r1")).in_part(id("price"));
        assert_eq!(presence.set(&id("eve"), Some(cell.clone())), Ok(true));
        assert_eq!(presence.set(&id("ben"), Some(Spot::at(id("r1")))), Ok(true));
        assert_eq!(names(presence.at(&id("r1"))), ["ben", "eve"]);
        assert_eq!(names(presence.at_part(&id("r1"), &id("price"))), ["eve"]);
        assert_eq!(names(presence.at(&id("r2"))), [""; 0]);
        // One place for each: a new one ends the old one.
        presence.set(&id("eve"), Some(Spot::at(id("r2")))).unwrap();
        assert_eq!(names(presence.at(&id("r1"))), ["ben"]);
        presence.set(&id("ben"), None).unwrap();
        assert_eq!(presence.spot(&id("ben")), None);
    }

    #[test]
    fn coe002_strangers_the_user_and_long_names_are_not_taken() {
        let mut presence = three();
        for who in ["ann", "nobody"] {
            assert_eq!(presence.set(&id(who), Some(Spot::at(id("r1")))), Ok(false));
        }
        let long = Spot::at(id(&"a".repeat(NAMES + 1)));
        assert!(presence.set(&id("ben"), Some(long)).is_err());
        assert_eq!(presence.at(&id("r1")).count(), 0);
    }

    #[test]
    fn coe003_who_leaves_is_nowhere_and_the_others_can_be_hidden() {
        let mut presence = three();
        for who in ["ben", "eve"] {
            presence.set(&id(who), Some(Spot::at(id("r1")))).unwrap();
        }
        let left = ["ann", "eve"].map(|name| Person::new(id(name), name));
        presence.set_people(People::new(id("ann"), left.to_vec()).unwrap());
        assert_eq!(names(presence.at(&id("r1"))), ["eve"]);
        presence.set_hidden(true);
        assert_eq!(presence.at(&id("r1")).count(), 0);
        assert!(presence.spot(&id("eve")).is_some());
        presence.set_hidden(false);
        assert_eq!(names(presence.at(&id("r1"))), ["eve"]);
    }

    #[test]
    fn coe004_a_move_is_told_once() {
        let mut presence = three();
        let spot = Spot::at(id("r1")).in_text(5, 2);
        assert_eq!(spot.selection(), Some(2..5));
        assert!(!presence.moved(None));
        assert!(presence.moved(Some(spot.clone())));
        assert!(!presence.moved(Some(spot.clone())));
        assert!(presence.moved(Some(spot.writing(true))));
        assert!(presence.moved(None));
    }
}
