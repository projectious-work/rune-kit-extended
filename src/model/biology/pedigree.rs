//! A family with the persons who have a condition.

use std::collections::HashMap;

use super::{NotationError, name_of, readable};

/// The most persons and couples.
const PERSONS: usize = 500;
const UNIONS: usize = 500;

/// The sex of a person, which gives the shape of the symbol.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sex {
    /// A circle.
    Female,
    /// A square.
    Male,
    /// A diamond: unknown or not said.
    Unknown,
}

/// Whether a person has the condition.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Affection {
    /// An empty symbol.
    #[default]
    Unaffected,
    /// A symbol with a dot: the person can pass it on.
    Carrier,
    /// A filled symbol.
    Affected,
    /// A question mark.
    Unknown,
}

/// One person of a [`Pedigree`].
#[derive(Clone, Debug, PartialEq)]
pub struct Person {
    pub(super) id: String,
    name: String,
    sex: Sex,
    affection: Affection,
    deceased: bool,
    proband: bool,
    note: Option<String>,
}

impl Person {
    /// A person with an identity, which is also the name unless one is given.
    pub fn new(id: impl Into<String>, sex: Sex) -> Person {
        let id = id.into();
        Person {
            name: name_of(&id),
            id,
            sex,
            affection: Affection::Unaffected,
            deceased: false,
            proband: false,
            note: None,
        }
    }

    pub(super) fn with_sex(mut self, sex: Sex) -> Person {
        self.sex = sex;
        self
    }

    /// The name below the symbol.
    pub fn named(mut self, name: impl AsRef<str>) -> Person {
        self.name = name_of(name.as_ref());
        self
    }

    /// Whether the person has the condition.
    pub fn affection(mut self, affection: Affection) -> Person {
        self.affection = affection;
        self
    }

    /// Says that the person has died.
    pub fn deceased(mut self) -> Person {
        self.deceased = true;
        self
    }

    /// Says that the study of the family began with this person.
    pub fn proband(mut self) -> Person {
        self.proband = true;
        self
    }

    /// A second line below the name, such as the years of a life.
    pub fn note(mut self, note: impl AsRef<str>) -> Person {
        self.note = Some(name_of(note.as_ref())).filter(|n| !n.is_empty());
        self
    }

    /// The identity.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The sex.
    pub fn sex(&self) -> Sex {
        self.sex
    }

    /// Whether the person has the condition.
    pub fn condition(&self) -> Affection {
        self.affection
    }

    /// Whether the person has died.
    pub fn is_deceased(&self) -> bool {
        self.deceased
    }

    /// Whether the study began with this person.
    pub fn is_proband(&self) -> bool {
        self.proband
    }

    /// The second line.
    pub fn second_line(&self) -> Option<&str> {
        self.note.as_deref()
    }
}

/// Two persons and their children.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Union {
    partners: [String; 2],
    children: Vec<String>,
    related: bool,
}

impl Union {
    /// The couple of these two.
    pub fn new(one: impl Into<String>, other: impl Into<String>) -> Union {
        Union {
            partners: [one.into(), other.into()],
            children: Vec::new(),
            related: false,
        }
    }

    /// Their children, from the oldest to the youngest.
    pub fn children<T: Into<String>>(mut self, ids: impl IntoIterator<Item = T>) -> Union {
        self.children = ids.into_iter().map(Into::into).collect();
        self
    }

    /// Says that the two are related, although the pedigree does not show how. Common ancestors in the
    /// pedigree are found without it.
    pub fn related(mut self) -> Union {
        self.related = true;
        self
    }
}

/// Children who were born together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Twins {
    ids: Vec<String>,
    identical: bool,
}

impl Twins {
    /// These children of one couple are twins, or triplets and so on.
    pub fn new<T: Into<String>>(ids: impl IntoIterator<Item = T>, identical: bool) -> Twins {
        Twins {
            ids: ids.into_iter().map(Into::into).collect(),
            identical,
        }
    }
}

/// A couple by the numbers of its persons.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Couple {
    pub(super) partners: [usize; 2],
    pub(super) children: Vec<usize>,
    pub(super) related: bool,
}

/// A family in the signs of human genetics.
///
/// ```
/// use rune_kit_extended::model::biology::{Affection, Pedigree};
///
/// // Family, person, father, mother, sex (1 male, 2 female), condition (2 affected).
/// let family = Pedigree::parse("f 1 0 0 1 1\nf 2 0 0 2 2\nf 3 1 2 1 2\n")?;
/// assert_eq!(family.persons()[2].condition(), Affection::Affected);
/// assert_eq!(family.parents(2), Some([0, 1]));
/// # Ok::<(), rune_kit_extended::model::biology::NotationError>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Pedigree {
    persons: Vec<Person>,
    pub(super) couples: Vec<Couple>,
    /// The couple of the parents of each person.
    pub(super) origin: Vec<Option<usize>>,
    /// Twins by their numbers, and whether they are identical.
    twins: Vec<(Vec<usize>, bool)>,
}

impl Pedigree {
    /// A family of these persons. Each has at most one couple of parents, and nobody is their own ancestor.
    pub fn new(
        persons: Vec<Person>,
        unions: Vec<Union>,
        twins: Vec<Twins>,
    ) -> Result<Pedigree, NotationError> {
        if persons.is_empty() {
            return Err(NotationError::Empty);
        }
        if persons.len() > PERSONS {
            return Err(NotationError::LimitExceeded { limit: "persons" });
        }
        if unions.len() > UNIONS || twins.len() > PERSONS {
            return Err(NotationError::LimitExceeded { limit: "unions" });
        }
        let mut places = HashMap::new();
        for (index, person) in persons.iter().enumerate() {
            if places.insert(person.id.as_str(), index).is_some() {
                return Err(NotationError::Duplicate { index });
            }
        }
        let find = |id: &String, index: usize| {
            let found = places.get(id.as_str()).copied();
            found.ok_or(NotationError::Unknown { index })
        };
        let mut origin = vec![None; persons.len()];
        let mut couples = Vec::with_capacity(unions.len());
        for (index, union) in unions.iter().enumerate() {
            let [one, other] = &union.partners;
            let partners = [find(one, index)?, find(other, index)?];
            if partners[0] == partners[1] {
                return Err(NotationError::Duplicate { index });
            }
            let mut children = Vec::with_capacity(union.children.len());
            for id in &union.children {
                let child = find(id, index)?;
                if origin[child].replace(index).is_some() {
                    return Err(NotationError::Duplicate { index });
                }
                children.push(child);
            }
            couples.push(Couple {
                partners,
                children,
                related: union.related,
            });
        }
        let mut born = Vec::with_capacity(twins.len());
        let mut paired = vec![false; persons.len()];
        for (index, twin) in twins.iter().enumerate() {
            let mut ids = Vec::new();
            for id in &twin.ids {
                let person = find(id, index)?;
                if std::mem::replace(&mut paired[person], true) {
                    return Err(NotationError::Duplicate { index });
                }
                ids.push(person);
            }
            let parents = ids.first().and_then(|id| origin[*id]);
            let same = ids.iter().all(|id| origin[*id] == parents);
            if ids.len() < 2 || parents.is_none() || !same {
                return Err(NotationError::Unknown { index });
            }
            born.push((ids, twin.identical));
        }
        let mut family = Pedigree {
            persons,
            couples,
            origin,
            twins: born,
        };
        family.check_ancestors()?;
        for at in 0..family.couples.len() {
            let [one, other] = family.couples[at].partners;
            family.couples[at].related |= family.share_ancestors(one, other);
        }
        Ok(family)
    }

    /// Reads a family in the format PED of linkage programs: in each line family, person, father, mother,
    /// sex (1 male, 2 female) and condition (1 without, 2 with, 0 or -9 unknown); `0` is an unknown parent.
    /// Lines that start with `#` do not count. With several families, the name of the family stands before
    /// that of a person.
    pub fn parse(text: &str) -> Result<Pedigree, NotationError> {
        readable(text)?;
        let mut rows: Vec<(usize, [&str; 6], [usize; 2])> = Vec::new();
        for (number, line) in text.lines().enumerate() {
            if line.trim().is_empty() || line.trim_start().starts_with('#') {
                continue;
            }
            if rows.len() == PERSONS {
                return Err(NotationError::LimitExceeded { limit: "persons" });
            }
            let mut words = line.split_whitespace();
            let row = std::array::from_fn(|_| words.next().unwrap_or_default());
            if row[5].is_empty() {
                return Err(NotationError::Syntax {
                    line: number + 1,
                    column: line.chars().count() + 1,
                });
            }
            // The words are parts of the line, so their places tell the columns of the parents.
            let column = |word: &str| {
                let before = word.as_ptr() as usize - line.as_ptr() as usize;
                line[..before].chars().count() + 1
            };
            rows.push((number + 1, row, [column(row[2]), column(row[3])]));
        }
        let several = rows.windows(2).any(|w| w[0].1[0] != w[1].1[0]);
        let id = |family: &str, person: &str| {
            if several {
                format!("{family}:{person}")
            } else {
                person.to_owned()
            }
        };
        let mut persons = Vec::with_capacity(rows.len());
        let mut unions: Vec<Union> = Vec::new();
        let mut known: HashMap<[String; 2], usize> = HashMap::new();
        for (line, [family, person, father, mother, sex, condition], columns) in rows {
            let sex = match sex {
                "1" => Sex::Male,
                "2" => Sex::Female,
                _ => Sex::Unknown,
            };
            let affection = match condition {
                "1" => Affection::Unaffected,
                "2" => Affection::Affected,
                _ => Affection::Unknown,
            };
            let own = id(family, person);
            persons.push(Person::new(own.clone(), sex).affection(affection));
            match (father, mother) {
                ("0", "0") => {}
                // One parent alone has no place in the format.
                ("0", _) | (_, "0") => {
                    let column = columns[usize::from(father != "0")];
                    return Err(NotationError::Syntax { line, column });
                }
                _ => {
                    let couple = [id(family, father), id(family, mother)];
                    let at = *known.entry(couple).or_insert_with_key(|[f, m]| {
                        unions.push(Union::new(f, m));
                        unions.len() - 1
                    });
                    unions[at].children.push(own);
                }
            }
        }
        Pedigree::new(persons, unions, Vec::new())
    }

    /// The persons.
    pub fn persons(&self) -> &[Person] {
        &self.persons
    }

    /// The couples: the numbers of both partners, those of their children, and whether the two are related.
    pub fn couples(&self) -> impl ExactSizeIterator<Item = ([usize; 2], &[usize], bool)> + '_ {
        let couples = self.couples.iter();
        couples.map(|c| (c.partners, c.children.as_slice(), c.related))
    }

    /// Children who were born together, and whether they are identical.
    pub fn twins(&self) -> impl ExactSizeIterator<Item = (&[usize], bool)> + '_ {
        self.twins.iter().map(|(ids, same)| (ids.as_slice(), *same))
    }

    /// The numbers of the parents of a person.
    pub fn parents(&self, person: usize) -> Option<[usize; 2]> {
        let couple = (*self.origin.get(person)?)?;
        Some(self.couples[couple].partners)
    }

    /// The numbers of all ancestors of a person.
    pub fn ancestors(&self, person: usize) -> Vec<usize> {
        let mut seen = vec![false; self.persons.len()];
        let mut open = vec![person];
        let mut found = Vec::new();
        while let Some(at) = open.pop() {
            for parent in self.parents(at).into_iter().flatten() {
                if !std::mem::replace(&mut seen[parent], true) {
                    found.push(parent);
                    open.push(parent);
                }
            }
        }
        found
    }

    fn share_ancestors(&self, one: usize, other: usize) -> bool {
        let family = |of: usize| {
            let mut all = self.ancestors(of);
            all.push(of);
            all
        };
        let mut mine = vec![false; self.persons.len()];
        for at in family(one) {
            mine[at] = true;
        }
        family(other).into_iter().any(|at| mine[at])
    }

    /// Takes away persons whose parents are gone until nobody is left; who stays is their own ancestor.
    fn check_ancestors(&self) -> Result<(), NotationError> {
        let mut waits: Vec<usize> = self
            .origin
            .iter()
            .map(|o| 2 * usize::from(o.is_some()))
            .collect();
        let mut below: Vec<Vec<usize>> = vec![Vec::new(); self.persons.len()];
        for couple in &self.couples {
            for partner in couple.partners {
                below[partner].extend(&couple.children);
            }
        }
        let mut open: Vec<usize> = (0..waits.len()).filter(|at| waits[*at] == 0).collect();
        while let Some(at) = open.pop() {
            for &child in &below[at] {
                waits[child] -= 1;
                if waits[child] == 0 {
                    open.push(child);
                }
            }
        }
        match waits.iter().position(|w| *w > 0) {
            Some(index) => Err(NotationError::Cycle { index }),
            None => Ok(()),
        }
    }
}
