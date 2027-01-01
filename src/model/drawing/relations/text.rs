//! Entities and relations as text, as Mermaid writes them (`diagram-texts`).

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use super::super::notation::{Kind, NotationError, Word, before_caret, lines, quotes, written};
use super::super::parts::{Aid, NOT_DRAWN, Reader, Say, free, guide, readable};
#[cfg(test)]
use super::super::parts::{helps, offered};
use super::{
    Attribute, Cardinality, Entity, EntityDiagram, EntityNotation, MOST_ATTRIBUTES, MOST_ENTITIES,
    MOST_RELATION_ENDS, MOST_RELATIONS, Relation, RelationEnd,
};
use crate::model::base::{MOST_AIDED, SourceHint, SourceOption};
use crate::model::graph::Direction;

/// The words with a meaning of their own, which a name needs quotes for.
const MEANT: [&str; 9] = [
    "erDiagram",
    "direction",
    "notation",
    "weak",
    "PK",
    "FK",
    "UK",
    "many",
    "derived",
];

/// How many there are at an end, with the signs at the left and at the right of the line.
const COUNTS: [(Cardinality, &str, &str); 4] = [
    (Cardinality::One, "||", "||"),
    (Cardinality::ZeroOrOne, "|o", "o|"),
    (Cardinality::OneOrMore, "}|", "|{"),
    (Cardinality::ZeroOrMore, "}o", "o{"),
];

const NOTHING: &str = "Write an entity, such as: customer";
const RELATION: &str = "Write a relation as: customer ||..o{ order : places";
const BLOCK: &str = "Behind this bracket begins a new line.";
const CLOSE: &str = "Nothing closes this bracket.";
const COLUMN: &str = "An attribute has a type and a name, and then PK, FK, many or derived.";

const HINTS: [(&str, &str); 10] = [
    (
        "customer",
        "an entity; also one that only a relation names is drawn",
    ),
    (
        "customer[\"Our customers\"]",
        "an entity that shows another text",
    ),
    (
        "order {\n  uuid id PK\n  uuid customer FK\n}",
        "its attributes: a type, a name, and whether it is a key",
    ),
    (
        "customer ||..o{ order : places",
        "one customer places any number of orders",
    ),
    (
        "a ||..|| b : \"belongs to\"",
        "|| exactly one, o| none or one, |{ one or more, o{ any number",
    ),
    (
        "weak line {\n  int position PK\n}\norder ||--|{ line : contains",
        "-- gives a weak entity a part of its key; .. does not",
    ),
    (
        "staff \"boss\" |o..o{ \"team\" staff : leads",
        "what each one is in the relation",
    ),
    (
        "direction TB",
        "from top to bottom; LR is from left to right",
    ),
    ("notation chen", "diamonds and ellipses in place of tables"),
    ("# note", "only for the reader"),
];

/// The most common relations, for the options.
const COMMON: [(&str, &str); 6] = [
    ("||..o{", "one to any number"),
    ("||..|{", "one to one or more"),
    ("||..o|", "one to none or one"),
    ("||..||", "one to exactly one"),
    ("}o..o{", "any number to any number"),
    ("||--|{", "one to one or more, which need it for their key"),
];

/// A relation while its attributes are read, with how its text names it.
struct Draft {
    relation: Relation,
    /// Its identity if the text gives one, with its bytes.
    id: Option<Range<usize>>,
}

/// What the lines in brackets belong to.
enum Block {
    Entity(usize),
    Relation(usize),
}

impl EntityDiagram {
    /// Reads entities and relations as Mermaid writes them in an `erDiagram`:
    ///
    /// ```
    /// # use rune_kit_extended::model::drawing::EntityDiagram;
    /// let text = r#"
    /// customer["Customer"] {
    ///     uuid id PK
    ///     text name
    /// }
    /// customer ||..o{ order : places
    /// "#;
    /// let diagram = EntityDiagram::parse(text)?;
    /// assert_eq!(diagram.entities().len(), 2);
    /// # Ok::<(), rune_kit_extended::model::drawing::NotationError>(())
    /// ```
    ///
    /// These are more than Mermaid has: `weak` before an entity, `many` and `derived` behind an attribute, an
    /// attribute without a type, a text in quotes beside an entity of a relation for what it is there, more
    /// ends behind commas, attributes of a relation in brackets behind it, `notation chen`, and
    /// `: id["name"]`. Without an identity a relation has that of its name, with a number behind it where
    /// others have the same one. What Mermaid has besides, such as its directions BT and RL, is refused.
    ///
    /// # Errors
    ///
    /// [`NotationError`] with the place and the reason.
    pub fn parse(text: &str) -> Result<EntityDiagram, NotationError> {
        let mut reading = Reading::default();
        let mut open: Option<(Block, Range<usize>)> = None;
        for line in lines(text)? {
            let words = pieces(line.words);
            let mut reader = Reader::new(&words, line.at.end);
            // A comment of Mermaid.
            if reader.is_done() {
                continue;
            }
            if let Some((block, _)) = &open {
                if reader.takes("}") {
                    if !reader.is_done() {
                        return Err(reader.fail(BLOCK));
                    }
                    open = None;
                } else {
                    let attributes = reading.attributes(block);
                    if attributes.len() == MOST_ATTRIBUTES {
                        let words = "These are too many attributes.";
                        return Err(NotationError::new(line.at, words));
                    }
                    attributes.push(attribute(reader)?);
                }
                continue;
            }
            let block = reading.line(&mut reader, &words, &line.at)?;
            let Some(bracket) = reader.peek().filter(|w| w.is("{")) else {
                if reader.is_done() {
                    continue;
                }
                return Err(reader.fail(if words.iter().any(|w| signs(w).is_some()) {
                    "Behind the name of a relation can stand only { for its attributes."
                } else {
                    RELATION
                }));
            };
            let Some(block) = block else {
                return Err(reader.fail(RELATION));
            };
            reader.take();
            if reader.takes("}") {
                if !reader.is_done() {
                    return Err(reader.fail(BLOCK));
                }
            } else if reader.is_done() {
                open = Some((block, bracket.at.clone()));
            } else {
                return Err(reader.fail(BLOCK));
            }
        }
        if let Some((_, bracket)) = open {
            return Err(NotationError::new(bracket, CLOSE));
        }
        reading.done(text.len())
    }

    /// The diagram as text, which [`EntityDiagram::parse`] reads as the same one. It refuses the text of a
    /// diagram without entities, with an entity whose identity is empty, or that is longer than
    /// [`MOST_NOTATION_BYTES`](crate::model::drawing::MOST_NOTATION_BYTES).
    pub fn write(&self) -> String {
        let mut out = String::from(match self.direction {
            Direction::Right => "direction LR\n",
            Direction::Down => "direction TB\n",
        });
        if self.notation == EntityNotation::Chen {
            out.push_str("notation chen\n");
        }
        for entity in &self.entities {
            out.push('\n');
            if entity.weak {
                out.push_str("weak ");
            }
            out.push_str(&labelled(entity.id.as_str(), &entity.name));
            block(&entity.attributes, &mut out);
        }
        if !self.relations.is_empty() {
            out.push('\n');
        }
        for relation in &self.relations {
            for (at, end) in relation.ends.iter().enumerate() {
                let entity = named(end.entity.as_str());
                let role = end.role.as_ref().map(|role| quotes(role));
                let count = COUNTS.iter().find(|(count, ..)| *count == end.count);
                let (left, right) = count.map_or(("||", "||"), |(_, left, right)| (*left, *right));
                let words = match at {
                    0 => [Some(entity), role]
                        .into_iter()
                        .flatten()
                        .collect::<Vec<_>>(),
                    _ => [role, Some(entity)].into_iter().flatten().collect(),
                };
                let line = if relation.identifying { "--" } else { ".." };
                match at {
                    0 => out.push_str(&format!("{} {left}{line}", words.join(" "))),
                    1 => out.push_str(&format!("{right} {}", words.join(" "))),
                    _ => out.push_str(&format!(", {right} {}", words.join(" "))),
                }
            }
            let (id, name) = (relation.id.as_str(), &relation.name);
            if own_id(relation) == id && !name.is_empty() {
                out.push_str(&format!(" : {}", named(name)));
            } else {
                out.push_str(&format!(" : {}[{}]", named(id), quotes(name)));
            }
            block(&relation.attributes, &mut out);
        }
        out
    }

    /// What can stand at the byte `caret` of the text of a diagram. `say` gives the details in the language
    /// of the user, such as [`DrawingMessages::say`](crate::view::messages::DrawingMessages::say).
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        if text.len() > MOST_AIDED {
            return Vec::new();
        }
        let Some((mut words, mut typed)) = before_caret(text, caret) else {
            return Vec::new();
        };
        // A bracket is a word of its own.
        if let Some(word) = text
            .get(typed.clone())
            .filter(|w| w.ends_with(['[', ']', '{', '}']))
        {
            let known = COUNTS.iter().any(|(_, _, right)| word.ends_with(right));
            if !known {
                let at = std::mem::replace(&mut typed, caret..caret);
                words.push(Word {
                    kind: Kind::Plain,
                    text: word.to_owned(),
                    at,
                });
            }
        }
        let words = pieces(words);
        let known = Known::of(text, typed.start);
        let mut aid = Aid::new(text, typed, caret, say);
        if known.inside {
            inside(&words, &known, &mut aid);
            return aid.out;
        }
        let link = words.iter().position(|w| signs(w).is_some());
        let last = words.last();
        match (words.as_slice(), link) {
            ([], _) => begin(&known, &mut aid),
            ([first], None) if first.is("direction") => {
                aid.put("LR", "from left to right", "LR", 0);
                aid.put("TB", "from top to bottom", "TB", 0);
            }
            ([first], None) if first.is("notation") => {
                aid.put("chen", "diamonds and ellipses", "chen", 0);
                aid.put("crow", "tables with crow's feet", "crow", 0);
            }
            ([first], None) if first.is("weak") => aid.names(&known.names, "an entity"),
            ([first, ..], None) if first.is("direction") || first.is("notation") => {}
            ([first, .., last], None) if first.is("weak") => {
                if last.is("]") {
                    attributes(&mut aid);
                } else if !last.is("[") && last.kind != Kind::Quoted {
                    entity(&mut aid);
                }
            }
            ([one], None) if one.name().is_some() => {
                relations(&mut aid);
                entity(&mut aid);
            }
            ([.., last], None) => {
                if last.is("]") {
                    attributes(&mut aid);
                } else if !words.iter().any(|w| w.is("[") || w.is("{")) {
                    relations(&mut aid);
                }
            }
            (_, Some(at)) if words.iter().any(|w| w.is(":")) => {
                let colon = words.iter().rposition(|w| w.is(":")).unwrap_or(at);
                if colon + 1 < words.len() && !last.is_some_and(|w| w.is("{") || w.is("[")) {
                    attributes(&mut aid);
                } else if aid.is_typing() {
                    aid.behind = true;
                    attributes(&mut aid);
                } else if last.is_some_and(|w| w.is(":")) {
                    aid.put("\"…\"", "what the relation is called", "\"\"", 1);
                }
            }
            (words, Some(_)) => side(words, &known, &mut aid),
        }
        aid.out
    }

    /// How a diagram is written, for the help beside its text.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        guide(&HINTS, say)
    }
}

/// The options at the start of a line.
fn begin(known: &Known, aid: &mut Aid<'_>) {
    aid.names(&known.names, "an entity, and a relation from it");
    if aid.is_typing() {
        aid.behind = true;
        entity(aid);
    } else {
        let mut all = (known.names.len() + 1..).map(|n| format!("entity{n}"));
        let free = all.find(|name| !known.names.contains(name));
        aid.names(free.iter(), "a new entity");
    }
    aid.put(
        "weak",
        "an entity that needs another one for its key",
        "weak ",
        0,
    );
    if !known.direction {
        aid.put("direction", "how related entities stand", "direction ", 0);
    }
    if !known.notation {
        aid.put("notation", "tables or diamonds", "notation ", 0);
    }
}

/// The options behind the signs of a relation, before its colon.
fn side(words: &[Word], known: &Known, aid: &mut Aid<'_>) {
    let last = words.last();
    let rest = words
        .iter()
        .rev()
        .take_while(|w| signs(w).is_none() && !right(w));
    let named = rest
        .filter(|w| w.kind == Kind::Plain && w.name().is_some())
        .count();
    if last.is_some_and(|w| w.is(",")) {
        for (count, _, sign) in COUNTS {
            aid.put(sign, count.words(), &format!("{sign} "), 0);
        }
    } else if named == 0 {
        aid.names(&known.names, "an entity");
        if !aid.is_typing() && last.is_none_or(|w| w.kind != Kind::Quoted) {
            aid.put("\"…\"", "what it is in this relation", "\"\"", 1);
        }
        if aid.is_typing() {
            aid.add(":", "what the relation is called", ": ", 0);
        }
    } else {
        aid.put(":", "what the relation is called", ": ", 0);
        aid.put(",", "one more entity", ", ", 0);
    }
}

/// The options for an entity.
fn entity(aid: &mut Aid<'_>) {
    attributes(aid);
    aid.more("[\"…\"]", "the text that it shows", "[\"\"]", 2);
}

fn attributes(aid: &mut Aid<'_>) {
    aid.more("{ … }", "its attributes", "{\n  \n}", 2);
}

fn relations(aid: &mut Aid<'_>) {
    for (sign, detail) in COMMON {
        aid.put(sign, detail, &format!("{sign} "), 0);
    }
}

/// The options for a line in brackets.
fn inside(words: &[Word], known: &Known, aid: &mut Aid<'_>) {
    if words.is_empty() {
        aid.names(&known.types, "a type");
        if !aid.is_typing() {
            aid.put("}", "the end of the attributes", "}", 0);
        }
        return;
    }
    let has = |name: &str| words.iter().any(|w| w.is(name));
    for (word, detail) in [
        ("PK", "a part of the key"),
        ("FK", "the key of another entity"),
        ("many", "one thing can have several values"),
        ("derived", "calculated from others"),
    ] {
        if !has(word) {
            aid.put(word, detail, word, 0);
        }
    }
}

/// What a text says besides the word that is being typed.
struct Known {
    names: BTreeSet<String>,
    types: BTreeSet<String>,
    direction: bool,
    notation: bool,
    /// Whether the caret stands between brackets.
    inside: bool,
}

impl Known {
    fn of(text: &str, typed: usize) -> Known {
        let mut known = Known {
            names: BTreeSet::new(),
            types: BTreeSet::new(),
            direction: false,
            notation: false,
            inside: false,
        };
        let line = text[..typed].rfind('\n').map_or(0, |at| at + 1);
        let mut inside = false;
        for words in readable(text) {
            let words = pieces(words);
            let Some(first) = words.first() else { continue };
            let own = words.iter().any(|w| w.at.start == typed);
            if first.at.start < line {
                known.inside = (inside || words.last().is_some_and(|w| w.is("{")))
                    && !words.last().is_some_and(|w| w.is("}"));
            }
            if inside {
                inside = !first.is("}");
                if inside && !own && words.get(1).is_some_and(|w| !is_flag(w)) {
                    known.types.extend(first.name().map(named));
                }
                continue;
            }
            inside = words.last().is_some_and(|w| w.is("{"));
            known.direction |= first.is("direction");
            known.notation |= first.is("notation");
            if own
                || ["direction", "notation", "erDiagram"]
                    .iter()
                    .any(|word| first.is(word))
            {
                continue;
            }
            let colon = words.iter().position(|w| w.is(":")).unwrap_or(words.len());
            let link = words.iter().position(|w| signs(w).is_some());
            let mut before = words[..colon].iter().skip(usize::from(first.is("weak")));
            known
                .names
                .extend(before.next().and_then(Word::name).map(named));
            if link.is_some_and(|link| link < colon) {
                known
                    .names
                    .extend(words[..colon].last().and_then(Word::name).map(named));
            }
        }
        known
    }
}

/// The text while it is read.
#[derive(Default)]
struct Reading {
    entities: Vec<Entity>,
    /// The position of each entity, and whether it has a line of its own.
    known: BTreeMap<String, (usize, bool)>,
    relations: Vec<Draft>,
    direction: Option<Direction>,
    notation: Option<EntityNotation>,
}

impl Reading {
    fn attributes(&mut self, block: &Block) -> &mut Vec<Attribute> {
        match block {
            Block::Entity(at) => &mut self.entities[*at].attributes,
            Block::Relation(at) => &mut self.relations[*at].relation.attributes,
        }
    }

    /// The position of an entity, which is made if it is new.
    fn entity(&mut self, word: &Word) -> Result<usize, NotationError> {
        if let Some((at, _)) = self.known.get(&word.text) {
            return Ok(*at);
        }
        if self.entities.len() == MOST_ENTITIES {
            return Err(NotationError::new(word.at.clone(), "Too many entities."));
        }
        let at = self.entities.len();
        self.entities.push(Entity::new(&word.text, &word.text));
        self.known.insert(word.text.clone(), (at, false));
        Ok(at)
    }

    /// Reads a line outside of brackets up to its own bracket, if there is one.
    fn line(
        &mut self,
        reader: &mut Reader<'_>,
        words: &[Word],
        at: &Range<usize>,
    ) -> Result<Option<Block>, NotationError> {
        const AGAIN: &str = "The text says this already.";
        if reader.takes("erDiagram") {
            return Ok(None);
        }
        if reader.takes("direction") {
            let direction = if reader.takes("LR") {
                Direction::Right
            } else if reader.takes("TB") {
                Direction::Down
            } else {
                return Err(reader.fail("Write direction LR or direction TB."));
            };
            if self.direction.replace(direction).is_some() {
                return Err(NotationError::new(at.clone(), AGAIN));
            }
            return Ok(None);
        }
        if reader.takes("notation") {
            let notation = if reader.takes("chen") {
                EntityNotation::Chen
            } else if reader.takes("crow") {
                EntityNotation::CrowsFoot
            } else {
                return Err(reader.fail("Write notation chen or notation crow."));
            };
            if self.notation.replace(notation).is_some() {
                return Err(NotationError::new(at.clone(), AGAIN));
            }
            return Ok(None);
        }
        if words.iter().any(|w| signs(w).is_some()) {
            return self.relation(reader, at).map(Some);
        }
        let weak = reader.takes("weak");
        let name = reader.name(NOTHING)?;
        let label = label(reader)?;
        let own = self.entity(name)?;
        if let Some((_, has_line)) = self.known.get_mut(&name.text)
            && std::mem::replace(has_line, true)
        {
            let words = "There is an entity with this name already.";
            return Err(NotationError::new(name.at.clone(), words));
        }
        let entity = &mut self.entities[own];
        entity.weak = weak;
        if let Some(label) = label {
            entity.name = label;
        }
        Ok(Some(Block::Entity(own)))
    }

    fn relation(
        &mut self,
        reader: &mut Reader<'_>,
        at: &Range<usize>,
    ) -> Result<Block, NotationError> {
        if self.relations.len() == MOST_RELATIONS {
            return Err(NotationError::new(at.clone(), "Too many relations."));
        }
        let mut relation = Relation::new("", "");
        let first = reader.name(RELATION)?;
        let role = reader.quoted();
        let link = reader.peek().and_then(signs);
        let Some((left, identifying, right)) = link else {
            return Err(reader.fail(RELATION));
        };
        reader.take();
        self.end(&mut relation, first, left, role)?;
        relation.identifying = identifying;
        let mut count = right;
        loop {
            // A single text in quotes is the entity, one before another name says what it is.
            let one = reader.peek().filter(|w| w.kind == Kind::Quoted);
            let (role, entity) = match one {
                Some(one) => {
                    reader.take();
                    if reader.peek().is_some_and(|w| w.name().is_some()) {
                        (Some(one.text.as_str()), reader.name(RELATION)?)
                    } else if one.text.is_empty() {
                        return Err(NotationError::new(one.at.clone(), RELATION));
                    } else {
                        (None, one)
                    }
                }
                None => (None, reader.name(RELATION)?),
            };
            self.end(&mut relation, entity, count, role)?;
            if !reader.takes(",") {
                break;
            }
            if relation.ends.len() == MOST_RELATION_ENDS {
                return Err(reader.fail("This relation has too many ends."));
            }
            let next = reader
                .peek()
                .and_then(|w| COUNTS.iter().find(|(_, _, right)| w.is(right)));
            let Some((next, ..)) = next else {
                return Err(reader.fail("Write one more entity as: , o{ product"));
            };
            reader.take();
            count = *next;
        }
        if !reader.takes(":") {
            return Err(
                reader.fail("Write behind a colon what the relation is called, such as: : places")
            );
        }
        let name = reader.peek().filter(|w| w.kind != Kind::Sign);
        let name = name.ok_or_else(|| {
            reader.fail("Write behind a colon what the relation is called, such as: : places")
        })?;
        reader.take();
        relation.name.clone_from(&name.text);
        let mut id = None;
        if let Some(label) = label(reader)? {
            relation.id = crate::model::base::Id::new(&name.text);
            relation.name = label;
            id = Some(name.at.clone());
        }
        self.relations.push(Draft { relation, id });
        Ok(Block::Relation(self.relations.len() - 1))
    }

    fn end(
        &mut self,
        relation: &mut Relation,
        entity: &Word,
        count: Cardinality,
        role: Option<&str>,
    ) -> Result<(), NotationError> {
        let at = self.entity(entity)?;
        relation.ends.push(RelationEnd {
            entity: self.entities[at].id.clone(),
            count,
            role: role.map(str::to_owned),
        });
        Ok(())
    }

    fn done(self, end: usize) -> Result<EntityDiagram, NotationError> {
        if self.entities.is_empty() {
            return Err(NotationError::new(end..end, NOTHING));
        }
        let mut taken: BTreeSet<String> = self.known.into_keys().collect();
        for draft in &self.relations {
            if let Some(at) = &draft.id
                && !taken.insert(draft.relation.id.as_str().to_owned())
            {
                let words = "There is an entity or a relation with this name already.";
                return Err(NotationError::new(at.clone(), words));
            }
        }
        let relations = self.relations.into_iter().map(|draft| {
            let mut relation = draft.relation;
            if draft.id.is_none() {
                let id = free(&mut taken, &own_id(&relation));
                relation.id = crate::model::base::Id::new(id);
            }
            relation
        });
        let diagram = EntityDiagram::new(self.entities, relations.collect());
        let diagram = diagram.map_err(|_| NotationError::new(0..0, NOT_DRAWN))?;
        Ok(diagram
            .direction(self.direction.unwrap_or_default())
            .notation(self.notation.unwrap_or_default()))
    }
}

/// The identity that the name of a relation gives.
fn own_id(relation: &Relation) -> String {
    if relation.name.is_empty() {
        "relation".into()
    } else {
        relation.name.clone()
    }
}

/// The text in square brackets behind a name.
fn label(reader: &mut Reader<'_>) -> Result<Option<String>, NotationError> {
    const FORM: &str = "Write the text that it shows as: customer[\"Our customers\"]";
    if !reader.takes("[") {
        return Ok(None);
    }
    let label = reader.text(FORM)?.to_owned();
    if reader.takes("]") {
        Ok(Some(label))
    } else {
        Err(reader.fail(FORM))
    }
}

fn is_flag(word: &Word) -> bool {
    ["PK", "FK", "UK", "many", "derived"]
        .iter()
        .any(|flag| word.is(flag))
}

fn attribute(mut reader: Reader<'_>) -> Result<Attribute, NotationError> {
    let mut names = Vec::new();
    while reader
        .peek()
        .is_some_and(|w| !is_flag(w) && w.kind != Kind::Sign)
    {
        if names.len() == 2 {
            return Err(reader.fail(COLUMN));
        }
        let mut name = reader.text(COLUMN)?.to_owned();
        // A list, such as string[]; it can only be a type.
        if names.is_empty() && reader.takes("[") {
            if !reader.takes("]") || reader.is_done() {
                return Err(reader.fail(COLUMN));
            }
            name.push_str("[]");
        }
        names.push(name);
        // What Mermaid says about an attribute is not drawn.
        if names.len() == 2 && reader.quoted().is_some() {
            return if reader.is_done() {
                Ok(Attribute::new(&names[1]).of(&names[0]))
            } else {
                Err(reader.fail(COLUMN))
            };
        }
    }
    let mut attribute = match names.as_slice() {
        [name] => Attribute::new(name),
        [kind, name] => Attribute::new(name).of(kind),
        _ => return Err(reader.fail(COLUMN)),
    };
    while !reader.is_done() {
        if reader.once("PK")? {
            attribute.key = true;
        } else if reader.once("FK")? {
            attribute.foreign = true;
        } else if reader.once("many")? {
            attribute.many = true;
        } else if reader.once("derived")? {
            attribute.derived = true;
        } else if reader.once("UK")? || (reader.quoted().is_some() && reader.is_done()) {
            // Mermaid writes whether it is unique, and a remark in quotes at the end. Neither is drawn.
        } else {
            return Err(reader.fail(COLUMN));
        }
        // As Mermaid writes several keys.
        if reader.takes(",") && reader.is_done() {
            return Err(reader.fail(COLUMN));
        }
    }
    Ok(attribute)
}

/// The two counts of the line between two entities, and whether it gives a part of the key.
fn signs(word: &Word) -> Option<(Cardinality, bool, Cardinality)> {
    if word.kind == Kind::Quoted || word.text.len() != 6 {
        return None;
    }
    let (left, rest) = word.text.split_at_checked(2)?;
    let (line, right) = rest.split_at_checked(2)?;
    let left = COUNTS.iter().find(|(_, sign, _)| *sign == left)?.0;
    let right = COUNTS.iter().find(|(_, _, sign)| *sign == right)?.0;
    matches!(line, "--" | "..").then_some((left, line == "--", right))
}

/// Whether a word is the sign of one more end.
fn right(word: &Word) -> bool {
    COUNTS.iter().any(|(_, _, right)| word.is(right))
}

/// Takes the words of a line apart: brackets and the signs of a relation are words of their own, and
/// behind `%%` stands a comment.
fn pieces(words: Vec<Word>) -> Vec<Word> {
    let mut out = Vec::with_capacity(words.len());
    for word in words {
        if word.kind != Kind::Plain {
            out.push(word);
            continue;
        }
        if word.text.starts_with("%%") {
            break;
        }
        let mut from = 0;
        let mut push = |kind: Kind, range: Range<usize>| {
            if !range.is_empty() {
                out.push(Word {
                    kind,
                    text: word.text[range.clone()].to_owned(),
                    at: word.at.start + range.start..word.at.start + range.end,
                });
            }
        };
        let text = &word.text;
        let mut at = 0;
        while at < text.len() {
            let piece = |len: usize| {
                let text = text.get(at..at + len)?;
                Some(Word {
                    kind: Kind::Plain,
                    text: text.to_owned(),
                    at: 0..0,
                })
            };
            let long = if piece(6).is_some_and(|w| signs(&w).is_some()) {
                6
            } else if piece(2).is_some_and(|w| right(&w)) {
                2
            } else {
                usize::from(text[at..].starts_with(['[', ']', '{', '}']))
            };
            if long > 0 {
                push(Kind::Plain, from..at);
                push(Kind::Sign, at..at + long);
                from = at + long;
                at = from;
            } else {
                at += text[at..].chars().next().map_or(1, char::len_utf8);
            }
        }
        push(Kind::Plain, from..text.len());
    }
    out
}

/// A name as it is written.
fn named(name: &str) -> String {
    let signs = name.contains(['[', ']', '{', '}', '|']) || name.starts_with("%%");
    if signs || MEANT.contains(&name) {
        quotes(name)
    } else {
        written(name)
    }
}

/// An entity with the text that it shows.
fn labelled(id: &str, name: &str) -> String {
    if id == name {
        named(id)
    } else {
        format!("{}[{}]", named(id), quotes(name))
    }
}

/// The attributes in brackets, and the end of the line.
fn block(attributes: &[Attribute], out: &mut String) {
    if attributes.is_empty() {
        out.push('\n');
        return;
    }
    out.push_str(" {\n");
    for attribute in attributes {
        out.push_str("  ");
        if let Some(kind) = &attribute.kind {
            let list = kind.strip_suffix("[]").filter(|one| !one.is_empty());
            let kind = list.map_or_else(|| named(kind), |one| format!("{}[]", named(one)));
            out.push_str(&format!("{kind} "));
        }
        out.push_str(&named(&attribute.name));
        for (flag, set) in [
            ("PK", attribute.key),
            ("FK", attribute.foreign),
            ("many", attribute.many),
            ("derived", attribute.derived),
        ] {
            if set {
                out.push_str(&format!(" {flag}"));
            }
        }
        out.push('\n');
    }
    out.push_str("}\n");
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "erDiagram\ndirection TB\nnotation chen\ncustomer[\"Our customers\"] {\n  uuid id PK\n  text phone many\n  age derived\n}\nweak line{\n  uuid order PK, FK\n}\ncustomer||..o{order : places\norder ||--|{ line : contains {\n  int quantity\n}\nstaff \"boss\" |o..o{ \"team\" staff : leads %% note\norder }o..|| staff, o{ \"by\" parcel : p1[\"places\"]\nstaff }|..o| order : places\n";

    #[test]
    fn a_text_reads_the_same_after_it_was_written() {
        let diagram = EntityDiagram::parse(TEXT).unwrap();
        let names: Vec<_> = diagram.entities.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(names, ["customer", "line", "order", "staff", "parcel"]);
        assert!(diagram.entities[1].weak && diagram.entities[1].attributes[0].foreign);
        let ids: Vec<_> = diagram.relations.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids, ["places", "contains", "leads", "p1", "places 2"]);
        assert_eq!(diagram.relations[2].ends[0].role(), Some("boss"));
        assert_eq!(diagram.relations[2].ends[1].role(), Some("team"));
        assert_eq!(diagram.relations[3].ends.len(), 3);
        assert_eq!(diagram.notation, EntityNotation::Chen);
        let again = diagram.write();
        assert_eq!(EntityDiagram::parse(&again).unwrap(), diagram, "{again}");
    }

    #[test]
    fn names_with_signs_come_back() {
        let names = [
            "weak", "a{b", "x||--||y", "||..o{", "%%", "a b", "PK", "[", "o{", "-", "..", "\n\"",
        ];
        for name in names {
            let attribute = || Attribute::new(name).of(name).many();
            let entities = vec![
                Entity::new(name, "")
                    .with(attribute())
                    .with(Attribute::new("").key()),
                Entity::new("other", name).weak(),
            ];
            let relations = vec![
                Relation::new("r", name)
                    .end(name, Cardinality::ZeroOrOne)
                    .role(name)
                    .end("other", Cardinality::OneOrMore),
                Relation::new("relation", "")
                    .end(name, Cardinality::One)
                    .end(name, Cardinality::One)
                    .role(name)
                    .with(attribute()),
                Relation::new("s", "s")
                    .end("other", Cardinality::One)
                    .end(name, Cardinality::One)
                    .identifying(),
            ];
            let diagram = EntityDiagram::new(entities, relations).unwrap();
            let text = diagram.write();
            assert_eq!(EntityDiagram::parse(&text).as_ref(), Ok(&diagram), "{text}");
        }
    }

    #[test]
    fn what_mermaid_says_about_attributes_is_read() {
        let text = "CAR {\n string plate PK \"On the plate\"\n string[] parts \"All of them\"\n string mail UK, FK\n}\n";
        let diagram = EntityDiagram::parse(text).unwrap();
        let all = &diagram.entities[0].attributes;
        assert!(all[0].key && all[2].foreign);
        assert_eq!(all[1].kind.as_deref(), Some("string[]"));
        assert!(diagram.write().contains("  string[] parts\n"));
        assert_eq!(EntityDiagram::parse(&diagram.write()).unwrap(), diagram);
        for bad in ["a {\n b[ c\n}", "a {\n b[]\n}", "a {\n b c \"d\" PK\n}"] {
            assert!(EntityDiagram::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_role_can_be_empty() {
        let diagram = EntityDiagram::parse("a \"\" ||..|| \"\" b, o{ \"\" c : x").unwrap();
        assert_eq!(diagram.relations[0].ends[2].role(), Some(""));
        assert_eq!(EntityDiagram::parse(&diagram.write()).unwrap(), diagram);
        assert!(EntityDiagram::parse("a ||..|| \"\" : x").is_err());
    }

    #[test]
    fn mistakes_say_where_they_are() {
        for (text, wrong) in [
            ("", ""),
            ("erDiagram", ""),
            ("a b", "b"),
            ("a\na", "a"),
            ("a {", "{"),
            ("a { x", "x"),
            ("a {\n}}", "}"),
            ("a {\n x y z\n}", "z"),
            ("a {\n PK\n}", "PK"),
            ("a {\n x PK PK\n}", "PK"),
            ("a {\n x PK,\n}", ""),
            ("a[\"b\"", ""),
            ("a[]", "]"),
            ("a ||--o{", ""),
            ("a ||--o{ b", ""),
            ("a ||--o{ b :", ""),
            ("a ||--o{ b : c d", "d"),
            ("a ||--o{ b, c : d", "c"),
            ("a ||--ox b : c", "||"),
            ("a ||--|| b : b[\"x\"]", "b"),
            ("direction RL", "RL"),
            ("direction LR\ndirection LR", "direction LR"),
            ("notation uml", "uml"),
            ("direction LR {", "{"),
            (": a", ":"),
        ] {
            let error = EntityDiagram::parse(text).unwrap_err();
            assert_eq!(&text[error.at.clone()], wrong, "{text}: {error}");
        }
        let entities: String = (0..=MOST_ENTITIES).map(|n| format!("e{n}\n")).collect();
        let relations = "a ||--|| b : c\n".repeat(MOST_RELATIONS + 1);
        let attributes = format!("a {{\n{}}}", "x\n".repeat(MOST_ATTRIBUTES + 1));
        let ends = format!("a ||--|| b{} : c", ", o{ d".repeat(MOST_RELATION_ENDS));
        for text in [entities, relations, attributes, ends] {
            assert!(
                EntityDiagram::parse(&text)
                    .unwrap_err()
                    .words
                    .contains("too many")
                    || EntityDiagram::parse(&text)
                        .unwrap_err()
                        .words
                        .contains("Too many")
            );
        }
    }

    #[test]
    fn the_options_follow_the_line() {
        let at = |marked: &str| offered(marked, EntityDiagram::suggest);
        assert_eq!(at("¦"), ["entity1", "weak", "direction", "notation"]);
        assert_eq!(at("direction ¦"), ["LR", "TB"]);
        assert_eq!(at("a ¦")[..2], ["||..o{", "||..|{"]);
        assert_eq!(at("a\nb ||..o{ ¦"), ["a", "b", "\"…\""]);
        assert_eq!(at("a ||..o{ b ¦"), [":", ","]);
        assert_eq!(at("a ||..o{ b, ¦"), ["||", "o|", "|{", "o{"]);
        assert_eq!(at("a ||..o{ b : c ¦"), ["{ … }"]);
        assert_eq!(at("a[\"b\"]¦"), ["{ … }"]);
        assert_eq!(at("a {\n  uuid id\n  ¦\n}"), ["uuid", "}"]);
        assert_eq!(at("a {\n  uuid id PK ¦\n}"), ["FK", "many", "derived"]);
        assert_eq!(at("a {\n  uuid id\n}\n¦")[..2], ["a", "entity2"]);
    }

    #[test]
    fn every_option_and_line_of_the_help_can_be_read() {
        let around = |line: &str| format!("other\n{line}");
        helps(
            TEXT,
            around,
            EntityDiagram::suggest,
            EntityDiagram::hints,
            |text| EntityDiagram::parse(text).map(drop),
        );
    }
}
