//! `relations-and-chains@v1`: entities in two notations, and the steps of a process.

use rune_kit_extended::model::drawing::{
    Attribute, Cardinality, Chain, ChainBranch, ChainStep, Course, Dash, Drawing, Entity,
    EntityDiagram, EntityNotation, MOST_ATTRIBUTES, MOST_CHAIN_BRANCHES, MOST_CHAIN_STEPS,
    MOST_ENTITIES, MOST_RELATION_ENDS, MOST_RELATIONS, Relation, StepShape, StepState,
};
use rune_kit_extended::model::graph::Direction;
use rune_kit_extended::rune::Key;

use crate::pen::{self, Point, area, code, drawn, id, part, said, texts};
use crate::support;
use crate::window;

const EVERY_COUNT: [Cardinality; 4] = [
    Cardinality::One,
    Cardinality::ZeroOrOne,
    Cardinality::OneOrMore,
    Cardinality::ZeroOrMore,
];

const CODES: [&str; 4] = [
    "duplicate_id",
    "unknown_id",
    "invalid_domain",
    "limit_exceeded",
];

fn entities(count: usize) -> Vec<Entity> {
    (0..count)
        .map(|n| Entity::new(format!("e{n}"), format!("Thing {n}")))
        .collect()
}

fn joined(name: &str, from: &str, to: &str) -> Relation {
    Relation::new(name, name)
        .end(from, Cardinality::One)
        .end(to, Cardinality::ZeroOrMore)
}

/// A shop: an order has exactly one customer, a customer any number of orders; the lines of an order
/// are weak, and each of them names a product.
fn shop() -> EntityDiagram {
    let entities = vec![
        Entity::new("customer", "Customer")
            .with(Attribute::new("number").key().of("integer"))
            .with(Attribute::new("phones").many())
            .with(Attribute::new("age").derived()),
        Entity::new("order", "Order").with(Attribute::new("day").of("date")),
        Entity::new("line", "Line")
            .weak()
            .with(Attribute::new("count")),
        Entity::new("product", "Product").with(Attribute::new("price")),
    ];
    let relations = vec![
        Relation::new("places", "places")
            .end("customer", Cardinality::One)
            .role("buyer")
            .end("order", Cardinality::ZeroOrMore),
        Relation::new("has", "has")
            .identifying()
            .end("order", Cardinality::One)
            .end("line", Cardinality::OneOrMore),
        joined("names", "product", "line"),
    ];
    EntityDiagram::new(entities, relations).unwrap()
}

fn chen(diagram: EntityDiagram) -> Drawing {
    drawn(&diagram.notation(EntityNotation::Chen))
}

fn crow(diagram: EntityDiagram) -> Drawing {
    drawn(&diagram.notation(EntityNotation::CrowsFoot))
}

/// `RCH-010`. A relation with fewer than two ends has no code of its own in the contract.
#[test]
fn rch010_wrong_data_are_refused_with_a_code() {
    let refused = |entities, relations| code(EntityDiagram::new(entities, relations));
    let twice = vec![Entity::new("a", "A"), Entity::new("a", "B")];
    assert_eq!(refused(twice, vec![]), "duplicate_id");
    let shared = vec![joined("e0", "e0", "e1")];
    assert_eq!(refused(entities(2), shared), "duplicate_id");
    let relations = vec![joined("r", "e0", "e1"), joined("r", "e1", "e0")];
    assert_eq!(refused(entities(2), relations), "duplicate_id");
    let lost = vec![joined("r", "e0", "nobody")];
    assert_eq!(refused(entities(2), lost), "unknown_id");
    let one = Relation::new("r", "r").end("e0", Cardinality::One);
    for short in [Relation::new("r", "r"), one] {
        let code = refused(entities(2), vec![short]);
        assert!(CODES.contains(&code), "{code}");
    }
}

/// `RCH-011`: 200 entities, 400 relations, 40 attributes, 6 ends: each at the limit and one above.
#[test]
fn rch011_data_above_the_limits_are_refused() {
    assert_eq!((MOST_ENTITIES, MOST_RELATIONS), (200, 400));
    assert_eq!((MOST_ATTRIBUTES, MOST_RELATION_ENDS), (40, 6));
    let relations = |count: usize| {
        let relation = |n: usize| {
            let (from, to) = (n % 200, (n * 7 + 1 + n / 200) % 200);
            joined(&format!("r{n}"), &format!("e{from}"), &format!("e{to}"))
        };
        (0..count).map(relation).collect::<Vec<_>>()
    };
    let try_it = |entities, relations| code(EntityDiagram::new(entities, relations));
    assert_eq!(try_it(entities(200), relations(400)), "accepted");
    assert_eq!(try_it(entities(201), vec![]), "limit_exceeded");
    assert_eq!(try_it(entities(200), relations(401)), "limit_exceeded");
    let names = |count: usize| (0..count).map(|n| Attribute::new(format!("a{n}")));
    for (count, wanted) in [(40, "accepted"), (41, "limit_exceeded")] {
        let full = names(count).fold(Entity::new("e9", "Full"), Entity::with);
        assert_eq!(try_it(vec![full], vec![]), wanted);
        let full = names(count).fold(joined("r", "e0", "e1"), Relation::with);
        assert_eq!(try_it(entities(2), vec![full]), wanted);
    }
    for (count, wanted) in [(6, "accepted"), (7, "limit_exceeded")] {
        let many = (0..count).fold(Relation::new("r", "r"), |relation, n| {
            relation.end(format!("e{n}"), Cardinality::One)
        });
        assert_eq!(try_it(entities(7), vec![many]), wanted);
    }
}

/// A diagram in which each entity has a relation to each other one.
fn all_joined() -> EntityDiagram {
    let names = ["a", "b", "c", "d", "e"];
    let attributes = |name: &str| {
        (0..6).fold(Entity::new(name, name.to_uppercase()), |entity, n| {
            entity.with(Attribute::new(format!("{name} value {n}")))
        })
    };
    let mut relations = Vec::new();
    for (n, from) in names.iter().enumerate() {
        for to in &names[n + 1..] {
            relations.push(joined(&format!("{from}{to}"), from, to));
        }
    }
    EntityDiagram::new(names.map(attributes).to_vec(), relations).unwrap()
}

/// `RCH-020`: the shapes of entities, relations and attributes, each the smallest one around its name.
#[test]
fn rch020_entities_relations_and_attributes_do_not_cover_each_other() {
    for diagram in [shop(), all_joined()] {
        let drawing = chen(diagram);
        let all: Vec<_> = texts(&drawing)
            .into_iter()
            .filter(|(words, _)| words.chars().count() > 1)
            .filter(|(words, rect)| {
                let at = pen::middle(*rect);
                // Roles and numbers stand beside lines, without a shape.
                words != "buyer"
                    && pen::shapes(&drawing)
                        .iter()
                        .any(|(points, _)| pen::inside(at, points))
            })
            .map(|(words, rect)| (words, pen::shape_around(&drawing, pen::middle(rect))))
            .collect();
        assert!(all.len() > 10);
        for (n, (one, shape)) in all.iter().enumerate() {
            for (other, polygon) in &all[n + 1..] {
                assert!(
                    !pen::polygons_meet(shape, polygon),
                    "{one} and {other} cover each other"
                );
            }
        }
    }
}

/// `RCH-020`: no line runs through the shape of an attribute, except one that ends there.
#[test]
fn rch020_no_line_runs_through_an_attribute() {
    let drawing = chen(all_joined());
    for name in ["a", "b", "c", "d", "e"] {
        for n in 0..6 {
            let words = format!("{name} value {n}");
            let at = pen::middle(pen::text(&drawing, &words));
            let shape = pen::shape_around(&drawing, at);
            for (points, _) in pen::strokes(&drawing) {
                assert!(!pen::runs_through(points, &shape), "through {words}");
            }
        }
    }
}

/// `RCH-021`: the line of a relation runs through no entity and relation that it does not belong to.
#[test]
fn rch021_no_line_runs_through_a_foreign_entity_or_relation() {
    for diagram in [shop(), all_joined()] {
        let drawing = chen(diagram);
        for part in drawing.parts() {
            let at = pen::middle(part.area.bounds());
            let shape = pen::shape_around(&drawing, at);
            for (points, _) in pen::strokes(&drawing) {
                assert!(
                    !pen::runs_through(points, &shape),
                    "a line runs through {}",
                    part.name
                );
            }
        }
    }
}

fn pair(from: Cardinality, to: Cardinality) -> EntityDiagram {
    let relation = Relation::new("r", "holds").end("a", from).end("b", to);
    let entities = vec![Entity::new("a", "Alpha"), Entity::new("b", "Beta")];
    EntityDiagram::new(entities, vec![relation]).unwrap()
}

/// `RCH-022`: beside the three names there is a text at each end; those for one and for more differ.
#[test]
fn rch022_each_end_says_whether_one_or_more_belong_to_it() {
    for from in EVERY_COUNT {
        for to in EVERY_COUNT {
            let drawing = chen(pair(from, to));
            let near = |name: &str| {
                let place = area(&drawing, name);
                let signs = texts(&drawing).into_iter();
                let mut signs: Vec<_> = signs
                    .filter(|(words, _)| !["Alpha", "Beta", "holds"].contains(&words.as_str()))
                    .collect();
                assert_eq!(signs.len(), 2, "{signs:?}");
                signs.sort_by(|a, b| {
                    let far = |r: &pen::Rect| pen::distance(pen::middle(*r), pen::middle(place));
                    far(&a.1).total_cmp(&far(&b.1))
                });
                signs[0].0.clone()
            };
            if from.many() != to.many() {
                assert_ne!(near("a"), near("b"), "{from:?} and {to:?}");
            }
        }
    }
}

/// Lines with one end at an area and the other one elsewhere.
fn lines_at(drawing: &Drawing, rect: pen::Rect) -> usize {
    let wide = pen::grown(rect, 3.0);
    let lines = pen::strokes(drawing).into_iter();
    lines
        .filter(|(points, _)| {
            pen::holds(wide, points[0]) != pen::holds(wide, points[points.len() - 1])
        })
        .count()
}

/// `RCH-022`: every `b` belongs to an `a` if the number at `a` is never none; then the line of `b` is
/// double. The number stands at the entity that it counts (`overview.md`).
#[test]
fn rch022_the_line_of_an_entity_that_takes_part_is_double() {
    for from in EVERY_COUNT {
        let drawing = chen(pair(from, Cardinality::ZeroOrMore));
        let all_b = if from.none() { 1 } else { 2 };
        assert_eq!(lines_at(&drawing, area(&drawing, "b")), all_b, "{from:?}");
        assert_eq!(lines_at(&drawing, area(&drawing, "a")), 1, "{from:?}");
    }
}

/// How many closed outlines lie around a place, one in the other, within `size`.
fn outlines(drawing: &Drawing, at: Point, size: f32) -> usize {
    let shapes = pen::shapes(drawing).into_iter();
    shapes
        .filter(|(points, paint)| {
            let rect = pen::bounds(points);
            paint.outline.is_some()
                && pen::distance(pen::middle(rect), at) < 1.5
                && rect[2] <= size + 1.0
        })
        .count()
}

/// `RCH-023`: double outlines, a dashed one and a line below the name of a key.
#[test]
fn rch023_special_things_have_an_outline_of_their_own() {
    let drawing = chen(shop());
    let count = |name: &str| {
        let rect = area(&drawing, name);
        outlines(&drawing, pen::middle(rect), rect[2])
    };
    assert_eq!(count("line"), 2 * count("order"), "a weak entity");
    assert_eq!(count("has"), 2 * count("places"), "an identifying relation");
    let oval = |words: &str| {
        let at = pen::middle(pen::text(&drawing, words));
        outlines(&drawing, at, pen::text(&drawing, words)[2] + 60.0)
    };
    assert_eq!(oval("phones"), 2 * oval("day"), "several values");

    let dashed = |words: &str| {
        let at = pen::middle(pen::text(&drawing, words));
        let shapes = pen::shapes(&drawing).into_iter();
        let mut around = shapes.filter(|(points, _)| pen::inside(at, points));
        around.any(|(_, paint)| {
            paint
                .outline
                .is_some_and(|stroke| !matches!(stroke.dash, Dash::Solid))
        })
    };
    assert!(dashed("age"), "a calculated attribute");
    assert!(!dashed("day") && !dashed("number"));

    let underlined = |words: &str| {
        let rect = pen::text(&drawing, words);
        pen::strokes(&drawing).iter().any(|(points, _)| {
            let line = pen::bounds(points);
            line[3] < 0.5
                && line[1] > pen::middle(rect)[1]
                && line[1] < pen::bottom(rect) + 4.0
                && (line[2] - rect[2]).abs() < 4.0
                && (line[0] - rect[0]).abs() < 4.0
        })
    };
    assert!(underlined("number"), "a key");
    assert!(!underlined("day"));
}

/// The path of the line of a relation between two tables.
fn path(drawing: &Drawing, relation: &str) -> Vec<Point> {
    pen::way(drawing, relation)
}

/// `RCH-030`: tables keep apart; the part of a relation follows its line, whose pieces are level or
/// upright. Short slanted pieces are its rounded corners.
#[test]
fn rch030_tables_keep_apart_and_lines_have_right_angles() {
    for diagram in [shop(), all_joined()] {
        let (tables, relations): (Vec<_>, Vec<_>) = (
            diagram.entities().iter().map(|e| e.id().clone()).collect(),
            diagram.relations().to_vec(),
        );
        let drawing = crow(diagram);
        let places: Vec<_> = tables
            .iter()
            .map(|t| (t.as_str().to_owned(), area(&drawing, t.as_str())))
            .collect();
        pen::assert_apart(&places);
        for relation in relations {
            let way = path(&drawing, relation.id().as_str());
            for piece in way.windows(2) {
                let (wide, high) = (
                    (piece[1][0] - piece[0][0]).abs(),
                    (piece[1][1] - piece[0][1]).abs(),
                );
                assert!(
                    wide.min(high) < 0.5 || wide.max(high) < 12.0,
                    "{piece:?} of {} is slanted",
                    relation.name()
                );
            }
            for (table, rect) in &places {
                assert!(
                    !pen::enters(&way, pen::grown(*rect, -1.0)),
                    "{} runs through {table}",
                    relation.name()
                );
            }
        }
    }
}

/// `RCH-031`, RJ1.1: the line ends at the edges of its tables, and each of the four numbers has a sign of
/// its own there.
#[test]
fn rch031_each_end_shows_its_numbers_at_the_edge() {
    let mut signs: Vec<Vec<String>> = Vec::new();
    for count in EVERY_COUNT {
        let drawing = crow(pair(count, Cardinality::One));
        let way = path(&drawing, "r");
        let (first, last) = (way[0], way[way.len() - 1]);
        for (end, name) in [(first, "a"), (last, "b")] {
            let rect = area(&drawing, name);
            assert!(
                pen::holds(pen::grown(rect, 1.5), end) && !pen::holds(pen::grown(rect, -1.5), end),
                "the line does not end at the edge of {name}"
            );
        }
        // The room outside of the table beside the end, as wide as a sign may be.
        let rect = area(&drawing, "a");
        let [x, y] = first;
        let room = if (x - pen::right(rect)).abs() < 2.0 {
            [x - 1.0, y - 15.0, 31.0, 30.0]
        } else if (x - rect[0]).abs() < 2.0 {
            [x - 30.0, y - 15.0, 31.0, 30.0]
        } else if (y - pen::bottom(rect)).abs() < 2.0 {
            [x - 15.0, y - 1.0, 30.0, 31.0]
        } else {
            [x - 15.0, y - 30.0, 30.0, 31.0]
        };
        let sign = pen::form(&drawing, room);
        assert!(!sign.is_empty(), "no sign for {count:?}");
        assert!(
            !signs.contains(&sign),
            "{count:?} looks like another number"
        );
        signs.push(sign);
    }
}

/// `RCH-031`: two relations between the same tables end at different places.
#[test]
fn rch031_two_ends_keep_apart() {
    let relations = vec![joined("r", "e0", "e1"), joined("s", "e0", "e1")];
    let drawing = crow(EntityDiagram::new(entities(2), relations).unwrap());
    let (one, other) = (path(&drawing, "r"), path(&drawing, "s"));
    for (a, b) in [
        (one[0], other[0]),
        (one[one.len() - 1], other[other.len() - 1]),
    ] {
        assert!(pen::distance(a, b) > 4.0, "{a:?} and {b:?}");
    }
}

/// `RCH-032`: a relation with attributes, and one with three ends, are tables with a line to each entity.
#[test]
fn rch032_a_relation_with_attributes_or_three_ends_is_a_table() {
    let with = joined("r", "e0", "e1").with(Attribute::new("since"));
    let three = joined("r", "e0", "e1").end("e2", Cardinality::ZeroOrOne);
    for (relation, ends) in [(with, 2), (three, 3)] {
        let diagram = EntityDiagram::new(entities(ends), vec![relation]).unwrap();
        let attributes = !diagram.relations()[0].attributes().is_empty();
        let drawing = crow(diagram);
        let table = area(&drawing, "r");
        let mut places: Vec<_> = (0..ends)
            .map(|n| (format!("e{n}"), area(&drawing, &format!("e{n}"))))
            .collect();
        places.push(("r".to_owned(), table));
        pen::assert_apart(&places);
        if attributes {
            let words = pen::text(&drawing, "since");
            assert!(pen::encloses(pen::grown(table, 1.0), words));
        }
        let touches = |at: Point, rect: pen::Rect| pen::holds(pen::grown(rect, 2.0), at);
        for (name, rect) in &places[..ends] {
            let joins = pen::strokes(&drawing).iter().any(|(points, _)| {
                let (a, b) = (points[0], points[points.len() - 1]);
                (touches(a, *rect) && touches(b, table)) || (touches(b, *rect) && touches(a, table))
            });
            assert!(joins, "{name} is not joined");
        }
    }
}

/// `RCH-033`: names of relations and roles with room around them lie on no line.
#[test]
fn rch033_names_stand_beside_their_lines() {
    let drawing = crow(shop());
    for words in ["places", "has", "names", "buyer"] {
        let rect = pen::text(&drawing, words);
        for (points, _) in pen::strokes(&drawing) {
            assert!(!pen::enters(points, rect), "a line runs through {words}");
        }
    }
}

/// `RCH-040`, RJ1.2 and RJ1.3: the same parts in both notations, with everything in words.
#[test]
fn rch040_entities_and_relations_are_parts_with_words() {
    for drawing in [crow(shop()), chen(shop())] {
        let customer = said(part(&drawing, "customer"));
        for words in ["Customer", "number", "phones", "age"] {
            assert!(customer.contains(words), "{words} is not in {customer:?}");
        }
        let places = said(part(&drawing, "places"));
        for words in ["places", "Customer", "Order"] {
            assert!(places.contains(words), "{words} is not in {places:?}");
        }
        assert_eq!(drawing.parts().len(), 4 + 3);
    }
    let mut seen = Vec::new();
    for count in EVERY_COUNT {
        let words = part(&crow(pair(count, Cardinality::One)), "r")
            .detail
            .clone();
        assert!(
            !seen.contains(&words),
            "{count:?} is said like another number"
        );
        seen.push(words);
    }
    pen::assert_german(&shop());
    pen::assert_german(&shop().notation(EntityNotation::Chen));
}

/// `RCH-041`: 40 letters are drawn, of 41 a shorter form with an ellipsis; the part keeps all.
#[test]
fn rch041_long_names_are_shortened_and_read_out_as_a_whole() {
    for (count, cut) in [(40, false), (41, true), (10_000, true)] {
        let name = "x".repeat(count);
        for notation in [EntityNotation::CrowsFoot, EntityNotation::Chen] {
            let entity = Entity::new("e", name.clone());
            let diagram = EntityDiagram::new(vec![entity], vec![]).unwrap();
            let drawing = drawn(&diagram.notation(notation));
            assert_eq!(pen::shows(&drawing, &name), !cut, "{count} letters");
            assert!(said(part(&drawing, "e")).contains(&name));
            for (words, _) in texts(&drawing) {
                assert!(words.chars().count() <= 41, "{} letters", words.len());
            }
        }
    }
}

/// `RCH-041`, RJ3.1: a diagram at all limits is arranged and nothing is cut off.
#[test]
fn rch041_a_diagram_at_the_limits_is_drawn() {
    let relations = (0..400).map(|n| {
        let (from, to) = (n % 200, (n + 1 + n / 200) % 200);
        joined(&format!("r{n}"), &format!("e{from}"), &format!("e{to}"))
    });
    let full = entities(200).into_iter().map(|entity| {
        (0..4).fold(entity, |entity, n| {
            entity.with(Attribute::new(format!("a{n}")))
        })
    });
    let diagram = EntityDiagram::new(full.collect(), relations.collect()).unwrap();
    pen::assert_whole(&drawn(&diagram), 600);
}

fn steps(names: &[&str]) -> Vec<ChainStep> {
    names.iter().map(|n| ChainStep::new(*n, *n)).collect()
}

fn line(steps: Vec<ChainStep>) -> Drawing {
    let course = Course::Line(Direction::Right);
    drawn(&Chain::new(course, steps, vec![]).unwrap())
}

/// `RCH-050`: each fault, with the codes that follow from `interfaces.toml`.
#[test]
fn rch050_wrong_chains_are_refused_with_a_code() {
    let right = Course::Line(Direction::Right);
    let chain = |course, names: &[&str], branches| code(Chain::new(course, steps(names), branches));
    let abc = ["a", "b", "c"];
    assert_eq!(chain(right, &["a", "a"], vec![]), "duplicate_id");
    let same = ChainBranch::new("a", steps(&["b"]));
    assert_eq!(chain(right, &abc, vec![same]), "duplicate_id");
    let nowhere = ChainBranch::new("x", steps(&["d"]));
    assert_eq!(chain(right, &abc, vec![nowhere]), "unknown_id");
    let nowhere = ChainBranch::new("a", steps(&["d"])).into("x");
    assert_eq!(chain(right, &abc, vec![nowhere]), "unknown_id");

    let on_branch = vec![
        ChainBranch::new("a", steps(&["d"])),
        ChainBranch::new("d", steps(&["e"])),
    ];
    let back = vec![ChainBranch::new("b", steps(&["d"])).into("a")];
    let bare = vec![ChainBranch::new("a", vec![])];
    for branches in [on_branch, back, bare] {
        let code = chain(right, &abc, branches);
        assert!(CODES.contains(&code), "{code}");
    }
    assert!(CODES.contains(&chain(Course::Rows(0), &abc, vec![])));
    for course in [Course::Rows(2), Course::Circle] {
        let branch = || ChainBranch::new("a", steps(&["d"])).into("c");
        assert!(CODES.contains(&chain(course, &abc, vec![branch()])));
        assert_eq!(chain(course, &abc, vec![]), "accepted");
        assert_eq!(chain(right, &abc, vec![branch()]), "accepted");
    }
}

/// `RCH-050` and the capacity: 500 steps with those of 100 branches are drawn, one more is refused.
#[test]
fn rch050_the_limits_of_chains() {
    assert_eq!((MOST_CHAIN_STEPS, MOST_CHAIN_BRANCHES), (500, 100));
    let chain = |count: usize, branches: usize| {
        let steps = (0..count).map(|n| ChainStep::new(format!("s{n}"), format!("Step {n}")));
        let branch = |n: usize| {
            let step = ChainStep::new(format!("b{n}"), "Aside");
            ChainBranch::new(format!("s{n}"), vec![step])
        };
        let right = Course::Line(Direction::Right);
        Chain::new(right, steps.collect(), (0..branches).map(branch).collect())
    };
    pen::assert_whole(&drawn(&chain(400, 100).unwrap()), 500);
    assert_eq!(code(chain(401, 100)), "limit_exceeded");
    assert_eq!(code(chain(501, 0)), "limit_exceeded");
    assert_eq!(code(chain(200, 101)), "limit_exceeded");
    for course in [Course::Rows(7), Course::Circle] {
        let steps = (0..500).map(|n| ChainStep::new(n.to_string(), "Step"));
        let chain = Chain::new(course, steps.collect(), vec![]).unwrap();
        pen::assert_whole(&drawn(&chain), 500);
    }
}

const SHAPES: [StepShape; 8] = [
    StepShape::Box,
    StepShape::Round,
    StepShape::Diamond,
    StepShape::Hexagon,
    StepShape::Cylinder,
    StepShape::Document,
    StepShape::Signal,
    StepShape::Arrow,
];

/// `RCH-051`: one middle for all shapes, to the right and down, with names of different lengths.
#[test]
fn rch051_steps_in_a_line_stand_on_one_middle() {
    let names = ["a", "A longer name of a step that breaks"];
    for (direction, axis) in [(Direction::Right, 1), (Direction::Down, 0)] {
        let all = (0..16).map(|n| ChainStep::new(n.to_string(), names[n % 2]).shape(SHAPES[n % 8]));
        let drawing = drawn(&Chain::new(Course::Line(direction), all.collect(), vec![]).unwrap());
        let places: Vec<_> = (0..16)
            .map(|n| (n.to_string(), area(&drawing, &n.to_string())))
            .collect();
        let first = pen::middle(places[0].1);
        for pair in places.windows(2) {
            let (a, b) = (pen::middle(pair[0].1), pen::middle(pair[1].1));
            assert!((b[axis] - first[axis]).abs() < 1.0, "{} is off", pair[1].0);
            assert!(b[1 - axis] > a[1 - axis], "{} does not follow", pair[1].0);
        }
        // Bands fit into each other, so only the others have bounds that keep apart.
        let others = places.into_iter().enumerate();
        let others: Vec<_> = others
            .filter(|(n, _)| n % 8 != 6)
            .map(|(_, place)| place)
            .collect();
        pen::assert_apart(&others);
    }
}

/// `RCH-052`: `Signal` is taken as the band and `Arrow` as the wide arrow; the contract does not say
/// which shape is which.
#[test]
fn rch052_bands_and_wide_arrows_need_no_arrows() {
    let of = |shapes: &[StepShape]| {
        let all = shapes.iter().enumerate();
        line(
            all.map(|(n, s)| ChainStep::new(n.to_string(), "Step").shape(*s))
                .collect(),
        )
    };
    let gap = |drawing: &Drawing| area(drawing, "1")[0] - pen::right(area(drawing, "0"));
    let boxes = of(&[StepShape::Box; 3]);
    assert_eq!(pen::arrows(&boxes).len(), 2);
    let bands = of(&[StepShape::Signal; 3]);
    assert_eq!(pen::arrows(&bands).len(), 0);
    assert!(gap(&bands) < gap(&boxes) / 2.0, "the bands stand apart");
    let wide = of(&[StepShape::Box, StepShape::Arrow, StepShape::Box]);
    assert_eq!(pen::arrows(&wide).len(), 0);
}

/// `RCH-053`: a longer and a shorter branch on the same side.
#[test]
fn rch053_branches_stand_beside_the_chain() {
    let chain = Chain::new(
        Course::Line(Direction::Right),
        steps(&["a", "b", "c", "d"]),
        vec![
            ChainBranch::new("a", steps(&["l1", "l2", "l3", "l4"])).into("d"),
            ChainBranch::new("a", steps(&["s1"])).into("c"),
            ChainBranch::new("b", steps(&["o1"])).other_side(),
        ],
    );
    let drawing = drawn(&chain.unwrap());
    let level = |name: &str| pen::middle(area(&drawing, name))[1];
    let main = level("a");
    for name in ["b", "c", "d"] {
        assert!((level(name) - main).abs() < 1.0);
    }
    let (long, short, other) = (level("l1") - main, level("s1") - main, level("o1") - main);
    assert!(long * short > 0.0, "the two are on one side");
    assert!(short.abs() > area(&drawing, "a")[3] / 2.0, "not beside");
    assert!(short.abs() < long.abs(), "the shorter one is farther away");
    assert!(other * short < 0.0, "the third one is on the other side");
    for (last, back) in [("l4", "d"), ("s1", "c")] {
        assert!(
            area(&drawing, back)[0] > pen::right(area(&drawing, last)) - 1.0,
            "{back} does not wait for {last}"
        );
    }
    let places: Vec<_> = drawing
        .parts()
        .iter()
        .map(|p| (p.name.clone(), p.area.bounds()))
        .collect();
    pen::assert_apart(&places);
}

/// `RCH-054`: seven steps, three in a row.
#[test]
fn rch054_every_other_row_runs_back() {
    let names = ["1", "2", "3", "4", "5", "6", "7"];
    let drawing = drawn(&Chain::new(Course::Rows(3), steps(&names), vec![]).unwrap());
    let at = names.map(|name| pen::middle(area(&drawing, name)));
    for (one, next, way) in [(0, 1, 1.0), (1, 2, 1.0), (3, 4, -1.0), (4, 5, -1.0)] {
        assert!((at[next][0] - at[one][0]) * way > 1.0, "{at:?}");
        assert!((at[next][1] - at[one][1]).abs() < 1.0, "{at:?}");
    }
    for (end, start) in [(2, 3), (5, 6)] {
        assert!((at[end][0] - at[start][0]).abs() < 1.0, "{at:?}");
        assert!((at[end][1] - at[start][1]).abs() > 1.0, "{at:?}");
    }
    assert_eq!(pen::arrows(&drawing).len(), 6);
}

/// `RCH-055`: five steps around a middle.
#[test]
fn rch055_steps_on_a_circle_follow_each_other_clockwise_from_the_top() {
    let names = ["1", "2", "3", "4", "5"];
    let drawing = drawn(&Chain::new(Course::Circle, steps(&names), vec![]).unwrap());
    let at = names.map(|name| pen::middle(area(&drawing, name)));
    let middle = [0, 1].map(|axis| at.iter().map(|p| p[axis]).sum::<f32>() / 5.0);
    let turn = |p: Point| {
        let turn = (p[0] - middle[0]).atan2(middle[1] - p[1]).to_degrees();
        (turn + 1.0).rem_euclid(360.0) - 1.0
    };
    let turns = at.map(turn);
    assert!(
        turns[0].abs() < 1.0,
        "the first is not at the top: {turns:?}"
    );
    assert!(turns.windows(2).all(|pair| pair[1] > pair[0]), "{turns:?}");
    let arrows = pen::arrows(&drawing);
    assert_eq!(arrows.len(), 5);
    let near = |p: Point| {
        let far = |n: &usize| pen::distance(at[*n], p);
        (0..5).min_by(|a, b| far(a).total_cmp(&far(b))).unwrap()
    };
    let back = arrows
        .iter()
        .any(|way| near(way[0]) == 4 && near(way[way.len() - 1]) == 0);
    assert!(back, "the last step does not lead to the first");
}

/// `RCH-056`, RJ2.2: detail, state and the next steps in words.
#[test]
fn rch056_every_step_is_a_part_with_words() {
    let chain = |state: Option<StepState>| {
        let step = ChainStep::new("b", "Pack").detail("by hand");
        let step = state.into_iter().fold(step, ChainStep::state);
        let all = vec![
            ChainStep::new("a", "Take"),
            step,
            ChainStep::new("c", "Ship"),
        ];
        let aside = ChainBranch::new("b", vec![ChainStep::new("x", "Refund")]);
        Chain::new(Course::default(), all, vec![aside]).unwrap()
    };
    let drawing = drawn(&chain(None));
    let words = said(part(&drawing, "b"));
    for wanted in ["Pack", "by hand", "Ship", "Refund"] {
        assert!(words.contains(wanted), "{wanted} is not in {words:?}");
    }
    assert!(said(part(&drawing, "a")).contains("Pack"));
    let mut seen = vec![words];
    for state in [StepState::Done, StepState::Current, StepState::Ahead] {
        let chain = chain(Some(state));
        pen::assert_german(&chain);
        let words = said(part(&drawn(&chain), "b"));
        assert!(!seen.contains(&words), "{state:?} is not said");
        seen.push(words);
    }
}

/// `RCH-057`: a name of eight words has two or three lines of whole words, one word stays whole.
#[test]
fn rch057_names_of_steps_break_at_spaces() {
    let name = "Check the address of the customer once more";
    let drawing = line(vec![
        ChainStep::new("a", name),
        ChainStep::new("b", "Unbreakablelongname"),
    ]);
    let rect = pen::grown(area(&drawing, "a"), 1.0);
    let mut lines: Vec<_> = texts(&drawing)
        .into_iter()
        .filter(|(_, place)| pen::encloses(rect, *place))
        .collect();
    lines.sort_by(|a, b| a.1[1].total_cmp(&b.1[1]));
    assert!((2..=3).contains(&lines.len()), "{lines:?}");
    let words: Vec<_> = lines.iter().map(|(words, _)| words.trim()).collect();
    // 42 letters are more than the 40 that are drawn, so the last words may be missing.
    let all = words.join(" ");
    let kept = all.trim_end_matches('…').trim_end();
    assert!(name.starts_with(kept), "{all:?}");
    for line in &words[..words.len() - 1] {
        assert!(
            line.split(' ')
                .all(|word| name.split(' ').any(|w| w == word))
        );
    }
    assert!(pen::shows(&drawing, "Unbreakablelongname"));
}

/// `RCH-058`: each state has signs or an outline of its own, compared without the colors.
#[test]
fn rch058_every_state_has_a_sign() {
    let mut seen: Vec<Vec<String>> = Vec::new();
    for state in [StepState::Done, StepState::Current, StepState::Ahead] {
        let drawing = line(vec![ChainStep::new("a", "Step").state(state)]);
        let form = pen::form(&drawing, area(&drawing, "a"));
        assert!(!seen.contains(&form), "{state:?} differs only in color");
        seen.push(form);
    }
}

/// RJ1.2, RJ2.2: the user selects the line of a relation, and walks through a chain with the keys.
#[test]
fn rch056_journey_2_the_keys_walk_through_the_steps() {
    let mut rt = window::open(shop(), (1100.0, 900.0));
    support::click(&mut rt, &window::key("places"));
    assert_eq!(window::selected(&rt).as_deref(), Some("places"));
    let words = window::line_below(&rt);
    assert!(words.contains("Customer") && words.contains("Order"));

    let chain = Chain::new(Course::default(), steps(&["one", "two", "three"]), vec![]);
    let mut rt = window::open(chain.unwrap(), (1100.0, 600.0));
    window::enter_by_keyboard(&mut rt);
    rt.state.state.select(Some(&id("one")));
    support::settle(&mut rt);
    for name in ["two", "three"] {
        support::press(&mut rt, Key::Right);
        assert_eq!(window::selected(&rt).as_deref(), Some(name));
        assert!(window::line_below(&rt).contains(name));
    }
}
