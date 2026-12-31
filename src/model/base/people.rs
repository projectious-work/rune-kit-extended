//! Who works on the same thing together. The host knows the people, by the names with which they are
//! signed in or by others that they chose, and their network; this only holds what it says.

use super::unseen::revealed_name;
use super::{Id, ModelError};

/// The most people at one thing.
pub const PEOPLE: usize = 500;
/// The most bytes of a name.
const NAME: usize = 200;

/// Someone who works on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    id: Id,
    name: String,
    /// The bytes of the name that the host gave.
    bytes: usize,
    tint: usize,
}

impl Person {
    /// Someone with the name that others see. Their color comes from their identity, so that it is the
    /// same for everyone.
    pub fn new(id: Id, name: impl Into<String>) -> Person {
        let bytes = id.as_str().bytes();
        let tint = bytes.fold(0_usize, |sum, byte| (sum * 31 + usize::from(byte)) % 8_191);
        let name = name.into();
        Person {
            tint,
            bytes: name.len(),
            name: revealed_name(&name).into_owned(),
            id,
        }
    }

    /// With this color instead: a number, of which a view takes the rest by the count of its colors.
    #[must_use]
    pub fn tinted(mut self, tint: usize) -> Person {
        self.tint = tint;
        self
    }

    /// The identity that the host gives them.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// Their name. What cannot be seen in it, and could make it look like that of someone else, stands there
    /// as a code.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The number of their color, for one of `count` colors.
    pub fn tint(&self, count: usize) -> usize {
        self.tint % count.max(1)
    }
}

/// The people at one thing, and which of them is the user.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct People {
    me: Option<Id>,
    all: Vec<Person>,
}

impl People {
    /// The people, with the user among them.
    ///
    /// # Errors
    ///
    /// More than [`PEOPLE`], a name that is too long, or the same identity twice.
    pub fn new(me: Id, all: Vec<Person>) -> Result<People, ModelError> {
        let long = all.iter().any(|person| person.bytes > NAME);
        if all.len() > PEOPLE || long {
            return Err(ModelError::LimitExceeded { limit: "people" });
        }
        let mut ids: Vec<&Id> = all.iter().map(|person| &person.id).collect();
        ids.sort();
        if let Some(twice) = ids.windows(2).find(|pair| pair[0] == pair[1]) {
            return Err(ModelError::DuplicateId {
                id: twice[0].clone(),
            });
        }
        Ok(People { me: Some(me), all })
    }

    /// The identity of the user. `None` for someone who works alone.
    pub fn me(&self) -> Option<&Id> {
        self.me.as_ref()
    }

    /// All of them, the user too, in the order of the host.
    pub fn all(&self) -> &[Person] {
        &self.all
    }

    /// The others.
    pub fn others(&self) -> impl Iterator<Item = &Person> {
        self.all.iter().filter(|p| Some(&p.id) != self.me.as_ref())
    }

    /// One of them.
    pub fn get(&self, id: &Id) -> Option<&Person> {
        self.all.iter().find(|person| &person.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn people_are_known_once_and_within_limits() {
        let [ann, ben] = ["ann", "ben"].map(|id| Person::new(Id::new(id), id));
        let people = People::new(ann.id.clone(), vec![ann.clone(), ben.clone()]).unwrap();
        assert_eq!(people.others().collect::<Vec<_>>(), [&ben]);
        assert_eq!(people.get(&ann.id), Some(&ann));
        assert!(People::new(ann.id.clone(), vec![ann.clone(), ann.clone()]).is_err());
        let many = (0..=PEOPLE).map(|at| Person::new(Id::new(at.to_string()), ""));
        assert!(People::new(ann.id.clone(), many.collect()).is_err());
        let long = Person::new(Id::new("long"), "a".repeat(NAME + 1));
        assert!(People::new(ann.id, vec![long]).is_err());
    }
}
