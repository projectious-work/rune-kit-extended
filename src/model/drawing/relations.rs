//! Entities, their attributes and the relations between them (`relations-and-chains`), as Chen draws them
//! and as tables with crow's feet.

mod chen;
mod feet;
mod paint;
#[cfg(test)]
mod tests;
mod text;
mod ways;

use std::collections::BTreeMap;

use super::sketch::{Picture, Sketch, Type};
use crate::model::base::{Id, ModelError};
use crate::model::graph::Direction;

/// The most entities of a diagram.
pub const MOST_ENTITIES: usize = 200;
/// The most relations of a diagram.
pub const MOST_RELATIONS: usize = 400;
/// The most attributes of one entity or relation.
pub const MOST_ATTRIBUTES: usize = 40;
/// The most ends of one relation.
pub const MOST_RELATION_ENDS: usize = 6;

/// How entities and relations are drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum EntityNotation {
    /// Entities as rectangles, relations as diamonds and attributes as ellipses. For a first idea of what
    /// belongs together.
    Chen,
    /// Entities as tables, relations as lines whose ends show how many there are. For the tables of
    /// a database.
    #[default]
    CrowsFoot,
}

/// How many of the things at one end of a relation belong to one combination of the things at the
/// other ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Cardinality {
    /// Exactly one.
    One,
    /// None or one.
    ZeroOrOne,
    /// One or more.
    OneOrMore,
    /// Any number.
    ZeroOrMore,
}

impl Cardinality {
    /// Whether there can be more than one.
    pub fn many(self) -> bool {
        matches!(self, Cardinality::OneOrMore | Cardinality::ZeroOrMore)
    }

    /// Whether there can be none.
    pub fn none(self) -> bool {
        matches!(self, Cardinality::ZeroOrOne | Cardinality::ZeroOrMore)
    }

    /// The same in English words, as they are read out.
    fn words(self) -> &'static str {
        match self {
            Cardinality::One => "exactly one",
            Cardinality::ZeroOrOne => "none or one",
            Cardinality::OneOrMore => "one or more",
            Cardinality::ZeroOrMore => "any number",
        }
    }

    /// The least and the greatest number in the usual short form, such as "0..1" and "1..*".
    pub fn range(self) -> &'static str {
        match self {
            Cardinality::One => "1",
            Cardinality::ZeroOrOne => "0..1",
            Cardinality::OneOrMore => "1..*",
            Cardinality::ZeroOrMore => "0..*",
        }
    }
}

/// One property of an entity or a relation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attribute {
    name: String,
    kind: Option<String>,
    key: bool,
    foreign: bool,
    many: bool,
    derived: bool,
}

impl Attribute {
    /// A property with this name.
    pub fn new(name: impl Into<String>) -> Attribute {
        Attribute {
            name: name.into(),
            kind: None,
            key: false,
            foreign: false,
            many: false,
            derived: false,
        }
    }

    /// The type of its values, such as "date". Only tables show it.
    #[must_use]
    pub fn of(mut self, kind: impl Into<String>) -> Attribute {
        self.kind = Some(kind.into());
        self
    }

    /// Marks it as a part of the key that tells the things apart.
    #[must_use]
    pub fn key(mut self) -> Attribute {
        self.key = true;
        self
    }

    /// Marks it as the key of another entity.
    #[must_use]
    pub fn foreign(mut self) -> Attribute {
        self.foreign = true;
        self
    }

    /// Marks that one thing can have several values, such as phone numbers.
    #[must_use]
    pub fn many(mut self) -> Attribute {
        self.many = true;
        self
    }

    /// Marks that it is calculated from others, such as an age.
    #[must_use]
    pub fn derived(mut self) -> Attribute {
        self.derived = true;
        self
    }

    /// Its name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The type of its values.
    pub fn kind(&self) -> Option<&str> {
        self.kind.as_deref()
    }

    /// Whether it is a part of the key.
    pub fn is_key(&self) -> bool {
        self.key
    }

    /// Whether it is the key of another entity.
    pub fn is_foreign(&self) -> bool {
        self.foreign
    }

    /// Whether one thing can have several values.
    pub fn is_many(&self) -> bool {
        self.many
    }

    /// Whether it is calculated.
    pub fn is_derived(&self) -> bool {
        self.derived
    }
}

/// A kind of thing, such as "Customer".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entity {
    id: Id,
    name: String,
    attributes: Vec<Attribute>,
    weak: bool,
}

impl Entity {
    /// A kind of thing without attributes.
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Entity {
        Entity {
            id: Id::new(id),
            name: name.into(),
            attributes: Vec::new(),
            weak: false,
        }
    }

    /// Adds an attribute after those that are there.
    #[must_use]
    pub fn with(mut self, attribute: Attribute) -> Entity {
        self.attributes.push(attribute);
        self
    }

    /// Marks that it is told apart only together with another entity, such as the rooms of a building.
    #[must_use]
    pub fn weak(mut self) -> Entity {
        self.weak = true;
        self
    }

    /// Its identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// Its name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Its attributes.
    pub fn attributes(&self) -> &[Attribute] {
        &self.attributes
    }

    /// Whether it is told apart only together with another entity.
    pub fn is_weak(&self) -> bool {
        self.weak
    }
}

/// One end of a [`Relation`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelationEnd {
    entity: Id,
    count: Cardinality,
    role: Option<String>,
}

impl RelationEnd {
    /// The entity.
    pub fn entity(&self) -> &Id {
        &self.entity
    }

    /// How many of its things take part.
    pub fn count(&self) -> Cardinality {
        self.count
    }

    /// What it is in this relation, such as "manager".
    pub fn role(&self) -> Option<&str> {
        self.role.as_deref()
    }
}

/// What entities have to do with each other, such as "places".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Relation {
    id: Id,
    name: String,
    ends: Vec<RelationEnd>,
    attributes: Vec<Attribute>,
    identifying: bool,
}

impl Relation {
    /// A relation that has no ends yet; it needs at least two.
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Relation {
        Relation {
            id: Id::new(id),
            name: name.into(),
            ends: Vec::new(),
            attributes: Vec::new(),
            identifying: false,
        }
    }

    /// Adds an end: `count` things of `entity` belong to one combination of the others. For "a customer
    /// places any number of orders" these are `One` customer and `ZeroOrMore` orders.
    #[must_use]
    pub fn end(mut self, entity: impl Into<String>, count: Cardinality) -> Relation {
        self.ends.push(RelationEnd {
            entity: Id::new(entity),
            count,
            role: None,
        });
        self
    }

    /// Names what the entity of the last end is in this relation. It tells the two ends apart when an
    /// entity is related to itself.
    #[must_use]
    pub fn role(mut self, role: impl Into<String>) -> Relation {
        if let Some(end) = self.ends.last_mut() {
            end.role = Some(role.into());
        }
        self
    }

    /// Adds an attribute after those that are there.
    #[must_use]
    pub fn with(mut self, attribute: Attribute) -> Relation {
        self.attributes.push(attribute);
        self
    }

    /// Marks that it gives a weak entity a part of its key.
    #[must_use]
    pub fn identifying(mut self) -> Relation {
        self.identifying = true;
        self
    }

    /// Its identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// Its name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Its ends.
    pub fn ends(&self) -> &[RelationEnd] {
        &self.ends
    }

    /// Its attributes.
    pub fn attributes(&self) -> &[Attribute] {
        &self.attributes
    }

    /// Whether it gives a weak entity a part of its key.
    pub fn is_identifying(&self) -> bool {
        self.identifying
    }

    /// Whether every thing at this end takes part: with two ends, whether each has at least one at
    /// the other one. Not known for more ends.
    fn total(&self, end: usize) -> bool {
        self.ends.len() == 2 && !self.ends[1 - end].count.none()
    }
}

/// Entities and relations, checked, with the way to draw them.
///
/// ```
/// use rune_kit_extended::model::drawing::{
///     Attribute, Cardinality, Entity, EntityDiagram, EntityNotation, Relation,
/// };
///
/// let diagram = EntityDiagram::new(
///     vec![
///         Entity::new("customer", "Customer").with(Attribute::new("number").key()),
///         Entity::new("order", "Order").with(Attribute::new("number").key()),
///     ],
///     vec![
///         Relation::new("places", "places")
///             .end("customer", Cardinality::One)
///             .end("order", Cardinality::ZeroOrMore),
///     ],
/// )?
/// .notation(EntityNotation::Chen);
/// assert_eq!(diagram.relations()[0].ends()[1].count().range(), "0..*");
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EntityDiagram {
    entities: Vec<Entity>,
    relations: Vec<Relation>,
    /// The positions of the entities at the ends of each relation.
    ends: Vec<Vec<usize>>,
    notation: EntityNotation,
    direction: Direction,
}

impl EntityDiagram {
    /// Checks entities and relations. Without more, tables with crow's feet stand beside each other.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] above [`MOST_ENTITIES`], [`MOST_RELATIONS`], [`MOST_ATTRIBUTES`] or
    /// [`MOST_RELATION_ENDS`], [`ModelError::DuplicateId`] for an identity that occurs twice among all
    /// entities and relations, [`ModelError::UnknownId`] for an end at an entity that is not there, and
    /// [`ModelError::InvalidDomain`] for a relation with fewer than two ends.
    pub fn new(entities: Vec<Entity>, relations: Vec<Relation>) -> Result<Self, ModelError> {
        limit(entities.len(), MOST_ENTITIES, "entities")?;
        limit(relations.len(), MOST_RELATIONS, "relations")?;
        let mut known = BTreeMap::new();
        let ids = entities.iter().map(|entity| &entity.id);
        for (at, id) in ids.chain(relations.iter().map(|r| &r.id)).enumerate() {
            if known.insert(id.clone(), at).is_some() {
                return Err(ModelError::DuplicateId { id: id.clone() });
            }
        }
        let attributes = entities.iter().map(|entity| entity.attributes.len());
        for count in attributes.chain(relations.iter().map(|r| r.attributes.len())) {
            limit(count, MOST_ATTRIBUTES, "attributes")?;
        }
        let mut ends = Vec::with_capacity(relations.len());
        for relation in &relations {
            limit(relation.ends.len(), MOST_RELATION_ENDS, "relation_ends")?;
            if relation.ends.len() < 2 {
                return Err(ModelError::InvalidDomain);
            }
            let places = relation.ends.iter().map(|end| {
                let at = known.get(&end.entity).copied();
                let at = at.filter(|&at| at < entities.len());
                at.ok_or_else(|| ModelError::UnknownId {
                    id: end.entity.clone(),
                })
            });
            ends.push(places.collect::<Result<Vec<_>, _>>()?);
        }
        Ok(EntityDiagram {
            entities,
            relations,
            ends,
            notation: EntityNotation::default(),
            direction: Direction::default(),
        })
    }

    /// How it is drawn.
    #[must_use]
    pub fn notation(mut self, notation: EntityNotation) -> EntityDiagram {
        self.notation = notation;
        self
    }

    /// Whether related entities stand beside or below each other.
    #[must_use]
    pub fn direction(mut self, direction: Direction) -> EntityDiagram {
        self.direction = direction;
        self
    }

    /// The entities.
    pub fn entities(&self) -> &[Entity] {
        &self.entities
    }

    /// The relations.
    pub fn relations(&self) -> &[Relation] {
        &self.relations
    }
}

fn limit(count: usize, most: usize, limit: &'static str) -> Result<(), ModelError> {
    if count > most {
        return Err(ModelError::LimitExceeded { limit });
    }
    Ok(())
}

/// The most letters of a text in the drawing; the whole one is read out.
const MOST_LETTERS: usize = 40;

/// How much room the design leaves, compared to its neutral distances.
fn loose(pen: &Sketch<'_>) -> f32 {
    pen.spacing().group / 16.0
}

/// A text that is cut off where it is far too long.
fn short(text: &str) -> String {
    match text.char_indices().nth(MOST_LETTERS) {
        Some((end, _)) => format!("{}…", text[..end].trim_end()),
        None => text.to_owned(),
    }
}

impl Picture for EntityDiagram {
    fn sketch(&self, pen: &mut Sketch<'_>) {
        let counts = [self.entities.len(), self.relations.len()].map(|n| n.to_string());
        let values = [("entities", &*counts[0]), ("relations", &*counts[1])];
        pen.summarize(pen.words("Entities: {entities}, relations: {relations}", &values));
        match self.notation {
            EntityNotation::Chen => chen::Chen::of(self, pen).paint(self, pen),
            EntityNotation::CrowsFoot => feet::Feet::of(self, pen).paint(self, pen),
        }
    }
}
