//! Diagrams of sets (`geometry-figures`): one to four outlines that cover each other, and what
//! stands in each region. Places are in points, the y axis points down.

mod draw;
mod outline;
mod regions;
#[cfg(test)]
mod tests;
mod text;

use crate::model::base::{Id, ModelError};

pub(crate) use outline::Outline;
pub(crate) use regions::Region;

/// The most sets of a diagram.
pub const MOST_SETS: usize = 4;
/// The most entries that one region lists.
pub const MOST_SET_ENTRIES: usize = 20;

/// The radius of a circle, or of the larger one where areas are in proportion.
const RADIUS: f64 = 96.0;
/// The room between outlines that do not touch.
const APART: f64 = 20.0;

/// One set: an identity and a name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetItem {
    id: Id,
    name: String,
}

impl SetItem {
    /// A set.
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> SetItem {
        SetItem {
            id: Id::new(id),
            name: name.into(),
        }
    }

    /// Its identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// Its name.
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// What stands in the region that belongs to some sets and to no other.
#[derive(Clone, Debug, PartialEq)]
pub struct SetRegion {
    sets: Vec<Id>,
    entries: Vec<String>,
    value: Option<f64>,
    marked: bool,
}

impl SetRegion {
    /// The region inside all of these sets and outside of all others. No set stands for what is in
    /// none of them.
    pub fn new(sets: &[&str]) -> SetRegion {
        SetRegion {
            sets: sets.iter().copied().map(Id::new).collect(),
            entries: Vec::new(),
            value: None,
            marked: false,
        }
    }

    /// Lists what is in it, one entry in each line.
    #[must_use]
    pub fn entries(mut self, entries: &[&str]) -> SetRegion {
        self.entries = entries.iter().map(|&e| e.to_owned()).collect();
        self
    }

    /// How much is in it.
    #[must_use]
    pub fn value(mut self, value: f64) -> SetRegion {
        self.value = Some(value);
        self
    }

    /// Emphasizes it, such as the result of a union or a difference.
    #[must_use]
    pub fn marked(mut self) -> SetRegion {
        self.marked = true;
        self
    }

    /// The entries that it lists.
    pub fn shown_entries(&self) -> &[String] {
        &self.entries
    }

    /// How much is in it.
    pub fn amount(&self) -> Option<f64> {
        self.value
    }

    /// Whether it is emphasized.
    pub fn is_marked(&self) -> bool {
        self.marked
    }
}

/// Sets and their regions, with the places of all outlines.
#[derive(Clone, Debug, PartialEq)]
pub struct Sets {
    items: Vec<SetItem>,
    /// The content of the region of each combination of sets; bit n stands for set n.
    content: Vec<Option<SetRegion>>,
    outlines: Vec<Outline>,
    regions: Vec<Option<Region>>,
    around: Option<String>,
}

impl Sets {
    /// Two circles, three circles or four ellipses in which every combination has a region.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] for no set, more than [`MOST_SETS`] or more than
    /// [`MOST_SET_ENTRIES`] entries of one region, [`ModelError::DuplicateId`] for a set or a
    /// region that is there twice, [`ModelError::UnknownId`] for a set that is not there, and
    /// [`ModelError::NonFinite`] for a value that is no number.
    pub fn new(items: Vec<SetItem>, regions: Vec<SetRegion>) -> Result<Sets, ModelError> {
        if items.is_empty() || items.len() > MOST_SETS {
            return Err(ModelError::LimitExceeded { limit: "sets" });
        }
        for (at, item) in items.iter().enumerate() {
            if items.iter().take(at).any(|other| other.id == item.id) {
                let id = item.id.clone();
                return Err(ModelError::DuplicateId { id });
            }
        }
        let mut content: Vec<Option<SetRegion>> = vec![None; 1 << items.len()];
        for (index, region) in regions.into_iter().enumerate() {
            if region.entries.len() > MOST_SET_ENTRIES {
                return Err(ModelError::LimitExceeded {
                    limit: "set_entries",
                });
            }
            if region.value.is_some_and(|v| !v.is_finite()) {
                return Err(ModelError::NonFinite { index });
            }
            let mut mask = 0;
            for id in &region.sets {
                let at = items.iter().position(|item| &item.id == id);
                let bit = 1 << at.ok_or_else(|| ModelError::UnknownId { id: id.clone() })?;
                if mask & bit != 0 {
                    return Err(ModelError::DuplicateId { id: id.clone() });
                }
                mask |= bit;
            }
            if content[mask].is_some() {
                let id = Id::new(names(&region.sets));
                return Err(ModelError::DuplicateId { id });
            }
            content[mask] = Some(region);
        }
        let outlines = outline::usual(items.len(), RADIUS);
        Ok(Sets::placed(items, content, outlines))
    }

    /// Two circles whose areas, and the area that they share, are in proportion to the values. One
    /// circle stands inside the other or beside it where the values say so.
    ///
    /// # Errors
    ///
    /// As [`Sets::new`], and [`ModelError::InvalidDomain`] unless there are two sets, a region
    /// without a value stands for 0, no value is negative, each set has something in it, and no
    /// region that has a content would be too small to be seen.
    pub fn in_proportion(items: Vec<SetItem>, regions: Vec<SetRegion>) -> Result<Sets, ModelError> {
        let sets = Sets::new(items, regions)?;
        let value = |mask: usize| {
            let region = sets.content.get(mask).and_then(Option::as_ref);
            region.and_then(|r| r.value).unwrap_or(0.0)
        };
        let values = [value(1), value(2), value(3)];
        let outlines = (sets.items.len() == 2)
            .then(|| outline::in_proportion(values, RADIUS, APART))
            .flatten()
            .ok_or(ModelError::InvalidDomain)?;
        let sets = Sets::placed(sets.items, sets.content, outlines);
        // What has no place would be missing without a word.
        let lost = |mask: usize| {
            let content = sets.content(mask);
            let full =
                content.is_some_and(|r| r.value.unwrap_or(0.0) > 0.0 || !r.entries.is_empty());
            full && !sets.places().any(|(place, _)| place == mask)
        };
        if (1..=3).any(lost) {
            return Err(ModelError::InvalidDomain);
        }
        Ok(sets)
    }

    fn placed(
        items: Vec<SetItem>,
        content: Vec<Option<SetRegion>>,
        outlines: Vec<Outline>,
    ) -> Sets {
        let regions = regions::find(&outlines);
        Sets {
            items,
            content,
            outlines,
            regions,
            around: None,
        }
    }

    /// Draws a frame around all sets with the name of what they are taken from.
    #[must_use]
    pub fn around(mut self, name: impl Into<String>) -> Sets {
        self.around = Some(name.into());
        self
    }

    /// The sets, in the order of the host.
    pub fn items(&self) -> &[SetItem] {
        &self.items
    }

    /// What stands in the region inside all of `sets` and outside of the others.
    pub fn region(&self, sets: &[&str]) -> Option<&SetRegion> {
        let mut mask = 0;
        for id in sets {
            mask |= 1 << self.items.iter().position(|item| item.id.as_str() == *id)?;
        }
        self.content(mask)
    }

    pub(crate) fn content(&self, mask: usize) -> Option<&SetRegion> {
        self.content.get(mask)?.as_ref()
    }

    /// The identity of an entry in the drawing: its text, and a number behind it from the second one on
    /// with the same text. So it stays the same one where it goes to another region.
    fn entry_id(&self, mask: usize, n: usize) -> Option<Id> {
        let words = self.content(mask)?.entries.get(n)?;
        let before = self
            .all_entries()
            .take_while(|(m, at, _)| (*m, *at) != (mask, n));
        let same = before.filter(|(.., other)| *other == words).count();
        Some(Id::new(match same {
            0 => format!("entry/{words}"),
            // No text holds the end of a line before a number by chance.
            _ => format!("entry/{words}\n{}", same + 1),
        }))
    }

    /// Every entry with its region and its number there.
    fn all_entries(&self) -> impl Iterator<Item = (usize, usize, &String)> {
        let regions = self.content.iter().enumerate();
        let regions = regions.filter_map(|(mask, region)| Some((mask, region.as_ref()?)));
        regions.flat_map(|(mask, region)| {
            let entries = region.entries.iter().enumerate();
            entries.map(move |(n, words)| (mask, n, words))
        })
    }

    pub(crate) fn outlines(&self) -> &[Outline] {
        &self.outlines
    }

    /// The regions that have an area, with their combination of sets.
    pub(crate) fn places(&self) -> impl Iterator<Item = (usize, &Region)> {
        let regions = self.regions.iter().enumerate();
        regions.filter_map(|(mask, region)| Some((mask, region.as_ref()?)))
    }

    pub(crate) fn frame_name(&self) -> Option<&str> {
        self.around.as_deref()
    }

    /// Left, top, right and bottom of all outlines.
    pub(crate) fn bounds(&self) -> [f64; 4] {
        outline::bounds(&self.outlines)
    }

    /// Where the name of a set stands: a place on its outline and the direction away from it.
    /// `None` if the set lies inside another one; its name then stands inside.
    pub(crate) fn name_place(&self, at: usize) -> Option<([f64; 2], [f64; 2])> {
        outline::name_place(&self.outlines, at)
    }
}

/// The identities of a region in one text.
fn names(sets: &[Id]) -> String {
    let names: Vec<&str> = sets.iter().map(Id::as_str).collect();
    names.join("+")
}
