//! `relations-and-chains@v1`: the checks and both notations.

use super::chen::{Chen, Owner};
use super::feet::{FOOT, Feet};
use super::ways::{Blocks, Bounds, Room, around, beside, meets, overlap};
use super::{
    Attribute, Cardinality, Entity, EntityDiagram, EntityNotation, MOST_ATTRIBUTES, MOST_ENTITIES,
    MOST_RELATION_ENDS, MOST_RELATIONS, Relation,
};
use crate::model::base::{Id, ModelError};
use crate::model::drawing::tests::{measure, number};
use crate::model::drawing::{Dash, Mark, Picture, Sketch, Spacing};
use crate::model::graph::Direction;

const ALL: [Cardinality; 4] = [
    Cardinality::One,
    Cardinality::ZeroOrOne,
    Cardinality::OneOrMore,
    Cardinality::ZeroOrMore,
];

fn next(seed: &mut u64) -> usize {
    *seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    (*seed >> 33) as usize
}

/// A diagram of this many entities with relations and attributes by chance.
fn any(seed: &mut u64, entities: usize, relations: usize) -> EntityDiagram {
    let attributes = |seed: &mut u64, most: usize| {
        let count = next(seed) % (most + 1);
        (0..count)
            .map(|n| Attribute::new(format!("attribute {n}")))
            .collect::<Vec<_>>()
    };
    let made = (0..entities).map(|n| {
        let entity = Entity::new(format!("e{n}"), format!("Entity {n}"));
        attributes(seed, 5).into_iter().fold(entity, Entity::with)
    });
    let made: Vec<_> = made.collect();
    let relations = (0..relations).map(|n| {
        let mut relation = Relation::new(format!("r{n}"), format!("relates {n}"));
        for _ in 0..2 + usize::from(next(seed).is_multiple_of(6)) {
            let entity = format!("e{}", next(seed) % entities);
            relation = relation.end(entity, ALL[next(seed) % 4]);
        }
        let own = if next(seed).is_multiple_of(5) { 2 } else { 0 };
        attributes(seed, own)
            .into_iter()
            .fold(relation, Relation::with)
    });
    let relations = relations.collect();
    EntityDiagram::new(made, relations).expect("a diagram")
}

fn pen() -> Sketch<'static> {
    Sketch::new(&measure, &number, Spacing::default())
}

fn pair() -> Vec<Entity> {
    vec![Entity::new("a", "A"), Entity::new("b", "B")]
}

fn both(a: Cardinality, b: Cardinality) -> Relation {
    Relation::new("r", "has").end("a", a).end("b", b)
}

#[test]
fn rch_010_wrong_data_is_refused_with_its_reason() {
    let unknown = Relation::new("r", "has")
        .end("a", Cardinality::One)
        .end("c", Cardinality::One);
    let id = Id::new("c");
    let refused = EntityDiagram::new(pair(), vec![unknown]);
    assert_eq!(refused, Err(ModelError::UnknownId { id }));
    // A relation is no entity.
    let itself = both(Cardinality::One, Cardinality::One);
    let other = Relation::new("s", "has")
        .end("a", Cardinality::One)
        .end("r", Cardinality::One);
    let refused = EntityDiagram::new(pair(), vec![itself, other]);
    let id = Id::new("r");
    assert_eq!(refused, Err(ModelError::UnknownId { id }));
    let twice = Relation::new("a", "has")
        .end("a", Cardinality::One)
        .end("b", Cardinality::One);
    let refused = EntityDiagram::new(pair(), vec![twice]);
    let id = Id::new("a");
    assert_eq!(refused, Err(ModelError::DuplicateId { id }));
    let one = Relation::new("r", "has").end("a", Cardinality::One);
    let refused = EntityDiagram::new(pair(), vec![one]);
    assert_eq!(refused, Err(ModelError::InvalidDomain));
}

#[test]
fn rch_011_every_limit_holds() {
    let limit = |limit| Err(ModelError::LimitExceeded { limit });
    let many = (0..=MOST_ENTITIES).map(|n| Entity::new(n.to_string(), ""));
    assert_eq!(
        EntityDiagram::new(many.collect(), Vec::new()),
        limit("entities")
    );
    let relations = (0..=MOST_RELATIONS).map(|n| Relation::new(format!("r{n}"), ""));
    assert_eq!(
        EntityDiagram::new(pair(), relations.collect()),
        limit("relations")
    );
    let full = (0..=MOST_ATTRIBUTES).fold(Entity::new("a", ""), |entity, _| {
        entity.with(Attribute::new("x"))
    });
    assert_eq!(
        EntityDiagram::new(vec![full], Vec::new()),
        limit("attributes")
    );
    let ends = (0..=MOST_RELATION_ENDS).fold(Relation::new("r", ""), |relation, _| {
        relation.end("a", Cardinality::One)
    });
    assert_eq!(
        EntityDiagram::new(pair(), vec![ends]),
        limit("relation_ends")
    );
}

/// The bodies, attributes and texts of a Chen diagram.
fn boxes(chen: &Chen) -> Vec<Bounds> {
    let ovals = chen
        .bodies
        .iter()
        .flat_map(|b| b.ovals.iter().map(|o| o.area));
    chen.bodies.iter().map(|b| b.area).chain(ovals).collect()
}

#[test]
fn rch_020_nothing_covers_anything_else_in_chens_notation() {
    let mut seed = 7;
    for round in 0..60 {
        let direction = [Direction::Right, Direction::Down][round % 2];
        let diagram = any(&mut seed, 1 + round % 9, round % 11).direction(direction);
        let chen = Chen::of(&diagram, &pen());
        let boxes = boxes(&chen);
        for (at, a) in boxes.iter().enumerate() {
            let other = boxes[at + 1..].iter().find(|b| overlap(*a, **b));
            assert_eq!(other, None, "round {round}: {a:?}");
        }
        for body in &chen.bodies {
            for oval in &body.ovals {
                let [from, to] = oval.stalk;
                let crossed = body.ovals.iter().filter(|o| meets(from, to, o.area));
                assert_eq!(crossed.count(), 0, "round {round}");
            }
        }
    }
}

#[test]
fn rch_021_lines_pass_beside_what_they_do_not_belong_to() {
    let mut seed = 11;
    for round in 0..60 {
        let direction = [Direction::Right, Direction::Down][round % 2];
        let diagram = any(&mut seed, 1 + round % 9, round % 11).direction(direction);
        let chen = Chen::of(&diagram, &pen());
        for link in &chen.links {
            let (relation, end) = link.end;
            let own = [
                Owner::Relation(relation),
                Owner::Entity(diagram.ends[relation][end]),
            ];
            let others = chen.bodies.iter().filter(|b| !own.contains(&b.owner));
            for body in others {
                for way in link.points.windows(2) {
                    assert!(!meets(way[0], way[1], body.area), "round {round}: {link:?}");
                }
            }
        }
    }
}

#[test]
fn rch_022_numbers_and_double_lines_say_who_takes_part() {
    let relation = both(Cardinality::One, Cardinality::ZeroOrMore);
    let diagram = EntityDiagram::new(pair(), vec![relation]).expect("a diagram");
    let chen = Chen::of(&diagram, &pen());
    let said: Vec<_> = chen.links.iter().map(|l| (l.count.0, l.double)).collect();
    // Each B has exactly one A, but an A may have no B.
    assert_eq!(said, [("1", false), ("N", true)]);
    let relation = both(Cardinality::OneOrMore, Cardinality::OneOrMore);
    let diagram = EntityDiagram::new(pair(), vec![relation]).expect("a diagram");
    let chen = Chen::of(&diagram, &pen());
    let said: Vec<_> = chen.links.iter().map(|l| (l.count.0, l.double)).collect();
    assert_eq!(said, [("N", true), ("M", true)]);
}

#[test]
fn rch_030_tables_and_lines_keep_apart_from_each_other() {
    let mut seed = 3;
    for round in 0..80 {
        let direction = [Direction::Right, Direction::Down][round % 2];
        let diagram = any(&mut seed, 1 + round % 9, round % 12).direction(direction);
        let feet = Feet::of(&diagram, &pen());
        for (at, a) in feet.tables.iter().enumerate() {
            let other = feet.tables[at + 1..]
                .iter()
                .find(|b| overlap(a.area, b.area));
            assert_eq!(other, None, "round {round}");
        }
        for wire in &feet.wires {
            for way in wire.points.windows(2) {
                let straight =
                    (way[0][0] - way[1][0]).abs() < 0.5 || (way[0][1] - way[1][1]).abs() < 0.5;
                assert!(straight, "round {round}: {wire:?}");
                let through = feet.tables.iter().find(|t| meets(way[0], way[1], t.area));
                assert_eq!(through, None, "round {round}: {wire:?}");
            }
        }
    }
}

#[test]
fn rch_031_every_foot_has_its_room_at_the_edge_of_a_table() {
    let mut seed = 21;
    for round in 0..80 {
        let direction = [Direction::Right, Direction::Down][round % 2];
        let diagram = any(&mut seed, 1 + round % 9, round % 12).direction(direction);
        let feet = Feet::of(&diagram, &pen());
        let mut ends: Vec<[f32; 2]> = Vec::new();
        for wire in &feet.wires {
            let last = wire.points.len() - 1;
            for [at, next] in [[0, 1], [last, last - 1]] {
                let [a, b] = [wire.points[at], wire.points[next]];
                let long = (a[0] - b[0]).abs() + (a[1] - b[1]).abs();
                assert!(long >= FOOT - 0.5, "round {round}: {long} in {wire:?}");
                let touched = feet
                    .tables
                    .iter()
                    .any(|t| overlap(around(a, [1.0; 2]), t.area));
                assert!(touched, "round {round}: {wire:?}");
                let near = |p: &&[f32; 2]| (p[0] - a[0]).hypot(p[1] - a[1]) < 12.0;
                assert_eq!(
                    ends.iter().find(near),
                    None,
                    "round {round}: two feet at {a:?}"
                );
                ends.push(a);
            }
        }
    }
}

#[test]
fn rch_032_a_relation_with_attributes_or_more_ends_gets_a_table() {
    let count = |relation: Relation| {
        let diagram = EntityDiagram::new(pair(), vec![relation]).expect("a diagram");
        let feet = Feet::of(&diagram, &pen());
        let counts: Vec<_> = feet.wires.iter().map(|w| w.counts).collect();
        (feet.tables.len(), counts)
    };
    use Cardinality::{One, OneOrMore, ZeroOrMore, ZeroOrOne};
    assert_eq!(count(both(One, ZeroOrOne)), (2, vec![[One, ZeroOrOne]]));
    // An order has at least one product, and a product may be in no order.
    let relation = both(ZeroOrMore, OneOrMore).with(Attribute::new("quantity"));
    let expected = vec![[One, OneOrMore], [ZeroOrMore, One]];
    assert_eq!(count(relation), (3, expected));
    let three = both(One, One).end("a", One);
    assert_eq!(count(three).0, 3);
}

#[test]
fn rch_033_texts_at_lines_find_room() {
    let relations = (0..3).map(|n| {
        Relation::new(format!("r{n}"), format!("relation {n}"))
            .end("a", Cardinality::One)
            .end("b", Cardinality::ZeroOrMore)
    });
    let diagram = EntityDiagram::new(pair(), relations.collect()).expect("a diagram");
    let feet = Feet::of(&diagram, &pen());
    let areas = feet
        .wires
        .iter()
        .flat_map(|wire| &wire.texts)
        .map(|(words, at)| around(*at, measure(words, crate::model::drawing::Type::Small)));
    let areas: Vec<_> = areas.collect();
    assert_eq!(areas.len(), 3);
    for (at, area) in areas.iter().enumerate() {
        assert!(!areas[at + 1..].iter().any(|b| overlap(*area, *b)));
        assert!(!feet.tables.iter().any(|t| overlap(*area, t.area)));
        let lines = feet.wires.iter().flat_map(|wire| wire.points.windows(2));
        assert_eq!(lines.filter(|w| meets(w[0], w[1], *area)).count(), 0);
    }
}

#[test]
fn rch_040_every_entity_and_relation_can_be_selected_and_read() {
    let mut seed = 17;
    for notation in [EntityNotation::Chen, EntityNotation::CrowsFoot] {
        let diagram = any(&mut seed, 6, 9).notation(notation);
        let mut pen = pen();
        diagram.sketch(&mut pen);
        let drawing = pen.finish();
        let mut read: Vec<_> = drawing.parts().iter().map(|p| p.id.clone()).collect();
        read.sort();
        read.dedup();
        assert_eq!(read.len(), 15);
        assert_eq!(drawing.parts().len(), 15);
    }
    let relation = both(Cardinality::One, Cardinality::ZeroOrMore).role("part");
    let entities = vec![
        Entity::new("a", "A").with(Attribute::new("id").of("int").key()),
        Entity::new("b", "B"),
    ];
    let diagram = EntityDiagram::new(entities, vec![relation]).expect("a diagram");
    let mut pen = pen();
    diagram.sketch(&mut pen);
    let parts = pen.finish().parts().to_vec();
    assert_eq!(parts[0].detail, "id (int, key)");
    assert_eq!(parts[2].detail, "A: exactly one; B (part): any number");
}

#[test]
fn rch_041_long_texts_and_the_largest_diagram_are_drawn() {
    let long = "W".repeat(5_000);
    let entities = (0..MOST_ENTITIES).map(|n| {
        let entity = Entity::new(n.to_string(), long.as_str());
        (0..8).fold(entity, |e, _| {
            e.with(Attribute::new(long.as_str()).of(long.as_str()))
        })
    });
    let entities: Vec<_> = entities.collect();
    let relations = (0..MOST_RELATIONS).map(|n| {
        Relation::new(format!("r{n}"), long.as_str())
            .end((n % MOST_ENTITIES).to_string(), Cardinality::One)
            .end((n * 7 % MOST_ENTITIES).to_string(), Cardinality::ZeroOrMore)
    });
    let diagram = EntityDiagram::new(entities, relations.collect()).expect("a diagram");
    for notation in [EntityNotation::Chen, EntityNotation::CrowsFoot] {
        let mut pen = pen();
        diagram.clone().notation(notation).sketch(&mut pen);
        let drawing = pen.finish();
        assert!(!drawing.is_cut());
        assert_eq!(drawing.parts().len(), MOST_ENTITIES + MOST_RELATIONS);
        let longest = drawing.marks().iter().filter_map(|mark| match mark {
            Mark::Text { words, .. } => Some(words.chars().count()),
            _ => None,
        });
        assert!(longest.max() < Some(50));
    }
}

#[test]
fn a_text_stands_beside_its_line() {
    for to in [[100.0, 0.0], [0.0, 100.0], [80.0, 60.0], [-80.0, 60.0]] {
        for middle in beside([0.0, 0.0], to, [40.0, 14.0], 4.0, &[0.5]) {
            assert!(!meets([0.0, 0.0], to, around(middle, [40.0, 14.0])));
        }
    }
}

#[test]
fn rch_023_special_things_have_an_outline_of_their_own() {
    let marks = |attribute: Attribute, weak: bool, identifying: bool| {
        let a = Entity::new("a", "A").with(attribute);
        let a = if weak { a.weak() } else { a };
        let relation = both(Cardinality::One, Cardinality::One);
        let relation = if identifying {
            relation.identifying()
        } else {
            relation
        };
        let diagram = EntityDiagram::new(vec![a, Entity::new("b", "B")], vec![relation]);
        let mut pen = pen();
        let diagram = diagram.expect("a diagram").notation(EntityNotation::Chen);
        diagram.sketch(&mut pen);
        let drawing = pen.finish();
        let dashed = drawing.marks().iter().filter(|mark| {
            matches!(mark, Mark::Outline { paint, .. }
                if paint.outline.is_some_and(|o| o.dash == Dash::Dashed))
        });
        (drawing.marks().len(), dashed.count())
    };
    let plain = || Attribute::new("x");
    let (all, dashed) = marks(plain(), false, false);
    assert_eq!(dashed, 0);
    assert_eq!(marks(plain().derived(), false, false), (all, 1));
    assert_eq!(marks(plain().key(), false, false), (all + 1, 0));
    assert_eq!(marks(plain().many(), false, false), (all + 1, 0));
    assert_eq!(marks(plain(), true, false), (all + 1, 0));
    assert_eq!(marks(plain(), false, true), (all + 1, 0));
}

/// So many lines between two columns need more room than an arrangement takes.
#[test]
fn rch_010_as_many_relations_as_allowed_are_drawn() {
    for (notation, other) in [
        (EntityNotation::CrowsFoot, "b"),
        (EntityNotation::CrowsFoot, "a"),
        (EntityNotation::Chen, "b"),
    ] {
        let relations = (0..MOST_RELATIONS).map(|n| {
            let relation = Relation::new(format!("r{n}"), "r").end("a", Cardinality::One);
            (1..MOST_RELATION_ENDS).fold(relation, |r, _| r.end(other, Cardinality::ZeroOrMore))
        });
        let diagram = EntityDiagram::new(pair(), relations.collect()).expect("a diagram");
        let mut pen = pen();
        diagram.notation(notation).sketch(&mut pen);
        let drawing = pen.finish();
        assert!(drawing.size().iter().all(|v| v.is_finite() && *v > 0.0));
    }
}

/// The squares leave out nothing that a look at everything would find.
#[test]
fn a_line_knows_every_block_on_its_way() {
    let mut seed = 11;
    let mut point = || [0, 1].map(|_| (next(&mut seed) % 30_000) as f32 / 10.0);
    let areas: Vec<Bounds> = (0..300).map(|_| around(point(), [60.0, 130.0])).collect();
    let blocks = Blocks::new(areas.iter().copied(), 0.0);
    for turn in 0..300 {
        let a = point();
        let b = match turn % 3 {
            0 => [a[0], point()[1]],
            1 => [point()[0], a[1]],
            _ => point(),
        };
        let mut on_way: Vec<_> = blocks.on_way(a, b).collect();
        on_way.sort_unstable();
        for (at, area) in areas.iter().enumerate() {
            assert!(!meets(a, b, *area) || on_way.binary_search(&at).is_ok());
        }
    }
}

#[test]
fn a_text_finds_the_same_room_as_by_looking_at_everything() {
    let mut seed = 7;
    let mut point = || [0, 1].map(|_| (next(&mut seed) % 30_000) as f32 / 10.0);
    let boxes: Vec<Bounds> = (0..300).map(|_| around(point(), [60.0, 30.0])).collect();
    let lines: Vec<_> = (0..200).map(|_| [point(), point()]).collect();
    let mut room = Room::new(boxes.clone(), lines.clone(), Vec::new());
    let mut texts: Vec<Bounds> = Vec::new();
    for _ in 0..200 {
        let size = [90.0, 14.0];
        let middles: Vec<_> = (0..8).map(|_| point()).collect();
        let cost = |middle: &[f32; 2]| {
            let (area, wide) = (around(*middle, size), around(*middle, [94.0, 18.0]));
            let boxes = boxes.iter().filter(|b| overlap(wide, **b)).count();
            let texts = texts.iter().filter(|b| overlap(area, **b)).count();
            let lines = lines.iter().filter(|[a, b]| meets(*a, *b, area)).count();
            4 * (boxes + texts) + lines
        };
        let best = middles.iter().min_by_key(|middle| cost(middle)).copied();
        let found = room.take(size, &middles);
        assert_eq!(Some(found), best);
        texts.push(around(found, size));
    }
}
